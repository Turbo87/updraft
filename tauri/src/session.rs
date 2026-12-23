use crate::debug_recording::RecordingSource;
use crate::driver::DriverHandle;
use crate::internal_gps::core_fix;
use std::time::Duration;
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri_plugin_updraft::{Constellation, Fix as ReportedFix, Satellite as ReportedSatellite};
use tokio::sync::mpsc;
use updraft_core::{InternalGps, Satellite};
use updraft_units::Length;

/// Builds the channel a platform session reports its GNSS fixes on.
///
/// The shell turns the platform's wire value into a domain value here, so the
/// core never learns what a platform fix looks like. Unlike a byte transport
/// there is no framing to defer to the core: the platform already delivers
/// structure.
///
/// Each fix also goes to `recording` as the platform sent it. A fix that
/// cannot be read is recorded too, with the current time.
pub fn fix_channel(handle: DriverHandle, recording: RecordingSource) -> Channel {
    let (sender, mut receiver) = mpsc::unbounded_channel();
    tauri::async_runtime::spawn(async move {
        while let Some(gps) = receiver.recv().await {
            if handle.send(gps).await.is_err() {
                break;
            }
        }
    });

    Channel::new(move |body: InvokeResponseBody| {
        let json = match body {
            InvokeResponseBody::Json(json) => json.into_bytes(),
            InvokeResponseBody::Raw(raw) => raw,
        };
        match serde_json::from_slice::<ReportedFix>(&json) {
            Ok(reported) => {
                let received_at = Duration::from_nanos(reported.received_at_nanos);
                recording.record_at(received_at, &json);
                let _ = sender.send(internal_gps(reported));
            }
            // A fix that cannot be read is a map that stops moving, which
            // looks exactly like a receiver with no signal.
            Err(error) => {
                recording.record(&json);
                tracing::error!(%error, "Discarded an unreadable GNSS fix");
            }
        }
        Ok(())
    })
}

/// Converts a fix that the platform reported, with the values that only the IGC log needs.
fn internal_gps(reported: ReportedFix) -> InternalGps {
    let satellites = reported.used_satellites.as_ref();
    InternalGps {
        accuracy: reported.horizontal_accuracy_meters.map(Length::from_meters),
        satellites: satellites.map(|it| it.iter().map(core_satellite).collect()),
        is_mock: reported.mock,
        measured_at: reported.elapsed_realtime_nanos.map(Duration::from_nanos),
        ..InternalGps::new(core_fix(reported))
    }
}

