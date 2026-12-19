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
    /// The UTC in milliseconds since the Unix epoch to which a seek goes, or `None` without a seek.
    /// The clock keeps its value until the seek ends.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub seek_target: Option<i64>,
    pub playback: Playback,
    /// How many times faster than the flight the replay plays. It also applies after a pause.
    pub speed: NonZeroU32,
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
