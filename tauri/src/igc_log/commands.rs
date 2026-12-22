use super::IgcLogStatus;
use crate::enroute::subscriptions::StatusChannels;
use tauri::State;
use tauri::ipc::Channel;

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

#[cfg(test)]
mod tests {
    use super::super::tests::flight;
    use super::super::{IgcLogWriter, SYNC_INTERVAL};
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
}
