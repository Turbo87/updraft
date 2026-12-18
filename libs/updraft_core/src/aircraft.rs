use crate::{
    AircraftPolar, AircraftSpeeds, CenterOfGravityLimits, Engine, Equipment, Flaps, Fuel,
    FuelAmount, Handicap, IndicatedSpeed, Named, NamedList, PositiveMass, PositiveVolume,
    PublishedEquipment, PublishedPolar, PublishedTrimBallast, Seat, SeatArms, SeatLayout,
    SpeedKind, StallSpeed, TrimBallast, Vne, WaterTanks, WingArea,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use updraft_aircraft_presets::{FAMILIES, Preset, PresetConfiguration};
use updraft_polar::GlidePolar;
use updraft_units::Length;
use uuid::Uuid;

/// The permanent ID of an [`Aircraft`]. The shell creates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct AircraftId(pub Uuid);

/// The permanent ID of an [`AircraftConfiguration`]. The shell creates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct AircraftConfigurationId(pub Uuid);

/// The address that a transponder or a FLARM device transmits for an aircraft.
///
/// The serialized form has six hexadecimal digits, for example `DD1234`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(type = "string"))]
pub struct RadioId(u32);

impl RadioId {
    /// Returns `None` for an address with more than 24 bits.
    pub fn from_address(address: u32) -> Option<Self> {
        (address <= 0xFF_FFFF).then_some(Self(address))
    }

    pub fn address(self) -> u32 {
        self.0
    }
}

impl TryFrom<&str> for RadioId {
    type Error = InvalidRadioId;

    /// Parses six hexadecimal digits in uppercase or lowercase.
    fn try_from(id: &str) -> Result<Self, InvalidRadioId> {
        if id.len() != 6 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(InvalidRadioId);
        }
        u32::from_str_radix(id, 16)
            .map(Self)
            .map_err(|_| InvalidRadioId)
    }
}

impl Serialize for RadioId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&format_args!("{:06X}", self.0))
    }
}

impl<'de> Deserialize<'de> for RadioId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        Self::try_from(id.as_str()).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Radio ID must have six hexadecimal digits")]
pub struct InvalidRadioId;

/// All aircraft of the pilot and the selection of the active one.
///
/// The active configuration always belongs to the active aircraft, and both
/// exist. Deserialization fails for a selection that breaks this rule.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AircraftProfiles {
    active_aircraft_id: AircraftId,
    active_configuration_id: AircraftConfigurationId,
    aircraft: Vec<Aircraft>,
}

/// One aircraft of the pilot, created from an aircraft preset or without one.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Aircraft {
    pub id: AircraftId,
    /// The registration, for example "D-1234". Only the example aircraft of a
    /// new installation has none.
    #[serde(default)]
    pub registration: Option<String>,
    /// The ID on the tail fin, for example "AB".
    #[serde(default)]
    pub competition_id: Option<String>,
    /// The addresses of the devices that are installed in the aircraft.
    #[serde(default)]
    pub radio_ids: Vec<RadioId>,
    /// The name of the type that replaces the name from the preset.
    #[serde(default)]
    pub type_name: Option<String>,
    /// The permanent ID of the preset, or `None` for an aircraft without a
    /// preset. This version of Updraft does not always know the preset, for
    /// example after a downgrade.
    pub preset_id: Option<String>,
    /// The seats that replace the seats from the preset.
    #[serde(default)]
    pub seats: Option<SeatLayout>,
    /// The arms of the seats that replace single arms from the preset.
    #[serde(default)]
    pub seat_arms: SeatArms,
    /// The arm of the baggage that replaces the arm from the preset.
    #[serde(default)]
    pub baggage_arm_meters: Option<f64>,
    /// The engine that replaces the engine from the preset.
    #[serde(default)]
    pub engine: Option<Engine>,
    /// The fuel values that replace single values from the preset.
    #[serde(default)]
    pub fuel: Fuel,
    /// The fuel on board. It can be more than the fuel capacity after a change of the
    /// engine or the capacity.
    #[serde(default)]
    pub fuel_on_board_liters: FuelAmount,
    /// The removable equipment that replaces all equipment from the preset.
    #[serde(default)]
    pub equipment: Option<NamedList<Equipment>>,
    /// The names of the equipment on board, or `None` for the propulsion equipment of the
    /// preset.
    #[serde(default)]
    pub equipment_on_board: Option<Vec<String>>,
    /// The trim ballast that replaces all trim ballast from the preset.
    #[serde(default)]
    pub trim_ballast: Option<NamedList<TrimBallast>>,
    /// The number of pieces on board for the name of each trim ballast. It does not contain
    /// trim ballast without pieces on board.
    #[serde(default)]
    pub trim_ballast_pieces: BTreeMap<String, u32>,
    pub configurations: Vec<AircraftConfiguration>,
}

/// One state of the wing of an [`Aircraft`], for example with 18 m tips.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AircraftConfiguration {
    pub id: AircraftConfigurationId,
    /// The permanent ID of the configuration within the preset of the aircraft,
    /// or `None` for an aircraft without a preset.
    pub preset_configuration_id: Option<String>,
    /// The name that replaces the name from the preset.
    #[serde(default)]
    pub name: Option<String>,
    /// The polar that replaces the polar from the preset.
    #[serde(default)]
    pub polar: Option<AircraftPolar>,
    /// The wing area that replaces the wing area from the preset.
    #[serde(default)]
    pub wing_area: Option<WingArea>,
    /// The water tanks that replace all water tanks from the preset.
    #[serde(default)]
    pub water_tanks: Option<WaterTanks>,
    /// The speeds that replace single speeds from the preset.
    #[serde(default)]
    pub speeds: AircraftSpeeds,
    /// The flaps that replace all flap settings from the preset.
    #[serde(default)]
    pub flaps: Option<Flaps>,
    /// The DMSt index that replaces the index from the preset.
    #[serde(default)]
    pub dmst_index: Option<Handicap>,
    /// The OLC handicap that replaces the handicap from the preset.
    #[serde(default)]
    pub olc_handicap: Option<Handicap>,
    /// The mass from the weighing report, without removable equipment and trim
    /// ballast. It replaces the typical mass from the preset.
    #[serde(default)]
    pub empty_mass: Option<PositiveMass>,
    /// The distance of the empty aircraft behind the reference datum. It comes from the
    /// weighing report, so a preset has none.
    #[serde(default)]
    pub empty_arm_meters: Option<f64>,
    /// The maximum takeoff mass that replaces the mass from the preset.
    #[serde(default)]
    pub max_takeoff_mass: Option<PositiveMass>,
    /// The limits that replace all limits of the center of gravity from the preset.
    #[serde(default)]
    pub center_of_gravity_limits: Option<CenterOfGravityLimits>,
}

