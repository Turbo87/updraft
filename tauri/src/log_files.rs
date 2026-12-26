//! Lists and shares the log files of the app.

use anyhow::ensure;
use serde::Serialize;
use std::cmp::Reverse;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Runtime, State};
use time::{Date, macros::format_description};

/// The part of the file name before the date.
pub const FILE_PREFIX: &str = "updraft";

/// The part of the file name after the date.
pub const FILE_SUFFIX: &str = "log";

/// The directory with the log files.
pub struct LogDirectory(pub PathBuf);

/// The log file of one UTC day.
#[derive(Debug, Serialize)]
pub struct LogFile {
    name: String,
    /// The start of the UTC day in Unix milliseconds.
    date: i64,
    /// The size in bytes.
    size: u64,
}

/// Lists the log files, newest first.
#[tauri::command]
pub async fn list_log_files(
    directory: State<'_, LogDirectory>,
) -> Result<Vec<LogFile>, &'static str> {
    let directory = directory.0.clone();
    let files = tauri::async_runtime::spawn_blocking(move || list(&directory)).await;
    let files = files.unwrap_or_else(|error| Err(io::Error::other(error)));
    files.map_err(|error| {
        tracing::warn!(%error, "Could not list the log files");
        "Could not list the log files"
    })
}

/// Shows a log file in the file manager on desktop, or opens the share sheet for it on Android.
///
/// This also works for the file that the app writes now.
///
/// # Errors
///
/// Returns an error when `name` is not the name of a log file, when the file does not exist, or when
/// the file manager or the share sheet cannot open.
#[tauri::command]
pub async fn share_log_file<R: Runtime>(
    name: String,
    app: AppHandle<R>,
    directory: State<'_, LogDirectory>,
) -> Result<(), &'static str> {
    let path = directory.0.join(&name);
    let is_log = file_date(&name).is_some();
    let share = move || -> anyhow::Result<()> {
        ensure!(is_log, "this is not the name of a log file");
        // The share sheet opens for a missing file too, and the other app then fails.
        ensure!(path.is_file(), "the log file does not exist");
        #[cfg(desktop)]
        {
            use tauri_plugin_opener::OpenerExt as _;
            app.opener().reveal_item_in_dir(path)?;
        }
        #[cfg(mobile)]
        {
            use tauri_plugin_updraft::UpdraftMobileExt as _;
            let mobile = app.updraft_mobile();
            // Android knows no type for `.log`, and its file provider reports this one.
            mobile.share_files(&[path], "application/octet-stream", "Log file")?;
        }
        Ok(())
    };
    let shared = tauri::async_runtime::spawn_blocking(share).await;
    let shared = shared.unwrap_or_else(|error| Err(error.into()));
    shared.map_err(|error| {
        tracing::warn!(%error, name, "Could not share the log file");
        "Could not share the log file"
    })
}

/// Lists the log files in `directory`, newest first.
///
/// Other files are ignored. A missing directory has no log files.
fn list(directory: &Path) -> io::Result<Vec<LogFile>> {
    let entries = match std::fs::read_dir(directory) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(date) = file_date(&name) else {
            continue;
        };
        let metadata = match entry.metadata() {
            // The app deletes the oldest file when it starts a new one.
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            metadata => metadata?,
        };
        if metadata.is_file() {
            files.push(LogFile {
                name,
                date: date.midnight().assume_utc().unix_timestamp() * 1000,
                size: metadata.len(),
            });
        }
    }
    files.sort_by_key(|file| Reverse(file.date));
    Ok(files)
}

/// Returns the UTC date in the name of a log file, or `None` for any other name.
fn file_date(name: &str) -> Option<Date> {
    let date = name.strip_prefix(FILE_PREFIX)?.strip_prefix('.')?;
    let date = date.strip_suffix(FILE_SUFFIX)?.strip_suffix('.')?;
    Date::parse(date, format_description!("[year]-[month]-[day]")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::invoke;
    use claims::{assert_err, assert_ok};
    use serde_json::json;
    use tauri::App;
    use tauri::test::MockRuntime;

    fn app(directory: &Path) -> App<MockRuntime> {
        let app = tauri::test::mock_builder()
            .manage(LogDirectory(directory.to_owned()))
            .invoke_handler(tauri::generate_handler![list_log_files, share_log_file])
            .build(tauri::test::mock_context(tauri::test::noop_assets()));
        assert_ok!(app)
    }

    #[test]
    fn log_files_are_listed_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        for (name, content) in [
            ("updraft.2026-12-25.log", "yesterday"),
            ("updraft.2026-12-26.log", "today"),
            ("updraft.2026-09-30.log", "autumn"),
            ("updraft.2026-13-01.log", "no date"),
            ("updraft.log", "no date"),
            ("other.2026-12-26.log", "another app"),
        ] {
            assert_ok!(std::fs::write(directory.path().join(name), content));
        }
        let folder = directory.path().join("updraft.2026-12-24.log");
        assert_ok!(std::fs::create_dir(folder));

        let files = assert_ok!(invoke(&app(directory.path()), "list_log_files", json!({})));

        insta::assert_json_snapshot!(files, @r#"
        [
          {
            "date": 1798243200000,
            "name": "updraft.2026-12-26.log",
            "size": 5
          },
          {
            "date": 1798156800000,
            "name": "updraft.2026-12-25.log",
            "size": 9
          },
          {
            "date": 1790726400000,
            "name": "updraft.2026-09-30.log",
            "size": 6
          }
        ]
        "#);
    }

    #[test]
    fn a_missing_directory_has_no_log_files() {
        let directory = assert_ok!(tempfile::tempdir());
        let app = app(&directory.path().join("logs"));

        let files = assert_ok!(invoke(&app, "list_log_files", json!({})));

        assert_eq!(files, json!([]));
    }

    #[test]
    #[tracing_test::traced_test]
    fn only_existing_log_files_are_shared_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let logs = directory.path().join("logs");
        assert_ok!(std::fs::create_dir(&logs));
        assert_ok!(std::fs::write(directory.path().join("settings.json"), "{}"));
        assert_ok!(std::fs::write(
            directory.path().join("updraft.2026-12-26.log"),
            "outside"
        ));
        let app = app(&logs);

        for (name, reason) in [
            ("../settings.json", "this is not the name of a log file"),
            (
                "../updraft.2026-12-26.log",
                "this is not the name of a log file",
            ),
            ("updraft.2026-12-26.log", "the log file does not exist"),
        ] {
            let error = assert_err!(invoke(&app, "share_log_file", json!({ "name": name })));
            assert_eq!(error, "Could not share the log file");
            // The command runs outside of the span of this test.
            let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
            let line = format!("Could not share the log file error={reason} name=\"{name}\"");
            assert!(String::from_utf8_lossy(&logs).contains(&line), "{line}");
        }
    }
}