fn core_satellite(reported: &ReportedSatellite) -> Satellite {
    match reported.constellation {
        Constellation::Gps => Satellite::Gps(reported.number),
        Constellation::Glonass => Satellite::Glonass(reported.number),
        _ => Satellite::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_recording::tests::{recording_names, summarize};
    use crate::debug_recording::{DebugRecorder, monotonic_now};
    use crate::test_support::spawn_driver;
    use approx::assert_abs_diff_eq;
    use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
    use std::time::Duration;
    use tokio::sync::mpsc;
    use tokio::time::{Instant, timeout, timeout_at};
    use tracing_test::traced_test;
    use updraft_core::{AirspaceState, Instruments, SettingsSnapshot, Topic, UsedSatellites};

    const PATIENCE: Duration = Duration::from_secs(5);

    const COMPLETE: &str = r#"{
        "latitudeDegrees": 50.823,
        "longitudeDegrees": 6.186,
        "unixTimeMilliseconds": 1767268800000,
        "altitudeEllipsoidMeters": 247.0,
        "trackDegrees": 270.0,
        "groundSpeedMetersPerSecond": 23.15,
        "horizontalAccuracyMeters": 3.79,
        "usedSatellites": [
            {"constellation": "gps", "number": 12},
            {"constellation": "glonass", "number": 3},
            {"constellation": "galileo", "number": 12}
        ],
        "mock": false,
        "elapsedRealtimeNanos": 2000000000,
        "receivedAtNanos": 1000000000
    }"#;

    /// `COMPLETE` with one optional field renamed, as a drifted
    /// `Location.toFix()` would send it.
    const RENAMED_OPTIONAL: &str = r#"{
        "latitudeDegrees": 50.823,
        "longitudeDegrees": 6.186,
        "unixTimeMilliseconds": 1767268800000,
        "altitudeEllipsoidMeters": 247.0,
        "trackDegreesss": 270.0,
        "groundSpeedMetersPerSecond": 23.15,
        "horizontalAccuracyMeters": 3.79,
        "usedSatellites": [{"constellation": "gps", "number": 12}],
        "mock": false,
        "elapsedRealtimeNanos": 2000000000,
        "receivedAtNanos": 1000000000
    }"#;

    /// What the platform reports while the receiver has a position, but none of
    /// the optional values yet.
    const POSITION_ONLY: &str = r#"{
        "latitudeDegrees": 51.0,
        "longitudeDegrees": 7.0,
        "unixTimeMilliseconds": 1767268801000,
        "altitudeEllipsoidMeters": null,
        "trackDegrees": null,
        "groundSpeedMetersPerSecond": null,
        "horizontalAccuracyMeters": null,
        "usedSatellites": null,
        "mock": false,
        "elapsedRealtimeNanos": 2000000000,
        "receivedAtNanos": 1000000000
    }"#;

    #[test]
    fn fix_has_the_values_for_the_igc_log() {
        let gps = |payload| internal_gps(assert_ok!(serde_json::from_str(payload)));

        let complete = gps(COMPLETE);
        assert_some_eq!(complete.accuracy, Length::from_meters(3.79));
        let satellites = [Satellite::Gps(12), Satellite::Glonass(3), Satellite::Other];
        assert_some_eq!(complete.satellites, UsedSatellites::from_iter(satellites));
        assert_some_eq!(complete.is_mock, false);
        assert_some_eq!(complete.measured_at, Duration::from_secs(2));

        let position_only = gps(POSITION_ONLY);
        assert_none!(position_only.accuracy);
        assert_none!(position_only.satellites);
    }

    fn driver() -> DriverHandle {
        spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        )
    }

    fn topic_stream(handle: &DriverHandle) -> mpsc::UnboundedReceiver<Topic> {
        let (sender, receiver) = mpsc::unbounded_channel();
        handle.subscribe(Box::new(move |topic: &Topic| {
            sender.send(topic.clone()).is_ok()
        }));
        receiver
    }

    fn report(channel: &Channel, payload: &str) {
        channel
            .send(InvokeResponseBody::Json(payload.to_owned()))
            .expect("the channel accepts the payload");
    }

    /// Returns a fix that the app received at `received_at`.
    fn fix_received_at(received_at: Duration) -> String {
        let nanos = received_at.as_nanos();
        format!(
            r#"{{"latitudeDegrees":50.823,"longitudeDegrees":6.186,"unixTimeMilliseconds":1767268800000,"altitudeEllipsoidMeters":null,"trackDegrees":null,"groundSpeedMetersPerSecond":null,"horizontalAccuracyMeters":3.79,"usedSatellites":[{{"constellation":"gps","number":12}}],"mock":false,"elapsedRealtimeNanos":2000000000,"receivedAtNanos":{nanos}}}"#
        )
    }

    /// Reports each payload on a fix channel and returns the summary of the
    /// debug recording.
    async fn record(payloads: &[&str]) -> String {
        let directory = assert_ok!(tempfile::tempdir());
        let recorder = assert_ok!(DebugRecorder::spawn(
            directory.path().to_owned(),
            "Updraft".to_owned()
        ));
        let channel = fix_channel(driver(), recorder.internal_gps());
        recorder.start();
        for payload in payloads {
            report(&channel, payload);
        }
        assert_ok!(recorder.stop().await);

        let names = recording_names(directory.path());
        assert_eq!(names.len(), 1);
        summarize(&directory.path().join(&names[0]))
    }

    #[tokio::test]
    async fn fixes_reach_the_debug_recording_with_their_receive_time() {
        // The recorder clamps a time before the start of the file to the start.
        let received_at = monotonic_now() + Duration::from_secs(1);
        let later = received_at + Duration::from_millis(1_500);

        let summary = record(&[&fix_received_at(received_at), &fix_received_at(later)]).await;

        let summary = summary
            .replace(&later.as_nanos().to_string(), "SECOND")
            .replace(&received_at.as_nanos().to_string(), "FIRST");
        insta::assert_snapshot!(summary, @r#"
        interface {"sensor":"gps","transport":"internal"}
        packet interface=0 dissector=json after=0ns data="{\"latitudeDegrees\":50.823,\"longitudeDegrees\":6.186,\"unixTimeMilliseconds\":1767268800000,\"altitudeEllipsoidMeters\":null,\"trackDegrees\":null,\"groundSpeedMetersPerSecond\":null,\"horizontalAccuracyMeters\":3.79,\"usedSatellites\":[{\"constellation\":\"gps\",\"number\":12}],\"mock\":false,\"elapsedRealtimeNanos\":2000000000,\"receivedAtNanos\":FIRST}"
        packet interface=0 dissector=json after=1.5s data="{\"latitudeDegrees\":50.823,\"longitudeDegrees\":6.186,\"unixTimeMilliseconds\":1767268800000,\"altitudeEllipsoidMeters\":null,\"trackDegrees\":null,\"groundSpeedMetersPerSecond\":null,\"horizontalAccuracyMeters\":3.79,\"usedSatellites\":[{\"constellation\":\"gps\",\"number\":12}],\"mock\":false,\"elapsedRealtimeNanos\":2000000000,\"receivedAtNanos\":SECOND}"
        "#);
    }

    #[tokio::test]
    #[traced_test]
    async fn unreadable_fixes_reach_the_debug_recording() {
        let summary = record(&[r#"{"latitudeDegrees":"north"}"#]).await;

        insta::assert_snapshot!(summary, @r#"
        interface {"sensor":"gps","transport":"internal"}
        packet interface=0 dissector=json after=0ns data="{\"latitudeDegrees\":\"north\"}"
        "#);
        assert!(logs_contain("Discarded an unreadable GNSS fix"));
    }

    async fn next_instruments(receiver: &mut mpsc::UnboundedReceiver<Topic>) -> Instruments {
        loop {
            let received = timeout(PATIENCE, receiver.recv())
                .await
                .expect("an instruments topic within the timeout");
            let Topic::Instruments(instruments) = assert_some!(received) else {
                continue;
            };
            return instruments;
        }
    }

    /// Awaits topics until one reports the given latitude, so neither the
    /// onboarding emission of empty state nor an earlier fix is counted.
    ///
    /// The deadline bounds the whole search rather than each receive, so a
    /// latitude that never arrives fails instead of spinning for as long as
    /// the core keeps emitting.
    async fn instruments_at(
        receiver: &mut mpsc::UnboundedReceiver<Topic>,
        latitude_degrees: f64,
    ) -> Instruments {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let received = timeout_at(deadline, receiver.recv())
                .await
                .expect("a topic at that latitude within the timeout");
            let Topic::Instruments(instruments) = assert_some!(received) else {
                continue;
            };
            if instruments
                .gps
                .is_some_and(|gps| gps.position.latitude_degrees == latitude_degrees)
            {
                return instruments;
            }
        }
    }

    #[tokio::test]
    async fn reported_fixes_reach_the_instruments_topic() {
        let handle = driver();
        let mut topics = topic_stream(&handle);

        report(&fix_channel(handle, RecordingSource::detached()), COMPLETE);

        let instruments = instruments_at(&mut topics, 50.823).await;
        let gps = assert_some!(instruments.gps);
        assert_eq!(gps.position.longitude_degrees, 6.186_f64);
        assert_some_eq!(gps.track_degrees, 270.0_f64);
        assert_some_eq!(gps.ground_speed_meters_per_second, 23.15_f64);

        // The geoid sits some 46.5 m above the ellipsoid here, so the MSL
        // altitude lands near 200 m. The tolerance leaves the core free to
        // refine its geoid model while still missing every other field of the
        // fix, the nearest of which is the uncorrected ellipsoidal altitude,
        // 46.5 m away.
        assert_abs_diff_eq!(assert_some!(gps.altitude_meters), 200.5, epsilon = 10.0);
    }

    #[tokio::test]
    async fn absent_values_leave_the_previous_reading_alone() {
        let handle = driver();
        let mut topics = topic_stream(&handle);
        let channel = fix_channel(handle, RecordingSource::detached());

        report(&channel, COMPLETE);
        let flying = instruments_at(&mut topics, 50.823).await;

        report(&channel, POSITION_ONLY);
        let landed = instruments_at(&mut topics, 51.0).await;

        let flying = assert_some!(flying.gps);
        let landed = assert_some!(landed.gps);
        assert_eq!(landed.track_degrees, flying.track_degrees);
        assert_eq!(
            landed.ground_speed_meters_per_second,
            flying.ground_speed_meters_per_second
        );
        assert_eq!(landed.altitude_meters, flying.altitude_meters);
    }

    #[tokio::test]
    async fn back_to_back_reported_fixes_preserve_channel_order() {
        let handle = driver();
        let mut topics = topic_stream(&handle);
        let channel = fix_channel(handle, RecordingSource::detached());

        report(&channel, COMPLETE);
        report(&channel, POSITION_ONLY);

        let first = instruments_at(&mut topics, 50.823).await;
        let second = instruments_at(&mut topics, 51.0).await;

        assert_eq!(assert_some!(first.gps).position.latitude_degrees, 50.823);
        assert_eq!(assert_some!(second.gps).position.latitude_degrees, 51.0);
    }

    #[tokio::test]
    #[traced_test]
    async fn payloads_that_are_not_fixes_reach_nothing() {
        let handle = driver();
        let mut topics = topic_stream(&handle);
        let channel = fix_channel(handle, RecordingSource::detached());

        let onboarding = next_instruments(&mut topics).await;
        assert_eq!(onboarding, Instruments::default());

        report(&channel, "{}");
        report(&channel, COMPLETE);

        // A driver that emitted nothing at all, for any reason, would also
        // pass a bare timeout on the malformed payload. Sending a well-formed
        // fix right behind it and requiring it to be the next instruments topic
        // proves both that the malformed payload reached no topic of its own
        // and that the driver kept running.
        let instruments = next_instruments(&mut topics).await;
        assert_eq!(
            assert_some!(instruments.gps).position.latitude_degrees,
            50.823
        );

        assert!(logs_contain("Discarded an unreadable GNSS fix"));
    }

    /// A renamed optional field has to fail the fix rather than deserialize to
    /// `None`. Dropped instead, it would leave the instrument it feeds holding
    /// its last reading while the position kept moving, which is the one
    /// failure a pilot cannot see.
    #[tokio::test]
    #[traced_test]
    async fn renamed_optional_field_is_rejected_rather_than_dropped() {
        let handle = driver();
        let mut topics = topic_stream(&handle);
        let channel = fix_channel(handle, RecordingSource::detached());

        let onboarding = next_instruments(&mut topics).await;
        assert_eq!(onboarding, Instruments::default());

        report(&channel, RENAMED_OPTIONAL);
        report(&channel, COMPLETE);

        // The well-formed fix behind it must be the next instruments topic: anything
        // the renamed payload published would arrive first and carry a track
        // of `None`.
        let instruments = next_instruments(&mut topics).await;
        assert_some_eq!(assert_some!(instruments.gps).track_degrees, 270.0_f64);

        assert!(logs_contain("Discarded an unreadable GNSS fix"));
    }
}
