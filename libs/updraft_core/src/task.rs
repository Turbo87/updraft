use crate::climb::Velocity;
use crate::navigation_cache::NavigationCache;
use crate::position_jump::{AcceptedFix, HeldBackFixes};
use crate::{
    NavigationTarget, Sample, TaskPointElevation, TaskTargetElevation, TimeReserve, UtcInstant,
};
use updraft_geo::LatLon;
mod action;
mod manual_target;
mod name;
mod placed_zone;
mod progress;
mod route_ahead;
mod rules;
mod scored_places;
mod time_plan;
mod values;
mod zone;
pub use action::{TaskAction, TaskSelection};
pub use manual_target::ManualTarget;
pub use name::TaskName;
use progress::{Course, DetectedStart, PositionReport, Progress};
pub use route_ahead::RouteAhead;
pub use rules::{HeightLimit, MinimumMinutes, RuleSet, SpeedLimit, TaskRules};
use scored_places::{CoveredDistance, ScoredRoute};
use serde::{Deserialize, Serialize};
use std::cell::{Cell, OnceCell, RefCell, RefMut};
use std::collections::BTreeMap;
use std::time::Duration;
use time_plan::{PlanInputs, PlanMoment, Prediction, TimePlan};
use updraft_polar::GlidePolar;
use updraft_units::{Angle, Length, MslAltitude, Speed};
pub use values::{PredictedFinish, RemainingDistance, TargetPreview, TaskTiming, TaskValues};
pub use zone::{RuleSetZones, Zone, ZoneStyle};

/// The time after the start in which a speed above V<sub>NE</sub> is not shown.
///
/// Later, such a speed can be real, for example in high wave with a tailwind, because V<sub>NE</sub> is an
/// indicated speed.
const SPEED_LIMIT_SECONDS: u32 = 5 * 60;

/// A predicted finish that is this far away is not shown, because its time of day would hide the day.
const LONGEST_PREDICTION: Duration = Duration::from_secs(24 * 60 * 60);

/// The period of [`TaskTiming::last_hour_speed_meters_per_second`].
const HOUR: Duration = Duration::from_secs(60 * 60);

/// The permanent ID of a [`Task`]. The shell creates it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TaskId(pub uuid::Uuid);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskPoint {
    pub id: u32,
    /// A waypoint, or a map position for a free point.
    pub target: NavigationTarget,
    /// The terrain elevation of a free point in meters above MSL.
    ///
    /// `None` until the shell finds terrain data for the position. After this, the value does not
    /// change. A waypoint has its own elevation and does not use this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub elevation_meters: Option<f64>,
    /// The zone that belongs only to this point, or `None` for the zone of the rule set. It is a line
    /// only at the start and at the finish.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub zone: Option<Zone>,
}

impl TaskPoint {
    /// Creates a point without a terrain elevation and without a zone of its own.
    pub fn new(id: u32, target: NavigationTarget) -> Self {
        Self {
            id,
            target,
            elevation_meters: None,
            zone: None,
        }
    }

    /// Returns all values except the zone, which the declaration in the IGC file does not have.
    fn place(&self) -> (u32, &NavigationTarget, Option<f64>) {
        (self.id, &self.target, self.elevation_meters)
    }

    fn has_line(&self) -> bool {
        self.zone.is_some_and(|zone| zone.line)
    }

    fn is_free(&self) -> bool {
        matches!(self.target, NavigationTarget::MapPosition { .. })
    }

    /// Returns whether the arrival height at this point needs a terrain elevation from the shell.
    ///
    /// This applies to a free point without an elevation, and to each waypoint that
    /// [uses the terrain](NavigationTarget::uses_terrain).
    pub fn needs_elevation(&self) -> bool {
        self.target.uses_terrain() && !(self.is_free() && self.elevation_meters.is_some())
    }
}

/// A task as the pilot planned it, with the actions of the pilot in flight. The task file stores only
/// the fields of this type.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: TaskId,
    /// `None` when the pilot gave no name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub name: Option<TaskName>,
    #[serde(default)]
    pub points: Vec<TaskPoint>,
    #[serde(default)]
    pub rules: TaskRules,
    /// A number that is higher than the ID of each point that the task has or had.
    #[serde(default)]
    pub next_id: u32,
    /// The UTC of the device clock at the last edit of the points, the zones, or the rules, in Unix
    /// milliseconds. A new name does not count. A copy starts with its own time. `None` when it is not
    /// known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional, type = "number"))]
    pub edited_at: Option<UtcInstant>,
    /// The time of the declaration in the IGC file: the UTC of the device clock when the pilot last
    /// changed the points or opened the task, in Unix milliseconds. An edit of only the zones or the
    /// rules does not count, because the declaration has neither.
    ///
    /// `None` when it is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional, type = "number"))]
    pub declared_at: Option<UtcInstant>,
    /// The actions of the pilot in the present flight recording, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<TaskAction>,
    /// The targets that the pilot moved, with at most one for each point.
    ///
    /// A target has no effect while its point is no area of an AAT, and while it is outside of the area. It stays in
    /// the list then, and also after the removal of its point, so that the undo of an edit brings it back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub manual_targets: Vec<ManualTarget>,
}

impl Task {
    /// Returns the task without the points that [`Self::push()`] rejects, and without the targets that have an
    /// invalid position. A turnpoint with a line gets the zone of the rule set.
    fn without_invalid_values(self) -> Self {
        let mut valid = Self {
            points: Vec::with_capacity(self.points.len()),
            ..self
        };
        for point in self.points {
            let id = point.id;
            if let Err(error) = valid.push(point) {
                tracing::warn!(id, error, "Ignored an invalid task point");
            }
        }
        // An invalid point must not count for the role of the others.
        for point in valid.turnpoints_mut() {
            if point.has_line() {
                tracing::warn!(id = point.id, "Ignored a line at a turnpoint");
                point.zone = None;
            }
        }
        valid.manual_targets.retain(|target| {
            let result = target.validate();
            if let Err(error) = result {
                tracing::warn!(
                    id = target.id,
                    error,
                    "Ignored an invalid target of an area"
                );
            }
            result.is_ok()
        });
        valid
    }

    /// Returns the zone of each point: its own one, or that of the rule set for its role.
    fn point_zones(&self) -> impl Iterator<Item = Zone> {
        let zones = self.rules.rule_set.zones();
        let last = self.points.len().saturating_sub(1);
        self.points.iter().enumerate().map(move |(index, point)| {
            point.zone.unwrap_or(match index {
                0 => zones.start,
                _ if index == last => zones.finish,
                _ => zones.turnpoint,
            })
        })
    }

    /// Returns the points between the start and the finish.
    fn turnpoints_mut(&mut self) -> &mut [TaskPoint] {
        match &mut self.points[..] {
            [_, turnpoints @ .., _] => turnpoints,
            _ => &mut [],
        }
    }

