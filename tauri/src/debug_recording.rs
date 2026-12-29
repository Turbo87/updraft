//! Writes the data that devices and sensors send to debug recordings.
//!
//! A background thread owns the open file. Sources send their data to it
//! through an unbounded queue, so a slow disk doesn't delay normal mode.

use crate::driver::DriverHandle;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};
use tauri::Manager as _;
use time::OffsetDateTime;
use tokio::sync::{oneshot, watch};
use updraft_core::{ConnectionSpec, Topic};
use updraft_debug_recording::{Dissector, InterfaceId, PcapNgWriteError, Writer};

mod audio;
pub mod commands;
#[cfg(test)]
pub(crate) mod tests;

/// The time between two flushes of the open file.
///
/// A file that is cut by a crash keeps the data up to the last flush.
const FLUSH_INTERVAL: Duration = Duration::from_secs(5);

/// The time between a failed start or write and the next attempt with a new file.
const RETRY_INTERVAL: Duration = Duration::from_secs(30);

const FILE_EXTENSION: &str = ".pcapng.gz";

/// The longest time that an app exit waits for the debug recording to close.
const EXIT_TIMEOUT: Duration = Duration::from_secs(2);

/// The retention limit for debug recordings without audio, in bytes.
const RETENTION_LIMIT_BYTES: u64 = 100_000_000;

/// Removes old debug recordings, and starts and manages the recorder.
///
/// The recorder does not open a file until [`DebugRecorder::follow_setting()`] runs.
///
/// # Errors
///
/// Returns an error when the operating system cannot start the thread of the recorder.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
) -> io::Result<DebugRecorder> {
    let directory = data_directory.join("debug-recordings");
    remove_old_recordings(&directory, RETENTION_LIMIT_BYTES);
    let user_application = format!("Updraft {}", app.package_info().version);
    let recorder = DebugRecorder::spawn(directory, user_application)?;
    app.manage(commands::StatusChannels::follow(recorder.status()));
    app.manage(recorder.clone());
    Ok(recorder)
}

/// Returns the current time of the monotonic clock.
///
/// On Android, this is `CLOCK_MONOTONIC`, which Kotlin reads with
/// `System.nanoTime()`. A time from Kotlin is therefore comparable with this
/// value. `SystemClock.elapsedRealtimeNanos()` uses a different clock.
pub fn monotonic_now() -> Duration {
    #[cfg(target_os = "android")]
    {
        let time = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
        Duration::new(time.tv_sec as u64, time.tv_nsec as u32)
    }
    #[cfg(not(target_os = "android"))]
    {
        static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        ORIGIN.get_or_init(Instant::now).elapsed()
    }
}

/// Identifies one source for the lifetime of the recorder.
type SourceKey = u64;

enum Command {
    #[cfg(any(target_os = "android", test))]
    Microphone(audio::Microphone),
    #[cfg(any(target_os = "android", test))]
    AudioEvent(tauri_plugin_updraft::AudioEvent),
    SetAudio(bool, oneshot::Sender<anyhow::Result<()>>),
    Start {
        utc: OffsetDateTime,
        started_at: Duration,
    },
    Stop(oneshot::Sender<()>),
    OpenSource {
        source: SourceKey,
        description: String,
    },
    CloseSource(SourceKey),
    Packet {
        source: SourceKey,
        received_at: Duration,
        dissector: Dissector,
        data: Vec<u8>,
    },
}

/// The state of the debug recording that the page shows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugRecordingStatus {
    /// The name of the file that is being written.
    pub active_file: Option<String>,
    /// The error that prevented or stopped the last recording. It stays
    /// until a new attempt succeeds or the recording is stopped.
    pub last_error: Option<String>,
    /// Available only on platforms that support microphone recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<audio::AudioStatus>,
}

/// Starts and stops debug recordings and creates their sources.
#[derive(Clone)]
pub struct DebugRecorder {
    commands: mpsc::Sender<Command>,
    active: Arc<AtomicBool>,
    next_source: Arc<AtomicU64>,
    status: watch::Receiver<DebugRecordingStatus>,
    directory: Arc<Path>,
}

impl DebugRecorder {
    /// Starts the background thread that writes debug recordings to
    /// `directory`.
    ///
    /// `user_application` names the application in each file, for example
    /// `Updraft 1.2.3`.
    pub fn spawn(directory: PathBuf, user_application: String) -> io::Result<Self> {
        Self::spawn_with_intervals(directory, user_application, FLUSH_INTERVAL, RETRY_INTERVAL)
    }

