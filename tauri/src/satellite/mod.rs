//! Loads satellite images for the weather view from EUMETView, also while the view is closed.

mod eumetview;
mod images;
mod storage;
mod tiles;

use crate::connectivity::NetworkState;
use crate::driver::DriverHandle;
use crate::enroute::subscriptions::StatusChannels;
use crate::modes::Modes;
use crate::page::Page;
use crate::tile_coordinates::tile_coordinates;
use anyhow::Result;
use eumetview::{Eumetview, is_unreachable};
use images::{ImageTile, SatelliteImages, TileImage, WantedTiles};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tauri::http::{Response, StatusCode, header};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};
use tiles::{Tile, ZOOM, tiles_around, visible_tiles};
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::Instant;
use updraft_core::{LatLon, Topic};
use updraft_geo::BoundingBox;

/// EUMETView limits the request rate, and its exact limit is not known.
const MAX_PARALLEL_REQUESTS: usize = 4;
/// The pause of all requests after the server was not reachable.
const UNREACHABLE_PAUSE: Duration = Duration::from_secs(10);
/// The time before the app repeats a request that the server did not answer correctly.
const REFUSED_PAUSE: Duration = Duration::from_secs(60);
/// The usual time between an image and the publication of the next one.
const NEXT_IMAGE_AGE: time::Duration = time::Duration::minutes(25);
const MIN_CHECK_INTERVAL: Duration = Duration::from_secs(2 * 60);
/// Limits the effect of a wrong system clock.
const MAX_CHECK_INTERVAL: Duration = Duration::from_secs(10 * 60);

