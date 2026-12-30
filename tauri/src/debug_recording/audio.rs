//! Coordinates microphone segments with the lifetime of the locked debug file.

use super::{Recording, Worker, group_recordings, segment_name};
use crate::json_file;
use crate::public_folder::FileFolders;
use anyhow::Context;
use serde::Serialize;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri_plugin_updraft::{AudioEvent, AudioState};
use updraft_debug_recording::{Dissector, PcapNgWriteError};

/// Separates microphone use and its storage warnings from the debug recorder status.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AudioStatus {
    /// The saved preference. Capture also requires an open debug file.
    enabled: bool,
    state: Option<AudioState>,
    frames: u64,
    bytes: u64,
    low: bool,
}

/// A platform recorder with at most one open segment.
pub trait Capture: Send {
    fn start(
        &self,
        path: &Path,
        segment: &str,
        previous_bytes: u64,
    ) -> anyhow::Result<Option<AudioEvent>>;
    fn stop(&self) -> anyhow::Result<Option<AudioEvent>>;
}

/// Links the platform recorder to its saved preference and current segment.
pub struct Microphone {
    capture: Box<dyn Capture>,
    preference: PathBuf,
    status: AudioStatus,
    segment: Option<Segment>,
    sequence: u32,
}

struct Segment {
    name: String,
    // Keep the group locked if the service takes longer than its stop timeout.
    file: Arc<File>,
}

impl Segment {
    fn belongs_to(&self, recording: Option<&Recording>) -> bool {
        recording.is_some_and(|recording| Arc::ptr_eq(&recording.file, &self.file))
    }
}

impl Microphone {
    #[cfg(any(target_os = "android", test))]
    pub fn new(preference: PathBuf, capture: Box<dyn Capture>) -> Self {
        let enabled =
            json_file::load_or_rename(&preference, "microphone preference").unwrap_or(false);
        Self {
            capture,
            preference,
            status: AudioStatus {
                enabled,
                ..AudioStatus::default()
            },
            segment: None,
            sequence: 0,
        }
    }

    /// Starts a segment. The limit for the audio counts the recordings in both folders.
    fn start(
        &mut self,
        recording: &Recording,
        folders: &FileFolders,
    ) -> anyhow::Result<Option<AudioEvent>> {
        let path = &recording.path;
        let name = path
            .file_name()
            .context("Missing debug file name")?
            .to_string_lossy();
        let groups = group_recordings(folders.files()?);
        let previous_bytes = groups
            .iter()
            .filter(|file| file.name == name || !file.audio.is_empty())
            .map(|file| file.size)
            .sum::<u64>()
            .saturating_sub(path.metadata()?.len());
        self.sequence += 1;
        let segment = format!("{name}.{}.flac", self.sequence);
        let event = self.capture.start(path, &segment, previous_bytes)?;
        self.segment = Some(Segment {
            name: segment,
            file: recording.file.clone(),
        });
        Ok(event)
    }
}

impl Worker {
    pub fn audio_status(&self) -> Option<AudioStatus> {
        self.microphone.as_ref().map(|mic| mic.status.clone())
    }

    fn publish_audio(&self) {
        self.status
            .send_modify(|current| current.audio = self.audio_status());
    }

    /// Applies a pilot request. A new request can retry a failed capture.
    ///
    /// # Errors
    ///
    /// Fails if the platform has no recorder, the preference cannot be saved,
    /// or the recorder cannot confirm a stop. Capture failures use the status.
    pub fn set_audio(&mut self, enabled: bool) -> anyhow::Result<()> {
        let mic = self.microphone.as_mut().context("No microphone")?;
        if enabled {
            json_file::write(&mic.preference, &true)?;
            mic.status.enabled = true;
            self.start_audio();
        } else {
            // A full disk must never prevent the pilot from stopping the microphone.
            let had_segment = mic.segment.is_some();
            let stopped = self.stop_audio();
            let mic = self.microphone.as_mut().context("No microphone")?;
            let saved = json_file::write(&mic.preference, &false);
            if saved.is_ok() {
                mic.status.enabled = false;
                let finish_failed = had_segment && mic.status.state == Some(AudioState::Failed);
                if stopped.is_ok() && !finish_failed {
                    mic.status = AudioStatus::default();
                }
            }
            self.publish_audio();
            stopped?;
            saved?;
        }
        Ok(())
    }

