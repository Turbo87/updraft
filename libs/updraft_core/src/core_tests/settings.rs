use super::super::*;
use super::support::at;
use crate::AirspaceStatus;
use crate::connection::ConnectionSpec;
use crate::external_device::ExternalDeviceConfig;
use crate::settings::{
    AltitudeUnit, DistanceUnit, Locale, SettingsSnapshot, SpeedUnit, UnitSettings,
    VerticalSpeedUnit,
};
use crate::topic::Instruments;
use crate::{
    ArrivalReserve, Ballast, Bugs, ChangeSetting, GlidePerformance, MacCready, Qnh, SetBallast,
    SetBugs, SetMacCready, SetQnh,
};
use claims::{assert_ok, assert_some_eq};
use updraft_units::Pressure;

#[test]
fn maccready_is_published_but_not_persisted_and_resets_on_restart() {
    let mut core = Core::new(SettingsSnapshot::default());
    let initial = Topic::GlidePerformance(GlidePerformance::default());
    assert_some_eq!(core.topics().last(), &initial);
    let mac_cready = claims::assert_ok!(MacCready::try_from(1.5));
    let performance = GlidePerformance {
        mac_cready,
        ..GlidePerformance::default()
    };
    let topic = Topic::GlidePerformance(performance);
    let effects = core.apply(SetMacCready { mac_cready }, at(0)).effects;
    assert_eq!(effects, vec![Effect::emit(topic.clone())]);
    assert_some_eq!(core.topics().last(), &topic);
    let repeated = core.apply(SetMacCready { mac_cready }, at(1));
    assert_eq!(repeated.effects, vec![]);

    let bugs = claims::assert_ok!(Bugs::try_from(10.0));
    let performance = GlidePerformance {
        mac_cready,
        bugs,
        ..GlidePerformance::default()
    };
    let topic = Topic::GlidePerformance(performance);
    let effects = core.apply(SetBugs { bugs }, at(1)).effects;
    assert_eq!(effects, vec![Effect::emit(topic)]);
    let repeated = core.apply(SetBugs { bugs }, at(1));
    assert_eq!(repeated.effects, vec![]);

    let ballast = claims::assert_ok!(Ballast::try_from(100.5));
    let performance = GlidePerformance {
        ballast,
        ..performance
    };
    let topic = Topic::GlidePerformance(performance);
    let effects = core.apply(SetBallast { ballast }, at(1)).effects;
    assert_eq!(effects, vec![Effect::emit(topic)]);
    assert_eq!(core.apply(SetBallast { ballast }, at(1)).effects, vec![]);

    let change = ChangeSetting::Locale { locale: Locale::De };
    let effects = core.apply(change, at(2)).effects;
    let Effect::PersistSettings(snapshot) = &effects[1] else {
        panic!("settings must be saved")
    };
    insta::assert_json_snapshot!(snapshot);
    let restarted = Core::new(snapshot.clone());
    assert_some_eq!(restarted.topics().last(), &initial);
}

