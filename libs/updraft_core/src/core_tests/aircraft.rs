use super::super::*;
use super::support::at;
use claims::{assert_ok, assert_some};
use uuid::Uuid;

fn profiles(preset_id: &str, configuration_id: &str) -> AircraftProfiles {
    assert_ok!(AircraftProfiles::from_preset(
        AircraftId(Uuid::from_u128(1)),
        AircraftConfigurationId(Uuid::from_u128(2)),
        preset_id.into(),
        configuration_id.into(),
    ))
}

fn published_aircraft(core: &Core) -> AircraftProfiles {
    let aircraft = core.topics().into_iter().find_map(|topic| match topic {
        Topic::Aircraft(aircraft) => Some(aircraft),
        _ => None,
    });
    assert_some!(aircraft)
}

#[test]
fn stored_aircraft_is_published() {
    let stored = profiles("ls-8", "18m");
    let airspace = AirspaceState::none_at_startup();
    let core = Core::with_stored_state(SettingsSnapshot::default(), stored.clone(), airspace);
    assert_eq!(published_aircraft(&core), stored);
}

#[test]
fn replacing_the_aircraft_publishes_and_persists_it() {
    let mut core = Core::new(SettingsSnapshot::default());
    let aircraft = profiles("ls-8", "18m");

    let effects = core.apply(ReplaceAircraft(aircraft.clone()), at(0)).effects;

    let topic = Topic::Aircraft(aircraft.clone());
    let expected = vec![
        Effect::emit(topic),
        Effect::PersistAircraft(aircraft.clone()),
    ];
    assert_eq!(effects, expected);
    assert_eq!(published_aircraft(&core), aircraft);
}
