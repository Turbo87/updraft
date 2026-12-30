//! Stores the IGC files of normal mode.
//!
//! A background thread owns the files. The driver sends the text to it through an unbounded queue,
//! so a slow disk does not delay normal mode.

use crate::connectivity::NetworkState;
use crate::driver::DriverHandle;
use crate::public_folder::{self, FileFolders, PublicFolder};
use anyhow::Context as _;
use mover::LogMover;
use serde::Serialize;
use signature::{Signer, Signing};
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read as _, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant, SystemTime};
use tauri::{Manager as _, PackageInfo};
use tempfile::NamedTempFile;
use tokio::sync::{oneshot, watch};
use updraft_core::{
    EnableIgcLog, EndLandedIgcLog, IgcFlightTimes, IgcKeyId, IgcLogFile, IgcLogStart, IgcLogWrite,
    IgcRecorder, IgcSerialId, IgcSignatureState, IgcSource, LastIgcLog, UtcInstant, igc_log_date,
};

pub mod commands;
mod mover;
mod signature;
#[cfg(test)]
pub(crate) mod tests;

/// The time between two syncs of the open file, and between two attempts after an error.
///
/// A power loss deletes the part of the flight after the last sync.
const SYNC_INTERVAL: Duration = Duration::from_secs(10);

/// The longest time that an app exit waits for the driver, and then for the last write and its signature.
const EXIT_TIMEOUT: Duration = Duration::from_secs(2);

/// The size limit for a public file that the app reads, in bytes.
///
/// A flight of 24 h has about 5 MB. The rest is for the lines that other programs add. Without a limit, a
/// file of another app could use all memory during a flight.
const PUBLIC_SIZE_LIMIT: u64 = 32_000_000;

/// The number of public files that an app start reads at most. Other apps can add any number of unusable
/// files, and the app start waits for this.
const PUBLIC_READ_LIMIT: usize = 10;

/// The name of the file with the serial ID, in the folder of the IGC files.
const SERIAL_ID_FILE: &str = "serial-id";

/// Starts the thread that stores the IGC files, and on Android the one for their keys. Returns the
/// input that enables the IGC log in the core.
///
/// # Errors
///
/// Returns an error when the operating system cannot start a thread.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
    network: watch::Receiver<NetworkState>,
) -> io::Result<(EnableIgcLog, IgcLogWriter)> {
    // Android never backs up this folder or copies it to another phone.
    #[cfg(target_os = "android")]
    let data_directory = &data_directory.join("no_backup");
    let directory = data_directory.join("igc-logs");
    let recorder = IgcRecorder {
        serial_id: serial_id(&directory),
        app_version: version_with_commit(app.package_info(), option_env!("UPDRAFT_COMMIT")),
        source: source(app),
    };
    #[cfg(target_os = "android")]
    let signing = Some(Signing::on_phone(app.handle().clone(), network.clone()));
    #[cfg(not(target_os = "android"))]
    let signing = None;
    let folders = FileFolders {
        private: directory,
        public: public_folder::of_app(app.handle(), "flights"),
    };
    let (igc_log, writer) = start(folders, recorder, signing)?;
    if let Some(signer) = writer.signer.clone() {
        signer.follow_network(network);
    }
    app.manage(commands::IgcLogSubscriptions::new(writer.status()));
    app.manage(writer.clone());
    Ok((igc_log, writer))
}

/// Returns the version of the app with the commit as build metadata.
///
/// A version that already has build metadata stays as it is, because the nightly workflow puts the
/// commit there.
fn version_with_commit(package: &PackageInfo, commit: Option<&str>) -> String {
    let version = &package.version;
    match commit {
        Some(commit) if version.build.is_empty() => format!("{version}+{commit}"),
        _ => version.to_string(),
    }
}

/// Desktop has no internal sensors, so its logs have the data of the navigation sources.
#[cfg(not(target_os = "android"))]
fn source<R: tauri::Runtime>(_app: &tauri::App<R>) -> IgcSource {
    IgcSource::Navigation
}

