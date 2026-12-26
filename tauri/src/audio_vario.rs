//! Plays the audio vario of the mode that the pilot sees.

use crate::driver::DriverHandle;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::Instant;
use updraft_audio_vario::AudioVario;
use updraft_core::{Playback, ReplayStatus, Topic};
use updraft_units::Speed;

/// The time between two attempts to open the audio output, and between a failure of the output and
/// the next attempt.
const RETRY_INTERVAL: Duration = Duration::from_secs(1);

/// The time between the stop and the close of the audio output.
const CLOSE_DELAY: Duration = Duration::from_millis(10);

/// The longest time without a status after which a replay still counts as playing. A replay at the
/// speed of the flight publishes its status once per second.
const MAX_REPLAY_SILENCE: Duration = Duration::from_secs(3);

/// Starts the player and connects it to the shown mode.
///
/// # Errors
///
/// Returns an error when the operating system cannot start the thread of the player.
pub fn set_up(shown_driver: watch::Receiver<DriverHandle>) -> std::io::Result<()> {
    let player = Player::start(open_output)?;
    tauri::async_runtime::spawn(follow_shown_mode(shown_driver, player));
    Ok(())
}

/// Lets the player follow the driver of the shown mode until the app ends.
async fn follow_shown_mode(mut shown_driver: watch::Receiver<DriverHandle>, player: Player) {
    let mut replay_check = tokio::time::interval(MAX_REPLAY_SILENCE);
    loop {
        let driver = shown_driver.borrow_and_update().clone();
        // The subscription ends when a change of the mode drops the source.
        let source = Arc::new(Mutex::new(Source::new(player.clone())));
        subscribe(&driver, &source);
        loop {
            tokio::select! {
                changed = shown_driver.changed() => match changed {
                    Ok(()) => break,
                    Err(_) => return,
                },
                _ = replay_check.tick() => source.lock().unwrap().check_replay(),
            }
        }
    }
}

fn subscribe(driver: &DriverHandle, source: &Arc<Mutex<Source>>) {
    let state_source = Arc::downgrade(source);
    let source = Arc::downgrade(source);
    driver.subscribe_with_state(
        Box::new(move |topics| {
            if let Some(source) = state_source.upgrade() {
                let mut source = source.lock().unwrap();
                topics.iter().for_each(|topic| source.apply(topic));
            }
        }),
        Box::new(move |topic| {
            let source = source.upgrade();
            source.map(|it| it.lock().unwrap().apply(topic)).is_some()
        }),
    );
}

/// Derives the state of the player from the topics of one mode.
struct Source {
    player: Player,
    climb: Option<Speed>,
    /// A replay is silent while its climb does not change at the speed of the flight.
    is_silent_replay: bool,
    /// The time of the latest status of a replay, or `None` in normal mode.
    replay_status_at: Option<Instant>,
}

impl Source {
    fn new(player: Player) -> Self {
        Self {
            player,
            climb: None,
            is_silent_replay: false,
            replay_status_at: None,
        }
    }

    fn apply(&mut self, topic: &Topic) {
        match topic {
            Topic::Settings(settings) => self.player.enable(settings.audio_vario),
            Topic::Instruments(instruments) => self.climb = instruments.fresh_vario(),
            Topic::Replay(status) => {
                self.is_silent_replay = status.as_ref().is_some_and(|it| !plays_in_real_time(it));
                self.replay_status_at = status.as_ref().map(|_| Instant::now());
            }
            _ => return,
        }
        let climb = self.climb.filter(|_| !self.is_silent_replay);
        self.player.climb.set(climb);
    }

    /// Stops the tone when the clock of a replay waits for the page.
    ///
    /// The status of such a replay is still "playing", but its climb no longer changes. The last
    /// climb would otherwise sound without end.
    fn check_replay(&mut self) {
        let silence = self.replay_status_at.map(|at| at.elapsed());
        if silence.is_some_and(|it| it >= MAX_REPLAY_SILENCE) {
            self.player.climb.set(None);
        }
    }
}