    /// Adds `point` as the last point. [`Self::next_id`] becomes higher than its ID.
    ///
    /// # Errors
    ///
    /// Returns an error when the target is not a waypoint or a map position, when its position is not
    /// valid, when another point has the same ID, or when the ID is the highest possible one, which
    /// leaves no ID for the next point.
    fn push(&mut self, point: TaskPoint) -> Result<(), &'static str> {
        TaskState::validate_target(&point.target)?;
        let is_used = self.points.iter().any(|other| other.id == point.id);
        let after = point.id.checked_add(1).filter(|_| !is_used);
        self.next_id = self.next_id.max(after.ok_or("Invalid task point ID")?);
        self.points.push(point);
        Ok(())
    }
}

/// All tasks of the pilot.
#[derive(Clone, Debug, PartialEq)]
pub struct Tasks {
    /// The task that Updraft guides along. It can be empty.
    pub open: Task,
    /// The tasks that are not open, in any order.
    pub others: Vec<Task>,
    /// See [`PublishedTask::at_takeoff`].
    pub at_takeoff: Option<Task>,
}

/// A task that is not open. It has no progress and no navigation target.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct OtherTask {
    #[serde(flatten)]
    pub task: Task,
    /// See [`PublishedTask::zones`].
    pub zones: RuleSetZones,
}

impl From<&Task> for OtherTask {
    fn from(task: &Task) -> Self {
        Self {
            task: task.clone(),
            zones: task.rules.rule_set.zones(),
        }
    }
}

/// The reached points of a task.
///
/// Progress is derived from the route, the recorded fixes, and the actions of the pilot. Only the next
/// point can be reached, or the point after it when the next point is a reached area. While the start is
/// the next point, a start counts only when the pilot accepts it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskProgress {
    /// The time at which the glider reached each point, in route order. For the start, this is the time
    /// at which the task started. `None` for a point that is not reached.
    pub reached: Vec<Option<TaskTime>>,
}

/// The route of the task with its derived state.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedTask {
    #[serde(flatten)]
    pub route: Task,
    /// The ID of the point that task navigation guides to.
    pub target: Option<u32>,
    pub progress: TaskProgress,
    /// The zones of [`TaskRules::rule_set`] by the role of a point. [`TaskPoint::zone`] replaces them.
    ///
    /// They have no point IDs, because the task editor also shows points that the core does not know
    /// yet, for example during a drag.
    pub zones: RuleSetZones,
    /// The open task as it was at the takeoff, while the glider is in the air.
    ///
    /// `None` on the ground, and when the open task had no points at the takeoff. A takeoff counts as
    /// soon as it is provisional. When it disappears, this becomes `None` again.
    pub at_takeoff: Option<Box<OtherTask>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskTime {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unix_milliseconds: i64,
}

impl TaskTime {
    fn utc(self) -> UtcInstant {
        UtcInstant::from_unix_milliseconds(self.unix_milliseconds)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TaskCommand {
    /// Replaces all points and the rules of the task.
    ///
    /// A point with a new ID is a new point. The sender takes the ID from [`Task::next_id`] upwards.
    /// A point that moves or gets another target keeps its ID, so that a selection of it stays.
    Edit {
        points: Vec<TaskPoint>,
        rules: TaskRules,
    },
    /// Makes a point the next one, and the task the primary navigation target.
    Select { id: u32 },
    /// Makes a point the next one, as [`Self::Select`] does. Another primary navigation target stays.
    ///
    /// When the start is the next point, the first point after it only accepts the last start, as
    /// [`Self::AcceptStart`] does. If the glider already reached this point, a later one can thus be the next point.
    MakeNext { id: u32 },
    /// Makes the first point after the start the next one, from the time of the last start.
    AcceptStart,
    /// Hides the last start until the next one. A selection of another point still accepts it.
    IgnoreStart,
    /// Moves the target of an AAT area to a position, or makes it automatic again with `None`.
    ///
    /// For a position outside of the area, the target is at the nearest place in the area. The target stays there until
    /// the next command. This is no edit of the task, so [`Task::edited_at`], [`Task::declared_at`], and the progress
    /// stay the same.
    SetTarget {
        id: u32,
        position: Option<crate::LatLon>,
    },
}

/// The time for which the time plan uses the last altitude when the fixes after it have none.
const MAXIMUM_ALTITUDE_AGE: Duration = Duration::from_secs(5 * 60);

/// The values from outside of the task that change its [route ahead](TaskState::route_ahead()).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightConditions {
    /// The polar with the current water and bugs, or `None` when the aircraft has no polar.
    pub polar: Option<GlidePolar>,
    pub mac_cready: Speed,
    pub arrival_reserve: Length,
    pub time_reserve: TimeReserve,
    pub is_in_flight: bool,
}

/// All values that change the result of [`TaskState::route_ahead_of_aat()`], except the [course](Course).
#[derive(Debug, PartialEq)]
struct RouteAheadInputs {
    next: usize,
    reached: Vec<Option<TaskTime>>,
    fix_count: usize,
    minimum_time: Duration,
    arrival_altitude: Option<Length>,
    conditions: FlightConditions,
}

/// The values of a [`TaskState`] that [`TaskState::begin_target_preview()`] replaces.
#[derive(Debug)]
pub struct ReplacedTarget {
    /// The index of the area.
    index: usize,
    place: Option<LatLon>,
    terrain: Option<(u32, f64)>,
    route_ahead: RefCell<Option<(RouteAheadInputs, Option<RouteAhead>)>>,
    time_plan: OnceCell<Option<TimePlan>>,
}

#[derive(Debug, Default)]
pub struct TaskState {
    /// The open task.
    route: Task,
    /// The tasks that are not open. Each one has a point.
    others: Vec<Task>,
    /// The tasks that the pilot removed and can bring back, until the core stops.
    removed: Vec<Task>,
    /// See [`PublishedTask::at_takeoff`].
    at_takeoff: Option<Task>,
    held_back: HeldBackFixes<PositionReport>,
    /// The recorded fixes of the current recording with an accepted position.
    fixes: Vec<AcceptedFix<PositionReport>>,
    /// The UTC of the last recorded fix, which can still be held back.
    last_fix: Option<UtcInstant>,
    /// The values of [`Self::route`].
    course: Course,
    progress: Progress,
    /// The UTC of the last accepted fix when the pilot ignored a start. This hides each start up to this time,
    /// because an edit can change the time of the ignored one. The task file does not have it.
    ignored_until: Option<UtcInstant>,
    /// The terrain at the waypoints that need it, by the ID of the point.
    ///
    /// An entry can be from an earlier place of the point or from an earlier open task, so it has the
    /// position. The shell looks up only new positions, so an entry must stay when the next task has
    /// the same point.
    ///
    /// The values follow the terrain files, so they are not a part of the route, which the shell
    /// stores.
    waypoint_terrain: BTreeMap<u32, (crate::LatLon, f64)>,
    /// The last terrain elevation at the [moved target](Self::moved_target()), with the ID of its point.
    target_terrain: Option<(u32, f64)>,
    /// The last result of [`Self::start_speed()`] with the UTC of its start.
    ///
    /// The core calculates [`TaskValues`] at each tick, and the geodesics between the fixes are slow. This matters
    /// most for a seek in a replay, which does all ticks of the flight at once.
    start_speed: Cell<Option<(UtcInstant, Speed)>>,
    /// The last [scored route](scored_places::scored_route()) with the reached points that it is for. The core also needs
    /// it at each tick, and the search goes through all fixes of the flight.
    scored_route: RefCell<Option<(TaskProgress, Option<ScoredRoute>)>>,
    /// The last result of [`Self::covered_distance()`]. The next one continues with it.
    covered_distance: RefCell<Option<CoveredDistance>>,
    /// The last result of [`Self::route_ahead_of_aat()`] with the inputs that it is for.
    route_ahead: RefCell<Option<(RouteAheadInputs, Option<RouteAhead>)>>,
    /// The time plan for [`Self::course`], from its first use. `None` when a point has no position.
    time_plan: OnceCell<Option<TimePlan>>,
}

impl TaskState {
    pub fn snapshot(&self) -> PublishedTask {
        PublishedTask {
            route: self.route.clone(),
            target: self.target().map(|point| point.id),
            progress: TaskProgress {
                reached: self.progress.reached().to_vec(),
            },
            zones: self.route.rules.rule_set.zones(),
            at_takeoff: self.at_takeoff.as_ref().map(|task| Box::new(task.into())),
        }
    }

