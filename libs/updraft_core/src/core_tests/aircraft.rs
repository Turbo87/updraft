use super::super::*;
use super::support::{at, fill, fly};
use crate::{
    AddAircraft, AddAircraftConfiguration, AddAircraftError, AddConfigurationError, Aircraft,
    AircraftChange, AircraftConfiguration, AircraftConfigurationSource, AircraftPolar, Bugs,
    ChangeAircraft, ChangeAircraftError, ConfigurationNameError, GetGlideSnapshot, RadioId,
    RemoveAircraft, RemoveAircraftConfiguration, RemoveAircraftError, RemoveConfigurationError,
    SelectAircraft, SetTankWater, StartNewFlight, UnknownAircraft, WaterTanks, WingArea,
};
use claims::{assert_err_eq, assert_none, assert_ok, assert_some, assert_some_eq};
use std::sync::LazyLock;
use uuid::Uuid;

/// Returns an aircraft with one configuration. All its IDs are `id`.
fn aircraft(id: u128, preset_id: &str, configuration_id: &str) -> Aircraft {
    assert_ok!(serde_json::from_value(serde_json::json!({
        "id": Uuid::from_u128(id),
        "registration": "D-1111",
        "presetId": preset_id,
        "configurations": [{
            "id": Uuid::from_u128(id),
            "presetConfigurationId": configuration_id,
        }],
    })))
}

fn profiles(preset_id: &str, configuration_id: &str) -> AircraftProfiles {
    let id = Uuid::from_u128(10);
    assert_ok!(serde_json::from_value(serde_json::json!({
        "activeAircraftId": id,
        "activeConfigurationId": id,
        "aircraft": [aircraft(10, preset_id, configuration_id)],
    })))
}

/// Adds an aircraft and makes it active.
fn add_and_fly(preset_id: &str, configuration_id: &str) -> AddAircraft {
    AddAircraft {
        aircraft: aircraft(11, preset_id, configuration_id),
        fly: Some(AircraftConfigurationId(Uuid::from_u128(11))),
    }
}

const LS_8: AircraftId = AircraftId(Uuid::from_u128(1));
const LS_8_15M: AircraftConfigurationId = AircraftConfigurationId(Uuid::from_u128(2));
const LS_8_18M: AircraftConfigurationId = AircraftConfigurationId(Uuid::from_u128(3));
const ASK_21: AircraftId = AircraftId(Uuid::from_u128(4));
const ASK_21_DEFAULT: AircraftConfigurationId = AircraftConfigurationId(Uuid::from_u128(5));

/// Returns an LS 8 with two configurations and an ASK 21. The LS 8 with 15 m is
/// active.
fn fleet() -> AircraftProfiles {
    assert_ok!(serde_json::from_value(serde_json::json!({
        "activeAircraftId": LS_8,
        "activeConfigurationId": LS_8_15M,
        "aircraft": [
            {
                "id": LS_8,
                "registration": "D-0008",
                "presetId": "ls-8",
                "configurations": [
                    { "id": LS_8_15M, "presetConfigurationId": "15m" },
                    { "id": LS_8_18M, "presetConfigurationId": "18m" },
                ],
            },
            {
                "id": ASK_21,
                "registration": "D-0021",
                "presetId": "ask-21",
                "configurations": [{ "id": ASK_21_DEFAULT, "presetConfigurationId": "default" }],
            },
        ],
    })))
}

/// Returns the profiles that the effects publish and store.
#[track_caller]
fn published_and_persisted(effects: &[Effect]) -> AircraftProfiles {
    let persisted = effects.iter().find_map(|effect| match effect {
        Effect::PersistAircraft(aircraft) => Some(aircraft.clone()),
        _ => None,
    });
    let persisted = assert_some!(persisted);
    let topic = Effect::emit(Topic::Aircraft(persisted.published()));
    assert!(effects.contains(&topic));
    persisted
}

fn core_with(aircraft: AircraftProfiles) -> Core {
    let airspace = AirspaceState::none_at_startup();
    let pilots = Pilots::new_installation(PilotId(Uuid::nil()));
    let records = TrafficRecords::default();
    Core::with_stored_state(
        SettingsSnapshot::default(),
        aircraft,
        pilots,
        records,
        airspace,
    )
}

fn published_aircraft(core: &Core) -> crate::PublishedAircraftProfiles {
    let aircraft = core.topics().into_iter().find_map(|topic| match topic {
        Topic::Aircraft(aircraft) => Some(aircraft),
        _ => None,
    });
    assert_some!(aircraft)
}

#[test]
fn stored_aircraft_is_published() {
    let stored = profiles("ls-8", "18m");
    let core = core_with(stored.clone());
    assert_eq!(published_aircraft(&core), stored.published());
}

#[test]
fn polar_of_the_active_configuration_drives_netto() {
    let mut loaded = core_with(profiles("ls-8", "18m"));
    let mut changed = core_with(profiles("ls-8", "15m"));
    fly(&mut loaded);
    fly(&mut changed);
    let expected = assert_some!(loaded.instruments().derived);
    let before = assert_some!(changed.instruments().derived);
    assert_ne!(assert_some!(before.netto), assert_some!(expected.netto));
    assert_ne!(
        assert_some!(before.relative_vario),
        assert_some!(expected.relative_vario),
    );

    let effects = changed.apply(add_and_fly("ls-8", "18m"), at(1_000)).effects;
    assert_some_eq!(changed.instruments().derived, expected);
    let instruments = Effect::emit(changed.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);
}

#[test]
fn changed_aircraft_keeps_bugs_and_water() {
    let mut core = core_with(profiles("ls-8", "15m"));
    fly(&mut core);

    let bugs = assert_ok!(Bugs::try_from(10.0));
    let clean = core.instruments();
    let effects = core.apply(SetBugs { bugs }, at(1_000)).effects;
    assert_ne!(core.instruments(), clean);
    let instruments = Effect::emit(core.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);

    let dry = core.instruments();
    let effects = core.apply(fill(100.5), at(1_000)).effects;
    assert_ne!(core.instruments(), dry);
    let instruments = Effect::emit(core.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);

    core.apply(add_and_fly("ls-8", "18m"), at(1_000));
    let mut expected = core_with(profiles("ls-8", "18m"));
    fly(&mut expected);
    expected.apply(SetBugs { bugs }, at(1_000));
    expected.apply(fill(100.5), at(1_000));
    assert_eq!(core.instruments(), expected.instruments());
}