    fn spawn_with_intervals(
        directory: PathBuf,
        user_application: String,
        flush_interval: Duration,
        retry_interval: Duration,
    ) -> io::Result<Self> {
        let (commands, receiver) = mpsc::channel();
        let active = Arc::new(AtomicBool::new(false));
        let (status_sender, status) = watch::channel(DebugRecordingStatus::default());
        let worker = Worker {
            directory: directory.clone(),
            user_application,
            flush_interval,
            retry_interval,
            next_retry: None,
            active: active.clone(),
            sources: BTreeMap::new(),
            microphone: None,
            recording: None,
            status: status_sender,
        };
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("debug-recording".to_owned())
            .spawn(move || span.in_scope(|| worker.run(receiver)))?;
        Ok(Self {
            commands,
            active,
            next_source: Arc::default(),
            status,
            directory: directory.into(),
        })
    }

    /// Starts a new file.
    ///
    /// A file that is open already is closed first. If the file can't be
    /// created or a later write fails, the recorder tries again with a new file
    /// every 30 s until [`Self::stop()`]. It drops the data that arrives
    /// between an error and the next successful start.
    pub fn start(&self) {
        // The start time is taken here and not in the worker, so that data which
        // arrives after this call is not older than the file. Only the first
        // samples of the barometer can be older, because it sends them later.
        // They get the start time.
        let started_at = monotonic_now();
        let utc = OffsetDateTime::now_utc();
        self.active.store(true, Ordering::Relaxed);
        let _ = self.commands.send(Command::Start { utc, started_at });
    }

    /// Stops the recording.
    ///
    /// The recorder accepts no new data, writes the data that is already
    /// queued, and closes the file. After an error, it does not try again. The
    /// returned receiver completes when the file is closed.
    pub fn stop(&self) -> oneshot::Receiver<()> {
        self.active.store(false, Ordering::Relaxed);
        let (done, receiver) = oneshot::channel();
        let _ = self.commands.send(Command::Stop(done));
        receiver
    }

    /// Stops the recording before the app exits.
    ///
    /// Waits at most 2 s for the file to close, so a slow disk doesn't stop
    /// the exit. A file that doesn't close in time keeps the data up to the
    /// last flush.
    pub async fn stop_before_exit(&self) {
        self.stop_within(EXIT_TIMEOUT).await;
    }

    /// Returns `true` if the file closed within `limit`.
    async fn stop_within(&self, limit: Duration) -> bool {
        let closed = tokio::time::timeout(limit, self.stop()).await.is_ok();
        if !closed {
            tracing::warn!(?limit, "Debug recording did not close before the exit");
        }
        closed
    }

    /// Starts and stops the recording when the `developerMode` or the
    /// `debugRecording` setting changes. It runs only while both are on.
    ///
    /// The driver sends the current settings when the subscription starts. If
    /// both are on at app start, the recording starts a new file.
    pub fn follow_setting(&self, driver: &DriverHandle) {
        let recorder = self.clone();
        let was_enabled = AtomicBool::new(false);
        driver.subscribe(Box::new(move |topic| {
            if let Topic::Settings(settings) = topic {
                let enabled = settings.developer_mode && settings.debug_recording;
                match (was_enabled.swap(enabled, Ordering::Relaxed), enabled) {
                    (false, true) => recorder.start(),
                    (true, false) => drop(recorder.stop()),
                    _ => {}
                }
            }
            true
        }));
    }

    /// Returns the directory that contains the debug recordings.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns a receiver for the status of the recording.
    pub fn status(&self) -> watch::Receiver<DebugRecordingStatus> {
        self.status.clone()
    }