/// Returns the internal GNSS with the names for the header. A missing name does not prevent the log.
///
/// Without an answer from the phone, the header shows no barometer, although the records can have its
/// values.
#[cfg(target_os = "android")]
fn source<R: tauri::Runtime>(app: &tauri::App<R>) -> IgcSource {
    use tauri_plugin_updraft::UpdraftMobileExt as _;

    let (phone, receiver, barometer) = match app.updraft_mobile().phone_info() {
        Ok(info) => {
            let phone = format!("{} {}", info.manufacturer, info.model);
            // The IGC specification also wants the maximum altitude, but Android does not supply it.
            let barometer = info.barometer;
            let barometer = barometer.map(|it| format!("{},{}", it.manufacturer, it.name));
            (phone, info.gnss_receiver.unwrap_or_default(), barometer)
        }
        Err(error) => {
            tracing::warn!(%error, "Could not read the names of the phone for the IGC log");
            Default::default()
        }
    };
    IgcSource::InternalGnss {
        phone,
        receiver,
        barometer,
    }
}

/// Ends the open log before the app exits when the glider is on the ground.
///
/// This only queues the end. [`IgcLogWriter::flush_before_exit()`] stores it.
pub async fn end_after_landing(driver: &DriverHandle) {
    let ended = tokio::time::timeout(EXIT_TIMEOUT, driver.send(EndLandedIgcLog)).await;
    if !matches!(ended, Ok(Ok(()))) {
        tracing::warn!("Driver did not end the IGC log before the exit");
    }
}

/// Starts the threads, with the newest file when an earlier app start did not end it.
///
/// The files get keys only with `signing`, and they move only when there is a public folder and `signing`.
fn start(
    folders: FileFolders,
    recorder: IgcRecorder,
    signing: Option<Signing>,
) -> io::Result<(EnableIgcLog, IgcLogWriter)> {
    let (last_log, open_log) = last_log(&folders, &recorder.serial_id).unzip();
    let open_log = open_log.flatten();
    let mover = folders.public.clone().map(|public| {
        let earlier = closed_logs(&folders.private, open_log.as_ref());
        LogMover::spawn(folders.clone(), public, recorder.serial_id.clone(), earlier)
    });
    let mover = mover.transpose()?;
    let app_version = recorder.app_version.clone();
    let signer = signing.map(|signing| {
        let directory = folders.private.clone();
        Signer::spawn(signing, directory, app_version, mover.clone())
    });
    let signer = signer.transpose()?;
    let writer = IgcLogWriter::spawn(folders, open_log, signer, mover, SYNC_INTERVAL)?;
    Ok((EnableIgcLog { recorder, last_log }, writer))
}

/// Returns the names of all IGC files of the app except the open one.
///
/// An error only means that these files move after a later app start.
fn closed_logs(directory: &Path, open_log: Option<&Log>) -> Vec<String> {
    let names = file_names(directory).unwrap_or_else(|error| {
        tracing::warn!(%error, "Could not list the IGC logs of earlier app starts");
        Vec::new()
    });
    let open_name = open_log.and_then(Log::name);
    let is_closed = |name: &String| igc_log_date(name).is_some() && open_name != Some(name);
    names.into_iter().filter(is_closed).collect()
}

/// The newest file of an earlier app start.
struct NewestLog {
    modified: SystemTime,
    /// `None` when the file does not affect the next one, or when it is not usable. The [`Log`] is only there
    /// for a file without an end.
    log: Option<(LastIgcLog, Option<Log>)>,
}

/// Reads the newest file, and opens it for more text when it has no end.
///
/// The app never continues a public file, so it reads one only for a stop in flight or a landing. An error
/// only means that the next flight gets a new file.
fn last_log(folders: &FileFolders, serial_id: &IgcSerialId) -> Option<(LastIgcLog, Option<Log>)> {
    let private = open_newest_log(&folders.private, serial_id);
    let is_open = |newest: &NewestLog| matches!(newest.log, Some((_, Some(_))));
    let public = match &folders.public {
        Some(public) if !private.as_ref().is_some_and(is_open) => {
            let after = private.as_ref().map(|newest| newest.modified);
            newest_public_log(public, serial_id, after)
        }
        _ => None,
    };
    public.or(private)?.log
}

