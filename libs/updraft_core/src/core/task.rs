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

#[derive(Clone, Debug)]
pub struct ChangeTask(pub crate::TaskCommand);

impl Sealed for ChangeTask {}

impl Input for ChangeTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let select = matches!(self.0, crate::TaskCommand::Select { .. });
        if let Err(error) = core.task.change(self.0) {
            return Update::empty().with_response(Err(error));
        }
        if select {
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
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let response = core.task.restore(self.0);
        core.stop_task_navigation_below_two_points();
        Update::empty().with_response(response)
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