    #[cfg(test)]
    fn is_active(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    /// Adds a source for one connection to an external device.
    ///
    /// Each file gets an interface for the source while the source exists.
    /// `position` is the index of the device in the device list, counted from
    /// 0. A replay needs it, because the order sets the source priority. The
    /// interface description contains no address, host, port, or device name.
    pub fn external_device(&self, spec: &ConnectionSpec, position: usize) -> RecordingSource {
        let transport = match spec {
            ConnectionSpec::Tcp { .. } => "tcp",
            ConnectionSpec::BluetoothSpp { .. } => "bluetooth",
        };
        let description = serde_json::json!({ "transport": transport, "position": position });
        self.source(description.to_string(), Dissector::Nmea0183Stream)
    }

    /// Adds the source for the fixes of the internal GPS receiver.
    ///
    /// Each packet holds one fix as JSON.
    #[cfg(any(target_os = "android", test))]
    pub fn internal_gps(&self) -> RecordingSource {
        let description = serde_json::json!({ "transport": "internal", "sensor": "gps" });
        self.source(description.to_string(), Dissector::Json)
    }

    /// Adds the source for the samples of the internal barometer.
    ///
    /// Each packet holds one sample as JSON.
    #[cfg(any(target_os = "android", test))]
    pub fn barometer(&self) -> RecordingSource {
        let description = serde_json::json!({ "transport": "internal", "sensor": "barometer" });
        self.source(description.to_string(), Dissector::Json)
    }

    fn source(&self, description: String, dissector: Dissector) -> RecordingSource {
        let key = self.next_source.fetch_add(1, Ordering::Relaxed);
        let _ = self.commands.send(Command::OpenSource {
            source: key,
            description,
        });
        RecordingSource {
            commands: self.commands.clone(),
            active: self.active.clone(),
            key,
            dissector,
        }
    }
}

/// Sends the data of one source to the debug recording.
///
/// Dropping the source removes it from the files that start later.
pub struct RecordingSource {
    commands: mpsc::Sender<Command>,
    active: Arc<AtomicBool>,
    key: SourceKey,
    dissector: Dissector,
}

impl RecordingSource {
    /// Records `data` with the current time.
    pub fn record(&self, data: &[u8]) {
        self.record_at(monotonic_now(), data);
    }

    /// Records `data` that arrived at `received_at` on the clock of
    /// [`monotonic_now()`].
    ///
    /// The data is not copied while no recording is active.
    pub fn record_at(&self, received_at: Duration, data: &[u8]) {
        if !self.active.load(Ordering::Relaxed) {
            return;
        }
        let _ = self.commands.send(Command::Packet {
            source: self.key,
            received_at,
            dissector: self.dissector,
            data: data.to_vec(),
        });
    }
}

#[cfg(test)]
impl RecordingSource {
    /// Returns a source that records nothing.
    pub fn detached() -> Self {
        let (commands, _) = mpsc::channel();
        Self {
            commands,
            active: Arc::default(),
            key: 0,
            dissector: Dissector::Nmea0183Stream,
        }
    }
}

impl Drop for RecordingSource {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::CloseSource(self.key));
    }
}

struct Worker {
    directory: PathBuf,
    user_application: String,
    flush_interval: Duration,
    retry_interval: Duration,
    /// The time of the next start attempt after an error.
    next_retry: Option<Instant>,
    active: Arc<AtomicBool>,
    /// The interface description of each source that exists.
    sources: BTreeMap<SourceKey, String>,
    microphone: Option<audio::Microphone>,
    recording: Option<Recording>,
    status: watch::Sender<DebugRecordingStatus>,
}

struct Recording {
    writer: Writer<Arc<File>>,
    file: Arc<File>,
    path: PathBuf,
    /// The UTC at the start of the file, since the Unix epoch.
    started_utc: Duration,
    /// The monotonic time at the start of the file.
    started_at: Duration,
    interfaces: BTreeMap<SourceKey, InterfaceId>,
    audio_interface: Option<InterfaceId>,
    next_flush: Instant,
}

