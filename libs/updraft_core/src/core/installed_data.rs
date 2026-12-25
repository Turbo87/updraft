//! Inputs that read and replace the airspace, the waypoints, and the traffic identity records.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::traffic::TrafficUpdate;
use crate::{AirspaceSnapshot, WaypointCatalog, WaypointSnapshot};
use std::sync::Arc;
use updraft_flarmnet::FlarmnetDatabase;

/// Requests the catalog and its generation without copying geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetAirspaceSnapshot;

impl Sealed for GetAirspaceSnapshot {}

impl Input for GetAirspaceSnapshot {
    type Response = AirspaceSnapshot;

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.airspace.snapshot())
    }
}

/// Replaces the source catalog after a durable file change.
#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceAirspaceCatalog(pub Arc<crate::AirspaceCatalog>);

impl Sealed for ReplaceAirspaceCatalog {}

impl Input for ReplaceAirspaceCatalog {
    type Response = ();

    fn apply_to(self, core: &mut Core, _at: Timestamp) -> Update<Self::Response> {
        let status = core.airspace.replace(self.0);
        Update::effects(vec![Effect::emit(Topic::Airspace(status))])
    }
}

/// Returns a shared waypoint collection without cloning waypoint records.
#[derive(Clone, Copy, Debug)]
pub struct GetWaypointCatalog;

impl Sealed for GetWaypointCatalog {}

impl Input for GetWaypointCatalog {
    type Response = Arc<WaypointCatalog>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.waypoints.clone())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GetWaypointSnapshot;

impl Sealed for GetWaypointSnapshot {}

impl Input for GetWaypointSnapshot {
    type Response = WaypointSnapshot;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(WaypointSnapshot {
            generation: core.waypoint_generation,
            catalog: core.waypoints.clone(),
        })
    }
}

/// Replaces the immutable collection after a durable source mutation.
#[derive(Clone, Debug)]
pub struct ReplaceWaypointCatalog(pub Arc<crate::WaypointCatalog>);

impl Sealed for ReplaceWaypointCatalog {}

impl Input for ReplaceWaypointCatalog {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.waypoints = self.0;
        core.waypoint_generation += 1;
        let status = core.waypoints.status(core.waypoint_generation);
        Update::effects(vec![Effect::emit(Topic::Waypoints(status))])
    }
}

/// Returns the traffic identity records without a copy.
#[derive(Clone, Copy, Debug)]
pub struct GetFlarmnetDatabase;

impl Sealed for GetFlarmnetDatabase {}

impl Input for GetFlarmnetDatabase {
    type Response = Arc<FlarmnetDatabase>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        Update::empty().with_response(core.flarmnet.clone())
    }
}

/// Replaces traffic identity records without changing observation timestamps.
#[derive(Clone, Debug)]
pub struct ReplaceFlarmnetDatabase(pub Arc<updraft_flarmnet::FlarmnetDatabase>);

impl Sealed for ReplaceFlarmnetDatabase {}

impl Input for ReplaceFlarmnetDatabase {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        let before = core.traffic.published_targets(&core.flarmnet, at);
        core.flarmnet = self.0;
        core.update_recent_names(|_| true);
        let after = core.traffic.published_targets(&core.flarmnet, at);
        if before == after {
            return Update::empty();
        }
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(after));
        Update::effects(vec![Effect::emit(topic)])
    }
}
