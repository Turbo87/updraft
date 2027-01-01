use super::super::*;
use super::support::{at, fill, manual_mac_cready};
use crate::AirspaceStatus;
use crate::connection::ConnectionSpec;
use crate::external_device::ExternalDeviceConfig;
use crate::settings::{
    AltitudeUnit, CenterOfGravityUnit, DistanceUnit, Locale, MassUnit, SettingsSnapshot, SpeedUnit,
    UnitSettings, VerticalSpeedUnit, VolumeUnit, WingLoadingUnit,
};
use crate::topic::Instruments;
use crate::{
    ArrivalReserve, Bugs, ChangeSetting, GlidePerformance, MacCready, Qnh, SetBugs, SetMacCready,
    SetQnh,
};
use claims::{assert_ok, assert_some_eq};
use serde_json::json;
use updraft_units::{Mass, Pressure};

#[test]
fn glide_performance_is_published_and_is_not_a_setting() {
    let mut core = Core::new(manual_mac_cready());
    let aircraft = core.aircraft.clone();
    let topic = |performance: &GlidePerformance| {
        // The empty aircraft, the pilot, and the water
        let mass = Mass::from_kilograms(270. + 85. + performance.water.total());
        Topic::GlidePerformance(performance.published(
            &aircraft,
            Some(mass),
            false,
            MacCreadySource::Manual,
        ))
    };
    let initial = topic(&GlidePerformance::default());
    assert_some_eq!(core.topics().last(), &initial);
    let mac_cready = claims::assert_ok!(MacCready::try_from(1.5));
    let performance = GlidePerformance {
        mac_cready,
        ..GlidePerformance::default()
    };
    let effects = core.apply(SetMacCready { mac_cready }, at(0)).effects;
    assert_eq!(effects, vec![Effect::emit(topic(&performance))]);
    assert_some_eq!(core.topics().last(), &topic(&performance));
    let repeated = core.apply(SetMacCready { mac_cready }, at(1));
    assert_eq!(repeated.effects, vec![]);

    let bugs = claims::assert_ok!(Bugs::try_from(10.0));
    let performance = GlidePerformance {
        bugs,
        ..performance
    };
    let effects = core.apply(SetBugs { bugs }, at(1)).effects;
    assert_eq!(effects, vec![Effect::emit(topic(&performance))]);
    let repeated = core.apply(SetBugs { bugs }, at(1));
    assert_eq!(repeated.effects, vec![]);

    let set = fill(100.5);
    let tanks = aircraft.active_water_tanks();
    let performance = GlidePerformance {
        water: set.start.with_total(set.total, &tanks),
        ..performance
    };
    let effects = core.apply(set.clone(), at(1)).effects;
    // The water also changes the takeoff mass.
    assert_eq!(effects[0], Effect::emit(core.load_topic()));
    assert_eq!(effects[1..], [Effect::emit(topic(&performance))]);
    assert_eq!(core.apply(set, at(1)).effects, vec![]);

    let change = ChangeSetting::Locale { locale: Locale::De };
    let effects = core.apply(change, at(2)).effects;
    let expected = Settings {
        locale: Some(Locale::De),
        ..manual_mac_cready().settings
    };
    assert_eq!(effects, settings_effects(expected));
}

#[test]
fn qnh_is_published() {
    let mut core = Core::new(SettingsSnapshot::default());
    let initial = Topic::Qnh(Qnh::default());
    assert!(core.topics().contains(&initial));

    let qnh = assert_ok!(Qnh::try_from(Pressure::from_hectopascals(1008.0)));
    let effects = core.apply(SetQnh { qnh }, at(0)).effects;
    assert_eq!(effects, vec![Effect::emit(Topic::Qnh(qnh))]);
    assert!(core.topics().contains(&Topic::Qnh(qnh)));
    assert_eq!(core.apply(SetQnh { qnh }, at(1)).effects, vec![]);
}

