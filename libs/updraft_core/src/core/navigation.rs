//! The navigation target, the pinned targets, and the recent targets.

use super::Core;
use crate::input::{Input, Update};
use crate::time::Timestamp;

impl Core {
    pub(super) fn task_navigation(&self) -> crate::Navigation {
        let mut navigation = crate::Navigation::new(
            self.task
                .target()
                .cloned()
                .unwrap_or(crate::NavigationTarget::Task),
            &self.glide_snapshot(),
            None,
            None,
            self.navigation_at,
        );
        navigation.target = crate::NavigationTarget::Task;
        navigation
    }

    pub(super) fn navigation(&self) -> Option<crate::Navigation> {
        if self.navigation_target == Some(crate::NavigationTarget::Task) {
            return Some(self.task_navigation());
        }

        self.navigation_target.clone().map(|target| {
            let mut navigation = crate::Navigation::new(
                target,
                &self.glide_snapshot(),
                self.navigation_elevation,
                self.navigation_report.as_ref(),
                self.navigation_at,
            );
            navigation.resolve_traffic_name(&self.flarmnet);
            navigation
        })
    }

    fn remember_target(&mut self, target: crate::NavigationTarget) {
        if target == crate::NavigationTarget::Task {
            return;
        }
        self.recent_targets.retain(|other| !other.matches(&target));
        self.recent_targets.insert(0, target);
        self.recent_targets.truncate(30);
    }
}

impl Input for crate::SetNavigationTarget {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        if let Some(target) = &self.0
            && let Err(error) = target.validate()
        {
            return Update::empty().with_response(Err(error));
        }
        if self.0 == Some(crate::NavigationTarget::Task) && core.task.route().points.len() < 2 {
            return Update::empty().with_response(Err("A task needs two points"));
        }
        if core.navigation_target != self.0 {
            core.navigation_elevation = None;
            core.navigation_report = None;
        }
        if let Some(target) = &self.0 {
            core.remember_target(target.clone());
        }
        core.navigation_target = self.0;
        Update::empty().with_response(Ok(()))
    }
}

impl Input for crate::GetNavigationTarget {
    type Response = Option<crate::NavigationTarget>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.navigation_target.clone())
    }
}

impl Input for crate::RestoreNavigationTarget {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let target = self.0.filter(|target| {
            *target != crate::NavigationTarget::Task || core.task.target().is_some()
        });
        crate::SetNavigationTarget(target).apply_to(core, at)
    }
}

impl Input for crate::NavigationElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if let Some(target @ crate::NavigationTarget::MapPosition { .. }) = &core.navigation_target
            && target.position() == Some(self.position)
        {
            core.navigation_elevation = self.meters.filter(|meters| meters.is_finite());
        }
        Update::empty()
    }
}

impl Input for crate::PinTarget {
    type Response = Result<Vec<crate::SavedPinnedTarget>, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.pinned_targets.pin(self.0))
    }
}

impl Input for crate::UnpinTarget {
    type Response = Result<Vec<crate::SavedPinnedTarget>, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        if let Some(target) = core.pinned_targets.target(self.0) {
            core.remember_target(target);
        }
        Update::empty().with_response(Ok(core.pinned_targets.unpin(self.0)))
    }
}

impl Input for crate::RestorePinnedTargets {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.pinned_targets.restore(self.0))
    }
}

impl Input for crate::PinnedTargetElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.pinned_targets.set_elevation(self);
        Update::empty()
    }
}

impl Input for crate::GetRecentTargets {
    type Response = Vec<crate::NavigationTarget>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.recent_targets.clone())
    }
}

impl Input for crate::RestoreRecentTargets {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        for target in &self.0 {
            if let Err(error) = target.validate() {
                return Update::empty().with_response(Err(error));
            }
        }
        core.recent_targets.clear();
        for target in self.0.into_iter().rev() {
            core.remember_target(target);
        }
        Update::empty().with_response(Ok(()))
    }
}
