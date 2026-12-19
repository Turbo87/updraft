//! Lookup of the values from the built-in aircraft presets.

use crate::{
    AircraftConfiguration, AircraftPolar, CenterOfGravityLimits, Flaps, Handicap, PositiveMass,
    WaterTanks, WingArea,
};
use updraft_aircraft_presets::{FAMILIES, Preset, PresetConfiguration};

pub fn presets() -> impl Iterator<Item = &'static Preset> {
    FAMILIES.iter().flat_map(|family| family.presets)
}

pub fn preset(id: &str) -> Option<&'static Preset> {
    presets().find(|preset| preset.id == id)
}

pub fn preset_configuration(
    preset: Option<&'static Preset>,
    configuration: &AircraftConfiguration,
) -> Option<&'static PresetConfiguration> {
    let id = configuration.preset_configuration_id.as_deref()?;
    preset?
        .configurations
        .iter()
        .find(|configuration| configuration.id == id)
}

pub fn preset_polar(preset: &PresetConfiguration) -> Option<AircraftPolar> {
    AircraftPolar::try_from(preset.polar).ok()
}

pub fn preset_wing_area(preset: &PresetConfiguration) -> Option<WingArea> {
    WingArea::try_from(preset.wing_area?.as_square_meters()).ok()
}

pub fn preset_water_tanks(preset: &PresetConfiguration) -> Option<WaterTanks> {
    WaterTanks::try_from(preset.water_tanks?).ok()
}

pub fn preset_flaps(preset: &PresetConfiguration) -> Option<Flaps> {
    Flaps::try_from(preset.flaps?).ok()
}

pub fn preset_dmst_index(preset: &PresetConfiguration) -> Option<Handicap> {
    Handicap::try_from(preset.dmst_index?).ok()
}

pub fn preset_olc_handicap(preset: &PresetConfiguration) -> Option<Handicap> {
    Handicap::try_from(preset.olc_handicap?).ok()
}

pub fn preset_max_takeoff_mass(preset: &PresetConfiguration) -> Option<PositiveMass> {
    PositiveMass::try_from(preset.max_takeoff_mass?.as_kilograms()).ok()
}

pub fn preset_center_of_gravity_limits(
    preset: &PresetConfiguration,
) -> Option<CenterOfGravityLimits> {
    let caution_share = preset.center_of_gravity_caution_share;
    CenterOfGravityLimits::from_preset(preset.center_of_gravity_limits?, caution_share).ok()
}
