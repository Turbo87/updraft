//! The aircraft of the pilot, and the crew, baggage, and water on board.
//!
//! [`AircraftProfiles`] has the stored aircraft. Each [`Aircraft`] has the values that the
//! pilot entered. A preset from `updraft_aircraft_presets` gives the other values.
//! [`TakeoffMass`] adds the active [`Pilot`], the [`Load`], and the [`Water`] to the active
//! aircraft. It also has the [`CenterOfGravity`].
//!
//! This module does not use other modules of the core. `GlidePerformance` combines the
//! aircraft with the MacCready value and the bugs.

mod center_of_gravity;
mod change;
mod engine;
mod equipment;
mod error;
mod flaps;
mod handicap;
mod load;
mod mass;
mod pilot;
mod polar;
mod presets;
mod profiles;
mod published;
mod seat_layout;
mod speeds;
mod suggestions;
mod water;
mod water_tank;

pub use center_of_gravity::{
    CenterOfGravity, CenterOfGravityDump, CenterOfGravityLimits, CenterOfGravityPoint,
    CenterOfGravityRange, CenterOfGravityStatus, InvalidLimits, LimitsAtMass, LimitsByMass, Seat,
    SeatArms,
};
pub use change::{AircraftChange, AircraftConfigurationSource, NewAircraft};
pub use engine::{
    Drive, Engine, Fuel, FuelAmount, InvalidFuelAmount, InvalidPositiveVolume, PositiveVolume,
};
pub use equipment::{
    Equipment, InvalidName, Named, NamedList, PublishedEquipment, PublishedTrimBallast, TrimBallast,
};
pub use error::{
    AddAircraftError, AddConfigurationError, ChangeAircraftError, ConfigurationNameError,
    RemoveAircraftError, RemoveConfigurationError, UnknownAircraft,
};
pub use flaps::{FlapSetting, Flaps, InvalidFlaps};
pub use handicap::{Handicap, InvalidHandicap};
pub use load::{
    BaggageMass, InvalidBaggageMass, Load, LoadChange, MassItem, MassPart, PublishedLoad,
    SecondPerson, TakeoffMass,
};
pub use mass::{InvalidPositiveMass, PositiveMass};
pub use pilot::{Pilot, PilotChange, PilotId, Pilots, UnknownPilot};
pub use polar::{
    AircraftPolar, InvalidPolar, InvalidWingArea, PolarEvaluation, PolarPoint, PolarPreview,
    PolarValues, PublishedPolar, WingArea,
};
pub use profiles::{
    Aircraft, AircraftConfiguration, AircraftConfigurationId, AircraftId, AircraftProfiles,
    EmptyMass, InvalidRadioId, RadioId,
};
pub use published::{PublishedAircraft, PublishedAircraftConfiguration, PublishedAircraftProfiles};
pub use seat_layout::SeatLayout;
pub use speeds::{
    AircraftSpeeds, IndicatedSpeed, InvalidSpeeds, SpeedKind, StallSpeed, Vne, VneLimit,
};
pub use suggestions::{
    AircraftPreset, AircraftPresetConfiguration, AircraftPresetFamily, AircraftSuggestionRecord,
    AircraftSuggestions,
};
pub use water::{InvalidWaterAmount, Water, WaterAmount};
pub use water_tank::{InvalidWaterTanks, WaterTank, WaterTankDump, WaterTanks};