fn plays_in_real_time(replay: &ReplayStatus) -> bool {
    replay.playback == Playback::Playing && replay.speed == NonZeroU32::MIN && replay.seek.is_none()
}

/// The climb that the audio callback reads. The callback must not wait for a lock.
struct SharedClimb(AtomicU64);

impl SharedClimb {
    /// The value without a climb.
    const NONE: f64 = f64::NAN;

    fn new() -> Self {
        Self(AtomicU64::new(Self::NONE.to_bits()))
    }

    fn set(&self, climb: Option<Speed>) {
        let value = climb.map_or(Self::NONE, Speed::as_meters_per_second);
        self.0.store(value.to_bits(), Ordering::Relaxed);
    }

    fn get(&self) -> Option<Speed> {
        let value = f64::from_bits(self.0.load(Ordering::Relaxed));
        (!value.is_nan()).then(|| Speed::from_meters_per_second(value))
    }
}

enum Message {
    Enable(bool),
    /// The output does not work any more, for example because the pilot unplugged a headset.
    OutputFailed(cpal::Error),
}

/// Controls the thread that owns the audio output.
#[derive(Clone)]
struct Player {
    messages: mpsc::Sender<Message>,
    climb: Arc<SharedClimb>,
}

impl Player {
    /// Starts the thread, which runs until the app ends. It opens the output only while the audio
    /// vario is on, and opens it again after a failure.
    ///
    /// `open` returns the output, which plays until the thread drops it.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread.
    fn start<S>(
        open: impl Fn(Arc<SharedClimb>, mpsc::Sender<Message>) -> Result<S, cpal::Error>
        + Send
        + 'static,
    ) -> std::io::Result<Self> {
        let (messages, receiver) = mpsc::channel();
        let player = Self {
            messages,
            climb: Arc::new(SharedClimb::new()),
        };
        let climb = player.climb.clone();
        let messages = player.messages.clone();
        let thread = std::thread::Builder::new().name("audio-vario".to_owned());
        thread.spawn(move || {
            run(&receiver, || open(climb.clone(), messages.clone()));
        })?;
        Ok(player)
    }

    fn enable(&self, enabled: bool) {
        let _ = self.messages.send(Message::Enable(enabled));
    }
}

