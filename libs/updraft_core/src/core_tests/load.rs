use super::super::*;
use super::support::{at, fill};
use crate::{
    ChangeAircraft, ChangeLoad, ChangePilot, GetGlideSnapshot, PilotChange, SelectAircraft,
    StartNewFlight,
};
use claims::{assert_err, assert_ok, assert_some, assert_some_eq};
use serde_json::{Value, json};
use uuid::Uuid;

const PILOT: PilotId = PilotId(Uuid::from_u128(1));
const LS_8: Uuid = Uuid::from_u128(2);
const ASK_21: Uuid = Uuid::from_u128(3);
const S_12: Uuid = Uuid::from_u128(4);

/// Returns a core with three aircraft that have an empty mass: an LS 8 with one
/// seat, an ASK 21 with tandem seats, and an S12 with seats side by side.
fn core_with(active: Uuid) -> Core {
    let aircraft = |id: Uuid, preset: &str, configuration: &str, empty_mass: f64| {
        json!({
            "id": id,
            "registration": "D-1111",
            "presetId": preset,
            "configurations": [{
                "id": id,
                "presetConfigurationId": configuration,
                "emptyMass": empty_mass,
            }],
        })
    };
    let profiles = json!({
        "activeAircraftId": active,
        "activeConfigurationId": active,
        "aircraft": [
            aircraft(LS_8, "ls-8", "15m", 262.5),
            aircraft(ASK_21, "ask-21", "default", 370.),
            aircraft(S_12, "stemme-s12", "25m", 690.),
        ],
    });
    core_with_profiles(profiles)
}

fn core_with_profiles(profiles: Value) -> Core {
    Core::with_stored_state(
        SettingsSnapshot::default(),
        assert_ok!(serde_json::from_value(profiles)),
        Pilots::new_installation(PILOT),
        TrafficRecords::default(),
        AirspaceState::none_at_startup(),
    )
}

#[track_caller]
fn change(core: &mut Core, change: Value) {
    let change = assert_ok!(serde_json::from_value(change));
    let change = ChangeLoad {
        aircraft_id: core.aircraft.active_aircraft_id(),
        change,
    };
    assert_ok!(core.apply(change, at(0)).response);
}

fn select(core: &mut Core, id: Uuid) {
    let select = SelectAircraft {
        aircraft_id: AircraftId(id),
        configuration_id: AircraftConfigurationId(id),
    };
    assert_ok!(core.apply(select, at(0)).response);
}

fn load(core: &Core) -> Value {
    let load = core.topics().into_iter().find_map(|topic| match topic {
        Topic::Load(load) => Some(load),
        _ => None,
    });
    assert_ok!(serde_json::to_value(assert_some!(load)))
}

/// Returns the second person and the baggage.
fn second_person_and_baggage(core: &Core) -> (Value, f64) {
    let load = load(core);
    let baggage = assert_some!(load["baggage"].as_f64());
    (load["secondPerson"].clone(), baggage)
}

/// Returns the total mass that the polar uses, in kilograms.
fn flying_mass(core: &mut Core) -> f64 {
    let polar = core.apply(GetGlideSnapshot, at(0)).response.polar;
    assert_some!(polar).total_mass().as_kilograms()
}

#[test]
fn takeoff_mass_contains_each_part_on_board() {
    let mut core = core_with(ASK_21);
    change(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": true }),
    );
    change(&mut core, json!({ "type": "baggage", "baggage": 5.5 }));
    insta::assert_json_snapshot!(load(&core));

    let mut core = core_with(LS_8);
    core.apply(fill(195.5), at(0));
    insta::assert_json_snapshot!(load(&core)["takeoffMass"]);
}

#[test]
fn takeoff_mass_contains_equipment_and_trim_ballast() {
    let mut core = core_with(LS_8);
    let mut change = |change: Value| {
        let change = ChangeAircraft {
            aircraft_id: AircraftId(LS_8),
            change: assert_ok!(serde_json::from_value(change)),
        };
        assert_ok!(core.apply(change, at(0)).response);
    };
    change(json!({ "type": "equipmentOnBoard", "name": "Fin battery", "onBoard": true }));
    change(json!({ "type": "trimBallastPieces", "name": "Nose", "pieces": 2 }));
    insta::assert_json_snapshot!(load(&core)["takeoffMass"]);
    assert_eq!(flying_mass(&mut core), 355.2);

    // They are not values of the day.
    core.apply(StartNewFlight, at(0));
    assert_eq!(flying_mass(&mut core), 355.2);
}

