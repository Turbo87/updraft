use self::commands::TerrainStatus;
use crate::enroute::{CatalogEntry, download::DownloadFile};
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use tauri::http::{Response, StatusCode, header};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};
use updraft_terrain::{TerrainReader, TerrainTile};

pub mod commands;
mod elevations;
pub use elevations::{Elevation, ElevationLookups, ElevationTarget, WaypointElevations};

/// Loads and manages the inventory of the terrain files. It is empty after an error.
///
/// Returns the elevation lookups for normal mode.
pub fn set_up<R: tauri::Runtime>(app: &tauri::App<R>, data_directory: &Path) -> ElevationLookups {
    let terrain = Terrain::load(data_directory).unwrap_or_else(|error| {
        tracing::warn!(%error, "Could not scan offline terrain directory");
        Terrain::default()
    });
    let elevations = terrain.elevation_lookups();
    app.manage(Arc::new(Mutex::new(terrain)));
    elevations
}

pub struct Terrain {
    files: BTreeMap<String, TerrainSource>,
    directory: PathBuf,
    generation: u64,
    changes: tokio::sync::watch::Sender<u64>,
    /// Serves the elevation lookups and the metadata.
    ///
    /// It has its own lock, so a lookup does not wait while [`Terrain`] changes, opens, or checks
    /// files. Do not lock [`Terrain`] while this reader is locked.
    reader: Arc<Mutex<TerrainReader>>,
    /// Serve the elevation lookups of the overlays and of the installed waypoints. They get the same
    /// changes as `reader`.
    ///
    /// An overlay drops its reader when it ends. The number counts the changes of the files. It
    /// changes only while the reader is locked, so a lookup can check it without a gap.
    separate_readers: Vec<(Weak<Mutex<TerrainReader>>, Arc<AtomicU64>)>,
    /// Serves the map tiles. It has its own lock, so tile reads do not delay elevation lookups.
    ///
    /// Do not lock [`Terrain`] while this reader is locked. Each generation has a new reader.
    map_reader: Arc<Mutex<TerrainReader>>,
    subscribers: BTreeMap<u32, Channel<TerrainStatus>>,
}

#[derive(Debug)]
enum TerrainSource {
    Active,
    Disabled,
    Unavailable(anyhow::Error),
}

/// A requested resource that can be read without the [`Terrain`] lock.
enum TerrainResource {
    Metadata(Result<Vec<u8>>),
    Tile {
        reader: Arc<Mutex<TerrainReader>>,
        coordinates: [u32; 3],
    },
    /// A tile with half of its width and height.
    OverviewTile {
        reader: Arc<Mutex<TerrainReader>>,
        coordinates: [u32; 3],
    },
}

impl Default for Terrain {
    fn default() -> Self {
        Self {
            files: BTreeMap::new(),
            directory: PathBuf::new(),
            generation: 0,
            changes: tokio::sync::watch::channel(0).0,
            subscribers: BTreeMap::new(),
            reader: Arc::default(),
            separate_readers: Vec::new(),
            map_reader: Arc::default(),
        }
    }
}

impl Terrain {
    pub fn load(directory: &Path) -> Result<Self> {
        let mut terrain = Self {
            directory: directory.to_owned(),
            ..Self::default()
        };
        for (id, path) in crate::enroute::storage::installed_files(directory)? {
            if !id.ends_with(".terrain") {
                continue;
            }
            let source = if path.with_extension("terrain.disabled").try_exists()? {
                TerrainSource::Disabled
            } else {
                let mut reader = lock_reader(&terrain.reader);
                let mut map_reader = lock_reader(&terrain.map_reader);
                match open_terrain(&mut reader, &mut map_reader, &id, &path) {
                    Ok(()) => TerrainSource::Active,
                    Err(error) => TerrainSource::Unavailable(error),
                }
            };
            if let TerrainSource::Unavailable(error) = &source {
                tracing::warn!(%error, path = %path.display(), "Could not open offline terrain");
            }
            terrain.files.insert(id, source);
        }
        Ok(terrain)
    }