#[test]
fn changed_aircraft_publishes_the_glide_performance() {
    let mut core = core_with(fleet());
    let glide_performance = |core: &Core| {
        let topic = core.topics().into_iter().find_map(|topic| match topic {
            Topic::GlidePerformance(performance) => Some(performance),
            _ => None,
        });
        assert_some!(topic)
    };
    let before = glide_performance(&core);

    let select = SelectAircraft {
        aircraft_id: ASK_21,
        configuration_id: ASK_21_DEFAULT,
    };
    let effects = core.apply(select, at(0)).effects;
    let after = glide_performance(&core);
    assert_ne!(after.glide_ratio, before.glide_ratio);
    assert!(effects.contains(&Effect::emit(Topic::GlidePerformance(after))));

    let wing_area = AircraftChange::WingArea {
        configuration_id: ASK_21_DEFAULT,
        wing_area: Some(assert_ok!(WingArea::try_from(20.))),
    };
    let change = ChangeAircraft {
        aircraft_id: ASK_21,
        change: wing_area,
    };
    let effects = core.apply(change, at(0)).effects;
    let changed = glide_performance(&core);
    assert_some_eq!(changed.wing_loading_kilograms_per_square_meter, 22.25);
    assert!(effects.contains(&Effect::emit(Topic::GlidePerformance(changed))));

    let name = AircraftChange::TypeName {
        type_name: Some("K 21".into()),
    };
    let change = ChangeAircraft {
        aircraft_id: ASK_21,
        change: name,
    };
    let effects = core.apply(change, at(0)).effects;
    let mut topics = effects
        .iter()
        .filter(|effect| matches!(effect, Effect::Emit(_)));
    assert!(topics.all(|effect| matches!(effect, Effect::Emit(Topic::Aircraft(_)))));
}

/// Returns the name and the liters of each tank of the active configuration.
fn water_in_tanks(core: &Core) -> Vec<(String, f64)> {
    let water = core.topics().into_iter().find_map(|topic| match topic {
        Topic::GlidePerformance(performance) => Some(performance.water),
        _ => None,
    });
    let tanks = assert_some!(water).into_iter();
    tanks.map(|tank| (tank.name, tank.liters)).collect()
}

fn set_tank(tank: &str, liters: f64) -> SetTankWater {
    SetTankWater {
        tank: tank.into(),
        amount: assert_ok!(liters.try_into()),
    }
}

#[test]
fn water_of_one_tank_stops_at_its_capacity() {
    let mut core = core_with(profiles("js3", "15m"));
    let tanks = |wing, tail, trim| {
        let tanks = [("Wing", wing), ("Tail", tail), ("Trim", trim)];
        tanks.map(|(name, liters)| (String::from(name), liters))
    };
    core.apply(set_tank("Wing", 100.), at(0));
    core.apply(set_tank("Trim", 20.), at(0));
    assert_eq!(water_in_tanks(&core), tanks(100., 0., 8.9));

    let effects = core.apply(set_tank("Outer wing", 20.), at(0)).effects;
    assert_eq!(effects, vec![]);
    assert_eq!(water_in_tanks(&core), tanks(100., 0., 8.9));
}

#[test]
fn changed_water_tanks_reduce_the_water_to_fit() {
    let mut core = core_with(profiles("js3", "15m"));
    core.apply(set_tank("Wing", 100.), at(0));
    core.apply(set_tank("Tail", 5.), at(0));
    let own = water_tanks(serde_json::json!([
        { "name": "wing", "capacityLiters": 80.0, "dump": null },
        { "name": "Aft", "capacityLiters": 5.0, "dump": null },
    ]));
    assert_ok!(core.apply(change_water_tanks(Some(own)), at(0)).response);
    let expected = [("wing".into(), 80.), ("Aft".into(), 0.)];
    assert_eq!(water_in_tanks(&core), expected);
    let polar = assert_some!(core.apply(GetGlideSnapshot, at(0)).response.polar);
    // The empty aircraft, the pilot, and the water
    assert_eq!(polar.total_mass().as_kilograms(), 290. + 85. + 80.);

    // The preset has the tail tank again, but its water is lost.
    assert_ok!(core.apply(change_water_tanks(None), at(0)).response);
    let expected = [
        ("Wing".into(), 80.),
        ("Tail".into(), 0.),
        ("Trim".into(), 0.),
    ];
    assert_eq!(water_in_tanks(&core), expected);
}

#[test]
fn aircraft_without_water_tanks_loses_the_water() {
    let mut core = core_with(fleet());
    core.apply(fill(100.), at(0));
    let select = |aircraft_id, configuration_id| SelectAircraft {
        aircraft_id,
        configuration_id,
    };
    assert_ok!(core.apply(select(ASK_21, ASK_21_DEFAULT), at(0)).response);
    assert_eq!(water_in_tanks(&core), []);
    assert_ok!(core.apply(select(LS_8, LS_8_15M), at(0)).response);
    assert!(
        water_in_tanks(&core)
            .iter()
            .all(|(_, liters)| *liters == 0.)
    );
}

#[test]
fn new_flight_removes_bugs_and_water_from_netto() {
    let mut core = core_with(profiles("ls-8", "15m"));
    let bugs = assert_ok!(Bugs::try_from(10.0));
    core.apply(SetBugs { bugs }, at(0));
    core.apply(fill(100.5), at(0));
    core.apply(StartNewFlight, at(0));
    fly(&mut core);

    let mut expected = core_with(profiles("ls-8", "15m"));
    fly(&mut expected);
    assert_eq!(core.instruments(), expected.instruments());
}

#[test]
fn aircraft_with_an_unknown_preset_has_no_values_from_a_polar() {
    let mut loaded = core_with(profiles("unknown", "15m"));
    let mut changed = core_with(assert_ok!(serde_json::from_value(serde_json::json!({
        "activeAircraftId": Uuid::from_u128(12),
        "activeConfigurationId": Uuid::from_u128(12),
        "aircraft": [aircraft(12, "ls-8", "15m"), aircraft(13, "unknown", "15m")],
    }))));
    fly(&mut loaded);
    fly(&mut changed);
    let select = SelectAircraft {
        aircraft_id: AircraftId(Uuid::from_u128(13)),
        configuration_id: AircraftConfigurationId(Uuid::from_u128(13)),
    };
    assert_ok!(changed.apply(select, at(1_000)).response);

    for core in [&mut loaded, &mut changed] {
        let bugs = assert_ok!(Bugs::try_from(10.0));
        core.apply(SetBugs { bugs }, at(1_000));
        assert_none!(core.apply(GetGlideSnapshot, at(1_000)).response.polar);
        let derived = assert_some!(core.instruments().derived);
        assert_some!(derived.vario);
        assert_none!(derived.netto);
        assert_none!(derived.relative_vario);
        assert_none!(derived.estimated_netto);
        assert_none!(derived.estimated_relative_vario);
    }
}

