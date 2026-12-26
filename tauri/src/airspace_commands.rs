//! Commands that import, enable, and remove airspace files.

use crate::airspace_storage::AirspaceStorage;
use crate::file_picker::PickedFileBytes;
use crate::modes::{AllModes, SharedSetup};
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;
use tauri::Manager as _;
use tokio::sync::Mutex;
use updraft_core::{AirspaceCatalog, AirspaceState, GetAirspaceSnapshot, ReplaceAirspaceCatalog};

/// Loads the stored airspace files and manages the state of the airspace commands.
///
/// # Errors
///
/// Returns an error when the airspace files cannot be listed.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
) -> std::io::Result<AirspaceState> {
    let storage = AirspaceStorage::new(data_directory);
    let airspace = AirspaceState::at_startup(storage.load()?);
    app.manage(AirspaceCommandState::new(storage));
    Ok(airspace)
}

pub struct AirspaceCommandState {
    storage: AirspaceStorage,
    mutation: Arc<Mutex<()>>,
}

impl AirspaceCommandState {
    pub fn new(storage: AirspaceStorage) -> Self {
        Self {
            storage,
            mutation: Arc::new(Mutex::new(())),
        }
    }

    pub async fn import_selected(
        &self,
        selected: PickedFileBytes,
        modes: &AllModes<'_>,
    ) -> Result<(), AirspaceCommandError> {
        let _guard = self.mutation.try_lock().map_err(|_| {
            tracing::warn!("Rejected an airspace import because another change is active");
            AirspaceCommandError::Busy
        })?;
        let storage = self.storage.clone();
        let source_name = selected
            .display_name
            .filter(|name| !name.is_empty())
            .ok_or(AirspaceCommandError::MissingName)?;
        let snapshot = modes
            .normal()
            .send(GetAirspaceSnapshot)
            .await
            .map_err(|_| AirspaceCommandError::DriverStopped {
                source_name: Some(source_name.clone()),
            })?;
        let name = source_name.clone();
        let dataset =
            tokio::task::spawn_blocking(move || storage.import_airspace(&selected.bytes, &name))
                .await
                .map_err(|error| {
                    tracing::warn!(%error, "Airspace import worker failed");
                    AirspaceCommandError::WorkerFailed
                })?
                .map_err(|error| {
                    tracing::warn!(%error, "Could not store airspace source");
                    AirspaceCommandError::StorageFailed {
                        source_name: Some(source_name.clone()),
                    }
                })?;
        let mut catalog = (*snapshot.catalog).clone();
        catalog.sources.insert(source_name.clone(), dataset.into());
        activate_airspace_catalog(modes, catalog, source_name).await
    }
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AirspaceCommandError {
    #[error("airspace source does not exist")]
    NotFound { source_name: String },
    #[error("could not persist airspace source")]
    StorageFailed {
        #[serde(skip_serializing_if = "Option::is_none")]
        source_name: Option<String>,
    },
    #[error("driver stopped")]
    DriverStopped {
        #[serde(skip_serializing_if = "Option::is_none")]
        source_name: Option<String>,
    },
    #[error("selected airspace file has no display name")]
    MissingName,
    #[error("airspace worker failed")]
    WorkerFailed,
    #[error("another airspace mutation is active")]
    Busy,
}

#[tauri::command]
pub async fn remove_airspace(
    source_name: String,
    state: tauri::State<'_, AirspaceCommandState>,
    setup: SharedSetup,
) -> Result<(), AirspaceCommandError> {
    let _mutation = state
        .mutation
        .try_lock()
        .map_err(|_| AirspaceCommandError::Busy)?;
    let modes = setup.lock().await;
    let snapshot = modes
        .normal()
        .send(GetAirspaceSnapshot)
        .await
        .map_err(|_| AirspaceCommandError::DriverStopped {
            source_name: Some(source_name.clone()),
        })?;
    let mut catalog = (*snapshot.catalog).clone();
    if catalog.sources.remove(&source_name).is_none() {
        return Ok(());
    }
    let storage = state.storage.clone();
    let name = source_name.clone();
    tokio::task::spawn_blocking(move || storage.remove(&name))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Airspace removal worker failed");
            AirspaceCommandError::WorkerFailed
        })?
        .map_err(|error| {
            tracing::warn!(%error, "Could not remove stored airspace source");
            AirspaceCommandError::StorageFailed {
                source_name: Some(source_name.clone()),
            }
        })?;
    activate_airspace_catalog(&modes, catalog, source_name).await
}

#[tauri::command]
pub async fn set_airspace_enabled(
    source_name: String,
    enabled: bool,
    state: tauri::State<'_, AirspaceCommandState>,
    setup: SharedSetup,
) -> Result<(), AirspaceCommandError> {
    let _mutation = state
        .mutation
        .try_lock()
        .map_err(|_| AirspaceCommandError::Busy)?;
    let modes = setup.lock().await;
    let snapshot = modes
        .normal()
        .send(GetAirspaceSnapshot)
        .await
        .map_err(|_| AirspaceCommandError::DriverStopped {
            source_name: Some(source_name.clone()),
        })?;
    let mut catalog = (*snapshot.catalog).clone();
    let Some(source) = catalog.sources.get_mut(&source_name) else {
        return Err(AirspaceCommandError::NotFound { source_name });
    };
    let storage = state.storage.clone();
    let name = source_name.clone();
    *source = tokio::task::spawn_blocking(move || storage.set_enabled(&name, enabled))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Airspace activation worker failed");
            AirspaceCommandError::WorkerFailed
        })?
        .map_err(|error| {
            tracing::warn!(%error, "Could not persist airspace activation");
            AirspaceCommandError::StorageFailed {
                source_name: Some(source_name.clone()),
            }
        })?;
    activate_airspace_catalog(&modes, catalog, source_name).await
}

async fn activate_airspace_catalog(
    modes: &AllModes<'_>,
    catalog: AirspaceCatalog,
    source_name: String,
) -> Result<(), AirspaceCommandError> {
    modes
        .send(ReplaceAirspaceCatalog(Arc::new(catalog)))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Could not activate airspace catalog");
            AirspaceCommandError::DriverStopped {
                source_name: Some(source_name),
            }
        })
}

#[cfg(test)]
mod tests;
