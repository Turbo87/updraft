//! Serves the altitudes of a replay for the graph in the replay bar.

use crate::modes::{ModeId, Modes};
use crate::trail_resource::{empty_response, json_response, query_value};
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;
use tauri::http::{Response, StatusCode};
use tauri::{AppHandle, Manager};
use updraft_core::UtcInstant;
use updraft_replay::{AltitudePoint, Replay};

/// The time range and the altitudes of a complete file. All times are Unix milliseconds in UTC.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayProfile {
    start: i64,
    /// The time of the last data, at which the playback ends.
    end: i64,
    /// `None` when the file has no GPS position.
    first_fix: Option<i64>,
    /// The altitudes from the first fix on.
    points: Vec<ProfilePoint>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfilePoint {
    unix_milliseconds: i64,
    /// The GPS altitude above MSL, or the pressure altitude when the GPS altitude is missing.
    altitude_meters: f64,
}

impl ReplayProfile {
    pub fn new(replay: &Replay) -> Self {
        let utc = |at: Duration| {
            UtcInstant::from_offset_date_time((replay.start() + at).into()).unix_milliseconds()
        };
        let profile = replay.altitude_profile();
        let point = |AltitudePoint { at, altitude }: &AltitudePoint| ProfilePoint {
            unix_milliseconds: utc(*at),
            altitude_meters: altitude.as_meters(),
        };
        Self {
            start: utc(Duration::ZERO),
            end: utc(replay.duration()),
            first_fix: profile.first_fix.map(utc),
            points: profile.points.iter().map(point).collect(),
        }
    }
}

/// Serves the profile of the replay in the `mode` query value.
pub fn replay_profile_response<R: tauri::Runtime>(
    app: &AppHandle<R>,
    query: Option<&str>,
) -> Response<Vec<u8>> {
    let Some(mode) = query_value::<ModeId>(query.unwrap_or_default(), "mode") else {
        return empty_response(StatusCode::BAD_REQUEST);
    };
    match app.state::<Arc<Modes>>().overlay_profile(mode) {
        Some(profile) => json_response(&*profile),
        None => empty_response(StatusCode::NOT_FOUND),
    }
}
