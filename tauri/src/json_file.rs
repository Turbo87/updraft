//! Storage of application state in JSON files.

use serde::Serialize;
use std::io::{Error, Result, Write};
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