#[test]
fn topics_include_settings_and_external_devices() {
    let settings = Settings {
        locale: Some(Locale::De),
        ..Settings::default()
    };
    let tcp = ConnectionSpec::tcp("127.0.0.1", 4353);
    let bluetooth = ConnectionSpec::bluetooth_spp("00:11:22:33:44:55");
    let core = Core::new(SettingsSnapshot {
        settings,
        external_devices: vec![
            ExternalDeviceConfig {
                enabled: true,
                spec: tcp.clone(),
            },
            ExternalDeviceConfig {
                enabled: false,
                spec: bluetooth.clone(),
            },
        ],
    });

    let topics = core.topics();
    assert_eq!(topics.len(), 26);
    assert_eq!(topics[0], Topic::Instruments(Instruments::default()));
    assert_eq!(topics[1], Topic::Settings(settings));
    let Topic::ExternalDevices(devices) = &topics[4] else {
        panic!("the configured external devices topic should be published");
    };
    assert_eq!(devices.len(), 2);
    assert_eq!(
        (devices[0].config.enabled, &devices[0].config.spec),
        (true, &tcp)
    );
    assert_eq!(
        (devices[1].config.enabled, &devices[1].config.spec),
        (false, &bluetooth),
    );
    assert_ne!(devices[0].device_id, devices[1].device_id);
}

#[test]
fn setting_locale_updates_the_topic_and_requests_persistence() {
    let mut core = Core::new(SettingsSnapshot::default());
    let settings = Settings {
        locale: Some(Locale::De),
        ..Settings::default()
    };

    let input = ChangeSetting::Locale { locale: Locale::De };
    assert_eq!(core.apply(input, at(0)).effects, settings_effects(settings));
    assert_eq!(
        core.topics(),
        vec![
            Topic::Instruments(Instruments::default()),
            Topic::Settings(settings),
            Topic::Aircraft(core.aircraft.published()),
            Topic::Pilots(core.pilots.clone()),
            Topic::ExternalDevices(Vec::new()),
            Topic::Airspace(AirspaceStatus::default()),
            Topic::Waypoints(crate::WaypointStatus::default()),
            Topic::Traffic(TrafficUpdate::Snapshot(Vec::new())),
            Topic::TrafficRecords(TrafficRecords::default()),
            Topic::Trail(None),
            Topic::TrailEngineRuns(Vec::new()),
            Topic::RemovedEngineRuns(Vec::new()),
            Topic::Contest(None),
            Topic::FlightState(None),
            Topic::Navigation(None),
            Topic::PinnedTargets(Vec::new()),
            Topic::RecentTargets(Vec::new()),
            Topic::Task(Default::default()),
            Topic::OtherTasks(Vec::new()),
            Topic::TaskSaveFailed(false),
            Topic::TaskValues(Default::default()),
            Topic::DetectedStart(None),
            Topic::FlightBoundaryQuestion(None),
            Topic::Qnh(Qnh::default()),
            core.load_topic(),
            core.glide_performance_topic(),
        ]
    );
}

#[test]
fn setting_the_active_explicit_locale_is_a_no_op() {
    let mut core = Core::new(SettingsSnapshot {
        settings: Settings {
            locale: Some(Locale::De),
            ..Settings::default()
        },
        external_devices: Vec::new(),
    });

    let input = ChangeSetting::Locale { locale: Locale::De };
    assert_eq!(core.apply(input, at(0)).effects, vec![]);
}

