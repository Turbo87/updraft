//! Inputs that read, open, and change the ordered tasks.

use super::Core;
use crate::effect::Effect;
use crate::fix::UtcInstant;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::navigation::NavigationArrival;
use crate::task::{FlightConditions, RouteAhead, TaskCommand};
use crate::time::Timestamp;
use crate::topic::Topic;
use updraft_geo::LatLon;
use updraft_units::{Length, Speed};

impl Core {
    /// Clears the navigation target when it is the task and the task has no next point. This is so with fewer
    /// than two points and after the finish. Other navigation targets stay.
    pub(super) fn stop_task_navigation_without_next_point(&mut self) {
        let follows_task = self.navigation_target == Some(crate::NavigationTarget::Task);
        if follows_task && self.task.target().is_none() {
            self.navigation_target = None;
        }
    }

    /// Navigates to the task that the pilot opened, or stops task navigation when this task has no next
    /// point. Another navigation target stays.
    fn navigate_to_opened_task(&mut self) {
        let task = crate::NavigationTarget::Task;
        if self.navigation_target.as_ref().is_none_or(|it| *it == task) {
            self.navigation_target = self.task.target().map(|_| task);
        }
    }

    /// Returns the start that the app asks the pilot about, or `None` when it must not ask.
    ///
    /// The app asks only in flight and with the task as the target. A start during the launch is probably no
    /// start of the task. The pilot can still accept it with a selection of another point.
    pub(super) fn detected_start(&self) -> Option<crate::TaskTime> {
        let start = self.task.detected_start()?;
        let follows_task = self.navigation_target == Some(crate::NavigationTarget::Task);
        let utc = UtcInstant::from_unix_milliseconds(start.unix_milliseconds);
        let flight = self.flight_state.as_ref()?;
        (follows_task && flight.is_in_free_flight_since(utc)).then_some(start)
    }

    /// Returns the [route ahead](crate::task::TaskState::route_ahead) for the present conditions.
    pub(super) fn route_ahead(&self) -> Option<RouteAhead> {
        self.task.route_ahead(|| self.flight_conditions())
    }

    fn flight_conditions(&self) -> FlightConditions {
        let mac_cready = self.glide_performance.mac_cready.meters_per_second();
        // With the rounded value, MC and the targets of an AAT would move each other back and forth.
        let final_glide = self.final_glide_mac_cready;
        let mac_cready = final_glide.map_or(mac_cready, |it| it.meters_per_second);
        FlightConditions {
            polar: self.glide_polar,
            mac_cready: Speed::from_meters_per_second(mac_cready),
            arrival_reserve: Length::from_meters(self.settings.arrival_reserve.meters()),
            time_reserve: self.settings.time_reserve,
            is_in_flight: self.is_in_flight(),
        }
    }

    /// Sets the terrain elevation at the target of the next area, see [`TaskTargetElevation`].
    fn set_target_elevation(&mut self, elevation: TaskTargetElevation) {
        if let Some(route) = self.route_ahead() {
            self.task.set_target_elevation(elevation, &route);
        }
    }

    pub(super) fn task_values(&self) -> crate::TaskValues {
        let gps = self.gps.published();
        let position_stale = gps.map(|gps| gps.stale);
        let position = gps.map(|gps| LatLon::from(gps.position));
        let cache = &self.task_navigation_cache;
        let route = self.route_ahead();
        let route = route.as_ref();
        let way = position.zip(route);
        let remaining =
            way.and_then(|(from, route)| self.task.remaining_distance(from, route, cache));
        let remaining_distance = remaining.zip(position_stale);
        let above_height = self.task.above_maximum_start_height();
        let above_speed = self.task.above_maximum_start_speed();
        let below_minimum = self.task.below_minimum_finish_height();
        let places = self.task.route_in_flight(route).into_iter();
        crate::TaskValues {
            route: places.map(Into::into).collect(),
            manual_targets: self.task.manual_targets_ahead(),
            distance_meters: self.task.distance(route).map(Length::as_meters),
            remaining_distance: remaining_distance.map(|(distance, stale)| {
                crate::RemainingDistance {
                    meters: distance.as_meters(),
                    stale,
                }
            }),
            arrival: way
                .and_then(|(from, route)| self.task_arrival(&self.glide_snapshot(), from, route)),
            predicted_finish: route.and_then(|route| {
                let conditions = self.flight_conditions();
                self.task
                    .predicted_finish(position_stale, route, &conditions)
            }),
            last_start: self.task.last_start(),
            above_maximum_start_height_meters: above_height.map(Length::as_meters),
            above_maximum_start_speed_meters_per_second: above_speed
                .map(Speed::as_meters_per_second),
            below_minimum_finish_height_meters: below_minimum.map(Length::as_meters),
            timing: self
                .task
                .timing(position_stale, remaining, || self.aircraft.active_vne()),
        }
    }

