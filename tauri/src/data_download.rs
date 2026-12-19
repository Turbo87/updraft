//! Commands that update the basemap and terrain files from the Enroute catalog.

use crate::basemap::Basemaps;
use crate::enroute::CatalogEntry;
use crate::enroute::catalog::CatalogService;
use crate::enroute::commands::DownloadCommands;
use crate::enroute::download::DownloadFile;
use crate::enroute::queue::{DownloadOutcome, DownloadQueue};
use crate::terrain::Terrain;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, Runtime};

#[tauri::command]
pub async fn get_enroute_basemap_updates(
    catalog: tauri::State<'_, Arc<CatalogService>>,
    basemaps: tauri::State<'_, Arc<Mutex<Basemaps>>>,
) -> Result<Vec<&'static str>, &'static str> {
    let cached = catalog
        .status()
        .cached
        .ok_or("Basemap catalog is unavailable")?;
    let basemaps = basemaps.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        basemaps.lock().unwrap().available_updates(&cached.entries)
    })
    .await
    .unwrap_or_else(|error| Err(error.into()))
    .map_err(|error| {
        tracing::warn!(%error, "Could not check basemap updates");
        "Could not check basemap updates"
    })
}

#[tauri::command]
pub async fn get_enroute_terrain_updates(
    catalog: tauri::State<'_, Arc<CatalogService>>,
    terrain: tauri::State<'_, Arc<Mutex<Terrain>>>,
) -> Result<Vec<&'static str>, &'static str> {
    let cached = catalog
        .status()
        .cached
        .ok_or("Terrain catalog is unavailable")?;
    let terrain = terrain.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        terrain.lock().unwrap().available_updates(&cached.entries)
    })
    .await
    .unwrap_or_else(|error| Err(error.into()))
    .map_err(|error| {
        tracing::warn!(%error, "Could not check terrain updates");
        "Could not check terrain updates"
    })
}

#[tauri::command(async)]
pub fn download_enroute_files<R: Runtime>(
    paths: Vec<String>,
    app: AppHandle<R>,
    state: tauri::State<'_, DownloadCommands>,
    catalog: tauri::State<'_, Arc<CatalogService>>,
) -> Result<(), &'static str> {
    let cached = catalog
        .status()
        .cached
        .ok_or("Enroute catalog is unavailable")?;
    let entries = paths
        .iter()
        .map(|path| {
            let entry = cached.entries.iter().find(|entry| entry.path == path);
            entry.cloned().ok_or("File is not in the Enroute catalog")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|_| "Could not locate data directory")?;
    let queue = state.queue.clone();
    {
        let mut queue = queue.lock().unwrap();
        for entry in entries {
            queue.enqueue(entry);
        }
        if queue.has_active() {
            return Ok(());
        }
    }
    tauri::async_runtime::spawn(async move {
        while let Some((attempt, download)) = DownloadQueue::transfer_next(&queue, &directory).await
        {
            let installer = app.clone();
            let active = attempt.clone();
            let result = tauri::async_runtime::spawn_blocking(move || {
                let basemaps = installer.state::<Arc<Mutex<Basemaps>>>();
                let terrain = installer.state::<Arc<Mutex<Terrain>>>();
                let downloads = installer.state::<DownloadCommands>();
                install_download(&downloads.queue, &basemaps, &terrain, &attempt, download);
            })
            .await;
            if let Err(error) = result {
                tracing::error!(%error, "Enroute installation worker failed");
                match queue.lock() {
                    Ok(mut queue) => {
                        queue.finish(&active, DownloadOutcome::Failed);
                    }
                    Err(_) => break,
                }
            }
        }
    });
    Ok(())
}

/// Installs a completed download and records the result in the queue.
///
/// Nothing happens if the download is no longer active, for example after a cancellation. An
/// installation error is logged and marks the download as failed.
///
/// Call this on a blocking worker. The queue stays locked until the end, so that nobody can
/// cancel the download during the installation.
pub fn install_download(
    queue: &Mutex<DownloadQueue>,
    basemaps: &Mutex<Basemaps>,
    terrain: &Mutex<Terrain>,
    attempt: &Arc<CatalogEntry>,
    download: DownloadFile,
) {
    let mut queue = queue.lock().unwrap();
    if !queue.is_active(attempt) {
        return;
    }
    let name = format!("enroute/{}", attempt.path);
    let result = if attempt.path.ends_with(".terrain") {
        terrain.lock().unwrap().install_download(&name, download)
    } else {
        basemaps.lock().unwrap().install_download(&name, download)
    };
    let outcome = match result {
        Ok(()) => DownloadOutcome::Installed,
        Err(error) => {
            tracing::warn!(%error, name, "Could not install downloaded Enroute file");
            DownloadOutcome::Failed
        }
    };
    queue.finish(attempt, outcome);
}

#[cfg(test)]
mod tests;
