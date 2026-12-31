//! The navigation target, the pinned targets, and the recent targets.

use super::Core;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::traffic::TrafficTargetId;

impl Core {
    pub(super) fn task_navigation(&self) -> crate::Navigation {
        let (target, terrain_elevation) = match self.task.target() {
            Some(point) => self.task_target(point),
            None => (crate::NavigationTarget::Task, None),
        };
        let mut navigation = crate::Navigation::new(
            target,
            &self.glide_snapshot(),
            terrain_elevation,
            None,
            self.navigation_at,
            &self.task_navigation_cache,
        );
        navigation.target = crate::NavigationTarget::Task;
        navigation
    }

    /// Returns where the task navigation goes when `point` is the next one, with the terrain elevation there.
    fn task_target(&self, point: &crate::TaskPoint) -> (crate::NavigationTarget, Option<f64>) {
        match self.task.moved_target() {
            Some(position) => {
                let target = crate::NavigationTarget::MapPosition {
                    latitude_degrees: position.latitude().as_degrees(),
                    longitude_degrees: position.longitude().as_degrees(),
                };
                (target, None)
            }
            None => (point.target.clone(), self.task.terrain_elevation(point)),
        }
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
                &self.navigation_cache,
            );
            navigation.resolve_traffic_name(&self.traffic, &self.flarmnet);
            navigation
        })
    }

    pub(super) fn remember_target(&mut self, target: crate::NavigationTarget) {
        if target == crate::NavigationTarget::Task {
            return;
        }
        let recent = crate::RecentTarget {
            traffic_name: target.traffic_name(&self.traffic, &self.flarmnet),
            target,
        };
        let recents = &mut self.recent_targets;
        recents.retain(|other| !other.target.matches(&recent.target));
        recents.insert(0, recent);
        recents.truncate(30);
    }

    /// Updates the names of the recent traffic targets for which `has_new_name` returns `true`.
    ///
    /// Call it after each change of a name source. A lookup of all names for each input would make
    /// a seek in a replay too slow.
    pub(super) fn update_recent_names(&mut self, has_new_name: impl Fn(TrafficTargetId) -> bool) {
        for recent in &mut self.recent_targets {
            if let crate::NavigationTarget::Traffic { id } = recent.target
                && has_new_name(id)
            {
                recent.traffic_name = recent.target.traffic_name(&self.traffic, &self.flarmnet);
            }
        }
    }

    /// Updates the identity in the last reports of a navigation target and its pins.
    ///
    /// Call it after an edit, because a target that left the traffic gets no new report.
    pub(super) fn update_report_identities(&mut self, id: TrafficTargetId) {
        let target = crate::NavigationTarget::Traffic { id };
        let identity = self.traffic.last_known_identity(id, &self.flarmnet);
        if self.navigation_target.as_ref() == Some(&target)
            && let Some((report, _)) = &mut self.navigation_report
        {
            report.identity = identity.clone();
        }
        self.pinned_targets.set_report_identity(&target, identity);
    }
}

#[derive(Clone, Debug)]
pub struct SetNavigationTarget(pub Option<crate::NavigationTarget>);

impl Sealed for SetNavigationTarget {}

impl Input for SetNavigationTarget {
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
        let position = |target: &Option<crate::NavigationTarget>| target.as_ref()?.position();
        // The shell looks up the terrain only at new positions.
        if position(&core.navigation_target) != position(&self.0) {
            core.navigation_elevation = None;
        }
        if core.navigation_target != self.0 {
            core.navigation_report = None;
        }
        if let Some(target) = &self.0 {
            core.remember_target(target.clone());
        }
        core.navigation_target = self.0;
        Update::empty().with_response(Ok(()))
    }
}

#[derive(Clone, Debug)]
pub struct GetNavigationTarget;

impl Sealed for GetNavigationTarget {}

impl Input for GetNavigationTarget {
    type Response = Option<crate::NavigationTarget>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.navigation_target.clone())
    }
}

#[derive(Clone, Debug)]
pub struct RestoreNavigationTarget(pub Option<crate::NavigationTarget>);

impl Sealed for RestoreNavigationTarget {}

impl Input for RestoreNavigationTarget {
    type Response = Result<(), &'static str>;
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let target = self.0.filter(|target| {
            *target != crate::NavigationTarget::Task || core.task.target().is_some()
        });
        crate::SetNavigationTarget(target).apply_to(core, at)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NavigationElevation {
    pub position: crate::LatLon,
    pub meters: Option<f64>,
}

impl Sealed for NavigationElevation {}

impl Input for NavigationElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        if let Some(target) = &core.navigation_target
            && target.uses_terrain()
            && target.position() == Some(self.position)
        {
            core.navigation_elevation = self.meters.filter(|meters| meters.is_finite());
        }
        Update::empty()
    }
}

#[derive(Clone, Debug)]
pub struct PinTarget(pub crate::NavigationTarget);

impl Sealed for PinTarget {}

impl Input for PinTarget {
    type Response = Result<Vec<crate::SavedPinnedTarget>, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.pinned_targets.pin(self.0))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UnpinTarget(pub u32);

impl Sealed for UnpinTarget {}

impl Input for UnpinTarget {
    type Response = Result<Vec<crate::SavedPinnedTarget>, &'static str>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        if let Some(target) = core.pinned_targets.target(self.0) {
            core.remember_target(target);
        }
        Update::empty().with_response(Ok(core.pinned_targets.unpin(self.0)))
    }
}

#[derive(Clone, Debug)]
pub struct RestorePinnedTargets(pub Vec<crate::SavedPinnedTarget>);

impl Sealed for RestorePinnedTargets {}

impl Input for RestorePinnedTargets {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.pinned_targets.restore(self.0);
        Update::empty()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PinnedTargetElevation {
    pub id: u32,
    pub position: crate::LatLon,
    pub meters: Option<f64>,
}

impl Sealed for PinnedTargetElevation {}

impl Input for PinnedTargetElevation {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.pinned_targets.set_elevation(self);
        Update::empty()
    }
}

#[derive(Clone, Debug)]
pub struct GetRecentTargets;

impl Sealed for GetRecentTargets {}

impl Input for GetRecentTargets {
    type Response = Vec<crate::NavigationTarget>;
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let targets = core.recent_targets.iter().map(|it| it.target.clone());
        Update::empty().with_response(targets.collect())
    }
}

#[derive(Clone, Debug)]
pub struct RestoreRecentTargets(pub Vec<crate::NavigationTarget>);

impl Sealed for RestoreRecentTargets {}

impl Input for RestoreRecentTargets {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.recent_targets.clear();
        for target in self.0.into_iter().rev() {
            match target.validate() {
                Ok(()) => core.remember_target(target),
                Err(error) => tracing::warn!(error, "Ignored an invalid recent target"),
            }
        }
        Update::empty()
    }
}