fn run<S>(messages: &mpsc::Receiver<Message>, open: impl Fn() -> Result<S, cpal::Error>) {
    let mut is_enabled = false;
    let mut output = None;
    let mut has_warned = false;
    loop {
        let message = match is_enabled && output.is_none() {
            true => messages.recv_timeout(RETRY_INTERVAL),
            false => messages.recv().map_err(RecvTimeoutError::from),
        };
        match message {
            Ok(Message::Enable(enabled)) => is_enabled = enabled,
            Ok(Message::OutputFailed(error)) => {
                tracing::warn!(%error, "Audio vario output failed, will retry");
                output = None;
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !is_enabled {
            output = None;
            has_warned = false;
        } else if output.is_none() {
            match open() {
                Ok(opened) => {
                    tracing::info!("Audio vario output opened");
                    output = Some(opened);
                    has_warned = false;
                }
                Err(error) if !has_warned => {
                    tracing::warn!(%error, "Could not open the audio vario output, will retry");
                    has_warned = true;
                }
                Err(_) => {}
            }
        }
    }
}

/// An open audio output, which plays until it is dropped.
struct Output(cpal::Stream);

impl Drop for Output {
    /// Stops the audio callback before the stream closes.
    ///
    /// On Android, the callback can otherwise still run after the close and use freed memory. This
    /// is more likely up to Android 9. The delay gives a running callback the time to end.
    fn drop(&mut self) {
        // An output that has already failed can return an error here, but it must close too.
        let _ = self.0.pause();
        std::thread::sleep(CLOSE_DELAY);
    }
}

/// Plays the climb on the default audio output of the system.
fn open_output(
    climb: Arc<SharedClimb>,
    messages: mpsc::Sender<Message>,
) -> Result<Output, cpal::Error> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or(ErrorKind::DeviceNotAvailable)?;
    let config = device.default_output_config()?;
    let format = config.sample_format();
    let config = config.into();
    let stream = match format {
        SampleFormat::F32 => build_stream::<f32>(&device, config, climb, messages),
        SampleFormat::I16 => build_stream::<i16>(&device, config, climb, messages),
        SampleFormat::I32 => build_stream::<i32>(&device, config, climb, messages),
        _ => Err(ErrorKind::UnsupportedConfig.into()),
    }?;
    let output = Output(stream);
    output.0.play()?;
    Ok(output)
}

fn build_stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    climb: Arc<SharedClimb>,
    messages: mpsc::Sender<Message>,
) -> Result<cpal::Stream, cpal::Error> {
    let channels = usize::from(config.channels);
    let mut vario = AudioVario::new(config.sample_rate);
    device.build_output_stream(
        config,
        move |samples: &mut [T], _| {
            vario.set_climb(climb.get());
            for frame in samples.chunks_mut(channels) {
                frame.fill(T::from_sample(vario.next_sample()));
            }
        },
        move |error| match error.kind() {
            // The output continues after these errors. The audio thread reports some of them and
            // must not wait, so there is no log message.
            ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied | ErrorKind::Xrun => {}
            _ => drop(messages.send(Message::OutputFailed(error))),
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::Overlay;
    use crate::replay::profile::ReplayProfile;
    use crate::test_support::{modes, spawn_driver};
    use claims::{assert_err_eq, assert_none, assert_ok, assert_ok_eq, assert_some_eq};
    use std::sync::mpsc::Receiver;
    use updraft_core::{
        AirspaceState, DerivedInstruments, Instruments, ReplaySeek, Settings, SettingsSnapshot,
        SpeedInstrument,
    };

    const PATIENCE: Duration = Duration::from_secs(5);

    const CLIMB: Speed = Speed::from_meters_per_second(1.5);

    fn instruments(meters_per_second: f64, stale: bool) -> Topic {
        let vario = SpeedInstrument {
            meters_per_second,
            stale,
        };
        Topic::Instruments(Instruments {
            derived: Some(Box::new(DerivedInstruments {
                vario: Some(vario),
                ..DerivedInstruments::default()
            })),
            ..Instruments::default()
        })
    }

    fn replay() -> ReplayStatus {
        ReplayStatus {
            file_name: "flight.igc".to_owned(),
            unix_milliseconds: 0,
            seek: None,
            playback: Playback::Playing,
            speed: NonZeroU32::MIN,
        }
    }

    /// An output that reports when it opens and closes.
    struct FakeOutput(mpsc::Sender<&'static str>);

    impl Drop for FakeOutput {
        fn drop(&mut self) {
            let _ = self.0.send("closed");
        }
    }

    /// A player with a fake output. The first `failures` attempts to open it fail.
    fn player(failures: usize) -> (Player, Receiver<&'static str>) {
        let (events, receiver) = mpsc::channel();
        let attempts = std::cell::Cell::new(0);
        let player = Player::start(move |_, _| {
            attempts.set(attempts.get() + 1);
            if attempts.get() <= failures {
                events.send("failed").unwrap();
                return Err(ErrorKind::DeviceNotAvailable.into());
            }
            events.send("opened").unwrap();
            Ok(FakeOutput(events.clone()))
        });
        (assert_ok!(player), receiver)
    }

    #[test]
    fn stale_climb_is_silent() {
        let (player, _events) = player(0);
        let mut source = Source::new(player.clone());

        source.apply(&instruments(1.5, false));
        assert_some_eq!(player.climb.get(), CLIMB);

        source.apply(&instruments(1.5, true));
        assert_none!(player.climb.get());
    }

    #[test]
    fn replay_is_silent_unless_it_plays_in_real_time() {
        let (player, _events) = player(0);
        let mut source = Source::new(player.clone());
        source.apply(&instruments(1.5, false));
        source.apply(&Topic::Replay(Some(replay())));
        assert_some_eq!(player.climb.get(), CLIMB);

        let silent = [
            ReplayStatus {
                playback: Playback::Paused,
                ..replay()
            },
            ReplayStatus {
                playback: Playback::Ended,
                ..replay()
            },
            ReplayStatus {
                speed: NonZeroU32::new(2).unwrap(),
                ..replay()
            },
            ReplayStatus {
                seek: Some(ReplaySeek {
                    target: 0,
                    percent: 50,
                }),
                ..replay()
            },
        ];
        for status in silent {
            source.apply(&Topic::Replay(Some(status)));
            assert_none!(player.climb.get());
            source.apply(&instruments(1.5, false));
            assert_none!(player.climb.get());
            source.apply(&Topic::Replay(Some(replay())));
            assert_some_eq!(player.climb.get(), CLIMB);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn replay_that_waits_for_the_page_becomes_silent() {
        let (player, _events) = player(0);
        let mut source = Source::new(player.clone());
        source.apply(&Topic::Replay(Some(replay())));
        source.apply(&instruments(1.5, false));

        tokio::time::advance(Duration::from_secs(2)).await;
        source.check_replay();
        assert_some_eq!(player.climb.get(), CLIMB);

        tokio::time::advance(Duration::from_secs(1)).await;
        source.check_replay();
        assert_none!(player.climb.get());

        source.apply(&Topic::Replay(Some(replay())));
        assert_some_eq!(player.climb.get(), CLIMB);
    }

    #[test]
    fn setting_opens_and_closes_the_output() {
        let (player, events) = player(0);
        let mut source = Source::new(player);
        let settings = |audio_vario| {
            Topic::Settings(Settings {
                audio_vario,
                ..Settings::default()
            })
        };

        source.apply(&settings(false));
        source.apply(&settings(true));
        source.apply(&settings(true));
        source.apply(&settings(false));

        assert_ok_eq!(events.recv_timeout(PATIENCE), "opened");
        assert_ok_eq!(events.recv_timeout(PATIENCE), "closed");
        assert_err_eq!(events.try_recv(), mpsc::TryRecvError::Empty);
    }

    #[test]
    fn output_opens_again_after_a_failure() {
        let (player, events) = player(1);

        player.enable(true);
        assert_ok_eq!(events.recv_timeout(PATIENCE), "failed");
        assert_ok_eq!(events.recv_timeout(PATIENCE), "opened");

        let failure = Message::OutputFailed(ErrorKind::DeviceNotAvailable.into());
        assert_ok!(player.messages.send(failure));
        assert_ok_eq!(events.recv_timeout(PATIENCE), "closed");
        assert_ok_eq!(events.recv_timeout(PATIENCE), "opened");
    }

    #[tokio::test]
    async fn player_follows_the_shown_mode() {
        let disabled = SettingsSnapshot::default();
        let normal = spawn_driver(disabled, AirspaceState::none_at_startup());
        let enabled = SettingsSnapshot {
            settings: Settings {
                audio_vario: true,
                ..Settings::default()
            },
            ..SettingsSnapshot::default()
        };
        let overlay = spawn_driver(enabled, AirspaceState::none_at_startup());
        let (player, events) = player(0);
        let modes = modes(normal);
        tokio::spawn(follow_shown_mode(modes.shown_driver(), player));
        let next_event = || async {
            tokio::task::yield_now().await;
            events.try_recv()
        };

        modes.show(Overlay::new(overlay, ReplayProfile::default()));
        let opened = async { while next_event().await != Ok("opened") {} };
        assert_ok!(tokio::time::timeout(PATIENCE, opened).await);

        modes.end_overlay(assert_ok!("1".parse()));
        let closed = async { while next_event().await != Ok("closed") {} };
        assert_ok!(tokio::time::timeout(PATIENCE, closed).await);
    }
}