#[test]
fn qnh_is_published_and_resets_on_restart() {
    let mut core = Core::new(SettingsSnapshot::default());
    let initial = Topic::Qnh(Qnh::default());
    assert!(core.topics().contains(&initial));

    let qnh = assert_ok!(Qnh::try_from(Pressure::from_hectopascals(1008.0)));
    let effects = core.apply(SetQnh { qnh }, at(0)).effects;
    assert_eq!(effects, vec![Effect::emit(Topic::Qnh(qnh))]);
    assert!(core.topics().contains(&Topic::Qnh(qnh)));
    assert_eq!(core.apply(SetQnh { qnh }, at(1)).effects, vec![]);

    let restarted = Core::new(core.settings_snapshot());
    assert!(restarted.topics().contains(&initial));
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
    assert_eq!(topics.len(), 16);
    assert_eq!(topics[0], Topic::Instruments(Instruments::default()));
    assert_eq!(topics[1], Topic::Settings(settings));
    let Topic::ExternalDevices(devices) = &topics[3] else {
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
            Topic::Aircraft(core.aircraft.clone()),
            Topic::ExternalDevices(Vec::new()),
            Topic::Airspace(AirspaceStatus::default()),
            Topic::Waypoints(crate::WaypointStatus::default()),
            Topic::Traffic(TrafficUpdate::Snapshot(Vec::new())),
            Topic::Trail(None),
            Topic::Navigation(None),
            Topic::PinnedTargets(Vec::new()),
            Topic::RecentTargets(Vec::new()),
            Topic::Task(Default::default()),
            Topic::TaskSaveFailed(false),
            Topic::FlightBoundaryQuestion(None),
            Topic::Qnh(Qnh::default()),
            Topic::GlidePerformance(GlidePerformance::default()),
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
            Topic::Aircraft(core.aircraft.clone()),
            Topic::ExternalDevices(Vec::new()),
            Topic::Airspace(AirspaceStatus::default()),
            Topic::Waypoints(crate::WaypointStatus::default()),
            Topic::Traffic(TrafficUpdate::Snapshot(Vec::new())),
            Topic::Trail(None),
            Topic::Navigation(None),
            Topic::PinnedTargets(Vec::new()),
            Topic::RecentTargets(Vec::new()),
            Topic::Task(Default::default()),
            Topic::TaskSaveFailed(false),
            Topic::FlightBoundaryQuestion(None),
            Topic::Qnh(Qnh::default()),
            Topic::GlidePerformance(GlidePerformance::default()),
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
fn setting_polar_updates_settings_and_requests_persistence() {
    let mut core = Core::new(SettingsSnapshot::default());
    let polar = claims::assert_ok!(crate::PolarId::try_from("LS 8-18".to_owned()));
    let settings = Settings {
        polar,
        ..Settings::default()
    };

    assert_eq!(
        core.apply(SetPolar { polar }, at(0)).effects,
        settings_effects(settings)
    );
    assert_eq!(core.apply(SetPolar { polar }, at(1)).effects, vec![]);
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
fn loaded_and_changed_polars_drive_netto() {
    use claims::{assert_ok, assert_some, assert_some_eq};
    let polar = assert_ok!(crate::PolarId::try_from("LS 8-18".to_owned()));
    let snapshot = SettingsSnapshot {
        settings: Settings {
            polar,
            ..Settings::default()
        },
        ..SettingsSnapshot::default()
    };
    let mut loaded = Core::new(snapshot);
    let mut changed = Core::new(SettingsSnapshot::default());
    let input = b"$LXWP0,Y,108,1000,1,1,1,1,1,1,239,174,10\r\n$PGRMZ,1000,m,2\r\n";
    for core in [&mut loaded, &mut changed] {
        let connection = ConnectionSpec::tcp("127.0.0.1", 4353);
        let add_device = AddExternalDevice::new(connection);
        let device = core.apply(add_device, at(0)).response;
        core.apply(Bytes::new(device, input), at(0));
        core.apply(Bytes::new(device, input), at(1_000));
    }
    let expected = assert_some!(loaded.instruments().derived);
    let before = assert_some!(changed.instruments().derived);
    assert_ne!(assert_some!(before.netto), assert_some!(expected.netto));
    assert_ne!(
        assert_some!(before.relative_vario),
        assert_some!(expected.relative_vario),
    );

    let effects = changed.apply(SetPolar { polar }, at(1_000)).effects;
    assert_some_eq!(changed.instruments().derived, expected);
    let instruments = Effect::emit(changed.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);

    let bugs = assert_ok!(Bugs::try_from(10.0));
    let clean = changed.instruments();
    let effects = changed.apply(SetBugs { bugs }, at(1_000)).effects;
    assert_ne!(changed.instruments(), clean);
    let instruments = Effect::emit(changed.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);

    let polar = crate::PolarId::default();
    let ballast = assert_ok!(Ballast::try_from(100.5));
    let dry = changed.instruments();
    let effects = changed.apply(SetBallast { ballast }, at(1_000)).effects;
    assert_ne!(changed.instruments(), dry);
    let instruments = Effect::emit(changed.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);
    changed.apply(SetPolar { polar }, at(1_000));
    loaded.apply(SetPolar { polar }, at(1_000));
    loaded.apply(SetBugs { bugs }, at(1_000));
    loaded.apply(SetBallast { ballast }, at(1_000));
    assert_eq!(changed.instruments(), loaded.instruments());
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
    use crate::SetEnergyCompensation;
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let expected = Settings {
            energy_compensation: enabled,
            ..Settings::default()
        };
        assert_eq!(
            core.apply(SetEnergyCompensation { enabled }, at(0)).effects,
            settings_effects(expected)
        );
        assert!(
            core.apply(SetEnergyCompensation { enabled }, at(0))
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
    use crate::SetFlarmPositionCorrection;
    let mut core = Core::new(SettingsSnapshot::default());
    for enabled in [false, true] {
        let expected = Settings {
            flarm_position_correction: enabled,
            ..Settings::default()
        };
        let command = SetFlarmPositionCorrection { enabled };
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
