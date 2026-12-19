//! The deterministic Updraft core.
//!
//! The core owns shared application state and the decisions based on it.
//! It performs no I/O, spawns no threads, and reads no clocks.

mod aircraft;
mod aircraft_flaps;
mod aircraft_polar;
mod aircraft_speeds;
mod aircraft_suggestions;
mod airspace;
mod arrival_reserve;
#[cfg(feature = "ts")]
pub mod bindings;
mod center_of_gravity;
mod climb;
mod connection;
mod connection_diagnostics;
mod contest;
mod core;
mod decoder;
mod effect;
mod engine;
mod equipment;
mod external_device;
mod fix;
mod glide;
mod glide_performance;
mod handicap;
mod input;
mod load;
mod mass;
mod navigation;
mod ownship;
mod pilot;
mod pinned_targets;
mod position_jump;
mod qnh;
mod recording;
mod relative_altitude_distance;
mod replay;
mod seat_layout;
mod sensor_fusion;
mod settings;
mod signal_state;
mod time;
mod topic;
mod traffic;
mod trail_length;
mod values_of_the_day;
mod water;
mod water_tank;
mod waypoints;

pub use aircraft::{
    AddAircraftError, AddConfigurationError, Aircraft, AircraftChange, AircraftConfiguration,
    AircraftConfigurationId, AircraftConfigurationSource, AircraftId, AircraftProfiles,
    ChangeAircraftError, ConfigurationNameError, EmptyMass, InvalidRadioId, NewAircraft,
    PublishedAircraft, PublishedAircraftConfiguration, PublishedAircraftProfiles, RadioId,
    RemoveAircraftError, RemoveConfigurationError, UnknownAircraft,
};
pub use aircraft_flaps::{FlapSetting, Flaps, InvalidFlaps};
pub use aircraft_polar::{
    AircraftPolar, InvalidPolar, InvalidWingArea, PolarEvaluation, PolarPoint, PolarPreview,
    PolarValues, PublishedPolar, WingArea,
};
pub use aircraft_speeds::{
    AircraftSpeeds, IndicatedSpeed, InvalidSpeeds, SpeedKind, StallSpeed, Vne, VneLimit,
};
pub use aircraft_suggestions::{
    AircraftPreset, AircraftPresetConfiguration, AircraftPresetFamily, AircraftSuggestionRecord,
    AircraftSuggestions,
};
pub use airspace::{
    AirspaceCatalog, AirspaceLoadError, AirspaceSnapshot, AirspaceSource, AirspaceSourceStatus,
    AirspaceState, AirspaceStatus,
};
pub use arrival_reserve::{ArrivalReserve, InvalidArrivalReserve};
pub use center_of_gravity::{
    CenterOfGravity, CenterOfGravityDump, CenterOfGravityLimits, CenterOfGravityPoint,
    CenterOfGravityRange, CenterOfGravityStatus, InvalidLimits, LimitsAtMass, LimitsByMass, Seat,
    SeatArms,
};
pub use climb::{ClimbEstimates, Velocity};
pub use connection::{
    ConnectionSpec, ConnectionState, ExternalDeviceId, STANDARD_SPP_SERVICE_UUID,
};
pub use contest::{ContestScorer, HomeGlide};
pub use core::Core;
pub use decoder::Decoder;
pub use effect::Effect;
pub use engine::{
    Drive, Engine, Fuel, FuelAmount, InvalidFuelAmount, InvalidPositiveVolume, PositiveVolume,
};
pub use equipment::{
    Equipment, InvalidName, Named, NamedList, PublishedEquipment, PublishedTrimBallast, TrimBallast,
};
pub use external_device::{
    ExternalDeviceConfig, InvalidExternalDeviceOrder, PublishedExternalDevice,
    UnknownExternalDevice,
};
pub use fix::{Fix, FixTime, UtcInstant, UtcTime};
pub use glide::{
    ArrivalStatus, GlideArrival, GlideSnapshot, PositionGlide, WaypointArrival,
    WaypointArrivalEntry, WaypointArrivals,
};
pub use glide_performance::{
    Bugs, GlidePerformance, InvalidBugs, InvalidMacCready, MacCready, PublishedGlidePerformance,
    PublishedTankWater, PublishedWaterDump,
};
pub use handicap::{Handicap, InvalidHandicap};
pub use input::{
    AddAircraft, AddAircraftConfiguration, AddExternalDevice, Bytes, ChangeAircraft, ChangeLoad,
    ChangePilot, ChangeSetting, ConnectionChanged, DeleteExternalDevice, EditExternalDevice,
    GetAircraft, GetAirspaceSnapshot, GetFlarmnetDatabase, GetGlideSnapshot, GetWaypointCatalog,
    GetWaypointSnapshot, Input, InternalGps, OgnTraffic, RemoveAircraft,
    RemoveAircraftConfiguration, ReorderExternalDevices, ReplaceAirspaceCatalog,
    ReplaceFlarmnetDatabase, ReplaceWaypointCatalog, SelectAircraft, SetBugs,
    SetEnergyCompensation, SetExternalDeviceEnabled, SetFlarmPositionCorrection, SetMacCready,
    SetQnh, SetTankWater, SetWater, SetWaterDump, Start, TerrainElevation, Tick, Update, UtcTick,
};
pub use load::{
    BaggageMass, InvalidBaggageMass, Load, LoadChange, MassItem, MassPart, PublishedLoad,
    SecondPerson, TakeoffMass,
};
pub use mass::{InvalidPositiveMass, PositiveMass};
pub use ownship::{DomainState, GpsSnapshot, Selected, SourceId, Timed};
pub use position_jump::{PositionCheck, PositionJumpCheck};
pub use qnh::{InvalidQnh, Qnh};
pub use recording::{FlightBoundaryQuestion, Sample, StoredSample};
pub use relative_altitude_distance::{InvalidRelativeAltitudeDistance, RelativeAltitudeDistance};
pub use replay::{Playback, ReplayStatus};
pub use seat_layout::SeatLayout;
pub use sensor_fusion::{FusionInputs, SensorFusion};
pub use settings::{
    AltitudeUnit, CenterOfGravityUnit, ClimbAverageMethod, DistanceUnit, HillshadeDirection,
    Locale, MassUnit, Settings, SettingsSnapshot, SpeedUnit, TrafficTrailMode, TrailColorMode,
    UnitSettings, VerticalSpeedUnit, VolumeUnit, WingLoadingUnit,
};
pub use signal_state::SignalState;
pub use time::Timestamp;
pub use topic::{
    AltitudeInstrument, ClosingRoute, Contest, ContestResult, ContestRoute, ContestRouteKind,
    ContestRoutePoint, ContestScore, DerivedAltitudeInstruments, DerivedBankInstruments,
    DerivedHeadingInstruments, DerivedInstruments, FixTime as PublishedFixTime, GpsInstruments,
    HomeProjection, Instruments, LatLon, ProjectedRoute, SolarPositionInstruments, SpeedInstrument,
    Topic, Trail, TrailSample,
};
pub use traffic::{
    FlarmBroadcastIdentity, OgnReport, PublishedTrafficTarget, TrafficAlarmLevel, TrafficChanges,
    TrafficDelta, TrafficSource, TrafficState, TrafficTarget, TrafficTargetId, TrafficTargetIdType,
    TrafficType, TrafficUpdate, target_from_pflaa,
};
pub use trail_length::{InvalidTrailLength, TrailLength};
pub use values_of_the_day::{RestoreValuesOfTheDay, ValuesOfTheDay};
pub use water::{InvalidWaterAmount, Water, WaterAmount};
pub use water_tank::{InvalidWaterTanks, WaterTank, WaterTankDump, WaterTanks};
pub use waypoints::{
    WaypointCatalog, WaypointDiagnostic, WaypointLoadError, WaypointSnapshot, WaypointSource,
    WaypointSourceStatus, WaypointStatus,
};

pub use input::NavigationElevation;
pub use input::SetNavigationTarget;
pub use navigation::{Navigation, NavigationGuidance, NavigationTarget};

pub use input::{PinTarget, RestorePinnedTargets, UnpinTarget};
pub use pilot::{Pilot, PilotChange, PilotId, Pilots, UnknownPilot};
pub use pinned_targets::{PinnedTarget, SavedPinnedTarget};

pub use input::PinnedTargetElevation;
pub use input::{GetRecentTargets, RestoreRecentTargets};

mod task;
pub use input::{ChangeTask, GetTask, RestoreTask};
pub use task::{PublishedTask, Task, TaskCommand, TaskPoint, TaskProgress, TaskTime};

pub use input::GetNavigationTarget;

pub use input::{
    ContestCalculated, ContinueFlight, CopySetup, RestoreNavigationTarget, RestoreRecording,
    SetTaskSaveFailed, StartNewFlight,
};
