//! Inputs that read and change the ordered task.

use super::Core;
use crate::effect::Effect;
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

impl Input for crate::GetTask {
    type Response = crate::PublishedTask;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.task.snapshot())
    }
}

impl Input for crate::ChangeTask {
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

impl Input for crate::RestoreTask {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let response = core.task.restore(self.0);
        core.stop_task_navigation_below_two_points();
        Update::empty().with_response(response)
    }
}

impl Input for crate::SetTaskSaveFailed {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.task_save_failed = self.0;
        Update {
            response: (),
            effects: vec![Effect::Emit(Topic::TaskSaveFailed(self.0))],
        }
    }
}
