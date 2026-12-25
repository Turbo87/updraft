//! Opens and controls the replay of a recorded flight.
//!
//! A replay runs in a second core with a driver of its own. Normal mode continues in the
//! background. See
//! [ADR 0011](https://github.com/Turbo87/updraft/blob/main/docs/adr/0011-replay-and-demo-mode-run-in-a-second-core.md).

mod debug_recording;
mod engine_runs;
pub mod player;
pub mod profile;
mod timeline;

use crate::contest::ContestWorker;
use crate::debug_recording::{DebugRecorder, closed_recording};
use crate::driver::{Callbacks, Driver};
use crate::file_picker::{FileBytesPickerState, PickedFileBytes};
use crate::flight_recording::StoredRecording;
use crate::igc_log::IgcLogWriter;
use crate::modes::{CommandMode, Modes, Overlay};
use crate::ogn::OgnService;
use crate::terrain::Terrain;
use anyhow::Context as _;
use debug_recording::DebugRecordingError;
use engine_runs::engine_runs;
use player::Player;
use profile::ReplayProfile;
use serde::Serialize;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::ipc::Channel;
use timeline::Timeline;
use tokio::sync::oneshot;
use updraft_core::{
    AddExternalDevice, ConnectionSpec, CopySetup, Core, ExternalDeviceId, Timestamp,
};
use updraft_debug_recording::{ReadError, is_debug_recording};
use updraft_replay::Replay;

/// Cancels the opening of a replay. At most one opening is active.
#[derive(Default)]
pub struct ReplayOpening(Mutex<Option<oneshot::Sender<()>>>);

impl ReplayOpening {
    /// Cancels the previous opening. The returned receiver completes when the new one is cancelled.
    fn start(&self) -> oneshot::Receiver<()> {
        let (sender, cancelled) = oneshot::channel();
        // The drop of the previous sender completes its receiver.
        *self.0.lock().expect("no code panics with this lock") = Some(sender);
        cancelled
    }

    fn cancel(&self) {
        *self.0.lock().expect("no code panics with this lock") = None;
    }
}

/// The reason for the message that the page shows when it cannot open a replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OpenReplayError {
    /// The file is damaged or has another format. Also covers all failures that are not about the
    /// content of the file.
    Unusable,
    /// The debug recording has more than one pcapng section.
    SeveralSections,
    /// The debug recording has no data for a replay.
    NoData,
}

impl From<anyhow::Error> for OpenReplayError {
    fn from(error: anyhow::Error) -> Self {
        tracing::warn!(?error, "Could not open the replay");
        match error.downcast_ref() {
            Some(DebugRecordingError::Read(ReadError::SeveralSections)) => Self::SeveralSections,
            Some(DebugRecordingError::NoData) => Self::NoData,
            _ => Self::Unusable,
        }
    }
}

/// Lets the pilot select a file, and shows its replay.
///
/// `reading` receives the name of the file when the pilot has selected it. The shown mode does not
/// change until the replay is ready. Returns `false` when the pilot selected no file or cancelled.
///
/// # Errors
///
/// Returns an error when Updraft cannot read the file, or when it is not a usable IGC file,
/// NMEA file, or debug recording.
#[tauri::command]
pub async fn open_replay(
    reading: Channel<String>,
    opening: tauri::State<'_, ReplayOpening>,
    picker: tauri::State<'_, FileBytesPickerState>,
    modes: tauri::State<'_, Arc<Modes>>,
    terrain: tauri::State<'_, Arc<Mutex<Terrain>>>,
    ogn: tauri::State<'_, Arc<OgnService>>,
) -> Result<bool, OpenReplayError> {
    let on_read = Box::new(move |name: Option<&str>| {
        if let Err(error) = reading.send(name.unwrap_or_default().to_owned()) {
            tracing::debug!(%error, "Could not report the selected replay file");
        }
    });
    let file = async { Ok(picker.pick_file_bytes(on_read).await?) };
    open(file, &opening, &modes, &terrain, &ogn).await
}

