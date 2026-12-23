//! Keeps a key ready that signs the next IGC file on Android.
//!
//! A thread of its own owns the keys, because the creation of a key can take about 20 s. The thread that
//! stores the IGC files only takes the **waiting key** when a file starts, and never waits for a new one.

use super::replace_file;
use crate::connectivity::NetworkState;
use anyhow::Context as _;
use std::fs::File;
use std::io::{self, BufRead as _, BufReader, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use time::UtcDateTime;
use tokio::sync::watch;
use updraft_core::{IgcKeyId, igc_log_date};
use updraft_igc_signature::VerifyError;

#[cfg(target_os = "android")]
mod phone;
#[cfg(test)]
mod tests;

/// The name of the file with the ID of the waiting key, in the folder of the IGC files. The second line
/// is the version of the app that created the key.
const WAITING_KEY_FILE: &str = "signing-key";

/// The app replaces a waiting key when its certificates expire in less than this time.
const RENEWAL_TIME: Duration = Duration::from_secs(60 * 60);

/// The keys in the secure hardware of the phone. Tests replace it with generated keys.
///
/// An error means that the answer is not known. The caller can try again later.
pub trait Keystore: Send {
    fn create(&self, id: &IgcKeyId) -> anyhow::Result<()>;

    /// Returns the certificates in DER form, from the one of the key to the one below the root. Returns
    /// `None` when the key does not exist.
    fn certificates(&self, id: &IgcKeyId) -> anyhow::Result<Option<Vec<Vec<u8>>>>;

    /// Deletes a key. A missing key is no error.
    fn delete(&self, id: &IgcKeyId) -> anyhow::Result<()>;
}

/// The keys of the phone and the rules of the verifier for them.
pub struct Signing {
    pub keystore: Box<dyn Keystore>,
    /// Checks the certificates of a key at a time, and returns when they expire.
    pub check_key: fn(&[Vec<u8>], UtcDateTime) -> Result<UtcDateTime, VerifyError>,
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
    /// A file has this waiting key now.
    KeyTaken(IgcKeyId),
    /// The phone could be able to create a key now.
    TryAgain,
}

/// Gives keys to new files, and tells the thread of the keys what happened.
#[derive(Clone)]
pub struct Signer {
    waiting: Arc<Mutex<Option<WaitingKey>>>,
    commands: mpsc::Sender<Command>,
}

impl Signer {
    /// Starts the thread, which prepares a key immediately.
    ///
    /// `app_version` is the version and the commit of the app. A key of another version is replaced.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    pub fn spawn(signing: Signing, directory: PathBuf, app_version: String) -> io::Result<Self> {
        let (commands, receiver) = mpsc::channel();
        let waiting = Arc::<Mutex<_>>::default();
        let worker = Worker {
            signing,
            directory,
            app_version,
            waiting: waiting.clone(),
            is_restored: false,
        };
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("igc-signature".to_owned())
            .spawn(move || span.in_scope(|| worker.run(&receiver)))?;
        Ok(Self { waiting, commands })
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
            let _ = self.commands.send(Command::KeyTaken(id));
        }
        Ok(file)
    }

    /// Creates or replaces the waiting key if this is necessary. The last attempt could have failed.
    pub fn try_again(&self) {
        let _ = self.commands.send(Command::TryAgain);
    }

    /// Tries again each time when Android confirms the internet access of a network.
    pub fn follow_network(self, mut network: watch::Receiver<NetworkState>) {
        tauri::async_runtime::spawn(async move {
            while network.changed().await.is_ok() {
                if *network.borrow_and_update() == NetworkState::Validated {
                    self.try_again();
                }
            }
        });
    }
}

fn lock(waiting: &Mutex<Option<WaitingKey>>) -> MutexGuard<'_, Option<WaitingKey>> {
    waiting.lock().expect("no code panics with this lock")
}

struct Worker {
    signing: Signing,
    directory: PathBuf,
    app_version: String,
    waiting: Arc<Mutex<Option<WaitingKey>>>,
    /// Whether [`Self::restore()`] was successful.
    is_restored: bool,
}