impl AircraftConfiguration {
    /// Creates a configuration with the values from the preset.
    pub fn from_preset(id: AircraftConfigurationId, preset_configuration_id: String) -> Self {
        Self {
            id,
            preset_configuration_id: Some(preset_configuration_id),
            name: None,
            polar: None,
            wing_area: None,
            water_tanks: None,
            speeds: AircraftSpeeds::default(),
            flaps: None,
            dmst_index: None,
            olc_handicap: None,
            empty_mass: None,
            empty_arm_meters: None,
            max_takeoff_mass: None,
            center_of_gravity_limits: None,
        }
    }

    /// Creates a configuration without values for an aircraft without a preset.
    pub fn without_preset(id: AircraftConfigurationId) -> Self {
        Self {
            id,
            preset_configuration_id: None,
            name: None,
            polar: None,
            wing_area: None,
            water_tanks: None,
            speeds: AircraftSpeeds::default(),
            flaps: None,
            dmst_index: None,
            olc_handicap: None,
            empty_mass: None,
            empty_arm_meters: None,
            max_takeoff_mass: None,
            center_of_gravity_limits: None,
        }
    }
}

impl AircraftProfiles {
    /// Creates the profiles of a new installation, with an LS 8 with 15 m tips
    /// as the example aircraft.
    pub fn example(id: AircraftId, configuration_id: AircraftConfigurationId) -> Self {
        Self {
            active_aircraft_id: id,
            active_configuration_id: configuration_id,
            aircraft: vec![Aircraft {
                id,
                registration: None,
                competition_id: None,
                radio_ids: Vec::new(),
                type_name: None,
                preset_id: Some("ls-8".into()),
                seats: None,
                seat_arms: SeatArms::default(),
                baggage_arm_meters: None,
                engine: None,
                fuel: Fuel::default(),
                fuel_on_board_liters: FuelAmount::default(),
                equipment: None,
                equipment_on_board: None,
                trim_ballast: None,
                trim_ballast_pieces: BTreeMap::new(),
                configurations: vec![AircraftConfiguration::from_preset(
                    configuration_id,
                    "15m".into(),
                )],
            }],
        }
    }

    pub fn aircraft(&self) -> &[Aircraft] {
        &self.aircraft
    }

    /// Returns the ID of the active aircraft.
    pub fn active_aircraft_id(&self) -> AircraftId {
        self.active_aircraft_id
    }

    pub fn active_radio_ids(&self) -> &[RadioId] {
        self.active()
            .map_or(&[], |(aircraft, _)| &aircraft.radio_ids)
    }

    /// Returns the polar of the active configuration at its reference mass.
    ///
    /// Returns `None` if the configuration has no polar.
    pub fn active_polar(&self) -> Option<GlidePolar> {
        let (aircraft, configuration) = self.active()?;
        let polar = aircraft.polar(configuration)?;
        Some(polar.glide_polar())
    }

    /// Returns the wing area of the active configuration, or `None` if it has none.
    pub fn active_wing_area(&self) -> Option<WingArea> {
        let (aircraft, configuration) = self.active()?;
        aircraft.wing_area(configuration)
    }

    /// Returns the empty mass of the active configuration, or `None` if it has none.
    pub fn active_empty_mass(&self) -> Option<EmptyMass> {
        let (aircraft, configuration) = self.active()?;
        let own = configuration.empty_mass;
        Some(EmptyMass {
            mass: own.or_else(|| aircraft.preset_empty_mass())?,
            from_preset: own.is_none(),
        })
    }

    /// Returns the maximum takeoff mass of the active configuration, or `None` if it has
    /// none.
    pub fn active_max_takeoff_mass(&self) -> Option<PositiveMass> {
        let (aircraft, configuration) = self.active()?;
        aircraft.max_takeoff_mass(configuration)
    }

    /// Returns the arm of the empty aircraft in the active configuration.
    pub fn active_empty_arm_meters(&self) -> Option<f64> {
        let (_, configuration) = self.active()?;
        configuration.empty_arm_meters
    }

    /// Returns the limits of the center of gravity of the active configuration, or `None`
    /// if it has none.
    pub fn active_center_of_gravity_limits(&self) -> Option<CenterOfGravityLimits> {
        let (aircraft, configuration) = self.active()?;
        aircraft.center_of_gravity_limits(configuration)
    }

    /// Returns the known arms of the seats of the active aircraft.
    pub fn active_seat_arms(&self) -> SeatArms {
        let aircraft = self.active().map(|(aircraft, _)| aircraft);
        aircraft.map_or_else(SeatArms::default, Aircraft::seat_arms)
    }

    /// Returns the arm of the baggage in the active aircraft.
    pub fn active_baggage_arm_meters(&self) -> Option<f64> {
        let (aircraft, _) = self.active()?;
        aircraft.baggage_arm_meters()
    }

    /// Returns the arm of the fuel in the active aircraft.
    pub fn active_fuel_arm_meters(&self) -> Option<f64> {
        let (aircraft, _) = self.active()?;
        aircraft.fuel.or(aircraft.preset_fuel()).arm_meters
    }

    /// Returns the seats of the active aircraft. Unknown seats count as one seat.
    pub fn active_seats(&self) -> SeatLayout {
        self.active()
            .and_then(|(aircraft, _)| aircraft.seats())
            .unwrap_or(SeatLayout::One)
    }

    /// Returns the engine of the active aircraft, or `None` if it is not known.
    pub fn active_engine(&self) -> Option<Engine> {
        let (aircraft, _) = self.active()?;
        aircraft.engine()
    }

    /// Returns the fuel on board of the active aircraft, up to its fuel capacity.
    ///
    /// It is zero if the capacity is not known, or if the engine needs no fuel.
    pub fn active_fuel_on_board(&self) -> FuelAmount {
        let aircraft = self.active().map(|(aircraft, _)| aircraft);
        aircraft.map(Aircraft::fuel_on_board).unwrap_or_default()
    }

    /// Returns the removable equipment of the active aircraft.
    pub fn active_equipment(&self) -> Vec<PublishedEquipment> {
        let aircraft = self.active().map(|(aircraft, _)| aircraft);
        aircraft.map_or_else(Vec::new, Aircraft::published_equipment)
    }

    /// Returns the trim ballast of the active aircraft.
    pub fn active_trim_ballast(&self) -> Vec<PublishedTrimBallast> {
        let aircraft = self.active().map(|(aircraft, _)| aircraft);
        aircraft.map_or_else(Vec::new, Aircraft::published_trim_ballast)
    }

    /// Returns the water tanks of the active configuration. Unknown tanks count as
    /// no tanks.
    pub fn active_water_tanks(&self) -> WaterTanks {
        self.active()
            .and_then(|(aircraft, configuration)| aircraft.water_tanks(configuration))
            .unwrap_or_default()
    }

    /// Returns the profiles with the names from the presets.
    pub fn published(&self) -> PublishedAircraftProfiles {
        PublishedAircraftProfiles {
            active_aircraft_id: self.active_aircraft_id,
            active_configuration_id: self.active_configuration_id,
            aircraft: self.aircraft.iter().map(Aircraft::published).collect(),
        }
    }

