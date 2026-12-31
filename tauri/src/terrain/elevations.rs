use super::{Terrain, lock_reader};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;
use updraft_core::{
    LatLon, Navigation, NavigationTarget, Sample, Timestamp, Topic, WaypointCatalog, WaypointSource,
};
use updraft_terrain::TerrainReader;
use updraft_units::{Length, MslAltitude};

const RETRY_DELAY: Duration = Duration::from_secs(5);

/// Looks up the terrain elevations that the core needs.
///
/// The positions come from the topics that the core publishes. Each lookup blocks the thread
/// while it reads tiles that are not in the cache.
pub struct ElevationLookups {
    reader: Arc<Mutex<TerrainReader>>,
    /// Counts the changes of the files in the reader of an overlay.
    changes: Arc<AtomicU64>,
    /// The generation of the terrain. It changes when the reader gets other files.
    generation: watch::Receiver<u64>,
    ownship: Positions,
    navigation: Positions,
    pins: Positions,
    task_points: Positions,
    /// The time of the next lookup for a recorded sample after a read error.
    samples_due: Duration,
}

/// The positions that one topic needs the elevations of.
#[derive(Default)]
struct Positions {
    positions: Vec<(ElevationTarget, LatLon)>,
    /// The time of the next lookup since the shell started, or `None` without a waiting lookup.
    due: Option<Duration>,
}

/// The use of a terrain elevation in the core.
#[derive(Clone, Copy, PartialEq)]
pub enum ElevationTarget {
    Ownship,
    Navigation,
    /// The pinned target with this ID.
    Pin(u32),
    /// The point of the task with this ID.
    TaskPoint(u32),
    /// The place to which task navigation goes.
    TaskTarget,
}

/// Updates the terrain elevations of the installed waypoints.
///
/// Unlike [`ElevationLookups`], it changes the catalog in the shell. All modes then get the same
/// catalog, so the IDs of their waypoints stay equal.
#[derive(Clone)]
pub struct WaypointElevations {
    reader: Arc<Mutex<TerrainReader>>,
    generation: watch::Receiver<u64>,
}

/// The result of one lookup.
pub struct Elevation {
    pub target: ElevationTarget,
    pub position: LatLon,
    /// The elevation above MSL, or `None` without terrain at the position or after a read error.
    pub meters: Option<f64>,
}

impl Terrain {
    /// Creates lookups that follow each later change of the terrain files.
    ///
    /// The lookups do not lock [`Terrain`].
    pub fn elevation_lookups(&self) -> ElevationLookups {
        ElevationLookups::new(
            self.reader.clone(),
            Arc::default(),
            self.changes.subscribe(),
        )
    }

    /// Creates updates with a reader of their own.
    ///
    /// The driver therefore does not wait during an update of many waypoints.
    pub fn waypoint_elevations(&mut self) -> WaypointElevations {
        let (reader, _) = self.open_separate_reader();
        WaypointElevations {
            reader,
            generation: self.changes.subscribe(),
        }
    }

    /// Creates lookups for an overlay, with a reader of its own.
    ///
    /// Normal mode and the overlay therefore do not wait for each other.
    pub fn overlay_elevation_lookups(&mut self) -> ElevationLookups {
        let (reader, changes) = self.open_separate_reader();
        ElevationLookups::new(reader, changes, self.changes.subscribe())
    }

    /// Opens a reader that gets each later change of the files, and the number of these changes.
    fn open_separate_reader(&mut self) -> (Arc<Mutex<TerrainReader>>, Arc<AtomicU64>) {
        let reader = Arc::new(Mutex::new(self.open_separate_files()));
        let changes = Arc::<AtomicU64>::default();
        self.separate_readers
            .push((Arc::downgrade(&reader), changes.clone()));
        (reader, changes)
    }
}

impl ElevationLookups {
    fn new(
        reader: Arc<Mutex<TerrainReader>>,
        changes: Arc<AtomicU64>,
        generation: watch::Receiver<u64>,
    ) -> Self {
        Self {
            reader,
            changes,
            generation,
            ownship: Positions::default(),
            navigation: Positions::default(),
            pins: Positions::default(),
            task_points: Positions::default(),
            samples_due: Duration::ZERO,
        }
    }

    /// Returns how often the files of an overlay have changed.
    ///
    /// All lookups between two calls with the same result used the same files. The
    /// [generation](Terrain) changes later than the files, so it cannot show this.
    pub fn file_changes(&self) -> u64 {
        let _reader = lock_reader(&self.reader);
        self.changes.load(Ordering::Relaxed)
    }

    /// Forgets all positions, for a core that starts again.
    pub fn restart(&mut self) {
        for positions in [
            &mut self.ownship,
            &mut self.navigation,
            &mut self.pins,
            &mut self.task_points,
        ] {
            *positions = Positions::default();
        }
        self.samples_due = Duration::ZERO;
    }

