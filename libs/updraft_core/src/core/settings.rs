//! Inputs that change the settings.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::settings::{Locale, UnitSettings};
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::traffic::{TrafficChanges, TrafficUpdate};
use serde::Deserialize;

/// Reports the locale that the frontend uses without a [`Settings::locale`](crate::Settings::locale).
///
/// Only the webview can resolve it. The core uses [`Locale::En`] until it gets this input.
#[derive(Clone, Copy, Debug)]
pub struct SetAutomaticLocale(pub Locale);

impl Sealed for SetAutomaticLocale {}

impl Input for SetAutomaticLocale {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.automatic_locale = self.0;
        Update::empty()
    }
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
    TimeReserve {
        reserve: crate::TimeReserve,
    },
    ClimbAverageMethod {
        method: crate::ClimbAverageMethod,
    },
    EnergyCompensation {
        enabled: bool,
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
    FlarmPositionCorrection {
        enabled: bool,
    },
    OwnshipDeadReckoning {
        enabled: bool,
    },
    DistanceCircles {
        enabled: bool,
    },
    WeatherBackgroundLoading {
        enabled: bool,
    },
    DeveloperMode {
        enabled: bool,
    },
    DebugPanel {
        enabled: bool,
    },
    TileBoundaries {
        enabled: bool,
    },
    HitAreas {
        enabled: bool,
    },
    CollisionBoxes {
        enabled: bool,
    },
    MapPadding {
        enabled: bool,
    },
    Overdraw {
        enabled: bool,
    },
    ContinuousRedraw {
        enabled: bool,
    },
    DebugRecording {
        enabled: bool,
    },
    AudioVario {
        enabled: bool,
    },
    MicrophoneEngineNoise {
        enabled: bool,
    },
}

impl Sealed for ChangeSetting {}

impl Input for ChangeSetting {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let previous = core.settings;
        match self {
            Self::Locale { locale } => core.settings.locale = Some(locale),
            Self::Units { units } => core.settings.units = units,
            Self::ArrivalReserve { reserve } => core.settings.arrival_reserve = reserve,
            Self::TimeReserve { reserve } => core.settings.time_reserve = reserve,
            Self::ClimbAverageMethod { method } => core.settings.climb_average_method = method,
            Self::EnergyCompensation { enabled } => core.settings.energy_compensation = enabled,
            Self::HillshadeDirection { direction } => core.settings.hillshade_direction = direction,
            Self::TrailColorMode { mode } => core.settings.trail_color_mode = mode,
            Self::TrailLength { length } => core.settings.trail_length = length,
            Self::TrailDriftCompensation { enabled } => {
                core.settings.trail_drift_compensation = enabled;
            }
            Self::RelativeAltitudeDistance { distance } => {
                core.settings.relative_altitude_distance = distance;
            }
            Self::TrafficTrailMode { mode } => core.settings.traffic_trail_mode = mode,
            Self::OgnTraffic { enabled } => core.settings.ogn_traffic = enabled,
            Self::FlarmPositionCorrection { enabled } => {
                core.settings.flarm_position_correction = enabled;
            }
            Self::OwnshipDeadReckoning { enabled } => {
                core.settings.ownship_dead_reckoning = enabled;
            }
            Self::DistanceCircles { enabled } => core.settings.distance_circles = enabled,
            Self::WeatherBackgroundLoading { enabled } => {
                core.settings.weather_background_loading = enabled;
            }
            Self::DeveloperMode { enabled } => core.settings.developer_mode = enabled,
            Self::DebugPanel { enabled } => core.settings.debug_panel = enabled,
            Self::TileBoundaries { enabled } => core.settings.tile_boundaries = enabled,
            Self::HitAreas { enabled } => core.settings.hit_areas = enabled,
            Self::CollisionBoxes { enabled } => core.settings.collision_boxes = enabled,
            Self::MapPadding { enabled } => core.settings.map_padding = enabled,
            Self::Overdraw { enabled } => core.settings.overdraw = enabled,
            Self::ContinuousRedraw { enabled } => core.settings.continuous_redraw = enabled,
            Self::DebugRecording { enabled } => core.settings.debug_recording = enabled,
            Self::AudioVario { enabled } => core.settings.audio_vario = enabled,
            Self::MicrophoneEngineNoise { enabled } => {
                core.settings.microphone_engine_noise = enabled;
            }
        }
        if core.settings == previous {
            return Update::empty();
        }
        let traffic_changes = match self {
            Self::OgnTraffic { enabled: false } => core.traffic.remove_ogn_targets(),
            Self::EnergyCompensation { .. } => core.traffic.reset_climb(),
            Self::FlarmPositionCorrection { .. } => {
                core.traffic.reset_position_epochs(None);
                core.traffic.reset_climb()
            }
            _ => TrafficChanges::default(),
        };
        let mut effects = vec![
            Effect::emit(core.settings.as_topic()),
            Effect::persist_settings(core.settings_snapshot()),
        ];
        let delta = core
            .traffic
            .published_delta(traffic_changes, &core.flarmnet, at);
        if let Some(delta) = delta {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        Update::effects(effects)
    }
}
