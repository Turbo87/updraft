use super::super::*;
use super::support::{at, fill};
use crate::{ChangeAircraft, ChangeLoad};
use claims::{assert_gt, assert_ok, assert_some};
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
    let range = json!({ "forwardMeters": forward, "cautionMeters": null, "aftMeters": aft });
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

/// Returns a core with an aircraft that has tandem seats and an arm for each part.
///
/// The empty aircraft has 300 kg at 0.6 m, the pilot 100 kg at -1 m, and the second person
/// 50 kg at 0 m. The limits become narrower from 400 to 600 kg.
fn balanced_core(water_tanks: Value) -> Core {
    let range =
        |forward: f64| json!({ "forwardMeters": forward, "cautionMeters": null, "aftMeters": 0.4 });
    let profiles = json!({
        "activeAircraftId": ID,
        "activeConfigurationId": ID,
        "aircraft": [{
            "id": ID,
            "registration": "D-1111",
            "presetId": null,
            "seats": "tandem",
            "seatArms": arms(json!(-1.), json!(0.)),
            "baggageArmMeters": 0.5,
            "configurations": [{
                "id": ID,
                "presetConfigurationId": null,
                "emptyMass": 300.,
                "emptyArmMeters": 0.6,
                "maxTakeoffMass": 700.,
                "waterTanks": water_tanks,
                "centerOfGravityLimits": { "type": "byMass", "limits": [
                    { "mass": 400., "range": range(0.1) },
                    { "mass": 600., "range": range(0.3) },
                ] },
            }],
        }],
    });
    let pilots = json!({
        "activePilotId": ID,
        "pilots": [{ "id": ID, "name": null, "mass": 100., "secondPersonMass": 50. }],
    });
    Core::with_stored_state(
        SettingsSnapshot::default(),
        assert_ok!(serde_json::from_value(profiles)),
        assert_ok!(serde_json::from_value(pilots)),
        TrafficRecords::default(),
        AirspaceState::none_at_startup(),
    )
}

fn tank(name: &str, capacity: f64, dump: Value, arm: f64) -> Value {
    json!({ "name": name, "capacityLiters": capacity, "dump": dump, "armMeters": arm })
}

fn center_of_gravity(core: &Core) -> Value {
    let load = core.topics().into_iter().find_map(|topic| match topic {
        Topic::Load(load) => Some(load),
        _ => None,
    });
    let takeoff_mass = assert_some!(assert_some!(load).takeoff_mass);
    assert_ok!(serde_json::to_value(takeoff_mass.center_of_gravity))
}

#[track_caller]
fn load(core: &mut Core, change: Value) {
    let change = assert_ok!(serde_json::from_value(change));
    let change = ChangeLoad {
        aircraft_id: core.aircraft.active_aircraft_id(),
        change,
    };
    assert_ok!(core.apply(change, at(0)).response);
}

/// Returns the mass and the arm of a point, rounded to 0.1 kg and 0.1 mm.
fn point(point: &Value) -> (f64, f64) {
    let round = |value: &Value, scale: f64| (assert_some!(value.as_f64()) * scale).round() / scale;
    (
        round(&point["kilograms"], 10.),
        round(&point["armMeters"], 1e4),
    )
}

#[test]
fn missing_values_have_names() {
    let mut core = core_with(Some("ls-8"), Some("15m"));
    let missing =
        |arms: Value, limits: bool| json!({ "type": "missing", "arms": arms, "limits": limits });
    let empty_aircraft = json!({ "type": "emptyAircraft" });
    assert_eq!(
        center_of_gravity(&core),
        missing(json!([empty_aircraft]), false)
    );

    // The arm of a part that is not on board is not missing.
    let item = json!({ "name": "Camera", "mass": 1., "armMeters": null });
    change(
        &mut core,
        json!({ "type": "equipment", "equipment": [item] }),
    );
    let camera = json!({ "type": "equipment", "name": "Camera" });
    let expected = missing(json!([empty_aircraft, camera]), false);
    assert_eq!(center_of_gravity(&core), expected);
    change(
        &mut core,
        json!({ "type": "equipmentOnBoard", "name": "Camera", "onBoard": false }),
    );
    assert_eq!(
        center_of_gravity(&core),
        missing(json!([empty_aircraft]), false)
    );

    let mut core = core_with(None, None);
    change(
        &mut core,
        json!({ "type": "emptyMass", "configurationId": ID, "emptyMass": 250. }),
    );
    let pilot = json!({ "type": "pilot" });
    let expected = missing(json!([empty_aircraft, pilot]), true);
    assert_eq!(center_of_gravity(&core), expected);
}