    /// Adds an aircraft to the end of the list, and makes its configuration `fly`
    /// the active one.
    ///
    /// # Errors
    ///
    /// Returns an error if the aircraft has no registration or no configuration,
    /// if it has preset IDs that no preset has, or if it does not have the
    /// configuration `fly`.
    pub fn add(
        &mut self,
        aircraft: Aircraft,
        fly: Option<AircraftConfigurationId>,
    ) -> Result<(), AddAircraftError> {
        let registration = aircraft.registration.as_deref().unwrap_or_default();
        if registration.trim().is_empty() {
            return Err(AddAircraftError::MissingRegistration);
        }
        let mut configurations = aircraft.configurations.iter();
        if configurations.len() == 0 {
            return Err(AddAircraftError::MissingConfiguration);
        }
        if configurations.any(|configuration| aircraft.has_unknown_preset(configuration)) {
            return Err(AddAircraftError::UnknownPreset);
        }
        if let Some(fly) = fly {
            let mut configurations = aircraft.configurations.iter();
            if !configurations.any(|configuration| configuration.id == fly) {
                return Err(AddAircraftError::UnknownConfiguration);
            }
            self.active_aircraft_id = aircraft.id;
            self.active_configuration_id = fly;
        }
        self.aircraft.push(aircraft);
        Ok(())
    }

    /// Adds a configuration to the end of the list of an aircraft. The active
    /// configuration stays the same.
    ///
    /// # Errors
    ///
    /// Returns an error if the aircraft or the source does not exist, or if the
    /// configuration cannot have this name.
    pub fn add_configuration(
        &mut self,
        aircraft_id: AircraftId,
        id: AircraftConfigurationId,
        name: String,
        source: AircraftConfigurationSource,
    ) -> Result<(), AddConfigurationError> {
        let mut aircraft = self.aircraft.iter_mut();
        let aircraft = aircraft
            .find(|aircraft| aircraft.id == aircraft_id)
            .ok_or(AddConfigurationError::UnknownAircraft)?;
        let configuration = match source {
            AircraftConfigurationSource::Copy { configuration_id } => {
                let mut configurations = aircraft.configurations.iter();
                let source = configurations
                    .find(|configuration| configuration.id == configuration_id)
                    .ok_or(AddConfigurationError::UnknownConfiguration)?;
                AircraftConfiguration {
                    id,
                    ..source.clone()
                }
            }
            AircraftConfigurationSource::Preset {
                preset_configuration_id,
            } => {
                let configuration = AircraftConfiguration::from_preset(id, preset_configuration_id);
                if aircraft.has_unknown_preset(&configuration) {
                    return Err(AddConfigurationError::UnknownPreset);
                }
                configuration
            }
        };
        let name = aircraft.own_configuration_name(&configuration, Some(name))?;
        aircraft.configurations.push(AircraftConfiguration {
            name,
            ..configuration
        });
        Ok(())
    }

    /// Makes a configuration of an aircraft the active one.
    ///
    /// # Errors
    ///
    /// Returns an error if the aircraft does not exist, or if it does not have
    /// this configuration.
    pub fn select(
        &mut self,
        aircraft_id: AircraftId,
        configuration_id: AircraftConfigurationId,
    ) -> Result<(), UnknownAircraft> {
        self.configuration(aircraft_id, configuration_id)
            .ok_or(UnknownAircraft)?;
        self.active_aircraft_id = aircraft_id;
        self.active_configuration_id = configuration_id;
        Ok(())
    }

