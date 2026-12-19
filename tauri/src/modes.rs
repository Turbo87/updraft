//! The modes that run in the app, and the one that the pilot sees.

use crate::driver::DriverHandle;
use crate::page::{Page, Pages};
use crate::topic_router::{TopicMessage, TopicRouter};
use serde::{Deserialize, Serialize};
use std::num::ParseIntError;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::Manager as _;
use tauri::ipc::{Channel, CommandArg, CommandItem, InvokeError};
use updraft_core::{Topic, Trail, TrailSample};

/// Identifies a mode while the app runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeId(u32);

impl ModeId {
    pub const NORMAL: Self = Self(0);
}

impl FromStr for ModeId {
    type Err = ParseIntError;

    fn from_str(id: &str) -> Result<Self, ParseIntError> {
        id.parse().map(Self)
    }
}

/// Owns the drivers of the modes and the connection to the webview.
///
/// Normal mode always runs. An overlay runs only while the pilot sees it.
pub struct Modes {
    normal: DriverHandle,
    shown: Mutex<Shown>,
    pages: Pages,
    router: TopicRouter,
    /// Serializes the start of an overlay with the changes that apply to both modes. The overlay
    /// starts with a copy of the setup and would miss a change during the copy.
    setup: tokio::sync::Mutex<()>,
}

#[derive(Default)]
struct Shown {
    /// The overlay that the pilot sees, or `None` for normal mode.
    overlay: Option<(ModeId, Overlay)>,
    /// The number of overlays that the app has shown, which is also the latest ID.
    overlays: u32,
    /// The channel of the current page, or `None` before the first page subscribes.
    channel: Option<Channel<TopicMessage>>,
}

impl Modes {
    /// Starts the topic router.
    ///
    /// # Errors
    ///
    /// Returns an error when the operating system cannot start the thread of the router.
    pub fn start(normal: DriverHandle) -> std::io::Result<Self> {
        Ok(Self {
            normal,
            shown: Mutex::default(),
            pages: Pages::default(),
            router: TopicRouter::start()?,
            setup: tokio::sync::Mutex::default(),
        })
    }

    /// The driver of normal mode.
    pub fn normal(&self) -> &DriverHandle {
        &self.normal
    }

    /// Waits until no change to both modes runs, and blocks new ones until the guard is dropped.
    pub async fn lock_setup(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.setup.lock().await
    }

    /// Returns the driver of a mode, or `None` when the mode has ended.
    pub fn driver(&self, id: ModeId) -> Option<DriverHandle> {
        if id == ModeId::NORMAL {
            return Some(self.normal.clone());
        }
        self.with_overlay(id, |overlay| overlay.driver.clone())
    }

    /// Returns the trail of an overlay, oldest sample first, or `None` when the overlay has ended.
    pub fn overlay_trail(&self, id: ModeId) -> Option<Vec<TrailSample>> {
        self.with_overlay(id, |overlay| overlay.trail.lock().unwrap().samples.clone())
    }

    fn with_overlay<T>(&self, id: ModeId, read: impl FnOnce(&Overlay) -> T) -> Option<T> {
        let shown = self.lock_shown();
        let (_, overlay) = shown.overlay.as_ref().filter(|(shown, _)| *shown == id)?;
        Some(read(overlay))
    }

    /// Shows an overlay in place of the shown mode. A previous overlay ends.
    pub fn show(&self, overlay: Overlay) {
        let mut shown = self.lock_shown();
        shown.overlays += 1;
        let id = ModeId(shown.overlays);
        let previous = shown.overlay.replace((id, overlay));
        self.send_shown_mode(&shown);
        drop(shown);
        drop(previous);
    }

    /// Ends an overlay and shows normal mode. Does nothing when the overlay has already ended.
    pub fn end_overlay(&self, id: ModeId) {
        let mut shown = self.lock_shown();
        let Some(previous) = shown.overlay.take_if(|(shown, _)| *shown == id) else {
            return;
        };
        self.send_shown_mode(&shown);
        drop(shown);
        drop(previous);
    }

    /// Sends the topics of the shown mode to a new page, which replaces the previous one.
    pub fn subscribe(&self, channel: Channel<TopicMessage>) {
        let mut shown = self.lock_shown();
        shown.channel = Some(channel);
        self.send_shown_mode(&shown);
    }

    /// Ends the topic stream of the previous page or mode and starts the one of the shown mode.
    fn send_shown_mode(&self, shown: &Shown) {
        let Some(channel) = shown.channel.clone() else {
            return;
        };
        let (id, driver) = match &shown.overlay {
            Some((id, overlay)) => (*id, &overlay.driver),
            None => (ModeId::NORMAL, &self.normal),
        };
        let page = self.pages.start();
        self.router.subscribe(id, driver, page, channel);
    }

    fn lock_shown(&self) -> MutexGuard<'_, Shown> {
        self.shown.lock().expect("no code panics with this lock")
    }

    /// The page that the webview shows.
    pub fn page(&self) -> Page {
        self.pages.current()
    }
}

/// A mode that runs in a second core in place of normal mode. The drop ends it.
pub struct Overlay {
    driver: DriverHandle,
    trail: Arc<Mutex<OverlayTrail>>,
}

/// The samples of the current flight recording of an overlay, which only exists in memory.
#[derive(Default)]
struct OverlayTrail {
    /// The UTC of the first sample in Unix milliseconds.
    recording_start: i64,
    samples: Vec<TrailSample>,
}

impl Overlay {
    /// Takes over a driver that has not received data yet.
    pub fn new(driver: DriverHandle) -> Self {
        let trail = Arc::<Mutex<OverlayTrail>>::default();
        let recorded = trail.clone();
        driver.subscribe(Box::new(move |topic| {
            if let Topic::Trail(Some(trail)) = topic {
                recorded.lock().unwrap().push(trail);
            }
            true
        }));
        Self { driver, trail }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.driver.stop();
    }
}

impl OverlayTrail {
    fn push(&mut self, trail: &Trail) {
        if self.recording_start != trail.recording_start {
            self.recording_start = trail.recording_start;
            self.samples.clear();
        }
        self.samples.push(trail.sample);
    }
}

/// The mode that the pilot saw when they gave a command.
///
/// The frontend names the mode in an argument of the command. Without it, a command could reach
/// another mode when the shown mode changes at the same time. The command fails when the mode has
/// ended.
pub struct CommandMode {
    pub id: ModeId,
    pub driver: DriverHandle,
}

impl<'de, R: tauri::Runtime> CommandArg<'de, R> for CommandMode {
    fn from_command(command: CommandItem<'de, R>) -> Result<Self, InvokeError> {
        let modes = command.message.webview_ref().state::<Modes>();
        let id = ModeId::from_command(command)?;
        let driver = modes.driver(id);
        let driver = driver.ok_or_else(|| InvokeError::from("The mode has ended"))?;
        Ok(Self { id, driver })
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::{invoke, modes, spawn_driver};
    use claims::{assert_err_eq, assert_ok};
    use serde_json::json;
    use updraft_core::{AirspaceState, SettingsSnapshot};

    #[tokio::test(flavor = "multi_thread")]
    async fn command_for_a_mode_that_has_ended_fails() {
        let driver = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let app = tauri::test::mock_builder()
            .manage(modes(driver))
            .invoke_handler(tauri::generate_handler![crate::ipc::set_bugs])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");

        let set_bugs = |mode| invoke(&app, "set_bugs", json!({ "bugs": 10, "mode": mode }));
        assert_ok!(set_bugs(0));
        assert_err_eq!(set_bugs(1), json!("The mode has ended"));
    }
}
