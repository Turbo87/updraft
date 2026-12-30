//! Coordinates microphone segments with the lifetime of the locked debug file.

use super::{Recording, Worker, group_recordings, segment_name};
use crate::json_file;
use crate::public_folder::FileFolders;
use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri_plugin_updraft::{AudioEvent, AudioState};
use updraft_debug_recording::{Dissector, PcapNgWriteError};

/// The lowest engine noise level that starts a segment in [`AudioMode::Auto`].
///
/// An engine run also ends below this level. Shorter peaks without an engine reach it too, and their
/// sound shows the cause.
#[cfg(any(target_os = "android", test))]
const TRIGGER_LEVEL: u16 = 300;

/// The time from the last engine noise to the end of a segment in [`AudioMode::Auto`].
#[cfg(any(target_os = "android", test))]
const QUIET_TIME: Duration = Duration::from_secs(60);

/// When the pilot wants microphone audio in a debug recording.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioMode {
    #[default]
    Off,
    /// Only around engine noise. A segment starts with the minute before the noise and ends after
    /// one minute without it.
    Auto,
    /// During the complete debug recording.
    On,
}

/// Separates microphone use and its storage warnings from the debug recorder status.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AudioStatus {
    /// The choice of the pilot. Capture also requires an open debug file.
    mode: AudioMode,
    state: Option<AudioState>,
    frames: u64,
    bytes: u64,
    low: bool,
}

impl AudioStatus {
    fn new(mode: AudioMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }
}