    /// Returns [`TaskValues::arrival`](crate::TaskValues::arrival) for this position of the glider and this rest of the
    /// route. `glide` gives the altitude and the MacCready value.
    pub(super) fn task_arrival(
        &self,
        glide: &crate::GlideSnapshot,
        position: LatLon,
        route: &RouteAhead,
    ) -> Option<NavigationArrival> {
        let cache = &self.task_navigation_cache;
        let legs = self.task.remaining_legs(position, route, cache)?;
        let reserve = Length::from_meters(self.settings.arrival_reserve.meters());
        let arrival_altitude = self.task.arrival_altitude(reserve)?;
        let (altitude, stale) = glide.altitude_after(legs, Some(cache))?;
        Some(NavigationArrival {
            margin_meters: (altitude - arrival_altitude).as_meters(),
            stale,
        })
    }

    fn other_tasks_topic(&self) -> Effect {
        Effect::Emit(Topic::OtherTasks(self.task.others()))
    }

    /// Returns the update for the `result` of a change of the stored tasks. It publishes the tasks that are
    /// not open, but only after a success.
    fn stored_tasks_update(
        &self,
        result: Result<(), &'static str>,
    ) -> Update<Result<(), &'static str>> {
        let effects = result.is_ok().then(|| self.other_tasks_topic());
        Update {
            response: result,
            effects: effects.into_iter().collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GetTasks;

impl Sealed for GetTasks {}

impl Input for GetTasks {
    type Response = crate::Tasks;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.task.tasks())
    }
}

/// Opens a task, which closes the one that was open. The input fails when there is no task with this
/// ID.
///
/// The opened task becomes the navigation target, unless the pilot flies to another one.
#[derive(Clone, Copy, Debug)]
pub struct OpenTask(pub crate::TaskId);

impl Sealed for OpenTask {}

impl Input for OpenTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        if self.0 == core.task.route().id {
            return Update::empty().with_response(Ok(()));
        }
        let utc = core.device_utc_at(at);
        let result = core.task.open(self.0, utc);
        if result.is_ok() {
            core.navigate_to_opened_task();
        }
        core.stored_tasks_update(result)
    }
}

/// Opens an empty task with this new ID and with the rule set and the minimum time of the open task. It has no
/// limits for the start and the finish, such as a
/// [maximum start height](crate::TaskRules::maximum_start_height_meters).
///
/// This stops task navigation. Another navigation target stays.
#[derive(Clone, Copy, Debug)]
pub struct OpenNewTask(pub crate::TaskId);

impl Sealed for OpenNewTask {}

impl Input for OpenNewTask {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task.open_new(self.0);
        core.navigate_to_opened_task();
        Update {
            response: (),
            effects: vec![core.other_tasks_topic()],
        }
    }
}

/// Opens a copy of a task, which can be the open one. The input fails when there is no task with a point
/// and with this ID.
///
/// The copy becomes the navigation target, unless the pilot flies to another one.
#[derive(Clone, Copy, Debug)]
pub struct CopyTask {
    pub id: crate::TaskId,
    /// The new ID of the copy.
    pub copy_id: crate::TaskId,
}

impl Sealed for CopyTask {}

impl Input for CopyTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let utc = core.device_utc_at(at);
        let result = core.task.copy(self.id, self.copy_id, utc);
        if result.is_ok() {
            core.navigate_to_opened_task();
        }
        core.stored_tasks_update(result)
    }
}

