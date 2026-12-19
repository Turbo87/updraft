use super::*;
use serde::Serialize;

/// The projection of [`AircraftProfiles`] for clients.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedAircraftProfiles {
    pub active_aircraft_id: AircraftId,
    pub active_configuration_id: AircraftConfigurationId,
    pub aircraft: Vec<PublishedAircraft>,
}

/// An [`Aircraft`] with the names from its preset.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedAircraft {
    pub id: AircraftId,
    /// The registration, or `null` for the example aircraft.
    pub registration: Option<String>,
    pub competition_id: Option<String>,
    pub radio_ids: Vec<RadioId>,
    /// The name of the type, for example "LS 8". It is the name that the pilot
    /// entered or the name from the preset, or `null` without both.
    pub type_name: Option<String>,
    /// The ID of the preset, or `null` for an aircraft without a preset.
    pub preset_id: Option<String>,
    /// The name from the preset, or `null` without a preset or if this version of
    /// Updraft does not know the preset.
    pub preset_type_name: Option<&'static str>,
    /// The seats that the pilot selected or the seats from the preset. `null` means that
    /// they are not known.
    pub seats: Option<SeatLayout>,
    /// The seats from the preset, or `null` if the preset does not have them. They are
    /// also `null` without a preset, or if this version of Updraft does not know the
    /// preset.
    pub preset_seats: Option<SeatLayout>,
    /// Each arm of a seat that the pilot entered or that the preset has.
    pub seat_arms: SeatArms,
    /// The arms of the seats from the preset. Both are `null` if the pilot selected other
    /// seats, without a preset, or if this version of Updraft does not know the preset.
    pub preset_seat_arms: SeatArms,
    /// The arm of the baggage that the pilot entered or the arm from the preset. It is
    /// negative in front of the reference datum.
    pub baggage_arm_meters: Option<f64>,
    /// The arm of the baggage from the preset, or `null` if the preset does not have it. It
    /// is also `null` without a preset, or if this version of Updraft does not know the
    /// preset.
    pub preset_baggage_arm_meters: Option<f64>,
    /// The engine that the pilot selected or the engine from the preset. `null` means that
    /// it is not known.
    pub engine: Option<Engine>,
    /// The engine from the preset, or `null` if the preset does not say whether the aircraft
    /// has one. It is also `null` without a preset, or if this version of Updraft does not
    /// know the preset.
    pub preset_engine: Option<Engine>,
    /// Each fuel value that the pilot entered or that the preset has. They have no meaning
    /// without a petrol or jet engine.
    pub fuel: Fuel,
    /// The fuel values from the preset. All of them are `null` if the preset has none,
    /// without a preset, or if this version of Updraft does not know the preset.
    pub preset_fuel: Fuel,
    /// The fuel on board. It is zero while the fuel capacity is not known, and without a
    /// petrol or jet engine.
    pub fuel_on_board_liters: FuelAmount,
    /// The removable equipment that the pilot entered or the equipment from the preset.
    pub equipment: Vec<PublishedEquipment>,
    /// The removable equipment from the preset. It is empty if the preset has none, without
    /// a preset, or if this version of Updraft does not know the preset.
    pub preset_equipment: NamedList<Equipment>,
    /// The trim ballast that the pilot entered or the trim ballast from the preset.
    pub trim_ballast: Vec<PublishedTrimBallast>,
    /// The trim ballast from the preset. It is empty if the preset has none, without a
    /// preset, or if this version of Updraft does not know the preset.
    pub preset_trim_ballast: NamedList<TrimBallast>,
    pub configurations: Vec<PublishedAircraftConfiguration>,
}