    pub fn elevation(&self, position: updraft_geo::LatLon) -> Result<Option<f64>> {
        lock_reader(&self.reader).elevation(position)
    }

    pub fn available_updates(&self, entries: &[CatalogEntry]) -> Result<Vec<&'static str>> {
        crate::enroute::storage::available_updates(&self.directory, &self.files, entries, "terrain")
    }

    /// Selects the resource for a request path of the form `{generation}/{resource}`.
    ///
    /// # Errors
    ///
    /// Returns the HTTP status 400 for an invalid path and 404 for another generation.
    fn resource(&self, path: &str) -> Result<TerrainResource, StatusCode> {
        let (generation, path) = path
            .split_once('/')
            .and_then(|(generation, path)| Some((generation.parse::<u64>().ok()?, path)))
            .ok_or(StatusCode::BAD_REQUEST)?;
        if generation != self.generation {
            return Err(StatusCode::NOT_FOUND);
        }
        match path {
            "metadata.json" => return Ok(TerrainResource::Metadata(self.metadata())),
            "overview/metadata.json" => {
                return Ok(TerrainResource::Metadata(self.overview_metadata()));
            }
            _ => {}
        }
        let overview_path = path.strip_prefix("overview/");
        let path = overview_path.unwrap_or(path);
        let coordinates = terrain_coordinates(path).ok_or(StatusCode::BAD_REQUEST)?;
        let reader = self.map_reader.clone();
        Ok(if overview_path.is_some() {
            TerrainResource::OverviewTile {
                reader,
                coordinates,
            }
        } else {
            TerrainResource::Tile {
                reader,
                coordinates,
            }
        })
    }

    pub fn set_enabled(&mut self, name: &str, enabled: bool) -> Result<()> {
        ensure!(
            self.files.contains_key(name),
            "Terrain file is not installed"
        );
        let path = self.directory.join(name);
        let marker = path.with_extension("terrain.disabled");
        crate::enroute::storage::persist_enabled(&marker, enabled)?;
        self.recheck(|id, source| {
            if id == name {
                enabled
            } else {
                !matches!(source, TerrainSource::Disabled)
            }
        });
        Ok(())
    }

    pub fn install_download(&mut self, name: &str, download: DownloadFile) -> Result<()> {
        let path = self.directory.join(name);
        ensure!(
            download.destination() == path,
            "Terrain download destination does not match"
        );
        if !self.files.contains_key(name) {
            let marker = path.with_extension("terrain.disabled");
            crate::enroute::storage::persist_enabled(&marker, true)?;
        }
        let previous = self.files.remove(name);
        let installed = previous.is_some();
        let enabled = !matches!(previous, Some(TerrainSource::Disabled));
        // Close SQLite before replacement, including on Windows.
        self.close(name);
        let result = download.install();
        if result.is_ok() || installed {
            self.files.insert(name.to_owned(), TerrainSource::Disabled);
            self.recheck(|id, source| {
                if id == name {
                    enabled
                } else {
                    !matches!(source, TerrainSource::Disabled)
                }
            });
        }
        result
    }

    fn remove(&mut self, name: &str) -> Result<()> {
        let path = self.directory.join(name);
        let source = self
            .files
            .get_mut(name)
            .context("Terrain file is not installed")?;
        let enabled = !matches!(source, TerrainSource::Disabled);
        // Close SQLite before deletion, including on Windows.
        *source = TerrainSource::Disabled;
        self.close(name);
        let marker = path.with_extension("terrain.disabled");
        let paths = [&path, &marker];
        let result = paths
            .into_iter()
            .try_for_each(|path| match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            });
        if result.is_ok() {
            self.files.remove(name);
        }
        self.recheck(|id, source| {
            if id == name {
                enabled
            } else {
                !matches!(source, TerrainSource::Disabled)
            }
        });
        result.map_err(Into::into)
    }

    /// Closes a file in all readers. Waits for running lookups and a running tile read.
    fn close(&mut self, name: &str) {
        self.change_separate_files(|files| files.remove(name));
        lock_reader(&self.reader).remove(name);
        lock_reader(&self.map_reader).remove(name);
    }

    /// Changes the files of each separate reader that is still in use.
    fn change_separate_files(&self, change: impl Fn(&mut TerrainReader)) {
        for (reader, changes) in &self.separate_readers {
            let Some(reader) = reader.upgrade() else {
                continue;
            };
            let mut reader = lock_reader(&reader);
            change(&mut reader);
            changes.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Opens the active files for a separate reader.
    fn open_separate_files(&self) -> TerrainReader {
        let mut reader = TerrainReader::default();
        for (id, source) in &self.files {
            if !matches!(source, TerrainSource::Active) {
                continue;
            }
            let path = self.directory.join(id);
            if let Err(error) = reader.insert(id.clone(), &path) {
                tracing::warn!(%error, path = %path.display(), "Could not open offline terrain for a separate reader");
            }
        }
        reader
    }

    fn recheck(&mut self, is_enabled: impl Fn(&str, &TerrainSource) -> bool) {
        let mut reader = TerrainReader::default();
        let mut map_reader = TerrainReader::default();
        for (id, source) in &mut self.files {
            if !is_enabled(id, source) {
                *source = TerrainSource::Disabled;
                continue;
            }
            let path = self.directory.join(id);
            *source = match open_terrain(&mut reader, &mut map_reader, id, &path) {
                Ok(()) => TerrainSource::Active,
                Err(error) => {
                    tracing::warn!(%error, path = %path.display(), "Could not open offline terrain");
                    TerrainSource::Unavailable(error)
                }
            };
        }
        // Lookups use the previous files until here, so they do not wait for the new ones.
        std::mem::swap(&mut *lock_reader(&self.reader), &mut reader);
        self.separate_readers
            .retain(|(reader, _)| reader.strong_count() > 0);
        self.change_separate_files(|files| *files = self.open_separate_files());
        // Waiting tile requests keep the old map reader. It must not give them
        // tiles of the new generation, so it stays empty.
        let map_reader = Arc::new(Mutex::new(map_reader));
        let previous = std::mem::replace(&mut self.map_reader, map_reader);
        lock_reader(&previous).clear();
        self.generation += 1;
        self.changes.send_replace(self.generation);
        self.publish();
    }

    fn metadata(&self) -> Result<Vec<u8>> {
        let terrain = lock_reader(&self.reader).metadata();
        let generation = self.generation;
        let tiles = format!("updraft://localhost/terrain/{generation}/{{z}}/{{x}}/{{y}}.webp");
        let mut metadata = serde_json::json!({
            "tilejson": "3.0.0",
            "tiles": [tiles],
            "encoding": "terrarium",
            "attribution": terrain.attributions.join("<br>"),
        });
        if let Some(coverage) = terrain.coverage {
            metadata["tileSize"] = coverage.tile_size.into();
            metadata["minzoom"] = coverage.min_zoom.into();
            metadata["maxzoom"] = coverage.max_zoom.into();
        }
        Ok(serde_json::to_vec(&metadata)?)
    }

    /// Describes the tiles that show the relief below the lowest zoom level of the files.
    ///
    /// The map draws the tiles of the lowest level at a quarter of their usual size, so it uses
    /// them for two more zoom levels.
    fn overview_metadata(&self) -> Result<Vec<u8>> {
        let generation = self.generation;
        let tiles =
            format!("updraft://localhost/terrain/{generation}/overview/{{z}}/{{x}}/{{y}}.webp");
        let mut metadata = serde_json::json!({
            "tilejson": "3.0.0",
            "tiles": [tiles],
            "encoding": "terrarium",
        });
        if let Some(coverage) = lock_reader(&self.reader).metadata().coverage {
            metadata["tileSize"] = (coverage.tile_size / 4).into();
            metadata["minzoom"] = coverage.min_zoom.into();
            metadata["maxzoom"] = coverage.min_zoom.into();
            // A map of a continent has hundreds of these tiles. Without the bounds, MapLibre
            // would request all of them, also where no file is installed.
            metadata["bounds"] = coverage.bounds.to_vec().into();
        }
        Ok(serde_json::to_vec(&metadata)?)
    }
}

/// Opens a file in both readers.
///
/// # Errors
///
/// Returns an error when one reader cannot open the file. The file is then in neither reader.
fn open_terrain(
    reader: &mut TerrainReader,
    map_reader: &mut TerrainReader,
    id: &str,
    path: &Path,
) -> Result<()> {
    reader.insert(id.to_owned(), path)?;
    let result = map_reader.insert(id.to_owned(), path);
    result.inspect_err(|_| reader.remove(id))
}

fn lock_reader(reader: &Mutex<TerrainReader>) -> MutexGuard<'_, TerrainReader> {
    reader.lock().expect("terrain reads should not panic")
}

