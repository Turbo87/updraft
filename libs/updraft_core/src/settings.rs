use serde::{Deserialize, Serialize};

use crate::external_device::ExternalDeviceConfig;
use crate::{ArrivalReserve, RelativeAltitudeDistance, TimeReserve, Topic, TrailLength};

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
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub flarm_position_correction: bool,
    pub energy_compensation: bool,
    /// Whether the core sets the MacCready value from the climbs of the flight.
    pub automatic_mac_cready: bool,
    pub climb_average_method: ClimbAverageMethod,
    pub hillshade_direction: HillshadeDirection,
    pub trail_color_mode: TrailColorMode,
    pub trail_length: TrailLength,
    pub trail_drift_compensation: bool,
    pub relative_altitude_distance: RelativeAltitudeDistance,
    pub traffic_trail_mode: TrafficTrailMode,
    /// Whether the shell requests traffic from WeGlide Live and the core uses it.
    pub ogn_traffic: bool,
    /// Whether the map advances the ownship symbol between GPS fixes.
    pub ownship_dead_reckoning: bool,
    /// Whether the map shows the distance circles around the ownship. The core doesn't use
    /// this value.
    pub distance_circles: bool,
    /// Whether the shell loads weather images while the weather view is closed. The core
    /// doesn't use this value.
    pub weather_background_loading: bool,
    /// Whether the app offers the developer tools. The core doesn't use this value.
    pub developer_mode: bool,
    /// Whether the Flight View shows the debug panel while developer mode is on. The core
    /// doesn't use this value.
    pub debug_panel: bool,
    /// Whether the map outlines and labels its tiles while developer mode is on. The core
    /// doesn't use this value.
    pub tile_boundaries: bool,
    /// Whether the map shows the hit areas of traffic and waypoints while developer mode is
    /// on. The core doesn't use this value.
    pub hit_areas: bool,
    /// Whether the map outlines the collision boxes of its labels and icons while developer
    /// mode is on. The core doesn't use this value.
    pub collision_boxes: bool,
    /// Whether the map marks its padding and its center while developer mode is on. The core
    /// doesn't use this value.
    pub map_padding: bool,
    /// Whether the map shows how often it draws each pixel, instead of its normal colors,
    /// while developer mode is on. The core doesn't use this value.
    pub overdraw: bool,
    /// Whether the map draws new frames without a pause, also when nothing changes, while
    /// developer mode is on. The core doesn't use this value.
    pub continuous_redraw: bool,
    /// Whether the shell writes the data from devices and sensors to a debug
    /// recording while developer mode is on. The core doesn't use this value.
    pub debug_recording: bool,
    /// Whether the shell plays the tone of the audio vario. The core doesn't use this value.
    pub audio_vario: bool,
    /// Whether the shell measures the engine noise with the microphone of the phone. The core
    /// doesn't use this value.
    pub microphone_engine_noise: bool,
    pub locale: Option<Locale>,
    pub arrival_reserve: ArrivalReserve,
    pub time_reserve: TimeReserve,
    pub units: UnitSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            energy_compensation: true,
            automatic_mac_cready: true,
            flarm_position_correction: true,
            climb_average_method: ClimbAverageMethod::default(),
            hillshade_direction: HillshadeDirection::default(),
            trail_color_mode: TrailColorMode::default(),
            trail_length: TrailLength::default(),
            trail_drift_compensation: false,
            relative_altitude_distance: RelativeAltitudeDistance::default(),
            traffic_trail_mode: TrafficTrailMode::default(),
            ogn_traffic: true,
            ownship_dead_reckoning: true,
            distance_circles: true,
            weather_background_loading: true,
            developer_mode: false,
            debug_panel: false,
            tile_boundaries: false,
            hit_areas: false,
            collision_boxes: false,
            map_padding: false,
            overdraw: false,
            continuous_redraw: false,
            debug_recording: false,
            audio_vario: false,
            microphone_engine_noise: true,
            locale: None,
            arrival_reserve: ArrivalReserve::default(),
            time_reserve: TimeReserve::default(),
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