#[test]
fn setting_units_updates_the_topic_and_requests_persistence() {
    let mut core = Core::new(SettingsSnapshot {
        settings: Settings {
            locale: Some(Locale::De),
            ..Settings::default()
        },
        external_devices: Vec::new(),
    });
    let units = UnitSettings {
        altitude: AltitudeUnit::Feet,
        distance: DistanceUnit::NauticalMiles,
        speed: SpeedUnit::Knots,
        vertical_speed: VerticalSpeedUnit::FeetPerMinute,
        mass: MassUnit::Pounds,
        wing_loading: WingLoadingUnit::PoundsPerSquareFoot,
        volume: VolumeUnit::UsGallons,
        center_of_gravity: CenterOfGravityUnit::Inches,
    };
    let settings = Settings {
        locale: Some(Locale::De),
        units,
        ..Settings::default()
    };

    let input = ChangeSetting::Units { units };
    assert_eq!(core.apply(input, at(0)).effects, settings_effects(settings));
    assert_eq!(
        core.topics(),
        vec![
            Topic::Instruments(Instruments::default()),
            Topic::Settings(settings),
            Topic::Aircraft(core.aircraft.published()),
            Topic::Pilots(core.pilots.clone()),
            Topic::ExternalDevices(Vec::new()),
            Topic::Airspace(AirspaceStatus::default()),
            Topic::Waypoints(crate::WaypointStatus::default()),
            Topic::Traffic(TrafficUpdate::Snapshot(Vec::new())),
            Topic::TrafficRecords(TrafficRecords::default()),
            Topic::Trail(None),
            Topic::TrailEngineRuns(Vec::new()),
            Topic::RemovedEngineRuns(Vec::new()),
            Topic::Contest(None),
            Topic::FlightState(None),
            Topic::Navigation(None),
            Topic::PinnedTargets(Vec::new()),
            Topic::RecentTargets(Vec::new()),
            Topic::Task(Default::default()),
            Topic::OtherTasks(Vec::new()),
            Topic::TaskSaveFailed(false),
            Topic::TaskValues(Default::default()),
            Topic::DetectedStart(None),
            Topic::FlightBoundaryQuestion(None),
            Topic::Qnh(Qnh::default()),
            core.load_topic(),
            core.glide_performance_topic(),
        ]
    );
}

#[test]
fn setting_the_active_unit_selections_is_a_no_op() {
    let units = UnitSettings {
        altitude: AltitudeUnit::Feet,
        distance: DistanceUnit::NauticalMiles,
        speed: SpeedUnit::Knots,
        vertical_speed: VerticalSpeedUnit::FeetPerMinute,
        mass: MassUnit::Pounds,
        wing_loading: WingLoadingUnit::PoundsPerSquareFoot,
        volume: VolumeUnit::UsGallons,
        center_of_gravity: CenterOfGravityUnit::Inches,
    };
    let mut core = Core::new(SettingsSnapshot {
        settings: Settings {
            units,
            ..Settings::default()
        },
        external_devices: Vec::new(),
    });

    let input = ChangeSetting::Units { units };
    assert_eq!(core.apply(input, at(0)).effects, vec![]);
}

#[test]
fn arrival_reserve_publishes_and_persists_only_changes() {
    let mut core = Core::new(SettingsSnapshot::default());
    let reserve = claims::assert_ok!(ArrivalReserve::try_from(304.8));
    let settings = Settings {
        arrival_reserve: reserve,
        ..Settings::default()
    };
    let change = ChangeSetting::ArrivalReserve { reserve };
    let effects = core.apply(change, at(0)).effects;
    assert_eq!(effects, settings_effects(settings));
    let repeated = core.apply(change, at(1));
    assert_eq!(repeated.effects, vec![]);
}

#[test]
fn climb_average_method_defaults_and_persists_changes() {
    use crate::ClimbAverageMethod;
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert_eq!(
        settings.climb_average_method,
        ClimbAverageMethod::Smoothed20s
    );
    let mut core = Core::new(SettingsSnapshot::default());
    for method in [
        ClimbAverageMethod::Average20s,
        ClimbAverageMethod::Average30s,
        ClimbAverageMethod::NormalizedEma,
        ClimbAverageMethod::Smoothed20s,
    ] {
        let change = ChangeSetting::ClimbAverageMethod { method };
        let effects = core.apply(change, at(0)).effects;
        let expected = Settings {
            climb_average_method: method,
            ..Settings::default()
        };
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&expected));
        claims::assert_ok_eq!(serde_json::from_str::<Settings>(&json), expected);
    }
}