/// Reads the newest private file.
fn open_newest_log(directory: &Path, serial_id: &IgcSerialId) -> Option<NewestLog> {
    let (modified, path) = match newest_log(directory, serial_id) {
        Ok(newest) => newest?,
        Err(error) => {
            tracing::warn!(%error, "Could not look for an open IGC log");
            return None;
        }
    };
    match open_log(&path) {
        Ok(log) => {
            if log.as_ref().is_some_and(|(_, open_log)| open_log.is_some()) {
                tracing::info!(path = %path.display(), "Continuing the IGC log");
            }
            Some(NewestLog { modified, log })
        }
        Err(error) => {
            tracing::warn!(path = %path.display(), ?error, "Could not continue the IGC log");
            // An older stop in flight does not apply after this file.
            Some(NewestLog {
                modified,
                log: None,
            })
        }
    }
}

/// Reads the newest public file that has an end and changed later than `after`.
///
/// This ignores the files without an end and the unusable ones.
fn newest_public_log(
    public: &PublicFolder,
    serial_id: &IgcSerialId,
    after: Option<SystemTime>,
) -> Option<NewestLog> {
    let files = public.files().unwrap_or_else(|error| {
        tracing::warn!(?error, "Could not look for a public IGC log");
        Vec::new()
    });
    let logs = files.into_iter();
    let logs = logs.filter(|file| serial_id.is_log_name(&file.name));
    let logs = logs.map(|file| (file.modified, file.name));
    let mut logs: Vec<_> = logs
        .filter(|(modified, _)| Some(*modified) > after)
        .collect();
    logs.sort_by(|a, b| b.cmp(a));
    logs.into_iter()
        .take(PUBLIC_READ_LIMIT)
        .find_map(|(modified, name)| {
            let text = public.read(&name, PUBLIC_SIZE_LIMIT);
            match text.and_then(read_last_log) {
                Ok((Some(log), _)) if log.is_open() => None,
                Ok((log, _)) => Some(NewestLog {
                    modified,
                    log: log.map(|log| (log, None)),
                }),
                Err(error) => {
                    tracing::warn!(name, ?error, "Ignoring an unusable public IGC log");
                    None
                }
            }
        })
}

/// Returns the last written IGC file with this serial ID, and its modification time.
///
/// The dates in the names do not show it, because a flight simulator can have any date.
fn newest_log(
    directory: &Path,
    serial_id: &IgcSerialId,
) -> io::Result<Option<(SystemTime, PathBuf)>> {
    let entries = match std::fs::read_dir(directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        entries => entries?,
    };
    let mut newest = None;
    for entry in entries {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        if !name.is_some_and(|name| serial_id.is_log_name(name)) {
            continue;
        }
        let metadata = std::fs::metadata(&path)?;
        // Another app instance creates an empty file before it can lock it.
        if metadata.len() > 0 {
            newest = newest.max(Some((metadata.modified()?, path)));
        }
    }
    Ok(newest)
}

/// Opens and locks a file. Returns `None` when the core does not need its content.
///
/// The [`Log`] is only there for a file without an end. This does not change the file. The first
/// append removes an incomplete last line.
///
/// # Errors
///
/// Returns an error when the file cannot be read and written, when another app instance writes it, or
/// when the core cannot continue it.
fn open_log(path: &Path) -> anyhow::Result<Option<(LastIgcLog, Option<Log>)>> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    file.try_lock()?;
    let mut text = Vec::new();
    file.read_to_end(&mut text)?;

    let (last_log, text) = read_last_log(text)?;
    let Some(last_log) = last_log else {
        return Ok(None);
    };
    if !last_log.is_open() {
        return Ok(Some((last_log, None)));
    }
    let length = text.len() as u64;
    let times = IgcFlightTimes::read(text).context("the file has no flight times")?;
    let name = path.file_name().context("the path has no file name")?;
    let target = Target::Existing {
        name: name.to_string_lossy().into_owned(),
        file: LogFile::existing(file, length),
    };
    Ok(Some((last_log, Some(Log::new(target, times.takeoff)))))
}

/// Reads the complete lines of a file, and returns them with their content. The content is `None` when the
/// file ends with a landing or a long pause.
///
/// # Errors
///
/// Returns an error when the app can never continue the file.
fn read_last_log(mut text: Vec<u8>) -> anyhow::Result<(Option<LastIgcLog>, Vec<u8>)> {
    let line_end = text.windows(2).rposition(|bytes| bytes == b"\r\n");
    let incomplete_line = text.split_off(line_end.map_or(0, |index| index + 2));
    let is_changed = incomplete_line.contains(&b'\n');
    anyhow::ensure!(!is_changed, "another program changed the line ends");
    Ok((LastIgcLog::read(text.clone())?, text))
}

