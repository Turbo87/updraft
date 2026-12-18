//! The network state that all online features share.

#[cfg(any(target_os = "android", test))]
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri_plugin_updraft::DefaultNetwork;
#[cfg(any(target_os = "android", test))]
use tokio::sync::watch;

/// The network access that the platform reports for this device.
///
/// This is only a hint. It does not prove that a server is reachable, and the platform can
/// report a lost connection late. Each online feature must handle failed requests in every
/// state and owns its request rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkState {
    /// The platform does not report its network. Send requests as usual.
    Unknown,
    /// Requests cannot succeed now. A feature can pause until the state changes.
    Unavailable,
    /// A network is available, but the platform did not confirm internet access. Send
    /// requests as usual, because they can succeed.
    Unvalidated,
    /// The platform confirmed internet access.
    Validated,
}

impl From<DefaultNetwork> for NetworkState {
    fn from(network: DefaultNetwork) -> Self {
        match network {
            DefaultNetwork::Present {
                internet: true,
                validated,
                suspended: false,
                blocked: false,
            } => match validated {
                true => Self::Validated,
                false => Self::Unvalidated,
            },
            _ => Self::Unavailable,
        }
    }
}

/// Builds the channel on which the platform reports its default network.
///
/// The channel writes each change to `state`. It ignores reports that do not change the
/// state, because Android also reports changes of the signal strength.
#[cfg(any(target_os = "android", test))]
pub fn report_channel(state: watch::Sender<NetworkState>) -> Channel {
    Channel::new(move |body: InvokeResponseBody| {
        let report = body.deserialize::<DefaultNetwork>();
        let new_state = match &report {
            Ok(network) => NetworkState::from(*network),
            Err(error) => {
                tracing::error!(%error, "Could not read a network report");
                NetworkState::Unknown
            }
        };
        state.send_if_modified(|state| {
            let changed = *state != new_state;
            if changed {
                tracing::debug!(?report, from = ?state, to = ?new_state, "Network state changed");
                *state = new_state;
            }
            changed
        });
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use tracing_test::traced_test;

    const USABLE: DefaultNetwork = DefaultNetwork::Present {
        internet: true,
        validated: true,
        suspended: false,
        blocked: false,
    };

    fn present(internet: bool, validated: bool, suspended: bool, blocked: bool) -> NetworkState {
        NetworkState::from(DefaultNetwork::Present {
            internet,
            validated,
            suspended,
            blocked,
        })
    }

    #[test]
    fn only_a_usable_internet_network_is_available() {
        assert_eq!(NetworkState::from(USABLE), NetworkState::Validated);
        assert_eq!(
            present(true, false, false, false),
            NetworkState::Unvalidated
        );

        let unavailable = [
            NetworkState::from(DefaultNetwork::Absent),
            present(false, true, false, false),
            present(true, true, true, false),
            present(true, true, false, true),
        ];
        assert_eq!(unavailable, [NetworkState::Unavailable; 4]);
    }

    fn report(channel: &Channel, payload: &str) {
        assert_ok!(channel.send(InvokeResponseBody::Json(payload.to_owned())));
    }

    #[test]
    fn reports_wake_receivers_only_when_the_state_changes() {
        let state = watch::Sender::new(NetworkState::Unknown);
        let mut receiver = state.subscribe();
        let channel = report_channel(state);

        report(&channel, r#"{"status":"absent"}"#);
        assert!(assert_ok!(receiver.has_changed()));
        assert_eq!(*receiver.borrow_and_update(), NetworkState::Unavailable);

        report(&channel, r#"{"status":"absent"}"#);
        assert!(!assert_ok!(receiver.has_changed()));
    }

    /// Features can pause in the unavailable state, so an unreadable report must not leave
    /// them there.
    #[test]
    #[traced_test]
    fn unreadable_report_makes_the_state_unknown() {
        let state = watch::Sender::new(NetworkState::Unavailable);
        let receiver = state.subscribe();

        report(&report_channel(state), "{}");

        assert_eq!(*receiver.borrow(), NetworkState::Unknown);
        assert!(logs_contain("Could not read a network report"));
    }
}
