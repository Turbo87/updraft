//! Loads the images of the weather view, also while the view is closed.

mod eumetview;
mod images;
mod opera;
mod source;
mod storage;
mod tiles;

use crate::connectivity::NetworkState;
use crate::driver::DriverHandle;
use crate::enroute::subscriptions::StatusChannels;
use crate::modes::Modes;
use crate::page::Page;
use anyhow::Result;
use eumetview::Eumetview;
use images::{ImageTile, LayerImages, TileImage, WantedTiles, past_times};
use opera::Opera;
use serde::{Deserialize, Serialize};
use source::{Source, is_timeout, is_unreachable};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tauri::http::{Response, StatusCode, header};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};
use tiles::Tile;
use time::OffsetDateTime;
use time::error::ComponentRange;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::Instant;
use updraft_core::{LatLon, Topic};
use updraft_geo::BoundingBox;

/// EUMETView limits the request rate, and its exact limit is not known. Each layer has its own
/// requests.
const MAX_PARALLEL_REQUESTS: usize = 4;
/// The pause of all requests after the server was not reachable.
const UNREACHABLE_PAUSE: Duration = Duration::from_secs(10);
/// The time before the app repeats a request that the server did not answer correctly.
const REFUSED_PAUSE: Duration = Duration::from_secs(60);

/// A layer of the weather view.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Layer {
    /// The clouds in natural colours, or in infrared at night, from EUMETView.
    Satellite,
    /// The rain radar from OPERA.
    Rain,
}

/// The images of a layer that the weather view can show.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerStatus {
    /// The image that the view shows without a selection, or `None` until the first tile has
    /// loaded.
    image: Option<ShownImage>,
    /// The images before `image` that the pilot can select, the oldest one first.
    ///
    /// The list has an entry for each time, also without a loaded tile.
    past_images: Vec<PastImage>,
    /// The reason why no newer tiles load, or `None` without a known problem.
    problem: Option<LayerProblem>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ShownImage {
    /// The UTC in Unix milliseconds.
    unix_milliseconds: i64,
    /// The loaded tiles.
    tiles: Vec<ShownTile>,
}