/// Shows the replay of a stored debug recording.
///
/// The shown mode does not change until the replay is ready. Returns `false` when the pilot
/// cancelled.
///
/// # Errors
///
/// Returns an error when the app still writes the file, or when the file is not usable.
#[tauri::command]
pub async fn replay_debug_recording(
    name: String,
    recorder: tauri::State<'_, DebugRecorder>,
    opening: tauri::State<'_, ReplayOpening>,
    modes: tauri::State<'_, Arc<Modes>>,
    terrain: tauri::State<'_, Arc<Mutex<Terrain>>>,
    ogn: tauri::State<'_, Arc<OgnService>>,
) -> Result<bool, OpenReplayError> {
    let directory = recorder.directory().to_owned();
    let file = read_stored_file(name, move |name| Ok(closed_recording(&directory, name)?));
    open(file, &opening, &modes, &terrain, &ogn).await
}

/// Shows the replay of a stored IGC log.
///
/// The shown mode does not change until the replay is ready. Returns `false` when the pilot
/// cancelled.
///
/// A file that another app instance writes replays up to its present end. This does not try to lock
/// the file, because the lock could prevent that a starting instance continues it.
///
/// # Errors
///
/// Returns an error when the file is not usable.
#[tauri::command]
pub async fn replay_igc_log(
    name: String,
    writer: tauri::State<'_, IgcLogWriter>,
    opening: tauri::State<'_, ReplayOpening>,
    modes: tauri::State<'_, Arc<Modes>>,
    terrain: tauri::State<'_, Arc<Mutex<Terrain>>>,
    ogn: tauri::State<'_, Arc<OgnService>>,
) -> Result<bool, OpenReplayError> {
    let writer = writer.inner().clone();
    let file = read_stored_file(name, move |name| writer.log_path(name));
    open(file, &opening, &modes, &terrain, &ogn).await
}

/// Reads a file of the app. `path` checks the name and returns the path of the file.
async fn read_stored_file(
    name: String,
    path: impl FnOnce(&str) -> anyhow::Result<PathBuf> + Send + 'static,
) -> anyhow::Result<Option<PickedFileBytes>> {
    let read = move || {
        Ok(Some(PickedFileBytes {
            bytes: std::fs::read(path(&name)?)?,
            display_name: Some(name),
        }))
    };
    tauri::async_runtime::spawn_blocking(read).await?
}

/// Loads a file and shows its replay. Returns `false` without a file or after a cancel.
async fn open(
    file: impl Future<Output = anyhow::Result<Option<PickedFileBytes>>>,
    opening: &ReplayOpening,
    modes: &Modes,
    terrain: &Mutex<Terrain>,
    ogn: &OgnService,
) -> Result<bool, OpenReplayError> {
    let cancelled = opening.start();
    let prepare = async {
        let Some(file) = file.await? else {
            return Ok(None);
        };
        let name = file.display_name.clone().unwrap_or_default();
        let loaded = tauri::async_runtime::spawn_blocking(move || load(file)).await??;
        // An overlay that started without this lock could miss a change to both modes.
        let setup = modes.lock_setup().await;
        anyhow::Ok(Some((name, loaded, setup)))
    };
    let prepared = tokio::select! {
        biased;
        _ = cancelled => Ok(None),
        prepared = prepare => prepared,
    };
    let shown = match prepared {
        Ok(None) => return Ok(false),
        Ok(Some((name, loaded, _setup))) => show(modes, terrain, name, loaded).await,
        Err(error) => Err(error),
    };
    shown?;
    ogn.clear_viewport();
    Ok(true)
}

/// Cancels an opening that has not shown its replay yet.
#[tauri::command]
pub fn cancel_replay(opening: tauri::State<'_, ReplayOpening>) {
    opening.cancel();
}

/// Starts or pauses the shown replay. At the end of the file, the replay does not start.
#[tauri::command]
pub fn set_replay_playing(playing: bool, mode: CommandMode) {
    mode.driver
        .control_player(move |player| player.set_playing(playing));
}

/// Advances the shown replay to the next GPS fix, or by 10 s when no fix arrives sooner.
///
/// Does nothing while the replay plays.
#[tauri::command]
pub fn step_replay(mode: CommandMode) {
    mode.driver.control_player(Player::step);
}

/// Changes the speed of the shown replay, as a multiple of the speed of the flight.
#[tauri::command]
pub fn set_replay_speed(speed: NonZeroU32, mode: CommandMode) {
    mode.driver
        .control_player(move |player| player.set_speed(speed));
}

