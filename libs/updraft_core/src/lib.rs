//! The deterministic Updraft core.
//!
//! The core owns shared application state and the decisions based on it.
//! It performs no I/O, spawns no threads, and reads no clocks.

mod aircraft;
mod airspace;
mod arrival_reserve;
#[cfg(feature = "ts")]
pub mod bindings;
mod climb;
mod connection;
mod connection_diagnostics;
mod connection_status;
mod contest;
mod core;
mod decoder;
mod effect;
mod external_device;
mod fix;
mod flight_state;
mod glide;
mod glide_performance;
mod igc_log;
mod input;
mod navigation;
mod navigation_cache;
mod ownship;
mod pinned_targets;
mod position_jump;
mod qnh;
mod radio_frequency;
mod recording;
mod relative_altitude_distance;
mod replay;
mod sensor_fusion;
mod settings;
mod signal_state;
mod time;
mod time_reserve;
mod topic;
mod traffic;
mod trail_length;
mod values_of_the_day;
mod waypoints;

pub use aircraft::*;
pub use airspace::{
    AirspaceCatalog, AirspaceLoadError, AirspaceSnapshot, AirspaceSource, AirspaceSourceStatus,
    AirspaceState, AirspaceStatus,
};
pub use arrival_reserve::{ArrivalReserve, InvalidArrivalReserve};
pub use climb::{ClimbEstimates, Velocity};
pub use connection::{
    ConnectionSpec, ConnectionState, ExternalDeviceId, STANDARD_SPP_SERVICE_UUID,
};
pub use connection_status::ConnectionStatus;
pub use contest::{ContestScorer, EngineRun, HomeGlide, ScoreStart, ScoredFlight};
pub use core::*;
pub use decoder::Decoder;
pub use effect::Effect;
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
    Bugs, GlidePerformance, InvalidBugs, InvalidMacCready, MacCready, MacCreadySource,
    PublishedGlidePerformance, PublishedTankWater, PublishedWaterDump,
};
pub use igc_log::{
    IgcFlightTimes, IgcKeyId, IgcLogFile, IgcLogStart, IgcLogWrite, IgcRecorder, IgcSerialId,
    IgcSignatureState, IgcSource, InvalidIgcKeyId, InvalidIgcSerialId, LastIgcLog, Satellite,
    UnsignedIgcLog, UnusableIgcLog, UsedSatellites, igc_log_date,
};
pub use input::{Input, Update};
pub use ownship::{DomainState, GpsSnapshot, Selected, SourceId, Timed};
pub use position_jump::{PositionCheck, PositionJumpCheck};
pub use qnh::{InvalidQnh, Qnh};
pub use radio_frequency::{InvalidRadioFrequency, RadioFrequency};
pub use recording::{FlightBoundaryQuestion, Sample, StoredSample};
pub use relative_altitude_distance::{InvalidRelativeAltitudeDistance, RelativeAltitudeDistance};
pub use replay::{Playback, ReplaySeek, ReplayStatus};
pub use sensor_fusion::{FusionInputs, SensorFusion};
pub use settings::{
    AltitudeUnit, CenterOfGravityUnit, ClimbAverageMethod, DistanceUnit, HillshadeDirection,
    Locale, MassUnit, Settings, SettingsSnapshot, SpeedUnit, TrafficTrailMode, TrailColorMode,
    UnitSettings, VerticalSpeedUnit, VolumeUnit, WingLoadingUnit,
};
pub use signal_state::SignalState;
pub use time::Timestamp;
pub use time_reserve::{InvalidTimeReserve, TimeReserve};
pub use topic::{
    Airborne, AltitudeInstrument, ClosingRoute, Contest, ContestPart, ContestResult, ContestRoute,
    ContestRouteKind, ContestRoutePoint, ContestScore, ContestScores, DerivedAltitudeInstruments,
    DerivedBankInstruments, DerivedHeadingInstruments, DerivedInstruments, EngineRunning,
    FigureEight, FixTime as PublishedFixTime, FlightState, FlightStateStatus, GpsInstruments,
    HomeProjection, Instruments, LatLon, LaunchInProgress, LaunchMethod, LaunchMethodValue,
    ProjectedRoute, SolarPositionInstruments, SpeedInstrument, Topic, Trail, TrailEngineRun,
    TrailSample, Turn, TurnValue,
};
pub use traffic::{
    BuddyColor, EnteredValues, OgnReport, PublishedTrafficTarget, ReceivedValue,
    ReceivedValueSource, ReceivedValues, TrafficAlarmLevel, TrafficChanges, TrafficDelta,
    TrafficIdentity, TrafficRecord, TrafficRecords, TrafficSource, TrafficState, TrafficTarget,
    TrafficTargetId, TrafficTargetIdType, TrafficType, TrafficUpdate, target_from_pflaa,
};
pub use trail_length::{InvalidTrailLength, TrailLength};
pub use values_of_the_day::ValuesOfTheDay;
pub use waypoints::{
    WaypointCatalog, WaypointDiagnostic, WaypointLoadError, WaypointSnapshot, WaypointSource,
    WaypointSourceStatus, WaypointStatus,
};

pub use navigation::{Navigation, NavigationGuidance, NavigationTarget, RecentTarget};

pub use pinned_targets::{PinnedTarget, SavedPinnedTarget};

mod task;
pub use task::{
    HeightLimit, ManualTarget, MinimumMinutes, OtherTask, PredictedFinish, PublishedTask,
    RemainingDistance, RuleSet, RuleSetZones, SpeedLimit, TargetPreview, Task, TaskAction,
    TaskCommand, TaskId, TaskName, TaskPoint, TaskProgress, TaskRules, TaskSelection, TaskTime,
    TaskTiming, TaskValues, Tasks, Zone, ZoneStyle,
};
