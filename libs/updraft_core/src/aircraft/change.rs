use super::*;
use serde::Deserialize;

/// The values that the pilot enters to add an aircraft.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NewAircraft {
    pub registration: String,
    pub competition_id: Option<String>,
    pub radio_ids: Vec<RadioId>,
    /// The name of the type that replaces the name from the preset.
    pub type_name: Option<String>,
    /// The ID of the preset, or `null` for an aircraft without a preset.
    pub preset_id: Option<String>,
    /// The IDs of the configurations within the preset, at least one. An
    /// aircraft without a preset has no IDs and gets one configuration.
    pub preset_configuration_ids: Vec<String>,
    /// The index of the configuration that the pilot flies now, or `null` to
    /// keep the active aircraft.
    pub fly_configuration: Option<usize>,
}

/// The configuration that a new [`AircraftConfiguration`] starts from.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AircraftConfigurationSource {
    /// Copies another configuration of the same aircraft. The copy refers to the
    /// same preset and has the same own values.
    Copy {
        configuration_id: AircraftConfigurationId,
    },
    /// Uses the values of a configuration from the preset of the aircraft.
    Preset { preset_configuration_id: String },
}

/// A new value for an [`Aircraft`].
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AircraftChange {
    Registration {
        registration: String,
    },
    CompetitionId {
        competition_id: Option<String>,
    },
    /// Replaces the name from the preset. `null` or the same name restores the
    /// name from the preset.
    TypeName {
        type_name: Option<String>,
    },
    /// Replaces the seats from the preset. `null` or the same seats restore the seats
    /// from the preset. The second person stays on board if the new seats have a place.
    Seats {
        seats: Option<SeatLayout>,
    },
    /// Replaces the arm of one seat from the preset. `null` or the same arm restores the arm
    /// from the preset.
    SeatArm {
        seat: Seat,
        arm_meters: Option<f64>,
    },
    /// Replaces the arm of the baggage from the preset. `null` or the same arm restores the
    /// arm from the preset.
    BaggageArm {
        arm_meters: Option<f64>,
    },
    /// Replaces the engine from the preset. `null` or the same engine restores the engine
    /// from the preset. The fuel values stay the same.
    Engine {
        engine: Option<Engine>,
    },
    /// Replaces the fuel capacity from the preset. `null` or the same capacity restores the
    /// capacity from the preset.
    FuelCapacity {
        capacity_liters: Option<PositiveVolume>,
    },
    /// Replaces the fuel consumption from the preset. `null` or the same consumption
    /// restores the consumption from the preset.
    FuelConsumption {
        consumption_liters_per_hour: Option<PositiveVolume>,
    },
    /// Replaces the arm of the fuel from the preset. `null` or the same arm restores the arm
    /// from the preset.
    FuelArm {
        arm_meters: Option<f64>,
    },
    /// Changes the fuel on board, up to the fuel capacity.
    FuelOnBoard {
        liters: FuelAmount,
    },
    /// Replaces all removable equipment from the preset. `null` or the same equipment
    /// restores the equipment from the preset. A changed item stays on board, also with a
    /// new name at the same index. An added item is on board.
    Equipment {
        equipment: Option<NamedList<Equipment>>,
    },
    /// Adds the item with this name to the equipment on board, or removes it. Nothing
    /// changes if the aircraft does not have the item.
    EquipmentOnBoard {
        name: String,
        on_board: bool,
    },
    /// Replaces all trim ballast from the preset. `null` or the same trim ballast restores
    /// the trim ballast from the preset. A changed trim ballast keeps the pieces on board
    /// that fit, also with a new name at the same index.
    TrimBallast {
        trim_ballast: Option<NamedList<TrimBallast>>,
    },
    /// Changes the number of pieces on board, up to the highest permitted number. Nothing
    /// changes if the aircraft does not have the trim ballast with this name.
    TrimBallastPieces {
        name: String,
        pieces: u32,
    },
    /// Adds an address to the end of the list. An address that the list already
    /// contains changes nothing.
    AddRadioId {
        radio_id: RadioId,
    },
    RemoveRadioId {
        radio_id: RadioId,
    },
    /// Replaces the name from the preset. `null` or the same name restores the
    /// name from the preset. Each configuration of an aircraft has a different
    /// name.
    ConfigurationName {
        configuration_id: AircraftConfigurationId,
        name: Option<String>,
    },
    /// Replaces the polar from the preset. `null` or the same polar restores the
    /// polar from the preset.
    Polar {
        configuration_id: AircraftConfigurationId,
        #[cfg_attr(feature = "ts", ts(as = "Option<crate::PolarValues>"))]
        polar: Option<AircraftPolar>,
    },
    /// Replaces the wing area from the preset. `null` or the same wing area
    /// restores the wing area from the preset.
    WingArea {
        configuration_id: AircraftConfigurationId,
        wing_area: Option<WingArea>,
    },
    /// Replaces all water tanks from the preset. `null` or the same tanks restore
    /// the water tanks from the preset. If the preset does not say whether the
    /// aircraft has tanks, an empty list also removes the own tanks.
    WaterTanks {
        configuration_id: AircraftConfigurationId,
        water_tanks: Option<WaterTanks>,
    },
    /// Replaces the stall speed and its mass from the preset. `null` or the same
    /// values restore the values from the preset.
    StallSpeed {
        configuration_id: AircraftConfigurationId,
        stall_speed: Option<StallSpeed>,
    },
    /// Replaces the never-exceed speed for all altitudes from the preset. `null` or
    /// the same values restore the values from the preset.
    Vne {
        configuration_id: AircraftConfigurationId,
        vne: Option<Vne>,
    },
    /// Replaces one of the other speeds from the preset. `null` or the same speed
    /// restores the speed from the preset.
    Speed {
        configuration_id: AircraftConfigurationId,
        kind: SpeedKind,
        speed: Option<IndicatedSpeed>,
    },
    /// Replaces all flap settings and their mass from the preset. `null` or the same
    /// values restore the values from the preset. If the preset does not say whether
    /// the aircraft has flaps, an empty list also removes the own settings.
    Flaps {
        configuration_id: AircraftConfigurationId,
        flaps: Option<Flaps>,
    },
    /// Replaces the DMSt index from the preset. `null` or the same index restores the
    /// index from the preset.
    DmstIndex {
        configuration_id: AircraftConfigurationId,
        dmst_index: Option<Handicap>,
    },
    /// Replaces the OLC handicap from the preset. `null` or the same handicap restores
    /// the handicap from the preset.
    OlcHandicap {
        configuration_id: AircraftConfigurationId,
        olc_handicap: Option<Handicap>,
    },
    /// Replaces the typical empty mass from the preset. `null` restores the mass from the
    /// preset. The same mass stays an own value, because the pilot confirms it this way.
    EmptyMass {
        configuration_id: AircraftConfigurationId,
        empty_mass: Option<PositiveMass>,
    },
    /// Changes the arm of the empty aircraft. `null` removes it.
    EmptyArm {
        configuration_id: AircraftConfigurationId,
        arm_meters: Option<f64>,
    },
    /// Replaces all limits of the center of gravity from the preset. `null` or the same
    /// limits restore the limits from the preset.
    CenterOfGravityLimits {
        configuration_id: AircraftConfigurationId,
        limits: Option<CenterOfGravityLimits>,
    },
    /// Replaces the maximum takeoff mass from the preset. `null` or the same mass
    /// restores the mass from the preset.
    MaxTakeoffMass {
        configuration_id: AircraftConfigurationId,
        max_takeoff_mass: Option<PositiveMass>,
    },
}
