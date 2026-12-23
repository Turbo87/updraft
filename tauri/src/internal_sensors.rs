//! Passes the samples of the internal barometer to the core and to debug
//! recordings.
//!
//! The core uses them only for the IGC log. Debug recordings keep them for work
//! on sensor fusion.

use crate::debug_recording::RecordingSource;
use crate::driver::DriverHandle;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tauri::ipc::{Channel, InvokeResponseBody};
use tokio::sync::mpsc;
use updraft_core::{InternalBarometer, PressureSample};
use updraft_units::Pressure;

/// The samples that the platform sends in one message.
///
/// `BarometerSource.kt` sends it. A change of the fields must include both
/// files.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Batch {
    /// The time at which the platform sent the batch, on the clock of
    /// [`crate::debug_recording::monotonic_now()`].
    received_at_nanos: u64,
    /// The time at which the platform sent the batch, on the clock of the
    /// sample timestamps.
    elapsed_realtime_nanos: u64,
    samples: Vec<BarometerSample>,
}

/// One sample of the barometer, as the debug recording stores it.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct BarometerSample {
    /// The time of the sample on the clock of `elapsedRealtimeNanos`.
    timestamp_nanos: u64,
    hectopascals: f32,
}

impl Batch {
    /// Returns the time of `sample` on the clock of `received_at_nanos`.
    ///
    /// The two clocks have a different origin, but the same rate. A sample
    /// that is newer than the batch gets the time of the batch.
    fn time_of(&self, sample: &BarometerSample) -> Duration {
        let age = self
            .elapsed_realtime_nanos
            .saturating_sub(sample.timestamp_nanos);
        Duration::from_nanos(self.received_at_nanos.saturating_sub(age))
    }

    /// Returns the samples for the core, on the clock of the sample timestamps.
    fn pressures(&self) -> InternalBarometer {
        let samples = self.samples.iter().map(|sample| PressureSample {
            measured_at: Duration::from_nanos(sample.timestamp_nanos),
            pressure: Pressure::from_hectopascals(sample.hectopascals.into()),
        });
        InternalBarometer(samples.collect())
    }
}

/// Builds the channel on which the platform reports batches of barometer
/// samples.
///
/// Each batch goes to the core. Each sample also goes to `recording` as one
/// packet, with the time of the sample. A batch that cannot be read is recorded
/// as one packet with the current time.
pub fn barometer_channel(handle: DriverHandle, recording: RecordingSource) -> Channel {
    let (sender, mut receiver) = mpsc::unbounded_channel();
    tauri::async_runtime::spawn(async move {
        while let Some(pressures) = receiver.recv().await {
            if handle.send(pressures).await.is_err() {
                break;
            }
        }
    });

    Channel::new(move |body: InvokeResponseBody| {
        let json = match body {
            InvokeResponseBody::Json(json) => json.into_bytes(),
            InvokeResponseBody::Raw(raw) => raw,
        };
        match serde_json::from_slice::<Batch>(&json) {
            Ok(batch) => {
                let _ = sender.send(batch.pressures());
                for sample in &batch.samples {
                    // The serialization of a struct of numbers cannot fail.
                    let data = serde_json::to_vec(sample).unwrap_or_default();
                    recording.record_at(batch.time_of(sample), &data);
                }
            }
            Err(error) => {
                recording.record(&json);
                tracing::warn!(%error, "Discarded an unreadable barometer batch");
            }
        }
        Ok(())
    })
}

/// Runs the internal barometer until the process ends. It sends its samples on `samples`.
#[cfg(target_os = "android")]
pub fn start_barometer<R: tauri::Runtime>(app: tauri::AppHandle<R>, samples: Channel) {
    use tauri_plugin_updraft::UpdraftMobileExt;

    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = app.updraft_mobile().start_barometer(samples) {
            tracing::warn!(%error, "Could not start the barometer");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_recording::tests::{recording_names, summarize};
    use crate::debug_recording::{DebugRecorder, monotonic_now};
    use crate::test_support::spawn_driver;
    use claims::assert_ok;
    use std::time::Duration;
    use tracing_test::traced_test;
    use updraft_core::{AirspaceState, SettingsSnapshot};

    fn report(channel: &Channel, payload: &str) {
        channel
            .send(InvokeResponseBody::Json(payload.to_owned()))
            .expect("the channel accepts the payload");
    }

    /// Reports each payload on a barometer channel and returns the summary of
    /// the debug recording.
    async fn record(payloads: &[&str]) -> String {
        let driver = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let directory = assert_ok!(tempfile::tempdir());
        let recorder = assert_ok!(DebugRecorder::spawn(
            directory.path().to_owned(),
            "Updraft".to_owned()
        ));
        let channel = barometer_channel(driver, recorder.barometer());
        recorder.start();
        for payload in payloads {
            report(&channel, payload);
        }
        assert_ok!(recorder.stop().await);

        let names = recording_names(directory.path());
        assert_eq!(names.len(), 1);
        summarize(&directory.path().join(&names[0]))
    }

    #[test]
    fn samples_for_the_core_have_their_sensor_time() {
        let batch = r#"{"receivedAtNanos":5,"elapsedRealtimeNanos":8000000000,"samples":[{"timestampNanos":7850000000,"hectopascals":1013.25},{"timestampNanos":7890000000,"hectopascals":1013.5}]}"#;
        let batch: Batch = assert_ok!(serde_json::from_str(batch));

        let sample = |milliseconds, hectopascals| PressureSample {
            measured_at: Duration::from_millis(milliseconds),
            pressure: Pressure::from_hectopascals(hectopascals),
        };
        let expected = vec![sample(7_850, 1013.25), sample(7_890, 1013.5)];
        assert_eq!(batch.pressures(), InternalBarometer(expected));
    }

    #[tokio::test]
    async fn each_sample_reaches_the_debug_recording_at_its_sensor_time() {
        // The recorder clamps a time before the start of the file to the start.
        let sent_at = monotonic_now() + Duration::from_secs(1);
        let nanos = sent_at.as_nanos();
        // The sensor clock is 7 s ahead of the clock of the recording. The
        // samples are 150 ms and 110 ms old when the batch is sent.
        let batch = format!(
            r#"{{"receivedAtNanos":{nanos},"elapsedRealtimeNanos":8000000000,"samples":[{{"timestampNanos":7850000000,"hectopascals":1013.25}},{{"timestampNanos":7890000000,"hectopascals":1013.3}}]}}"#
        );

        let summary = record(&[&batch]).await;

        insta::assert_snapshot!(summary, @r#"
        interface {"sensor":"barometer","transport":"internal"}
        packet interface=0 dissector=json after=0ns data="{\"timestampNanos\":7850000000,\"hectopascals\":1013.25}"
        packet interface=0 dissector=json after=40ms data="{\"timestampNanos\":7890000000,\"hectopascals\":1013.3}"
        "#);
    }

    #[tokio::test]
    #[traced_test]
    async fn unreadable_batches_reach_the_debug_recording_as_one_packet() {
        let summary = record(&[r#"{"receivedAtNanos":"now","samples":[]}"#]).await;

        insta::assert_snapshot!(summary, @r#"
        interface {"sensor":"barometer","transport":"internal"}
        packet interface=0 dissector=json after=0ns data="{\"receivedAtNanos\":\"now\",\"samples\":[]}"
        "#);
        assert!(logs_contain("Discarded an unreadable barometer batch"));
    }
}
