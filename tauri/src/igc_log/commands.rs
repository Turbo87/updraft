use super::{IgcLogStatus, IgcLogWriter, StoredLog};
use crate::enroute::subscriptions::StatusChannels;
use crate::ipc::DriverCommandError;
use crate::modes::NormalMode;
use std::io;
use tauri::ipc::Channel;
use tauri::{AppHandle, Runtime, State};
use updraft_core::StopIgcLog;

pub type IgcLogSubscriptions = StatusChannels<IgcLogStatus>;

/// Sends the status of the IGC log now, after each change, and after each signature of a file.
#[tauri::command]
pub fn subscribe_igc_log_status(
    channel: Channel<IgcLogStatus>,
    subscriptions: State<'_, IgcLogSubscriptions>,
) -> Result<(), &'static str> {
    let result = subscriptions.subscribe(channel);
    result.map_err(|_| "Could not subscribe to the status of the IGC log")
}

#[tauri::command]
pub fn unsubscribe_igc_log_status(channel_id: u32, subscriptions: State<'_, IgcLogSubscriptions>) {
    subscriptions.unsubscribe(channel_id);
}

/// Ends the open log, if there is one.
///
/// The status changes when the file thread has written the end, or when it could not write it.
#[tauri::command]
pub async fn stop_igc_log(mode: NormalMode) -> Result<(), DriverCommandError> {
    let stopped = mode.driver.send(StopIgcLog).await;
    stopped.map_err(|_| DriverCommandError::DriverStopped)
}

/// Lists the logs that the app does not write now, newest first.
#[tauri::command]
pub async fn list_igc_logs(
    writer: State<'_, IgcLogWriter>,
) -> Result<Vec<StoredLog>, &'static str> {
    let writer = writer.inner().clone();
    let list = move || {
        let open_log = writer.status.borrow().open_log.clone();
        let open_log = open_log.and_then(|log| log.name);
        super::list_logs(&writer.folders, open_log.as_deref())
    };
    let logs = tauri::async_runtime::spawn_blocking(list).await;
    let logs = logs.unwrap_or_else(|error| Err(io::Error::other(error)));
    logs.map_err(|error| {
        tracing::warn!(%error, "Could not list the IGC logs");
        "Could not list the IGC logs"
    })
}

/// Deletes a finished log.
///
/// # Errors
///
/// Returns an error when this or another app instance writes the file, or when the file cannot be
/// deleted. A file that is already gone is not an error.
#[tauri::command]
pub async fn delete_igc_log(
    name: String,
    writer: State<'_, IgcLogWriter>,
) -> Result<(), &'static str> {
    let writer = writer.inner().clone();
    let file = name.clone();
    let delete = move || -> anyhow::Result<()> {
        super::check_name(&file)?;
        super::delete_log(&writer.folders, &file)?;
        if let Some(mover) = &writer.mover {
            mover.forget(file);
        }
        Ok(())
    };
    let deleted = tauri::async_runtime::spawn_blocking(delete).await;
    let deleted = deleted.unwrap_or_else(|error| Err(error.into()));
    deleted.map_err(|error| {
        tracing::warn!(?error, name, "Could not delete the IGC log");
        "Could not delete the IGC log"
    })
}