#[test]
fn traffic_trail_mode_defaults_and_persists_changes() {
    use crate::TrafficTrailMode;
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert_eq!(settings.traffic_trail_mode, TrafficTrailMode::Vario);
    let mut core = Core::new(SettingsSnapshot::default());
    for mode in [
        TrafficTrailMode::Off,
        TrafficTrailMode::Solid,
        TrafficTrailMode::Vario,
    ] {
        let change = ChangeSetting::TrafficTrailMode { mode };
        let effects = core.apply(change, at(0)).effects;
        let expected = Settings {
            traffic_trail_mode: mode,
            ..Settings::default()
        };
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&expected));
        claims::assert_ok_eq!(serde_json::from_str::<Settings>(&json), expected);
    }
}

#[test]
fn hillshade_direction_defaults_and_persists_changes() {
    use crate::HillshadeDirection;
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert_eq!(settings.hillshade_direction, HillshadeDirection::Fixed);
    let mut core = Core::new(SettingsSnapshot::default());
    for direction in [
        HillshadeDirection::Wind,
        HillshadeDirection::Sun,
        HillshadeDirection::Fixed,
    ] {
        let change = ChangeSetting::HillshadeDirection { direction };
        let expected = Settings {
            hillshade_direction: direction,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
    }
}

#[test]
fn trail_color_mode_defaults_and_persists_changes() {
    use crate::TrailColorMode;
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert_eq!(settings.trail_color_mode, TrailColorMode::RelativeVario);
    let mut core = Core::new(SettingsSnapshot::default());
    for mode in [
        TrailColorMode::Fixed,
        TrailColorMode::Altitude,
        TrailColorMode::Agl,
        TrailColorMode::Vario,
        TrailColorMode::Netto,
        TrailColorMode::RelativeVario,
    ] {
        let change = ChangeSetting::TrailColorMode { mode };
        let expected = Settings {
            trail_color_mode: mode,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn trail_length_defaults_and_persists_changes() {
    use crate::TrailLength;
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert_eq!(settings.trail_length.minutes(), 60);
    let mut core = Core::new(SettingsSnapshot::default());
    for minutes in [0, 15, 1440] {
        let length = claims::assert_ok!(TrailLength::try_from(minutes));
        let change = ChangeSetting::TrailLength { length };
        let expected = Settings {
            trail_length: length,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn relative_altitude_distance_defaults_and_persists_changes() {
    use crate::RelativeAltitudeDistance;
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert_eq!(settings.relative_altitude_distance.meters(), 10_000.0);
    let mut core = Core::new(SettingsSnapshot::default());
    for meters in [0.0, 9_260.0, 1_852_000.0] {
        let distance = claims::assert_ok!(RelativeAltitudeDistance::try_from(meters));
        let change = ChangeSetting::RelativeAltitudeDistance { distance };
        let expected = Settings {
            relative_altitude_distance: distance,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn trail_drift_compensation_defaults_to_off_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(!settings.trail_drift_compensation);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [true, false] {
        let change = ChangeSetting::TrailDriftCompensation { enabled };
        let expected = Settings {
            trail_drift_compensation: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn developer_mode_defaults_to_off_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(!settings.developer_mode);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [true, false] {
        let change = ChangeSetting::DeveloperMode { enabled };
        let expected = Settings {
            developer_mode: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn debug_panel_defaults_to_off_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(!settings.debug_panel);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [true, false] {
        let change = ChangeSetting::DebugPanel { enabled };
        let expected = Settings {
            debug_panel: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn map_options_default_to_off_and_persist_changes() {
    let old_settings: Settings = assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    let old_settings = assert_ok!(serde_json::to_value(old_settings));
    for option in [
        "tileBoundaries",
        "hitAreas",
        "collisionBoxes",
        "mapPadding",
        "overdraw",
        "continuousRedraw",
    ] {
        assert_eq!(old_settings[option], false, "{option}");
        let mut core = Core::new(SettingsSnapshot::default());
        for enabled in [true, false] {
            let change = json!({ "type": option, "enabled": enabled });
            let change: ChangeSetting = assert_ok!(serde_json::from_value(change));
            let expected: Settings = assert_ok!(serde_json::from_value(json!({ option: enabled })));
            let effects = core.apply(change, at(0)).effects;
            assert_eq!(effects, settings_effects(expected), "{option}");
            assert!(core.apply(change, at(1)).effects.is_empty());
            let json = assert_ok!(serde_json::to_string(&core.settings_snapshot()));
            let restored = Core::new(assert_ok!(serde_json::from_str(&json)));
            assert_eq!(restored.settings, expected);
        }
    }
}

#[test]
fn debug_recording_defaults_to_off_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(!settings.debug_recording);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [true, false] {
        let change = ChangeSetting::DebugRecording { enabled };
        let expected = Settings {
            debug_recording: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn ownship_dead_reckoning_defaults_to_on_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(settings.ownship_dead_reckoning);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let change = ChangeSetting::OwnshipDeadReckoning { enabled };
        let expected = Settings {
            ownship_dead_reckoning: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn microphone_engine_noise_defaults_to_on_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(settings.microphone_engine_noise);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let change = ChangeSetting::MicrophoneEngineNoise { enabled };
        let expected = Settings {
            microphone_engine_noise: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn distance_circles_defaults_to_on_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(settings.distance_circles);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let change = ChangeSetting::DistanceCircles { enabled };
        let expected = Settings {
            distance_circles: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn weather_background_loading_defaults_to_on_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(settings.weather_background_loading);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let change = ChangeSetting::WeatherBackgroundLoading { enabled };
        let expected = Settings {
            weather_background_loading: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn audio_vario_defaults_to_off_and_persists_changes() {
    let settings: Settings = claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#));
    assert!(!settings.audio_vario);
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [true, false] {
        let change = ChangeSetting::AudioVario { enabled };
        let expected = Settings {
            audio_vario: enabled,
            ..Settings::default()
        };
        let effects = core.apply(change, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        assert!(core.apply(change, at(1)).effects.is_empty());
    }
}

#[test]
fn energy_compensation_defaults_to_enabled() {
    for settings in [
        Settings::default(),
        claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#)),
    ] {
        let json = claims::assert_ok!(serde_json::to_value(settings));
        assert_eq!(json["energyCompensation"], serde_json::json!(true));
    }
}

#[test]
fn energy_compensation_persists_both_modes_and_ignores_noop_changes() {
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let expected = Settings {
            energy_compensation: enabled,
            ..Settings::default()
        };
        assert_eq!(
            core.apply(ChangeSetting::EnergyCompensation { enabled }, at(0))
                .effects,
            settings_effects(expected)
        );
        assert!(
            core.apply(ChangeSetting::EnergyCompensation { enabled }, at(0))
                .effects
                .is_empty()
        );
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

#[test]
fn flarm_position_correction_defaults_on_for_existing_settings() {
    for settings in [
        Settings::default(),
        claims::assert_ok!(serde_json::from_str(r#"{"locale":null}"#)),
    ] {
        let json = claims::assert_ok!(serde_json::to_value(settings));
        assert_eq!(json["flarmPositionCorrection"], serde_json::json!(true));
    }
}

#[test]
fn flarm_position_correction_persists_both_modes_and_ignores_noop_changes() {
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let expected = Settings {
            flarm_position_correction: enabled,
            ..Settings::default()
        };
        let command = ChangeSetting::FlarmPositionCorrection { enabled };
        let effects = core.apply(command, at(0)).effects;
        assert_eq!(effects, settings_effects(expected));
        let effects = core.apply(command, at(0)).effects;
        assert!(effects.is_empty());
        let json = claims::assert_ok!(serde_json::to_string(&core.settings_snapshot()));
        let restored = Core::new(claims::assert_ok!(serde_json::from_str(&json)));
        assert_eq!(restored.settings, expected);
    }
}

fn settings_effects(settings: Settings) -> Vec<Effect> {
    vec![
        Effect::emit(settings.as_topic()),
        Effect::persist_settings(SettingsSnapshot {
            settings,
            ..SettingsSnapshot::default()
        }),
    ]
}
