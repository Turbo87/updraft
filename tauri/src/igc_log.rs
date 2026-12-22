//! Stores the IGC files of normal mode.
//!
//! A background thread owns the files. The driver sends the text to it through an unbounded queue,
//! so a slow disk does not delay normal mode.

use anyhow::Context as _;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};
use tauri::Manager as _;
use tempfile::NamedTempFile;
use tokio::sync::oneshot;
use updraft_core::{IgcLogStart, IgcLogWrite, IgcRecorder, IgcSerialId};

#[cfg(test)]
pub(crate) mod tests;

/// The time between two syncs of the open file, and between two attempts after an error.
///
/// A power loss deletes the part of the flight after the last sync.
const SYNC_INTERVAL: Duration = Duration::from_secs(10);

/// The longest time that an app exit waits for the last write.
const EXIT_TIMEOUT: Duration = Duration::from_secs(2);

/// The name of the file with the serial ID, in the folder of the IGC files.
const SERIAL_ID_FILE: &str = "serial-id";

/// Starts the thread that stores the IGC files. Returns the values for the headers.
///
/// # Errors
///
/// Returns an error when the operating system cannot start the thread.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
) -> io::Result<(IgcRecorder, IgcLogWriter)> {
    let directory = data_directory.join("igc-logs");
    let version = &app.package_info().version;
    let recorder = IgcRecorder {
        serial_id: serial_id(&directory),
        app_version: match option_env!("UPDRAFT_COMMIT") {
            Some(commit) => format!("{version}+{commit}"),
            None => version.to_string(),
        },
    };
    let writer = IgcLogWriter::spawn(directory, SYNC_INTERVAL)?;
    app.manage(writer.clone());
    Ok((recorder, writer))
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
    if let Err(error) = store_serial_id(directory, &path, &new) {
        tracing::error!(path = %path.display(), %error, "Could not store the IGC serial ID");
    }
    new
}

fn store_serial_id(directory: &Path, path: &Path, id: &IgcSerialId) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let mut temporary = NamedTempFile::new_in(directory)?;
    temporary.write_all(id.as_str().as_bytes())?;
    // Without a sync, a power loss can leave an empty file with the final name.
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

enum Command {
    Write(IgcLogWrite),
    /// Store and sync all text that is already in the queue.
    Flush(oneshot::Sender<()>),
}

/// Sends the text of the IGC files to the thread that stores them.
#[derive(Clone)]
pub struct IgcLogWriter {
    commands: mpsc::Sender<Command>,
}

impl IgcLogWriter {
    fn spawn(directory: PathBuf, sync_interval: Duration) -> io::Result<Self> {
        let (commands, receiver) = mpsc::channel();
        let worker = Worker {
            directory,
            sync_interval,
            next_sync: Instant::now(),
            logs: VecDeque::new(),
            has_failed: false,
        };
        let span = tracing::Span::current();
        std::thread::Builder::new()
            .name("igc-log".to_owned())
            .spawn(move || span.in_scope(|| worker.run(&receiver)))?;
        Ok(Self { commands })
    }

    /// Queues a write. This does not wait for the disk.
    pub fn write(&self, write: IgcLogWrite) {
        let _ = self.commands.send(Command::Write(write));
    }

    /// Stores the queued text before the app exits.
    ///
    /// This waits at most 2 s, so a slow disk does not stop the exit.
    pub async fn flush_before_exit(&self) {
        let (done, flushed) = oneshot::channel();
        let _ = self.commands.send(Command::Flush(done));
        if tokio::time::timeout(EXIT_TIMEOUT, flushed).await.is_err() {
            tracing::warn!("IGC log was not stored completely before the exit");
        }
    }
}

struct Worker {
    directory: PathBuf,
    sync_interval: Duration,
    next_sync: Instant,
    /// The logs with text that is not stored yet, and the open log. The oldest log is first.
    logs: VecDeque<Log>,
    /// Whether the last attempt failed. The worker then waits for the next sync.
    has_failed: bool,
}

/// An IGC log that is not completely stored.
struct Log {
    target: Target,
    /// The text that is not in the file.
    unstored: String,
    is_complete: bool,
}

/// The file of a [`Log`].
enum Target {
    /// The file does not exist yet.
    New(IgcLogStart),
    Existing(LogFile<File>),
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
        }
        self.store(true);
    }

    fn write(&mut self, write: IgcLogWrite) {
        match write {
            IgcLogWrite::Start(start) => self.logs.push_back(Log {
                target: Target::New(start),
                unstored: String::new(),
                is_complete: false,
            }),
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
                let names = file_names(&self.directory).context("failed to list the folder")?;
                let created = create(&self.directory, start, names);
                let created = created.context("failed to create the file")?;
                let Some((file, text)) = created else {
                    tracing::error!("Dropped an IGC log, because the day has 99 flights");
                    self.logs.pop_front();
                    continue;
                };
                log.unstored.insert_str(0, &text);
                log.target = Target::Existing(LogFile::new(file));
                must_sync = true;
            }
            let Target::Existing(file) = &mut log.target else {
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
            self.logs.pop_front();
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

/// Creates the file with the next flight number. Returns it with the text for its start.
///
/// `names` has the names in the folder. A second app instance can create a file in the meantime, so
/// a name that exists gives the next number. Returns `None` after the last number.
fn create(
    directory: &Path,
    start: &IgcLogStart,
    mut names: Vec<String>,
) -> io::Result<Option<(File, String)>> {
    while let Some(file) = start.file(names.iter().map(String::as_str)) {
        let path = directory.join(&file.name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(created) => {
                tracing::info!(path = %path.display(), "IGC log started");
                return Ok(Some((created, file.text)));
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
