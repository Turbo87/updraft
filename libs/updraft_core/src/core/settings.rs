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
    ClimbAverageMethod {
        method: crate::ClimbAverageMethod,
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
    OwnshipDeadReckoning {
        enabled: bool,
    },
    SatelliteBackgroundLoading {
        enabled: bool,
    },
    DebugRecording {
        enabled: bool,
    },
}

impl Sealed for ChangeSetting {}

impl Input for ChangeSetting {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<Self::Response> {
        let previous = core.settings;
        let mut traffic_changes = TrafficChanges::default();
        match self {
            Self::Locale { locale } => core.settings.locale = Some(locale),
            Self::Units { units } => core.settings.units = units,
            Self::ArrivalReserve { reserve } => core.settings.arrival_reserve = reserve,
            Self::ClimbAverageMethod { method } => core.settings.climb_average_method = method,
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
            Self::OgnTraffic { enabled } => {
                core.settings.ogn_traffic = enabled;
                if !enabled {
                    traffic_changes = core.traffic.remove_ogn_targets();
                }
            }
            Self::OwnshipDeadReckoning { enabled } => {
                core.settings.ownship_dead_reckoning = enabled;
            }
            Self::SatelliteBackgroundLoading { enabled } => {
                core.settings.satellite_background_loading = enabled;
            }
            Self::DebugRecording { enabled } => core.settings.debug_recording = enabled,
        }
        if core.settings == previous {
            return Update::empty();
        }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetFlarmPositionCorrection {
    pub enabled: bool,
}

impl Sealed for SetFlarmPositionCorrection {}

impl Input for SetFlarmPositionCorrection {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        if core.settings.flarm_position_correction == self.enabled {
            return Update::empty();
        }
        core.settings.flarm_position_correction = self.enabled;
        core.traffic.reset_position_epochs(None);
        let mut effects = vec![
            Effect::emit(core.settings.as_topic()),
            Effect::persist_settings(core.settings_snapshot()),
        ];
        let changes = core.traffic.reset_climb();
        if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        Update::effects(effects)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetEnergyCompensation {
    pub enabled: bool,
}

impl Sealed for SetEnergyCompensation {}

impl Input for SetEnergyCompensation {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        if core.settings.energy_compensation == self.enabled {
            return Update::empty();
        }
        core.settings.energy_compensation = self.enabled;
        let mut effects = vec![
            Effect::emit(core.settings.as_topic()),
            Effect::persist_settings(core.settings_snapshot()),
        ];
        let changes = core.traffic.reset_climb();
        if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
            effects.push(Effect::emit(Topic::Traffic(TrafficUpdate::Delta(delta))));
        }
        Update::effects(effects)
    }
}
