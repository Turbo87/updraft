//! Inputs that read and change the ordered task.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;

impl Core {
    /// Clears the navigation target when it is the task and the route has
    /// fewer than two points. Other navigation targets stay.
    pub(super) fn stop_task_navigation_below_two_points(&mut self) {
        let follows_task = self.navigation_target == Some(crate::NavigationTarget::Task);
        if follows_task && self.task.route().points.len() < 2 {
            self.navigation_target = None;
        }
    }
}

#[derive(Clone, Debug)]
pub struct GetTask;

impl Sealed for GetTask {}

impl Input for GetTask {
    type Response = crate::PublishedTask;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.task.snapshot())
    }
}

/// Changes the open task. The input fails when `task_id` is the ID of another task.
///
/// The task becomes the navigation target when the pilot selects one of its points. Without another
/// target, it also becomes the target when a change takes it from fewer than two points to at least
/// two.
#[derive(Clone, Debug)]
pub struct ChangeTask {
    task_id: crate::TaskId,
    command: crate::TaskCommand,
}

impl ChangeTask {
    pub fn new(task_id: crate::TaskId, command: crate::TaskCommand) -> Self {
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
        let select = matches!(self.command, crate::TaskCommand::Select { .. });
        let had_two_points = core.task.route().points.len() >= 2;
        let utc = core.device_utc_at(at);
        if let Err(error) = core.task.change(self.command, utc) {
            return Update::empty().with_response(Err(error));
        }
        // The task has a target only with at least two points, and only until all are reached.
        let is_new = !had_two_points && core.task.target().is_some();
        if select || (is_new && core.navigation_target.is_none()) {
            core.navigation_target = Some(crate::NavigationTarget::Task);
        }
        core.stop_task_navigation_below_two_points();
        Update::empty().with_response(Ok(()))
    }
}

#[derive(Clone, Debug)]
pub struct RestoreTask(pub crate::Task);

impl Sealed for RestoreTask {}

impl Input for RestoreTask {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task.restore(self.0);
        core.stop_task_navigation_below_two_points();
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
