use crate::connection::ConnectionState;
use crate::time::Timestamp;
use serde::Serialize;
use std::time::Duration;

/// How long a device receives data after its last sentence of a known type, and how long a new
/// connection stays unconfirmed without one.
///
/// A FLARM sends each second, but a link can lose the sentences of up to 3 seconds.
const SENTENCE_LIMIT: Duration = Duration::from_secs(5);

/// How long the last bytes of a device count as current.
///
/// This is shorter than [`SENTENCE_LIMIT`]. Otherwise a device that stops within a sentence would
/// have unreadable data for a moment, before it has no data.
const BYTES_LIMIT: Duration = Duration::from_secs(4);

/// Whether an external device is connected and sends data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ConnectionStatus {
    /// No connection exists, or it is too new to show that the device sends no usable data. A
    /// disabled device always has this status.
    #[default]
    NotConnected,
    /// The device is connected, but it sends nothing.
    NoData,
    /// The device sends bytes, but no sentence of a type that Updraft knows. A wrong baud rate
    /// has this effect.
    UnreadableData,
    /// The device sends sentences of a type that Updraft knows. They can be without usable
    /// values, for example before the first GPS fix.
    ReceivingData,
}

/// The times that decide the [`ConnectionStatus`] of a device.
#[derive(Debug, Default)]
pub struct ConnectionActivity {
    connected_at: Option<Timestamp>,
    bytes_at: Option<Timestamp>,
    sentence_at: Option<Timestamp>,
}

impl ConnectionActivity {
    pub fn changed(&mut self, state: ConnectionState, at: Timestamp) {
        self.connected_at = (state == ConnectionState::Connected).then_some(at);
    }

    /// Records received bytes. `has_known_sentence` tells whether they complete a sentence of a
    /// type that Updraft knows.
    pub fn received(&mut self, has_known_sentence: bool, at: Timestamp) {
        self.bytes_at = Some(at);
        if has_known_sentence {
            self.sentence_at = Some(at);
        }
    }

    pub fn status(&self, at: Timestamp) -> ConnectionStatus {
        let is_within = |time: Option<Timestamp>, limit| {
            time.is_some_and(|time| at.saturating_since(time) < limit)
        };
        if is_within(self.sentence_at, SENTENCE_LIMIT) {
            ConnectionStatus::ReceivingData
        } else if self.connected_at.is_none() || is_within(self.connected_at, SENTENCE_LIMIT) {
            ConnectionStatus::NotConnected
        } else if is_within(self.bytes_at, BYTES_LIMIT) {
            ConnectionStatus::UnreadableData
        } else {
            ConnectionStatus::NoData
        }
    }
}