/// The satellite image that the weather view shows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SatelliteStatus {
    /// `None` until the first tile has loaded.
    image: Option<ShownImage>,
    /// The reason why no newer tiles load, or `None` without a known problem.
    problem: Option<SatelliteProblem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ShownImage {
    /// The UTC in Unix milliseconds.
    unix_milliseconds: i64,
    /// The `x` and `y` coordinates of the loaded tiles at zoom level 7.
    tiles: Vec<[u32; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum SatelliteProblem {
    /// There is no network, or the server is not reachable.
    Offline,
    /// The server does not deliver the images.
    Unavailable,
}

/// The weather view while it is open.
struct OpenView {
    page: Page,
    viewport: BoundingBox,
}

/// The loaded images and the inputs that select the tiles.
pub struct SatelliteService {
    eumetview: Eumetview,
    view: watch::Sender<Option<OpenView>>,
    images: Mutex<SatelliteImages>,
    status: watch::Sender<SatelliteStatus>,
}

impl SatelliteService {
    /// # Errors
    ///
    /// Returns an error when the HTTP client cannot start.
    pub fn new() -> Result<Self> {
        Ok(Self::with_server(Eumetview::new()?))
    }

    fn with_server(eumetview: Eumetview) -> Self {
        Self {
            eumetview,
            view: watch::Sender::new(None),
            images: Mutex::default(),
            status: watch::Sender::default(),
        }
    }

    pub fn status(&self) -> watch::Receiver<SatelliteStatus> {
        self.status.subscribe()
    }

    /// Starts the worker that loads the images.
    ///
    /// While the weather view is closed, the worker loads images only if the setting
    /// [`Settings::satellite_background_loading`](updraft_core::Settings) is on.
    ///
    /// The worker uses the position and the settings of `driver`, and stores the images in the
    /// database at `database`.
    pub fn start(
        self: Arc<Self>,
        driver: &DriverHandle,
        network: watch::Receiver<NetworkState>,
        database: PathBuf,
    ) {
        let mut loader = Loader::new(self, driver, network, database);
        tauri::async_runtime::spawn(async move { loader.run().await });
    }

    fn images(&self) -> MutexGuard<'_, SatelliteImages> {
        self.images.lock().expect("no code panics with this lock")
    }

    /// Returns the visible map, or `None` while the weather view is closed.
    fn viewport(&self) -> Option<BoundingBox> {
        let view = self.view.borrow();
        let view = view.as_ref().filter(|view| view.page.is_current())?;
        Some(view.viewport)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Request {
    NewestTime,
    Tile(ImageTile),
}

enum Answer {
    NewestTime(OffsetDateTime),
    Tile(ImageTile, TileImage),
}

struct Loader {
    service: Arc<SatelliteService>,
    view: watch::Receiver<Option<OpenView>>,
    ownship: watch::Receiver<Option<LatLon>>,
    /// Whether images load while the weather view is closed.
    background_loading: watch::Receiver<bool>,
    network: watch::Receiver<NetworkState>,
    /// The path of the database with the stored images.
    database: PathBuf,
    running: JoinSet<(Request, Result<Answer>)>,
    /// The requests in `running`.
    pending: HashSet<Request>,
    /// The requests that failed, with the time at which the app repeats them.
    refused: HashMap<Request, Instant>,
    newest: Option<OffsetDateTime>,
    next_check: Instant,
    paused_until: Instant,
    problem: Option<SatelliteProblem>,
}

impl Loader {
    fn new(
        service: Arc<SatelliteService>,
        driver: &DriverHandle,
        network: watch::Receiver<NetworkState>,
        database: PathBuf,
    ) -> Self {
        let (ownship_sender, ownship) = watch::channel(None);
        let (background_sender, background_loading) = watch::channel(false);
        driver.subscribe(Box::new(move |topic| {
            match topic {
                Topic::Settings(settings) => {
                    background_sender.send_replace(settings.satellite_background_loading);
                }
                Topic::Instruments(instruments) => {
                    ownship_sender.send_replace(instruments.gps.map(|gps| gps.position));
                }
                _ => {}
            }
            true
        }));
        Self {
            view: service.view.subscribe(),
            service,
            ownship,
            background_loading,
            network,
            database,
            running: JoinSet::new(),
            pending: HashSet::new(),
            refused: HashMap::new(),
            newest: None,
            next_check: Instant::now(),
            paused_until: Instant::now(),
            problem: None,
        }
    }

    async fn run(&mut self) {
        let database = self.database.clone();
        let stored = tauri::async_runtime::spawn_blocking(move || storage::load(&database)).await;
        let (images, store) = stored.expect("the storage does not panic");
        *self.service.images() = images;
        loop {
            self.view.mark_unchanged();
            self.ownship.mark_unchanged();
            self.background_loading.mark_unchanged();
            let online = *self.network.borrow_and_update() != NetworkState::Unavailable;
            let wanted = self.wanted_tiles();
            if let Some(wanted) = &wanted
                && online
            {
                self.start_requests(wanted);
            }
            self.publish(wanted.unwrap_or_default(), online);
            let changes = self.service.images().take_changes();
            if !changes.is_empty() {
                store(changes);
            }
            let next_wake = self.next_wake();
            tokio::select! {
                Some(finished) = self.running.join_next() => match finished {
                    Ok((request, result)) => self.finish(request, result),
                    Err(error) => {
                        // The request is unknown, so all of them can start again.
                        tracing::error!(%error, "Satellite request stopped");
                        self.pending.clear();
                    }
                },
                Ok(()) = self.view.changed() => {}
                Ok(()) = self.ownship.changed() => {}
                Ok(()) = self.background_loading.changed() => {}
                // The network returned or changed, so the server can be reachable again.
                Ok(()) = self.network.changed() => self.paused_until = Instant::now(),
                _ = tokio::time::sleep_until(next_wake) => {}
            }
        }
    }

    /// Returns `None` while no images are necessary.
    fn wanted_tiles(&self) -> Option<WantedTiles> {
        let visible = self.service.viewport().map(visible_tiles);
        if visible.is_none() && !*self.background_loading.borrow() {
            return None;
        }
        let visible = visible.unwrap_or_default();
        let ownship = self.ownship.borrow().map(tiles_around).unwrap_or_default();
        let wanted = WantedTiles { ownship, visible };
        (!wanted.ownship.is_empty() || !wanted.visible.is_empty()).then_some(wanted)
    }

    fn start_requests(&mut self, wanted: &WantedTiles) {
        let now = Instant::now();
        self.refused.retain(|_, retry| *retry > now);
        if now < self.paused_until {
            return;
        }
        if now >= self.next_check {
            self.start(Request::NewestTime);
        }
        let Some(newest) = self.newest else {
            return;
        };
        for tile in self.missing_tiles(newest, wanted) {
            if self.running.len() >= MAX_PARALLEL_REQUESTS {
                break;
            }
            self.start(Request::Tile(tile));
        }
    }

    /// Returns the tiles that the app can request, in the order of their priority.
    fn missing_tiles(&self, newest: OffsetDateTime, wanted: &WantedTiles) -> Vec<ImageTile> {
        let is_refused = |time| {
            let mut refused = self.refused.keys();
            refused.any(|request| matches!(request, Request::Tile(tile) if tile.time == time))
        };
        let images = self.service.images();
        let shown = images.shown();
        let mut missing = images.missing(newest, wanted);
        // The image before the newest one is only a replacement for an image that the server does
        // not deliver.
        let newest_refused = is_refused(newest);
        missing.retain(|tile| tile.time == newest || Some(tile.time) == shown || newest_refused);
        if *self.background_loading.borrow() {
            let mut past = images.missing_past(newest, &wanted.ownship, OffsetDateTime::now_utc());
            // The server has gaps, so one refused tile delays the complete image.
            past.retain(|tile| !is_refused(tile.time));
            missing.extend(past);
        }
        missing
    }

    /// Starts a request, unless it already runs or waits for its repetition.
    fn start(&mut self, request: Request) {
        if self.refused.contains_key(&request) || !self.pending.insert(request) {
            return;
        }
        let eumetview = self.service.eumetview.clone();
        self.running.spawn(async move {
            let result = match request {
                Request::NewestTime => eumetview.newest_time().await.map(Answer::NewestTime),
                Request::Tile(tile) => {
                    let image = eumetview.tile(tile).await;
                    image.map(|image| Answer::Tile(tile, image))
                }
            };
            (request, result)
        });
    }

    fn finish(&mut self, request: Request, result: Result<Answer>) {
        self.pending.remove(&request);
        let now = Instant::now();
        match result {
            Ok(Answer::NewestTime(time)) => {
                self.next_check = now + check_interval(time, OffsetDateTime::now_utc());
                // The server can report an older time than before, also before the last restart.
                let stored = self.service.images().newest();
                self.newest = self.newest.max(stored).max(Some(time));
                if self.problem == Some(SatelliteProblem::Offline) {
                    self.problem = None;
                }
            }
            Ok(Answer::Tile(tile, image)) => {
                self.service.images().insert(tile, image);
                // An older image does not show that the server delivers the newest one.
                if Some(tile.time) == self.newest || self.problem == Some(SatelliteProblem::Offline)
                {
                    self.problem = None;
                }
            }
            Err(error) => {
                let problem = if is_unreachable(&error) {
                    self.paused_until = now + UNREACHABLE_PAUSE;
                    SatelliteProblem::Offline
                } else {
                    self.refused.insert(request, now + REFUSED_PAUSE);
                    if matches!(request, Request::Tile(tile) if Some(tile.time) < self.newest) {
                        tracing::debug!(?error, ?request, "Could not load older satellite image");
                        return;
                    }
                    SatelliteProblem::Unavailable
                };
                // Mobile coverage drops often in flight, so only the first failure is a warning.
                if self.problem == Some(problem) {
                    tracing::debug!(?error, ?request, "Could not load satellite image again");
                } else {
                    tracing::warn!(?error, ?request, "Could not load satellite image");
                }
                self.problem = Some(problem);
            }
        }
    }

    fn publish(&self, wanted: WantedTiles, online: bool) {
        let mut images = self.service.images();
        images.update(self.newest, &wanted, OffsetDateTime::now_utc());
        let image = images.shown().map(|time| ShownImage {
            unix_milliseconds: time.unix_timestamp() * 1000,
            tiles: images.shown_tiles().iter().map(|t| [t.x, t.y]).collect(),
        });
        drop(images);
        let problem = match online {
            true => self.problem,
            false => Some(SatelliteProblem::Offline),
        };
        let status = SatelliteStatus { image, problem };
        self.service.status.send_if_modified(|current| {
            let changed = *current != status;
            *current = status;
            changed
        });
    }

    /// Returns when the next request can start without another event.
    fn next_wake(&self) -> Instant {
        let now = Instant::now();
        let times = self.refused.values().copied();
        let times = times.chain([self.next_check, self.paused_until]);
        let next = times.filter(|time| *time > now).min();
        next.unwrap_or(now + MAX_CHECK_INTERVAL)
    }
}

/// Returns the time until the next image is probably available.
fn check_interval(newest: OffsetDateTime, now: OffsetDateTime) -> Duration {
    let remaining = Duration::try_from(newest + NEXT_IMAGE_AGE - now);
    let remaining = remaining.unwrap_or_default();
    remaining.clamp(MIN_CHECK_INTERVAL, MAX_CHECK_INTERVAL)
}

pub type SatelliteSubscriptions = StatusChannels<SatelliteStatus>;

#[tauri::command(async)]
pub fn subscribe_satellite(
    channel: Channel<SatelliteStatus>,
    state: tauri::State<'_, SatelliteSubscriptions>,
) -> Result<(), &'static str> {
    state
        .subscribe(channel)
        .map_err(|_| "Could not subscribe to satellite status")
}

#[tauri::command(async)]
pub fn unsubscribe_satellite(channel_id: u32, state: tauri::State<'_, SatelliteSubscriptions>) {
    state.unsubscribe(channel_id);
}

/// Sets the visible part of the weather view, or `None` when the view closes.
///
/// The app loads the images for this part of the map while the view is open. A view also closes when
/// its page ends, because Android can destroy a page without notice.
///
/// # Errors
///
/// Returns an error if `bounds` is not a valid viewport.
#[tauri::command]
pub fn set_satellite_viewport(
    bounds: Option<[f64; 4]>,
    service: tauri::State<'_, Arc<SatelliteService>>,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<(), &'static str> {
    let viewport = bounds.map(crate::viewport::viewport).transpose()?;
    service.view.send_replace(viewport.map(|viewport| OpenView {
        page: modes.page(),
        viewport,
    }));
    Ok(())
}

/// Serves a loaded tile for a path of the form `{unixMilliseconds}/{z}/{x}/{y}`.
///
/// The status is 400 for an invalid path and 404 for a tile that is not loaded.
pub fn satellite_resource_response<R: tauri::Runtime>(
    app: &AppHandle<R>,
    path: &str,
) -> Response<Vec<u8>> {
    let service = app.state::<Arc<SatelliteService>>();
    let response = match image_tile(path) {
        Some(tile) => match service.images().get(tile) {
            Some(image) => Response::builder()
                .header(header::CONTENT_TYPE, &image.media_type)
                .body(image.bytes.clone()),
            None => Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new()),
        },
        None => Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Vec::new()),
    };
    response.expect("the media type comes from a valid header")
}

fn image_tile(path: &str) -> Option<ImageTile> {
    let (time, coordinates) = path.split_once('/')?;
    let time = time.parse::<i64>().ok()? / 1000;
    let time = OffsetDateTime::from_unix_timestamp(time).ok()?;
    let [z, x, y] = tile_coordinates(coordinates)?;
    let tile = Tile { x, y };
    (z == ZOOM).then_some(ImageTile { time, tile })
}

#[cfg(test)]
mod tests;
