use crate::{NavigationTarget, Sample, UtcInstant};
use updraft_geo::LatLon;
mod cylinder;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskPoint {
    pub id: u32,
    pub target: NavigationTarget,
}

/// The route of the task and the time of its last change. The task file stores only these values.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Task {
    #[serde(default)]
    pub points: Vec<TaskPoint>,
    /// A number that is higher than the ID of each point that the task has or had.
    #[serde(default)]
    pub next_id: u32,
    /// The UTC of the device clock at the last change of the points, in Unix milliseconds.
    ///
    /// `None` when it is not known, such as for a task file from an earlier version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional, type = "number"))]
    pub changed_at: Option<UtcInstant>,
}

impl Task {
    /// Adds `point` as the last point. [`Self::next_id`] becomes higher than its ID.
    ///
    /// # Errors
    ///
    /// Returns an error when the target is not a valid waypoint, when another point has the same ID,
    /// or when the ID is the highest possible one, which leaves no ID for the next point.
    fn push(&mut self, point: TaskPoint) -> Result<(), &'static str> {
        TaskState::validate_waypoint(&point.target)?;
        let is_used = self.points.iter().any(|other| other.id == point.id);
        let after = point.id.checked_add(1).filter(|_| !is_used);
        self.next_id = self.next_id.max(after.ok_or("Invalid task point ID")?);
        self.points.push(point);
        Ok(())
    }
}

/// The reached task points and the start and finish times.
///
/// Progress is derived from the route and the recorded fixes. The
/// navigation target of the task does not change it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskProgress {
    /// The number of reached points. Points are reached in route order.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub reached: usize,
    pub start: Option<TaskTime>,
    pub finish: Option<TaskTime>,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskTime {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unix_milliseconds: i64,
}

#[derive(Clone, Copy, Debug)]
struct PositionReport {
    position: LatLon,
    utc: UtcInstant,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TaskCommand {
    Add {
        target: NavigationTarget,
    },
    Move {
        id: u32,
        index: usize,
    },
    Remove {
        id: u32,
    },
    /// Replaces all points of the task.
    ///
    /// A point with a new ID is a new point. The sender takes the ID from [`Task::next_id`] upwards.
    /// A point that moves or gets another target keeps its ID, so that a selection of it stays.
    SetPoints {
        points: Vec<TaskPoint>,
    },
    Select {
        id: u32,
    },
    Stop,
}

#[derive(Debug, Default)]
pub struct TaskState {
    route: Task,
    /// The recorded fixes of the current recording.
    fixes: Vec<PositionReport>,
    progress: TaskProgress,
    target: Option<u32>,
}

impl TaskState {
    pub fn snapshot(&self) -> PublishedTask {
        PublishedTask {
            route: self.route.clone(),
            target: self.target,
            progress: self.progress.clone(),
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
        } = published;
        self.route == *route && self.target == *target && self.progress == *progress
    }

    pub fn route(&self) -> &Task {
        &self.route
    }

    pub fn target(&self) -> Option<&NavigationTarget> {
        self.route
            .points
            .iter()
            .find(|point| Some(point.id) == self.target)
            .map(|point| &point.target)
    }

    /// Replaces the route with a stored route. This leaves out the points that [`Task::push()`]
    /// rejects.
    pub fn restore(&mut self, route: Task) {
        let mut restored = Task {
            points: Vec::with_capacity(route.points.len()),
            ..route
        };
        for point in route.points {
            let id = point.id;
            if let Err(error) = restored.push(point) {
                tracing::warn!(id, error, "Ignored an invalid task point");
            }
        }
        self.route = restored;
        self.derive_progress();
    }

    fn validate_waypoint(target: &NavigationTarget) -> Result<(), &'static str> {
        if !matches!(target, NavigationTarget::Waypoint { .. }) {
            return Err("Task points must be waypoints");
        }
        target.validate()
    }

