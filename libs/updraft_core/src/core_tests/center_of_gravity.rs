use super::super::*;
use super::support::at;
use crate::ChangeAircraft;
use claims::{assert_ok, assert_some};
use serde_json::{Value, json};
use uuid::Uuid;

const ID: Uuid = Uuid::from_u128(1);

/// Returns a core with one aircraft.
fn core_with(preset: Option<&str>, configuration: Option<&str>) -> Core {
    let profiles = json!({
        "activeAircraftId": ID,
        "activeConfigurationId": ID,
        "aircraft": [{
            "id": ID,
            "registration": "D-1111",
            "presetId": preset,
            "configurations": [{ "id": ID, "presetConfigurationId": configuration }],
        }],
    });
    Core::with_stored_state(
        SettingsSnapshot::default(),
        assert_ok!(serde_json::from_value(profiles)),
        Pilots::new_installation(PilotId(ID)),
        AirspaceState::none_at_startup(),
    )
}

/// Applies a change and returns the aircraft that the core stores.
#[track_caller]
fn change(core: &mut Core, change: Value) -> Value {
    let change = ChangeAircraft {
        aircraft_id: AircraftId(ID),
        change: assert_ok!(serde_json::from_value(change)),
    };
    let update = core.apply(change, at(0));
    assert_ok!(update.response);
    let aircraft = update.effects.into_iter().find_map(|effect| match effect {
        Effect::PersistAircraft(aircraft) => Some(aircraft),
        _ => None,
    });
    // The stored file gives the same aircraft after a restart.
    let json = assert_ok!(serde_json::to_value(assert_some!(aircraft)));
    let restored: AircraftProfiles = assert_ok!(serde_json::from_value(json.clone()));
    assert_eq!(restored, core.aircraft);
    json["aircraft"][0].clone()
}

fn published(core: &Core, field: &str) -> Value {
    let aircraft = core.aircraft.published().aircraft.remove(0);
    let aircraft = assert_ok!(serde_json::to_value(aircraft));
    assert_some!(aircraft.pointer(field), "{field}").clone()
}

fn arms(front: Value, rear: Value) -> Value {
    json!({ "frontMeters": front, "rearMeters": rear })
}

fn all_masses(forward: f64, aft: f64) -> Value {
    let range = json!({ "forwardMeters": forward, "aftMeters": aft });
    json!({ "type": "allMasses", "range": range })
}

fn set_seat_arm(seat: &str, arm: Value) -> Value {
    json!({ "type": "seatArm", "seat": seat, "armMeters": arm })
}

fn set_limits(limits: Value) -> Value {
    json!({ "type": "centerOfGravityLimits", "configurationId": ID, "limits": limits })
}

#[test]
fn preset_supplies_the_limits_and_the_arms() {
    let core = core_with(Some("js3"), Some("18m"));
    insta::assert_json_snapshot!(json!({
        "limits": published(&core, "/configurations/0/centerOfGravityLimits"),
        "emptyArm": published(&core, "/configurations/0/emptyArmMeters"),
        "seatArms": published(&core, "/seatArms"),
        "baggageArm": published(&core, "/baggageArmMeters"),
        "waterTanks": published(&core, "/configurations/0/waterTanks"),
    }));

    let core = core_with(None, None);
    let limits = published(&core, "/configurations/0/centerOfGravityLimits");
    assert_eq!(limits, json!(null));
    assert_eq!(
        published(&core, "/seatArms"),
        arms(json!(null), json!(null))
    );
}

#[test]
fn own_arms_replace_single_arms_from_the_preset() {
    let mut core = core_with(Some("ask-21"), Some("default"));
    let preset = published(&core, "/presetSeatArms");
    let rear = preset["rearMeters"].clone();
    assert_eq!(published(&core, "/seatArms"), preset);

    let stored = change(&mut core, set_seat_arm("front", json!(-1.5)));
    assert_eq!(stored["seatArms"], arms(json!(-1.5), json!(null)));
    assert_eq!(published(&core, "/seatArms"), arms(json!(-1.5), rear));
    let stored = change(
        &mut core,
        set_seat_arm("front", preset["frontMeters"].clone()),
    );
    assert_eq!(stored["seatArms"], arms(json!(null), json!(null)));

    let stored = change(
        &mut core,
        json!({ "type": "baggageArm", "armMeters": 0.75 }),
    );
    assert_eq!(stored["baggageArmMeters"], json!(0.75));
    assert_eq!(published(&core, "/baggageArmMeters"), json!(0.75));
    change(
        &mut core,
        json!({ "type": "baggageArm", "armMeters": null }),
    );
    let preset = published(&core, "/presetBaggageArmMeters");
    assert_eq!(published(&core, "/baggageArmMeters"), preset);

    let stored = change(
        &mut core,
        json!({ "type": "emptyArm", "configurationId": ID, "armMeters": 0.61 }),
    );
    assert_eq!(stored["configurations"][0]["emptyArmMeters"], json!(0.61));
    assert_eq!(
        published(&core, "/configurations/0/emptyArmMeters"),
        json!(0.61)
    );
}

#[test]
fn seat_arms_of_the_preset_belong_to_its_seats() {
    let mut core = core_with(Some("ask-21"), Some("default"));
    change(&mut core, json!({ "type": "seats", "seats": "sideBySide" }));
    let unknown = arms(json!(null), json!(null));
    assert_eq!(published(&core, "/seatArms"), unknown);
    assert_eq!(published(&core, "/presetSeatArms"), unknown);
}

#[test]
fn own_limits_replace_all_limits_from_the_preset() {
    let mut core = core_with(Some("js3"), Some("18m"));
    let preset = published(&core, "/configurations/0/presetCenterOfGravityLimits");
    for restore in [json!(null), preset.clone()] {
        let own = all_masses(0.28, 0.39);
        let stored = change(&mut core, set_limits(own.clone()));
        assert_eq!(stored["configurations"][0]["centerOfGravityLimits"], own);
        let limits = published(&core, "/configurations/0/centerOfGravityLimits");
        assert_eq!(limits, own);

        let stored = change(&mut core, set_limits(restore));
        let stored = &stored["configurations"][0]["centerOfGravityLimits"];
        assert_eq!(*stored, json!(null));
        let limits = published(&core, "/configurations/0/centerOfGravityLimits");
        assert_eq!(limits, preset);
    }
}
