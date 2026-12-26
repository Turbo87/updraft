//! Serves the altitudes and the engine runs of a replay for the graph in the replay bar.

use super::timeline::Timeline;
use crate::modes::{ModeId, Modes};
use crate::trail_resource::{empty_response, json_response, query_value};
use serde::Serialize;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;
use tauri::http::{Response, StatusCode};
use tauri::{AppHandle, Manager};
use updraft_replay::{AltitudePoint, AltitudeProfile};

/// The time range, the altitudes, and the engine runs of a complete file. All times are Unix
/// milliseconds in UTC.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(Default))]
#[serde(rename_all = "camelCase")]
pub struct ReplayProfile {
    start: i64,
    /// The time of the last data, at which the playback ends.
    end: i64,
    /// `None` when the file has no GPS position.
    first_fix: Option<i64>,
    /// The altitudes from the first fix on.
    points: Vec<ProfilePoint>,
    /// All confirmed engine runs in time order, also when the active aircraft has no engine.
    engine_runs: Vec<ProfileEngineRun>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfilePoint {
    unix_milliseconds: i64,
    /// The GPS altitude above MSL, or the pressure altitude when the GPS altitude is missing.
    altitude_meters: f64,
}

#[derive(Debug, Serialize)]
struct ProfileEngineRun {
    start: i64,
    stop: i64,
}

impl ReplayProfile {
    /// `engine_runs` has the replay positions of each start and stop.
    pub fn new(
        timeline: &Timeline,
        profile: &AltitudeProfile,
        engine_runs: Vec<Range<Duration>>,
    ) -> Self {
        let utc = |at: Duration| timeline.utc(at).unix_milliseconds();
        let point = |AltitudePoint { at, altitude }: &AltitudePoint| ProfilePoint {
            unix_milliseconds: utc(*at),
            altitude_meters: altitude.as_meters(),
        };
        let engine_run = |run: Range<Duration>| ProfileEngineRun {
            start: utc(run.start),
            stop: utc(run.end),
        };
        Self {
            start: utc(Duration::ZERO),
            end: utc(timeline.duration()),
            first_fix: profile.first_fix.map(utc),
            points: profile.points.iter().map(point).collect(),
            engine_runs: engine_runs.into_iter().map(engine_run).collect(),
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