#[test]
fn limits_between_two_masses_are_interpolated() {
    let mut core = balanced_core(json!([]));
    load(&mut core, json!({ "type": "baggage", "baggage": 50. }));
    insta::assert_json_snapshot!(center_of_gravity(&core));
}

#[test]
fn each_person_uses_the_arm_of_the_seat() {
    let mut core = balanced_core(json!([]));
    assert_eq!(point(&center_of_gravity(&core)["current"]), (400., 0.2));

    load(
        &mut core,
        json!({ "type": "secondPersonOnBoard", "onBoard": true }),
    );
    assert_eq!(point(&center_of_gravity(&core)["current"]), (450., 0.1778));
    load(&mut core, json!({ "type": "pilotSeat", "rear": true }));
    assert_eq!(point(&center_of_gravity(&core)["current"]), (450., 0.2889));

    change(&mut core, json!({ "type": "seats", "seats": "sideBySide" }));
    assert_eq!(point(&center_of_gravity(&core)["current"]), (450., 0.0667));
}

#[test]
fn status_names_the_violated_limit() {
    let mut core = balanced_core(json!([]));
    let mut status = |empty_arm: f64, limits: Value, baggage: f64| {
        let empty_arm =
            json!({ "type": "emptyArm", "configurationId": ID, "armMeters": empty_arm });
        for change in [empty_arm, set_limits(limits)] {
            let change = ChangeAircraft {
                aircraft_id: AircraftId(ID),
                change: assert_ok!(serde_json::from_value(change)),
            };
            assert_ok!(core.apply(change, at(0)).response);
        }
        load(&mut core, json!({ "type": "baggage", "baggage": baggage }));
        center_of_gravity(&core)["current"]["status"].clone()
    };
    let range = json!({ "forwardMeters": 0.2, "cautionMeters": null, "aftMeters": 0.4 });
    let by_mass = json!({ "type": "byMass", "limits": [
        { "mass": 420., "range": range },
        { "mass": 500., "range": range },
    ] });
    let all_masses = all_masses(0.2, 0.4);
    assert_eq!(status(0.7, all_masses.clone(), 0.), json!("within"));
    assert_eq!(status(0.5, all_masses.clone(), 0.), json!("tooFarForward"));
    assert_eq!(status(0.9, all_masses.clone(), 0.), json!("tooFarAft"));
    // The lowest mass does not limit the mass of the aircraft, but the highest mass does.
    assert_eq!(status(0.71, by_mass.clone(), 0.), json!("within"));
    assert_eq!(status(0.71, by_mass, 101.), json!("massTooHigh"));
    // Limits for all masses end at the maximum takeoff mass.
    assert_eq!(status(0.72, all_masses.clone(), 300.), json!("within"));
    assert_eq!(status(0.72, all_masses, 301.), json!("massTooHigh"));
}

#[test]
fn caution_zone_starts_between_the_limits() {
    let mut core = balanced_core(json!([]));
    let mut result = |cautions: [Value; 2], baggage: f64| {
        let range = |caution: &Value| json!({ "forwardMeters": 0.1, "cautionMeters": caution, "aftMeters": 0.4 });
        let limits = json!({ "type": "byMass", "limits": [
            { "mass": 400., "range": range(&cautions[0]) },
            { "mass": 600., "range": range(&cautions[1]) },
        ] });
        change(&mut core, set_limits(limits));
        load(&mut core, json!({ "type": "baggage", "baggage": baggage }));
        let result = center_of_gravity(&core);
        let caution = &result["current"]["range"]["cautionMeters"];
        let caution = caution.as_f64().map(|meters| (meters * 1e4).round() / 1e4);
        (caution, result["current"]["status"].clone())
    };
    // The arm is 0.2 m without baggage, and 0.26 m with 100 kg of baggage.
    let cases = [
        ([json!(0.2), json!(0.3)], 0., (Some(0.2), "caution")),
        ([json!(0.21), json!(0.3)], 0., (Some(0.21), "within")),
        ([json!(0.2), json!(0.3)], 100., (Some(0.25), "caution")),
        // Without a zone at one mass, the zone gets smaller up to this mass.
        ([json!(0.2), json!(null)], 100., (Some(0.3), "within")),
        ([json!(null), json!(null)], 100., (None, "within")),
    ];
    for (cautions, baggage, (caution, status)) in cases {
        let expected = (caution, json!(status));
        assert_eq!(result(cautions.clone(), baggage), expected, "{cautions:?}");
    }
}