    /// Returns whether [`Self::snapshot()`] would return a task equal to `published`.
    ///
    /// This compares without the clone of the route that a snapshot needs.
    pub fn is_published_as(&self, published: &PublishedTask) -> bool {
        let PublishedTask {
            route,
            target,
            progress,
            zones,
            at_takeoff,
        } = published;
        self.route == *route
            && self.target().map(|point| point.id) == *target
            && self.progress.reached() == progress.reached
            && *zones == self.route.rules.rule_set.zones()
            && self.at_takeoff.as_ref() == at_takeoff.as_ref().map(|it| &it.task)
    }

    pub fn route(&self) -> &Task {
        &self.route
    }

    pub fn tasks(&self) -> Tasks {
        Tasks {
            open: self.route.clone(),
            others: self.others.clone(),
            at_takeoff: self.at_takeoff.clone(),
        }
    }

    pub fn others(&self) -> Vec<OtherTask> {
        self.others.iter().map(Into::into).collect()
    }

    pub fn target(&self) -> Option<&TaskPoint> {
        self.route.points.get(self.progress.next()?)
    }

    /// Returns whether the next point comes after the start and the task has no finish yet.
    pub fn is_between_start_and_finish(&self) -> bool {
        self.progress.next().is_some_and(|next| next > 0) && self.finish().is_none()
    }

    /// Returns the time of the start that the pilot can accept.
    ///
    /// `None` when the pilot ignored this start, and when the glider can start again because it is back in
    /// front of the line or in the start zone.
    pub fn detected_start(&self) -> Option<TaskTime> {
        let start = self.progress.detected_start()?;
        let is_ignored = Some(start.utc()) <= self.ignored_until;
        (!start.is_undone && !is_ignored).then(|| start.time())
    }

    /// Returns the time of [`TaskValues::last_start`].
    pub fn last_start(&self) -> Option<TaskTime> {
        let detected = self.progress.detected_start().map(DetectedStart::time);
        detected.or_else(|| *self.progress.reached().first()?)
    }

    /// Returns [`TaskValues::distance_meters`].
    ///
    /// `route` is the [route ahead](Self::route_ahead()).
    pub fn distance(&self, route: Option<&RouteAhead>) -> Option<Length> {
        if self.route.rules.rule_set != RuleSet::Aat {
            return self.course.distance_to_finish(0);
        }
        if let Some(finish) = self.finish() {
            return Some(self.scored_route(finish)?.distance);
        }
        if self.progress.next()? > 0 {
            return None;
        }
        let legs = route?.later_legs.iter().copied();
        Some(self.course.length_of_legs(1, legs))
    }

    /// Returns [`TaskValues::route`].
    ///
    /// `route` is the [route ahead](Self::route_ahead()).
    pub fn route_in_flight(&self, route: Option<&RouteAhead>) -> Vec<LatLon> {
        let is_aat = self.route.rules.rule_set == RuleSet::Aat;
        let places = match self.finish().filter(|_| is_aat) {
            Some(finish) => self.scored_route(finish).map(|route| route.places),
            None => route.map(|route| route.places.clone()),
        };
        places.unwrap_or_default()
    }

    /// Returns [`TaskValues::manual_targets`]. Before the next point, the route goes through the scored places.
    pub fn manual_targets_ahead(&self) -> Vec<u32> {
        let points = self.route.points.iter().enumerate();
        let ahead = points.skip(self.progress.next().unwrap_or(usize::MAX));
        let manual = ahead.filter(|(index, _)| self.course.manual_target(*index).is_some());
        manual.map(|(_, point)| point.id).collect()
    }

    /// Returns the time of the finish that ended the present attempt. `None` when the pilot flies to another point
    /// again.
    fn finish(&self) -> Option<TaskTime> {
        let reached = self.progress.reached();
        let finish = (*reached.last()?)?;
        // A finish that the pilot selects stays the next point when it is already reached.
        let next = self.progress.next();
        next.is_none_or(|next| next + 1 == reached.len())
            .then_some(finish)
    }

    /// Returns the route of an AAT that ended at `finish`, see [`scored_places::scored_route()`].
    fn scored_route(&self, finish: TaskTime) -> Option<ScoredRoute> {
        let reached = self.progress.reached();
        if let Some((progress, route)) = &*self.scored_route.borrow()
            && progress.reached == reached
        {
            return route.clone();
        }
        let route = scored_places::scored_route(&self.course, reached, &self.fixes);
        // The pilot can select the finish while a possible position jump holds back the last fixes. The next fix can
        // then still change the route.
        let last_fix = self.fixes.last().map(|last| last.fix.utc);
        if last_fix >= Some(finish.utc()) {
            let reached = reached.to_vec();
            let progress = TaskProgress { reached };
            self.scored_route.replace(Some((progress, route.clone())));
        }
        route
    }

    /// Returns the rest of the route from the next point, or `None` without a next point. `conditions` returns the
    /// present conditions, which only an AAT needs.
    ///
    /// In an AAT, the route goes through the target of each area. The targets are where the flight takes the available
    /// time, see [`Self::targets()`]. In the next area, the target is at the best place that the glider reached, as soon
    /// as this place gives at least the same task distance. A manual target stays where the pilot moved it.
    pub fn route_ahead(&self, conditions: impl FnOnce() -> FlightConditions) -> Option<RouteAhead> {
        let next = self.progress.next()?;
        if self.route.rules.rule_set == RuleSet::Aat {
            return self.route_ahead_of_aat(next, conditions());
        }
        Some(RouteAhead {
            target: self.course.centers[next]?,
            later_legs: self.course.legs_to_finish(next)?.to_vec(),
            places: Vec::new(),
        })
    }

    fn route_ahead_of_aat(&self, next: usize, conditions: FlightConditions) -> Option<RouteAhead> {
        let inputs = RouteAheadInputs {
            next,
            reached: self.progress.reached().to_vec(),
            fix_count: self.fixes.len(),
            minimum_time: self.route.rules.minimum_time(),
            arrival_altitude: self.arrival_altitude(conditions.arrival_reserve),
            conditions,
        };
        if let Some((previous, route)) = &*self.route_ahead.borrow()
            && *previous == inputs
        {
            return route.clone();
        }
        let targets = self.targets(&inputs);
        let route = targets.and_then(|targets| {
            let places = self.places_before(next, targets[0])?.into_iter();
            RouteAhead::of_aat(places.chain(targets).collect(), next)
        });
        self.route_ahead.replace(Some((inputs, route.clone())));
        route
    }