/// An [`AircraftConfiguration`] with the values from its preset.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PublishedAircraftConfiguration {
    pub id: AircraftConfigurationId,
    /// The ID within the preset, or `null` for an aircraft without a preset.
    pub preset_configuration_id: Option<String>,
    /// The name, for example "18 m". It is the name that the pilot entered or the
    /// name from the preset, or `null` without both.
    pub name: Option<String>,
    /// The name from the preset, or `null` if the preset does not name its only
    /// configuration. It is also `null` without a preset, or if this version of
    /// Updraft does not know the configuration.
    pub preset_name: Option<&'static str>,
    /// The polar that the pilot entered or the polar from the preset.
    pub polar: Option<PublishedPolar>,
    /// The polar from the preset, or `null` without a preset or if this version of
    /// Updraft does not know the configuration.
    pub preset_polar: Option<PublishedPolar>,
    /// The wing area that the pilot entered or the wing area from the preset.
    pub wing_area: Option<WingArea>,
    /// The wing area from the preset, or `null` if the preset does not have it.
    /// It is also `null` without a preset, or if this version of Updraft does not
    /// know the configuration.
    pub preset_wing_area: Option<WingArea>,
    /// The water tanks that the pilot entered or the water tanks from the preset.
    /// An empty list means that the configuration has no tanks. `null` means that
    /// this is not known.
    pub water_tanks: Option<WaterTanks>,
    /// The water tanks from the preset, or `null` if the preset does not say
    /// whether the aircraft has tanks. It is also `null` without a preset, or if
    /// this version of Updraft does not know the configuration.
    pub preset_water_tanks: Option<WaterTanks>,
    /// Each speed that the pilot entered or that the preset has.
    pub speeds: AircraftSpeeds,
    /// The speeds from the preset. All of them are `null` without a preset, or if
    /// this version of Updraft does not know the configuration.
    pub preset_speeds: AircraftSpeeds,
    /// The flap settings that the pilot entered or the flap settings from the preset.
    /// An empty list means that the configuration has no flaps. `null` means that
    /// this is not known.
    pub flaps: Option<Flaps>,
    /// The flap settings from the preset, or `null` if the preset does not say
    /// whether the aircraft has flaps. It is also `null` without a preset, or if this
    /// version of Updraft does not know the configuration.
    pub preset_flaps: Option<Flaps>,
    /// The index of the German gliding championship (DMSt) that the pilot entered or
    /// the index from the preset. WeGlide uses the same index.
    pub dmst_index: Option<Handicap>,
    /// The DMSt index from the preset, or `null` if the preset does not have it. It is
    /// also `null` without a preset, or if this version of Updraft does not know the
    /// configuration.
    pub preset_dmst_index: Option<Handicap>,
    /// The handicap of the Online Contest (OLC) that the pilot entered or the handicap
    /// from the preset.
    pub olc_handicap: Option<Handicap>,
    /// The OLC handicap from the preset, or `null` if the preset does not have it. It
    /// is also `null` without a preset, or if this version of Updraft does not know the
    /// configuration.
    pub preset_olc_handicap: Option<Handicap>,
    /// The empty mass that the pilot entered or the typical mass from the preset. It
    /// excludes removable equipment and trim ballast.
    pub empty_mass: Option<PositiveMass>,
    /// Whether `empty_mass` is the typical mass from the preset. An own mass can be the
    /// same number.
    pub empty_mass_from_preset: bool,
    /// The typical empty mass from the preset, or `null` if the preset does not have it.
    /// It is also `null` without a preset, or if this version of Updraft does not know
    /// the preset.
    pub preset_empty_mass: Option<PositiveMass>,
    /// The arm of the empty aircraft that the pilot entered. It is negative in front of the
    /// reference datum. A preset has no such arm.
    pub empty_arm_meters: Option<f64>,
    /// The maximum takeoff mass, with water, that the pilot entered or the mass from
    /// the preset.
    pub max_takeoff_mass: Option<PositiveMass>,
    /// The maximum takeoff mass from the preset, or `null` if the preset does not have
    /// it. It is also `null` without a preset, or if this version of Updraft does not
    /// know the configuration.
    pub preset_max_takeoff_mass: Option<PositiveMass>,
    /// The limits of the center of gravity that the pilot entered or the limits from the
    /// preset.
    pub center_of_gravity_limits: Option<CenterOfGravityLimits>,
    /// The limits of the center of gravity from the preset, or `null` if the preset does not
    /// have them. They are also `null` without a preset, or if this version of Updraft does
    /// not know the configuration.
    pub preset_center_of_gravity_limits: Option<CenterOfGravityLimits>,
}