#[test]
fn takeoff_mass_replaces_the_reference_mass_of_the_polar() {
    let mut core = core_with(LS_8);
    assert_eq!(flying_mass(&mut core), 347.5);

    core.apply(fill(195.5), at(0));
    change(&mut core, json!({ "type": "baggage", "baggage": 5. }));
    assert_eq!(flying_mass(&mut core), 548.);

    let mass = PilotChange::Mass {
        mass: assert_ok!(92.5_f64.try_into()),
    };
    let change = ChangePilot {
        pilot_id: PILOT,
        change: mass,
    };
    let effects = core.apply(change, at(0)).effects;
    assert_eq!(flying_mass(&mut core), 555.5);
    let performance = core.topics().into_iter().find_map(|topic| match topic {
        Topic::GlidePerformance(performance) => Some(performance),
        _ => None,
    });
    let performance = assert_some!(performance);
    assert_some_eq!(
        performance.wing_loading_kilograms_per_square_meter,
        555.5 / 10.5
    );
    assert!(effects.contains(&Effect::emit(Topic::GlidePerformance(performance))));
}

#[test]
fn preset_supplies_a_typical_empty_mass() {
    let mut core = core_with(LS_8);
    assert_eq!(
        load(&core)["takeoffMass"]["emptyMassFromPreset"],
        json!(false)
    );

    let empty_mass = crate::AircraftChange::EmptyMass {
        configuration_id: AircraftConfigurationId(LS_8),
        empty_mass: None,
    };
    let remove = ChangeAircraft {
        aircraft_id: AircraftId(LS_8),
        change: empty_mass,
    };
    assert_ok!(core.apply(remove, at(0)).response);
    assert_eq!(
        load(&core)["takeoffMass"]["emptyMassFromPreset"],
        json!(true)
    );
    assert_eq!(flying_mass(&mut core), 355.);

    // The pilot can confirm the typical mass with the same number.
    let confirm = ChangeAircraft {
        aircraft_id: AircraftId(LS_8),
        change: crate::AircraftChange::EmptyMass {
            configuration_id: AircraftConfigurationId(LS_8),
            empty_mass: Some(assert_ok!(270_f64.try_into())),
        },
    };
    assert_ok!(core.apply(confirm, at(0)).response);
    assert_eq!(
        load(&core)["takeoffMass"]["emptyMassFromPreset"],
        json!(false)
    );
    assert_eq!(flying_mass(&mut core), 355.);
}

#[test]
fn missing_empty_mass_leaves_the_reference_mass_of_the_polar() {
    let mut core = core_with(LS_8);
    // The preset of the LS 8 Jet has no empty mass.
    let profiles = json!({
        "activeAircraftId": LS_8,
        "activeConfigurationId": LS_8,
        "aircraft": [{
            "id": LS_8,
            "presetId": "ls-8-jet",
            "configurations": [{ "id": LS_8, "presetConfigurationId": "15m" }],
        }],
    });
    core.aircraft = assert_ok!(serde_json::from_value(profiles));
    change(&mut core, json!({ "type": "baggage", "baggage": 5. }));

    assert_eq!(load(&core)["takeoffMass"], json!(null));
    assert_eq!(flying_mass(&mut core), 346.5);
}

#[test]
fn second_person_starts_with_the_usual_mass_and_can_change() {
    let mut core = core_with(ASK_21);
    let usual = PilotChange::SecondPersonMass {
        second_person_mass: assert_ok!(70_f64.try_into()),
    };
    let usual = ChangePilot {
        pilot_id: PILOT,
        change: usual,
    };
    assert_ok!(core.apply(usual, at(0)).response);
    // Nobody is on board, so there is no mass to change.
    change(
        &mut core,
        json!({ "type": "secondPersonMass", "mass": 60. }),
    );
    assert_eq!(second_person_and_baggage(&core).0, json!(null));

    change(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": true }),
    );
    let person = json!({ "mass": 70., "inFront": false });
    assert_eq!(second_person_and_baggage(&core).0, person);
    change(
        &mut core,
        json!({ "type": "secondPersonMass", "mass": 60. }),
    );
    change(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": true }),
    );
    let person = json!({ "mass": 60., "inFront": false });
    assert_eq!(second_person_and_baggage(&core).0, person);

    change(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": false }),
    );
    assert_eq!(second_person_and_baggage(&core).0, json!(null));
}

#[test]
fn pilot_in_the_rear_seat_needs_a_second_person() {
    let mut core = core_with(ASK_21);
    change(&mut core, json!({ "type": "pilotSeat", "rear": true }));
    let person = json!({ "mass": 85., "inFront": true });
    assert_eq!(second_person_and_baggage(&core).0, person);

    change(
        &mut core,
        json!({ "type": "secondPersonMass", "mass": 60. }),
    );
    change(&mut core, json!({ "type": "pilotSeat", "rear": false }));
    let person = json!({ "mass": 60., "inFront": false });
    assert_eq!(second_person_and_baggage(&core).0, person);

    change(&mut core, json!({ "type": "pilotSeat", "rear": true }));
    change(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": false }),
    );
    assert_eq!(second_person_and_baggage(&core).0, json!(null));
}

