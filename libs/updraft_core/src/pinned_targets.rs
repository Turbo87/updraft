use crate::navigation_cache::NavigationCache;
use crate::{GlideSnapshot, Navigation, NavigationTarget, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPinnedTarget {
    pub id: u32,
    pub target: NavigationTarget,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PinnedTarget {
    pub id: u32,
    pub navigation: Navigation,
    pub primary: bool,
}

#[derive(Debug, Default)]
pub struct PinnedTargets {
    targets: Vec<PinState>,
    next_id: u32,
}

#[derive(Debug)]
struct PinState {
    saved: SavedPinnedTarget,
    elevation: Option<f64>,
    report: Option<(crate::PublishedTrafficTarget, Timestamp)>,
    navigation_cache: NavigationCache,
}

impl PinState {
    fn new(saved: SavedPinnedTarget) -> Self {
        Self {
            saved,
            elevation: None,
            report: None,
            navigation_cache: NavigationCache::default(),
        }
    }
}

impl PinnedTargets {
    /// Replaces the pins with the valid ones of a stored list.
    ///
    /// This leaves out pins with an invalid target, a target or an ID that another pin has, or
    /// the highest possible ID, which leaves no ID for the next pin.
    pub fn restore(&mut self, targets: Vec<SavedPinnedTarget>) {
        self.targets.clear();
        for pin in targets {
            let is_used = self
                .targets
                .iter()
                .any(|other| other.saved.id == pin.id || other.saved.target.matches(&pin.target));
            let after = pin.id.checked_add(1).filter(|_| !is_used);
            let next_id = pin
                .target
                .validate()
                .and(after.ok_or("Invalid or duplicate ID or target"));
            match next_id {
                Ok(next_id) => {
                    self.next_id = self.next_id.max(next_id);
                    self.targets.push(PinState::new(pin));
                }
                Err(error) => {
                    tracing::warn!(id = pin.id, error, "Ignored an invalid pinned target")
                }
            }
        }
    }

    /// Returns the same pins without their elevations and traffic reports. Both values give the
    /// next new pin the same ID.
    pub fn without_reports(&self) -> Self {
        Self {
            targets: self.saved().into_iter().map(PinState::new).collect(),
            next_id: self.next_id,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    pub fn pin(
        &mut self,
        target: NavigationTarget,
    ) -> Result<Vec<SavedPinnedTarget>, &'static str> {
        target.validate()?;
        if !self
            .targets
            .iter()
            .any(|pin| pin.saved.target.matches(&target))
        {
            let id = self.next_id;
            self.next_id = id.checked_add(1).ok_or("Pinned target IDs exhausted")?;
            self.targets
                .push(PinState::new(SavedPinnedTarget { id, target }));
        }
        Ok(self.saved())
    }

    pub fn target(&self, id: u32) -> Option<NavigationTarget> {
        self.targets
            .iter()
            .find(|pin| pin.saved.id == id)
            .map(|pin| pin.saved.target.clone())
    }

    pub fn unpin(&mut self, id: u32) -> Vec<SavedPinnedTarget> {
        self.targets.retain(|pin| pin.saved.id != id);
        self.saved()
    }

    pub fn saved(&self) -> Vec<SavedPinnedTarget> {
        self.targets.iter().map(|pin| pin.saved.clone()).collect()
    }

    pub fn report(
        &self,
        target: &NavigationTarget,
    ) -> Option<(crate::PublishedTrafficTarget, Timestamp)> {
        self.targets
            .iter()
            .find(|pin| pin.saved.target.matches(target))
            .and_then(|pin| pin.report.clone())
    }

    pub fn remember_report(
        &mut self,
        target: &NavigationTarget,
        report: &(crate::PublishedTrafficTarget, Timestamp),
    ) {
        for pin in &mut self.targets {
            if pin.report.is_none() && pin.saved.target.matches(target) {
                pin.report = Some(report.clone());
            }
        }
    }

    /// Replaces the identity in the last reports of a traffic target.
    pub fn set_report_identity(
        &mut self,
        target: &NavigationTarget,
        identity: crate::TrafficIdentity,
    ) {
        for pin in &mut self.targets {
            if pin.saved.target.matches(target)
                && let Some((report, _)) = &mut pin.report
            {
                report.identity = identity.clone();
            }
        }
    }

    pub fn update_reports(
        &mut self,
        traffic: &crate::TrafficState,
        flarmnet: &updraft_flarmnet::FlarmnetDatabase,
        at: Timestamp,
    ) {
        for pin in &mut self.targets {
            if let NavigationTarget::Traffic { id } = pin.saved.target
                && let Some(report) = traffic.navigation_observation(id, flarmnet, at)
            {
                pin.report = Some(report);
            }
        }
    }

    pub fn set_elevation(&mut self, update: crate::PinnedTargetElevation) {
        if let Some(pin) = self
            .targets
            .iter_mut()
            .find(|pin| pin.saved.id == update.id)
            && matches!(pin.saved.target, NavigationTarget::MapPosition { .. })
            && pin.saved.target.position() == Some(update.position)
        {
            pin.elevation = update.meters.filter(|meters| meters.is_finite());
        }
    }

    pub fn published(
        &self,
        glide: &GlideSnapshot,
        primary: Option<&NavigationTarget>,
        at: Timestamp,
    ) -> Vec<PinnedTarget> {
        self.targets
            .iter()
            .map(|pin| PinnedTarget {
                id: pin.saved.id,
                primary: primary.is_some_and(|target| target.matches(&pin.saved.target)),
                navigation: Navigation::new(
                    pin.saved.target.clone(),
                    glide,
                    pin.elevation,
                    pin.report.as_ref(),
                    at,
                    &pin.navigation_cache,
                ),
            })
            .collect()
    }
}
