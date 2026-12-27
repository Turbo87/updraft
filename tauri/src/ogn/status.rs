use crate::enroute::subscriptions::StatusChannels;
use serde::Serialize;
use tauri::State;
use tauri::ipc::Channel;

pub type OgnSubscriptions = StatusChannels<OgnStatus>;

/// Shows whether the requests for WeGlide Live traffic work.
///
/// A request cycle covers one or two areas. It fails if the request for one of them fails.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OgnStatus {
    pub state: RequestState,
    /// The last request cycle that did not fail. It stays during a pause and during failures.
    pub last_success: Option<Success>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum RequestState {
    Paused {
        reason: PauseReason,
    },
    /// No request cycle has ended since the start or the last pause.
    #[default]
    Waiting,
    /// The last request cycle did not fail.
    Working,
    /// The last request cycle failed.
    Failing {
        /// The first error of the cycle, without the URL.
        error: String,
    },
}

/// Why the app sends no requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PauseReason {
    /// The pilot turned off WeGlide Live traffic.
    Disabled,
    /// The platform reports that no network is available.
    NoNetwork,
    /// The app knows neither the visible part of the map nor the position of the ownship.
    NoArea,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Success {
    /// The end of the request cycle by the device clock, in Unix milliseconds.
    pub unix_milliseconds: i64,
    /// The number of usable reports. An aircraft in both areas counts twice.
    pub reports: usize,
}

/// Returns the text of the error and its causes without the requested URL.
///
/// The URL contains the requested area, which shows the approximate position of the aircraft.
pub fn error_text(error: anyhow::Error) -> String {
    match error.downcast::<reqwest::Error>() {
        Ok(error) => format!("{:#}", anyhow::Error::from(error.without_url())),
        Err(error) => format!("{error:#}"),
    }
}

/// Sends the status of the WeGlide Live requests now and after each request cycle, pause, and
/// resumption.
#[tauri::command]
pub fn subscribe_ogn_status(
    channel: Channel<OgnStatus>,
    subscriptions: State<'_, OgnSubscriptions>,
) -> Result<(), &'static str> {
    let result = subscriptions.subscribe(channel);
    result.map_err(|_| "Could not subscribe to the status of the OGN requests")
}

#[tauri::command]
pub fn unsubscribe_ogn_status(channel_id: u32, subscriptions: State<'_, OgnSubscriptions>) {
    subscriptions.unsubscribe(channel_id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{capture_channels, invoke};
    use claims::assert_ok;
    use serde_json::json;
    use std::sync::mpsc;
    use std::time::Duration;
    use tauri::Manager as _;
    use tokio::sync::watch;

    #[test]
    fn status_is_sent_through_ipc() {
        let status = watch::Sender::new(OgnStatus::default());
        let (sender, messages) = mpsc::channel();
        let app = capture_channels(move |message| drop(sender.send(message)))
            .manage(OgnSubscriptions::new(status.subscribe()))
            .invoke_handler(tauri::generate_handler![
                subscribe_ogn_status,
                unsubscribe_ogn_status
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()));
        let app = assert_ok!(app);
        let next = || assert_ok!(messages.recv_timeout(Duration::from_secs(5)));

        let channel = json!({ "channel": "__CHANNEL__:7" });
        assert_ok!(invoke(&app, "subscribe_ogn_status", channel));
        let waiting = json!({ "state": { "type": "waiting" }, "lastSuccess": null });
        assert_eq!(next(), waiting);

        let reason = PauseReason::NoNetwork;
        let last_success = Some(Success {
            unix_milliseconds: 1_797_626_740_000,
            reports: 3,
        });
        status.send_replace(OgnStatus {
            state: RequestState::Paused { reason },
            last_success,
        });
        let last_success = json!({ "unixMilliseconds": 1_797_626_740_000_i64, "reports": 3 });
        let state = json!({ "type": "paused", "reason": "noNetwork" });
        assert_eq!(
            next(),
            json!({ "state": state, "lastSuccess": last_success })
        );

        let channel = json!({ "channelId": 7 });
        assert_ok!(invoke(&app, "unsubscribe_ogn_status", channel));
        assert!(app.state::<OgnSubscriptions>().is_empty());
    }
}