/// A loaded satellite tile, which the frontend requests by its [`Tile`] coordinates, or a loaded block
/// of the rain radar file.
#[derive(Clone, Debug, PartialEq, Serialize)]
struct ShownTile {
    zoom: u32,
    x: u32,
    y: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PastImage {
    #[serde(flatten)]
    image: ShownImage,
    /// Why the visible map has gaps, or `None` without a reason to tell the pilot.
    ///
    /// Only the selected image has a reason.
    gaps: Option<Gaps>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Gaps {
    /// The app loads the missing tiles.
    Loading,
    /// The server does not deliver the visible tiles, and the map shows no tile of this image.
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum LayerProblem {
    /// There is no network, or the server is not reachable.
    Offline,
    /// The server does not deliver the images.
    Unavailable,
    /// The visible map is outside the area of the source.
    NoCoverage,
}

/// The visible part of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisibleMap {
    bounds: BoundingBox,
    zoom: f64,
}

/// The weather view while it is open.
struct OpenView {
    page: Page,
    map: VisibleMap,
    /// The time of the past image that the pilot selected, or `None` for the newest image.
    selected: Option<OffsetDateTime>,
}

/// The loaded images of a layer and the inputs that select the tiles.
pub struct LayerService {
    source: Source,
    view: watch::Sender<Option<OpenView>>,
    images: Mutex<LayerImages>,
    status: watch::Sender<LayerStatus>,
}

impl LayerService {
    /// # Errors
    ///
    /// Returns an error when the HTTP client cannot start.
    pub fn new(layer: Layer) -> Result<Self> {
        let source = match layer {
            Layer::Satellite => Source::Eumetview(Eumetview::new()?),
            Layer::Rain => Source::Opera(Opera::new()?),
        };
        Ok(Self::with_source(source))
    }

    fn with_source(source: Source) -> Self {
        Self {
            source,
            view: watch::Sender::new(None),
            images: Mutex::default(),
            status: watch::Sender::default(),
        }
    }

    /// Starts the worker that loads the images.
    ///
    /// While the weather view is closed, the worker loads images only if the setting
    /// [`Settings::weather_background_loading`](updraft_core::Settings) is on.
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

    fn images(&self) -> MutexGuard<'_, LayerImages> {
        self.images.lock().expect("no code panics with this lock")
    }

    /// Returns a Web Mercator map tile, or `None` if it is not loaded.
    async fn map_tile(self: Arc<Self>, ImageTile { time, tile }: ImageTile) -> Option<TileImage> {
        if let Source::Eumetview(_) = self.source {
            return self.images().get(ImageTile { time, tile }).cloned();
        }
        let render = move || {
            Opera::render(tile, |tile| {
                let images = self.images();
                Some(images.get(ImageTile { time, tile })?.bytes.clone())
            })
        };
        let rendered = tauri::async_runtime::spawn_blocking(render).await;
        rendered
            .expect("the rendering does not panic")
            .unwrap_or_else(|error| {
                tracing::warn!(?error, ?tile, "Could not render the rain");
                None
            })
    }

    /// Returns the visible map, or `None` while the weather view is closed.
    fn visible_map(&self) -> Option<VisibleMap> {
        let view = self.view.borrow();
        let view = view.as_ref().filter(|view| view.page.is_current())?;
        Some(view.map)
    }

    /// Returns the time of the selected past image, or `None` when the view shows the newest image.
    ///
    /// After the selected image has left the range of the past images, this is the oldest one.
    fn selected(&self, now: OffsetDateTime) -> Option<OffsetDateTime> {
        let selected = self.view.borrow().as_ref()?.selected?;
        let newest = self.images().shown()?;
        past_times(newest, now).rfind(|time| *time >= selected)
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
    service: Arc<LayerService>,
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
    /// The time of the last answer with the time of the newest image.
    last_check: Option<Instant>,
    paused_until: Instant,
    problem: Option<LayerProblem>,
}

impl Loader {
    fn new(
        service: Arc<LayerService>,
        driver: &DriverHandle,
        network: watch::Receiver<NetworkState>,
        database: PathBuf,
    ) -> Self {
        let (ownship_sender, ownship) = watch::channel(None);
        let (background_sender, background_loading) = watch::channel(false);
        driver.subscribe(Box::new(move |topic| {
            match topic {
                Topic::Settings(settings) => {
                    background_sender.send_replace(settings.weather_background_loading);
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
            last_check: None,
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
                        tracing::error!(%error, "Weather image request stopped");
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
        let source = &self.service.source;
        let visible = self.service.visible_map();
        let visible = visible.map(|map| source.visible_tiles(map));
        if visible.is_none() && !*self.background_loading.borrow() {
            return None;
        }
        let visible = visible.unwrap_or_default();
        let ownship = self.ownship.borrow();
        let ownship = ownship.map(|ownship| source.tiles_around(ownship));
        let ownship = ownship.unwrap_or_default();
        let wanted = WantedTiles { ownship, visible };
        (!wanted.ownship.is_empty() || !wanted.visible.is_empty()).then_some(wanted)
    }

    fn start_requests(&mut self, wanted: &WantedTiles) {
        let now = Instant::now();
        self.refused.retain(|_, retry| *retry > now);
        if now < self.paused_until {
            return;
        }
        if self.next_check().is_none_or(|next_check| now >= next_check) {
            self.start(Request::NewestTime);
        }
        for tile in self.missing_tiles(wanted) {
            if self.running.len() >= MAX_PARALLEL_REQUESTS {
                break;
            }
            self.start(Request::Tile(tile));
        }
    }

    /// Returns the tiles that the app can request, in the order of their priority.
    fn missing_tiles(&self, wanted: &WantedTiles) -> Vec<ImageTile> {
        let is_refused = |time| {
            let mut refused = self.refused.keys();
            refused.any(|request| matches!(request, Request::Tile(tile) if tile.time == time))
        };
        let now = OffsetDateTime::now_utc();
        let selected = self.service.selected(now);
        let images = self.service.images();
        // The pilot waits for the selected image.
        let selected = selected.map(|time| images.missing_at(time, &wanted.visible));
        let mut tiles: Vec<_> = selected.into_iter().flatten().collect();
        let Some(newest) = self.newest else {
            return tiles;
        };
        let shown = images.shown();
        let mut missing = images.missing(newest, wanted);
        // The image before the newest one is only a replacement for an image that the server does
        // not deliver.
        let newest_refused = is_refused(newest);
        missing.retain(|tile| tile.time == newest || Some(tile.time) == shown || newest_refused);
        tiles.extend(missing);
        if *self.background_loading.borrow() {
            let mut past = images.missing_past(newest, &wanted.ownship, now);
            // The server has gaps, so one refused tile delays the complete image.
            past.retain(|tile| !is_refused(tile.time));
            tiles.extend(past);
        }
        tiles
    }

    /// Starts a request, unless it already runs or waits for its repetition.
    fn start(&mut self, request: Request) {
        if self.refused.contains_key(&request) || !self.pending.insert(request) {
            return;
        }
        let source = self.service.source.clone();
        let view_open = self.service.visible_map().is_some();
        self.running.spawn(async move {
            let result = match request {
                Request::NewestTime => source.newest_time(view_open).await.map(Answer::NewestTime),
                Request::Tile(tile) => {
                    let image = source.tile(tile).await;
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
                self.last_check = Some(now);
                // The server can report an older time than before, also before the last restart.
                let stored = self.service.images().newest();
                self.newest = self.newest.max(stored).max(Some(time));
                if self.problem == Some(LayerProblem::Offline) {
                    self.problem = None;
                }
            }
            Ok(Answer::Tile(tile, image)) => {
                self.service.images().insert(tile, image);
                // An older image does not show that the server delivers the newest one.
                if Some(tile.time) == self.newest || self.problem == Some(LayerProblem::Offline) {
                    self.problem = None;
                }
            }
            Err(error) => {
                let past = matches!(request, Request::Tile(tile) if Some(tile.time) < self.newest);
                // EUMETView can need more than a minute for a tile of a past image, while it answers
                // the other requests immediately.
                let slow = past && is_timeout(&error);
                let problem = if is_unreachable(&error) && !slow {
                    self.paused_until = now + UNREACHABLE_PAUSE;
                    LayerProblem::Offline
                } else {
                    self.refused.insert(request, now + REFUSED_PAUSE);
                    if past {
                        tracing::debug!(?error, ?request, "Could not load older weather image");
                        return;
                    }
                    LayerProblem::Unavailable
                };
                // Mobile coverage drops often in flight, so only the first failure is a warning.
                if self.problem == Some(problem) {
                    tracing::debug!(?error, ?request, "Could not load weather image again");
                } else {
                    tracing::warn!(?error, ?request, "Could not load weather image");
                }
                self.problem = Some(problem);
            }
        }
    }

    fn publish(&self, wanted: WantedTiles, online: bool) {
        let now = OffsetDateTime::now_utc();
        self.service.images().update(self.newest, &wanted, now);
        let selected = self.service.selected(now);
        let images = self.service.images();
        let shown_image = |time: OffsetDateTime| ShownImage {
            unix_milliseconds: time.unix_timestamp() * 1000,
            tiles: images
                .tiles(time)
                .map(|tile| ShownTile {
                    zoom: tile.zoom,
                    x: tile.x,
                    y: tile.y,
                })
                .collect(),
        };
        let image = images.shown().map(shown_image);
        let newest = images.shown().into_iter();
        let past = newest.flat_map(|newest| past_times(newest, now).rev());
        let past = past.map(|time| PastImage {
            image: shown_image(time),
            gaps: if selected == Some(time) {
                self.gaps(&images, time, &wanted.visible)
            } else {
                None
            },
        });
        let past_images = past.collect();
        drop(images);
        let covers = |map| !self.service.source.visible_tiles(map).is_empty();
        let problem = match self.service.visible_map().is_none_or(covers) {
            false => Some(LayerProblem::NoCoverage),
            true if !online => Some(LayerProblem::Offline),
            true => self.problem,
        };
        let status = LayerStatus {
            image,
            past_images,
            problem,
        };
        self.service.status.send_if_modified(|current| {
            let changed = *current != status;
            *current = status;
            changed
        });
    }

    /// Returns why `visible` tiles of the image of this time are missing.
    fn gaps(&self, images: &LayerImages, time: OffsetDateTime, visible: &[Tile]) -> Option<Gaps> {
        let missing = images.missing_at(time, visible);
        let missing: Vec<_> = missing.map(Request::Tile).collect();
        if missing.iter().any(|tile| !self.refused.contains_key(tile)) {
            return Some(Gaps::Loading);
        }
        // The map also shows the tiles of other zoom levels.
        let mut loaded = images.tiles(time);
        let shows_tile = loaded.any(|tile| visible.iter().any(|visible| tile.overlaps(*visible)));
        (!visible.is_empty() && !shows_tile).then_some(Gaps::Unavailable)
    }

    /// Returns when the next request can start without another event.
    fn next_wake(&self) -> Instant {
        let now = Instant::now();
        let times = self.refused.values().copied();
        let times = times.chain(self.next_check()).chain([self.paused_until]);
        let next = times.filter(|time| *time > now).min();
        next.unwrap_or_else(|| now + self.check_interval())
    }

    /// Returns when the next request for the time of the newest image is due, or `None` before the
    /// first answer.
    fn next_check(&self) -> Option<Instant> {
        Some(self.last_check? + self.check_interval())
    }

    fn check_interval(&self) -> Duration {
        let view_open = self.service.visible_map().is_some();
        self.service.source.check_interval(view_open)
    }
}

/// Starts and manages the services of all layers.
///
/// # Errors
///
/// Returns an error when an HTTP client cannot start.
pub fn set_up<R: tauri::Runtime>(
    app: &tauri::App<R>,
    data_directory: &Path,
    driver: &DriverHandle,
    network: &watch::Receiver<NetworkState>,
) -> Result<()> {
    let satellite = Arc::new(LayerService::new(Layer::Satellite)?);
    let rain = Arc::new(LayerService::new(Layer::Rain)?);
    app.manage(WeatherLayers::new(satellite.clone(), rain.clone()));
    for (layer, file) in [(satellite, "satellite.sqlite"), (rain, "rain.sqlite")] {
        layer.start(driver, network.clone(), data_directory.join(file));
    }
    Ok(())
}

/// The services and the status channels of all layers.
pub struct WeatherLayers {
    satellite: ManagedLayer,
    rain: ManagedLayer,
}

struct ManagedLayer {
    service: Arc<LayerService>,
    subscriptions: StatusChannels<LayerStatus>,
}

impl WeatherLayers {
    pub fn new(satellite: Arc<LayerService>, rain: Arc<LayerService>) -> Self {
        Self {
            satellite: ManagedLayer::new(satellite),
            rain: ManagedLayer::new(rain),
        }
    }

    fn get(&self, layer: Layer) -> &ManagedLayer {
        match layer {
            Layer::Satellite => &self.satellite,
            Layer::Rain => &self.rain,
        }
    }
}

impl ManagedLayer {
    fn new(service: Arc<LayerService>) -> Self {
        let subscriptions = StatusChannels::new(service.status.subscribe());
        Self {
            service,
            subscriptions,
        }
    }
}

#[tauri::command(async)]
pub fn subscribe_weather_layer(
    layer: Layer,
    channel: Channel<LayerStatus>,
    layers: tauri::State<'_, WeatherLayers>,
) -> Result<(), &'static str> {
    let subscriptions = &layers.get(layer).subscriptions;
    subscriptions
        .subscribe(channel)
        .map_err(|_| "Could not subscribe to the weather layer")
}

#[tauri::command(async)]
pub fn unsubscribe_weather_layer(
    layer: Layer,
    channel_id: u32,
    layers: tauri::State<'_, WeatherLayers>,
) {
    layers.get(layer).subscriptions.unsubscribe(channel_id);
}

/// The visible part of the map as the frontend sends it.
#[derive(Deserialize)]
pub struct WeatherViewport {
    /// The west, south, east, and north edge, as for [`viewport()`](crate::viewport::viewport).
    bounds: [f64; 4],
    zoom: f64,
}

/// Sets the visible part of a layer in the weather view, or `None` when the view closes.
///
/// The app loads the images for this part of the map while the view is open. A view also closes when
/// its page ends, because Android can destroy a page without notice.
///
/// # Errors
///
/// Returns an error if the bounds of `viewport` are not valid.
#[tauri::command]
pub fn set_weather_viewport(
    layer: Layer,
    viewport: Option<WeatherViewport>,
    layers: tauri::State<'_, WeatherLayers>,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<(), &'static str> {
    let map = viewport.map(|WeatherViewport { bounds, zoom }| {
        let bounds = crate::viewport::viewport(bounds)?;
        Ok::<_, &'static str>(VisibleMap { bounds, zoom })
    });
    let map = map.transpose()?;
    let page = modes.page();
    layers.get(layer).service.view.send_modify(|view| {
        let previous = view.take().filter(|view| view.page.is_current());
        let selected = previous.and_then(|view| view.selected);
        *view = map.map(|map| OpenView {
            page,
            map,
            selected,
        });
    });
    Ok(())
}

/// Selects the past image of a layer that the weather view shows, or `None` for the newest image.
///
/// The app loads the missing tiles of the selected image. The selection ends when the view closes,
/// and has no effect while the view is closed.
///
/// # Errors
///
/// Returns an error if `unix_milliseconds` is not a valid time.
#[tauri::command]
pub fn select_weather_image(
    layer: Layer,
    unix_milliseconds: Option<i64>,
    layers: tauri::State<'_, WeatherLayers>,
) -> Result<(), &'static str> {
    let selected = unix_milliseconds.map(image_time).transpose();
    let selected = selected.map_err(|_| "Invalid time of the weather image")?;
    layers.get(layer).service.view.send_modify(|view| {
        if let Some(view) = view {
            view.selected = selected;
        }
    });
    Ok(())
}

/// Serves a Web Mercator map tile of `layer` for a path of the form
/// `{unixMilliseconds}/{zoom}/{x}/{y}`.
///
/// The status is 400 for an invalid path and 404 for a tile that is not loaded. A tile with rain can
/// have gaps until all of its blocks are loaded.
pub async fn weather_resource_response<R: tauri::Runtime>(
    app: AppHandle<R>,
    layer: Layer,
    path: String,
) -> Response<Vec<u8>> {
    let service = app.state::<WeatherLayers>().get(layer).service.clone();
    let response = match image_tile(&path) {
        Some(tile) => match service.map_tile(tile).await {
            Some(TileImage { media_type, bytes }) => Response::builder()
                .header(header::CONTENT_TYPE, media_type)
                .body(bytes),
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
    let mut parts = path.split('/');
    let time = image_time(parts.next()?.parse().ok()?).ok()?;
    let zoom = parts.next()?.parse().ok()?;
    let x = parts.next()?.parse().ok()?;
    let y = parts.next()?.parse().ok()?;
    let tile = Tile { zoom, x, y };
    parts.next().is_none().then_some(ImageTile { time, tile })
}

fn image_time(unix_milliseconds: i64) -> Result<OffsetDateTime, ComponentRange> {
    OffsetDateTime::from_unix_timestamp(unix_milliseconds / 1000)
}

#[cfg(test)]
mod tests;