/// Returns the terrain elevation at a position in meters above MSL. `None` without active terrain there.
///
/// # Errors
///
/// Returns an error when the terrain file cannot be read.
pub async fn sample_elevation(
    terrain: &Arc<Mutex<Terrain>>,
    position: updraft_geo::LatLon,
) -> Result<Option<f64>> {
    let terrain = terrain.clone();
    tauri::async_runtime::spawn_blocking(move || {
        terrain
            .lock()
            .expect("terrain access should not panic")
            .elevation(position)
    })
    .await
    .unwrap_or_else(|error| Err(error.into()))
}

/// Reads terrain tiles and metadata on a blocking worker.
pub async fn terrain_resource_response<R: tauri::Runtime>(
    app: AppHandle<R>,
    path: String,
) -> Response<Vec<u8>> {
    let terrain = app.state::<Arc<Mutex<Terrain>>>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let resource = terrain
            .lock()
            .expect("terrain access should not panic")
            .resource(&path);
        resource_response(resource, &path)
    })
    .await
    .unwrap_or_else(|error| {
        tracing::warn!(%error, "Offline terrain resource worker failed");
        Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Vec::new())
            .expect("the fixed error response should be valid")
    })
}

/// Reads a resource from [`Terrain::resource()`]. `path` is the request path for the log.
fn resource_response(
    resource: Result<TerrainResource, StatusCode>,
    path: &str,
) -> Response<Vec<u8>> {
    // MapLibre updates the complete source after each 404. This is too slow for the many tiles
    // of the overview, so their status is 204.
    let missing = match resource {
        Ok(TerrainResource::OverviewTile { .. }) => StatusCode::NO_CONTENT,
        _ => StatusCode::NOT_FOUND,
    };
    let (content_type, result) = match resource {
        Ok(TerrainResource::Metadata(metadata)) => ("application/json", metadata.map(Some)),
        Ok(TerrainResource::Tile {
            reader,
            coordinates: [z, x, y],
        }) => ("image/webp", lock_reader(&reader).tile(z, x, y)),
        Ok(TerrainResource::OverviewTile {
            reader,
            coordinates,
        }) => ("image/webp", overview_tile(&reader, coordinates)),
        Err(status) => return error_response(status),
    };
    let (status, body) = match result {
        Ok(Some(data)) => (StatusCode::OK, data),
        Ok(None) => (missing, Vec::new()),
        Err(error) => {
            tracing::warn!(?error, path, "Could not read offline terrain resource");
            (StatusCode::INTERNAL_SERVER_ERROR, Vec::new())
        }
    };
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .expect("the fixed terrain response should be valid")
}

fn overview_tile(reader: &Mutex<TerrainReader>, [z, x, y]: [u32; 3]) -> Result<Option<Vec<u8>>> {
    // The lock ends here, so the calculation does not delay other tile reads.
    let tile = lock_reader(reader).tile(z, x, y)?;
    tile.map(|tile| TerrainTile::decode(&tile)?.half_size_webp())
        .transpose()
}

fn error_response(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CACHE_CONTROL, "no-store")
        .body(Vec::new())
        .expect("the fixed error response should be valid")
}

fn terrain_coordinates(path: &str) -> Option<[u32; 3]> {
    crate::tile_coordinates::tile_coordinates(path.strip_suffix(".webp")?)
}

#[cfg(test)]
pub mod tests;
