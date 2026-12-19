use bytes::Bytes;
use std::time::Duration;
use updraft_core::{Fix, UtcInstant};
use updraft_replay::Replay;

/// The data of a file for the core, at its replay positions.
///
/// A replay position is the time since the start of the replay.
pub struct Timeline {
    /// The UTC at position zero.
    pub start: UtcInstant,
    /// The number of external devices that deliver the data.
    pub devices: usize,
    /// The events in the order in which the core gets them. The positions never go back, but several
    /// events can have the same one.
    pub events: Vec<Event>,
}

/// The data that the app received in one piece.
pub struct Event {
    pub at: Duration,
    pub data: EventData,
    /// Whether a valid GPS position is complete with this data.
    pub has_fix: bool,
}

pub enum EventData {
    Bytes {
        /// The index of the device, in the order of the source priority.
        device: usize,
        bytes: Bytes,
    },
    InternalGps(Fix),
}

impl Timeline {
    /// The position of the last event.
    pub fn duration(&self) -> Duration {
        self.events.last().map_or(Duration::ZERO, |event| event.at)
    }

    /// The UTC at a replay position.
    pub fn utc(&self, position: Duration) -> UtcInstant {
        self.start.saturating_add(position)
    }
}

impl From<&Replay> for Timeline {
    /// Uses one device for the complete flight.
    fn from(replay: &Replay) -> Self {
        let events = replay.events().iter().map(|event| Event {
            at: event.at(),
            data: EventData::Bytes {
                device: 0,
                bytes: event.payload().clone(),
            },
            has_fix: event.has_fix(),
        });
        Self {
            start: UtcInstant::from_offset_date_time(replay.start().into()),
            devices: 1,
            events: events.collect(),
        }
    }
}