#[test]
fn selection_changes_the_aircraft_and_the_configuration_together() {
    let mut core = core_with(fleet());
    fly(&mut core);

    for (aircraft_id, configuration_id, reference_mass) in [
        (LS_8, LS_8_18M, 33. * 11.4),
        (ASK_21, ASK_21_DEFAULT, 570.),
        (LS_8, LS_8_15M, 33. * 10.5),
    ] {
        let select = SelectAircraft {
            aircraft_id,
            configuration_id,
        };
        let update = core.apply(select, at(1_000));
        assert_ok!(update.response);

        let published = published_and_persisted(&update.effects).published();
        assert_eq!(published.active_aircraft_id, aircraft_id);
        assert_eq!(published.active_configuration_id, configuration_id);
        assert_eq!(published_aircraft(&core), published);

        let polar = assert_some!(core.apply(GetGlideSnapshot, at(1_000)).response.polar);
        assert_eq!(polar.reference_mass().as_kilograms(), reference_mass);
        let instruments = Effect::emit(core.instruments().as_topic());
        assert_some_eq!(update.effects.last(), &instruments);
    }
}

#[test]
fn selection_of_the_active_configuration_has_no_effects() {
    let mut core = core_with(fleet());
    let select = SelectAircraft {
        aircraft_id: LS_8,
        configuration_id: LS_8_15M,
    };
    let update = core.apply(select, at(0));
    assert_ok!(update.response);
    assert_eq!(update.effects, []);
}

#[test]
fn selection_of_an_unknown_configuration_is_rejected() {
    let mut core = core_with(fleet());
    let unknown = AircraftId(Uuid::from_u128(9));
    for (aircraft_id, configuration_id) in [(unknown, LS_8_18M), (LS_8, ASK_21_DEFAULT)] {
        let select = SelectAircraft {
            aircraft_id,
            configuration_id,
        };
        let update = core.apply(select, at(0));
        assert_err_eq!(update.response, UnknownAircraft);
        assert_eq!(update.effects, []);
    }
    assert_eq!(published_aircraft(&core), fleet().published());
}

#[test]
fn removal_keeps_the_active_aircraft() {
    let mut core = core_with(fleet());

    let update = core.apply(RemoveAircraft { aircraft_id: LS_8 }, at(0));
    assert_err_eq!(update.response, RemoveAircraftError::Active);
    assert_eq!(update.effects, []);

    let remove = RemoveAircraft {
        aircraft_id: ASK_21,
    };
    let update = core.apply(remove, at(0));
    assert_ok!(update.response);
    let remaining = published_and_persisted(&update.effects);
    assert_eq!(remaining.aircraft(), &fleet().aircraft()[..1]);
    assert_eq!(published_aircraft(&core), remaining.published());

    let update = core.apply(remove, at(0));
    assert_err_eq!(update.response, RemoveAircraftError::Unknown);
    assert_eq!(update.effects, []);
}

#[test]
fn added_aircraft_can_become_active() {
    let mut core = core_with(profiles("ls-8", "15m"));
    let first = aircraft(10, "ls-8", "15m");
    let ask_21 = fleet().aircraft()[1].clone();

    let add = AddAircraft {
        aircraft: ask_21.clone(),
        fly: None,
    };
    let update = core.apply(add, at(0));
    assert_ok!(update.response);
    let added = published_and_persisted(&update.effects);
    assert_eq!(added.published().active_aircraft_id, first.id);
    assert_eq!(added.aircraft(), [first, ask_21]);

    let mut other = fleet().aircraft()[0].clone();
    other.id = AircraftId(Uuid::from_u128(6));
    let add = AddAircraft {
        aircraft: other.clone(),
        fly: Some(LS_8_18M),
    };
    let update = core.apply(add, at(0));
    assert_ok!(update.response);
    let published = published_and_persisted(&update.effects).published();
    assert_eq!(published.aircraft.len(), 3);
    assert_eq!(published.active_aircraft_id, other.id);
    assert_eq!(published.active_configuration_id, LS_8_18M);
    let polar = assert_some!(core.apply(GetGlideSnapshot, at(0)).response.polar);
    assert_eq!(polar.reference_mass().as_kilograms(), 33. * 11.4);
}

#[test]
fn incomplete_aircraft_is_not_added() {
    let valid = fleet().aircraft()[1].clone();
    let blank = Aircraft {
        registration: Some(" ".into()),
        ..valid.clone()
    };
    let unregistered = Aircraft {
        registration: None,
        ..valid.clone()
    };
    let unconfigured = Aircraft {
        configurations: Vec::new(),
        ..valid.clone()
    };
    let unknown = Aircraft {
        preset_id: Some("unknown".into()),
        ..valid.clone()
    };
    for (aircraft, fly, error) in [
        (blank, None, AddAircraftError::MissingRegistration),
        (unregistered, None, AddAircraftError::MissingRegistration),
        (unconfigured, None, AddAircraftError::MissingConfiguration),
        (unknown, None, AddAircraftError::UnknownPreset),
        (
            valid,
            Some(LS_8_18M),
            AddAircraftError::UnknownConfiguration,
        ),
    ] {
        let mut core = core_with(profiles("ls-8", "15m"));
        let update = core.apply(AddAircraft { aircraft, fly }, at(0));
        assert_err_eq!(update.response, error);
        assert_eq!(update.effects, []);
        let unchanged = profiles("ls-8", "15m").published();
        assert_eq!(published_aircraft(&core), unchanged);
    }
}

/// Applies a change to the ASK 21 and returns the changed aircraft.
#[track_caller]
fn change_ask_21(core: &mut Core, change: AircraftChange) -> Aircraft {
    let change = ChangeAircraft {
        aircraft_id: ASK_21,
        change,
    };
    let update = core.apply(change, at(0));
    assert_ok!(update.response);
    let changed = published_and_persisted(&update.effects);
    assert_eq!(changed.aircraft()[0], fleet().aircraft()[0]);
    assert_eq!(published_aircraft(core), changed.published());
    changed.aircraft()[1].clone()
}