    /// Returns a function that looks up the elevation at any position with the same reader.
    pub fn sampler(&self) -> impl Fn(updraft_geo::LatLon) -> Option<f64> + Send + 'static {
        let reader = self.reader.clone();
        move |position| {
            let elevation = lock_reader(&reader).elevation(position);
            elevation.unwrap_or_else(|error| {
                tracing::warn!(%error, "Could not sample the terrain elevation");
                None
            })
        }
    }

    /// Waits for a terrain change that the next [`look_up()`](Self::look_up) must handle.
    ///
    /// Never completes after the app has dropped its terrain, because no change can follow.
    pub async fn changed(&mut self) {
        if self.generation.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
        // The lookup must still see the change.
        self.generation.mark_changed();
    }

    /// Takes the positions from a topic of the core.
    pub fn observe(&mut self, topic: &Topic) {
        match topic {
            Topic::Instruments(instruments) => {
                let position = instruments.gps.map(|gps| gps.position);
                self.ownship
                    .replace(position.map(|position| (ElevationTarget::Ownship, position)));
            }
            Topic::Navigation(navigation) => {
                let navigation = navigation.as_ref();
                self.navigation.replace(navigation.and_then(|navigation| {
                    terrain_position(navigation, ElevationTarget::Navigation)
                }));
            }
            Topic::PinnedTargets(pins) => {
                self.pins.replace(pins.iter().filter_map(|pin| {
                    terrain_position(&pin.navigation, ElevationTarget::Pin(pin.id))
                }))
            }
            Topic::Task(task) => {
                let points = task.route.points.iter();
                let points = points.filter(|point| point.needs_elevation());
                self.task_points.replace(points.filter_map(|point| {
                    let position = point.target.position()?;
                    Some((ElevationTarget::TaskPoint(point.id), position))
                }));
            }
            _ => {}
        }
    }

    /// Looks up the elevation in meters above MSL at the position of a recorded sample.
    ///
    /// Returns `None` without terrain at the position. After a read error, it also returns `None`
    /// for all samples of the next 5 seconds, so a broken file does not cause a read and a warning
    /// for each sample.
    pub fn at_sample(&mut self, sample: &Sample, now: Timestamp) -> Option<f64> {
        let now = now.since_start();
        if now < self.samples_due {
            return None;
        }
        let elevation = lock_reader(&self.reader).elevation(sample.position);
        elevation.unwrap_or_else(|error| {
            tracing::warn!(%error, "Could not sample the terrain elevation at a recorded position");
            self.samples_due = now + RETRY_DELAY;
            None
        })
    }

    /// Looks up the elevations at new positions, and at all positions after a terrain change.
    ///
    /// Also repeats failed lookups after 5 seconds. Until then, new positions for the same topic
    /// wait too, so a broken file does not cause a read and a warning for each fix.
    pub fn look_up(&mut self, now: Timestamp) -> Vec<Elevation> {
        let now = now.since_start();
        // An error means that the app has dropped its terrain, so no change can follow.
        let terrain_changed = self.generation.has_changed().unwrap_or(false);
        if terrain_changed {
            self.generation.mark_unchanged();
        }
        let mut elevations = Vec::new();
        for waiting in [
            &mut self.ownship,
            &mut self.navigation,
            &mut self.pins,
            &mut self.task_points,
        ] {
            if !terrain_changed && waiting.due.is_none_or(|due| due > now) {
                continue;
            }
            waiting.due = None;
            for &(target, position) in &waiting.positions {
                let LatLon {
                    latitude_degrees,
                    longitude_degrees,
                } = position;
                let geo = updraft_geo::LatLon::from_degrees(latitude_degrees, longitude_degrees);
                let meters = lock_reader(&self.reader)
                    .elevation(geo)
                    .unwrap_or_else(|error| {
                        tracing::warn!(%error, "Could not sample terrain elevation");
                        waiting.due = Some(now + RETRY_DELAY);
                        None
                    });
                elevations.push(Elevation {
                    target,
                    position,
                    meters,
                });
            }
        }
        elevations
    }
}

impl WaypointElevations {
    /// Waits for a change of the terrain files. Returns `false` when no change can follow, because
    /// the app has dropped its terrain.
    pub async fn changed(&mut self) -> bool {
        self.generation.changed().await.is_ok()
    }

    /// Updates all waypoints whose elevation may be unknown. Returns whether a waypoint changed.
    ///
    /// This blocks the thread while it reads tiles that are not in the cache. After a read error, a
    /// waypoint has no terrain elevation until the next update.
    pub fn update(&self, catalog: &mut WaypointCatalog) -> bool {
        let mut first_error = None;
        let mut terrain = |position| {
            let elevation = lock_reader(&self.reader).elevation(position);
            let meters = elevation.unwrap_or_else(|error| {
                first_error.get_or_insert(error);
                None
            });
            meters.map(|meters| MslAltitude::new(Length::from_meters(meters)))
        };
        let mut changed = false;
        for source in catalog.sources.values_mut() {
            if let WaypointSource::Active(dataset) = source {
                changed |= dataset.update_terrain(&mut terrain);
            }
        }
        if let Some(error) = first_error {
            tracing::warn!(%error, "Could not sample the terrain elevation of some waypoints");
        }
        changed
    }
}

impl Positions {
    fn replace(&mut self, positions: impl IntoIterator<Item = (ElevationTarget, LatLon)>) {
        let positions: Vec<_> = positions.into_iter().collect();
        if self.positions != positions {
            self.positions = positions;
            self.due.get_or_insert(Duration::ZERO);
        }
    }
}

/// Returns the position of a target that needs a terrain elevation, with the use of this elevation. This is `target`, or
/// [`ElevationTarget::TaskTarget`] for task navigation.
fn terrain_position(
    navigation: &Navigation,
    target: ElevationTarget,
) -> Option<(ElevationTarget, LatLon)> {
    let target = match &navigation.target {
        NavigationTarget::Task => ElevationTarget::TaskTarget,
        other => other.uses_terrain().then_some(target)?,
    };
    Some((target, navigation.position?))
}
