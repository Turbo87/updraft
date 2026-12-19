use crate::flight_recording::{FlightRecordingPath, trail_samples};
use crate::modes::{ModeId, Modes};
use serde::Serialize;
use std::str::FromStr;
use std::sync::Arc;
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, Manager};

/// Serves the flight recording samples of the mode in the `mode` query value
/// with a UTC at or after the `since` query value in Unix milliseconds.
pub async fn trail_resource_response<R: tauri::Runtime>(
    app: AppHandle<R>,
    query: Option<String>,
) -> Response<Vec<u8>> {
    let query = query.as_deref().unwrap_or_default();
    let (Some(since), Some(mode)) = (query_value(query, "since"), query_value(query, "mode"))
    else {
        return empty_response(StatusCode::BAD_REQUEST);
    };
    if mode != ModeId::NORMAL {
        let Some(mut samples) = app.state::<Arc<Modes>>().overlay_trail(mode) else {
            return empty_response(StatusCode::NOT_FOUND);
        };
        samples.retain(|sample| sample.unix_milliseconds >= since);
        return json_response(&samples);
    }
    let path = app.state::<FlightRecordingPath>().0.clone();
    let samples = tauri::async_runtime::spawn_blocking(move || trail_samples(&path, since)).await;
    match samples {
        Ok(Ok(samples)) => json_response(&samples),
        Ok(Err(error)) => {
            tracing::warn!(%error, "Could not read the flight recording for the trail resource");
            empty_response(StatusCode::SERVICE_UNAVAILABLE)
        }
        Err(error) => {
            tracing::warn!(%error, "Trail resource worker failed");
            empty_response(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub fn query_value<T: FromStr>(query: &str, name: &str) -> Option<T> {
    let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
    pairs.find(|(key, _)| *key == name)?.1.parse().ok()
}

/// Serves a value that changes while the app runs.
pub fn json_response(value: &impl Serialize) -> Response<Vec<u8>> {
    Response::builder()
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CACHE_CONTROL, "no-store")
        .body(serde_json::to_vec(value).expect("the resource should serialize as JSON"))
        .expect("the fixed JSON response should be valid")
}

pub fn empty_response(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .body(Vec::new())
        .expect("the fixed empty response should be valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight_recording::FlightRecording;
    use crate::flight_recording::RecordingWrite::{RecordSample, StartRecording};
    use crate::flight_recording::tests::{COVERED, SYSTEM_UTC, sample, terrain};
    use claims::assert_ok;
    use serde_json::Value;
    use tauri::test::mock_app;
    use tracing_test::traced_test;

    async fn request(path: &std::path::Path, query: Option<&str>) -> Response<Vec<u8>> {
        let app = mock_app();
        app.manage(FlightRecordingPath(path.to_owned()));
        trail_resource_response(app.handle().clone(), query.map(str::to_owned)).await
    }

    #[tokio::test]
    async fn serves_the_samples_since_the_requested_utc() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        let mut recording = assert_ok!(FlightRecording::open(&path, terrain(directory.path())));
        let uncovered = (50.0, 20.0);
        let mut without_altitude = sample(4_000, COVERED);
        without_altitude.altitude_msl = None;
        without_altitude.relative_vario = None;
        assert_ok!(recording.write(&StartRecording(sample(1_000, COVERED)), SYSTEM_UTC));
        assert_ok!(recording.write(&RecordSample(sample(2_000, COVERED)), SYSTEM_UTC));
        assert_ok!(recording.write(&RecordSample(sample(3_000, uncovered)), SYSTEM_UTC));
        assert_ok!(recording.write(&RecordSample(without_altitude), SYSTEM_UTC));

        let response = request(&path, Some("since=2000&mode=0")).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let body: Value = assert_ok!(serde_json::from_slice(response.body()));
        insta::assert_json_snapshot!(body, @r#"
        [
          {
            "altitudeAglMeters": 1100.0,
            "altitudeMslMeters": 1200.0,
            "estimatedNettoMetersPerSecond": 1.75,
            "estimatedRelativeVarioMetersPerSecond": 0.75,
            "nettoMetersPerSecond": 2.0,
            "position": {
              "latitudeDegrees": 46.0,
              "longitudeDegrees": 2.0
            },
            "relativeVarioMetersPerSecond": 1.0,
            "unixMilliseconds": 2000,
            "varioMetersPerSecond": 1.5,
            "verticalSpeedMetersPerSecond": 1.25
          },
          {
            "altitudeAglMeters": 1200.0,
            "altitudeMslMeters": 1200.0,
            "estimatedNettoMetersPerSecond": 1.75,
            "estimatedRelativeVarioMetersPerSecond": 0.75,
            "nettoMetersPerSecond": 2.0,
            "position": {
              "latitudeDegrees": 50.0,
              "longitudeDegrees": 20.0
            },
            "relativeVarioMetersPerSecond": 1.0,
            "unixMilliseconds": 3000,
            "varioMetersPerSecond": 1.5,
            "verticalSpeedMetersPerSecond": 1.25
          },
          {
            "altitudeAglMeters": null,
            "altitudeMslMeters": null,
            "estimatedNettoMetersPerSecond": 1.75,
            "estimatedRelativeVarioMetersPerSecond": 0.75,
            "nettoMetersPerSecond": 2.0,
            "position": {
              "latitudeDegrees": 46.0,
              "longitudeDegrees": 2.0
            },
            "relativeVarioMetersPerSecond": null,
            "unixMilliseconds": 4000,
            "varioMetersPerSecond": 1.5,
            "verticalSpeedMetersPerSecond": 1.25
          }
        ]
        "#);
    }

    #[tokio::test]
    async fn rejects_a_request_without_valid_query_values() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state.sqlite");
        assert_ok!(FlightRecording::open(&path, terrain(directory.path())));

        for query in [
            None,
            Some(""),
            Some("since=&mode=0"),
            Some("since=1.5&mode=0"),
            Some("from=0&mode=0"),
            Some("since=0"),
            Some("since=0&mode=-1"),
        ] {
            let response = request(&path, query).await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{query:?}");
        }
    }

    #[tokio::test]
    #[traced_test]
    async fn missing_flight_recording_returns_service_unavailable() {
        let directory = tempfile::tempdir().unwrap();

        let response = request(
            &directory.path().join("state.sqlite"),
            Some("since=0&mode=0"),
        )
        .await;

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(logs_contain(
            "Could not read the flight recording for the trail resource"
        ));
    }
}