impl Worker {
    fn run(mut self, receiver: mpsc::Receiver<Command>) {
        loop {
            let deadline = match &self.recording {
                Some(recording) => Some(recording.next_flush),
                None => self.next_retry,
            };
            let received = match deadline {
                Some(deadline) => {
                    receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                }
                None => receiver
                    .recv()
                    .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
            };
            match received {
                Ok(command) => self.handle(command),
                Err(mpsc::RecvTimeoutError::Timeout) if self.recording.is_some() => self.flush(),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    self.start(OffsetDateTime::now_utc(), monotonic_now());
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        self.finish();
    }

    fn handle(&mut self, command: Command) {
        match command {
            #[cfg(any(target_os = "android", test))]
            Command::Microphone(mic) => {
                self.microphone = Some(mic);
                self.status
                    .send_modify(|current| current.audio = self.audio_status());
            }
            #[cfg(any(target_os = "android", test))]
            Command::AudioEvent(event) => self.audio_event(event),
            Command::SetAudio(enabled, done) => {
                let _ = done.send(self.set_audio(enabled));
            }
            Command::Start { utc, started_at } => {
                self.finish();
                self.start(utc, started_at);
            }
            Command::Stop(done) => {
                self.finish();
                self.next_retry = None;
                self.active.store(false, Ordering::Relaxed);
                self.publish(DebugRecordingStatus {
                    audio: self.audio_status(),
                    active_file: None,
                    last_error: None,
                });
                let _ = done.send(());
            }
            Command::OpenSource {
                source,
                description,
            } => {
                if let Some(recording) = &mut self.recording {
                    match recording.writer.add_interface(&description) {
                        Ok(interface) => {
                            recording.interfaces.insert(source, interface);
                        }
                        Err(error) => self.fail(error),
                    }
                }
                self.sources.insert(source, description);
            }
            Command::CloseSource(source) => {
                self.sources.remove(&source);
            }
            Command::Packet {
                source,
                received_at,
                dissector,
                data,
            } => {
                let Some(recording) = &mut self.recording else {
                    return;
                };
                let Some(&interface) = recording.interfaces.get(&source) else {
                    return;
                };
                let timestamp =
                    recording.started_utc + received_at.saturating_sub(recording.started_at);
                if let Err(error) = recording
                    .writer
                    .write_packet(interface, timestamp, dissector, &data)
                {
                    self.fail(error);
                }
            }
        }
    }

    /// Starts a new file, or plans the next attempt if this fails.
    fn start(&mut self, utc: OffsetDateTime, started_at: Duration) {
        self.next_retry = None;
        match self.begin(utc, started_at) {
            Ok(recording) => {
                let path = recording.path.display();
                tracing::info!(%path, "Debug recording started");
                let active_file = recording
                    .path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned());
                self.recording = Some(recording);
                self.active.store(true, Ordering::Relaxed);
                self.publish(DebugRecordingStatus {
                    audio: self.audio_status(),
                    active_file,
                    last_error: None,
                });
                self.start_audio();
            }
            Err(error) => {
                let error = describe(error);
                // Full storage would otherwise repeat the warning at each attempt.
                if self.status.borrow().last_error.as_ref() != Some(&error) {
                    let directory = self.directory.display();
                    tracing::warn!(%error, %directory, "Could not start the debug recording");
                }
                self.retry_later(error);
            }
        }
    }

    fn begin(
        &self,
        utc: OffsetDateTime,
        started_at: Duration,
    ) -> Result<Recording, PcapNgWriteError> {
        std::fs::create_dir_all(&self.directory)?;
        let started_utc = Duration::try_from(utc - OffsetDateTime::UNIX_EPOCH)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let (file, path) = create_recording_file(&self.directory, utc)?;
        let recording = self.write_header(file, &path, started_utc, started_at);
        // On a full disk, each attempt would otherwise leave an empty file.
        if recording.is_err()
            && let Err(error) = std::fs::remove_file(&path)
        {
            let path = path.display();
            tracing::warn!(%error, %path, "Could not remove an unused debug recording");
        }
        recording
    }

    /// Writes the section header and the interfaces of all sources to `file`.
    ///
    /// The flush shows immediately if the disk is full.
    fn write_header(
        &self,
        file: File,
        path: &Path,
        started_utc: Duration,
        started_at: Duration,
    ) -> Result<Recording, PcapNgWriteError> {
        let file = Arc::new(file);
        let mut writer = Writer::new(file.clone(), &self.user_application)?;
        let mut interfaces = BTreeMap::new();
        for (&source, description) in &self.sources {
            interfaces.insert(source, writer.add_interface(description)?);
        }
        writer.flush()?;
        Ok(Recording {
            writer,
            file,
            path: path.to_owned(),
            started_utc,
            started_at,
            interfaces,
            audio_interface: None,
            next_flush: Instant::now() + self.flush_interval,
        })
    }

    fn flush(&mut self) {
        let Some(recording) = &mut self.recording else {
            return;
        };
        match recording.writer.flush() {
            Ok(()) => recording.next_flush = Instant::now() + self.flush_interval,
            Err(error) => self.fail(error.into()),
        }
    }

    fn finish(&mut self) {
        self.finish_audio();
        let Some(recording) = self.recording.take() else {
            return;
        };
        let path = recording.path.display();
        match recording.writer.finish() {
            Ok(_) => tracing::info!(%path, "Debug recording stopped"),
            Err(error) => tracing::warn!(%error, %path, "Could not close the debug recording"),
        }
    }

    /// Ends the file after a write error. The file keeps the data up to the
    /// last flush.
    ///
    /// The next attempt uses a new file, because the old one can end with an
    /// incomplete block.
    fn fail(&mut self, error: PcapNgWriteError) {
        let error = describe(error);
        if let Some(recording) = self.recording.take() {
            let path = recording.path.display();
            tracing::warn!(%error, %path, "Could not write the debug recording");
        }
        self.finish_audio();
        self.retry_later(error);
    }

    fn retry_later(&mut self, error: String) {
        self.next_retry = Some(Instant::now() + self.retry_interval);
        self.active.store(false, Ordering::Relaxed);
        self.publish(DebugRecordingStatus {
            audio: self.audio_status(),
            active_file: None,
            last_error: Some(error),
        });
    }

    fn publish(&self, status: DebugRecordingStatus) {
        self.status.send_if_modified(|current| {
            let modified = *current != status;
            *current = status;
            modified
        });
    }
}

/// Returns the message of `error` with its causes, for example a full disk.
fn describe(error: PcapNgWriteError) -> String {
    format!("{:#}", anyhow::Error::from(error))
}

/// Creates and locks a new file whose name contains `start` in UTC.
///
/// The name has a precision of one second. If the name exists, the function
/// adds `-1`, `-2`, and so on. The lock tells retention in this and in a second
/// app instance that the file is being written.
fn create_recording_file(directory: &Path, start: OffsetDateTime) -> io::Result<(File, PathBuf)> {
    let start = start.to_offset(time::UtcOffset::UTC);
    let stem = format!(
        "{:04}-{:02}-{:02}T{:02}-{:02}-{:02}Z",
        start.year(),
        u8::from(start.month()),
        start.day(),
        start.hour(),
        start.minute(),
        start.second(),
    );
    for suffix in 0_u32.. {
        let name = match suffix {
            0 => format!("{stem}{FILE_EXTENSION}"),
            _ => format!("{stem}-{suffix}{FILE_EXTENSION}"),
        };
        let path = directory.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => {
                file.try_lock()?;
                return Ok((file, path));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    unreachable!("every `u32` suffix is taken")
}

/// Removes the oldest recordings without audio until they fit in `max_bytes`.
///
/// Locked recordings count toward the limit but stay on disk. A recording
/// with even one incomplete audio segment stays outside automatic cleanup.
pub fn remove_old_recordings(directory: &Path, max_bytes: u64) {
    let mut recordings = match list_recordings(directory) {
        Ok(files) => files,
        Err(error) => {
            tracing::warn!(%error, "Could not list the debug recordings");
            return;
        }
    };
    recordings.retain(|file| file.audio.is_empty());
    let mut total: u64 = recordings.iter().map(|file| file.size).sum();
    for file in recordings.into_iter().rev() {
        let path = directory.join(file.name);
        let size = file.size;
        if total <= max_bytes {
            break;
        }
        match remove_unless_locked(&path) {
            Ok(true) => {
                total -= size;
                let path = path.display();
                tracing::info!(%path, size, "Removed an old debug recording");
            }
            Ok(false) => {}
            Err(error) => {
                let path = path.display();
                tracing::warn!(%error, %path, "Could not remove an old debug recording");
            }
        }
    }
}

/// A debug recording and its microphone segments.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingFile {
    pub name: String,
    /// The UTC start time from the file name, in milliseconds since the Unix
    /// epoch.
    pub started_at: i64,
    /// The total size in bytes, including incomplete segments.
    pub size: u64,
    /// Segment names in capture order. A `.part` suffix marks an interrupted write.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub audio: Vec<String>,
}

/// Lists the debug recordings in `directory`, newest first.
///
/// Other files are ignored. A missing directory has no recordings.
///
/// # Errors
///
/// Returns the I/O error if `directory` or the metadata of a recording can't
/// be read.
pub fn list_recordings(directory: &Path) -> io::Result<Vec<RecordingFile>> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut recordings = Vec::new();
    let mut segments = BTreeMap::<String, Vec<_>>::new();
    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !entry.file_type()?.is_file() {
            continue;
        }
        if let Some((parent, index)) = segment_name(&name) {
            let group = segments.entry(parent.to_owned()).or_default();
            group.push((index, name, entry.metadata()?.len()));
        } else if let (Some(order), Some(start)) = (recording_order(&name), recording_start(&name))
        {
            let file = RecordingFile {
                name,
                started_at: start.unix_timestamp() * 1000,
                size: entry.metadata()?.len(),
                audio: Vec::new(),
            };
            recordings.push((order, file));
        }
    }
    recordings.sort_by(|(a, _), (b, _)| b.cmp(a));
    for (_, file) in &mut recordings {
        if let Some(mut group) = segments.remove(&file.name) {
            group.sort();
            for (_, name, size) in group {
                file.size += size;
                file.audio.push(name);
            }
        }
    }
    Ok(recordings.into_iter().map(|(_, file)| file).collect())
}