/// An IGC file that the app does not write now.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct StoredLog {
    pub name: String,
    /// The start of the UTC date in the name, in Unix milliseconds.
    pub date: i64,
    /// `None` when the file is unreadable or has no usable fix.
    pub flight: Option<StoredFlight>,
    /// Whether the file has a signature. The list does not check if it is valid.
    pub signed: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct StoredFlight {
    /// The takeoff in Unix milliseconds, or the first fix of a file without a takeoff.
    pub takeoff: i64,
    /// The duration in seconds.
    pub duration: u64,
}

/// Lists the IGC files of the app with any serial ID, newest flight first.
///
/// `open_log` is the name of the file that the app writes now. The list does not contain it. A public file
/// above the size limit has no flight.
fn list_logs(folders: &FileFolders, open_log: Option<&str>) -> io::Result<Vec<StoredLog>> {
    let mut logs = Vec::new();
    for file in folders.readable_files()? {
        let name = file.name;
        let Some(date) = igc_log_date(&name).filter(|_| open_log != Some(&name)) else {
            continue;
        };
        // Another app instance has just created an empty file.
        if file.size == 0 {
            continue;
        }
        // On Windows, the file of another app instance is not readable.
        let text = folders.read(&name, PUBLIC_SIZE_LIMIT);
        let text = text.inspect_err(|error| {
            tracing::debug!(name, %error, "Could not read an IGC log for the list");
        });
        let text = text.unwrap_or_default();
        logs.push(StoredLog {
            signed: IgcSignatureState::read(&text) == IgcSignatureState::Signed,
            flight: stored_flight(text),
            date: date.unix_milliseconds(),
            name,
        });
    }
    let start = |log: &StoredLog| log.flight.as_ref().map_or(log.date, |it| it.takeoff);
    logs.sort_by(|a, b| (start(b), &b.name).cmp(&(start(a), &a.name)));
    Ok(logs)
}

fn stored_flight(text: Vec<u8>) -> Option<StoredFlight> {
    let times = IgcFlightTimes::read(text)?;
    Some(StoredFlight {
        takeoff: times.takeoff.unix_milliseconds(),
        duration: times.duration.as_secs(),
    })
}

/// Deletes a file from both folders unless this or another app instance writes it.
///
/// The other instance would write the rest of its flight into a deleted file without an error. A public
/// file with other content stays.
fn delete_log(folders: &FileFolders, name: &str) -> anyhow::Result<()> {
    let lock = folders.lock(name).context("could not lock the file")?;
    folders.remove(name, lock)
}

/// Returns the stored serial ID, or stores a new one.
///
/// When the ID cannot be stored, it is valid until the app exits.
fn serial_id(directory: &Path) -> IgcSerialId {
    let path = directory.join(SERIAL_ID_FILE);
    let new = IgcSerialId::from_random(uuid::Uuid::new_v4().as_u64_pair().1);
    match std::fs::read(&path) {
        Ok(stored) => match String::from_utf8_lossy(&stored).into_owned().try_into() {
            Ok(id) => return id,
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "Replacing the IGC serial ID");
            }
        },
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            tracing::error!(path = %path.display(), %error, "Could not read the IGC serial ID");
            return new;
        }
    }
    if let Err(error) = replace_file(directory, SERIAL_ID_FILE, new.as_str().as_bytes()) {
        tracing::error!(path = %path.display(), %error, "Could not store the IGC serial ID");
    }
    new
}

/// Creates or replaces a small file in the folder of the IGC files, and creates the folder if necessary.
fn replace_file(directory: &Path, name: &str, content: &[u8]) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let mut temporary = NamedTempFile::new_in(directory)?;
    temporary.write_all(content)?;
    // Without a sync, a power loss can leave an empty file with the final name.
    temporary.as_file().sync_all()?;
    let path = directory.join(name);
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

/// What the file thread stores at the moment, and why new files stay unsigned.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgcLogStatus {
    pub open_log: Option<OpenLogStatus>,
    /// Whether the last attempt to store text failed. The thread tries again every 10 s.
    pub write_failed: bool,
    /// Why no valid key waits for the next file. It is `None` while a key waits, and always on desktop.
    pub missing_key: Option<MissingKey>,
}