/// A platform recorder with at most one open segment.
pub trait Capture: Send {
    /// Sets whether the recorder keeps the last minute of sound. Each segment then starts with it.
    ///
    /// Returns whether the app has access to the microphone.
    fn keep_sound(&self, enabled: bool) -> anyhow::Result<bool>;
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
    /// The end of the open segment in [`AudioMode::Auto`], unless there is more engine noise.
    segment_end: Option<Instant>,
    /// The earliest start of the next segment in [`AudioMode::Auto`] after a failure.
    next_start: Option<Instant>,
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
        let mode =
            json_file::load_or_rename(&preference, "microphone preference").unwrap_or_default();
        Self {
            capture,
            preference,
            status: AudioStatus::new(mode),
            segment: None,
            sequence: 0,
            segment_end: None,
            next_start: None,
        }
    }

    /// Returns `false` if the app has no access to the microphone.
    fn keep_sound(&self, enabled: bool) -> bool {
        self.capture.keep_sound(enabled).unwrap_or_else(|error| {
            tracing::warn!(%error, enabled, "Could not change the sound history");
            true
        })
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
    pub fn set_audio(&mut self, mode: AudioMode) -> anyhow::Result<()> {
        let mic = self.microphone.as_mut().context("No microphone")?;
        let previous = mic.status.mode;
        if mode == AudioMode::Off {
            // A full disk must never prevent the pilot from stopping the microphone.
            mic.status.mode = mode;
            let had_segment = mic.segment.is_some();
            if previous == AudioMode::Auto {
                mic.keep_sound(false);
            }
            let stopped = self.stop_audio();
            let mic = self.microphone.as_mut().context("No microphone")?;
            let saved = json_file::write(&mic.preference, &mode);
            let finish_failed = had_segment && mic.status.state == Some(AudioState::Failed);
            if saved.is_ok() && stopped.is_ok() && !finish_failed {
                mic.status = AudioStatus::default();
            }
            self.publish_audio();
            stopped?;
            saved?;
            return Ok(());
        }

        json_file::write(&mic.preference, &mode)?;
        mic.status.mode = mode;
        let stopped = match (previous, mode) {
            (AudioMode::On, AudioMode::Auto) => self.stop_audio(),
            (AudioMode::Auto, AudioMode::On) => {
                mic.keep_sound(false);
                mic.segment_end = None;
                Ok(())
            }
            _ => Ok(()),
        };
        self.start_audio();
        stopped
    }

    /// Starts a segment, or waits for engine noise in [`AudioMode::Auto`].
    pub fn start_audio(&mut self) {
        let Some(mic) = &mut self.microphone else {
            return;
        };
        match mic.status.mode {
            AudioMode::Off => {}
            AudioMode::Auto if self.recording.is_some() => {
                mic.next_start = None;
                let has_access = mic.keep_sound(true);
                if mic.segment.is_none() {
                    mic.status = AudioStatus::new(AudioMode::Auto);
                    mic.status.state = (!has_access).then_some(AudioState::Permission);
                }
                self.publish_audio();
            }
            AudioMode::Auto | AudioMode::On => self.start_segment(),
        }
    }

    fn start_segment(&mut self) {
        let Some(mic) = &mut self.microphone else {
            return;
        };
        if let Some(segment) = &mic.segment {
            if !segment.belongs_to(self.recording.as_ref()) {
                mic.status.state = Some(AudioState::Failed);
            }
            self.publish_audio();
            return;
        }
        mic.status = AudioStatus::new(mic.status.mode);
        if let Some(recording) = &self.recording {
            match mic.start(recording, &self.folders) {
                Ok(Some(event)) => self.audio_event(event),
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(%error, "Could not start microphone capture");
                    mic.status.state = Some(AudioState::Failed);
                    mic.next_start = Some(Instant::now() + self.retry_interval);
                }
            }
        }
        self.publish_audio();
    }

    /// Starts or extends a segment if `level` is engine noise and the mode is [`AudioMode::Auto`].
    ///
    /// After an interruption or a failure, a level shows that the microphone works again. A storage
    /// limit stays until the next request of the pilot or the next debug recording.
    #[cfg(any(target_os = "android", test))]
    pub fn engine_noise(&mut self, level: u16) {
        let Some(mic) = &mut self.microphone else {
            return;
        };
        if mic.status.mode != AudioMode::Auto || self.recording.is_none() {
            return;
        }
        let now = Instant::now();
        let is_trigger = level >= TRIGGER_LEVEL;
        if mic.segment.is_none() {
            let is_full = matches!(
                mic.status.state,
                Some(AudioState::Budget | AudioState::Reserve)
            );
            if is_full || mic.next_start.is_some_and(|start| now < start) {
                return;
            }
            if is_trigger {
                self.start_segment();
            } else if mic.status.state.is_some() {
                mic.status = AudioStatus::new(AudioMode::Auto);
                self.publish_audio();
            }
        }
        if let Some(mic) = &mut self.microphone
            && mic.segment.is_some()
            && is_trigger
        {
            mic.segment_end = Some(now + QUIET_TIME);
        }
    }

    /// Returns the end of the open segment in [`AudioMode::Auto`].
    pub fn audio_segment_end(&self) -> Option<Instant> {
        self.microphone.as_ref()?.segment_end
    }

    /// Ends the segment after the last engine noise. After an error, the worker tries again later.
    pub fn end_audio_segment(&mut self) {
        if let Err(error) = self.stop_audio() {
            tracing::warn!(%error, "Could not finish a microphone segment");
            // Without another attempt, the audio could continue until the end of the debug recording.
            if let Some(mic) = &mut self.microphone {
                mic.segment_end = Some(Instant::now() + self.retry_interval);
            }
        }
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
        if event.state == AudioState::Failed {
            mic.next_start = Some(Instant::now() + self.retry_interval);
        }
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
        let segment = self.microphone.as_mut().and_then(|mic| {
            mic.segment_end = None;
            mic.segment.take()
        });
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
            if mic.status.mode == AudioMode::Auto {
                mic.keep_sound(false);
            }
            mic.status = AudioStatus::new(mic.status.mode);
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
        let time = Duration::from_nanos(event.time_nanos);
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
        fn keep_sound(&self, enabled: bool) -> anyhow::Result<bool> {
            let mobile = self.app.updraft_mobile();
            mobile.keep_sound(enabled)?;
            Ok(mobile.microphone_access()? == Some(true))
        }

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
pub(crate) mod tests {
    use super::*;
    use crate::debug_recording::{
        Command, DebugRecorder, RecordingFileError, commands, delete_recording, tests::summarize,
    };
    use crate::test_support::invoke;
    use claims::{assert_err, assert_gt, assert_none, assert_ok, assert_some, assert_some_eq};
    use serde_json::json;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;

    struct TestCapture {
        /// Whether the capture keeps the sound before a segment.
        keeps_sound: Arc<AtomicBool>,
        starts: mpsc::Sender<(String, u64)>,
        timeout: bool,
        stop_requested: std::cell::Cell<bool>,
        has_access: bool,
        refuses_start: bool,
        /// The final event of each stop.
        stop_event: Option<AudioState>,
    }

    impl TestCapture {
        fn new(starts: mpsc::Sender<(String, u64)>) -> Self {
            Self {
                keeps_sound: Arc::default(),
                starts,
                timeout: false,
                stop_requested: Default::default(),
                has_access: true,
                refuses_start: false,
                stop_event: None,
            }
        }
    }

    impl Capture for TestCapture {
        fn keep_sound(&self, enabled: bool) -> anyhow::Result<bool> {
            self.keeps_sound.store(enabled, Ordering::Relaxed);
            Ok(self.has_access)
        }

        fn start(
            &self,
            _: &Path,
            segment: &str,
            previous_bytes: u64,
        ) -> anyhow::Result<Option<AudioEvent>> {
            self.stop_requested.set(false);
            self.starts.send((segment.to_owned(), previous_bytes))?;
            anyhow::ensure!(!self.refuses_start, "refused");
            Ok(None)
        }

        fn stop(&self) -> anyhow::Result<Option<AudioEvent>> {
            assert!(!self.stop_requested.replace(true), "duplicate stop request");
            anyhow::ensure!(!self.timeout, "stop timeout");
            Ok(self
                .stop_event
                .map(|state| audio_event(String::new(), state)))
        }
    }

    fn recorder(dir: &Path, timeout: bool) -> (DebugRecorder, mpsc::Receiver<(String, u64)>) {
        recorder_in(dir.into(), dir, timeout)
    }

    /// Returns a recorder with a simulated microphone, whose preference is in `dir`.
    pub(crate) fn recorder_in(
        folders: FileFolders,
        dir: &Path,
        timeout: bool,
    ) -> (DebugRecorder, mpsc::Receiver<(String, u64)>) {
        let recorder = assert_ok!(DebugRecorder::spawn(folders, "Updraft".into()));
        let (sender, receiver) = mpsc::channel();
        let mic = Microphone::new(
            dir.join("audio.json"),
            Box::new(TestCapture {
                timeout,
                ..TestCapture::new(sender)
            }),
        );
        assert_ok!(recorder.commands.send(Command::Microphone(mic)));
        (recorder, receiver)
    }

    pub(in crate::debug_recording) fn event(segment: String, state: AudioState) -> Command {
        Command::AudioEvent(audio_event(segment, state))
    }

    fn audio_event(segment: String, state: AudioState) -> AudioEvent {
        AudioEvent {
            state,
            segment,
            frames: 48000,
            bytes: 19000,
            low: false,
            time_nanos: 1_000_000_000,
            capture_frame: Some(47990),
        }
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
        let set_audio = |mode| {
            let body = json!({ "mode": mode });
            assert_ok!(invoke(&app, "set_debug_audio", body));
        };
        let gps = recorder.internal_gps();
        assert_ok!(recorder.commands.send(Command::Start {
            utc: time::OffsetDateTime::UNIX_EPOCH,
            started_at: Duration::ZERO,
        }));
        set_audio("on");
        let (segment, bytes) = assert_ok!(starts.try_recv());
        assert_eq!(bytes, 0);
        let name = segment.strip_suffix(".1.flac").unwrap();
        assert_ok!(std::fs::write(dir.join(&segment), b"audio"));
        let report = event(segment.clone(), AudioState::Recording);
        assert_ok!(recorder.commands.send(report));
        set_audio("off");
        assert!(recorder.is_active());
        gps.record_at(Duration::from_secs(2), b"fix");
        set_audio("on");
        let (next, bytes) = assert_ok!(starts.try_recv());
        assert_eq!(next, format!("{name}.2.flac"));
        assert_eq!(bytes, 5);
        let late = event(segment.clone(), AudioState::Failed);
        assert_ok!(recorder.commands.send(late));
        set_audio("off");
        assert_ok!(recorder.stop().blocking_recv());
        let data = summarize(&dir.join(name)).replace(&segment, "audio.flac");
        insta::assert_snapshot!(data, @r#"
        interface {"sensor":"gps","transport":"internal"}
        interface {"sensor":"microphone","transport":"internal"}
        packet interface=1 dissector=json after=0ns data="{\"state\":\"recording\",\"segment\":\"audio.flac\",\"frames\":48000,\"bytes\":19000,\"low\":false,\"timeNanos\":1000000000,\"captureFrame\":47990}"
        packet interface=0 dissector=json after=1s data="fix"
        "#);
        assert_some_eq!(
            json_file::load_or_rename::<AudioMode>(&dir.join("audio.json"), "audio"),
            AudioMode::Off
        );
    }

    #[test]
    #[tracing_test::traced_test]
    fn a_stop_timeout_keeps_the_group_locked_until_the_encoder_closes() {
        let temp = assert_ok!(tempfile::tempdir());
        let dir = temp.path();
        assert_ok!(json_file::write(&dir.join("audio.json"), &AudioMode::On));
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
        assert_ok!(json_file::write(&dir.join("audio.json"), &AudioMode::On));
        let (recorder, starts) = recorder(dir, false);
        recorder.start();
        let (segment, _) = assert_ok!(starts.recv_timeout(Duration::from_secs(5)));
        assert_ok!(recorder.commands.send(event(segment, AudioState::Failed)));
        let (done, reply) = tokio::sync::oneshot::channel();
        assert_ok!(
            recorder
                .commands
                .send(Command::SetAudio(AudioMode::Off, done))
        );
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
        assert_ok!(json_file::write(&dir.join("audio.json"), &AudioMode::On));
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
            let mode = status.borrow().audio.as_ref().unwrap().mode;
            assert_eq!(mode, AudioMode::On);
            std::assert_matches!(starts.try_recv(), Err(mpsc::TryRecvError::Empty));
        }
    }

    /// Runs a recorder without its thread, so that a test controls the end of a segment.
    struct AutoRecording {
        worker: Worker,
        keeps_sound: Arc<AtomicBool>,
        starts: mpsc::Receiver<(String, u64)>,
        dir: tempfile::TempDir,
    }

    impl AutoRecording {
        /// Starts a debug recording in [`AudioMode::Auto`].
        fn start() -> Self {
            Self::with(|_| {})
        }

        /// Starts a debug recording with a capture that `configure` changes.
        fn with(configure: impl FnOnce(&mut TestCapture)) -> Self {
            let dir = assert_ok!(tempfile::tempdir());
            let (sender, starts) = mpsc::channel();
            let mut capture = TestCapture::new(sender);
            configure(&mut capture);
            let keeps_sound = capture.keeps_sound.clone();
            let preference = dir.path().join("audio.json");
            assert_ok!(json_file::write(&preference, &AudioMode::Auto));
            let mut worker = Worker::for_test(dir.path());
            worker.microphone = Some(Microphone::new(preference, Box::new(capture)));
            worker.start(time::OffsetDateTime::UNIX_EPOCH, Duration::ZERO);
            Self {
                worker,
                keeps_sound,
                starts,
                dir,
            }
        }

        /// Returns the number of segments that started since the last call.
        fn segments(&self) -> usize {
            self.starts.try_iter().count()
        }

        fn microphone(&mut self) -> &mut Microphone {
            self.worker.microphone.as_mut().unwrap()
        }

        fn state(&mut self) -> Option<AudioState> {
            self.microphone().status.state
        }

        /// Reports `state` for the open segment.
        fn report(&mut self, state: AudioState) {
            let segment = self.microphone().segment.as_ref().unwrap().name.clone();
            self.worker.handle(event(segment, state));
        }

        fn keeps_sound(&self) -> bool {
            self.keeps_sound.load(Ordering::Relaxed)
        }
    }

    #[test]
    fn engine_noise_starts_a_segment_and_more_of_it_moves_its_end() {
        let mut auto = AutoRecording::start();
        assert!(auto.keeps_sound());

        auto.worker.engine_noise(299);
        assert_eq!(auto.segments(), 0);

        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
        let end = assert_some!(auto.worker.audio_segment_end());

        auto.worker.engine_noise(299);
        assert_some_eq!(auto.worker.audio_segment_end(), end);
        std::thread::sleep(Duration::from_millis(1));
        auto.worker.engine_noise(300);
        assert_gt!(auto.worker.audio_segment_end(), Some(end));
        assert_eq!(auto.segments(), 0);

        auto.worker.end_audio_segment();
        auto.worker.engine_noise(299);
        assert_eq!(auto.segments(), 0);
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    fn segment_ends_at_its_end_time() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
        auto.microphone().segment_end = Some(Instant::now());

        // The next engine noise needs a new segment only if the worker ended the first one.
        let (commands, receiver) = mpsc::channel();
        assert_ok!(commands.send(Command::EngineNoise(300)));
        drop(commands);
        auto.worker.run(receiver);

        assert_eq!(auto.starts.try_iter().count(), 1);
    }

    #[test]
    fn status_shows_no_recording_after_a_segment() {
        let mut auto = AutoRecording::with(|it| it.stop_event = Some(AudioState::Stopped));
        auto.worker.engine_noise(300);
        auto.report(AudioState::Recording);

        auto.worker.end_audio_segment();

        let status = auto.worker.status.borrow().audio.clone().unwrap();
        assert_eq!(status.mode, AudioMode::Auto);
        assert_some_eq!(status.state, AudioState::Stopped);
    }

    #[test]
    fn auto_mode_continues_after_an_interruption() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);
        auto.report(AudioState::Gap);
        assert_some_eq!(auto.state(), AudioState::Gap);
        assert_none!(auto.worker.audio_segment_end());

        auto.worker.engine_noise(0);
        assert_none!(auto.state());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 2);
    }

    #[test]
    fn auto_mode_waits_after_a_failure() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);
        auto.report(AudioState::Failed);

        auto.worker.engine_noise(300);
        assert_some_eq!(auto.state(), AudioState::Failed);
        assert_eq!(auto.segments(), 1);

        auto.microphone().next_start = Some(Instant::now());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    fn a_request_ends_the_wait_after_a_failure() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);
        auto.report(AudioState::Failed);

        assert_ok!(auto.worker.set_audio(AudioMode::Auto));
        auto.worker.engine_noise(300);

        assert_eq!(auto.segments(), 2);
    }

    #[test]
    fn auto_mode_waits_after_a_segment_that_cannot_close() {
        let mut auto = AutoRecording::with(|it| it.stop_event = Some(AudioState::Failed));
        auto.worker.engine_noise(300);
        auto.worker.end_audio_segment();

        auto.worker.engine_noise(0);
        auto.worker.engine_noise(300);

        assert_some_eq!(auto.state(), AudioState::Failed);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    #[tracing_test::traced_test]
    fn auto_mode_waits_after_a_refused_start() {
        let mut auto = AutoRecording::with(|it| it.refuses_start = true);
        auto.worker.engine_noise(300);
        auto.worker.engine_noise(300);

        assert!(logs_contain("Could not start microphone capture"));
        assert_some_eq!(auto.state(), AudioState::Failed);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    fn auto_mode_shows_missing_access_until_the_microphone_works() {
        let mut auto = AutoRecording::with(|it| it.has_access = false);
        assert_some_eq!(auto.state(), AudioState::Permission);

        auto.worker.engine_noise(0);

        assert_none!(auto.state());
    }

    #[test]
    fn auto_mode_continues_after_a_storage_limit_only_on_request() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);
        auto.report(AudioState::Budget);

        auto.worker.engine_noise(0);
        auto.worker.engine_noise(300);
        assert_some_eq!(auto.state(), AudioState::Budget);
        assert_eq!(auto.segments(), 1);

        assert_ok!(auto.worker.set_audio(AudioMode::Auto));
        assert_none!(auto.state());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    fn stopping_audio_ends_auto_mode_also_without_a_saved_choice() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);
        // A directory at the path of the file prevents the save.
        let preference = auto.dir.path().join("audio.json");
        assert_ok!(std::fs::remove_file(&preference));
        assert_ok!(std::fs::create_dir(&preference));

        assert_err!(auto.worker.set_audio(AudioMode::Off));

        assert!(!auto.keeps_sound());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    fn a_change_to_continuous_audio_keeps_the_open_segment() {
        let mut auto = AutoRecording::start();
        auto.worker.engine_noise(300);

        assert_ok!(auto.worker.set_audio(AudioMode::On));

        assert_eq!(auto.segments(), 1);
        assert_none!(auto.worker.audio_segment_end());
        assert!(!auto.keeps_sound());
        let status = auto.worker.status.borrow().audio.clone();
        assert_eq!(status.unwrap().mode, AudioMode::On);
    }

    #[test]
    fn a_change_to_auto_mode_ends_continuous_audio() {
        let mut auto = AutoRecording::start();
        assert_ok!(auto.worker.set_audio(AudioMode::On));
        assert_eq!(auto.segments(), 1);

        assert_ok!(auto.worker.set_audio(AudioMode::Auto));

        assert_none!(auto.microphone().segment.as_ref().map(|it| &it.name));
        assert!(auto.keeps_sound());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
    }

    #[test]
    fn sound_is_kept_only_during_a_debug_recording() {
        let mut auto = AutoRecording::start();

        auto.worker.finish();

        assert!(!auto.keeps_sound());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 0);
    }

    #[test]
    #[tracing_test::traced_test]
    fn a_segment_that_does_not_stop_in_time_blocks_the_next_one() {
        let mut auto = AutoRecording::with(|capture| capture.timeout = true);
        auto.worker.engine_noise(300);
        auto.worker.end_audio_segment();
        assert!(logs_contain("Could not finish a microphone segment"));
        assert_some!(auto.worker.audio_segment_end());

        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
        auto.report(AudioState::Stopped);
        assert_none!(auto.worker.audio_segment_end());
        auto.worker.engine_noise(300);
        assert_eq!(auto.segments(), 1);
    }
}