impl Worker {
    fn run(mut self, receiver: &mpsc::Receiver<Command>) {
        self.prepare_key();
        loop {
            let received = match self.time_to_renewal() {
                Some(time) => receiver.recv_timeout(time),
                None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match received {
                Ok(Command::KeyTaken(id)) => self.forget_stored_key(&id),
                Ok(Command::TryAgain) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.prepare_key();
        }
    }

    /// Returns the time until the last hour of the waiting key begins. Returns `None` when it has already
    /// begun, so that a failed attempt does not repeat without a pause.
    fn time_to_renewal(&self) -> Option<Duration> {
        let valid_until = lock(&self.waiting).as_ref()?.valid_until;
        let time = valid_until - RENEWAL_TIME - UtcDateTime::now();
        Duration::try_from(time).ok()
    }

    /// Creates a key when none waits, or when the waiting one needs a replacement.
    fn prepare_key(&mut self) {
        if !self.is_restored {
            // A new key would replace a stored one that is perhaps still valid.
            if let Err(error) = self.restore() {
                tracing::warn!(?error, "Could not read the key for the next IGC file");
                return;
            }
            self.is_restored = true;
        }
        let is_good = |key: &WaitingKey| key.is_from_this_version && key.is_valid_for(RENEWAL_TIME);
        if lock(&self.waiting).as_ref().is_some_and(is_good) {
            return;
        }
        let id = IgcKeyId::from_random(uuid::Uuid::new_v4().as_u64_pair().1);
        let is_waiting = self.create_key(&id).unwrap_or_else(|error| {
            tracing::warn!(?error, "Could not create a key for the next IGC file");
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

    /// Uses the stored key of an earlier app start again when it is valid and when no file has it.
    fn restore(&self) -> anyhow::Result<()> {
        let Some((id, app_version)) = self.stored_key()? else {
            return Ok(());
        };
        // The app can end after a file took the key and before the thread forgets it.
        if used_keys(&self.directory)?.contains(&id) {
            self.forget_stored_key(&id);
            return Ok(());
        }
        let Some(certificates) = self.signing.keystore.certificates(&id)? else {
            return Ok(());
        };
        match (self.signing.check_key)(&certificates, UtcDateTime::now()) {
            Ok(valid_until) => {
                *lock(&self.waiting) = Some(WaitingKey {
                    id,
                    valid_until,
                    is_from_this_version: app_version == self.app_version,
                });
            }
            Err(error) => tracing::info!(%error, "Stored key for the next IGC file is not valid"),
        }
        Ok(())
    }

    /// Returns the ID of the stored key and the version of the app that created it.
    fn stored_key(&self) -> io::Result<Option<(IgcKeyId, String)>> {
        let stored = match std::fs::read(self.directory.join(WAITING_KEY_FILE)) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            stored => stored?,
        };
        let stored = String::from_utf8_lossy(&stored);
        let mut lines = stored.lines();
        let id = lines.next().and_then(|id| id.try_into().ok());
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

/// Returns the IDs of the keys in all IGC files of the app. It ignores a file that is not readable.
fn used_keys(directory: &Path) -> io::Result<Vec<IgcKeyId>> {
    let mut keys = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        if igc_log_date(&entry.file_name().to_string_lossy()).is_none() {
            continue;
        }
        let path = entry.path();
        match key_id(&path) {
            Ok(id) => keys.extend(id),
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "Could not read the key of an IGC log");
            }
        }
    }
    Ok(keys)
}

/// Returns the ID of the key in the header of an IGC file.
fn key_id(path: &Path) -> io::Result<Option<IgcKeyId>> {
    for line in BufReader::new(File::open(path)?).split(b'\n') {
        let line = line?;
        let id = IgcKeyId::from_line(&line);
        if id.is_some() || line.starts_with(b"B") {
            return Ok(id);
        }
    }
    Ok(None)
}