#[test]
fn dump_follows_the_dump_rate_of_each_tank() {
    let timed = |seconds: u32| json!({ "timeSeconds": seconds });
    let mut core = balanced_core(json!([
        tank("Wing", 100., timed(100), 0.1),
        tank("Tail", 10., timed(20), 4.),
        tank("Trim", 5., json!(null), 4.),
    ]));
    assert_eq!(center_of_gravity(&core)["dump"], json!(null));

    core.apply(fill(115.), at(0));
    let result = center_of_gravity(&core);
    assert_eq!(point(&result["current"]), (515., 0.2913));
    let dump = &result["dump"];
    // The water in the trim tank stays on board.
    assert_eq!(point(&dump["end"]), (405., 0.2469));
    let path = assert_some!(dump["path"].as_array());
    let path: Vec<_> = path.iter().map(point).collect();
    assert_eq!(path.first(), Some(&point(&result["current"])));
    assert_eq!(path.last(), Some(&(405., 0.2469)));
    // The tail tank is empty after 20 s, before the wing tank.
    assert!(path.contains(&(485., 0.2227)), "{path:?}");
    assert!(path.is_sorted_by(|before, after| before.0 > after.0));
    assert_eq!(dump["pathStatus"], json!(null));

    // Only a part of the path is outside these limits.

    let range = json!({ "forwardMeters": 0.23, "cautionMeters": null, "aftMeters": 0.4 });
    let limits = json!({ "type": "allMasses", "range": range });
    change(&mut core, set_limits(limits));
    let result = center_of_gravity(&core);
    assert_eq!(result["current"]["status"], json!("within"));
    assert_eq!(result["dump"]["end"]["status"], json!("within"));
    assert_eq!(result["dump"]["pathStatus"], json!("tooFarForward"));
}

#[test]
fn path_status_is_worse_than_the_status_at_both_ends() {
    let tail = tank("Tail", 10., json!({ "timeSeconds": 200 }), 4.);
    let wing = tank("Wing", 100., json!({ "timeSeconds": 10 }), 0.1);
    let mut core = balanced_core(json!([wing, tail]));
    core.apply(fill(110.), at(0));
    // The wing tank is empty first. The arm is 0.255 m at first, then up to 0.288 m, and
    // 0.2 m at the end.
    let mut statuses = |caution: Value, aft: f64| {
        let range = json!({ "forwardMeters": 0.1, "cautionMeters": caution, "aftMeters": aft });
        change(
            &mut core,
            set_limits(json!({ "type": "allMasses", "range": range })),
        );
        let result = center_of_gravity(&core);
        let dump = &result["dump"];
        let path = dump["path"].as_array().into_iter().flatten().map(point);
        let max = path.map(|(_, arm)| arm).fold(0., f64::max);
        let status = [
            &result["current"]["status"],
            &dump["pathStatus"],
            &dump["end"]["status"],
        ];
        (max, json!(status))
    };
    let (max, status) = statuses(json!(0.28), 0.4);
    assert_gt!(max, 0.28);
    assert_eq!(status, json!(["within", "caution", "within"]));
    assert_eq!(
        statuses(json!(0.25), 0.4).1,
        json!(["caution", null, "within"])
    );
    assert_eq!(
        statuses(json!(0.25), max - 1e-3).1,
        json!(["caution", "tooFarAft", "within"])
    );
    assert_eq!(
        statuses(json!(null), 0.25).1,
        json!(["tooFarAft", null, "within"])
    );
}

#[test]
fn dump_without_a_dump_time_has_only_an_end() {
    let mut core = balanced_core(json!([
        tank("Wing", 100., json!({ "timeSeconds": null }), 0.1),
        tank("Tail", 10., json!({ "timeSeconds": 20 }), 4.),
    ]));
    core.apply(fill(110.), at(0));
    let dump = &center_of_gravity(&core)["dump"];
    assert_eq!(dump["path"], json!([]));
    assert_eq!(point(&dump["end"]), (400., 0.2));
}