    /// Returns the places of an AAT that count before the next point, see [`TaskValues::route`]. `target` is the place of
    /// this point.
    ///
    /// In rare cases, the fixes give no way through all reached areas, for example when three areas overlap and the
    /// glider leaves one of them shortly after it enters another one. The place of the glider at the time when it reached
    /// an area then counts, and a skipped area has its [default target](Course::default_target()). The skipped areas also
    /// have it without a fix.
    fn places_before(&self, next: usize, target: LatLon) -> Option<Vec<LatLon>> {
        if next == 0 {
            return Some(Vec::new());
        }
        let covered = self.covered_distance(next);
        let places = covered
            .and_then(|mut covered| covered.places_before(&self.course, &self.fixes, next, target));
        places.or_else(|| {
            let points = self.progress.reached()[..next].iter().enumerate();
            let places = points.map(|(index, reached)| {
                let reached = reached.filter(|_| self.course.is_area(index));
                reached
                    .and_then(|time| progress::position_at(&self.fixes, time.utc()))
                    .or_else(|| self.course.default_target(index))
            });
            places.collect()
        })
    }

    /// Returns the target of the next point and of each later one in an AAT. Each point that is not an area has its center.
    ///
    /// Without a polar, and on the task without a start, no time is known. The automatic targets are then at the
    /// [default places](placed_zone::PlacedZone::default_target()).
    fn targets(&self, inputs: &RouteAheadInputs) -> Option<Vec<LatLon>> {
        let next = inputs.next;
        let first_area = next.max(1);
        let is_area = self.course.is_area(first_area);
        let covered = self
            .course
            .is_area(next)
            .then(|| self.covered_distance(next));
        let covered = covered.flatten();
        let covered = covered.as_deref();

        let points = first_area..self.course.zones.len();
        let targets = points.map(|index| self.course.target_without_plan(index));
        let mut targets = targets.collect::<Option<Vec<_>>>()?;
        let plan = self.time_plan.get_or_init(|| TimePlan::new(&self.course));
        let plan = plan.as_ref().filter(|_| is_area);
        let inputs_for = |targets: &[LatLon]| self.plan_inputs(inputs, covered, targets);
        if let Some((plan, inputs)) = plan.zip(inputs_for(&targets)) {
            targets = plan.targets(first_area, &inputs);
            // The best places that the glider reached depend on the targets.
            if let Some(changed) = inputs_for(&targets).filter(|changed| *changed != inputs) {
                targets = plan.targets(first_area, &changed);
            }
        } else if let Some(covered) = covered
            && self.course.manual_target(next).is_none()
            && let [target, following, ..] = targets[..]
            && let Some(best) = covered.reached_place_beyond(next, target, following)
        {
            targets[0] = best;
        }
        if next == 0 {
            targets.insert(0, self.course.centers[0]?);
        }
        Some(targets)
    }

    /// Returns the inputs of the time plan. While the start is the next point, the plan is for a start now.
    ///
    /// `targets` are those of the next area and of the later points. They tell which reached places are the best ones.
    fn plan_inputs(
        &self,
        inputs: &RouteAheadInputs,
        covered: Option<&CoveredDistance>,
        targets: &[LatLon],
    ) -> Option<PlanInputs> {
        let conditions = &inputs.conditions;
        let polar = conditions.polar.as_ref()?;
        let available = inputs.minimum_time + conditions.time_reserve.duration();
        let moment = |place, utc, elapsed, uses_height| {
            let arrival_altitude = inputs.arrival_altitude.filter(|_| uses_height);
            PlanMoment {
                place,
                prediction: self.prediction(polar, conditions.mac_cready, arrival_altitude, utc),
                available_seconds: available.saturating_sub(elapsed).as_secs_f64(),
            }
        };
        let last = self.fixes.last().map(|last| last.fix);
        if inputs.next == 0 {
            let start = self.course.centers[0]?;
            let utc = last.map(|last| last.utc);
            return Some(PlanInputs {
                previous: start,
                entry: None,
                now: moment(start, utc, Duration::ZERO, conditions.is_in_flight),
                best: None,
            });
        }

        let (start, last, covered) = (inputs.reached[0]?.utc(), last?, covered?);
        let moment_at =
            |place, utc: UtcInstant| moment(place, Some(utc), utc.saturating_since(start), true);
        let &[target, following, ..] = targets else {
            return None;
        };
        let is_automatic = self.course.manual_target(inputs.next).is_none();
        let best = covered.reached_place(inputs.next, following);
        let best = best.filter(|_| is_automatic);
        let reached = inputs.reached[inputs.next];
        Some(PlanInputs {
            previous: covered.place_before(inputs.next, target)?,
            entry: reached.and_then(|reached| progress::position_at(&self.fixes, reached.utc())),
            now: moment_at(last.position, last.utc),
            best: best.map(|(place, utc)| moment_at(place, utc)),
        })
    }

    /// Returns the prediction with the altitude and the wind at this time. The present MacCready setting also counts for an
    /// earlier time.
    ///
    /// The height above `arrival_altitude` is 0 when one of the two altitudes is not known.
    fn prediction(
        &self,
        polar: &GlidePolar,
        mac_cready: Speed,
        arrival_altitude: Option<Length>,
        utc: Option<UtcInstant>,
    ) -> Prediction {
        let (altitude, wind) = self.altitude_and_wind(utc);
        let height = altitude.zip(arrival_altitude);
        let height = height.map_or(Length::ZERO, |(altitude, arrival)| altitude - arrival);
        Prediction::new(
            polar,
            mac_cready,
            altitude.unwrap_or_default(),
            height,
            wind,
        )
    }

    /// Returns [`TaskValues::predicted_finish`].
    ///
    /// `position_stale` tells whether the position of the glider is stale. It is `None` without a position. `route` is the
    /// [route ahead](Self::route_ahead()).
    pub fn predicted_finish(
        &self,
        position_stale: Option<bool>,
        route: &RouteAhead,
        conditions: &FlightConditions,
    ) -> Option<PredictedFinish> {
        let stale = position_stale?;
        let next = self.progress.next().filter(|_| self.finish().is_none())?;
        let is_before_start = next == 0;
        if !is_before_start && !conditions.is_in_flight {
            return None;
        }
        // While a possible position jump holds back the last fixes, the time of an earlier fix belongs to its place.
        let last = self.fixes.last()?.fix;
        let utc = Some(last.utc);
        // The time plan goes on without these altitudes, but the pilot could not see that the height is missing.
        self.altitude_and_wind(utc).0?;
        let arrival_altitude = self.arrival_altitude(conditions.arrival_reserve)?;
        let arrival_altitude = conditions.is_in_flight.then_some(arrival_altitude);
        let polar = conditions.polar.as_ref()?;
        let prediction = self.prediction(polar, conditions.mac_cready, arrival_altitude, utc);

        let to_next = (!is_before_start).then(|| last.position.distance_bearing(route.target));
        let legs = to_next.into_iter().chain(route.later_legs.iter().copied());
        let legs = (next.max(1)..)
            .zip(legs)
            .map(|(index, (distance, bearing))| {
                let meters = self.course.shorten_way_to(index, distance).as_meters();
                let (east, north) = bearing.sin_cos();
                [meters * east, meters * north]
            });
        // The time is infinite without a prediction.
        let rest = Duration::try_from_secs_f64(prediction.time(legs)).ok();
        let time = (last.utc).saturating_add(rest.filter(|rest| *rest < LONGEST_PREDICTION)?);
        let start = if is_before_start {
            Some(last.utc)
        } else {
            self.progress.reached()[0].map(TaskTime::utc)
        };
        // The time plan of an AAT ends some milliseconds before the available time. Without the rounding, the difference
        // from the minimum time would thus be a full minute too short.
        let duration = start.map(|start| time.saturating_since(start).as_secs_f64().round());
        Some(PredictedFinish {
            time: TaskTime {
                unix_milliseconds: time.unix_milliseconds(),
            },
            duration_seconds: duration.map(|seconds| seconds as u32),
            stale,
        })
    }

