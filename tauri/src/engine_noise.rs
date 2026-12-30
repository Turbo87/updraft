//! Calculates the engine noise level from the sound of the microphone, and passes it to the core.
//!
//! The core uses the levels for the IGC log and for the detection of engine runs. The debug recorder
//! uses them to start microphone audio. This module does not store the sound.

use crate::debug_recording::DebugRecorder;
use crate::driver::DriverHandle;
use base64::prelude::*;
use std::sync::Mutex;
use std::time::Duration;
use tauri::ipc::Channel;
use tauri_plugin_updraft::SoundBlock;
use tokio::sync::watch;
use updraft_core::{EngineNoiseSample, MicrophoneEngineNoise, Topic};
use updraft_engine_noise::EngineNoiseMeter;

/// The sample rate of the plugin in Hz.
const SAMPLE_RATE: u32 = 48_000;

/// With a longer time between the ends of two blocks, sound between them is missing.
const MAX_BLOCK_INTERVAL: Duration = Duration::from_secs(2);

/// Measures the engine noise in the blocks of one microphone.
#[derive(Default)]
struct Measurement {
    /// The meter for the present sound, or `None` while there is no sound.
    meter: Option<EngineNoiseMeter>,
    /// The end of the last block.
    last_block_at: Duration,
}

impl Measurement {
    /// Returns the levels at the end of a block.
    ///
    /// Android delivers samples of 0 when it withholds the sound, for example during a call. Such a
    /// block gives no level, because a low level would mean that the engine is off. After it, and
    /// after missing sound, the measurement starts again.
    ///
    /// # Errors
    ///
    /// Fails if the samples are not valid Base64.
    fn measure(&mut self, block: &SoundBlock) -> anyhow::Result<MicrophoneEngineNoise> {
        let samples = BASE64_STANDARD.decode(&block.samples)?;
        let samples = samples.as_chunks().0.iter().copied();
        let samples: Vec<_> = samples.map(i16::from_le_bytes).collect();

        let measured_at = Duration::from_nanos(block.elapsed_realtime_nanos);
        let interval = measured_at.saturating_sub(self.last_block_at);
        self.last_block_at = measured_at;
        if samples.iter().all(|sample| *sample == 0) {
            if self.meter.take().is_some() {
                tracing::info!("The microphone delivers only silence");
            }
            return Ok(MicrophoneEngineNoise(Vec::new()));
        }
        if interval > MAX_BLOCK_INTERVAL {
            self.meter = None;
        }

        let meter = match &mut self.meter {
            Some(meter) => meter,
            None => {
                let meter = EngineNoiseMeter::new(SAMPLE_RATE)?;
                tracing::info!("Engine noise measurement started");
                self.meter.insert(meter)
            }
        };
        let levels = meter.push(&samples).into_iter();
        let samples = levels.map(|level| EngineNoiseSample { measured_at, level });
        Ok(MicrophoneEngineNoise(samples.collect()))
    }
}

/// Builds the channel on which the platform reports the sound. The levels go to the core and to
/// `recorder`.
pub fn sound_channel(handle: DriverHandle, recorder: DebugRecorder) -> Channel {
    let measurement = Mutex::new(Measurement::default());
    Channel::new(move |body| {
        let block = body.deserialize::<SoundBlock>().map_err(Into::into);
        match block.and_then(|it| measurement.lock().unwrap().measure(&it)) {
            Ok(levels) => {
                for sample in &levels.0 {
                    recorder.engine_noise(sample.level);
                }
                handle.post(levels);
            }
            Err(error) => tracing::warn!(%error, "Discarded an unreadable block of sound"),
        }
        Ok(())
    })
}

/// Returns whether the pilot wants the measurement. The value is `None` until the driver reports the
/// setting.
pub fn follow_setting(driver: &DriverHandle) -> watch::Receiver<Option<bool>> {
    let (sender, receiver) = watch::channel(None);
    driver.subscribe(Box::new(move |topic| {
        if let Topic::Settings(settings) = topic {
            let is_enabled = Some(settings.microphone_engine_noise);
            sender.send_if_modified(|it| std::mem::replace(it, is_enabled) != is_enabled);
        }
        true
    }));
    receiver
}