#[test]
fn identity_of_an_aircraft_can_change() {
    let mut core = core_with(fleet());
    let mut expected = fleet().aircraft()[1].clone();

    let registration = String::from("D-0022");
    expected.registration = Some(registration.clone());
    let change = AircraftChange::Registration { registration };
    assert_eq!(change_ask_21(&mut core, change), expected);

    for competition_id in [Some(String::from("aB")), None] {
        expected.competition_id = competition_id.clone();
        let change = AircraftChange::CompetitionId { competition_id };
        assert_eq!(change_ask_21(&mut core, change), expected);
    }

    let [first, second] = ["DD0021", "3E0021"].map(|id| assert_ok!(id.parse::<RadioId>()));
    for (change, radio_ids) in [
        (AircraftChange::AddRadioId { radio_id: first }, vec![first]),
        (
            AircraftChange::AddRadioId { radio_id: second },
            vec![first, second],
        ),
        (
            AircraftChange::RemoveRadioId { radio_id: first },
            vec![second],
        ),
    ] {
        expected.radio_ids = radio_ids;
        assert_eq!(change_ask_21(&mut core, change), expected);
    }
}

#[test]
fn type_name_of_the_preset_is_not_stored() {
    let type_name = |name: &str| AircraftChange::TypeName {
        type_name: Some(name.into()),
    };
    for restore in [
        type_name("ASK 21"),
        AircraftChange::TypeName { type_name: None },
    ] {
        let mut core = core_with(fleet());
        let changed = change_ask_21(&mut core, type_name("ASK 21 B"));
        assert_some_eq!(changed.type_name, "ASK 21 B");
        assert_none!(change_ask_21(&mut core, restore).type_name);
    }
}

#[test]
fn unchanged_identity_has_no_effects() {
    let mut core = core_with(fleet());
    let radio_id = assert_ok!("DD0021".parse::<RadioId>());
    change_ask_21(&mut core, AircraftChange::AddRadioId { radio_id });

    let unknown = assert_ok!("3E0021".parse::<RadioId>());
    for change in [
        AircraftChange::Registration {
            registration: "D-0021".into(),
        },
        AircraftChange::AddRadioId { radio_id },
        AircraftChange::RemoveRadioId { radio_id: unknown },
    ] {
        let change = ChangeAircraft {
            aircraft_id: ASK_21,
            change,
        };
        let update = core.apply(change, at(0));
        assert_ok!(update.response);
        assert_eq!(update.effects, []);
    }
}

#[test]
fn invalid_change_of_an_aircraft_is_rejected() {
    let mut core = core_with(fleet());
    let registration = |registration: &str| AircraftChange::Registration {
        registration: registration.into(),
    };
    let unknown = AircraftId(Uuid::from_u128(9));
    for (aircraft_id, change, error) in [
        (
            ASK_21,
            registration(" "),
            ChangeAircraftError::MissingRegistration,
        ),
        (
            unknown,
            registration("D-0022"),
            ChangeAircraftError::Unknown,
        ),
    ] {
        let update = core.apply(
            ChangeAircraft {
                aircraft_id,
                change,
            },
            at(0),
        );
        assert_err_eq!(update.response, error);
        assert_eq!(update.effects, []);
    }
    assert_eq!(published_aircraft(&core), fleet().published());
}

/// Returns a polar that no preset has.
fn own_polar() -> AircraftPolar {
    assert_ok!(serde_json::from_value(serde_json::json!({
        "points": [
            { "speedMetersPerSecond": 25.0, "sinkMetersPerSecond": 0.8 },
            { "speedMetersPerSecond": 35.0, "sinkMetersPerSecond": 1.3 },
            { "speedMetersPerSecond": 45.0, "sinkMetersPerSecond": 2.6 },
        ],
        "referenceMassKilograms": 333.0,
    })))
}

fn change_polar(
    configuration_id: AircraftConfigurationId,
    polar: Option<AircraftPolar>,
) -> ChangeAircraft {
    ChangeAircraft {
        aircraft_id: LS_8,
        change: AircraftChange::Polar {
            configuration_id,
            polar,
        },
    }
}

#[test]
fn own_polar_replaces_the_polar_from_the_preset() {
    let mut core = core_with(fleet());
    fly(&mut core);
    let with_preset = core.instruments();

    let update = core.apply(change_polar(LS_8_15M, Some(own_polar())), at(1_000));
    assert_ok!(update.response);
    let polar = assert_some!(core.apply(GetGlideSnapshot, at(1_000)).response.polar);
    assert_eq!(polar.reference_mass().as_kilograms(), 333.);
    assert_ne!(core.instruments(), with_preset);
    let instruments = Effect::emit(core.instruments().as_topic());
    assert_some_eq!(update.effects.last(), &instruments);

    let changed = published_and_persisted(&update.effects);
    let [first, second] = changed.aircraft()[0].configurations.as_slice() else {
        panic!("expected two configurations");
    };
    assert_some_eq!(first.polar, own_polar());
    assert_none!(second.polar);
    let published = &changed.published().aircraft[0].configurations[0];
    let preset = &fleet().published().aircraft[0].configurations[0];
    assert_some_eq!(published.polar, own_polar().published());
    assert_eq!(published.preset_polar, preset.polar);

    let json = assert_ok!(serde_json::to_value(&changed));
    assert_eq!(
        assert_ok!(serde_json::from_value::<AircraftProfiles>(json)),
        changed
    );

    assert_ok!(core.apply(change_polar(LS_8_15M, None), at(1_000)).response);
    assert_eq!(core.instruments(), with_preset);
    assert_eq!(published_aircraft(&core), fleet().published());
}

#[test]
fn values_of_the_preset_are_not_stored() {
    let mut core = core_with(fleet());
    let preset = fleet().published().aircraft[1].configurations[0].clone();
    let values = assert_some!(preset.polar).values;
    let changes = [
        AircraftChange::Polar {
            configuration_id: ASK_21_DEFAULT,
            polar: Some(assert_ok!(AircraftPolar::try_from(values))),
        },
        AircraftChange::WingArea {
            configuration_id: ASK_21_DEFAULT,
            wing_area: preset.wing_area,
        },
    ];
    for change in changes {
        let change = ChangeAircraft {
            aircraft_id: ASK_21,
            change,
        };
        let update = core.apply(change, at(0));
        assert_ok!(update.response);
        assert_eq!(update.effects, []);
    }
}