    /// Returns the altitude above MSL and the wind of the last fix until this time.
    ///
    /// For a fix without an altitude, the altitude is that of an earlier fix. A short time without an altitude would
    /// otherwise move the targets of an AAT.
    fn altitude_and_wind(&self, utc: Option<UtcInstant>) -> (Option<Length>, Velocity) {
        let Some(utc) = utc else {
            return Default::default();
        };
        let fixes = &self.fixes[..self.fixes.partition_point(|it| it.fix.utc <= utc)];
        let oldest = utc.saturating_sub(MAXIMUM_ALTITUDE_AGE);
        let mut recent = fixes.iter().rev().take_while(|it| it.fix.utc >= oldest);
        let altitude = recent.find_map(|it| it.fix.altitude);
        let wind = fixes.last().map(|last| last.fix.wind);
        let altitude = altitude.map(MslAltitude::into_inner);
        (altitude, wind.unwrap_or_default())
    }

    /// Returns the altitude above MSL that the glider needs at the end of the way to the finish. This is the minimum
    /// finish height, or the elevation of the finish with this reserve. `None` when the elevation is not known.
    pub fn arrival_altitude(&self, reserve: Length) -> Option<Length> {
        if let Some(minimum) = self.route.rules.minimum_finish_height_meters {
            return Some(minimum.altitude().into_inner());
        }
        let finish = self.route.points.last()?;
        let elevation = finish.target.elevation(self.terrain_elevation(finish))?;
        Some(elevation.into_inner() + reserve)
    }

    /// Returns the target of the next area as a map position. `None` when it is less than 1 m from the center of the area,
    /// and without a next area. `route` is the [route ahead](Self::route_ahead()).
    ///
    /// A target that the pilot fixes at the center can have a rounding error from its way through the frontend.
    pub fn moved_target(&self, route: &RouteAhead) -> Option<NavigationTarget> {
        let center = self.course.centers[self.progress.next()?]?;
        let is_moved = route.target.distance(center) >= Length::from_meters(1.);
        is_moved.then(|| crate::LatLon::from(route.target).into())
    }

    /// Returns the [remaining distance](RemainingDistance) from the position `from` of the glider along the
    /// [route](Self::route_ahead()), or `None` without a next point.
    pub fn remaining_distance(
        &self,
        from: LatLon,
        route: &RouteAhead,
        cache: &NavigationCache,
    ) -> Option<Length> {
        let legs = std::iter::once(cache.distance_bearing(from, route.target));
        let legs = legs.chain(route.later_legs.iter().copied());
        Some(self.course.length_of_legs(self.progress.next()?, legs))
    }

    /// Returns the distance and the initial bearing of each leg of the glide that gives [`TaskValues::arrival`]. The
    /// first leg goes from the position `from` of the glider to the first place of the [route](Self::route_ahead()).
    /// `None` without a next point.
    ///
    /// The last leg ends at the center of the finish. With a minimum finish height, it ends where the
    /// distances end, because the height counts there.
    pub fn remaining_legs(
        &self,
        from: LatLon,
        route: &RouteAhead,
        cache: &NavigationCache,
    ) -> Option<impl Iterator<Item = (Length, Angle)>> {
        let next = self.progress.next()?;
        let later_legs = route.later_legs.iter().copied();
        let legs = std::iter::once(cache.distance_bearing(from, route.target)).chain(later_legs);
        let ends_with_distances = self.route.rules.minimum_finish_height_meters.is_some();
        Some((next..).zip(legs).map(move |(index, (distance, bearing))| {
            if ends_with_distances {
                (self.course.shorten_way_to(index, distance), bearing)
            } else {
                (distance, bearing)
            }
        }))
    }

    /// Returns [`TaskValues::above_maximum_start_height_meters`].
    pub fn above_maximum_start_height(&self) -> Option<Length> {
        let maximum = self.route.rules.maximum_start_height_meters?.altitude();
        let altitude = progress::altitude_at(&self.fixes, self.last_start()?.utc())?;
        (altitude > maximum).then(|| altitude.into_inner() - maximum.into_inner())
    }

    /// Returns [`TaskValues::above_maximum_start_speed_meters_per_second`].
    pub fn above_maximum_start_speed(&self) -> Option<Speed> {
        let rules = &self.route.rules;
        let maximum = rules.maximum_start_speed_meters_per_second?.speed();
        let speed = self.start_speed()?;
        (speed > maximum).then(|| speed - maximum)
    }

    /// Returns the ground speed at the last start, see [`progress::average_speed_around()`].
    fn start_speed(&self) -> Option<Speed> {
        let start = self.last_start()?.utc();
        if let Some((utc, speed)) = self.start_speed.get()
            && utc == start
        {
            return Some(speed);
        }
        // The fixes around a start with a speed are complete, so its speed does not change any more.
        let speed = progress::average_speed_around(&self.fixes, start)?;
        self.start_speed.set(Some((start, speed)));
        Some(speed)
    }

    /// Returns [`TaskValues::below_minimum_finish_height_meters`].
    pub fn below_minimum_finish_height(&self) -> Option<Length> {
        let minimum = self.route.rules.minimum_finish_height_meters?.altitude();
        let finish = (*self.progress.reached().last()?)?;
        let altitude = progress::altitude_at(&self.fixes, finish.utc())?;
        (altitude < minimum).then(|| minimum.into_inner() - altitude.into_inner())
    }