#[test]
fn each_aircraft_keeps_its_load() {
    let mut core = core_with(ASK_21);
    change(&mut core, json!({ "type": "pilotSeat", "rear": true }));
    change(&mut core, json!({ "type": "baggage", "baggage": 5. }));
    let person = json!({ "mass": 85., "inFront": true });

    select(&mut core, LS_8);
    assert_eq!(second_person_and_baggage(&core), (json!(null), 0.));
    change(&mut core, json!({ "type": "baggage", "baggage": 3. }));

    select(&mut core, ASK_21);
    assert_eq!(second_person_and_baggage(&core), (person, 5.));
    assert_eq!(flying_mass(&mut core), 545.);
    select(&mut core, LS_8);
    assert_eq!(second_person_and_baggage(&core), (json!(null), 3.));
}

#[test]
fn changed_seats_keep_the_load_that_fits() {
    let mut core = core_with(ASK_21);
    change(&mut core, json!({ "type": "pilotSeat", "rear": true }));
    change(&mut core, json!({ "type": "baggage", "baggage": 5. }));

    // Seats side by side have no front seat.
    let person = json!({ "mass": 85., "inFront": false });
    for (seats, second_person) in [
        ("sideBySide", person),
        ("one", json!(null)),
        ("tandem", json!(null)),
    ] {
        let seats = json!({ "type": "seats", "seats": seats });
        change_aircraft(&mut core, ASK_21, seats);
        assert_eq!(second_person_and_baggage(&core), (second_person, 5.));
    }
}

#[test]
fn stored_load_that_does_not_fit_is_not_on_board() {
    let core = core_with(LS_8);
    let mut profiles = assert_ok!(serde_json::to_value(&core.aircraft));
    let person = json!({ "mass": 85., "inFront": true });
    profiles["aircraft"][0]["load"] = json!({ "secondPerson": person, "baggage": 5. });

    let mut core = core_with_profiles(profiles);
    assert_eq!(second_person_and_baggage(&core), (json!(null), 5.));
    assert_eq!(flying_mass(&mut core), 352.5);
}

#[test]
fn unknown_seats_count_as_one_seat() {
    let mut core = core_with(ASK_21);
    let profiles = json!({
        "activeAircraftId": LS_8,
        "activeConfigurationId": LS_8,
        "aircraft": [{
            "id": LS_8,
            "presetId": null,
            "configurations": [{ "id": LS_8, "presetConfigurationId": null }],
        }],
    });
    core.aircraft = assert_ok!(serde_json::from_value(profiles));
    change(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": true }),
    );
    assert_eq!(second_person_and_baggage(&core).0, json!(null));
}

#[test]
fn new_flight_keeps_the_load_and_the_pilot() {
    let mut core = core_with(ASK_21);
    change(&mut core, json!({ "type": "pilotSeat", "rear": true }));
    change(&mut core, json!({ "type": "baggage", "baggage": 5. }));
    let mass = PilotChange::Mass {
        mass: assert_ok!(92.5_f64.try_into()),
    };
    let change = ChangePilot {
        pilot_id: PILOT,
        change: mass,
    };
    assert_ok!(core.apply(change, at(0)).response);

    core.apply(StartNewFlight, at(0));
    let person = json!({ "mass": 85., "inFront": true });
    assert_eq!(second_person_and_baggage(&core), (person, 5.));
    assert_eq!(flying_mass(&mut core), 552.5);
}

#[test]
fn load_survives_a_restart() {
    let mut core = core_with(ASK_21);
    let load = json!({ "type": "pilotSeat", "rear": true });
    let load = ChangeLoad {
        aircraft_id: AircraftId(ASK_21),
        change: assert_ok!(serde_json::from_value(load)),
    };
    let persisted = |effects: Vec<Effect>| {
        effects.into_iter().find_map(|effect| match effect {
            Effect::PersistAircraft(aircraft) => Some(aircraft),
            _ => None,
        })
    };
    let aircraft = assert_some!(persisted(core.apply(load, at(0)).effects));
    assert_eq!(core.apply(load, at(0)).effects, []);

    let restarted = core_with_profiles(assert_ok!(serde_json::to_value(&aircraft)));
    assert_eq!(restarted.topics(), core.topics());
    assert_eq!(restarted.glide_polar, core.glide_polar);
}