/// Why new files stay unsigned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MissingKey {
    /// The app creates a key now.
    Preparing,
    /// The last attempt failed. Android reports no network, or did not confirm its internet access.
    NoInternet,
    /// Google has revoked the certificates of the phone.
    Revoked,
    /// The last attempt failed for another reason.
    Failed,
}

/// The log of the present flight.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OpenLogStatus {
    /// The name of the file. It is `None` until the thread can create the file. The webview does not
    /// need it.
    #[serde(skip)]
    pub name: Option<String>,
    /// The takeoff in Unix milliseconds, or the first fix when the app did not see the takeoff.
    pub takeoff: i64,
}

enum Command {
    Write(IgcLogWrite),
    /// Store and sync all text that is already in the queue.
    Flush(oneshot::Sender<()>),
}

/// Sends the text of the IGC files to the thread that stores them.
#[derive(Clone)]
pub struct IgcLogWriter {
    folders: FileFolders,
    commands: mpsc::Sender<Command>,
    status: watch::Receiver<IgcLogStatus>,
    signer: Option<Signer>,
    mover: Option<LogMover>,
}

impl IgcLogWriter {
    /// Starts the thread. The first writes belong to `open_log` if there is one.
    fn spawn(
        folders: FileFolders,
        open_log: Option<Log>,
        signer: Option<Signer>,
        mover: Option<LogMover>,
        sync_interval: Duration,
    ) -> io::Result<Self> {
        let (commands, receiver) = mpsc::channel();
        let publisher = signer.as_ref().map(|signer| signer.status.clone());
        let publisher = publisher.unwrap_or_default();
        let status = publisher.subscribe();
        let worker = Worker {
            folders: folders.clone(),
            signer: signer.clone(),
            sync_interval,
            next_sync: Instant::now(),
            logs: open_log.into_iter().collect(),
            has_failed: false,
            status: publisher,
        };
        // The status is correct before the first command.
        worker.publish_status();
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("igc-log".to_owned())
            .spawn(move || span.in_scope(|| worker.run(&receiver)))?;
        Ok(Self {
            folders,
            commands,
            status,
            signer,
            mover,
        })
    }

    /// Returns the status, which changes when a log starts or ends, when an attempt to store it fails or
    /// succeeds again, or when the reason for a missing key changes. A new signature gives an update
    /// without a change.
    pub fn status(&self) -> watch::Receiver<IgcLogStatus> {
        self.status.clone()
    }

    /// Repeats the signatures that failed, and prepares a key for the next file if necessary. Call this when
    /// the pilot returns to the app.
    ///
    /// The keystore works only while the app has a window.
    #[cfg(target_os = "android")]
    pub fn resume(&self) {
        if let Some(signer) = &self.signer {
            signer.try_again();
        }
    }

    /// Reads a log from the private folder, or from the public one.
    ///
    /// # Errors
    ///
    /// Returns an error for the name of any other file, and when the log is missing or not readable. A
    /// public file above the size limit is also an error.
    pub fn read_log(&self, name: &str) -> anyhow::Result<Vec<u8>> {
        check_name(name)?;
        self.folders.read(name, PUBLIC_SIZE_LIMIT)
    }

    /// Queues a write. This does not wait for the disk.
    pub fn write(&self, write: IgcLogWrite) {
        let _ = self.commands.send(Command::Write(write));
    }

    /// Stores the queued text and signs the complete files before the app exits.
    ///
    /// This waits at most 2 s, so a slow disk or a slow keystore does not stop the exit.
    pub async fn flush_before_exit(&self) {
        let deadline = tokio::time::Instant::now() + EXIT_TIMEOUT;
        let (done, flushed) = oneshot::channel();
        let _ = self.commands.send(Command::Flush(done));
        if tokio::time::timeout_at(deadline, flushed).await.is_err() {
            tracing::warn!("IGC log was not stored completely before the exit");
            return;
        }
        let Some(signer) = &self.signer else {
            return;
        };
        let signed = signer.wait_for_signatures();
        if tokio::time::timeout_at(deadline, signed).await.is_err() {
            tracing::warn!("IGC log was not signed before the exit");
        }
    }
}

/// Rejects the name of any other file, because it could be a path to another folder.
fn check_name(name: &str) -> anyhow::Result<()> {
    let is_log = igc_log_date(name).is_some();
    anyhow::ensure!(is_log, "this is not the name of an IGC log");
    Ok(())
}

