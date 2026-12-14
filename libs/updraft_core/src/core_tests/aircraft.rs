use super::super::*;
use super::support::{at, fly};
use crate::{
    AddAircraftError, Aircraft, AircraftChange, Ballast, Bugs, ChangeAircraft, ChangeAircraftError,
    GetGlideSnapshot, RadioId, RemoveAircraftError, StartNewFlight, UnknownAircraft,
};
use claims::{assert_err_eq, assert_none, assert_ok, assert_some, assert_some_eq};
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
    Core::with_stored_state(SettingsSnapshot::default(), aircraft, airspace)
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
fn changed_aircraft_keeps_bugs_and_ballast() {
    let mut core = core_with(profiles("ls-8", "15m"));
    fly(&mut core);

    let bugs = assert_ok!(Bugs::try_from(10.0));
    let clean = core.instruments();
    let effects = core.apply(SetBugs { bugs }, at(1_000)).effects;
    assert_ne!(core.instruments(), clean);
    let instruments = Effect::emit(core.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);

    let ballast = assert_ok!(Ballast::try_from(100.5));
    let dry = core.instruments();
    let effects = core.apply(SetBallast { ballast }, at(1_000)).effects;
    assert_ne!(core.instruments(), dry);
    let instruments = Effect::emit(core.instruments().as_topic());
    assert_some_eq!(effects.last(), &instruments);

    core.apply(add_and_fly("ls-8", "18m"), at(1_000));
    let mut expected = core_with(profiles("ls-8", "18m"));
    fly(&mut expected);
    expected.apply(SetBugs { bugs }, at(1_000));
    expected.apply(SetBallast { ballast }, at(1_000));
    assert_eq!(core.instruments(), expected.instruments());
}

#[test]
fn new_flight_removes_bugs_and_ballast_from_netto() {
    let mut core = core_with(profiles("ls-8", "15m"));
    let bugs = assert_ok!(Bugs::try_from(10.0));
    core.apply(SetBugs { bugs }, at(0));
    let ballast = assert_ok!(Ballast::try_from(100.5));
    core.apply(SetBallast { ballast }, at(0));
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
        preset_id: "unknown".into(),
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

    let [first, second] = ["DD0021", "3E0021"].map(|id| assert_ok!(RadioId::try_from(id)));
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
    let radio_id = assert_ok!(RadioId::try_from("DD0021"));
    change_ask_21(&mut core, AircraftChange::AddRadioId { radio_id });

    let unknown = assert_ok!(RadioId::try_from("3E0021"));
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