    /// Applies a command of the pilot. `utc` is the UTC of the device clock, or `None` when it is
    /// not known.
    ///
    /// # Errors
    ///
    /// Returns an error when [`Task::push()`] rejects a point, when the point or the position does not
    /// exist, or when the pilot selects a point of a task with fewer than two points. The task then
    /// does not change.
    pub fn change(
        &mut self,
        command: TaskCommand,
        utc: Option<UtcInstant>,
    ) -> Result<(), &'static str> {
        let selected = self.selected();
        let before = self.route.points.clone();
        match command {
            TaskCommand::Add { target } => {
                Self::validate_waypoint(&target)?;
                let id = self.route.next_id;
                self.route.next_id = id.checked_add(1).ok_or("Task point IDs exhausted")?;
                self.route.points.push(TaskPoint { id, target });
                self.route.changed_at = utc;
            }
            TaskCommand::Move { id, index } => {
                if index >= self.route.points.len() {
                    return Err("Invalid task point position");
                }
                let old = self.index(id)?;
                let point = self.route.points.remove(old);
                self.route.points.insert(index, point);
                if index != old {
                    self.route.changed_at = utc;
                }
            }
            TaskCommand::Remove { id } => {
                let index = self.index(id)?;
                self.route.points.remove(index);
                self.route.changed_at = utc;
            }
            TaskCommand::SetPoints { points } => {
                let mut route = Task {
                    points: Vec::with_capacity(points.len()),
                    next_id: self.route.next_id,
                    changed_at: utc,
                };
                for point in points {
                    route.push(point)?;
                }
                if route.points != self.route.points {
                    self.route = route;
                }
            }
            TaskCommand::Select { id } => {
                self.index(id)?;
                if self.route.points.len() < 2 {
                    return Err("A task needs two points");
                }
                self.target = Some(id);
                return Ok(());
            }
            TaskCommand::Stop => self.route = Task::default(),
        }
        self.derive_progress();
        if let Some(id) = selected.and_then(|id| self.selected_after_edit(id, &before)) {
            self.target = Some(id);
        }
        Ok(())
    }

    /// Returns the target after an edit of the points `before`, or `None` when it is the first
    /// unreached point.
    ///
    /// `selected` is the ID of the point that the pilot had selected. It stays the target. When the
    /// edit removed it after the start, the following unreached point takes its place.
    fn selected_after_edit(&self, selected: u32, before: &[TaskPoint]) -> Option<u32> {
        let points = &self.route.points;
        if points.len() < 2 {
            return None;
        }
        if self.index(selected).is_ok() {
            return Some(selected);
        }
        if self.progress.reached == 0 {
            return None;
        }
        let unreached = &points[self.progress.reached..];
        let following = before.iter().skip_while(|point| point.id != selected);
        let mut following = following.map(|point| point.id);
        following.find(|id| unreached.iter().any(|point| point.id == *id))
    }

    fn index(&self, id: u32) -> Result<usize, &'static str> {
        self.route
            .points
            .iter()
            .position(|point| point.id == id)
            .ok_or("Unknown task point")
    }

    /// Derives the progress from all recorded fixes and targets the first
    /// unreached point.
    fn derive_progress(&mut self) {
        self.progress = TaskProgress::default();
        for segment in self.fixes.windows(2) {
            self.progress
                .advance(&self.route.points, segment[0], segment[1]);
        }
        self.target = self.first_unreached();
    }

    /// Returns the ID of the first unreached point, or `None` with fewer than two points or when all
    /// points are reached.
    ///
    /// This point is the target until the pilot selects another one.
    fn first_unreached(&self) -> Option<u32> {
        let points = &self.route.points;
        let point = points.get(self.progress.reached);
        point.filter(|_| points.len() >= 2).map(|point| point.id)
    }

    /// Returns the ID of the target when it comes from a selection of the pilot.
    ///
    /// Without a selection, the target is always the first unreached point. A selection of this point
    /// thus does not count as one.
    fn selected(&self) -> Option<u32> {
        let first_unreached = self.first_unreached();
        self.target.filter(|_| self.target != first_unreached)
    }

    /// Replaces the fixes with the samples of the restored recording and
    /// derives the progress.
    pub fn restore_recording<'a>(&mut self, samples: impl IntoIterator<Item = &'a Sample>) {
        self.fixes = samples
            .into_iter()
            .map(|sample| PositionReport {
                position: sample.position,
                utc: sample.utc,
            })
            .collect();
        self.derive_progress();
    }

    /// Removes the fixes and the progress of the flight, and targets the start.
    pub fn start_new_flight(&mut self) {
        self.fixes.clear();
        self.derive_progress();
    }

    /// Starts a new recording without fixes and progress. The start becomes the target, unless the
    /// pilot selected another point.
    pub fn start_recording(&mut self) {
        let selected = self.selected();
        self.fixes.clear();
        self.progress = TaskProgress::default();
        self.target = selected.or_else(|| self.first_unreached());
    }

    /// Observes a fix that the flight recorder records. Returns whether
    /// the fix reached the finish while the finish was the target.
    pub fn observe(&mut self, position: LatLon, utc: UtcInstant) -> bool {
        let fix = PositionReport { position, utc };
        let previous = self.fixes.last().copied();
        self.fixes.push(fix);
        let Some(previous) = previous else {
            return false;
        };
        self.progress.advance(&self.route.points, previous, fix);
        self.advance_target(previous, fix)
    }

    fn advance_target(&mut self, from: PositionReport, to: PositionReport) -> bool {
        let points = &self.route.points;
        let mut cursor = -1.;
        loop {
            let Some(index) = points
                .iter()
                .position(|point| Some(point.id) == self.target)
            else {
                return false;
            };
            let Some(fraction) = crossing(&points[index], from, to, index == 0, cursor) else {
                return false;
            };
            cursor = fraction;
            self.target = points.get(index + 1).map(|point| point.id);
            if self.target.is_none() {
                return true;
            }
        }
    }
}