    /// Changes one value of an aircraft.
    ///
    /// # Errors
    ///
    /// Returns an error if the aircraft or the configuration does not exist, if
    /// the new registration is blank, or if the configuration cannot have the new
    /// name.
    pub fn change(
        &mut self,
        id: AircraftId,
        change: AircraftChange,
    ) -> Result<(), ChangeAircraftError> {
        let mut aircraft = self.aircraft.iter_mut();
        let aircraft = aircraft
            .find(|aircraft| aircraft.id == id)
            .ok_or(ChangeAircraftError::Unknown)?;
        match change {
            AircraftChange::Registration { registration } => {
                if registration.trim().is_empty() {
                    return Err(ChangeAircraftError::MissingRegistration);
                }
                aircraft.registration = Some(registration);
            }
            AircraftChange::CompetitionId { competition_id } => {
                aircraft.competition_id = competition_id;
            }
            AircraftChange::TypeName { type_name } => {
                let preset_type_name = aircraft.preset().map(|preset| preset.name);
                aircraft.type_name =
                    type_name.filter(|name| Some(name.as_str()) != preset_type_name);
            }
            AircraftChange::Seats { seats } => {
                let preset = aircraft.preset_seats();
                aircraft.seats = seats.filter(|seats| Some(*seats) != preset);
            }
            AircraftChange::SeatArm { seat, arm_meters } => {
                let preset = aircraft.preset_seat_arms().of(seat);
                let own = arm_meters.filter(|arm| Some(*arm) != preset);
                aircraft.seat_arms.set(seat, own);
            }
            AircraftChange::BaggageArm { arm_meters } => {
                let preset = aircraft.preset_baggage_arm_meters();
                aircraft.baggage_arm_meters = arm_meters.filter(|arm| Some(*arm) != preset);
            }
            AircraftChange::Engine { engine } => {
                let preset = aircraft.preset_engine();
                aircraft.engine = engine.filter(|engine| Some(*engine) != preset);
            }
            AircraftChange::FuelCapacity { capacity_liters } => {
                let preset = aircraft.preset_fuel().capacity_liters;
                aircraft.fuel.capacity_liters =
                    capacity_liters.filter(|capacity| Some(*capacity) != preset);
            }
            AircraftChange::FuelConsumption {
                consumption_liters_per_hour,
            } => {
                let preset = aircraft.preset_fuel().consumption_liters_per_hour;
                aircraft.fuel.consumption_liters_per_hour =
                    consumption_liters_per_hour.filter(|consumption| Some(*consumption) != preset);
            }
            AircraftChange::FuelArm { arm_meters } => {
                let preset = aircraft.preset_fuel().arm_meters;
                aircraft.fuel.arm_meters = arm_meters.filter(|arm| Some(*arm) != preset);
            }
            AircraftChange::FuelOnBoard { liters } => {
                aircraft.fuel_on_board_liters = liters;
                aircraft.fuel_on_board_liters = aircraft.fuel_on_board();
            }
            AircraftChange::Equipment { equipment } => aircraft.set_equipment(equipment),
            AircraftChange::EquipmentOnBoard { name, on_board } => {
                let equipment = aircraft.equipment();
                let Some(changed) = equipment.get(&name) else {
                    return Ok(());
                };
                if aircraft.is_on_board(changed) != on_board {
                    let items = equipment.iter();
                    let items = items
                        .filter(|item| aircraft.is_on_board(item) != (item.name == changed.name));
                    aircraft.equipment_on_board =
                        Some(items.map(|item| item.name.clone()).collect());
                }
            }
            AircraftChange::TrimBallast { trim_ballast } => aircraft.set_trim_ballast(trim_ballast),
            AircraftChange::TrimBallastPieces { name, pieces } => {
                let trim_ballast = aircraft.trim_ballast();
                let Some(changed) = trim_ballast.get(&name) else {
                    return Ok(());
                };
                let pieces = trim_ballast.iter().map(|ballast| {
                    let pieces = if ballast.name == changed.name {
                        pieces.min(ballast.max_pieces())
                    } else {
                        aircraft.pieces_on_board(ballast)
                    };
                    (ballast.name.clone(), pieces)
                });
                aircraft.trim_ballast_pieces = pieces.filter(|(_, pieces)| *pieces > 0).collect();
            }
            AircraftChange::AddRadioId { radio_id } => {
                if !aircraft.radio_ids.contains(&radio_id) {
                    aircraft.radio_ids.push(radio_id);
                }
            }
            AircraftChange::RemoveRadioId { radio_id } => {
                aircraft.radio_ids.retain(|id| *id != radio_id);
            }
            AircraftChange::ConfigurationName {
                configuration_id,
                name,
            } => {
                let mut configurations = aircraft.configurations.iter();
                let index = configurations
                    .position(|configuration| configuration.id == configuration_id)
                    .ok_or(ChangeAircraftError::UnknownConfiguration)?;
                let name =
                    aircraft.own_configuration_name(&aircraft.configurations[index], name)?;
                aircraft.configurations[index].name = name;
            }
            AircraftChange::Polar {
                configuration_id,
                polar,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset_polar = preset.and_then(preset_polar);
                configuration.polar = polar.filter(|polar| Some(*polar) != preset_polar);
            }
            AircraftChange::WingArea {
                configuration_id,
                wing_area,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset_wing_area = preset.and_then(preset_wing_area);
                configuration.wing_area = wing_area.filter(|area| Some(*area) != preset_wing_area);
            }
            AircraftChange::WaterTanks {
                configuration_id,
                water_tanks,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                // Without tanks from the preset, an empty list does not say more than
                // no list.
                let preset_water_tanks = preset.and_then(preset_water_tanks).unwrap_or_default();
                configuration.water_tanks =
                    water_tanks.filter(|tanks| *tanks != preset_water_tanks);
            }
            AircraftChange::StallSpeed {
                configuration_id,
                stall_speed,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset = preset.map(AircraftSpeeds::from).unwrap_or_default();
                let own = stall_speed.filter(|speed| Some(*speed) != preset.stall_speed);
                configuration.speeds.stall_speed = own;
            }
            AircraftChange::Vne {
                configuration_id,
                vne,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset = preset.map(AircraftSpeeds::from).unwrap_or_default();
                configuration.speeds.vne = vne.filter(|vne| Some(vne) != preset.vne.as_ref());
            }
            AircraftChange::Speed {
                configuration_id,
                kind,
                speed,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let mut preset = preset.map(AircraftSpeeds::from).unwrap_or_default();
                let preset = *preset.speed_mut(kind);
                *configuration.speeds.speed_mut(kind) =
                    speed.filter(|speed| Some(*speed) != preset);
            }
            AircraftChange::Flaps {
                configuration_id,
                flaps,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                // Without flaps from the preset, an empty list does not say more than
                // no list.
                let preset_flaps = preset.and_then(preset_flaps).unwrap_or_default();
                configuration.flaps = flaps.filter(|flaps| *flaps != preset_flaps);
            }
            AircraftChange::DmstIndex {
                configuration_id,
                dmst_index,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset = preset.and_then(preset_dmst_index);
                configuration.dmst_index = dmst_index.filter(|index| Some(*index) != preset);
            }
            AircraftChange::OlcHandicap {
                configuration_id,
                olc_handicap,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset = preset.and_then(preset_olc_handicap);
                configuration.olc_handicap =
                    olc_handicap.filter(|handicap| Some(*handicap) != preset);
            }
            AircraftChange::EmptyMass {
                configuration_id,
                empty_mass,
            } => {
                let (configuration, _) = aircraft.configuration_mut(configuration_id)?;
                configuration.empty_mass = empty_mass;
            }
            AircraftChange::EmptyArm {
                configuration_id,
                arm_meters,
            } => {
                let (configuration, _) = aircraft.configuration_mut(configuration_id)?;
                configuration.empty_arm_meters = arm_meters;
            }
            AircraftChange::CenterOfGravityLimits {
                configuration_id,
                limits,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset = preset.and_then(preset_center_of_gravity_limits);
                configuration.center_of_gravity_limits =
                    limits.filter(|limits| Some(limits) != preset.as_ref());
            }
            AircraftChange::MaxTakeoffMass {
                configuration_id,
                max_takeoff_mass,
            } => {
                let (configuration, preset) = aircraft.configuration_mut(configuration_id)?;
                let preset = preset.and_then(preset_max_takeoff_mass);
                configuration.max_takeoff_mass =
                    max_takeoff_mass.filter(|mass| Some(*mass) != preset);
            }
        }
        Ok(())
    }

    /// Removes an aircraft.
    ///
    /// # Errors
    ///
    /// Returns an error if the aircraft is active or does not exist.
    pub fn remove(&mut self, id: AircraftId) -> Result<(), RemoveAircraftError> {
        if id == self.active_aircraft_id {
            return Err(RemoveAircraftError::Active);
        }
        let mut aircraft = self.aircraft.iter();
        let index = aircraft
            .position(|aircraft| aircraft.id == id)
            .ok_or(RemoveAircraftError::Unknown)?;
        self.aircraft.remove(index);
        Ok(())
    }

    /// Removes a configuration of an aircraft.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration is active, if the aircraft has no
    /// other configuration, or if the aircraft does not have this configuration.
    pub fn remove_configuration(
        &mut self,
        aircraft_id: AircraftId,
        id: AircraftConfigurationId,
    ) -> Result<(), RemoveConfigurationError> {
        if id == self.active_configuration_id {
            return Err(RemoveConfigurationError::Active);
        }
        let mut aircraft = self.aircraft.iter_mut();
        let aircraft = aircraft
            .find(|aircraft| aircraft.id == aircraft_id)
            .ok_or(RemoveConfigurationError::Unknown)?;
        let mut configurations = aircraft.configurations.iter();
        let index = configurations
            .position(|configuration| configuration.id == id)
            .ok_or(RemoveConfigurationError::Unknown)?;
        if aircraft.configurations.len() == 1 {
            return Err(RemoveConfigurationError::Last);
        }
        aircraft.configurations.remove(index);
        Ok(())
    }

    fn active(&self) -> Option<(&Aircraft, &AircraftConfiguration)> {
        self.configuration(self.active_aircraft_id, self.active_configuration_id)
    }

    fn configuration(
        &self,
        aircraft_id: AircraftId,
        id: AircraftConfigurationId,
    ) -> Option<(&Aircraft, &AircraftConfiguration)> {
        let mut aircraft = self.aircraft.iter();
        let aircraft = aircraft.find(|aircraft| aircraft.id == aircraft_id)?;
        let mut configurations = aircraft.configurations.iter();
        let configuration = configurations.find(|configuration| configuration.id == id)?;
        Some((aircraft, configuration))
    }
}

