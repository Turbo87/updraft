//! Signs the IGC files on Android.
//!
//! A thread of its own owns the keys and makes the signatures, because the creation of a key can take
//! about 20 s. The thread that stores the IGC files only takes the **waiting key** when a file starts, and
//! passes the path of the file after its end. It never waits, so an error never changes the record of the
//! flight.

use super::mover::LogMover;
use super::{IgcLogStatus, MissingKey, replace_file};
use crate::connectivity::NetworkState;
use crate::public_folder::{ignore_missing, sync_directory};
use anyhow::Context as _;
use std::fs::File;
use std::io::{self, BufRead, BufReader, ErrorKind, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use time::UtcDateTime;
use tokio::sync::watch;
use updraft_core::{IgcKeyId, IgcSignatureState, UnsignedIgcLog, igc_log_date};
use updraft_igc_signature::{
    CertificateError, VerifiedFile, VerifyError, g_records, signed_message,
};

#[cfg(target_os = "android")]
mod phone;
#[cfg(test)]
pub(super) mod tests;

/// The name of the file with the ID of the waiting key, in the folder of the IGC files. The second line
/// is the version of the app that created the key.
const WAITING_KEY_FILE: &str = "signing-key";

/// The name of the signed file until it replaces the one without a signature. It is always the same, so
/// the next signature overwrites a file that a crash left.
const TEMPORARY_FILE: &str = "signed-log";

/// The app replaces a waiting key when its certificates expire in less than this time.
const RENEWAL_TIME: Duration = Duration::from_secs(60 * 60);

/// The number of bytes at the end of a file that contain its complete last line. The last line of a
/// complete file has less than 100 bytes.
const TAIL_LENGTH: u64 = 1024;

/// The keys in the secure hardware of the phone. Tests replace it with generated keys.
///
/// An error means that the answer is not known. The caller can try again later.
pub trait Keystore: Send {
    fn create(&self, id: &IgcKeyId) -> anyhow::Result<()>;

    /// Returns the certificates in DER form, from the one of the key to the one below the root. Returns
    /// `None` when the key does not exist.
    fn certificates(&self, id: &IgcKeyId) -> anyhow::Result<Option<Vec<Vec<u8>>>>;

    /// Returns the signature of a message in DER form, or `None` when the key does not exist.
    fn sign(&self, id: &IgcKeyId, message: &str) -> anyhow::Result<Option<Vec<u8>>>;

    /// Returns the IDs of all keys. A key can be missing after an internal error of the keystore.
    fn ids(&self) -> anyhow::Result<Vec<IgcKeyId>>;

    /// Deletes a key. A missing key is no error.
    fn delete(&self, id: &IgcKeyId) -> anyhow::Result<()>;
}

/// The keys of the phone, the rules of the verifier for them, and the state of the network.
pub struct Signing {
    pub keystore: Box<dyn Keystore>,
    /// Checks the certificates of a key at a time, and returns when they expire.
    pub check_key: fn(&[Vec<u8>], UtcDateTime) -> Result<UtcDateTime, VerifyError>,
    /// Checks a complete signed file.
    pub check_file: fn(&[u8]) -> Result<VerifiedFile, VerifyError>,
    pub network: watch::Receiver<NetworkState>,
}

/// A valid key that no file has yet.
#[derive(Debug)]
struct WaitingKey {
    id: IgcKeyId,
    /// The time when the first of its certificates expires.
    valid_until: UtcDateTime,
    /// Whether this version of the app created the key. The certificates contain the version.
    is_from_this_version: bool,
}

impl WaitingKey {
    fn is_valid_for(&self, duration: Duration) -> bool {
        UtcDateTime::now() + duration <= self.valid_until
    }
}

enum Command {
    /// The file is complete and closed.
    Sign(PathBuf),
    /// A file has this waiting key now.
    KeyTaken(IgcKeyId),
    /// The phone could be able to sign and to create a key now.
    TryAgain,
    /// The reason for a missing key can be different now.
    NetworkChanged,
}

/// The last attempt to get a waiting key.
#[derive(Clone, Copy, Debug)]
enum Attempt {
    Running,
    Revoked,
    Failed,
}

/// Gives keys to new files, and passes complete files to the thread that signs them.
#[derive(Clone)]
pub struct Signer {
    waiting: Arc<Mutex<Option<WaitingKey>>>,
    /// The number of files that the thread has not tried to sign yet.
    unsigned: watch::Sender<usize>,
    /// The status of the IGC log. The thread that stores the files also changes it.
    pub(super) status: watch::Sender<IgcLogStatus>,
    commands: mpsc::Sender<Command>,
}

impl Signer {
    /// Starts the thread, which prepares a key immediately.
    ///
    /// `app_version` is the version and the commit of the app. A key of another version is replaced. `mover`
    /// gets each file that needs no other attempt.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn spawn(
        signing: Signing,
        directory: PathBuf,
        app_version: String,
        mover: Option<LogMover>,
    ) -> io::Result<Self> {
        let (commands, receiver) = mpsc::channel();
        let waiting = Arc::<Mutex<_>>::default();
        let unsigned = watch::Sender::new(0);
        let status = watch::Sender::default();
        let worker = Worker {
            signing,
            directory,
            app_version,
            mover,
            waiting: waiting.clone(),
            unsigned: unsigned.clone(),
            status: status.clone(),
            attempt: Attempt::Running,
            next_attempt: None,
            failed: Vec::new(),
            is_restored: false,
        };
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("igc-signature".to_owned())
            .spawn(move || span.in_scope(|| worker.run(&receiver)))?;
        Ok(Self {
            waiting,
            unsigned,
            status,
            commands,
        })
    }

    /// Calls `create` with the waiting key if it is valid. When `create` returns a file, the key belongs
    /// to this file.
    pub fn create_file<T>(
        &self,
        create: impl FnOnce(Option<&IgcKeyId>) -> io::Result<Option<T>>,
    ) -> io::Result<Option<T>> {
        // The lock prevents that the thread replaces and deletes the key in the meantime.
        let mut waiting = lock(&self.waiting);
        let key = waiting.as_ref();
        let key = key.filter(|key| key.is_valid_for(Duration::ZERO));
        let id = key.map(|key| key.id.clone());
        let file = create(id.as_ref())?;
        if let Some(id) = id
            && file.is_some()
        {
            *waiting = None;
            // The thread can be busy with the replacement of this key, and it updates the status only later.
            set_missing_key(&self.status, Some(MissingKey::Preparing));
            let _ = self.commands.send(Command::KeyTaken(id));
        }
        Ok(file)
    }

    /// Signs a complete file if it has a key. The caller must close the file first, because the thread
    /// locks it.
    pub fn sign(&self, path: PathBuf) {
        self.unsigned.send_modify(|count| *count += 1);
        let _ = self.commands.send(Command::Sign(path));
    }

    /// Waits until the thread has tried to sign all files of [`Self::sign()`].
    pub async fn wait_for_signatures(&self) {
        let mut unsigned = self.unsigned.subscribe();
        let _ = unsigned.wait_for(|count| *count == 0).await;
    }

    /// Repeats the signatures that failed, and creates or replaces the waiting key if necessary.
    pub fn try_again(&self) {
        let _ = self.commands.send(Command::TryAgain);
    }

    /// Tries again each time when Android confirms the internet access of a network. After other changes,
    /// this only updates the status.
    pub fn follow_network(self, mut network: watch::Receiver<NetworkState>) {
        tauri::async_runtime::spawn(async move {
            while network.changed().await.is_ok() {
                if *network.borrow_and_update() == NetworkState::Validated {
                    self.try_again();
                } else {
                    let _ = self.commands.send(Command::NetworkChanged);
                }
            }
        });
    }
}