#[test]
fn own_wing_area_replaces_the_wing_area_from_the_preset() {
    let mut core = core_with(fleet());
    let preset = fleet().published().aircraft[1].configurations[0].wing_area;
    let change = |wing_area| AircraftChange::WingArea {
        configuration_id: ASK_21_DEFAULT,
        wing_area,
    };
    let own = assert_ok!(WingArea::try_from(18.5));

    let changed = change_ask_21(&mut core, change(Some(own)));
    assert_some_eq!(changed.configurations[0].wing_area, own);
    let published = &published_aircraft(&core).aircraft[1].configurations[0];
    assert_some_eq!(published.wing_area, own);
    assert_eq!(published.preset_wing_area, preset);

    let restored = change_ask_21(&mut core, change(None));
    assert_none!(restored.configurations[0].wing_area);
    assert_eq!(published_aircraft(&core), fleet().published());
}

fn water_tanks(tanks: serde_json::Value) -> WaterTanks {
    assert_ok!(serde_json::from_value(tanks))
}

/// Changes the water tanks of the only configuration of [`profiles()`].
fn change_water_tanks(water_tanks: Option<WaterTanks>) -> ChangeAircraft {
    let id = Uuid::from_u128(10);
    ChangeAircraft {
        aircraft_id: AircraftId(id),
        change: AircraftChange::WaterTanks {
            configuration_id: AircraftConfigurationId(id),
            water_tanks,
        },
    }
}