/// Shows a finished log in the file manager on desktop, or opens the share sheet for it on Android.
#[tauri::command]
pub async fn share_igc_log<R: Runtime>(
    name: String,
    app: AppHandle<R>,
    writer: State<'_, IgcLogWriter>,
) -> Result<(), &'static str> {
    let folders = writer.folders.clone();
    let file = name.clone();
    let share = move || -> anyhow::Result<()> {
        super::check_name(&file)?;
        // The share sheet opens for a missing file too, and the other app then fails.
        let path = folders.find(&file)?;
        #[cfg(desktop)]
        {
            use tauri_plugin_opener::OpenerExt as _;
            app.opener().reveal_item_in_dir(path)?;
        }
        #[cfg(mobile)]
        {
            use tauri_plugin_updraft::UpdraftMobileExt as _;
            let mobile = app.updraft_mobile();
            // Android knows no type for `.igc`, and its file provider reports this one.
            mobile.share_files(&[path], "application/octet-stream", "IGC file")?;
        }
        Ok(())
    };
    let shared = tauri::async_runtime::spawn_blocking(share).await;
    let shared = shared.unwrap_or_else(|error| Err(error.into()));
    shared.map_err(|error| {
        tracing::warn!(?error, name, "Could not share the IGC log");
        "Could not share the IGC log"
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{FIRST, SECOND, flight, names, new_writer};
    use super::*;
    use crate::test_support::{capture_channels, invoke};
    use claims::{assert_err, assert_ok};
    use serde_json::json;
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::Duration;
    use tauri::Manager as _;
    use tauri::test::MockRuntime;

    #[test]
    fn status_is_sent_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let writer = new_writer(directory.path().to_owned());
        let (sender, messages) = mpsc::channel();
        let app = capture_channels(move |message| drop(sender.send(message)))
            .manage(IgcLogSubscriptions::new(writer.status()))
            .invoke_handler(tauri::generate_handler![
                subscribe_igc_log_status,
                unsubscribe_igc_log_status
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()));
        let app = assert_ok!(app);
        let next = || messages.recv_timeout(Duration::from_secs(5));

        let channel = json!({ "channel": "__CHANNEL__:7" });
        assert_ok!(invoke(&app, "subscribe_igc_log_status", channel));
        let closed = json!({ "openLog": null, "writeFailed": false, "missingKey": null });
        assert_eq!(assert_ok!(next()), closed);

        writer.write(flight().remove(0));
        let takeoff = 1_767_268_800_000_u64;
        let open =
            json!({ "openLog": { "takeoff": takeoff }, "writeFailed": false, "missingKey": null });
        assert_eq!(assert_ok!(next()), open);

        let channel = json!({ "channelId": 7 });
        assert_ok!(invoke(&app, "unsubscribe_igc_log_status", channel));
        assert!(app.state::<IgcLogSubscriptions>().is_empty());
    }

    /// Returns an app with the finished log [`FIRST`] and the open log [`SECOND`].
    fn app_with_logs(directory: &Path) -> tauri::App<MockRuntime> {
        let writer = new_writer(directory.to_owned());
        let app = tauri::test::mock_builder()
            .manage(writer.clone())
            .invoke_handler(tauri::generate_handler![
                delete_igc_log,
                list_igc_logs,
                share_igc_log
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()));
        let mut writes = flight();
        writes.extend(flight().drain(..1));
        for write in writes {
            writer.write(write);
        }
        let mut status = writer.status();
        let runtime = assert_ok!(tokio::runtime::Runtime::new());
        let second = |status: &IgcLogStatus| {
            let name = status.open_log.as_ref().and_then(|log| log.name.as_deref());
            name == Some(SECOND)
        };
        assert_ok!(runtime.block_on(status.wait_for(second)));
        assert_ok!(app)
    }

    #[test]
    #[tracing_test::traced_test]
    fn finished_logs_are_listed_and_other_files_are_not_shared_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let app = app_with_logs(directory.path());

        // The second log is still open.
        let logs = assert_ok!(invoke(&app, "list_igc_logs", json!({})));
        assert_eq!(logs[0]["name"], FIRST);
        assert_eq!(logs.as_array().map(Vec::len), Some(1));

        for name in ["../state.sqlite", "../2026-01-01-XUP-K7M2QX-01.igc"] {
            let other = json!({ "name": name });
            let error = assert_err!(invoke(&app, "share_igc_log", other));
            assert_eq!(error, "Could not share the IGC log");
        }
        // The command runs outside of the span of this test.
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("this is not the name of an IGC log"));
    }

    #[test]
    #[tracing_test::traced_test]
    fn only_finished_logs_are_deleted_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let app = app_with_logs(directory.path());
        let delete = |name: &str| invoke(&app, "delete_igc_log", json!({ "name": name }));

        assert_ok!(delete(FIRST));
        assert_eq!(names(directory.path()), [SECOND]);
        // The file is already gone.
        assert_ok!(delete(FIRST));

        // The second log is still open, and the other name is a path to another folder.
        for name in [SECOND, "../2026-01-01-XUP-K7M2QX-01.igc"] {
            assert_eq!(assert_err!(delete(name)), "Could not delete the IGC log");
        }
        assert_eq!(names(directory.path()), [SECOND]);
        // The command runs outside of the span of this test.
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("could not lock the file"));
    }
}