impl<'de> Deserialize<'de> for AircraftProfiles {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Fields {
            active_aircraft_id: AircraftId,
            active_configuration_id: AircraftConfigurationId,
            aircraft: Vec<Aircraft>,
        }

        let fields = Fields::deserialize(deserializer)?;
        let profiles = Self {
            active_aircraft_id: fields.active_aircraft_id,
            active_configuration_id: fields.active_configuration_id,
            aircraft: fields.aircraft,
        };
        match profiles.active() {
            Some(_) => Ok(profiles),
            None => Err(serde::de::Error::custom(
                "the active aircraft configuration does not exist",
            )),
        }
    }
}

impl Aircraft {
    /// Returns whether a configuration refers to a preset that this version of
    /// Updraft does not know.
    pub fn has_unknown_preset(&self, configuration: &AircraftConfiguration) -> bool {
        let refers_to_preset =
            self.preset_id.is_some() || configuration.preset_configuration_id.is_some();
        refers_to_preset && self.preset_configuration(configuration).is_none()
    }

    fn preset(&self) -> Option<&'static Preset> {
        preset(self.preset_id.as_deref()?)
    }

    /// Returns the typical empty mass from the preset. All its configurations have the same.
    fn preset_empty_mass(&self) -> Option<PositiveMass> {
        let empty_mass = self.preset()?.typical_empty_mass?;
        PositiveMass::try_from(empty_mass.as_kilograms()).ok()
    }

    fn preset_seats(&self) -> Option<SeatLayout> {
        self.preset()?.seats.map(SeatLayout::from)
    }

    /// Returns the arms of the seats from the preset. They have no meaning for other seats
    /// than the seats of the preset.
    fn preset_seat_arms(&self) -> SeatArms {
        let seats = self.preset().and_then(|preset| preset.seats);
        let seats = seats.filter(|_| self.seats() == self.preset_seats());
        seats.map(SeatArms::from).unwrap_or_default()
    }

    /// Returns the own arms of the seats with the missing arms from the preset.
    fn seat_arms(&self) -> SeatArms {
        self.seat_arms.or(self.preset_seat_arms())
    }

    /// Returns the own arm of the baggage, or the arm from the preset.
    fn baggage_arm_meters(&self) -> Option<f64> {
        self.baggage_arm_meters.or(self.preset_baggage_arm_meters())
    }

    fn preset_baggage_arm_meters(&self) -> Option<f64> {
        self.preset()?.baggage_arm.map(Length::as_meters)
    }

    fn preset_engine(&self) -> Option<Engine> {
        self.preset()?.engine.map(Engine::from)
    }

    /// Returns the own engine, or the engine from the preset. `None` means that it is not
    /// known.
    fn engine(&self) -> Option<Engine> {
        self.engine.or(self.preset_engine())
    }

    /// Returns the fuel on board, up to the fuel capacity.
    fn fuel_on_board(&self) -> FuelAmount {
        let density = self.engine().and_then(Engine::fuel_density);
        let capacity = density.and_then(|_| self.fuel.or(self.preset_fuel()).capacity_liters);
        self.fuel_on_board_liters.at_most(capacity)
    }

    fn preset_fuel(&self) -> Fuel {
        let fuel = self.preset().and_then(|preset| preset.fuel);
        fuel.map(Fuel::from).unwrap_or_default()
    }

    /// Returns the removable equipment from the preset, with the propulsion equipment first.
    fn preset_equipment(&self) -> NamedList<Equipment> {
        let equipment = self.preset().and_then(|preset| {
            let items = [preset.propulsion_equipment, preset.removable_equipment].concat();
            let items = items.iter().map(Equipment::try_from);
            items.collect::<Result<Vec<_>, _>>().ok()?.try_into().ok()
        });
        equipment.unwrap_or_default()
    }

    fn preset_trim_ballast(&self) -> NamedList<TrimBallast> {
        let trim_ballast = self.preset().and_then(|preset| {
            let ballast = TrimBallast::try_from(preset.trim_ballast?).ok()?;
            vec![ballast].try_into().ok()
        });
        trim_ballast.unwrap_or_default()
    }

    /// Returns whether an item is propulsion equipment of the preset.
    fn is_propulsion_equipment(&self, item: &Equipment) -> bool {
        let equipment = self.preset().map(|preset| preset.propulsion_equipment);
        let mut equipment = equipment.unwrap_or_default().iter();
        equipment.any(|propulsion| item.has_name(propulsion.name))
    }

    /// Returns the own removable equipment, or the equipment from the preset.
    fn equipment(&self) -> NamedList<Equipment> {
        let own = self.equipment.clone();
        own.unwrap_or_else(|| self.preset_equipment())
    }

    /// Returns the own trim ballast, or the trim ballast from the preset.
    fn trim_ballast(&self) -> NamedList<TrimBallast> {
        let own = self.trim_ballast.clone();
        own.unwrap_or_else(|| self.preset_trim_ballast())
    }

    fn is_on_board(&self, item: &Equipment) -> bool {
        match &self.equipment_on_board {
            Some(names) => names.iter().any(|name| item.has_name(name)),
            None => self.is_propulsion_equipment(item),
        }
    }

    /// Returns the number of pieces on board, up to the highest permitted number.
    fn pieces_on_board(&self, ballast: &TrimBallast) -> u32 {
        let mut pieces = self.trim_ballast_pieces.iter();
        let pieces = pieces.find(|(name, _)| ballast.has_name(name));
        pieces
            .map_or(0, |(_, pieces)| *pieces)
            .min(ballast.max_pieces())
    }

    fn published_equipment(&self) -> Vec<PublishedEquipment> {
        let equipment = self.equipment();
        let items = equipment.iter().map(|item| PublishedEquipment {
            on_board: self.is_on_board(item),
            item: item.clone(),
        });
        items.collect()
    }

    fn published_trim_ballast(&self) -> Vec<PublishedTrimBallast> {
        let trim_ballast = self.trim_ballast();
        let ballasts = trim_ballast.iter().map(|ballast| PublishedTrimBallast {
            pieces: self.pieces_on_board(ballast),
            max_pieces: ballast.max_pieces(),
            ballast: ballast.clone(),
        });
        ballasts.collect()
    }

    /// Replaces the equipment. `None` restores the equipment from the preset.
    ///
    /// A changed item stays on board. An item that the pilot adds is on board.
    fn set_equipment(&mut self, equipment: Option<NamedList<Equipment>>) {
        let old = self.equipment();
        let preset = self.preset_equipment();
        let own = equipment.filter(|equipment| *equipment != preset);
        let new = own.clone().unwrap_or(preset);
        if new != old {
            let items = new.iter().enumerate();
            let items = items.filter(|(index, item)| match old.previous(&new, *index) {
                Some(previous) => self.is_on_board(previous),
                None => own.is_some() || self.is_propulsion_equipment(item),
            });
            self.equipment_on_board = Some(items.map(|(_, item)| item.name.clone()).collect());
        }
        self.equipment = own;
    }

    /// Replaces the trim ballast. `None` restores the trim ballast from the preset.
    ///
    /// A changed trim ballast keeps the pieces on board that fit.
    fn set_trim_ballast(&mut self, trim_ballast: Option<NamedList<TrimBallast>>) {
        let old = self.trim_ballast();
        let preset = self.preset_trim_ballast();
        let own = trim_ballast.filter(|trim_ballast| *trim_ballast != preset);
        let new = own.clone().unwrap_or(preset);
        let pieces = new.iter().enumerate().filter_map(|(index, ballast)| {
            let pieces = self.pieces_on_board(old.previous(&new, index)?);
            Some((ballast.name.clone(), pieces.min(ballast.max_pieces())))
        });
        self.trim_ballast_pieces = pieces.filter(|(_, pieces)| *pieces > 0).collect();
        self.trim_ballast = own;
    }

    fn preset_configuration(
        &self,
        configuration: &AircraftConfiguration,
    ) -> Option<&'static PresetConfiguration> {
        preset_configuration(self.preset(), configuration)
    }

    /// Returns the own name of a configuration, or the name from the preset.
    fn configuration_name<'a>(&self, configuration: &'a AircraftConfiguration) -> Option<&'a str> {
        let preset = self.preset_configuration(configuration);
        let name = configuration.name.as_deref();
        name.or_else(|| preset.and_then(|preset| preset.name))
    }

    /// Returns the own name that a configuration stores for a new name. `None` is
    /// the name from the preset.
    ///
    /// Names that differ only in uppercase and lowercase are the same name,
    /// because the pilot must be able to tell the configurations apart.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is blank, or if another configuration of this
    /// aircraft has it.
    fn own_configuration_name(
        &self,
        configuration: &AircraftConfiguration,
        name: Option<String>,
    ) -> Result<Option<String>, ConfigurationNameError> {
        let preset = self.preset_configuration(configuration);
        let preset_name = preset.and_then(|preset| preset.name);
        let name = name.filter(|name| Some(name.as_str()) != preset_name);

        let key = |name: &str| name.trim().to_lowercase();
        let new = key(name.as_deref().or(preset_name).unwrap_or_default());
        if new.is_empty() {
            return Err(ConfigurationNameError::Missing);
        }
        let configurations = self.configurations.iter();
        let mut others = configurations.filter(|other| other.id != configuration.id);
        if others.any(|other| self.configuration_name(other).map(key).as_ref() == Some(&new)) {
            return Err(ConfigurationNameError::Used);
        }
        Ok(name)
    }

    /// Returns the own polar of a configuration, or the polar from the preset.
    fn polar(&self, configuration: &AircraftConfiguration) -> Option<AircraftPolar> {
        let preset = self.preset_configuration(configuration);
        configuration
            .polar
            .or_else(|| preset.and_then(preset_polar))
    }

    /// Returns the own wing area of a configuration, or the wing area from the preset.
    fn wing_area(&self, configuration: &AircraftConfiguration) -> Option<WingArea> {
        let preset = self.preset_configuration(configuration);
        configuration
            .wing_area
            .or_else(|| preset.and_then(preset_wing_area))
    }

    /// Returns the own maximum takeoff mass of a configuration, or the mass from the
    /// preset.
    fn max_takeoff_mass(&self, configuration: &AircraftConfiguration) -> Option<PositiveMass> {
        let preset = self.preset_configuration(configuration);
        configuration
            .max_takeoff_mass
            .or_else(|| preset.and_then(preset_max_takeoff_mass))
    }

    /// Returns the own seats, or the seats from the preset. `None` means that they are
    /// not known.
    fn seats(&self) -> Option<SeatLayout> {
        self.seats.or(self.preset_seats())
    }

    /// Returns the own limits of the center of gravity, or the limits from the preset.
    fn center_of_gravity_limits(
        &self,
        configuration: &AircraftConfiguration,
    ) -> Option<CenterOfGravityLimits> {
        let preset = self.preset_configuration(configuration);
        let own = configuration.center_of_gravity_limits.clone();
        own.or_else(|| preset.and_then(preset_center_of_gravity_limits))
    }

    /// Returns the own water tanks of a configuration, or the tanks from the preset.
    /// `None` means that they are not known.
    fn water_tanks(&self, configuration: &AircraftConfiguration) -> Option<WaterTanks> {
        let preset = self.preset_configuration(configuration);
        let own = configuration.water_tanks.clone();
        own.or_else(|| preset.and_then(preset_water_tanks))
    }

    /// Returns a configuration of this aircraft and its preset.
    fn configuration_mut(
        &mut self,
        id: AircraftConfigurationId,
    ) -> Result<
        (
            &mut AircraftConfiguration,
            Option<&'static PresetConfiguration>,
        ),
        ChangeAircraftError,
    > {
        let preset = self.preset();
        let mut configurations = self.configurations.iter_mut();
        let configuration = configurations
            .find(|configuration| configuration.id == id)
            .ok_or(ChangeAircraftError::UnknownConfiguration)?;
        let preset = preset_configuration(preset, configuration);
        Ok((configuration, preset))
    }

    fn published_configuration(
        &self,
        configuration: &AircraftConfiguration,
    ) -> PublishedAircraftConfiguration {
        let preset = self.preset_configuration(configuration);
        let preset_polar = preset.and_then(preset_polar);
        let preset_speeds = preset.map(AircraftSpeeds::from).unwrap_or_default();
        let preset_flaps = preset.and_then(preset_flaps);
        let preset_dmst_index = preset.and_then(preset_dmst_index);
        let preset_olc_handicap = preset.and_then(preset_olc_handicap);
        PublishedAircraftConfiguration {
            id: configuration.id,
            preset_configuration_id: configuration.preset_configuration_id.clone(),
            name: self.configuration_name(configuration).map(Into::into),
            preset_name: preset.and_then(|preset| preset.name),
            polar: self.polar(configuration).map(|polar| polar.published()),
            preset_polar: preset_polar.map(|polar| polar.published()),
            wing_area: self.wing_area(configuration),
            preset_wing_area: preset.and_then(preset_wing_area),
            water_tanks: self.water_tanks(configuration),
            preset_water_tanks: preset.and_then(preset_water_tanks),
            speeds: configuration.speeds.clone().or(preset_speeds.clone()),
            preset_speeds,
            flaps: configuration.flaps.clone().or_else(|| preset_flaps.clone()),
            preset_flaps,
            dmst_index: configuration.dmst_index.or(preset_dmst_index),
            preset_dmst_index,
            olc_handicap: configuration.olc_handicap.or(preset_olc_handicap),
            preset_olc_handicap,
            empty_mass: configuration.empty_mass.or(self.preset_empty_mass()),
            empty_mass_from_preset: configuration.empty_mass.is_none()
                && self.preset_empty_mass().is_some(),
            preset_empty_mass: self.preset_empty_mass(),
            empty_arm_meters: configuration.empty_arm_meters,
            max_takeoff_mass: self.max_takeoff_mass(configuration),
            preset_max_takeoff_mass: preset.and_then(preset_max_takeoff_mass),
            center_of_gravity_limits: self.center_of_gravity_limits(configuration),
            preset_center_of_gravity_limits: preset.and_then(preset_center_of_gravity_limits),
        }
    }

    fn published(&self) -> PublishedAircraft {
        let configurations = self.configurations.iter();
        let preset_type_name = self.preset().map(|preset| preset.name);
        let type_name = self.type_name.as_deref().or(preset_type_name);
        PublishedAircraft {
            id: self.id,
            registration: self.registration.clone(),
            competition_id: self.competition_id.clone(),
            radio_ids: self.radio_ids.clone(),
            type_name: type_name.map(Into::into),
            preset_id: self.preset_id.clone(),
            preset_type_name,
            seats: self.seats(),
            preset_seats: self.preset_seats(),
            seat_arms: self.seat_arms(),
            preset_seat_arms: self.preset_seat_arms(),
            baggage_arm_meters: self.baggage_arm_meters(),
            preset_baggage_arm_meters: self.preset_baggage_arm_meters(),
            engine: self.engine(),
            preset_engine: self.preset_engine(),
            fuel: self.fuel.or(self.preset_fuel()),
            preset_fuel: self.preset_fuel(),
            fuel_on_board_liters: self.fuel_on_board(),
            equipment: self.published_equipment(),
            preset_equipment: self.preset_equipment(),
            trim_ballast: self.published_trim_ballast(),
            preset_trim_ballast: self.preset_trim_ballast(),
            configurations: configurations
                .map(|configuration| self.published_configuration(configuration))
                .collect(),
        }
    }
}