    pub fn start_audio(&mut self) {
        let Some(mic) = &mut self.microphone else {
            return;
        };
        if !mic.status.enabled {
            return;
        }
        if let Some(segment) = &mic.segment {
            if !segment.belongs_to(self.recording.as_ref()) {
                mic.status.state = Some(AudioState::Failed);
                self.publish_audio();
            }
            return;
        }
        mic.status = AudioStatus {
            enabled: true,
            ..AudioStatus::default()
        };
        if let Some(recording) = &self.recording {
            match mic.start(recording, &self.folders) {
                Ok(Some(event)) => self.audio_event(event),
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(%error, "Could not start microphone capture");
                    mic.status.state = Some(AudioState::Failed);
                }
            }
        }
        self.publish_audio();
    }

    /// Ignores reports that were in transit when an earlier segment closed.
    pub fn audio_event(&mut self, event: AudioEvent) {
        let Some(mic) = &mut self.microphone else {
            return;
        };
        let Some(segment) = &mic.segment else { return };
        if segment.name != event.segment {
            return;
        }
        let current = segment.belongs_to(self.recording.as_ref());
        if event.state != AudioState::Recording {
            self.release_segment();
        }
        if current {
            self.report_audio(event);
        }
    }

    fn report_audio(&mut self, event: AudioEvent) {
        let Some(mic) = &mut self.microphone else {
            return;
        };
        mic.status.state = Some(event.state);
        mic.status.frames = event.frames;
        mic.status.bytes = event.bytes;
        mic.status.low = event.low;
        self.publish_audio();
        if let Some(recording) = &mut self.recording
            && let Err(error) = recording.write_audio_event(&event)
        {
            self.fail(error);
        }
    }

    fn stop_audio(&mut self) -> anyhow::Result<()> {
        let Some(mic) = &mut self.microphone else {
            return Ok(());
        };
        if let Some(segment) = &mic.segment {
            let event = mic.capture.stop()?;
            let current = segment.belongs_to(self.recording.as_ref());
            self.release_segment();
            if current && let Some(event) = event {
                self.report_audio(event);
            }
        }
        Ok(())
    }

    /// Forgets the closed segment. If its recording is already closed, all its files can move now.
    fn release_segment(&mut self) {
        let segment = self.microphone.as_mut().and_then(|mic| mic.segment.take());
        if let Some(segment) = segment
            && !segment.belongs_to(self.recording.as_ref())
        {
            // This releases the lock.
            drop(segment.file);
            if let Some((recording, _)) = segment_name(&segment.name) {
                self.move_closed(Path::new(recording));
            }
        }
    }

    pub fn finish_audio(&mut self) {
        if let Err(error) = self.stop_audio() {
            tracing::warn!(%error, "Could not finish microphone capture");
        }
        if let Some(mic) = &mut self.microphone {
            mic.status = AudioStatus {
                enabled: mic.status.enabled,
                ..AudioStatus::default()
            };
        }
    }
}