/// Runs the microphone while the pilot wants the measurement, until the app ends.
///
/// `is_enabled` comes from [`follow_setting()`], and the sound goes to `blocks`.
#[cfg(target_os = "android")]
pub async fn run_microphone<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    mut is_enabled: watch::Receiver<Option<bool>>,
    blocks: Channel,
) {
    use tauri_plugin_updraft::UpdraftMobileExt;

    loop {
        let is_wanted = *is_enabled.borrow_and_update() == Some(true);
        let (app, blocks) = (app.clone(), blocks.clone());
        let switch = tauri::async_runtime::spawn_blocking(move || {
            let mobile = app.updraft_mobile();
            if is_wanted {
                mobile.start_sound(&blocks)
            } else {
                mobile.stop_sound()
            }
        });
        if let Ok(Err(error)) = switch.await {
            tracing::warn!(%error, is_wanted, "Could not start or stop the microphone");
        }
        if is_enabled.changed().await.is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_recording::audio::tests::recorder_in;
    use crate::test_support::spawn_driver;
    use claims::{assert_err, assert_ok};
    use tracing_test::traced_test;
    use updraft_core::{AirspaceState, ChangeSetting, SettingsSnapshot};

    /// Returns a quarter of a second of sound with the first ten harmonics of 40 Hz.
    ///
    /// The harmonics continue from one `index` to the next.
    fn engine(index: u64) -> Vec<i16> {
        let sample = |frame: u64| {
            let time = (index * 12_000 + frame) as f64 / f64::from(SAMPLE_RATE);
            let phase = std::f64::consts::TAU * 40. * time;
            let sound: f64 = (1..=10).map(|it| (phase * f64::from(it)).sin()).sum();
            (sound * 1_600.) as i16
        };
        (0..12_000).map(sample).collect()
    }

    fn block(milliseconds: u64, samples: &[i16]) -> SoundBlock {
        let samples = samples.iter().flat_map(|it| it.to_le_bytes());
        SoundBlock {
            elapsed_realtime_nanos: milliseconds * 1_000_000,
            samples: BASE64_STANDARD.encode(samples.collect::<Vec<_>>()),
        }
    }

    /// Measures 4 s of an engine and returns the levels.
    fn measure_engine(measurement: &mut Measurement, start: u64) -> Vec<u16> {
        let blocks = (0..16).map(|index| block(start + index * 250, &engine(index)));
        let samples = blocks.flat_map(|block| assert_ok!(measurement.measure(&block)).0);
        samples.map(|sample| sample.level).collect()
    }

    #[test]
    fn each_block_gives_a_level_at_its_end() {
        let mut measurement = Measurement::default();
        let block = block(1_250, &engine(0));

        let measured_at = Duration::from_millis(1_250);
        let sample = EngineNoiseSample {
            measured_at,
            level: 0,
        };
        assert_eq!(
            assert_ok!(measurement.measure(&block)),
            MicrophoneEngineNoise(vec![sample])
        );
    }

    #[test]
    fn silence_gives_no_level_and_starts_the_measurement_again() {
        let mut measurement = Measurement::default();
        let levels = measure_engine(&mut measurement, 0);
        assert_eq!(levels.len(), 16);
        assert_eq!(levels.last(), Some(&984));

        let silence = block(4_000, &[0; 12_000]);
        let silence = assert_ok!(measurement.measure(&silence));

        assert_eq!(silence, MicrophoneEngineNoise(Vec::new()));
        assert_eq!(measure_engine(&mut measurement, 4_250), levels);
    }

    #[test]
    fn missing_sound_starts_the_measurement_again() {
        let mut measurement = Measurement::default();
        let levels = measure_engine(&mut measurement, 0);

        // The last block ended at 3750 ms.
        assert_eq!(measure_engine(&mut measurement, 5_751), levels);
        assert_ne!(measure_engine(&mut measurement, 11_501), levels);
    }

    #[test]
    fn invalid_base64_is_an_error() {
        let block = SoundBlock {
            elapsed_realtime_nanos: 0,
            samples: "?".to_owned(),
        };
        assert_err!(Measurement::default().measure(&block));
    }

    #[tokio::test]
    #[traced_test]
    async fn unreadable_block_is_logged() {
        let driver = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let body = tauri::ipc::InvokeResponseBody::Json(r#"{"samples":""}"#.to_owned());
        let directory = assert_ok!(tempfile::tempdir());
        let recorder = DebugRecorder::spawn(directory.path().into(), "Updraft".to_owned());
        assert_ok!(sound_channel(driver, assert_ok!(recorder)).send(body));

        assert!(logs_contain("Discarded an unreadable block of sound"));
    }

    #[tokio::test]
    async fn measured_level_reaches_the_debug_recorder() {
        let driver = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let directory = assert_ok!(tempfile::tempdir());
        let preference = directory.path().join("audio.json");
        assert_ok!(crate::json_file::write(&preference, &"auto"));
        let recordings = directory.path().join("recordings");
        let (recorder, starts) = recorder_in(recordings.as_path().into(), directory.path(), false);
        recorder.start();

        let channel = sound_channel(driver, recorder.clone());
        for index in 0..16 {
            let block = block(index * 250, &engine(index));
            let body = serde_json::json!({
                "elapsedRealtimeNanos": block.elapsed_realtime_nanos,
                "samples": block.samples,
            });
            assert_ok!(channel.send(tauri::ipc::InvokeResponseBody::Json(body.to_string())));
        }
        assert_ok!(recorder.stop().await);

        assert_eq!(starts.try_iter().count(), 1);
    }

    #[tokio::test]
    async fn setting_starts_and_stops_the_measurement() {
        let driver = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let mut is_enabled = follow_setting(&driver);
        assert_eq!(
            *assert_ok!(is_enabled.wait_for(Option::is_some).await),
            Some(true)
        );

        let change = ChangeSetting::MicrophoneEngineNoise { enabled: false };
        assert_ok!(driver.send(change).await);

        assert_ok!(is_enabled.wait_for(|it| *it == Some(false)).await);
    }
}
