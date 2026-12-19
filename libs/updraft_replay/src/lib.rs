//! Loads recorded flights from NMEA and IGC files for a replay.
//!
//! A [`Replay`] holds the flight as NMEA bytes, also when the source is an IGC
//! file. The NMEA parsers for live devices can then also read the replay.

mod altitude_profile;
mod replay;
#[cfg(test)]
mod traffic_test;

pub use altitude_profile::{AltitudePoint, AltitudeProfile, AltitudeSource, altitude};
pub use replay::{Replay, ReplayError, ReplayEvent, has_fix};
