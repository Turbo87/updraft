use super::super::*;
use super::support::at;
use crate::ChangeAircraft;
use claims::{assert_none, assert_ok, assert_some};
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
        TrafficRecords::default(),
        AirspaceState::none_at_startup(),
    )
}

fn ls_8() -> Core {
    core_with(Some("ls-8"), Some("15m"))
}

/// Applies a change and returns the aircraft that the core stores. Returns `None` if
/// nothing changed.
#[track_caller]
fn change(core: &mut Core, change: Value) -> Option<Value> {
    let change = ChangeAircraft {
        aircraft_id: AircraftId(ID),
        change: assert_ok!(serde_json::from_value(change)),
    };
    let update = core.apply(change, at(0));
    assert_ok!(update.response);
    let aircraft = update.effects.into_iter().find_map(|effect| match effect {
        Effect::PersistAircraft(aircraft) => Some(aircraft),
        _ => None,
    })?;
    // The stored file gives the same aircraft after a restart.
    let json = assert_ok!(serde_json::to_value(&aircraft));
    let restored: AircraftProfiles = assert_ok!(serde_json::from_value(json.clone()));
    assert_eq!(restored, aircraft);
    Some(json["aircraft"][0].clone())
}

fn published(core: &Core) -> Value {
    let aircraft = core.aircraft.published().aircraft.remove(0);
    assert_ok!(serde_json::to_value(aircraft))
}

/// Returns each item of equipment as text, with a `*` if it is on board.
fn equipment(core: &Core) -> Vec<String> {
    let aircraft = published(core);
    let items = assert_some!(aircraft["equipment"].as_array());
    let text = |item: &Value| {
        let mark = if item["onBoard"] == true { "*" } else { "" };
        format!("{}{mark}", assert_some!(item["item"]["name"].as_str()))
    };
    items.iter().map(text).collect()
}

/// Returns the name and the pieces on board of each trim ballast.
fn pieces(core: &Core) -> Vec<String> {
    let aircraft = published(core);
    let ballasts = assert_some!(aircraft["trimBallast"].as_array());
    let text = |ballast: &Value| {
        let name = assert_some!(ballast["ballast"]["name"].as_str());
        format!("{name} {}/{}", ballast["pieces"], ballast["maxPieces"])
    };
    ballasts.iter().map(text).collect()
}

fn item(name: &str) -> Value {
    json!({ "name": name, "mass": 2.5, "armMeters": null })
}

fn set_equipment(items: Value) -> Value {
    json!({ "type": "equipment", "equipment": items })
}

fn set_on_board(name: &str, on_board: bool) -> Value {
    json!({ "type": "equipmentOnBoard", "name": name, "onBoard": on_board })
}

fn ballast(name: &str, max_mass: f64, piece_mass: f64) -> Value {
    json!({ "name": name, "maxMass": max_mass, "pieceMass": piece_mass, "armMeters": -1.7 })
}

fn set_ballast(ballasts: Value) -> Value {
    json!({ "type": "trimBallast", "trimBallast": ballasts })
}

fn set_pieces(name: &str, pieces: u32) -> Value {
    json!({ "type": "trimBallastPieces", "name": name, "pieces": pieces })
}

#[test]
fn preset_supplies_equipment_and_trim_ballast() {
    let aircraft = published(&core_with(Some("discus-2c-fes"), Some("18m")));
    assert_eq!(
        aircraft["equipment"][0]["item"],
        aircraft["presetEquipment"][0]
    );
    insta::assert_json_snapshot!(json!([aircraft["equipment"], aircraft["trimBallast"]]));
}

#[test]
fn only_the_propulsion_equipment_is_on_board_at_first() {
    let core = core_with(Some("js3-res"), Some("18m"));
    let expected = ["RES battery 1*", "RES battery 2*", "Oxygen bottle"];
    assert_eq!(equipment(&core), expected);

    let expected = ["Front battery", "Baggage battery", "Fin battery"];
    assert_eq!(equipment(&ls_8()), expected);
    assert_eq!(pieces(&ls_8()), ["Nose 0/3"]);
}