/// Opens a copy with this new ID of the [task at takeoff](crate::PublishedTask::at_takeoff). The input fails
/// when there is no such task.
///
/// This has the same effect as [`CopyTask`]. The task at takeoff stays, and so does the task that was open.
#[derive(Clone, Copy, Debug)]
pub struct CopyTaskAtTakeoff(pub crate::TaskId);

impl Sealed for CopyTaskAtTakeoff {}

impl Input for CopyTaskAtTakeoff {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let utc = core.device_utc_at(at);
        let result = core.task.copy_at_takeoff(self.0, utc);
        if result.is_ok() {
            core.navigate_to_opened_task();
        }
        core.stored_tasks_update(result)
    }
}

/// Changes or removes the name of a task, which can be the open one. The input fails when there is no
/// task with this ID.
#[derive(Clone, Debug)]
pub struct RenameTask {
    pub id: crate::TaskId,
    pub name: Option<crate::TaskName>,
}

impl Sealed for RenameTask {}

impl Input for RenameTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let result = core.task.rename(self.id, self.name);
        core.stored_tasks_update(result)
    }
}

/// Removes a task. The input fails when there is no task with a point and with this ID.
///
/// After the removal of the open task, an empty one opens as after [`OpenNewTask`]. This stops task navigation,
/// but another navigation target stays. The removal of another task does not change the navigation.
/// [`UndoTaskRemoval`] brings the task back.
#[derive(Clone, Copy, Debug)]
pub struct RemoveTask {
    pub id: crate::TaskId,
    /// The new ID of the empty task that opens after the removal of the open one.
    pub empty_id: crate::TaskId,
}

impl Sealed for RemoveTask {}

impl Input for RemoveTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let was_open = self.id == core.task.route().id;
        let result = core.task.remove(self.id, self.empty_id);
        if was_open && result.is_ok() {
            core.navigate_to_opened_task();
        }
        core.stored_tasks_update(result)
    }
}

/// Brings a task back that [`RemoveTask`] removed. The input fails when there is no such task.
///
/// The task is not open, also when it was open before the removal, so this does not change the navigation.
/// The core keeps the removed tasks only until the app stops.
#[derive(Clone, Copy, Debug)]
pub struct UndoTaskRemoval(pub crate::TaskId);

impl Sealed for UndoTaskRemoval {}

impl Input for UndoTaskRemoval {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let result = core.task.undo_removal(self.0);
        core.stored_tasks_update(result)
    }
}

/// Changes the open task. The input fails when `task_id` is the ID of another task.
///
/// [`TaskCommand::Select`] makes the task the navigation target. Without another target,
/// [`TaskCommand::MakeNext`] and a change that takes the task from fewer than two points to at least two
/// also do this.
#[derive(Clone, Debug)]
pub struct ChangeTask {
    task_id: crate::TaskId,
    command: TaskCommand,
}

impl ChangeTask {
    pub fn new(task_id: crate::TaskId, command: TaskCommand) -> Self {
        Self { task_id, command }
    }
}

impl Sealed for ChangeTask {}

impl Input for ChangeTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        if self.task_id != core.task.route().id {
            return Update::empty().with_response(Err("The task is not open"));
        }
        let selects_task = matches!(self.command, TaskCommand::Select { .. });
        let makes_next = matches!(self.command, TaskCommand::MakeNext { .. });
        let had_two_points = core.task.route().points.len() >= 2;
        let utc = core.device_utc_at(at);
        if let Err(error) = core.task.change(self.command, utc) {
            return Update::empty().with_response(Err(error));
        }
        // The task has a target only with at least two points, and not after the finish.
        let is_new = !had_two_points && core.task.target().is_some();
        if selects_task || ((is_new || makes_next) && core.navigation_target.is_none()) {
            core.navigation_target = Some(crate::NavigationTarget::Task);
        }
        core.stop_task_navigation_without_next_point();
        Update::empty().with_response(Ok(()))
    }
}

/// Calculates the values for the target of an AAT area at another place, such as the place below the finger of the
/// pilot. This has no effect on the task or on the published topics.
///
/// The position follows the rules of [`TaskCommand::SetTarget`], and the input fails for the same reasons. It also fails
/// when `task_id` is the ID of another task than the open one.
#[derive(Clone, Copy, Debug)]
pub struct PreviewTarget {
    task_id: crate::TaskId,
    id: u32,
    position: crate::LatLon,
    elevation: Option<TaskTargetElevation>,
}