#[test]
fn load_of_another_aircraft_does_not_change_the_active_one() {
    let mut core = core_with(ASK_21);
    let baggage = json!({ "type": "baggage", "baggage": 5. });
    let mut load = ChangeLoad {
        aircraft_id: AircraftId(S_12),
        change: assert_ok!(serde_json::from_value(baggage)),
    };
    assert_ok!(core.apply(load, at(0)).response);
    assert_eq!(second_person_and_baggage(&core), (json!(null), 0.));
    select(&mut core, S_12);
    assert_eq!(second_person_and_baggage(&core), (json!(null), 5.));

    load.aircraft_id = AircraftId(Uuid::from_u128(5));
    assert_err!(core.apply(load, at(0)).response);
}

/// Replaces all aircraft with one aircraft without a preset. It has an empty mass, this
/// engine, and this fuel capacity.
fn set_aircraft(core: &mut Core, engine: &Value, capacity: &Value) {
    let profiles = json!({
        "activeAircraftId": LS_8,
        "activeConfigurationId": LS_8,
        "aircraft": [{
            "id": LS_8,
            "presetId": null,
            "engine": engine,
            "fuel": { "capacityLiters": capacity },
            "configurations": [{
                "id": LS_8,
                "presetConfigurationId": null,
                "emptyMass": 300.,
            }],
        }],
    });
    core.aircraft = assert_ok!(serde_json::from_value(profiles));
}

fn change_aircraft(core: &mut Core, id: Uuid, change: Value) {
    let change = ChangeAircraft {
        aircraft_id: AircraftId(id),
        change: assert_ok!(serde_json::from_value(change)),
    };
    assert_ok!(core.apply(change, at(0)).response);
}

fn set_fuel(core: &mut Core, id: Uuid, liters: f64) {
    change_aircraft(core, id, json!({ "type": "fuelOnBoard", "liters": liters }));
}

/// Returns the fuel on board of this aircraft, in liters.
fn fuel(core: &Core, id: Uuid) -> f64 {
    let aircraft = assert_ok!(serde_json::to_value(core.aircraft.published()));
    let aircraft = assert_some!(aircraft["aircraft"].as_array()).clone();
    let aircraft = aircraft.iter().find(|aircraft| aircraft["id"] == json!(id));
    assert_some!(assert_some!(aircraft)["fuelOnBoardLiters"].as_f64())
}

#[test]
fn fuel_has_the_density_of_the_drive() {
    let mut core = core_with(LS_8);
    for (drive, kilograms) in [("petrol", 15.2), ("jet", 16.)] {
        for engine in ["sustainer", "selfLaunch"] {
            let engine = json!({ "type": engine, "drive": drive });
            set_aircraft(&mut core, &engine, &json!(40.));
            set_fuel(&mut core, LS_8, 20.);
            assert_eq!(fuel(&core, LS_8), 20.);
            let load = load(&core);
            let expected = json!({ "part": { "type": "fuel" }, "kilograms": kilograms });
            let items = assert_some!(load["takeoffMass"]["items"].as_array());
            assert_some_eq!(items.last(), &expected);
            assert_eq!(load["takeoffMass"]["totalKilograms"], 385. + kilograms);
        }
    }
}

#[test]
fn aircraft_without_a_fuel_capacity_has_no_fuel() {
    let mut core = core_with(LS_8);
    let petrol = json!({ "type": "sustainer", "drive": "petrol" });
    let electric = json!({ "type": "sustainer", "drive": "electric" });
    for (engine, capacity) in [
        (petrol, json!(null)),
        (electric, json!(40.)),
        (json!({ "type": "none" }), json!(40.)),
        (json!(null), json!(40.)),
    ] {
        set_aircraft(&mut core, &engine, &capacity);
        set_fuel(&mut core, LS_8, 20.);
        assert_eq!(fuel(&core, LS_8), 0.);
        assert_eq!(load(&core)["takeoffMass"]["totalKilograms"], 385.);
    }
}

#[test]
fn fuel_is_at_most_the_capacity() {
    let mut core = core_with(S_12);
    set_fuel(&mut core, S_12, 200.);
    approx::assert_relative_eq!(fuel(&core, S_12), 124.6);

    for (capacity, expected) in [(60., 60.), (80., 80.)] {
        let change = json!({ "type": "fuelCapacity", "capacityLiters": capacity });
        change_aircraft(&mut core, S_12, change);
        assert_eq!(fuel(&core, S_12), expected);
    }
}

#[test]
fn each_aircraft_keeps_its_fuel() {
    let mut core = core_with(S_12);
    set_fuel(&mut core, S_12, 60.);
    let mass = flying_mass(&mut core);

    select(&mut core, LS_8);
    assert_eq!(fuel(&core, LS_8), 0.);
    assert_eq!(flying_mass(&mut core), 347.5);

    select(&mut core, S_12);
    core.apply(StartNewFlight, at(0));
    assert_eq!(fuel(&core, S_12), 60.);
    assert_eq!(flying_mass(&mut core), mass);
}