impl TaskProgress {
    fn advance(&mut self, points: &[TaskPoint], from: PositionReport, to: PositionReport) {
        if points.len() < 2 {
            return;
        }
        let gap = (to.utc.unix_milliseconds() - from.utc.unix_milliseconds()) as f64;
        let mut cursor = -1.;
        while self.reached < points.len() {
            let start = (self.reached <= 1)
                .then(|| crossing(&points[0], from, to, true, cursor))
                .flatten();
            let entry = (self.reached >= 1)
                .then(|| crossing(&points[self.reached], from, to, false, cursor))
                .flatten();
            let (fraction, starts) = match (start, entry) {
                (Some(start), Some(entry)) if start < entry => (start, true),
                (_, Some(entry)) => (entry, false),
                (Some(start), None) => (start, true),
                (None, None) => return,
            };
            cursor = fraction;
            let time = TaskTime {
                unix_milliseconds: from.utc.unix_milliseconds() + (fraction * gap).round() as i64,
            };
            if starts {
                self.reached = 1;
                self.start = Some(time);
            } else {
                self.reached += 1;
                if self.reached == points.len() {
                    self.finish = Some(time);
                }
            }
        }
    }
}

/// Returns the fraction along the segment where it exits or enters the
/// cylinder of `point`, when the crossing is after `cursor`.
fn crossing(
    point: &TaskPoint,
    from: PositionReport,
    to: PositionReport,
    exit: bool,
    cursor: f64,
) -> Option<f64> {
    let center = point.target.position()?;
    let center = LatLon::from_degrees(center.latitude_degrees, center.longitude_degrees);
    let (entry, leave) = cylinder::crossings(from.position, to.position, center);
    (if exit { leave } else { entry }).filter(|fraction| *fraction > cursor + 1e-9)
}