fn lock(waiting: &Mutex<Option<WaitingKey>>) -> MutexGuard<'_, Option<WaitingKey>> {
    waiting.lock().expect("no code panics with this lock")
}

fn set_missing_key(status: &watch::Sender<IgcLogStatus>, missing_key: Option<MissingKey>) {
    status.send_if_modified(|status| {
        std::mem::replace(&mut status.missing_key, missing_key) != missing_key
    });
}

struct Worker {
    signing: Signing,
    directory: PathBuf,
    app_version: String,
    mover: Option<LogMover>,
    waiting: Arc<Mutex<Option<WaitingKey>>>,
    unsigned: watch::Sender<usize>,
    status: watch::Sender<IgcLogStatus>,
    attempt: Attempt,
    /// When the waiting key needs a replacement, also without a command.
    next_attempt: Option<UtcDateTime>,
    /// The files whose signature failed.
    failed: Vec<PathBuf>,
    /// Whether [`Self::restore()`] was successful.
    is_restored: bool,
}

impl Worker {
    fn run(mut self, receiver: &mpsc::Receiver<Command>) {
        self.try_again();
        loop {
            let received = match self.next_attempt {
                Some(time) => {
                    let time_left = time - UtcDateTime::now();
                    receiver.recv_timeout(time_left.try_into().unwrap_or_default())
                }
                None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match received {
                Ok(Command::Sign(path)) => {
                    self.try_to_sign(path);
                    self.unsigned.send_modify(|count| *count -= 1);
                }
                Ok(Command::KeyTaken(id)) => {
                    self.forget_stored_key(&id);
                    self.prepare_key();
                }
                Ok(Command::TryAgain) => self.try_again(),
                Ok(Command::NetworkChanged) => self.publish_missing_key(),
                Err(RecvTimeoutError::Timeout) => self.prepare_key(),
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    }

    fn try_again(&mut self) {
        if !self.is_restored {
            // A new key would replace a stored one that is perhaps still valid.
            match self.restore() {
                Ok(()) => self.is_restored = true,
                Err(error) => {
                    tracing::warn!(?error, "Could not read the keys for the IGC files");
                    self.attempt = Attempt::Failed;
                    self.publish_missing_key();
                }
            }
        }
        // The creation of a key can take about 20 s, so the signatures come first.
        if self.is_restored {
            for path in std::mem::take(&mut self.failed) {
                self.try_to_sign(path);
            }
        }
        // The files without a key and the signed files can also move when the keystore does not answer.
        if let Some(mover) = &self.mover {
            mover.start();
        }
        if self.is_restored {
            self.prepare_key();
        }
    }

    fn try_to_sign(&mut self, path: PathBuf) {
        if let Err(error) = self.sign(&path) {
            tracing::warn!(path = %path.display(), ?error, "Could not sign the IGC log");
            self.failed.push(path);
        } else if let Some(mover) = &self.mover
            && let Some(name) = path.file_name()
        {
            mover.settle(name.to_string_lossy().into_owned());
        }
    }

    /// Replaces a complete file by its signed form. The file stays unsigned when its key is lost or when
    /// the signed form is not valid.
    ///
    /// # Errors
    ///
    /// Returns an error when another attempt can be successful.
    fn sign(&self, path: &Path) -> anyhow::Result<()> {
        let file = match File::open(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            file => file?,
        };
        // `file` holds the lock until the end of this function, so that the pilot cannot delete the file
        // before the replacement, which would then create it again.
        file.try_lock().context("failed to lock the file")?;
        // This reads the file by its path, because the pilot can have deleted it before the lock.
        let text = match std::fs::read(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            text => text?,
        };
        let Some(UnsignedIgcLog { key_id, text }) = UnsignedIgcLog::read(&text) else {
            return Ok(());
        };

        let keystore = &self.signing.keystore;
        let signature = keystore.sign(&key_id, &signed_message(&text))?;
        let Some((signature, certificates)) = signature.zip(keystore.certificates(&key_id)?) else {
            tracing::warn!(path = %path.display(), "IGC log stays unsigned without its key");
            return Ok(());
        };
        let signed = [text, g_records(&signature, &certificates).into_bytes()].concat();
        if let Err(error) = (self.signing.check_file)(&signed) {
            tracing::warn!(path = %path.display(), %error, "IGC log cannot have a valid signature");
            self.delete_key(&key_id);
            return Ok(());
        }
        self.replace_log(path, &file, &signed)?;
        tracing::info!(path = %path.display(), "IGC log signed");
        // The Flights page loads the list again after each update, also when the status is the same.
        self.status.send_modify(|_| ());
        Ok(())
    }

    /// Replaces a file by its signed form, which gets the modification time of the old one. The next app
    /// start continues the newest file, or uses its stop in flight.
    fn replace_log(&self, path: &Path, old: &File, signed: &[u8]) -> anyhow::Result<()> {
        let temporary = self.directory.join(TEMPORARY_FILE);
        let replace = || -> io::Result<()> {
            let mut file = File::create(&temporary)?;
            file.write_all(signed)?;
            file.set_modified(old.metadata()?.modified()?)?;
            // Without a sync, a power loss can leave an empty file with the final name.
            file.sync_all()?;
            std::fs::rename(&temporary, path)
        };
        let replaced = replace();
        if replaced.is_err() {
            // The open file of the present flight can need the space on a full disk.
            let _ = std::fs::remove_file(&temporary);
        }
        replaced.context("failed to replace the file")
    }

    /// Returns when the last hour of the waiting key begins, or in this hour when the key expires. Returns
    /// `None` after that, so that a failed attempt does not repeat without a pause.
    fn time_of_next_attempt(&self) -> Option<UtcDateTime> {
        let valid_until = lock(&self.waiting).as_ref()?.valid_until;
        let now = UtcDateTime::now();
        let times = [valid_until - RENEWAL_TIME, valid_until];
        times.into_iter().find(|time| *time > now)
    }

    /// Updates why no valid key waits in the status of the IGC log.
    fn publish_missing_key(&self) {
        let is_valid = |key: &WaitingKey| key.is_valid_for(Duration::ZERO);
        // The lock prevents that a file takes the key before the status changes.
        let waiting = lock(&self.waiting);
        let is_waiting = waiting.as_ref().is_some_and(is_valid);
        let missing_key = (!is_waiting).then(|| match self.attempt {
            Attempt::Running => MissingKey::Preparing,
            Attempt::Revoked => MissingKey::Revoked,
            Attempt::Failed => match *self.signing.network.borrow() {
                NetworkState::Unavailable | NetworkState::Unvalidated => MissingKey::NoInternet,
                NetworkState::Unknown | NetworkState::Validated => MissingKey::Failed,
            },
        });
        set_missing_key(&self.status, missing_key);
    }

    /// Creates a key when none waits, or when the waiting one needs a replacement.
    fn prepare_key(&mut self) {
        let is_good = |key: &WaitingKey| key.is_from_this_version && key.is_valid_for(RENEWAL_TIME);
        let is_ready = lock(&self.waiting).as_ref().is_some_and(is_good);
        if !is_ready {
            self.attempt = Attempt::Running;
            self.publish_missing_key();
            self.replace_key();
        }
        self.publish_missing_key();
        self.next_attempt = self.time_of_next_attempt();
    }

    /// Tries to create a key and to replace the waiting one.
    fn replace_key(&mut self) {
        let id = IgcKeyId::from_random(uuid::Uuid::new_v4().as_u64_pair().1);
        let is_waiting = self.create_key(&id).unwrap_or_else(|error| {
            tracing::warn!(?error, "Could not create a key for the next IGC file");
            self.attempt = match error.downcast_ref() {
                Some(VerifyError::Certificate {
                    error: CertificateError::Revoked,
                    ..
                }) => Attempt::Revoked,
                _ => Attempt::Failed,
            };
            false
        });
        if !is_waiting {
            self.delete_key(&id);
        }
    }

    /// Creates a key and replaces the waiting one. Returns `false` when the new key is not better.
    fn create_key(&self, id: &IgcKeyId) -> anyhow::Result<bool> {
        let keystore = &self.signing.keystore;
        keystore.create(id).context("failed to create the key")?;
        let certificates = keystore.certificates(id)?;
        let certificates = certificates.context("the new key does not exist")?;
        let valid_until = (self.signing.check_key)(&certificates, UtcDateTime::now())?;
        // Android certifies the keys of an app with the same certificates until they expire.
        let is_worse =
            |old: &WaitingKey| old.is_from_this_version && old.valid_until >= valid_until;
        if lock(&self.waiting).as_ref().is_some_and(is_worse) {
            tracing::info!("Kept the key for the next IGC file, because it expires last");
            return Ok(false);
        }

        let stored = format!("{}\n{}\n", id.as_str(), self.app_version);
        let stored = replace_file(&self.directory, WAITING_KEY_FILE, stored.as_bytes());
        stored.context("failed to store the ID of the key")?;
        let old = lock(&self.waiting).replace(WaitingKey {
            id: id.clone(),
            valid_until,
            is_from_this_version: true,
        });
        tracing::info!(%valid_until, "Key for the next IGC file is ready");
        if let Some(old) = old {
            self.delete_key(&old.id);
        }
        Ok(true)
    }

    fn delete_key(&self, id: &IgcKeyId) {
        if let Err(error) = self.signing.keystore.delete(id) {
            tracing::warn!(?error, "Could not delete a key for IGC files");
        }
    }

    /// Finds the files and the waiting key of an earlier app start, and deletes the keys that are not
    /// necessary.
    ///
    /// # Errors
    ///
    /// Returns an error when the keystore does not answer, or when the folder is not readable.
    fn restore(&mut self) -> anyhow::Result<()> {
        let KeyedLogs { logs, is_complete } = KeyedLogs::read(&self.directory)?;
        let waiting = self.restore_key(&logs)?;
        let ids = self.signing.keystore.ids()?;

        let mut necessary: Vec<_> = waiting.iter().map(|key| key.id.clone()).collect();
        for log in logs {
            if log.state == IgcSignatureState::Unsigned {
                self.failed.push(log.path);
            }
            if log.state != IgcSignatureState::Signed {
                necessary.push(log.key_id);
            }
        }
        *lock(&self.waiting) = waiting;

        if !is_complete {
            return Ok(());
        }
        // After a power loss, a file without its signature could otherwise come back when its key is already
        // deleted.
        if let Err(error) = ignore_missing(sync_directory(&self.directory)) {
            tracing::warn!(%error, "Could not sync the folder of the IGC logs");
            return Ok(());
        }
        for id in ids.iter().filter(|id| !necessary.contains(id)) {
            self.delete_key(id);
        }
        Ok(())
    }

    /// Returns the stored key when it is valid and when no file has it.
    fn restore_key(&self, logs: &[KeyedLog]) -> anyhow::Result<Option<WaitingKey>> {
        let Some((id, app_version)) = self.stored_key()? else {
            return Ok(None);
        };
        // The app can end after a file took the key and before the thread forgets it.
        if logs.iter().any(|log| log.key_id == id) {
            self.forget_stored_key(&id);
            return Ok(None);
        }
        let Some(certificates) = self.signing.keystore.certificates(&id)? else {
            return Ok(None);
        };
        match (self.signing.check_key)(&certificates, UtcDateTime::now()) {
            Ok(valid_until) => Ok(Some(WaitingKey {
                id,
                valid_until,
                is_from_this_version: app_version == self.app_version,
            })),
            Err(error) => {
                tracing::info!(%error, "Stored key for the next IGC file is not valid");
                Ok(None)
            }
        }
    }

    /// Returns the ID of the stored key and the version of the app that created it.
    fn stored_key(&self) -> io::Result<Option<(IgcKeyId, String)>> {
        let stored = match std::fs::read(self.directory.join(WAITING_KEY_FILE)) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            stored => stored?,
        };
        let stored = String::from_utf8_lossy(&stored);
        let mut lines = stored.lines();
        let id = lines.next().and_then(|id| id.parse().ok());
        Ok(id.zip(lines.next().map(str::to_owned)))
    }

    /// Deletes the stored ID of a key that a file has. The next app start must not use the key again, also
    /// when the pilot deletes the file.
    fn forget_stored_key(&self, taken: &IgcKeyId) {
        // The file can start while the thread already stores the ID of the next key.
        if !matches!(self.stored_key(), Ok(Some((id, _))) if id == *taken) {
            return;
        }
        if let Err(error) = std::fs::remove_file(self.directory.join(WAITING_KEY_FILE)) {
            tracing::warn!(%error, "Could not forget the key of the open IGC log");
        }
    }
}

/// The IGC files of the app that have a key.
struct KeyedLogs {
    logs: Vec<KeyedLog>,
    /// Whether all files were readable.
    is_complete: bool,
}

struct KeyedLog {
    path: PathBuf,
    key_id: IgcKeyId,
    state: IgcSignatureState,
}

impl KeyedLogs {
    /// Reads the files with any serial ID.
    fn read(directory: &Path) -> io::Result<Self> {
        let mut keyed = Self {
            logs: Vec::new(),
            is_complete: true,
        };
        let entries = match std::fs::read_dir(directory) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(keyed),
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            if igc_log_date(&entry.file_name().to_string_lossy()).is_none() {
                continue;
            }
            let path = entry.path();
            match KeyedLog::read(&path) {
                Ok(log) => keyed.logs.extend(log),
                // The file moved or the pilot deleted it.
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => {
                    tracing::warn!(path = %path.display(), %error, "Could not read the key of an IGC log");
                    keyed.is_complete = false;
                }
            }
        }
        Ok(keyed)
    }
}

impl KeyedLog {
    /// Reads only the header and the end, because a folder can have many large files. Returns `None` for
    /// a file without a key.
    fn read(path: &Path) -> io::Result<Option<Self>> {
        let mut file = BufReader::new(File::open(path)?);
        let Some(key_id) = read_key_id(&mut file)? else {
            return Ok(None);
        };
        let length = file.get_ref().metadata()?.len();
        file.seek(SeekFrom::Start(length.saturating_sub(TAIL_LENGTH)))?;
        let mut tail = Vec::new();
        file.read_to_end(&mut tail)?;
        Ok(Some(Self {
            path: path.to_owned(),
            key_id,
            state: IgcSignatureState::read(&tail),
        }))
    }
}

/// Returns the ID of the key in the header of an IGC file.
fn read_key_id(file: impl BufRead) -> io::Result<Option<IgcKeyId>> {
    for line in file.split(b'\n') {
        let line = line?;
        let id = IgcKeyId::from_line(&line);
        if id.is_some() || line.starts_with(b"B") {
            return Ok(id);
        }
    }
    Ok(None)
}