struct Worker {
    folders: FileFolders,
    signer: Option<Signer>,
    sync_interval: Duration,
    next_sync: Instant,
    /// The logs with text that is not stored yet, and the open log. The oldest log is first.
    logs: VecDeque<Log>,
    /// Whether the last attempt failed. The worker then waits for the next sync.
    has_failed: bool,
    status: watch::Sender<IgcLogStatus>,
}

/// An IGC log that is not completely stored.
#[derive(Debug)]
struct Log {
    target: Target,
    /// The takeoff, or the first fix when the app did not see the takeoff.
    takeoff: UtcInstant,
    /// The text that is not in the file.
    unstored: String,
    is_complete: bool,
}

/// The file of a [`Log`].
#[derive(Debug)]
enum Target {
    /// The file does not exist yet.
    New(Box<IgcLogStart>),
    Existing {
        name: String,
        file: LogFile<File>,
    },
}

impl Log {
    fn new(target: Target, takeoff: UtcInstant) -> Self {
        Self {
            target,
            takeoff,
            unstored: String::new(),
            is_complete: false,
        }
    }

    /// Returns the name of the file, or `None` when it does not exist yet.
    fn name(&self) -> Option<&String> {
        match &self.target {
            Target::New(_) => None,
            Target::Existing { name, .. } => Some(name),
        }
    }
}

