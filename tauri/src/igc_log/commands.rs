use super::{IgcLogStatus, IgcLogWriter, StoredLog};
use crate::enroute::subscriptions::StatusChannels;
use crate::ipc::DriverCommandError;
use crate::modes::NormalMode;
use std::io;
use tauri::ipc::Channel;
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_opener::OpenerExt as _;
use updraft_core::{StopIgcLog, igc_log_date};

pub type IgcLogSubscriptions = StatusChannels<IgcLogStatus>;

/// Sends the status of the IGC log now and after each change.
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
        super::list_logs(&writer.directory, open_log.as_deref())
    };
    let logs = tauri::async_runtime::spawn_blocking(list).await;
    let logs = logs.unwrap_or_else(|error| Err(io::Error::other(error)));
    logs.map_err(|error| {
        tracing::warn!(%error, "Could not list the IGC logs");
        "Could not list the IGC logs"
    })
}

/// Shows a log in the file manager.
#[tauri::command]
pub async fn show_igc_log_in_folder<R: Runtime>(
    name: String,
    app: AppHandle<R>,
    writer: State<'_, IgcLogWriter>,
) -> Result<(), &'static str> {
    let is_log = igc_log_date(&name).is_some();
    let path = writer.directory.join(&name);
    let show = move || -> anyhow::Result<()> {
        // Any other name could be a path to another folder.
        anyhow::ensure!(is_log, "this is not the name of an IGC log");
        Ok(app.opener().reveal_item_in_dir(path)?)
    };
    let shown = tauri::async_runtime::spawn_blocking(show).await;
    let shown = shown.unwrap_or_else(|error| Err(error.into()));
    shown.map_err(|error| {
        tracing::warn!(%error, name, "Could not show the IGC log in the folder");
        "Could not show the IGC log in the folder"
    })
}

#[cfg(test)]
mod tests {
    use super::super::SYNC_INTERVAL;
    use super::super::tests::flight;
    use super::*;
    use crate::test_support::{capture_channels, invoke};
    use claims::assert_ok;
    use serde_json::json;
    use std::sync::mpsc;
    use std::time::Duration;
    use tauri::Manager as _;

    #[test]
    fn status_is_sent_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let writer = IgcLogWriter::spawn(directory.path().to_owned(), None, SYNC_INTERVAL);
        let writer = assert_ok!(writer);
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
        let closed = json!({ "openLog": null, "writeFailed": false });
        assert_eq!(assert_ok!(next()), closed);

        writer.write(flight().remove(0));
        let takeoff = 1_767_268_800_000_u64;
        let open = json!({ "openLog": { "takeoff": takeoff }, "writeFailed": false });
        assert_eq!(assert_ok!(next()), open);

        let channel = json!({ "channelId": 7 });
        assert_ok!(invoke(&app, "unsubscribe_igc_log_status", channel));
        assert!(app.state::<IgcLogSubscriptions>().is_empty());
    }

    #[test]
    #[tracing_test::traced_test]
    fn finished_logs_are_listed_and_other_files_are_not_shown_through_ipc() {
        let directory = assert_ok!(tempfile::tempdir());
        let writer = IgcLogWriter::spawn(directory.path().to_owned(), None, SYNC_INTERVAL);
        let writer = assert_ok!(writer);
        let app = tauri::test::mock_builder()
            .manage(writer.clone())
            .invoke_handler(tauri::generate_handler![
                list_igc_logs,
                show_igc_log_in_folder
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()));
        let app = assert_ok!(app);
        let mut writes = flight();
        writes.extend(flight().drain(..1));
        for write in writes {
            writer.write(write);
        }
        let mut status = writer.status();
        let runtime = assert_ok!(tokio::runtime::Runtime::new());
        let second = |status: &IgcLogStatus| {
            let name = status.open_log.as_ref().and_then(|log| log.name.as_deref());
            name == Some("2026-01-01-XUP-K7M2QX-02.igc")
        };
        assert_ok!(runtime.block_on(status.wait_for(second)));

        // The second log is still open.
        let logs = assert_ok!(invoke(&app, "list_igc_logs", json!({})));
        assert_eq!(logs[0]["name"], "2026-01-01-XUP-K7M2QX-01.igc");
        assert_eq!(logs.as_array().map(Vec::len), Some(1));

        for name in ["../state.sqlite", "../2026-01-01-XUP-K7M2QX-01.igc"] {
            let other = json!({ "name": name });
            let error = claims::assert_err!(invoke(&app, "show_igc_log_in_folder", other));
            assert_eq!(error, "Could not show the IGC log in the folder");
        }
        // The command runs outside of the span of this test.
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("this is not the name of an IGC log"));
    }
}
