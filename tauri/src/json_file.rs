//! Storage of application state in JSON files.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fs::File;
use std::io::{BufReader, Error, ErrorKind, Result, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

/// Replaces the file at `path` atomically with `value` as formatted JSON.
///
/// This also creates the directory of the file.
pub fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let directory = path.parent().expect("a JSON file path has a directory");
    std::fs::create_dir_all(directory)?;

    let mut temporary = NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(&mut temporary, value).map_err(Error::other)?;
    writeln!(temporary)?;
    temporary.persist(path).map_err(|error| error.error)?;

    Ok(())
}

/// Loads a value that the pilot entered, or returns `None` without a usable file.
///
/// This renames an unusable file to the same name with `.broken` at the end, so that the
/// next write does not destroy the data. The warning names the `subject`, for example
/// "aircraft".
pub fn load_or_rename<T: DeserializeOwned>(path: &Path, subject: &'static str) -> Option<T> {
    let read = || -> Result<T> { Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?) };
    match read() {
        Ok(value) => Some(value),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Could not load {subject}");
            let broken = path.with_added_extension("broken");
            if let Err(error) = std::fs::rename(path, &broken) {
                tracing::warn!(path = %broken.display(), %error, "Could not rename {subject} file");
            }
            None
        }
    }
}

/// Returns a function that queues values for the file at `path`.
///
/// A background worker writes the values in order. A failed write causes a
/// warning that names the `subject`, for example "settings".
pub fn writer<T: Serialize + Send + 'static>(
    path: PathBuf,
    subject: &'static str,
) -> impl Fn(T) + Send + 'static {
    let (sender, receiver) = std::sync::mpsc::channel();

    tauri::async_runtime::spawn_blocking(move || {
        for value in receiver {
            if let Err(error) = write(&path, &value) {
                tracing::warn!(path = %path.display(), %error, "Could not persist {subject}");
            }
        }
    });

    move |value| {
        if sender.send(value).is_err() {
            tracing::warn!("Could not queue {subject} persistence");
        }
    }
}
