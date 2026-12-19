use serde::{Deserialize, Serialize};
use updraft_aircraft_presets::Seats;

/// The number and the arrangement of the seats of an aircraft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum SeatLayout {
    One,
    /// Two seats, one behind the other.
    Tandem,
    /// Two seats beside each other. Both have the same distance from the datum.
    SideBySide,
}

impl From<Seats> for SeatLayout {
    fn from(seats: Seats) -> Self {
        match seats {
            Seats::One { .. } => Self::One,
            Seats::Tandem { .. } => Self::Tandem,
            Seats::SideBySide { .. } => Self::SideBySide,
        }
    }
}