    /// Returns [`TaskValues::timing`].
    ///
    /// `position_stale` tells whether the position of the glider is stale, and `remaining` is the
    /// [remaining distance](Self::remaining_distance()) from it. `position_stale` is `None` without a position.
    /// `vne` returns V<sub>NE</sub> of the active aircraft, or `None` when it is not known.
    pub fn timing(
        &self,
        position_stale: Option<bool>,
        remaining: Option<Length>,
        vne: impl FnOnce() -> Option<Speed>,
    ) -> Option<TaskTiming> {
        let next = self.progress.next();
        let reached = self.progress.reached();
        let start = (*reached.first()?).filter(|_| next != Some(0))?;
        let rules = &self.route.rules;
        if let Some(finish) = self.finish() {
            // The distance after the finish does not depend on the route ahead.
            let (distance, minimum) = (self.distance(None), rules.minimum_time());
            return Some(TaskTiming::new(start, finish, distance, minimum, false));
        }

        let stale = position_stale?;
        let now = self.last_fix?;
        let end = TaskTime {
            unix_milliseconds: now.unix_milliseconds(),
        };
        let hour_ago = Some(now.saturating_sub(HOUR)).filter(|utc| *utc >= start.utc());
        let distances = match rules.rule_set {
            RuleSet::Aat => self.covered_distances_of_aat(hour_ago),
            _ => remaining.and_then(|it| self.covered_distances(it, hour_ago)),
        };
        let (covered, last_hour) = distances.unzip();
        let mut timing = TaskTiming::new(start, end, covered, Duration::ZERO, stale);
        if timing.elapsed_seconds < SPEED_LIMIT_SECONDS
            && let Some(speed) = timing.speed_meters_per_second
            && vne().is_some_and(|vne| speed > vne.as_meters_per_second())
        {
            timing.speed_meters_per_second = None;
        }
        let last_hour = last_hour.flatten().map(|covered| covered / HOUR);
        timing.last_hour_speed_meters_per_second = last_hour.map(Speed::as_meters_per_second);
        Some(timing)
    }

    /// Returns the covered distance of a racing task, and by how much the way to the finish became shorter since
    /// `hour_ago`, see [`Progress::covered_since()`]. `remaining` is the
    /// [remaining distance](Self::remaining_distance()).
    fn covered_distances(
        &self,
        remaining: Length,
        hour_ago: Option<UtcInstant>,
    ) -> Option<(Length, Option<Length>)> {
        let covered = self.progress.covered_distance(remaining)?;
        let (course, fixes) = (&self.course, &self.fixes);
        let since = |utc| self.progress.covered_since(utc, course, fixes, remaining);
        Some((covered, hour_ago.and_then(since)))
    }

    /// Returns the covered distance of an AAT, and by how much it grew since `hour_ago`.
    ///
    /// The remaining distance goes through the targets, but the scoring measures the way through the places that the
    /// glider reached in the areas.
    fn covered_distances_of_aat(
        &self,
        hour_ago: Option<UtcInstant>,
    ) -> Option<(Length, Option<Length>)> {
        let covered = self.covered_distance(self.progress.next()?)?;
        Some((covered.last(), hour_ago.map(|utc| covered.since(utc))))
    }

    /// Returns the [`CoveredDistance`] of an AAT with this next point.
    fn covered_distance(&self, next: usize) -> Option<RefMut<'_, CoveredDistance>> {
        let previous = self.covered_distance.take();
        let reached = self.progress.reached();
        let covered = CoveredDistance::update(previous, &self.course, reached, next, &self.fixes);
        self.covered_distance.replace(covered);
        RefMut::filter_map(self.covered_distance.borrow_mut(), Option::as_mut).ok()
    }

    /// Returns the elevation that a point of the route has at the same place.
    ///
    /// The frontend can send an older copy of a point, for example for an undo.
    fn known_elevation(&self, point: &TaskPoint) -> Option<f64> {
        let mut points = self.route.points.iter();
        let known = points.find(|it| it.id == point.id && it.target.matches(&point.target));
        known?.elevation_meters
    }

    /// Returns the terrain elevation at a point of the route in meters above MSL.
    pub fn terrain_elevation(&self, point: &TaskPoint) -> Option<f64> {
        if point.is_free() {
            return point.elevation_meters;
        }
        let (position, meters) = self.waypoint_terrain.get(&point.id)?;
        (point.target.position() == Some(*position)).then_some(*meters)
    }

    /// Returns the last terrain elevation at the [moved target](Self::moved_target()) in meters above MSL.
    pub fn target_terrain_elevation(&self) -> Option<f64> {
        let (id, meters) = self.target_terrain?;
        (self.target()?.id == id).then_some(meters)
    }

    /// Sets the terrain elevation at the [moved target](Self::moved_target()) of this `route`.
    pub fn set_target_elevation(&mut self, update: TaskTargetElevation, route: &RouteAhead) {
        let target = self.moved_target(route);
        let position = target.and_then(|target| target.position());
        if position == Some(update.position) {
            let meters = update.meters.filter(|meters| meters.is_finite());
            self.target_terrain = self.target().map(|point| point.id).zip(meters);
        }
    }

    /// Sets the terrain elevation at a point that [needs](TaskPoint::needs_elevation) it.
    pub fn set_elevation(&mut self, update: TaskPointElevation) {
        let mut points = self.route.points.iter_mut();
        let Some(point) = points.find(|point| point.id == update.id) else {
            return;
        };
        if !point.needs_elevation() || point.target.position() != Some(update.position) {
            return;
        }
        let meters = update.meters.filter(|meters| meters.is_finite());
        if point.is_free() {
            point.elevation_meters = meters;
        } else if let Some(meters) = meters {
            let terrain = (update.position, meters);
            self.waypoint_terrain.insert(point.id, terrain);
        } else {
            self.waypoint_terrain.remove(&point.id);
        }
    }

    /// Replaces all tasks with stored ones. This leaves out invalid points, lines at turnpoints, and each
    /// other task that has no point or the ID of an earlier task.
    ///
    /// It also leaves out the actions from before the current recording. Call this after
    /// [`Self::restore_recording()`].
    pub fn restore(&mut self, tasks: Tasks) {
        let Tasks {
            open,
            others,
            at_takeoff,
        } = tasks;
        self.route = open.without_invalid_values();
        let at_takeoff = at_takeoff.map(Task::without_invalid_values);
        self.at_takeoff = at_takeoff.filter(|task| !task.points.is_empty());
        self.others.clear();
        for task in others.into_iter().map(Task::without_invalid_values) {
            let mut ids = self.others.iter().map(|other| other.id);
            let is_used = task.id == self.route.id || ids.any(|id| id == task.id);
            if is_used || task.points.is_empty() {
                tracing::warn!(id = ?task.id, "Ignored an invalid task");
            } else {
                self.others.push(task);
            }
        }
        // The last fixes before a crash can be lost, so an action can be later than the last fix.
        let recording_start = self.fixes.first().map(|first| first.fix.utc);
        let is_current = |utc| recording_start.is_some_and(|start| utc >= start);
        for task in self.all_tasks_mut() {
            task.actions.retain(|action| is_current(action.utc()));
        }
        self.derive_progress();
    }

    /// Replaces the actions of the open task with those of `actions` that are not later than the last fix.
    pub fn restore_actions(&mut self, mut actions: Vec<TaskAction>) {
        actions.retain(|action| Some(action.utc()) <= self.last_fix);
        self.route.actions = actions;
        self.derive_progress();
    }

    fn all_tasks_mut(&mut self) -> impl Iterator<Item = &mut Task> {
        let open = std::iter::once(&mut self.route);
        let closed = self.others.iter_mut().chain(&mut self.removed);
        open.chain(closed).chain(&mut self.at_takeoff)
    }

