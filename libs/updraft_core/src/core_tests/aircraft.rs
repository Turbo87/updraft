use super::super::*;
use super::support::at;
use crate::{Ballast, Bugs, ConnectionSpec, GetGlideSnapshot};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
use uuid::Uuid;

fn profiles(preset_id: &str, configuration_id: &str) -> AircraftProfiles {
    assert_ok!(AircraftProfiles::from_preset(
        AircraftId(Uuid::from_u128(1)),
        AircraftConfigurationId(Uuid::from_u128(2)),
        preset_id.into(),
        configuration_id.into(),
    ))
}

/// Returns profiles with an ID that no preset has.
fn unknown_profiles() -> AircraftProfiles {
    let json = assert_ok!(serde_json::to_string(&profiles("ls-8", "15m")));
    assert_ok!(serde_json::from_str(&json.replace("ls-8", "unknown")))
}

fn core_with(aircraft: AircraftProfiles) -> Core {
    let airspace = AirspaceState::none_at_startup();
    Core::with_stored_state(SettingsSnapshot::default(), aircraft, airspace)
}

/// Adds a device that supplies airspeed, vario, and pressure altitude for 1 s.
fn fly(core: &mut Core) {
    let input = b"$LXWP0,Y,108,1000,1,1,1,1,1,1,239,174,10\r\n$PGRMZ,1000,m,2\r\n";
    let connection = ConnectionSpec::tcp("127.0.0.1", 4353);
    let device = core
        .apply(AddExternalDevice::new(connection), at(0))
        .response;
    core.apply(Bytes::new(device, input), at(0));
    core.apply(Bytes::new(device, input), at(1_000));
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
fn replacing_the_aircraft_publishes_and_persists_it() {
    let mut core = Core::new(SettingsSnapshot::default());
    let aircraft = profiles("ls-8", "18m");

    let effects = core.apply(ReplaceAircraft(aircraft.clone()), at(0)).effects;

    let topic = Topic::Aircraft(aircraft.published());
    let expected = vec![
        Effect::emit(topic),
        Effect::PersistAircraft(aircraft.clone()),
    ];
    assert_eq!(effects, expected);
    assert_eq!(published_aircraft(&core), aircraft.published());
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

    let replace = ReplaceAircraft(profiles("ls-8", "18m"));
    let effects = changed.apply(replace, at(1_000)).effects;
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

    core.apply(ReplaceAircraft(profiles("ls-8", "18m")), at(1_000));
    let mut expected = core_with(profiles("ls-8", "18m"));
    fly(&mut expected);
    expected.apply(SetBugs { bugs }, at(1_000));
    expected.apply(SetBallast { ballast }, at(1_000));
    assert_eq!(core.instruments(), expected.instruments());
}

#[test]
fn aircraft_with_an_unknown_preset_has_no_values_from_a_polar() {
    let mut loaded = core_with(unknown_profiles());
    let mut changed = core_with(profiles("ls-8", "15m"));
    fly(&mut loaded);
    fly(&mut changed);
    changed.apply(ReplaceAircraft(unknown_profiles()), at(1_000));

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
