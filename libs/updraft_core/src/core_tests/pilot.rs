use super::super::*;
use super::support::at;
use crate::{ChangePilot, PilotChange, PilotId, Pilots, UnknownPilot};
use claims::{assert_err_eq, assert_ok, assert_some};
use serde_json::json;
use uuid::Uuid;

const PILOT: PilotId = PilotId(Uuid::from_u128(1));

fn core() -> Core {
    Core::with_stored_state(
        SettingsSnapshot::default(),
        AircraftProfiles::example(
            AircraftId(Uuid::from_u128(2)),
            AircraftConfigurationId(Uuid::from_u128(3)),
        ),
        Pilots::new_installation(PILOT),
        TrafficRecords::default(),
        AirspaceState::none_at_startup(),
    )
}

fn change(change: serde_json::Value) -> ChangePilot {
    ChangePilot {
        pilot_id: PILOT,
        change: assert_ok!(serde_json::from_value(change)),
    }
}

/// Returns the pilots that the effects publish and store.
#[track_caller]
fn published_and_persisted(effects: &[Effect]) -> Pilots {
    let persisted = effects.iter().find_map(|effect| match effect {
        Effect::PersistPilots(pilots) => Some(pilots.clone()),
        _ => None,
    });
    let persisted = assert_some!(persisted);
    assert!(effects.contains(&Effect::emit(Topic::Pilots(persisted.clone()))));
    persisted
}

#[test]
fn stored_pilots_are_published() {
    let topic = Topic::Pilots(Pilots::new_installation(PILOT));
    assert!(core().topics().contains(&topic));
}

#[test]
fn changes_replace_single_values_of_the_pilot() {
    let mut core = core();
    let mut apply = |value| {
        let update = core.apply(change(value), at(0));
        assert_ok!(update.response);
        let pilots = published_and_persisted(&update.effects);
        assert_ok!(serde_json::to_value(pilots))["pilots"][0].clone()
    };

    let id = PILOT;
    assert_eq!(
        apply(json!({ "type": "name", "name": "Otto" })),
        json!({ "id": id, "name": "Otto", "mass": 85.0, "secondPersonMass": 85.0 })
    );
    assert_eq!(
        apply(json!({ "type": "mass", "mass": 92.5 })),
        json!({ "id": id, "name": "Otto", "mass": 92.5, "secondPersonMass": 85.0 })
    );
    assert_eq!(
        apply(json!({ "type": "secondPersonMass", "secondPersonMass": 70.0 })),
        json!({ "id": id, "name": "Otto", "mass": 92.5, "secondPersonMass": 70.0 })
    );
    assert_eq!(
        apply(json!({ "type": "name", "name": null })),
        json!({ "id": id, "name": null, "mass": 92.5, "secondPersonMass": 70.0 })
    );
}

#[test]
fn equal_value_changes_nothing() {
    let update = core().apply(change(json!({ "type": "mass", "mass": 85.0 })), at(0));
    assert_ok!(update.response);
    assert_eq!(update.effects, []);
}

#[test]
fn unknown_pilot_cannot_change() {
    let change = ChangePilot {
        pilot_id: PilotId(Uuid::nil()),
        change: PilotChange::Name { name: None },
    };
    let update = core().apply(change, at(0));
    assert_err_eq!(update.response, UnknownPilot);
    assert_eq!(update.effects, []);
}
