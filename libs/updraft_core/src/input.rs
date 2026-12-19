use crate::Core;
use crate::connection::{ConnectionSpec, ConnectionState, ExternalDeviceId};
use crate::effect::Effect;
use crate::fix::Fix;
use crate::settings::{Locale, UnitSettings};
use crate::time::Timestamp;
use serde::Deserialize;
use std::sync::Arc;

mod private {
    pub trait Sealed {}
}

pub trait Input: private::Sealed + Send + 'static {
    type Response: Send + 'static;

    #[doc(hidden)]
    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Update<R> {
    pub effects: Vec<Effect>,
    pub response: R,
}

/// Requests the catalog and its generation without copying geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetAirspaceSnapshot;

impl Update<()> {
    pub fn empty() -> Self {
        Self::effects(Vec::new())
    }

    pub fn effects(effects: Vec<Effect>) -> Self {
        Self {
            effects,
            response: (),
        }
    }

    pub fn with_response<R>(self, response: R) -> Update<R> {
        Update {
            effects: self.effects,
            response,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtcTick {
    pub utc: crate::UtcInstant,
}

impl UtcTick {
    pub const fn new(utc: crate::UtcInstant) -> Self {
        Self { utc }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bytes {
    pub device_id: ExternalDeviceId,
    pub data: Vec<u8>,
}

impl Bytes {
    pub fn new(device_id: ExternalDeviceId, data: impl Into<Vec<u8>>) -> Self {
        Self {
            device_id,
            data: data.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConnectionChanged {
    pub device_id: ExternalDeviceId,
    pub state: ConnectionState,
}

impl ConnectionChanged {
    pub fn new(device_id: ExternalDeviceId, state: ConnectionState) -> Self {
        Self { device_id, state }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InternalGps {
    pub fix: Fix,
}

impl InternalGps {
    pub fn new(fix: Fix) -> Self {
        Self { fix }
    }
}

/// The OGN reports of one server response.
#[derive(Clone, Debug, PartialEq)]
pub struct OgnTraffic {
    /// The time of the response on the clock of the server.
    ///
    /// The core derives the age of each position from it, because the clock of the device can
    /// be wrong.
    pub server_utc: crate::UtcInstant,
    pub reports: Vec<crate::OgnReport>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ChangeSetting {
    Locale {
        locale: Locale,
    },
    Units {
        units: UnitSettings,
    },
    ArrivalReserve {
        reserve: crate::ArrivalReserve,
    },
    ClimbAverageMethod {
        method: crate::ClimbAverageMethod,
    },
    HillshadeDirection {
        direction: crate::HillshadeDirection,
    },
    TrailColorMode {
        mode: crate::TrailColorMode,
    },
    TrailLength {
        length: crate::TrailLength,
    },
    TrailDriftCompensation {
        enabled: bool,
    },
    RelativeAltitudeDistance {
        distance: crate::RelativeAltitudeDistance,
    },
    TrafficTrailMode {
        mode: crate::TrafficTrailMode,
    },
    OgnTraffic {
        enabled: bool,
    },
    OwnshipDeadReckoning {
        enabled: bool,
    },
    DebugRecording {
        enabled: bool,
    },
}

/// Adds an aircraft to the end of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct AddAircraft {
    pub aircraft: crate::Aircraft,
    /// The configuration of the new aircraft that becomes active, or `None` to
    /// keep the active aircraft.
    pub fly: Option<crate::AircraftConfigurationId>,
}

/// Adds a configuration to the end of the list of an aircraft. The active
/// configuration stays the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddAircraftConfiguration {
    pub aircraft_id: crate::AircraftId,
    /// The ID of the new configuration.
    pub configuration_id: crate::AircraftConfigurationId,
    pub name: String,
    pub source: crate::AircraftConfigurationSource,
}

/// Makes a configuration of an aircraft the active one. The bugs stay the same.
/// [`Water::reduced_to_fit()`] limits the water to the new tanks, and
/// [`Load::reduced_to_fit()`] limits the persons to the new seats.
///
/// [`Water::reduced_to_fit()`]: crate::Water::reduced_to_fit
/// [`Load::reduced_to_fit()`]: crate::Load::reduced_to_fit
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectAircraft {
    pub aircraft_id: crate::AircraftId,
    pub configuration_id: crate::AircraftConfigurationId,
}

/// Changes one value of an aircraft.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeAircraft {
    pub aircraft_id: crate::AircraftId,
    pub change: crate::AircraftChange,
}

/// Removes an aircraft with all its configurations. The active aircraft cannot
/// be removed, so one aircraft always remains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoveAircraft {
    pub aircraft_id: crate::AircraftId,
}

/// Removes a configuration of an aircraft. The active configuration and the last
/// one of an aircraft cannot be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RemoveAircraftConfiguration {
    pub aircraft_id: crate::AircraftId,
    pub configuration_id: crate::AircraftConfigurationId,
}

/// Changes one value of a pilot.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangePilot {
    pub pilot_id: crate::PilotId,
    pub change: crate::PilotChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetFlarmPositionCorrection {
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetEnergyCompensation {
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetMacCready {
    pub mac_cready: crate::MacCready,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetBugs {
    pub bugs: crate::Bugs,
}

/// Changes the second person or the baggage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChangeLoad {
    pub change: crate::LoadChange,
}

/// Changes the water in all tanks together, see [`Water::with_total()`].
///
/// [`Water::with_total()`]: crate::Water::with_total
#[derive(Clone, Debug, PartialEq)]
pub struct SetWater {
    pub total: crate::WaterAmount,
    /// The water that gives the ratio between the tanks. During a drag, this is the
    /// water at the start of the drag. A drag to empty or full tanks and back then
    /// keeps the ratio.
    pub start: crate::Water,
}

/// Changes the water in one tank, up to its capacity.
///
/// Nothing changes if the active configuration has no tank with this name.
#[derive(Clone, Debug, PartialEq)]
pub struct SetTankWater {
    pub tank: String,
    pub amount: crate::WaterAmount,
}

/// Starts or stops the estimated dump of the water in flight.
///
/// A dump reduces the water in each tank of the active configuration that has a dump
/// time. It ends when the last of these tanks is empty, and when another aircraft
/// becomes active. It does not start if all these tanks are empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetWaterDump {
    pub running: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetQnh {
    pub qnh: crate::Qnh,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddExternalDevice {
    pub spec: ConnectionSpec,
}

impl AddExternalDevice {
    pub fn new(spec: ConnectionSpec) -> Self {
        Self { spec }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeleteExternalDevice {
    pub device_id: ExternalDeviceId,
}

impl DeleteExternalDevice {
    pub fn new(device_id: ExternalDeviceId) -> Self {
        Self { device_id }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReorderExternalDevices {
    pub order: Vec<ExternalDeviceId>,
}

impl ReorderExternalDevices {
    pub fn new(order: impl Into<Vec<ExternalDeviceId>>) -> Self {
        Self {
            order: order.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditExternalDevice {
    pub device_id: ExternalDeviceId,
    pub spec: ConnectionSpec,
}

impl EditExternalDevice {
    pub fn new(device_id: ExternalDeviceId, spec: ConnectionSpec) -> Self {
        Self { device_id, spec }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetExternalDeviceEnabled {
    pub device_id: ExternalDeviceId,
    pub enabled: bool,
}

impl SetExternalDeviceEnabled {
    pub fn enabled(device_id: ExternalDeviceId) -> Self {
        Self {
            device_id,
            enabled: true,
        }
    }

    pub fn disabled(device_id: ExternalDeviceId) -> Self {
        Self {
            device_id,
            enabled: false,
        }
    }
}

impl private::Sealed for Start {}
impl private::Sealed for GetAirspaceSnapshot {}
impl private::Sealed for Tick {}
impl private::Sealed for UtcTick {}
impl private::Sealed for Bytes {}
impl private::Sealed for ConnectionChanged {}
impl private::Sealed for InternalGps {}
impl private::Sealed for OgnTraffic {}
impl private::Sealed for ChangeSetting {}
impl private::Sealed for AddAircraft {}
impl private::Sealed for AddAircraftConfiguration {}
impl private::Sealed for SelectAircraft {}
impl private::Sealed for ChangeAircraft {}
impl private::Sealed for RemoveAircraft {}
impl private::Sealed for RemoveAircraftConfiguration {}
impl private::Sealed for ChangePilot {}
impl private::Sealed for SetEnergyCompensation {}
impl private::Sealed for SetFlarmPositionCorrection {}
impl private::Sealed for SetMacCready {}
impl private::Sealed for SetBugs {}
impl private::Sealed for ChangeLoad {}
impl private::Sealed for SetWater {}
impl private::Sealed for SetTankWater {}
impl private::Sealed for SetWaterDump {}
impl private::Sealed for SetQnh {}
impl private::Sealed for AddExternalDevice {}
impl private::Sealed for DeleteExternalDevice {}
impl private::Sealed for ReorderExternalDevices {}
impl private::Sealed for EditExternalDevice {}
impl private::Sealed for SetExternalDeviceEnabled {}

/// Replaces the immutable collection after a durable source mutation.
#[derive(Clone, Debug)]
pub struct ReplaceWaypointCatalog(pub Arc<crate::WaypointCatalog>);

/// Returns a shared waypoint collection without cloning waypoint records.
#[derive(Clone, Copy, Debug)]
pub struct GetWaypointCatalog;

impl private::Sealed for ReplaceWaypointCatalog {}
impl private::Sealed for GetWaypointCatalog {}

#[derive(Clone, Copy, Debug)]
pub struct GetWaypointSnapshot;
impl private::Sealed for GetWaypointSnapshot {}

#[derive(Clone, Copy, Debug)]
pub struct GetGlideSnapshot;
impl private::Sealed for GetGlideSnapshot {}

/// Replaces the source catalog after a durable file change.
#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceAirspaceCatalog(pub Arc<crate::AirspaceCatalog>);
impl private::Sealed for ReplaceAirspaceCatalog {}

/// Reports terrain MSL elevation for the exact position that the shell sampled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainElevation {
    pub position: crate::LatLon,
    pub meters: Option<f64>,
}

impl private::Sealed for TerrainElevation {}

/// Replaces traffic identity records without changing observation timestamps.
#[derive(Clone, Debug)]
pub struct ReplaceFlarmnetDatabase(pub Arc<updraft_flarmnet::FlarmnetDatabase>);
impl private::Sealed for ReplaceFlarmnetDatabase {}

/// Returns the traffic identity records without a copy.
#[derive(Clone, Copy, Debug)]
pub struct GetFlarmnetDatabase;
impl private::Sealed for GetFlarmnetDatabase {}

#[derive(Clone, Debug)]
pub struct SetNavigationTarget(pub Option<crate::NavigationTarget>);
impl private::Sealed for SetNavigationTarget {}

#[derive(Clone, Copy, Debug)]
pub struct NavigationElevation {
    pub position: crate::LatLon,
    pub meters: Option<f64>,
}
impl private::Sealed for NavigationElevation {}

#[derive(Clone, Debug)]
pub struct PinTarget(pub crate::NavigationTarget);
impl private::Sealed for PinTarget {}

#[derive(Clone, Copy, Debug)]
pub struct UnpinTarget(pub u32);
impl private::Sealed for UnpinTarget {}

#[derive(Clone, Debug)]
pub struct RestorePinnedTargets(pub Vec<crate::SavedPinnedTarget>);
impl private::Sealed for RestorePinnedTargets {}

#[derive(Clone, Copy, Debug)]
pub struct PinnedTargetElevation {
    pub id: u32,
    pub position: crate::LatLon,
    pub meters: Option<f64>,
}
impl private::Sealed for PinnedTargetElevation {}

#[derive(Debug)]
pub struct GetRecentTargets;
impl private::Sealed for GetRecentTargets {}

#[derive(Debug)]
pub struct RestoreRecentTargets(pub Vec<crate::NavigationTarget>);
impl private::Sealed for RestoreRecentTargets {}

#[derive(Debug)]
pub struct ChangeTask(pub crate::TaskCommand);
impl private::Sealed for ChangeTask {}
#[derive(Debug)]
pub struct GetTask;
impl private::Sealed for GetTask {}
#[derive(Debug)]
pub struct RestoreTask(pub crate::Task);
impl private::Sealed for RestoreTask {}

#[derive(Debug)]
pub struct GetNavigationTarget;
impl private::Sealed for GetNavigationTarget {}

#[derive(Debug)]
pub struct RestoreNavigationTarget(pub Option<crate::NavigationTarget>);
impl private::Sealed for RestoreNavigationTarget {}
#[derive(Debug)]
pub struct SetTaskSaveFailed(pub bool);
impl private::Sealed for SetTaskSaveFailed {}

/// Starts a new flight at the request of the pilot, also as the answer to
/// the flight boundary question.
///
/// This resets the values of the day and the fused values immediately. The
/// next fix starts a new recording.
#[derive(Debug)]
pub struct StartNewFlight;
impl private::Sealed for StartNewFlight {}

/// Answers the flight boundary question with Continue flight.
#[derive(Debug)]
pub struct ContinueFlight;
impl private::Sealed for ContinueFlight {}

/// Reports the result of [`ContestScorer`](crate::ContestScorer) for a flight
/// recording. The core ignores it when this recording is not the current one.
#[derive(Debug)]
pub struct ContestCalculated {
    /// The UTC of the first sample of the recording.
    pub recording_start: crate::UtcInstant,
    pub result: crate::ContestResult,
}
impl private::Sealed for ContestCalculated {}

/// Continues the flight recording that the shell read at startup.
#[derive(Debug)]
pub struct RestoreRecording {
    /// The samples in recording order.
    pub samples: Vec<crate::StoredSample>,
    /// The shell UTC at which the shell stored the last sample, or `None`
    /// without samples.
    pub stored_utc: Option<crate::UtcInstant>,
    /// The shell UTC at startup.
    pub utc: crate::UtcInstant,
}
impl private::Sealed for RestoreRecording {}

impl private::Sealed for crate::RestoreValuesOfTheDay {}

/// Returns a new core with the setup of this core and without its flight data.
///
/// The setup is everything that the pilot chose or installed: the settings, the aircraft, the
/// pilots, the values of the day, the installed data, the task route, and the targets. The new
/// core has no external devices, and its time starts at zero. A running water dump continues.
///
/// Both cores give the installed airspace and waypoints the same generations.
#[derive(Debug)]
pub struct CopySetup;
impl private::Sealed for CopySetup {}

/// Returns the aircraft of the pilot with the active configuration.
#[derive(Clone, Copy, Debug)]
pub struct GetAircraft;
impl private::Sealed for GetAircraft {}
