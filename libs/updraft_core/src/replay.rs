use serde::Serialize;
use std::num::NonZeroU32;

/// The state of the replay that the app shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ReplayStatus {
    pub file_name: String,
    /// The mode clock as UTC in milliseconds since the Unix epoch.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unix_milliseconds: i64,
    /// The running seek, or `None` without one. The clock keeps its value until the seek ends.
    pub seek: Option<ReplaySeek>,
    pub playback: Playback,
    /// How many times faster than the flight the replay plays. It also applies after a pause.
    pub speed: NonZeroU32,
}

/// A seek that moves the replay to another time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ReplaySeek {
    /// The UTC in milliseconds since the Unix epoch to which the seek goes.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub target: i64,
    /// The share of the flight data that the seek has applied, from 0 to 100. A seek back applies
    /// the data from the start of the file.
    pub percent: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum Playback {
    Playing,
    Paused,
    /// The replay is at the end of the file and cannot play on.
    Ended,
}