#[test]
fn own_water_tanks_replace_all_tanks_from_the_preset() {
    let stored = profiles("js3", "15m");
    let mut core = core_with(stored.clone());
    let preset = published_aircraft(&core).aircraft[0].configurations[0].clone();
    assert_eq!(preset.water_tanks, preset.preset_water_tanks);
    insta::assert_json_snapshot!(preset.water_tanks, @r#"
    [
      {
        "name": "Wing",
        "capacityLiters": 156.0,
        "dump": {
          "timeSeconds": 300
        },
        "armMeters": 0.247
      },
      {
        "name": "Tail",
        "capacityLiters": 5.8,
        "dump": {
          "timeSeconds": 190
        },
        "armMeters": 4.285
      },
      {
        "name": "Trim",
        "capacityLiters": 8.9,
        "dump": null,
        "armMeters": 4.51
      }
    ]
    "#);

    let wing = water_tanks(serde_json::json!([
        { "name": "Wing", "capacityLiters": 150.0, "dump": { "timeSeconds": null }, "armMeters": null },
    ]));
    for own in [wing, WaterTanks::default()] {
        let update = core.apply(change_water_tanks(Some(own.clone())), at(0));
        assert_ok!(update.response);
        let changed = published_and_persisted(&update.effects);
        assert_some_eq!(&changed.aircraft()[0].configurations[0].water_tanks, &own);
        let published = &published_aircraft(&core).aircraft[0].configurations[0];
        assert_some_eq!(&published.water_tanks, &own);
        assert_eq!(published.preset_water_tanks, preset.water_tanks);

        for restore in [None, preset.water_tanks.clone()] {
            assert_ok!(
                core.apply(change_water_tanks(Some(own.clone())), at(0))
                    .response
            );
            let update = core.apply(change_water_tanks(restore), at(0));
            assert_ok!(update.response);
            assert_eq!(published_and_persisted(&update.effects), stored);
        }
    }
}

#[test]
fn unknown_water_tanks_differ_from_no_water_tanks() {
    let published = |preset_id, configuration_id| {
        let core = core_with(profiles(preset_id, configuration_id));
        let configuration = published_aircraft(&core).aircraft[0].configurations[0].clone();
        assert_eq!(configuration.water_tanks, configuration.preset_water_tanks);
        configuration.water_tanks
    };
    assert_some_eq!(published("ask-21", "default"), WaterTanks::default());
    assert_none!(published("unknown", "default"));
}

#[test]
fn removed_own_water_tanks_are_unknown_without_tanks_from_the_preset() {
    let mut core = core_with(profiles("unknown", "default"));
    let own = water_tanks(serde_json::json!([
        { "name": "Wing", "capacityLiters": 150.0, "dump": null },
    ]));
    assert_ok!(core.apply(change_water_tanks(Some(own)), at(0)).response);

    let update = core.apply(change_water_tanks(Some(WaterTanks::default())), at(0));
    assert_ok!(update.response);
    let changed = published_and_persisted(&update.effects);
    assert_none!(&changed.aircraft()[0].configurations[0].water_tanks);
}

static NO_FLAPS: LazyLock<serde_json::Value> =
    LazyLock::new(|| serde_json::json!({ "referenceMassKilograms": null, "settings": [] }));

/// Changes a value of the only configuration of [`profiles()`].
fn change_configuration(mut change: serde_json::Value) -> ChangeAircraft {
    let id = Uuid::from_u128(10);
    change["configurationId"] = serde_json::json!(id);
    ChangeAircraft {
        aircraft_id: AircraftId(id),
        change: assert_ok!(serde_json::from_value(change)),
    }
}

#[test]
fn own_flaps_replace_all_flaps_from_the_preset() {
    let change =
        |flaps| change_configuration(serde_json::json!({ "type": "flaps", "flaps": flaps }));
    let published = |core: &Core| published_aircraft(core).aircraft[0].configurations[0].clone();

    let stored = profiles("js3", "15m");
    let mut core = core_with(stored.clone());
    let preset = published(&core);
    assert_eq!(preset.flaps, preset.preset_flaps);
    insta::assert_json_snapshot!(preset.flaps);

    let setting = serde_json::json!({
        "referenceMassKilograms": 400.0,
        "settings": [
            { "name": "1", "bestFromMetersPerSecond": 50.0, "maxMetersPerSecond": null },
        ],
    });
    for own in [setting, NO_FLAPS.clone()] {
        for restore in [serde_json::Value::Null, serde_json::json!(preset.flaps)] {
            let update = core.apply(change(own.clone()), at(0));
            assert_ok!(update.response);
            let changed = published_and_persisted(&update.effects);
            let flaps = &changed.aircraft()[0].configurations[0].flaps;
            assert_eq!(assert_ok!(serde_json::to_value(flaps)), own);
            assert_eq!(&published(&core).flaps, flaps);
            assert_eq!(published(&core).preset_flaps, preset.flaps);

            let update = core.apply(change(restore), at(0));
            assert_ok!(update.response);
            assert_eq!(published_and_persisted(&update.effects), stored);
        }
    }
}

#[test]
fn unknown_flaps_differ_from_no_flaps() {
    let published = |preset_id, configuration_id| {
        let published = profiles(preset_id, configuration_id).published();
        let configuration = &published.aircraft[0].configurations[0];
        assert_eq!(configuration.flaps, configuration.preset_flaps);
        assert_ok!(serde_json::to_value(&configuration.flaps))
    };
    assert_eq!(published("ls-8", "15m"), *NO_FLAPS);
    assert_eq!(published("ask-14", "default"), serde_json::Value::Null);
}

#[test]
fn removed_own_flaps_are_unknown_without_flaps_from_the_preset() {
    let change =
        |flaps| change_configuration(serde_json::json!({ "type": "flaps", "flaps": flaps }));
    let stored = profiles("ask-14", "default");
    let mut core = core_with(stored.clone());
    let own = serde_json::json!({
        "referenceMassKilograms": null,
        "settings": [
            { "name": "1", "bestFromMetersPerSecond": null, "maxMetersPerSecond": 50.0 },
        ],
    });
    assert_ok!(core.apply(change(own), at(0)).response);

    let update = core.apply(change(NO_FLAPS.clone()), at(0));
    assert_ok!(update.response);
    assert_eq!(published_and_persisted(&update.effects), stored);
}

#[test]
fn own_handicaps_replace_single_handicaps_from_the_preset() {
    let dmst = |index| {
        change_configuration(serde_json::json!({ "type": "dmstIndex", "dmstIndex": index }))
    };
    let olc = |handicap| {
        change_configuration(serde_json::json!({ "type": "olcHandicap", "olcHandicap": handicap }))
    };
    let stored = profiles("js3", "15m");
    let mut core = core_with(stored.clone());
    let preset = stored.published();

    // `dmstIndex`, `presetDmstIndex`, `olcHandicap`, and `presetOlcHandicap`
    let mut apply = |change| {
        let update = core.apply(change, at(0));
        assert_ok!(update.response);
        let persisted = published_and_persisted(&update.effects);
        let published = persisted.published();
        let json = assert_ok!(serde_json::to_value(
            &published.aircraft[0].configurations[0]
        ));
        let values = [
            "dmstIndex",
            "presetDmstIndex",
            "olcHandicap",
            "presetOlcHandicap",
        ];
        (persisted, values.map(|name| json[name].as_f64()))
    };
    let (_, values) = apply(dmst(Some(113.5)));
    assert_eq!(values, [Some(113.5), Some(116.), Some(116.), Some(116.)]);
    let (_, values) = apply(olc(Some(112.)));
    assert_eq!(values, [Some(113.5), Some(116.), Some(112.), Some(116.)]);

    let (_, values) = apply(dmst(None));
    assert_eq!(values, [Some(116.), Some(116.), Some(112.), Some(116.)]);
    let (restored, _) = apply(olc(Some(116.)));
    assert_eq!(restored, stored);
    assert_eq!(restored.published(), preset);
}

#[test]
fn own_masses_replace_single_masses_from_the_preset() {
    let empty =
        |mass| change_configuration(serde_json::json!({ "type": "emptyMass", "emptyMass": mass }));
    let max = |mass| {
        change_configuration(
            serde_json::json!({ "type": "maxTakeoffMass", "maxTakeoffMass": mass }),
        )
    };
    let stored = profiles("ls-8", "15m");
    let mut core = core_with(stored.clone());

    // `emptyMass`, `presetEmptyMass`, `maxTakeoffMass`, and `presetMaxTakeoffMass`
    let mut apply = |change| {
        let update = core.apply(change, at(0));
        assert_ok!(update.response);
        let persisted = published_and_persisted(&update.effects);
        let json = assert_ok!(serde_json::to_value(
            &persisted.published().aircraft[0].configurations[0]
        ));
        let values = [
            "emptyMass",
            "presetEmptyMass",
            "maxTakeoffMass",
            "presetMaxTakeoffMass",
        ];
        (persisted, values.map(|name| json[name].as_f64()))
    };
    let (_, values) = apply(empty(Some(262.5)));
    assert_eq!(values, [Some(262.5), Some(270.), Some(525.), Some(525.)]);
    let (_, values) = apply(max(Some(500.)));
    assert_eq!(values, [Some(262.5), Some(270.), Some(500.), Some(525.)]);

    let (_, values) = apply(empty(None));
    assert_eq!(values, [Some(270.), Some(270.), Some(500.), Some(525.)]);
    let (restored, _) = apply(max(Some(525.)));
    assert_eq!(restored, stored);
}

#[test]
fn own_seats_replace_the_seats_from_the_preset() {
    let seats = |seats: serde_json::Value| {
        let change = serde_json::json!({ "type": "seats", "seats": seats });
        ChangeAircraft {
            aircraft_id: AircraftId(Uuid::from_u128(10)),
            change: assert_ok!(serde_json::from_value(change)),
        }
    };
    for (preset_id, configuration_id, preset_seats) in [
        ("ls-8", "15m", serde_json::json!("one")),
        ("ask-21", "default", serde_json::json!("tandem")),
        ("stemme-s12", "25m", serde_json::json!("sideBySide")),
    ] {
        let stored = profiles(preset_id, configuration_id);
        let mut core = core_with(stored.clone());
        let mut apply = |value: &serde_json::Value| {
            let update = core.apply(seats(value.clone()), at(0));
            assert_ok!(update.response);
            published_and_persisted(&update.effects)
        };
        let published = |aircraft: &AircraftProfiles| {
            let aircraft = assert_ok!(serde_json::to_value(&aircraft.published().aircraft[0]));
            (aircraft["seats"].clone(), aircraft["presetSeats"].clone())
        };
        assert_eq!(
            published(&stored),
            (preset_seats.clone(), preset_seats.clone()),
            "{preset_id}"
        );

        let own = serde_json::json!(match preset_id {
            "ask-21" => "sideBySide",
            _ => "tandem",
        });
        assert_eq!(published(&apply(&own)), (own, preset_seats.clone()));
        assert_eq!(apply(&preset_seats), stored);
    }
}

#[test]
fn published_speeds_come_from_the_preset() {
    let core = core_with(profiles("js3", "15m"));
    let published = published_aircraft(&core).aircraft.remove(0);
    let configuration = &published.configurations[0];
    assert_eq!(configuration.speeds, configuration.preset_speeds);
    insta::assert_json_snapshot!(configuration.speeds);
}

#[test]
fn own_speeds_replace_single_speeds_from_the_preset() {
    let speed =
        |kind: &str, speed| serde_json::json!({ "type": "speed", "kind": kind, "speed": speed });
    let stall_speed = |stall_speed: serde_json::Value| serde_json::json!({ "type": "stallSpeed", "stallSpeed": stall_speed });
    let vne = |vne: serde_json::Value| serde_json::json!({ "type": "vne", "vne": vne });

    let stored = profiles("js3", "15m");
    let preset = stored.published().aircraft[0].configurations[0]
        .preset_speeds
        .clone();
    let json = assert_ok!(serde_json::to_value(&preset));
    let own_stall_speed =
        serde_json::json!({ "speedMetersPerSecond": 20.0, "massKilograms": null });
    let own_vne = serde_json::json!({
        "speedMetersPerSecond": 75.0,
        "constantUpToMeters": null,
        "table": [],
    });
    let mut changes = vec![
        (
            "stallSpeed",
            stall_speed(own_stall_speed),
            stall_speed(json["stallSpeed"].clone()),
            stall_speed(serde_json::Value::Null),
        ),
        (
            "vne",
            vne(own_vne),
            vne(json["vne"].clone()),
            vne(serde_json::Value::Null),
        ),
    ];
    for kind in [
        "minApproach",
        "vra",
        "va",
        "maxWinchLaunch",
        "maxAerotow",
        "maxLandingGear",
        "maxAirbrake",
    ] {
        changes.push((
            kind,
            speed(kind, Some(30.)),
            speed(kind, json[kind].as_f64()),
            speed(kind, None),
        ));
    }

    let mut core = core_with(stored.clone());
    for (field, own, same_as_preset, restore) in changes {
        for restore in [same_as_preset, restore] {
            let update = core.apply(change_configuration(own.clone()), at(0));
            assert_ok!(update.response);
            published_and_persisted(&update.effects);

            let published = &published_aircraft(&core).aircraft[0].configurations[0];
            let mut expected = json.clone();
            expected[field] = own.get(field).unwrap_or(&own["speed"]).clone();
            assert_eq!(
                assert_ok!(serde_json::to_value(&published.speeds)),
                expected
            );
            assert_eq!(published.preset_speeds, preset);

            let update = core.apply(change_configuration(restore), at(0));
            assert_ok!(update.response);
            assert_eq!(published_and_persisted(&update.effects), stored);
        }
    }
}

#[test]
fn aircraft_with_an_unknown_preset_can_have_an_own_polar() {
    let mut core = core_with(profiles("unknown", "15m"));
    let id = Uuid::from_u128(10);
    let change = ChangeAircraft {
        aircraft_id: AircraftId(id),
        ..change_polar(AircraftConfigurationId(id), Some(own_polar()))
    };
    let update = core.apply(change, at(0));
    assert_ok!(update.response);
    assert_some!(core.apply(GetGlideSnapshot, at(0)).response.polar);

    let changed = published_and_persisted(&update.effects);
    assert_some_eq!(&changed.aircraft()[0].preset_id, "unknown");
    let published = &changed.published().aircraft[0].configurations[0];
    assert_some_eq!(published.polar, own_polar().published());
    assert_none!(published.preset_polar);
}

#[test]
fn polar_of_an_unknown_configuration_is_rejected() {
    let mut core = core_with(fleet());
    let update = core.apply(change_polar(ASK_21_DEFAULT, Some(own_polar())), at(0));
    assert_err_eq!(update.response, ChangeAircraftError::UnknownConfiguration);
    assert_eq!(update.effects, []);
}

fn rename_configuration(
    aircraft_id: AircraftId,
    configuration_id: AircraftConfigurationId,
    name: Option<&str>,
) -> ChangeAircraft {
    ChangeAircraft {
        aircraft_id,
        change: AircraftChange::ConfigurationName {
            configuration_id,
            name: name.map(Into::into),
        },
    }
}

#[test]
fn own_configuration_name_replaces_the_name_from_the_preset() {
    for restore in [Some("18 m"), None] {
        let mut core = core_with(fleet());
        let rename = rename_configuration(LS_8, LS_8_18M, Some("Competition"));
        let update = core.apply(rename, at(0));
        assert_ok!(update.response);
        let renamed = published_and_persisted(&update.effects);
        let stored = &renamed.aircraft()[0].configurations[1];
        assert_some_eq!(&stored.name, "Competition");
        let published = &renamed.published().aircraft[0].configurations[1];
        assert_some_eq!(&published.name, "Competition");
        assert_some_eq!(published.preset_name, "18 m");

        let update = core.apply(rename_configuration(LS_8, LS_8_18M, restore), at(0));
        assert_ok!(update.response);
        assert_eq!(published_and_persisted(&update.effects), fleet());
    }
}

#[test]
fn configuration_name_can_change_its_case() {
    let mut core = core_with(fleet());
    let update = core.apply(rename_configuration(LS_8, LS_8_18M, Some("18 M")), at(0));
    assert_ok!(update.response);
    let renamed = published_and_persisted(&update.effects);
    assert_some_eq!(&renamed.aircraft()[0].configurations[1].name, "18 M");
}

#[test]
fn missing_or_used_configuration_name_is_rejected() {
    let mut core = core_with(fleet());
    let rename = rename_configuration(LS_8, LS_8_15M, Some("Ärmel"));
    assert_ok!(core.apply(rename, at(0)).response);
    let before = published_aircraft(&core);

    for (aircraft_id, configuration_id, name, error) in [
        (LS_8, LS_8_18M, Some(" "), ConfigurationNameError::Missing),
        (
            ASK_21,
            ASK_21_DEFAULT,
            None,
            ConfigurationNameError::Missing,
        ),
        (LS_8, LS_8_18M, Some("ärmel "), ConfigurationNameError::Used),
    ] {
        let rename = rename_configuration(aircraft_id, configuration_id, name);
        let update = core.apply(rename, at(0));
        assert_err_eq!(update.response, error.into());
        assert_eq!(update.effects, []);
    }
    assert_eq!(published_aircraft(&core), before);
}

#[test]
fn name_from_the_preset_is_not_restored_while_another_configuration_uses_it() {
    let mut core = core_with(fleet());
    for (configuration_id, name) in [(LS_8_18M, "Competition"), (LS_8_15M, "18 m")] {
        let rename = rename_configuration(LS_8, configuration_id, Some(name));
        assert_ok!(core.apply(rename, at(0)).response);
    }
    let update = core.apply(rename_configuration(LS_8, LS_8_18M, None), at(0));
    assert_err_eq!(update.response, ConfigurationNameError::Used.into());
}

const NEW: AircraftConfigurationId = AircraftConfigurationId(Uuid::from_u128(20));

fn add_configuration(
    aircraft_id: AircraftId,
    name: &str,
    source: AircraftConfigurationSource,
) -> AddAircraftConfiguration {
    AddAircraftConfiguration {
        aircraft_id,
        configuration_id: NEW,
        name: name.into(),
        source,
    }
}

#[test]
fn copied_configuration_keeps_the_preset_and_the_own_values() {
    let mut core = core_with(fleet());
    let change = change_polar(LS_8_18M, Some(own_polar()));
    assert_ok!(core.apply(change, at(0)).response);

    let source = AircraftConfigurationSource::Copy {
        configuration_id: LS_8_18M,
    };
    let update = core.apply(add_configuration(LS_8, "Competition", source), at(0));
    assert_ok!(update.response);
    let added = published_and_persisted(&update.effects);
    let [first, second, copy] = added.aircraft()[0].configurations.as_slice() else {
        panic!("expected three configurations");
    };
    assert_eq!(first, &fleet().aircraft()[0].configurations[0]);
    let expected = AircraftConfiguration {
        id: NEW,
        name: Some("Competition".into()),
        ..second.clone()
    };
    assert_eq!(copy, &expected);
    assert_some_eq!(copy.polar, own_polar());
    assert_none!(copy.wing_area);
    assert_eq!(added.published().active_configuration_id, LS_8_15M);
}

#[test]
fn configuration_of_the_preset_is_added_with_its_name() {
    let mut core = core_with(fleet());
    let source = AircraftConfigurationSource::Preset {
        preset_configuration_id: "15m-neo".into(),
    };
    let add = add_configuration(LS_8, "15 m neo", source);
    let update = core.apply(add, at(0));
    assert_ok!(update.response);
    let added = published_and_persisted(&update.effects);
    let expected = AircraftConfiguration::from_preset(NEW, "15m-neo".into());
    assert_some_eq!(added.aircraft()[0].configurations.last(), &expected);
}

#[test]
fn invalid_configuration_is_not_added() {
    let copy = |configuration_id| AircraftConfigurationSource::Copy { configuration_id };
    let preset = |id: &str| AircraftConfigurationSource::Preset {
        preset_configuration_id: id.into(),
    };
    let unknown = AircraftId(Uuid::from_u128(9));
    let mut core = core_with(fleet());
    for (aircraft_id, name, source, error) in [
        (
            unknown,
            "New",
            copy(LS_8_15M),
            AddConfigurationError::UnknownAircraft,
        ),
        (
            LS_8,
            "New",
            copy(ASK_21_DEFAULT),
            AddConfigurationError::UnknownConfiguration,
        ),
        (
            LS_8,
            "New",
            preset("unknown"),
            AddConfigurationError::UnknownPreset,
        ),
        (
            LS_8,
            " ",
            copy(LS_8_15M),
            ConfigurationNameError::Missing.into(),
        ),
        (
            LS_8,
            "18 M",
            copy(LS_8_15M),
            ConfigurationNameError::Used.into(),
        ),
    ] {
        let update = core.apply(add_configuration(aircraft_id, name, source), at(0));
        assert_err_eq!(update.response, error);
        assert_eq!(update.effects, []);
    }
    assert_eq!(published_aircraft(&core), fleet().published());
}

#[test]
fn removal_keeps_the_active_and_the_last_configuration() {
    let mut core = core_with(fleet());
    let remove = |aircraft_id, configuration_id| RemoveAircraftConfiguration {
        aircraft_id,
        configuration_id,
    };
    for (aircraft_id, configuration_id, error) in [
        (LS_8, LS_8_15M, RemoveConfigurationError::Active),
        (ASK_21, ASK_21_DEFAULT, RemoveConfigurationError::Last),
        (ASK_21, LS_8_18M, RemoveConfigurationError::Unknown),
    ] {
        let update = core.apply(remove(aircraft_id, configuration_id), at(0));
        assert_err_eq!(update.response, error);
        assert_eq!(update.effects, []);
    }

    let update = core.apply(remove(LS_8, LS_8_18M), at(0));
    assert_ok!(update.response);
    let remaining = published_and_persisted(&update.effects);
    let [ls_8, ask_21] = remaining.aircraft() else {
        panic!("expected two aircraft");
    };
    let before = fleet();
    assert_eq!(
        ls_8.configurations,
        before.aircraft()[0].configurations[..1]
    );
    assert_eq!(ask_21, &before.aircraft()[1]);
    assert_eq!(published_aircraft(&core), remaining.published());
}

/// Returns an aircraft with one configuration without values.
fn aircraft_without_preset() -> Aircraft {
    Aircraft {
        type_name: Some("Ka 8".into()),
        preset_id: None,
        configurations: vec![AircraftConfiguration::without_preset(LS_8_18M)],
        ..aircraft(6, "ls-8", "15m")
    }
}

#[test]
fn aircraft_without_a_preset_stores_all_its_values() {
    let mut core = core_with(profiles("ls-8", "15m"));
    fly(&mut core);
    let add = AddAircraft {
        aircraft: aircraft_without_preset(),
        fly: Some(LS_8_18M),
    };
    let update = core.apply(add, at(1_000));
    assert_ok!(update.response);
    let added = published_and_persisted(&update.effects);
    let published = &added.published().aircraft[1];
    assert_some_eq!(&published.type_name, "Ka 8");
    assert_none!(&published.preset_id);
    assert_none!(published.preset_type_name);
    let configuration = &published.configurations[0];
    assert_none!(&configuration.preset_configuration_id);
    assert_none!(configuration.polar);
    assert_none!(configuration.wing_area);
    assert_none!(core.apply(GetGlideSnapshot, at(1_000)).response.polar);
    assert_none!(assert_some!(core.instruments().derived).netto);

    let json = assert_ok!(serde_json::to_value(&added));
    let restored = assert_ok!(serde_json::from_value::<AircraftProfiles>(json));
    assert_eq!(restored, added);

    let change = ChangeAircraft {
        aircraft_id: AircraftId(Uuid::from_u128(6)),
        ..change_polar(LS_8_18M, Some(own_polar()))
    };
    assert_ok!(core.apply(change, at(1_000)).response);
    assert_some!(core.apply(GetGlideSnapshot, at(1_000)).response.polar);
    assert_some!(assert_some!(core.instruments().derived).netto);
}

#[test]
fn aircraft_with_a_part_of_the_preset_ids_is_not_added() {
    let without_preset = aircraft_without_preset();
    let with_preset = aircraft(6, "ls-8", "15m");
    for aircraft in [
        Aircraft {
            preset_id: Some("ls-8".into()),
            ..without_preset
        },
        Aircraft {
            preset_id: None,
            ..with_preset
        },
    ] {
        let mut core = core_with(fleet());
        let update = core.apply(
            AddAircraft {
                aircraft,
                fly: None,
            },
            at(0),
        );
        assert_err_eq!(update.response, AddAircraftError::UnknownPreset);
    }
}
