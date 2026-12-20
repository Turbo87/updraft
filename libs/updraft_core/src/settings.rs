use serde::{Deserialize, Serialize};

use crate::external_device::ExternalDeviceConfig;
use crate::{ArrivalReserve, RelativeAltitudeDistance, Topic, TrailLength};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    En,
    De,
}

/// The unit used to display altitude values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum AltitudeUnit {
    #[default]
    #[serde(rename = "m")]
    Meters,
    #[serde(rename = "ft")]
    Feet,
}

/// The unit used to display distance values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum DistanceUnit {
    #[default]
    #[serde(rename = "km")]
    Kilometers,
    #[serde(rename = "mi")]
    Miles,
    #[serde(rename = "nm")]
    NauticalMiles,
}

/// The unit used to display horizontal speed values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum SpeedUnit {
    #[default]
    #[serde(rename = "km/h")]
    KilometersPerHour,
    #[serde(rename = "kt")]
    Knots,
    #[serde(rename = "mph")]
    MilesPerHour,
}

/// The unit used to display vertical speed values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum VerticalSpeedUnit {
    #[default]
    #[serde(rename = "m/s")]
    MetersPerSecond,
    #[serde(rename = "kt")]
    Knots,
    #[serde(rename = "ft/min")]
    FeetPerMinute,
}

/// The unit used to display mass values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum MassUnit {
    #[default]
    #[serde(rename = "kg")]
    Kilograms,
    #[serde(rename = "lb")]
    Pounds,
}

/// The unit used to display wing loadings. It also selects the unit of the wing
/// area, in m² or ft².
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum WingLoadingUnit {
    #[default]
    #[serde(rename = "kg/m²")]
    KilogramsPerSquareMeter,
    #[serde(rename = "lb/ft²")]
    PoundsPerSquareFoot,
}

/// The unit used to display volumes of water and fuel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum VolumeUnit {
    #[default]
    #[serde(rename = "L")]
    Liters,
    #[serde(rename = "US gal")]
    UsGallons,
}

/// The unit used to display arms and limits of the center of gravity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub enum CenterOfGravityUnit {
    #[default]
    #[serde(rename = "mm")]
    Millimeters,
    #[serde(rename = "in")]
    Inches,
}

/// The application-wide display-unit selections.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(default, rename_all = "camelCase")]
pub struct UnitSettings {
    pub altitude: AltitudeUnit,
    pub distance: DistanceUnit,
    pub speed: SpeedUnit,
    pub vertical_speed: VerticalSpeedUnit,
    pub mass: MassUnit,
    pub wing_loading: WingLoadingUnit,
    pub volume: VolumeUnit,
    pub center_of_gravity: CenterOfGravityUnit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ClimbAverageMethod {
    #[default]
    Smoothed20s,
    NormalizedEma,
    Average20s,
    Average30s,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum HillshadeDirection {
    #[default]
    Fixed,
    Wind,
    Sun,
}

/// The sample value that colours the trail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum TrailColorMode {
    Fixed,
    Altitude,
    Agl,
    Vario,
    Netto,
    #[default]
    RelativeVario,
}

/// The color of the trails behind traffic targets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum TrafficTrailMode {
    /// The traffic has no trails.
    Off,
    /// All trails have the same color.
    Solid,
    /// The colors show climb and sink.
    #[default]
    Vario,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "flarm_position_correction_default")]
    pub flarm_position_correction: bool,
    #[serde(default = "energy_compensation_default")]
    pub energy_compensation: bool,
    #[serde(default)]
    pub climb_average_method: ClimbAverageMethod,
    #[serde(default)]
    pub hillshade_direction: HillshadeDirection,
    #[serde(default)]
    pub trail_color_mode: TrailColorMode,
    #[serde(default)]
    pub trail_length: TrailLength,
    #[serde(default)]
    pub trail_drift_compensation: bool,
    #[serde(default)]
    pub relative_altitude_distance: RelativeAltitudeDistance,
    #[serde(default)]
    pub traffic_trail_mode: TrafficTrailMode,
    /// Whether the shell requests traffic from OGN and the core uses it.
    #[serde(default = "ogn_traffic_default")]
    pub ogn_traffic: bool,
    /// Whether the map advances the ownship symbol between GPS fixes.
    #[serde(default = "ownship_dead_reckoning_default")]
    pub ownship_dead_reckoning: bool,
    /// Whether the shell loads satellite images while the weather view is closed. The core
    /// doesn't use this value.
    #[serde(default = "satellite_background_loading_default")]
    pub satellite_background_loading: bool,
    /// Whether the shell writes the data from devices and sensors to a debug
    /// recording. The core doesn't use this value.
    #[serde(default)]
    pub debug_recording: bool,
    pub locale: Option<Locale>,
    #[serde(default)]
    pub arrival_reserve: ArrivalReserve,
    #[serde(default)]
    pub units: UnitSettings,
}

fn flarm_position_correction_default() -> bool {
    true
}

fn energy_compensation_default() -> bool {
    true
}

fn ogn_traffic_default() -> bool {
    true
}

fn ownship_dead_reckoning_default() -> bool {
    true
}

fn satellite_background_loading_default() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            energy_compensation: energy_compensation_default(),
            flarm_position_correction: flarm_position_correction_default(),
            climb_average_method: ClimbAverageMethod::default(),
            hillshade_direction: HillshadeDirection::default(),
            trail_color_mode: TrailColorMode::default(),
            trail_length: TrailLength::default(),
            trail_drift_compensation: false,
            relative_altitude_distance: RelativeAltitudeDistance::default(),
            traffic_trail_mode: TrafficTrailMode::default(),
            ogn_traffic: ogn_traffic_default(),
            ownship_dead_reckoning: ownship_dead_reckoning_default(),
            satellite_background_loading: satellite_background_loading_default(),
            debug_recording: false,
            locale: None,
            arrival_reserve: ArrivalReserve::default(),
            units: UnitSettings::default(),
        }
    }
}

impl Settings {
    pub fn as_topic(&self) -> Topic {
        Topic::Settings(*self)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSnapshot {
    #[serde(flatten)]
    pub settings: Settings,
    #[serde(default)]
    pub external_devices: Vec<ExternalDeviceConfig>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_units_preserve_metric_display_units() {
        assert_eq!(
            UnitSettings::default(),
            UnitSettings {
                altitude: AltitudeUnit::Meters,
                distance: DistanceUnit::Kilometers,
                speed: SpeedUnit::KilometersPerHour,
                vertical_speed: VerticalSpeedUnit::MetersPerSecond,
                mass: MassUnit::Kilograms,
                wing_loading: WingLoadingUnit::KilogramsPerSquareMeter,
                volume: VolumeUnit::Liters,
                center_of_gravity: CenterOfGravityUnit::Millimeters,
            }
        );
    }
}