impl Worker {
    fn run(mut self, receiver: &mpsc::Receiver<Command>) {
        loop {
            let received = if self.logs.is_empty() {
                receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                receiver.recv_timeout(self.next_sync.saturating_duration_since(Instant::now()))
            };
            match received {
                Ok(Command::Write(write)) => self.write(write),
                Ok(Command::Flush(done)) => {
                    self.store(true);
                    let _ = done.send(());
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if Instant::now() >= self.next_sync {
                self.store(true);
            }
            self.publish_status();
        }
        self.store(true);
    }

    fn write(&mut self, write: IgcLogWrite) {
        match write {
            IgcLogWrite::Start(start) => {
                let takeoff = start.takeoff();
                self.logs.push_back(Log::new(Target::New(start), takeoff));
            }
            IgcLogWrite::Append(text) => {
                if let Some(log) = self.logs.back_mut() {
                    log.unstored += &text;
                }
            }
            IgcLogWrite::End => {
                if let Some(log) = self.logs.back_mut() {
                    log.is_complete = true;
                }
            }
        }
        if !self.has_failed {
            self.store(false);
        }
    }

    fn publish_status(&self) {
        let open_log = self.logs.back().filter(|log| !log.is_complete);
        let open_log = open_log.map(|log| OpenLogStatus {
            name: log.name().cloned(),
            takeoff: log.takeoff.unix_milliseconds(),
        });
        // The thread for the signatures changes the other field.
        self.status.send_if_modified(|status| {
            let is_modified = status.open_log != open_log || status.write_failed != self.has_failed;
            status.open_log = open_log;
            status.write_failed = self.has_failed;
            is_modified
        });
    }

    /// Stores all text. Logs only the first failure of a series and the next success, because the
    /// core gives text each second.
    fn store(&mut self, sync: bool) {
        if sync {
            self.next_sync = Instant::now() + self.sync_interval;
        }
        let result = self.store_logs(sync);
        match (&result, self.has_failed) {
            (Err(error), false) => tracing::error!(?error, "Could not store the IGC log"),
            (Ok(()), true) => tracing::info!("Resumed storing the IGC log"),
            _ => {}
        }
        self.has_failed = result.is_err();
    }

    /// Stores the logs in their order, so that the first flight of the day gets the lowest number.
    ///
    /// This always syncs a new file and a complete log.
    fn store_logs(&mut self, sync: bool) -> anyhow::Result<()> {
        while let Some(log) = self.logs.front_mut() {
            let mut must_sync = sync || log.is_complete;
            if let Target::New(start) = &log.target {
                let directory = &self.folders.private;
                let names = file_names(directory).context("failed to list the folder")?;
                // The names of a moved file are known before the private file is gone.
                let public = self.folders.public.as_ref();
                let public = public.map(PublicFolder::known_names).unwrap_or_default();
                let create = |key: Option<&_>| {
                    let all_names = [&names[..], &public].concat();
                    match create(directory, start, all_names, key)? {
                        // Any app can create a public file with the highest number.
                        None if !public.is_empty() => create(directory, start, names, key),
                        created => Ok(created),
                    }
                };
                let created = match &self.signer {
                    Some(signer) => signer.create_file(create),
                    None => create(None),
                };
                let created = created.context("failed to create the file")?;
                let Some((file, IgcLogFile { name, text })) = created else {
                    tracing::error!("Dropped an IGC log, because the day has 99 flights");
                    self.logs.pop_front();
                    continue;
                };
                log.unstored.insert_str(0, &text);
                let file = LogFile::new(file);
                log.target = Target::Existing { name, file };
                must_sync = true;
            }
            let Target::Existing { name, file } = &mut log.target else {
                unreachable!("the file exists now");
            };
            file.append(log.unstored.as_bytes())
                .context("failed to write the file")?;
            log.unstored.clear();
            if must_sync {
                file.file.sync().context("failed to sync the file")?;
            }
            if !log.is_complete {
                break;
            }
            let path = self.folders.private.join(name);
            // This closes the file and releases its lock.
            self.logs.pop_front();
            if let Some(signer) = &self.signer {
                signer.sign(path);
            }
        }
        Ok(())
    }
}

/// Returns the names of the files in the folder, and creates the folder if necessary.
fn file_names(directory: &Path) -> io::Result<Vec<String>> {
    std::fs::create_dir_all(directory)?;
    let names = std::fs::read_dir(directory)?
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
    names.collect()
}

/// Creates the file with the next flight number. Returns it with its name and the text for its start.
///
/// `names` has the names in the folder. A second app instance can create a file in the meantime, so
/// a name that exists gives the next number. `key` signs the file after its end. Returns `None` after
/// the last number.
fn create(
    directory: &Path,
    start: &IgcLogStart,
    mut names: Vec<String>,
    key: Option<&IgcKeyId>,
) -> io::Result<Option<(File, IgcLogFile)>> {
    while let Some(file) = start.file(names.iter().map(String::as_str), key) {
        let path = directory.join(&file.name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(created) => {
                tracing::info!(path = %path.display(), "IGC log started");
                // The lock prevents that another app instance continues this file. A file system
                // without locks still stores the flight.
                if let Err(error) = created.try_lock() {
                    tracing::warn!(path = %path.display(), %error, "Could not lock the IGC log");
                }
                return Ok(Some((created, file)));
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => names.push(file.name),
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// The operations of a file that [`LogFile`] needs. Tests replace it with a file on a full disk.
trait Storage: Write + Seek {
    fn set_len(&mut self, length: u64) -> io::Result<()>;
    fn sync(&mut self) -> io::Result<()>;
}

impl Storage for File {
    fn set_len(&mut self, length: u64) -> io::Result<()> {
        File::set_len(self, length)
    }

    fn sync(&mut self) -> io::Result<()> {
        self.sync_data()
    }
}

/// A file that keeps only complete lines.
#[derive(Debug)]
struct LogFile<F> {
    file: F,
    /// The length of the text that is completely written.
    length: u64,
    /// Whether the file can have a part of a text after [`Self::length`].
    has_partial_text: bool,
}

impl<F: Storage> LogFile<F> {
    fn new(file: F) -> Self {
        Self {
            file,
            length: 0,
            has_partial_text: false,
        }
    }

    /// Uses a file with `length` bytes of complete lines. The first append removes the bytes after
    /// them.
    fn existing(file: F, length: u64) -> Self {
        Self {
            file,
            length,
            has_partial_text: true,
        }
    }

    /// Appends the complete text, or nothing after an error.
    fn append(&mut self, text: &[u8]) -> io::Result<()> {
        if self.has_partial_text {
            self.remove_partial_text()?;
        }
        if let Err(error) = self.file.write_all(text) {
            self.has_partial_text = true;
            // The next append tries this again.
            let _ = self.remove_partial_text();
            return Err(error);
        }
        self.length += text.len() as u64;
        Ok(())
    }

    fn remove_partial_text(&mut self) -> io::Result<()> {
        self.file.set_len(self.length)?;
        // `set_len()` does not move the cursor.
        self.file.seek(SeekFrom::Start(self.length))?;
        self.has_partial_text = false;
        Ok(())
    }
}