impl Recording {
    fn write_audio_event(&mut self, event: &AudioEvent) -> Result<(), PcapNgWriteError> {
        let interface = match self.audio_interface {
            Some(interface) => interface,
            None => {
                let description = r#"{"sensor":"microphone","transport":"internal"}"#;
                let interface = self.writer.add_interface(description)?;
                self.audio_interface = Some(interface);
                interface
            }
        };
        let time = std::time::Duration::from_nanos(event.time_nanos);
        let utc = self.started_utc + time.saturating_sub(self.started_at);
        let data = serde_json::to_vec(event).expect("audio reports contain only JSON values");
        self.writer
            .write_packet(interface, utc, Dissector::Json, &data)
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use crate::debug_recording::{Command, DebugRecorder};
    use tauri::ipc::Channel;
    use tauri_plugin_updraft::UpdraftMobileExt;

    struct AndroidCapture<R: tauri::Runtime> {
        app: tauri::AppHandle<R>,
        events: Channel,
    }

    impl<R: tauri::Runtime> Capture for AndroidCapture<R> {
        fn start(
            &self,
            path: &Path,
            segment: &str,
            previous_bytes: u64,
        ) -> anyhow::Result<Option<AudioEvent>> {
            let application = format!("Updraft {}", self.app.package_info().version);
            let mobile = self.app.updraft_mobile();
            Ok(mobile.start_audio(path, segment, &application, previous_bytes, &self.events)?)
        }

        fn stop(&self) -> anyhow::Result<Option<AudioEvent>> {
            Ok(self.app.updraft_mobile().stop_audio()?)
        }
    }

    impl DebugRecorder {
        /// Connects the Android microphone before the first debug file opens.
        pub fn connect_microphone<R: tauri::Runtime>(
            &self,
            app: tauri::AppHandle<R>,
            config: &Path,
        ) {
            let commands = self.commands.clone();
            let events = Channel::new(move |body| {
                let event = body.deserialize::<AudioEvent>()?;
                let _ = commands.send(Command::AudioEvent(event));
                Ok(())
            });
            let capture = AndroidCapture { app, events };
            let preference = config.join("microphone.json");
            let mic = Microphone::new(preference, Box::new(capture));
            let _ = self.commands.send(Command::Microphone(mic));
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::debug_recording::{
        Command, DebugRecorder, RecordingFileError, commands, delete_recording, tests::summarize,
    };
    use crate::test_support::invoke;
    use claims::{assert_ok, assert_some_eq};
    use serde_json::json;
    use std::sync::mpsc;
    use std::time::Duration;

    struct TestCapture {
        starts: mpsc::Sender<(String, u64)>,
        timeout: bool,
        stop_requested: std::cell::Cell<bool>,
    }

    impl Capture for TestCapture {
        fn start(
            &self,
            _: &Path,
            segment: &str,
            previous_bytes: u64,
        ) -> anyhow::Result<Option<AudioEvent>> {
            self.stop_requested.set(false);
            self.starts.send((segment.to_owned(), previous_bytes))?;
            Ok(None)
        }

        fn stop(&self) -> anyhow::Result<Option<AudioEvent>> {
            assert!(!self.stop_requested.replace(true), "duplicate stop request");
            anyhow::ensure!(!self.timeout, "stop timeout");
            Ok(None)
        }
    }

    fn recorder(dir: &Path, timeout: bool) -> (DebugRecorder, mpsc::Receiver<(String, u64)>) {
        recorder_in(dir.into(), dir, timeout)
    }

    /// Returns a recorder with a simulated microphone, whose preference is in `dir`.
    pub(in crate::debug_recording) fn recorder_in(
        folders: FileFolders,
        dir: &Path,
        timeout: bool,
    ) -> (DebugRecorder, mpsc::Receiver<(String, u64)>) {
        let recorder = assert_ok!(DebugRecorder::spawn(folders, "Updraft".into()));
        let (sender, receiver) = mpsc::channel();
        let mic = Microphone::new(
            dir.join("audio.json"),
            Box::new(TestCapture {
                starts: sender,
                timeout,
                stop_requested: Default::default(),
            }),
        );
        assert_ok!(recorder.commands.send(Command::Microphone(mic)));
        (recorder, receiver)
    }

    pub(in crate::debug_recording) fn event(segment: String, state: AudioState) -> Command {
        Command::AudioEvent(AudioEvent {
            state,
            segment,
            frames: 48000,
            bytes: 19000,
            low: false,
            time_nanos: 1_000_000_000,
            capture_frame: Some(47990),
        })
    }

    #[test]
    fn audio_stops_independently_and_restarts_in_a_new_segment() {
        let temp = assert_ok!(tempfile::tempdir());
        let dir = temp.path();
        let (recorder, starts) = recorder(dir, false);
        let app = tauri::test::mock_builder()
            .manage(recorder.clone())
            .invoke_handler(tauri::generate_handler![commands::set_debug_audio])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let set_audio = |enabled| {
            assert_ok!(invoke(
                &app,
                "set_debug_audio",
                json!({ "enabled": enabled })
            ));
        };
        let gps = recorder.internal_gps();
        assert_ok!(recorder.commands.send(Command::Start {
            utc: time::OffsetDateTime::UNIX_EPOCH,
            started_at: Duration::ZERO,
        }));
        set_audio(true);
        let (segment, bytes) = assert_ok!(starts.try_recv());
        assert_eq!(bytes, 0);
        let name = segment.strip_suffix(".1.flac").unwrap();
        assert_ok!(std::fs::write(dir.join(&segment), b"audio"));
        let report = event(segment.clone(), AudioState::Recording);
        assert_ok!(recorder.commands.send(report));
        set_audio(false);
        assert!(recorder.is_active());
        gps.record_at(Duration::from_secs(2), b"fix");
        set_audio(true);
        let (next, bytes) = assert_ok!(starts.try_recv());
        assert_eq!(next, format!("{name}.2.flac"));
        assert_eq!(bytes, 5);
        let late = event(segment.clone(), AudioState::Failed);
        assert_ok!(recorder.commands.send(late));
        set_audio(false);
        assert_ok!(recorder.stop().blocking_recv());
        let data = summarize(&dir.join(name)).replace(&segment, "audio.flac");
        insta::assert_snapshot!(data, @r#"
        interface {"sensor":"gps","transport":"internal"}
        interface {"sensor":"microphone","transport":"internal"}
        packet interface=1 dissector=json after=0ns data="{\"state\":\"recording\",\"segment\":\"audio.flac\",\"frames\":48000,\"bytes\":19000,\"low\":false,\"timeNanos\":1000000000,\"captureFrame\":47990}"
        packet interface=0 dissector=json after=1s data="fix"
        "#);
        assert_some_eq!(
            json_file::load_or_rename::<bool>(&dir.join("audio.json"), "audio"),
            false
        );
    }

    #[test]
    #[tracing_test::traced_test]
    fn a_stop_timeout_keeps_the_group_locked_until_the_encoder_closes() {
        let temp = assert_ok!(tempfile::tempdir());
        let dir = temp.path();
        assert_ok!(json_file::write(&dir.join("audio.json"), &true));
        let (recorder, starts) = recorder(dir, true);
        recorder.start();
        let (segment, _) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
        let name = segment.strip_suffix(".1.flac").unwrap();
        assert_ok!(recorder.stop().blocking_recv());
        assert!(logs_contain("Could not finish microphone capture"));
        std::assert_matches!(
            delete_recording(&dir.into(), name),
            Err(RecordingFileError::BeingWritten)
        );
        assert_ok!(
            recorder
                .commands
                .send(event(segment.clone(), AudioState::Stopped))
        );
        assert_ok!(recorder.stop().blocking_recv());
        assert_ok!(delete_recording(&dir.into(), name));
        recorder.start();
        let (next, _) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
        assert_ok!(recorder.commands.send(event(next, AudioState::Stopped)));
        assert_ok!(recorder.stop().blocking_recv());
    }

    #[test]
    fn disabling_audio_clears_an_earlier_failure() {
        let temp = assert_ok!(tempfile::tempdir());
        let dir = temp.path();
        assert_ok!(json_file::write(&dir.join("audio.json"), &true));
        let (recorder, starts) = recorder(dir, false);
        recorder.start();
        let (segment, _) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
        assert_ok!(recorder.commands.send(event(segment, AudioState::Failed)));
        let (done, reply) = tokio::sync::oneshot::channel();
        assert_ok!(recorder.commands.send(Command::SetAudio(false, done)));
        assert_ok!(assert_ok!(reply.blocking_recv()));
        assert_some_eq!(
            recorder.status().borrow().audio.clone(),
            AudioStatus::default()
        );
        assert_ok!(recorder.stop().blocking_recv());
    }

    #[test]
    fn a_storage_stop_preserves_the_preference_across_restarts() {
        let temp = assert_ok!(tempfile::tempdir());
        let dir = temp.path();
        assert_ok!(json_file::write(&dir.join("audio.json"), &true));
        let name = "2026-12-09T14-03-27Z.pcapng.gz";
        assert_ok!(std::fs::write(dir.join(name), b"pcap"));
        assert_ok!(std::fs::write(
            dir.join(format!("{name}.1.flac.part")),
            b"audio"
        ));
        for _ in 0..2 {
            let (recorder, starts) = recorder(dir, false);
            recorder.start();
            let (segment, bytes) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
            assert_eq!(bytes, 9);
            assert_ok!(recorder.commands.send(event(segment, AudioState::Budget)));
            assert_ok!(recorder.stop().blocking_recv());
            let status = recorder.status();
            assert!(status.borrow().audio.as_ref().unwrap().enabled);
            std::assert_matches!(starts.try_recv(), Err(mpsc::TryRecvError::Empty));
        }
    }
}
