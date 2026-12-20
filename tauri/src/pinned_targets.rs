use crate::driver::{DriverHandle, DriverStopped};
use crate::modes::CommandMode;
use std::path::{Path, PathBuf};
use tauri::Manager as _;
use updraft_core::{
    Input, NavigationTarget, PinTarget, RestorePinnedTargets, SavedPinnedTarget, UnpinTarget,
};

/// Restores the saved pins and manages their file.
///
/// # Errors
///
/// Returns an error when the driver stops.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    config_directory: &Path,
    driver: &DriverHandle,
) -> Result<(), DriverStopped> {
    let file = PinnedTargetsFile::new(config_directory.to_owned());
    tauri::async_runtime::block_on(driver.send(RestorePinnedTargets(file.load())))?;
    app.manage(file);
    Ok(())
}

pub struct PinnedTargetsFile {
    path: PathBuf,
    changes: tokio::sync::Mutex<()>,
}

impl PinnedTargetsFile {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            path: directory.join("pinned-targets.json"),
            changes: Default::default(),
        }
    }

    /// Loads the pins without the invalid ones.
    pub fn load(&self) -> Vec<SavedPinnedTarget> {
        crate::json_file::load(&self.path, "pinned targets").unwrap_or_default()
    }

    /// Applies a change and saves the pins of normal mode. An overlay saves nothing.
    ///
    /// Returns `false` when the app could not save the pins.
    async fn change<I>(&self, mode: &CommandMode, input: I) -> Result<bool, String>
    where
        I: Input<Response = Result<Vec<SavedPinnedTarget>, &'static str>> + Send + 'static,
    {
        let _guard = self.changes.lock().await;
        let pins = mode
            .driver
            .send(input)
            .await
            .map_err(|error| error.to_string())?
            .map_err(str::to_owned)?;
        if !mode.is_normal() {
            return Ok(true);
        }
        let path = self.path.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            crate::navigation::save_target_file(path, &pins)
        })
        .await;
        match result {
            Ok(Ok(())) => Ok(true),
            error => {
                tracing::warn!(?error, "Could not save pinned targets");
                Ok(false)
            }
        }
    }
}

#[tauri::command]
pub async fn pin_target(
    target: NavigationTarget,
    mode: CommandMode,
    file: tauri::State<'_, PinnedTargetsFile>,
) -> Result<bool, String> {
    file.change(&mode, PinTarget(target)).await
}

#[tauri::command]
pub async fn unpin_target(
    id: u32,
    navigation: tauri::State<'_, crate::navigation::NavigationFile>,
    mode: CommandMode,
    file: tauri::State<'_, PinnedTargetsFile>,
) -> Result<bool, String> {
    let saved = file.change(&mode, UnpinTarget(id)).await?;
    if !mode.is_normal() {
        return Ok(true);
    }
    Ok(navigation.save_recents(&mode.driver).await? && saved)
}

#[cfg(test)]
mod tests;