    /// Opens another task. It continues with its own actions of the pilot.
    ///
    /// `utc` is the UTC of the device clock, or `None` when it is not known.
    ///
    /// # Errors
    ///
    /// Returns an error when no other task has this ID.
    pub fn open(&mut self, id: TaskId, utc: Option<UtcInstant>) -> Result<(), &'static str> {
        let index = self.others.iter().position(|task| task.id == id);
        let task = self.others.remove(index.ok_or("Unknown task")?);
        self.replace_open_task(Task {
            declared_at: utc,
            ..task
        });
        Ok(())
    }

    /// Opens a task without points that has the rule set and the minimum time of the open one. It has no limits for
    /// the start and the finish.
    pub fn open_new(&mut self, id: TaskId) {
        let TaskRules {
            rule_set,
            minimum_minutes,
            ..
        } = self.route.rules;
        self.replace_open_task(Task {
            id,
            rules: TaskRules {
                rule_set,
                minimum_minutes,
                ..Default::default()
            },
            ..Default::default()
        });
    }

    /// Opens a copy with the ID `copy_id` of a task, which can be the open one.
    ///
    /// The copy has the name of [`TaskName::of_copy()`] and the actions of the original. `utc` is the time of
    /// its last edit and of its declaration.
    ///
    /// # Errors
    ///
    /// Returns an error when no task with a point has this ID.
    pub fn copy(
        &mut self,
        id: TaskId,
        copy_id: TaskId,
        utc: Option<UtcInstant>,
    ) -> Result<(), &'static str> {
        let mut tasks = std::iter::once(&self.route).chain(&self.others);
        let original = tasks.find(|task| task.id == id && !task.points.is_empty());
        let original = original.ok_or("Unknown or empty task")?.clone();
        self.open_copy(original, copy_id, utc);
        Ok(())
    }

    /// Opens a copy of [`PublishedTask::at_takeoff`] in the same way as [`Self::copy()`].
    ///
    /// # Errors
    ///
    /// Returns an error when there is no such task.
    pub fn copy_at_takeoff(
        &mut self,
        copy_id: TaskId,
        utc: Option<UtcInstant>,
    ) -> Result<(), &'static str> {
        let original = self.at_takeoff.clone().ok_or("No task at takeoff")?;
        self.open_copy(original, copy_id, utc);
        Ok(())
    }

    fn open_copy(&mut self, original: Task, copy_id: TaskId, utc: Option<UtcInstant>) {
        let tasks = std::iter::once(&self.route).chain(&self.others);
        let used: Vec<_> = tasks.filter_map(|task| task.name.as_ref()).collect();
        let name = original.name.as_ref().map(|name| name.of_copy(&used));
        self.replace_open_task(Task {
            id: copy_id,
            name,
            edited_at: utc,
            declared_at: utc,
            ..original
        });
    }

    /// Replaces the open task and derives the progress. The earlier one is lost when it has no points.
    fn replace_open_task(&mut self, task: Task) {
        let earlier = std::mem::replace(&mut self.route, task);
        if !earlier.points.is_empty() {
            self.others.push(earlier);
        }
        self.ignored_until = None;
        self.derive_progress();
    }

    /// Removes a task. When it is the open one, this opens an empty task with the ID `empty_id`.
    ///
    /// [`Self::undo_removal()`] brings the task back.
    ///
    /// # Errors
    ///
    /// Returns an error when no task with a point has this ID.
    pub fn remove(&mut self, id: TaskId, empty_id: TaskId) -> Result<(), &'static str> {
        if id == self.route.id && !self.route.points.is_empty() {
            self.open_new(empty_id);
        }
        let index = self.others.iter().position(|task| task.id == id);
        let task = self.others.remove(index.ok_or("Unknown or empty task")?);
        self.removed.push(task);
        Ok(())
    }

    /// Brings a removed task back as one of the tasks that are not open, also when it was open before.
    ///
    /// # Errors
    ///
    /// Returns an error when the pilot did not remove a task with this ID, or already brought it back.
    pub fn undo_removal(&mut self, id: TaskId) -> Result<(), &'static str> {
        let index = self.removed.iter().position(|task| task.id == id);
        let task = self.removed.remove(index.ok_or("Unknown removed task")?);
        self.others.push(task);
        Ok(())
    }

    /// Changes or removes the name of a task, which can be the open one.
    ///
    /// # Errors
    ///
    /// Returns an error when no task has this ID.
    pub fn rename(&mut self, id: TaskId, name: Option<TaskName>) -> Result<(), &'static str> {
        let mut tasks = std::iter::once(&mut self.route).chain(&mut self.others);
        let task = tasks.find(|task| task.id == id);
        task.ok_or("Unknown task")?.name = name;
        Ok(())
    }

    fn validate_target(target: &NavigationTarget) -> Result<(), &'static str> {
        match target {
            NavigationTarget::Waypoint { .. } | NavigationTarget::MapPosition { .. } => {
                target.validate()
            }
            NavigationTarget::Task | NavigationTarget::Traffic { .. } => {
                Err("Task points must be waypoints or map positions")
            }
        }
    }

    /// Applies a command of the pilot. `utc` is the UTC of the device clock, or `None` when it is
    /// not known. A selection gets the UTC of the last recorded fix instead.
    ///
    /// Without a recorded fix, a selection is not remembered. It lasts until the first fix, the next edit of
    /// the points, the zones, or the rule set, or a restart.
    ///
    /// # Errors
    ///
    /// Returns an error when [`Task::push()`] rejects a point, when a turnpoint has a line, when the
    /// selected point does not exist, when the pilot selects a point of a task with fewer than two points,
    /// or when there is no start to accept or to ignore. The task then does not change.
    pub fn change(
        &mut self,
        command: TaskCommand,
        utc: Option<UtcInstant>,
    ) -> Result<(), &'static str> {
        match command {
            TaskCommand::Edit { points, rules } => {
                let mut route = Task {
                    id: self.route.id,
                    name: self.route.name.clone(),
                    points: Vec::with_capacity(points.len()),
                    rules,
                    next_id: self.route.next_id,
                    edited_at: utc,
                    declared_at: utc,
                    actions: self.route.actions.clone(),
                    manual_targets: self.route.manual_targets.clone(),
                };
                for mut point in points {
                    if point.needs_elevation() {
                        point.elevation_meters = self.known_elevation(&point);
                    }
                    route.push(point)?;
                }
                if route.turnpoints_mut().iter().any(TaskPoint::has_line) {
                    return Err("A turnpoint cannot have a line");
                }
                let places = route.points.iter().map(TaskPoint::place);
                if places.eq(self.route.points.iter().map(TaskPoint::place)) {
                    route.declared_at = self.route.declared_at;
                }
                for action in &mut route.actions {
                    if let TaskAction::Select(selection) = action {
                        selection.follow_edit(&self.route.points, &route.points);
                    }
                }
                let has_same_rule_set = route.rules.rule_set == self.route.rules.rule_set;
                let is_same_course = has_same_rule_set && route.points == self.route.points;
                self.route = route;
                if !is_same_course {
                    self.derive_progress();
                }
            }
            TaskCommand::MakeNext { id } if self.is_step_from_start(id) => self.accept_start()?,
            TaskCommand::Select { id } | TaskCommand::MakeNext { id } => {
                let index = self.route.points.iter().position(|point| point.id == id);
                let index = index.ok_or("Unknown task point")?;
                if self.route.points.len() < 2 {
                    return Err("A task needs two points");
                }
                // A selection of the next point changes nothing. A point that the pilot inserts before it
                // later thus becomes the next one.
                if self.progress.next() != Some(index) {
                    // The selection accepts the start too. Without this action, a replay that goes back to
                    // a time between the start and the selection would lose the start.
                    let start = self.progress.detected_start();
                    let accept_start = start.map(DetectedStart::accept_action);
                    self.route.actions.extend(accept_start);
                    let selection = self.last_fix.map(|utc| TaskSelection::new(id, utc));
                    self.route.actions.extend(selection.map(TaskAction::Select));
                    self.progress
                        .select(index, self.last_fix, &self.course, &self.fixes);
                }
            }
            TaskCommand::AcceptStart => self.accept_start()?,
            TaskCommand::IgnoreStart => {
                self.progress.detected_start().ok_or("No start detected")?;
                self.ignored_until = self.fixes.last().map(|last| last.fix.utc);
            }
            TaskCommand::SetTarget { id, position } => {
                let target = position.map(|position| self.target_in_area(id, position));
                let target = target.transpose()?.map(|(_, target)| target);
                self.route.manual_targets.retain(|other| other.id != id);
                self.route.manual_targets.extend(target);
                self.course.set_manual_targets(&self.route);
                self.route_ahead.take();
                self.time_plan.take();
            }
        }
        Ok(())
    }

    /// Returns the index of the area with this ID and a manual target at the place in it that is nearest to `position`.
    fn target_in_area(
        &self,
        id: u32,
        position: crate::LatLon,
    ) -> Result<(usize, ManualTarget), &'static str> {
        ManualTarget { id, position }.validate()?;
        let index = self.route.points.iter().position(|point| point.id == id);
        let area = index.and_then(|index| Some((index, self.course.area(index)?)));
        let (index, area) = area.ok_or("The point is not an area")?;
        let position = area.nearest_place(position.into()).into();
        Ok((index, ManualTarget { id, position }))
    }

    /// Calculates with the target of an area at another place until [`Self::end_target_preview()`] gets the returned
    /// values. The [route](Self::route()) does not change.
    ///
    /// # Errors
    ///
    /// Returns an error when the point with this ID is not an area, and when the position is not valid. Nothing changes
    /// then.
    pub fn begin_target_preview(
        &mut self,
        id: u32,
        position: crate::LatLon,
    ) -> Result<ReplacedTarget, &'static str> {
        let (index, target) = self.target_in_area(id, position)?;
        let place = Some(target.position.into());
        Ok(ReplacedTarget {
            index,
            place: self.course.replace_manual_target(index, place),
            terrain: self.target_terrain,
            route_ahead: self.route_ahead.take().into(),
            time_plan: std::mem::take(&mut self.time_plan),
        })
    }

    /// Brings back the values from before [`Self::begin_target_preview()`].
    pub fn end_target_preview(&mut self, replaced: ReplacedTarget) {
        self.course
            .replace_manual_target(replaced.index, replaced.place);
        self.target_terrain = replaced.terrain;
        self.route_ahead = replaced.route_ahead;
        self.time_plan = replaced.time_plan;
    }

    /// Whether the point with this ID is the first one after a start that the pilot can accept.
    fn is_step_from_start(&self, id: u32) -> bool {
        let is_first = self.route.points.get(1).is_some_and(|point| point.id == id);
        is_first && self.progress.detected_start().is_some()
    }

    fn accept_start(&mut self) -> Result<(), &'static str> {
        let start = self.progress.detected_start().ok_or("No start detected")?;
        let utc = start.utc();
        self.route.actions.push(start.accept_action());
        self.progress.accept_start(utc, &self.course, &self.fixes);
        Ok(())
    }

    /// Derives the next point and the reached points from [`Self::fixes`] and the actions of the pilot.
    fn derive_progress(&mut self) {
        self.course = Course::of_task(&self.route);
        self.progress = Progress::derive(&self.course, &self.route, &self.fixes);
        self.scored_route.take();
        self.covered_distance.take();
        self.route_ahead.take();
        self.time_plan.take();
    }

    /// Replaces the fixes with the samples of the restored recording and
    /// derives the progress.
    pub fn restore_recording<'a>(&mut self, samples: impl IntoIterator<Item = &'a Sample>) {
        self.forget_fixes();
        for sample in samples {
            let accepted = self.accept_fixes(sample);
            self.fixes.extend(accepted);
        }
        self.derive_progress();
    }

    /// Keeps a copy of the open task as [`PublishedTask::at_takeoff`], or none when it has no points.
    pub fn take_off(&mut self) {
        let is_empty = self.route.points.is_empty();
        self.at_takeoff = (!is_empty).then(|| self.route.clone());
    }

    /// Removes the copy of [`Self::take_off()`].
    pub fn forget_takeoff(&mut self) {
        self.at_takeoff = None;
    }

    /// Starts a new recording as [`Self::start_recording()`], and removes the task at the takeoff.
    pub fn start_new_flight(&mut self) {
        self.forget_takeoff();
        self.start_recording();
    }

    /// Starts a new recording without fixes and without actions of the pilot in any task. The start becomes
    /// the next point.
    pub fn start_recording(&mut self) {
        self.forget_fixes();
        for task in self.all_tasks_mut() {
            task.actions.clear();
        }
        self.progress = Progress::new(self.route.points.len());
    }

    fn forget_fixes(&mut self) {
        self.held_back = HeldBackFixes::default();
        self.fixes.clear();
        self.last_fix = None;
        self.ignored_until = None;
        self.start_speed.take();
        self.scored_route.take();
        self.covered_distance.take();
        self.route_ahead.take();
    }

    /// Passes a recorded fix to [`Self::held_back`] and returns the fixes that are accepted now.
    fn accept_fixes(&mut self, sample: &Sample) -> Vec<AcceptedFix<PositionReport>> {
        let Sample { position, utc, .. } = *sample;
        self.last_fix = Some(utc);
        let last_wind = self.fixes.last().map(|last| last.fix.wind);
        let fix = PositionReport {
            position,
            altitude: sample.altitude_msl,
            wind: sample.wind.or(last_wind).unwrap_or_default(),
            utc,
        };
        self.held_back.observe(utc, position, fix)
    }

    /// Observes a sample that the flight recorder records.
    ///
    /// A fix that can be a wrong position has no effect until the next fixes confirm it. The track over
    /// a confirmed position jump does not count.
    pub fn observe(&mut self, sample: &Sample) {
        let accepted = self.accept_fixes(sample);
        // The pilot can select a point while fixes are held back. These fixes come before the selection.
        let last_action = self.route.actions.last();
        let follows_actions = accepted
            .first()
            .zip(last_action)
            .is_none_or(|(first, action)| first.fix.utc > action.utc());
        for accepted in accepted {
            self.fixes.push(accepted);
            self.progress.advance(&self.course, &self.fixes);
        }
        if !follows_actions {
            self.derive_progress();
        }
    }
}
