use crate::{
    airspace_commands::{AirspaceCommandError, AirspaceCommandState},
    file_picker::{FileBytesPickerState, PickedFileBytes},
    modes::SharedSetup,
    waypoints::commands::{WaypointCommandError, WaypointCommandState},
};
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::{Mutex, MutexGuard};

#[derive(Default)]
pub struct DataImportState {
    selection: Mutex<Option<Selection>>,
    /// The ID of the next selection. Changes only while `selection` is locked.
    next_id: AtomicU64,
}

impl DataImportState {
    /// Locks the selection for one command.
    ///
    /// Fails while another command has the lock. [`import_data_file()`] keeps it during the import.
    fn lock_selection(&self) -> Result<MutexGuard<'_, Option<Selection>>, DataImportError> {
        self.selection.try_lock().map_err(|_| {
            tracing::warn!("Rejected a data file command because another one is active");
            DataImportError::Busy
        })
    }
}

struct Selection {
    info: SelectedDataFile,
    file: PickedFileBytes,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedDataFile {
    selection_id: String,
    source_name: String,
    data_type: DataType,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum DataType {
    Airspace,
    Waypoints,
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "kind", content = "error", rename_all = "camelCase")]
#[error("{self:?}")]
pub enum DataImportError {
    Busy,
    ReadFailed,
    MissingName,
    UnsupportedType,
    NoSelection,
    Airspace(#[from] AirspaceCommandError),
    Waypoints(#[from] WaypointCommandError),
}

/// Lets the pilot select a file, and keeps it for [`import_data_file()`].
///
/// Returns `None` when the pilot selected no file, or when a newer call replaced this one.
///
/// A new call does not wait for an earlier one, because the file picker does not always give a
/// result. On Android, it gives none when the pilot swipes the app away.
///
/// # Errors
///
/// Returns an error during an import, when Updraft cannot read the file, or when the name of the
/// file is missing or has an unsupported extension.
#[tauri::command]
pub async fn select_data_file(
    state: tauri::State<'_, DataImportState>,
    picker: tauri::State<'_, FileBytesPickerState>,
) -> Result<Option<SelectedDataFile>, DataImportError> {
    let id = {
        let mut selection = state.lock_selection()?;
        *selection = None;
        state.next_id.fetch_add(1, Ordering::Relaxed)
    };
    let Some(file) = picker
        .pick_file_bytes(Box::new(|_| {}))
        .await
        .map_err(|error| {
            let error = anyhow::Error::from(error);
            tracing::warn!(?error, "Could not select data file");
            DataImportError::ReadFailed
        })?
    else {
        return Ok(None);
    };
    // This does not use `lock_selection()`, because a short discard must not lose the file.
    let mut selection = state.selection.lock().await;
    if state.next_id.load(Ordering::Relaxed) != id + 1 {
        tracing::info!("Ignored a data file because a newer selection replaced it");
        return Ok(None);
    }
    let name = file
        .display_name
        .as_deref()
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            tracing::warn!("Rejected a data file without a name");
            DataImportError::MissingName
        })?;
    let extension = std::path::Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str());
    let data_type = match extension.map(str::to_ascii_lowercase).as_deref() {
        Some("txt") => DataType::Airspace,
        Some("cup" | "cupx") => DataType::Waypoints,
        _ => {
            tracing::warn!(name, "Rejected a data file with an unsupported type");
            return Err(DataImportError::UnsupportedType);
        }
    };
    let info = SelectedDataFile {
        selection_id: id.to_string(),
        source_name: name.to_owned(),
        data_type,
    };
    *selection = Some(Selection {
        info: info.clone(),
        file,
    });
    Ok(Some(info))
}

#[tauri::command]
pub async fn discard_data_file(
    selection_id: String,
    state: tauri::State<'_, DataImportState>,
) -> Result<(), DataImportError> {
    let mut selection = state.lock_selection()?;
    if selection
        .as_ref()
        .is_some_and(|s| s.info.selection_id == selection_id)
    {
        *selection = None;
    }
    Ok(())
}

#[tauri::command]
pub async fn import_data_file(
    selection_id: String,
    state: tauri::State<'_, DataImportState>,
    airspace: tauri::State<'_, AirspaceCommandState>,
    waypoints: tauri::State<'_, WaypointCommandState>,
    setup: SharedSetup,
) -> Result<SelectedDataFile, DataImportError> {
    let mut selection = state.lock_selection()?;
    let selected = selection
        .take_if(|s| s.info.selection_id == selection_id)
        .ok_or_else(|| {
            tracing::warn!("Rejected an import because the selected data file is gone");
            DataImportError::NoSelection
        })?;
    let modes = setup.lock().await;
    match selected.info.data_type {
        DataType::Airspace => {
            airspace.import_selected(selected.file, &modes).await?;
        }
        DataType::Waypoints => {
            waypoints.import_selected(selected.file, &modes).await?;
        }
    }
    Ok(selected.info)
}

#[cfg(test)]
mod tests;
