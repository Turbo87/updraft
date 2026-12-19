//! The modes that run in the app, and the one that the pilot sees.

use crate::driver::DriverHandle;
use crate::page::{Page, Pages};
use crate::topic_router::{TopicMessage, TopicRouter};
use serde::{Deserialize, Serialize};
use tauri::Manager as _;
use tauri::ipc::{Channel, CommandArg, CommandItem, InvokeError};

/// Identifies a mode while the app runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeId(u32);

impl ModeId {
    pub const NORMAL: Self = Self(0);
}

/// Owns the driver of normal mode and the connection to the webview.
pub struct Modes {
    normal: DriverHandle,
    pages: Pages,
    router: TopicRouter,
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
            pages: Pages::default(),
            router: TopicRouter::start()?,
        })
    }

    /// The driver of normal mode.
    pub fn normal(&self) -> &DriverHandle {
        &self.normal
    }

    /// Returns the driver of a mode, or `None` when the mode has ended.
    fn driver(&self, id: ModeId) -> Option<&DriverHandle> {
        (id == ModeId::NORMAL).then_some(&self.normal)
    }

    /// Sends the topics of the shown mode to a new page, which replaces the previous one.
    pub fn subscribe(&self, channel: Channel<TopicMessage>) {
        let page = self.pages.start();
        self.router
            .subscribe(ModeId::NORMAL, &self.normal, page, channel);
    }

    /// The page that the webview shows.
    pub fn page(&self) -> Page {
        self.pages.current()
    }
}

/// The mode that the pilot saw when they gave a command.
///
/// The frontend names the mode in an argument of the command. Without it, a command could reach
/// another mode when the shown mode changes at the same time. The command fails when the mode has
/// ended.
pub struct CommandMode {
    pub driver: DriverHandle,
}

impl<'de, R: tauri::Runtime> CommandArg<'de, R> for CommandMode {
    fn from_command(command: CommandItem<'de, R>) -> Result<Self, InvokeError> {
        let modes = command.message.webview_ref().state::<Modes>();
        let id = ModeId::from_command(command)?;
        let driver = modes.driver(id);
        let driver = driver.ok_or_else(|| InvokeError::from("The mode has ended"))?;
        Ok(Self {
            driver: driver.clone(),
        })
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