/// Moves the shown replay to the last data at or before a UTC in Unix milliseconds.
///
/// Does not wait for the end of the seek. The page then gets all topics in one message. A new seek
/// replaces a running one, and all other commands except play, pause, and speed wait for the end.
#[tauri::command]
pub fn seek_replay(unix_milliseconds: i64, mode: CommandMode) {
    mode.driver
        .control_player(move |player| player.seek(unix_milliseconds));
}

/// Reports that the page has applied all topics up to a clock of the `replay` topic.
///
/// The mode clock waits when it is too far ahead of this.
#[tauri::command]
pub fn confirm_replay_clock(unix_milliseconds: i64, mode: CommandMode) {
    mode.driver
        .control_player(move |player| player.confirm_clock(unix_milliseconds));
}

/// Ends the replay and shows normal mode.
#[tauri::command]
pub fn stop_replay(mode: CommandMode, modes: tauri::State<'_, Arc<Modes>>) {
    modes.end_overlay(mode.id);
}

/// Reads a debug recording, an IGC file with the ending `.igc`, or an NMEA file.
fn load(file: PickedFileBytes) -> anyhow::Result<(Arc<Timeline>, ReplayProfile)> {
    let PickedFileBytes {
        display_name,
        bytes,
    } = file;
    let (timeline, profile) = if is_debug_recording(&bytes) {
        debug_recording::load(&bytes)?
    } else {
        let name = display_name.unwrap_or_default().to_ascii_lowercase();
        let replay = match name.ends_with(".igc") {
            true => Replay::from_igc(bytes)?,
            false => Replay::from_nmea(bytes, time::UtcDateTime::now().date())?,
        };
        for warning in replay.warnings() {
            tracing::debug!(warning, "Replay file has a problem");
        }
        (Timeline::from(&replay), replay.altitude_profile())
    };
    let timeline = Arc::new(timeline);
    let profile = ReplayProfile::new(&timeline, &profile, engine_runs(&timeline));
    Ok((timeline, profile))
}

/// Starts the second core with a copy of the setup of normal mode, and shows it.
async fn show(
    modes: &Modes,
    terrain: &Mutex<Terrain>,
    file_name: String,
    (timeline, profile): (Arc<Timeline>, ReplayProfile),
) -> anyhow::Result<()> {
    let elevations = {
        let mut terrain = terrain.lock().expect("terrain access should not panic");
        terrain.overlay_elevation_lookups()
    };
    let elevation = elevations.sampler();
    let mut setup = modes.normal().send(CopySetup).await?;
    let device_ids = add_devices(&mut setup, &timeline);

    let (contest, record) = ContestWorker::new(&StoredRecording::default());
    let callbacks = Callbacks {
        open: Box::new(|_, _, _, _| Box::new(|| {})),
        persist_settings: Box::new(|_| {}),
        persist_aircraft: Box::new(|_| {}),
        persist_pilots: Box::new(|_| {}),
        persist_traffic_records: Box::new(|_| {}),
        persist_values_of_the_day: Box::new(|_| {}),
        record: Box::new(record),
        write_igc_log: Box::new(|_| {}),
        elevations,
    };
    let player = Player::new(file_name, timeline, device_ids);
    let runtime = tauri::async_runtime::handle().inner().clone();
    let driver = Driver::start_replay(setup, callbacks, player, runtime)
        .context("failed to start the replay driver")?;
    let overlay = Overlay::new(driver.clone(), profile);
    let sample_elevation = move |sample: &updraft_core::Sample| elevation(sample.position);
    contest
        .start(driver.clone(), sample_elevation)
        .context("failed to start the contest thread of the replay")?;

    modes.show(overlay);
    driver.control_player(|player| player.set_playing(true));
    tracing::info!("Replay started");
    Ok(())
}

/// Adds the devices that deliver the data of the file, in the order of the timeline.
///
/// The core accepts data only from a device. Nothing opens these connections.
fn add_devices(core: &mut Core, timeline: &Timeline) -> Vec<ExternalDeviceId> {
    let device = AddExternalDevice::new(ConnectionSpec::tcp("replay", 0));
    let mut add_device = || core.apply(device.clone(), Timestamp::default()).response;
    (0..timeline.devices).map(|_| add_device()).collect()
}

#[cfg(test)]
mod tests;
