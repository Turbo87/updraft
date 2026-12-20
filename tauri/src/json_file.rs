//! Storage of application state in JSON files.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_path_to_error::Segment;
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
#[cfg(any(target_os = "android", test))]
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

/// Loads the valid values from the JSON file at `path`.
///
/// [`read()`] and [`parse()`] describe the warnings and the cases that return `None`.
pub fn load<T: DeserializeOwned>(path: &Path, subject: &'static str) -> Option<T> {
    parse(read(path, subject)?, subject)
}

/// Reads the JSON file at `path`, or returns `None` without a usable file.
///
/// A file that cannot be read or is not valid JSON causes a warning. The warning names the
/// `subject`, for example "settings".
pub fn read(path: &Path, subject: &'static str) -> Option<Value> {
    let read =
        || -> Result<Value> { Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?) };
    match read() {
        Ok(value) => Some(value),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "Could not load {subject}");
            None
        }
    }
}

/// Converts stored JSON to `T` without the values that are not valid.
///
/// This removes each invalid value, so that `T` uses its default. A removed value without a
/// default makes the object or the list entry that contains it invalid too. The types stay
/// strict, because commands also use them.
///
/// Each removed value causes a warning that names the `subject`. Returns `None` with a warning
/// if no valid `T` remains.
pub fn parse<T: DeserializeOwned>(json: Value, subject: &'static str) -> Option<T> {
    parse_with_sets(json, subject, &[])
}

/// Converts stored JSON like [`parse()`], but removes each of the `sets` as a whole.
///
/// The `sets` are the names of fields whose content belongs together. Without one of its
/// entries, such a field would look valid but be wrong.
pub fn parse_with_sets<T: DeserializeOwned>(
    mut json: Value,
    subject: &'static str,
    sets: &[&str],
) -> Option<T> {
    loop {
        let error = match serde_path_to_error::deserialize(&json) {
            Ok(value) => return Some(value),
            Err(error) => error,
        };
        let location = error.path();
        // A path below an enum does not match the JSON, so this removes the complete enum.
        let is_json =
            |segment: &&Segment| matches!(segment, Segment::Seq { .. } | Segment::Map { .. });
        let mut path: Vec<_> = location.iter().take_while(is_json).collect();
        let set = path.iter().enumerate().find_map(|(index, segment)| {
            let name = sets.iter().find(|name| segment.to_string() == **name)?;
            Some((index, *name))
        });
        if let Some((index, _)) = set {
            path.truncate(index + 1);
        }
        if remove(&mut json, &path).is_none() {
            tracing::warn!(%error, "Could not load {subject}");
            return None;
        }
        let set = set.map(|(_, name)| name);
        tracing::warn!(%location, set, error = %error.inner(), "Ignored an invalid value in {subject}");
    }
}

/// Removes the value at `path`, or returns `None` if there is no such value or if `path` is
/// the complete document.
fn remove(json: &mut Value, path: &[&Segment]) -> Option<Value> {
    let (last, parents) = path.split_last()?;
    let mut parents = parents.iter();
    let parent = parents.try_fold(json, |value, segment| match segment {
        Segment::Seq { index } => value.get_mut(index),
        Segment::Map { key } => value.get_mut(key),
        Segment::Enum { .. } | Segment::Unknown => None,
    })?;
    match last {
        Segment::Seq { index } => {
            let entries = parent.as_array_mut()?;
            (*index < entries.len()).then(|| entries.remove(*index))
        }
        Segment::Map { key } => parent.as_object_mut()?.remove(key),
        Segment::Enum { .. } | Segment::Unknown => None,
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
