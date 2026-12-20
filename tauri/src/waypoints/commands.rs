use super::storage::WaypointStorage;
use crate::driver::DriverHandle;
use crate::file_picker::PickedFileBytes;
use crate::modes::{AllModes, SharedSetup};
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;
use tauri::Manager as _;
use tokio::sync::Mutex;
use updraft_core::{GetWaypointCatalog, ReplaceWaypointCatalog};

/// Sends the stored waypoint files to the core and manages the state of the waypoint commands.
///
/// # Errors
///
/// Returns an error when the waypoint files cannot be listed or when the driver stops.
pub(crate) fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
    driver: &DriverHandle,
) -> anyhow::Result<()> {
    let storage = WaypointStorage::new(data_directory.to_owned());
    let catalog = ReplaceWaypointCatalog(Arc::new(storage.load()?));
    tauri::async_runtime::block_on(driver.send(catalog))?;
    app.manage(WaypointCommandState::new(storage));
    Ok(())
}

pub struct WaypointCommandState {
    storage: WaypointStorage,
    mutation: Mutex<()>,
}

impl WaypointCommandState {
    pub fn new(storage: WaypointStorage) -> Self {
        Self {
            storage,
            mutation: Mutex::new(()),
        }
    }

    pub async fn import_selected(
        &self,
        selected: PickedFileBytes,
        modes: &AllModes<'_>,
    ) -> Result<(), WaypointCommandError> {
        let _guard = self
            .mutation
            .try_lock()
            .map_err(|_| WaypointCommandError::Busy)?;
        let storage = self.storage.clone();
        let name = selected
            .display_name
            .filter(|name| !name.is_empty())
            .ok_or(WaypointCommandError::MissingName)?;
        let catalog = modes
            .normal()
            .send(GetWaypointCatalog)
            .await
            .map_err(|_| WaypointCommandError::DriverStopped)?;
        let source_name = name.clone();
        let dataset =
            tokio::task::spawn_blocking(move || storage.import(&source_name, &selected.bytes))
                .await
                .map_err(|_| WaypointCommandError::WorkerFailed)?
                .map_err(|error| {
                    tracing::warn!(%error, "Could not store waypoint source");
                    WaypointCommandError::StorageFailed
                })?;
        let mut replacement = (*catalog).clone();
        replacement.sources.insert(name, dataset.into());
        modes
            .send(ReplaceWaypointCatalog(Arc::new(replacement)))
            .await
            .map_err(|_| WaypointCommandError::DriverStopped)
    }
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[error("{self:?}")]
pub enum WaypointCommandError {
    NotFound,
    Busy,
    MissingName,
    StorageFailed,
    DriverStopped,
    WorkerFailed,
}

#[tauri::command]
pub async fn remove_waypoints(
    source_name: String,
    state: tauri::State<'_, WaypointCommandState>,
    setup: SharedSetup,
) -> Result<(), WaypointCommandError> {
    let _guard = state
        .mutation
        .try_lock()
        .map_err(|_| WaypointCommandError::Busy)?;
    let modes = setup.lock().await;
    let catalog = modes
        .normal()
        .send(GetWaypointCatalog)
        .await
        .map_err(|_| WaypointCommandError::DriverStopped)?;
    let mut replacement = (*catalog).clone();
    if replacement.sources.remove(&source_name).is_none() {
        return Ok(());
    }
    let storage = state.storage.clone();
    tokio::task::spawn_blocking(move || storage.remove(&source_name))
        .await
        .map_err(|_| WaypointCommandError::WorkerFailed)?
        .map_err(|error| {
            tracing::warn!(%error, "Could not remove waypoint source");
            WaypointCommandError::StorageFailed
        })?;
    modes
        .send(ReplaceWaypointCatalog(Arc::new(replacement)))
        .await
        .map_err(|_| WaypointCommandError::DriverStopped)?;
    Ok(())
}

#[tauri::command]
pub async fn set_waypoints_enabled(
    source_name: String,
    enabled: bool,
    state: tauri::State<'_, WaypointCommandState>,
    setup: SharedSetup,
) -> Result<(), WaypointCommandError> {
    let _guard = state
        .mutation
        .try_lock()
        .map_err(|_| WaypointCommandError::Busy)?;
    let modes = setup.lock().await;
    let catalog = modes
        .normal()
        .send(GetWaypointCatalog)
        .await
        .map_err(|_| WaypointCommandError::DriverStopped)?;
    let mut replacement = (*catalog).clone();
    let source = replacement
        .sources
        .get_mut(&source_name)
        .ok_or(WaypointCommandError::NotFound)?;
    let storage = state.storage.clone();
    *source = tokio::task::spawn_blocking(move || storage.set_enabled(&source_name, enabled))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Waypoint activation worker failed");
            WaypointCommandError::WorkerFailed
        })?
        .map_err(|error| {
            tracing::warn!(%error, "Could not persist waypoint activation");
            WaypointCommandError::StorageFailed
        })?;
    modes
        .send(ReplaceWaypointCatalog(Arc::new(replacement)))
        .await
        .map_err(|_| WaypointCommandError::DriverStopped)
}

#[cfg(test)]
mod tests;