/// The empty mass of the active configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmptyMass {
    pub mass: PositiveMass,
    /// Whether this is the typical mass from the preset. The mass of the real aircraft is
    /// then not known.
    pub from_preset: bool,
}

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
    /// from the preset.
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

fn presets() -> impl Iterator<Item = &'static Preset> {
    FAMILIES.iter().flat_map(|family| family.presets)
}

fn preset(id: &str) -> Option<&'static Preset> {
    presets().find(|preset| preset.id == id)
}

fn preset_configuration(
    preset: Option<&'static Preset>,
    configuration: &AircraftConfiguration,
) -> Option<&'static PresetConfiguration> {
    let id = configuration.preset_configuration_id.as_deref()?;
    preset?
        .configurations
        .iter()
        .find(|configuration| configuration.id == id)
}

fn preset_polar(preset: &PresetConfiguration) -> Option<AircraftPolar> {
    AircraftPolar::try_from(preset.polar).ok()
}

fn preset_wing_area(preset: &PresetConfiguration) -> Option<WingArea> {
    WingArea::try_from(preset.wing_area?.as_square_meters()).ok()
}

fn preset_water_tanks(preset: &PresetConfiguration) -> Option<WaterTanks> {
    WaterTanks::try_from(preset.water_tanks?).ok()
}

