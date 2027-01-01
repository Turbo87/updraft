use super::storage::WaypointStorage;
use crate::file_picker::PickedFileBytes;
use crate::modes::{AllModes, Modes, SharedSetup};
use crate::terrain::{Terrain, WaypointElevations};
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;
use tauri::Manager as _;
use tokio::sync::Mutex;
use updraft_core::{GetWaypointCatalog, ReplaceWaypointCatalog, WaypointCatalog};

/// Sends the stored waypoint files to the core and manages the state of the waypoint commands.
///
/// The waypoints get their terrain elevations in the background, and then follow each change of the
/// terrain files. The app must already manage the [`Terrain`].
///
/// # Errors
///
/// Returns an error when the waypoint files cannot be listed or when the driver stops.
pub(crate) fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
    modes: Arc<Modes>,
) -> anyhow::Result<()> {
    let elevations = {
        let terrain = app.state::<Arc<std::sync::Mutex<Terrain>>>();
        let mut terrain = terrain.lock().expect("terrain access should not panic");
        terrain.waypoint_elevations()
    };
    let storage = WaypointStorage::new(data_directory.to_owned());
    let catalog = ReplaceWaypointCatalog(Arc::new(storage.load()?));
    tauri::async_runtime::block_on(modes.normal().send(catalog))?;
    app.manage(WaypointCommandState::new(storage, elevations.clone()));
    tauri::async_runtime::spawn(follow_terrain(elevations, modes));
    Ok(())
}

/// Updates the waypoints of all modes now and after each change of the terrain files.
///
/// The first update runs here, because a file with thousands of unknown elevations would delay the
/// start of the app. A change that affects no waypoint keeps the catalog, so the IDs of the
/// waypoints stay valid.
async fn follow_terrain(mut elevations: WaypointElevations, modes: Arc<Modes>) {
    loop {
        if let Err(error) = update_elevations(&elevations, &modes.lock_setup().await).await {
            tracing::warn!(%error, "Could not update the terrain elevations of the waypoints");
        }
        if !modes.normal().is_running() || !elevations.changed().await {
            return;
        }
    }
}

/// Sends a new catalog to all modes if the terrain elevation of a waypoint changed.
async fn update_elevations(
    elevations: &WaypointElevations,
    modes: &AllModes<'_>,
) -> Result<(), WaypointCommandError> {
    let catalog = modes.normal().send(GetWaypointCatalog).await;
    let catalog = catalog.map_err(|_| WaypointCommandError::DriverStopped)?;
    let (catalog, changed) = with_elevations((*catalog).clone(), elevations).await?;
    if changed {
        send_catalog(catalog, modes).await?;
    }
    Ok(())
}

/// Returns the catalog with the current terrain elevations, and whether a waypoint changed.
async fn with_elevations(
    mut catalog: WaypointCatalog,
    elevations: &WaypointElevations,
) -> Result<(WaypointCatalog, bool), WaypointCommandError> {
    let elevations = elevations.clone();
    let update = tokio::task::spawn_blocking(move || {
        let changed = elevations.update(&mut catalog);
        (catalog, changed)
    });
    update.await.map_err(|error| {
        tracing::warn!(%error, "Waypoint elevation worker failed");
        WaypointCommandError::WorkerFailed
    })
}

async fn send_catalog(
    catalog: WaypointCatalog,
    modes: &AllModes<'_>,
) -> Result<(), WaypointCommandError> {
    let input = ReplaceWaypointCatalog(Arc::new(catalog));
    let sent = modes.send(input).await;
    sent.map_err(|_| WaypointCommandError::DriverStopped)
}

pub struct WaypointCommandState {
    storage: WaypointStorage,
    elevations: WaypointElevations,
    mutation: Mutex<()>,
    /// Permits only one image at a time, because a large one needs more than 100 MB of memory.
    image_access: Mutex<()>,
}

impl WaypointCommandState {
    pub fn new(storage: WaypointStorage, elevations: WaypointElevations) -> Self {
        Self {
            storage,
            elevations,
            mutation: Mutex::new(()),
            image_access: Mutex::new(()),
        }
    }

    /// Reads an image of a CUPX source and passes its original bytes to `process`.
    ///
    /// This waits until the previous image is complete.
    ///
    /// # Errors
    ///
    /// Returns an error if the stored file or the image cannot be read, or if `process` fails or
    /// panics.
    pub(super) async fn process_image<T: Send + 'static>(
        &self,
        source_name: String,
        image_name: String,
        process: impl FnOnce(Vec<u8>) -> anyhow::Result<T> + Send + 'static,
    ) -> anyhow::Result<T> {
        let _guard = self.image_access.lock().await;
        let storage = self.storage.clone();
        tokio::task::spawn_blocking(move || process(storage.read_image(&source_name, &image_name)?))
            .await?
    }

    /// Sends a changed catalog with its terrain elevations to all modes.
    async fn publish(
        &self,
        catalog: WaypointCatalog,
        modes: &AllModes<'_>,
    ) -> Result<(), WaypointCommandError> {
        let (catalog, _) = with_elevations(catalog, &self.elevations).await?;
        send_catalog(catalog, modes).await
    }

    pub async fn import_selected(
        &self,
        selected: PickedFileBytes,
        modes: &AllModes<'_>,
    ) -> Result<(), WaypointCommandError> {
        let _guard = self.mutation.try_lock().map_err(|_| {
            tracing::warn!("Rejected a waypoint import because another change is active");
            WaypointCommandError::Busy
        })?;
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
        self.publish(replacement, modes).await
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
    state.publish(replacement, &modes).await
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
    state.publish(replacement, &modes).await
}

#[cfg(test)]
mod tests;