fn segment_name(name: &str) -> Option<(&str, u32)> {
    let name = name.strip_suffix(".part").unwrap_or(name);
    let (parent, index) = name.strip_suffix(".flac")?.rsplit_once('.')?;
    Some((parent, index.parse().ok()?))
}

/// The reasons why a debug recording file is not available.
#[derive(Debug, thiserror::Error)]
pub enum RecordingFileError {
    #[error("the name is not the name of a debug recording")]
    UnknownFile,
    #[error("the debug recording is being written")]
    BeingWritten,
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// Deletes a closed recording and all its audio segments.
///
/// # Errors
///
/// Returns the error from [`closed_recording`] or a file operation. If a
/// segment cannot be removed, the debug file stays available for a retry.
pub fn delete_recording(directory: &Path, name: &str) -> Result<(), RecordingFileError> {
    let paths = recording_paths(directory, name, true)?;
    for path in paths.into_iter().rev() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

fn recording_paths(
    directory: &Path,
    name: &str,
    include_audio: bool,
) -> Result<Vec<PathBuf>, RecordingFileError> {
    let mut paths = vec![closed_recording(directory, name)?];
    if include_audio {
        let group = list_recordings(directory)?
            .into_iter()
            .find(|file| file.name == name)
            .ok_or(RecordingFileError::UnknownFile)?;
        paths.extend(group.audio.iter().map(|segment| directory.join(segment)));
    }
    Ok(paths)
}

/// Returns the path of the debug recording `name` in `directory` if no app
/// instance writes it.
///
/// # Errors
///
/// Fails with [`RecordingFileError::UnknownFile`] if `name` is not the name
/// of a debug recording, with [`RecordingFileError::BeingWritten`] if this or
/// a second app instance writes the file, and with the I/O error if the file
/// can't be opened.
pub fn closed_recording(directory: &Path, name: &str) -> Result<PathBuf, RecordingFileError> {
    if recording_start(name).is_none() {
        return Err(RecordingFileError::UnknownFile);
    }
    let path = directory.join(name);
    match File::open(&path)?.try_lock() {
        Ok(()) => Ok(path),
        Err(std::fs::TryLockError::WouldBlock) => Err(RecordingFileError::BeingWritten),
        Err(std::fs::TryLockError::Error(error)) => Err(error.into()),
    }
}

/// Returns the UTC start time in a debug recording file name, or `None` for
/// another file name.
fn recording_start(name: &str) -> Option<OffsetDateTime> {
    let format = time::macros::format_description!("[year]-[month]-[day]T[hour]-[minute]-[second]");
    let (start, _) = recording_order(name)?;
    let start = time::PrimitiveDateTime::parse(&start, format).ok()?;
    Some(start.assume_utc())
}

/// Removes the file at `path` and returns `true`, or returns `false` if
/// another file handle holds its lock.
fn remove_unless_locked(path: &Path) -> io::Result<bool> {
    let file = File::open(path)?;
    match file.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(false),
        Err(std::fs::TryLockError::Error(error)) => return Err(error),
    }
    drop(file);
    std::fs::remove_file(path)?;
    Ok(true)
}

/// Returns a key that sorts debug recording file names from the oldest to the
/// newest, or `None` for another file name.
///
/// The key is the start time in the name and then the number that
/// [`create_recording_file()`] adds after a name collision.
fn recording_order(name: &str) -> Option<(String, u32)> {
    let stem = name.strip_suffix(FILE_EXTENSION)?;
    match stem.split_once("Z-") {
        Some((start, number)) => Some((start.to_owned(), number.parse().ok()?)),
        None => Some((stem.strip_suffix('Z')?.to_owned(), 0)),
    }
}