fn preset_flaps(preset: &PresetConfiguration) -> Option<Flaps> {
    Flaps::try_from(preset.flaps?).ok()
}

fn preset_dmst_index(preset: &PresetConfiguration) -> Option<Handicap> {
    Handicap::try_from(preset.dmst_index?).ok()
}

fn preset_olc_handicap(preset: &PresetConfiguration) -> Option<Handicap> {
    Handicap::try_from(preset.olc_handicap?).ok()
}

fn preset_max_takeoff_mass(preset: &PresetConfiguration) -> Option<PositiveMass> {
    PositiveMass::try_from(preset.max_takeoff_mass?.as_kilograms()).ok()
}

fn preset_center_of_gravity_limits(preset: &PresetConfiguration) -> Option<CenterOfGravityLimits> {
    let caution_share = preset.center_of_gravity_caution_share;
    CenterOfGravityLimits::from_preset(preset.center_of_gravity_limits?, caution_share).ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AddAircraftError {
    #[error("The aircraft has no registration")]
    MissingRegistration,
    #[error("The aircraft has no configuration")]
    MissingConfiguration,
    #[error("Unknown aircraft preset")]
    UnknownPreset,
    #[error("The aircraft does not have the active configuration")]
    UnknownConfiguration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Unknown aircraft or aircraft configuration")]
pub struct UnknownAircraft;

/// The reason why an [`AircraftConfiguration`] cannot have a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigurationNameError {
    #[error("The aircraft configuration has no name")]
    Missing,
    #[error("Another configuration of the aircraft has this name")]
    Used,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AddConfigurationError {
    #[error("Unknown aircraft")]
    UnknownAircraft,
    #[error("Unknown aircraft configuration")]
    UnknownConfiguration,
    #[error("Unknown aircraft preset")]
    UnknownPreset,
    #[error(transparent)]
    Name(#[from] ConfigurationNameError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ChangeAircraftError {
    #[error("Unknown aircraft")]
    Unknown,
    #[error("Unknown aircraft configuration")]
    UnknownConfiguration,
    #[error("The aircraft has no registration")]
    MissingRegistration,
    #[error(transparent)]
    ConfigurationName(#[from] ConfigurationNameError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RemoveAircraftError {
    #[error("Unknown aircraft")]
    Unknown,
    #[error("The active aircraft cannot be removed")]
    Active,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RemoveConfigurationError {
    #[error("Unknown aircraft or aircraft configuration")]
    Unknown,
    #[error("The active aircraft configuration cannot be removed")]
    Active,
    #[error("The last configuration of an aircraft cannot be removed")]
    Last,
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_err_eq, assert_none, assert_ok, assert_some};
    use serde_json::json;

    const AIRCRAFT: AircraftId = AircraftId(Uuid::from_u128(1));
    const CONFIGURATION: AircraftConfigurationId = AircraftConfigurationId(Uuid::from_u128(2));

    fn reference_mass(profiles: &AircraftProfiles) -> f64 {
        let polar = assert_some!(profiles.active_polar());
        polar.reference_mass().as_kilograms()
    }

    #[test]
    fn profiles_serialize_to_json_and_back() {
        let profiles = AircraftProfiles::example(AIRCRAFT, CONFIGURATION);
        insta::assert_json_snapshot!(profiles, @r#"
        {
          "activeAircraftId": "00000000-0000-0000-0000-000000000001",
          "activeConfigurationId": "00000000-0000-0000-0000-000000000002",
          "aircraft": [
            {
              "id": "00000000-0000-0000-0000-000000000001",
              "registration": null,
              "competitionId": null,
              "radioIds": [],
              "typeName": null,
              "presetId": "ls-8",
              "seats": null,
              "seatArms": {
                "frontMeters": null,
                "rearMeters": null
              },
              "baggageArmMeters": null,
              "engine": null,
              "fuel": {
                "capacityLiters": null,
                "consumptionLitersPerHour": null,
                "armMeters": null
              },
              "fuelOnBoardLiters": 0.0,
              "equipment": null,
              "equipmentOnBoard": null,
              "trimBallast": null,
              "trimBallastPieces": {},
              "configurations": [
                {
                  "id": "00000000-0000-0000-0000-000000000002",
                  "presetConfigurationId": "15m",
                  "name": null,
                  "polar": null,
                  "wingArea": null,
                  "waterTanks": null,
                  "speeds": {
                    "stallSpeed": null,
                    "minApproach": null,
                    "vra": null,
                    "va": null,
                    "vne": null,
                    "maxWinchLaunch": null,
                    "maxAerotow": null,
                    "maxLandingGear": null,
                    "maxAirbrake": null
                  },
                  "flaps": null,
                  "dmstIndex": null,
                  "olcHandicap": null,
                  "emptyMass": null,
                  "emptyArmMeters": null,
                  "maxTakeoffMass": null,
                  "centerOfGravityLimits": null
                }
              ]
            }
          ]
        }
        "#);

        let json = assert_ok!(serde_json::to_string(&profiles));
        let restored: AircraftProfiles = assert_ok!(serde_json::from_str(&json));
        assert_eq!(restored, profiles);
    }

    #[test]
    fn identity_serializes_to_json_and_back() {
        let mut json = assert_ok!(serde_json::to_value(AircraftProfiles::example(
            AIRCRAFT,
            CONFIGURATION,
        )));
        json["aircraft"][0]["registration"] = json!("D-1234");
        json["aircraft"][0]["competitionId"] = json!("aB");
        json["aircraft"][0]["radioIds"] = json!(["DD1234", "00000F"]);

        let profiles: AircraftProfiles = assert_ok!(serde_json::from_value(json.clone()));
        let [aircraft] = profiles.aircraft() else {
            panic!("expected one aircraft");
        };
        claims::assert_some_eq!(&aircraft.registration, "D-1234");
        claims::assert_some_eq!(&aircraft.competition_id, "aB");
        assert_eq!(aircraft.radio_ids, [RadioId(0xDD1234), RadioId(0xF)]);
        assert_eq!(assert_ok!(serde_json::to_value(profiles)), json);
    }

    #[test]
    fn published_profiles_have_the_names_from_the_presets() {
        let names = |preset_id: &str, configuration_id: &str| {
            let mut json = assert_ok!(serde_json::to_value(AircraftProfiles::example(
                AIRCRAFT,
                CONFIGURATION,
            )));
            json["aircraft"][0]["presetId"] = json!(preset_id);
            let configuration = &mut json["aircraft"][0]["configurations"][0];
            configuration["presetConfigurationId"] = json!(configuration_id);
            let profiles: AircraftProfiles = assert_ok!(serde_json::from_value(json));
            let aircraft = profiles.published().aircraft.remove(0);
            assert_eq!(aircraft.type_name.as_deref(), aircraft.preset_type_name);
            let configuration = &aircraft.configurations[0];
            assert_eq!(configuration.name.as_deref(), configuration.preset_name);
            (aircraft.preset_type_name, configuration.preset_name)
        };

        assert_eq!(names("ls-8", "18m"), (Some("LS 8"), Some("18 m")));
        assert_eq!(names("ask-21", "default"), (Some("ASK 21"), None));
        assert_eq!(names("ls-8", "unknown"), (Some("LS 8"), None));
        assert_eq!(names("unknown", "18m"), (None, None));
    }

    #[test]
    fn own_type_name_replaces_the_name_from_the_preset() {
        let names = |preset_id: &str, type_name: &str| {
            let mut json = assert_ok!(serde_json::to_value(AircraftProfiles::example(
                AIRCRAFT,
                CONFIGURATION,
            )));
            json["aircraft"][0]["presetId"] = json!(preset_id);
            json["aircraft"][0]["typeName"] = json!(type_name);
            let profiles: AircraftProfiles = assert_ok!(serde_json::from_value(json.clone()));
            assert_eq!(assert_ok!(serde_json::to_value(&profiles)), json);
            let aircraft = profiles.published().aircraft.remove(0);
            (aircraft.type_name, aircraft.preset_type_name)
        };

        assert_eq!(
            names("ls-8", "LS 8-a"),
            (Some("LS 8-a".into()), Some("LS 8"))
        );
        assert_eq!(names("unknown", "LS 8-a"), (Some("LS 8-a".into()), None));
    }

    #[test]
    fn radio_ids_have_six_hexadecimal_digits() {
        assert_eq!(assert_ok!(RadioId::try_from("dd1234")), RadioId(0xDD1234));
        for id in ["", "DD123", "DD12345", "GG1234", "+D1234"] {
            assert_err_eq!(RadioId::try_from(id), InvalidRadioId);
        }
    }

    #[test]
    fn active_polar_is_the_polar_of_the_active_configuration() {
        let ls_8 = AircraftProfiles::example(AIRCRAFT, CONFIGURATION);
        assert_eq!(reference_mass(&ls_8), 33. * 10.5);

        let mut profiles = ls_8;
        profiles.aircraft[0]
            .configurations
            .push(AircraftConfiguration::from_preset(
                AircraftConfigurationId(Uuid::from_u128(3)),
                "18m".into(),
            ));
        assert_eq!(reference_mass(&profiles), 33. * 10.5);

        profiles.active_configuration_id = AircraftConfigurationId(Uuid::from_u128(3));
        assert_eq!(reference_mass(&profiles), 33. * 11.4);
    }

    #[test]
    fn each_preset_configuration_gives_a_polar() {
        for preset in presets() {
            for configuration in preset.configurations {
                let mut profiles = AircraftProfiles::example(AIRCRAFT, CONFIGURATION);
                let aircraft = &mut profiles.aircraft[0];
                aircraft.preset_id = Some(preset.id.into());
                aircraft.configurations[0].preset_configuration_id = Some(configuration.id.into());
                assert_some!(
                    profiles.active_polar(),
                    "{}/{}",
                    preset.id,
                    configuration.id
                );
            }
        }
    }

    #[test]
    fn stored_unknown_presets_have_no_polar_and_keep_their_ids() {
        for (preset, configuration) in [("unknown", "15m"), ("ls-8", "unknown")] {
            let json = json!({
                "activeAircraftId": AIRCRAFT,
                "activeConfigurationId": CONFIGURATION,
                "aircraft": [{
                    "id": AIRCRAFT,
                    "presetId": preset,
                    "configurations": [
                        { "id": CONFIGURATION, "presetConfigurationId": configuration },
                    ],
                }],
            });
            let profiles: AircraftProfiles = assert_ok!(serde_json::from_value(json.clone()));
            assert_none!(profiles.active_polar());
            let stored = assert_ok!(serde_json::to_value(profiles));
            for pointer in [
                "/aircraft/0/presetId",
                "/aircraft/0/configurations/0/presetConfigurationId",
            ] {
                assert_eq!(stored.pointer(pointer), json.pointer(pointer));
            }
        }
    }

    #[test]
    fn missing_active_aircraft_or_configuration_is_rejected() {
        let profiles = AircraftProfiles::example(AIRCRAFT, CONFIGURATION);
        for field in ["activeAircraftId", "activeConfigurationId"] {
            let mut json = assert_ok!(serde_json::to_value(&profiles));
            json[field] = json!(Uuid::from_u128(3));
            assert_err!(serde_json::from_value::<AircraftProfiles>(json));
        }
    }
}