#[test]
fn equipment_on_board_does_not_replace_the_equipment_from_the_preset() {
    let mut core = ls_8();
    let stored = assert_some!(change(&mut core, set_on_board("fin battery", true)));
    let expected = ["Front battery", "Baggage battery", "Fin battery*"];
    assert_eq!(equipment(&core), expected);
    assert_eq!(stored["equipment"], json!(null));

    assert_none!(change(&mut core, set_on_board("Fin battery", true)));
    assert_none!(change(&mut core, set_on_board("Barograph", true)));
    change(&mut core, set_on_board("Fin battery", false));
    let expected = ["Front battery", "Baggage battery", "Fin battery"];
    assert_eq!(equipment(&core), expected);
}

#[test]
fn own_equipment_replaces_all_equipment_from_the_preset() {
    let mut core = ls_8();
    let preset = published(&core)["presetEquipment"].clone();
    for restore in [json!(null), preset.clone()] {
        let own = json!([item("Front battery")]);
        let stored = assert_some!(change(&mut core, set_equipment(own.clone())));
        assert_eq!(stored["equipment"], own);
        assert_eq!(equipment(&core), ["Front battery"]);
        assert_eq!(published(&core)["presetEquipment"], preset);

        let stored = assert_some!(change(&mut core, set_equipment(restore)));
        assert_eq!(stored["equipment"], json!(null));
        let expected = ["Front battery", "Baggage battery", "Fin battery"];
        assert_eq!(equipment(&core), expected);
    }
}

#[test]
fn changed_equipment_stays_on_board_and_a_new_item_is_on_board() {
    let mut core = core_with(None, None);
    assert_eq!(equipment(&core), Vec::<String>::new());

    change(&mut core, set_equipment(json!([item("A")])));
    change(&mut core, set_equipment(json!([item("A"), item("B")])));
    change(&mut core, set_on_board("B", false));
    assert_eq!(equipment(&core), ["A*", "B"]);

    let heavy = json!({ "name": "B", "mass": 5., "armMeters": 4.4 });
    change(&mut core, set_equipment(json!([item("A"), heavy])));
    assert_eq!(equipment(&core), ["A*", "B"]);

    change(
        &mut core,
        set_equipment(json!([item("Oxygen"), item("Fin")])),
    );
    assert_eq!(equipment(&core), ["Oxygen*", "Fin"]);

    change(&mut core, set_equipment(json!([item("Fin")])));
    assert_eq!(equipment(&core), ["Fin"]);

    let stored = assert_some!(change(&mut core, set_equipment(json!([]))));
    assert_eq!(stored["equipment"], json!(null));
}

#[test]
fn trim_ballast_has_full_pieces_up_to_the_maximum() {
    let mut core = ls_8();
    let stored = assert_some!(change(&mut core, set_pieces("nose", 2)));
    assert_eq!(stored["trimBallast"], json!(null));
    assert_eq!(pieces(&core), ["Nose 2/3"]);
    change(&mut core, set_pieces("Nose", 4));
    assert_eq!(pieces(&core), ["Nose 3/3"]);
    assert_none!(change(&mut core, set_pieces("Fin", 1)));

    for (max_mass, piece_mass, max_pieces) in [(11.1, 3.7, 3), (6.6, 2.2, 3), (10., 2.6, 3)] {
        let own = json!([ballast("Nose", max_mass, piece_mass)]);
        change(&mut core, set_ballast(own));
        assert_eq!(pieces(&core), [format!("Nose 3/{max_pieces}")]);
    }
}

#[test]
fn own_trim_ballast_keeps_the_pieces_that_fit() {
    let mut core = core_with(Some("ask-21"), Some("default"));
    change(&mut core, set_pieces("Nose", 5));
    let two = json!([ballast("Nose", 12., 1.), ballast("Fin", 12., 1.)]);
    change(&mut core, set_ballast(two));
    assert_eq!(pieces(&core), ["Nose 5/12", "Fin 0/12"]);

    change(&mut core, set_pieces("Fin", 7));
    let renamed = json!([ballast("Nose", 12., 1.), ballast("Tail", 6., 1.)]);
    change(&mut core, set_ballast(renamed));
    assert_eq!(pieces(&core), ["Nose 5/12", "Tail 6/6"]);

    // The pieces that did not fit do not come back.
    let larger = json!([ballast("Nose", 12., 1.), ballast("Tail", 12., 1.)]);
    change(&mut core, set_ballast(larger));
    assert_eq!(pieces(&core), ["Nose 5/12", "Tail 6/12"]);

    let stored = assert_some!(change(&mut core, set_ballast(json!(null))));
    assert_eq!(stored["trimBallast"], json!(null));
    assert_eq!(pieces(&core), ["Nose 5/12"]);
}