impl PreviewTarget {
    pub fn new(task_id: crate::TaskId, id: u32, position: crate::LatLon) -> Self {
        Self {
            task_id,
            id,
            position,
            elevation: None,
        }
    }

    /// Sets the terrain elevation for the arrival height at the target of the next area. Without it, the last elevation
    /// counts. It has the same rules as the input [`TaskTargetElevation`].
    pub fn with_elevation(self, elevation: TaskTargetElevation) -> Self {
        Self {
            elevation: Some(elevation),
            ..self
        }
    }
}

impl Sealed for PreviewTarget {}

impl Input for PreviewTarget {
    type Response = Result<crate::TargetPreview, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        if self.task_id != core.task.route().id {
            return Update::empty().with_response(Err("The task is not open"));
        }
        let replaced = core.task.begin_target_preview(self.id, self.position);
        let preview = replaced.map(|replaced| {
            if let Some(elevation) = self.elevation {
                core.set_target_elevation(elevation);
            }
            let preview = crate::TargetPreview {
                task_values: core.task_values(),
                navigation: core.navigation(),
            };
            core.task.end_target_preview(replaced);
            preview
        });
        Update::empty().with_response(preview)
    }
}

/// Replaces all tasks with the stored ones.
///
/// Send this after [`RestoreRecording`](crate::RestoreRecording). The stored task at the takeoff stays
/// only when the restored recording ends in flight.
#[derive(Clone, Debug)]
pub struct RestoreTasks(pub crate::Tasks);

impl Sealed for RestoreTasks {}

impl Input for RestoreTasks {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task.restore(self.0);
        if !core.is_in_flight() {
            core.task.forget_takeoff();
        }
        core.stop_task_navigation_without_next_point();
        Update {
            response: (),
            effects: vec![core.other_tasks_topic()],
        }
    }
}

/// Replaces the actions of the pilot in the open task after a replay went back and played the flight
/// again.
///
/// `actions` are those from before this. The ones after the last recorded fix are dropped, because they
/// belong to a later part of the flight.
#[derive(Clone, Debug)]
pub struct RestoreTaskActions(pub Vec<crate::TaskAction>);

impl Sealed for RestoreTaskActions {}

impl Input for RestoreTaskActions {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task.restore_actions(self.0);
        core.restore_final_glide_mac_cready();
        Update::empty()
    }
}

/// The terrain elevation at the position of a task point.
///
/// A free point keeps its first elevation. A waypoint uses the latest one, but only when its own
/// elevation [may be unknown](crate::NavigationTarget::uses_terrain). This input has no effect when
/// the point does not [need an elevation](crate::TaskPoint::needs_elevation), or when it is not at
/// `position` any more.
#[derive(Clone, Copy, Debug)]
pub struct TaskPointElevation {
    pub id: u32,
    pub position: crate::LatLon,
    /// The elevation above MSL, or `None` without terrain data.
    pub meters: Option<f64>,
}

impl Sealed for TaskPointElevation {}

impl Input for TaskPointElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task.set_elevation(self);
        Update::empty()
    }
}

/// The terrain elevation at the target of the next area of an AAT.
///
/// This input has no effect when task navigation does not go to `position` any more, and when the target is at the center
/// of the area, which has the elevation of the task point. The last elevation counts until the answer for a new position,
/// because the target can move with each fix.
#[derive(Clone, Copy, Debug)]
pub struct TaskTargetElevation {
    pub position: crate::LatLon,
    /// The elevation above MSL, or `None` without terrain data.
    pub meters: Option<f64>,
}

impl Sealed for TaskTargetElevation {}

impl Input for TaskTargetElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.set_target_elevation(self);
        Update::empty()
    }
}

#[derive(Clone, Debug)]
pub struct SetTaskSaveFailed(pub bool);

impl Sealed for SetTaskSaveFailed {}

impl Input for SetTaskSaveFailed {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task_save_failed = self.0;
        Update {
            response: (),
            effects: vec![Effect::Emit(Topic::TaskSaveFailed(self.0))],
        }
    }
}
