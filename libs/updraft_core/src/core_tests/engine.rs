use super::super::*;
use super::support::{at, trail_engine_runs};
use crate::{
    AircraftChange, ChangeAircraft, Drive, Engine, GetScoredFlight, RestoreRecording, Sample,
    StoredSample,
};
use claims::{assert_err, assert_ok, assert_some};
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

/// Applies a change and returns the engine and the fuel that the core stores.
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
    let aircraft = &json["aircraft"][0];
    json!([aircraft["engine"], aircraft["fuel"]])
}

fn published(core: &Core, field: &str) -> Value {
    let aircraft = core.aircraft.published().aircraft.remove(0);
    assert_ok!(serde_json::to_value(aircraft))[field].clone()
}

fn fuel(capacity: Value, consumption: Value, arm: Value) -> Value {
    json!({
        "capacityLiters": capacity,
        "consumptionLitersPerHour": consumption,
        "armMeters": arm,
    })
}

#[test]
fn preset_supplies_the_engine_and_the_fuel() {
    let core = core_with(Some("dg-400"), Some("15m"));
    let engine = json!({ "type": "selfLaunch", "drive": "petrol" });
    let values = fuel(json!(20.), json!(20.), json!(0.23));
    assert_eq!(published(&core, "engine"), engine);
    assert_eq!(published(&core, "presetEngine"), engine);
    assert_eq!(published(&core, "fuel"), values);
    assert_eq!(published(&core, "presetFuel"), values);

    let core = core_with(Some("ls-8"), Some("15m"));
    assert_eq!(published(&core, "engine"), json!({ "type": "none" }));

    let core = core_with(None, None);
    let values = fuel(json!(null), json!(null), json!(null));
    assert_eq!(published(&core, "engine"), json!(null));
    assert_eq!(published(&core, "fuel"), values);
}

#[test]
fn own_engine_replaces_the_engine_from_the_preset() {
    let mut core = core_with(Some("dg-400"), Some("15m"));
    let preset = published(&core, "presetEngine");
    let no_fuel = fuel(json!(null), json!(null), json!(null));
    for restore in [json!(null), preset.clone()] {
        let own = json!({ "type": "sustainer", "drive": "jet" });
        let stored = change(&mut core, json!({ "type": "engine", "engine": own }));
        assert_eq!(stored, json!([own, no_fuel]));
        assert_eq!(published(&core, "engine"), own);
        assert_eq!(published(&core, "presetEngine"), preset);

        let stored = change(&mut core, json!({ "type": "engine", "engine": restore }));
        assert_eq!(stored, json!([null, no_fuel]));
        assert_eq!(published(&core, "engine"), preset);
    }
}

#[test]
fn own_fuel_value_replaces_only_the_same_value_from_the_preset() {
    let mut core = core_with(Some("dg-400"), Some("15m"));
    change(
        &mut core,
        json!({ "type": "fuelCapacity", "capacityLiters": 30. }),
    );
    change(
        &mut core,
        json!({ "type": "fuelConsumption", "consumptionLitersPerHour": 25. }),
    );
    change(
        &mut core,
        json!({ "type": "fuelConsumption", "consumptionLitersPerHour": 20. }),
    );
    let stored = change(&mut core, json!({ "type": "fuelArm", "armMeters": -0.5 }));
    assert_eq!(
        stored,
        json!([null, fuel(json!(30.), json!(null), json!(-0.5))])
    );
    let values = fuel(json!(30.), json!(20.), json!(-0.5));
    assert_eq!(published(&core, "fuel"), values);

    change(
        &mut core,
        json!({ "type": "fuelCapacity", "capacityLiters": null }),
    );
    change(&mut core, json!({ "type": "fuelArm", "armMeters": 0.23 }));
    assert_eq!(published(&core, "fuel"), published(&core, "presetFuel"));
}

#[test]
fn fuel_volumes_must_be_above_zero() {
    for change in [
        json!({ "type": "fuelCapacity", "capacityLiters": 0. }),
        json!({ "type": "fuelConsumption", "consumptionLitersPerHour": -1. }),
    ] {
        let error = assert_err!(serde_json::from_value::<crate::AircraftChange>(change));
        assert_eq!(
            error.to_string(),
            "The volume must be finite and above zero"
        );
    }
}

#[test]
fn engine_runs_change_the_score_and_the_trail_only_with_an_engine() {
    let samples = (0..60).map(|second| StoredSample {
        sample: Sample {
            utc: UtcInstant::from_unix_milliseconds(second * 1_000),
            position: updraft_geo::LatLon::from_degrees(50. + second as f64 * 0.0003, 6.),
            altitude_msl: None,
            vario: None,
            vertical_speed: None,
            netto: None,
            relative_vario: None,
            estimated_netto: None,
            estimated_relative_vario: None,
            engine_noise_level: Some(900),
            wind: None,
        },
        terrain_elevation_meters: None,
    });
    let utc = UtcInstant::from_unix_milliseconds(59_000);
    let restore = RestoreRecording {
        samples: samples.collect(),
        stored_utc: Some(utc),
        utc,
        removed_engine_runs: Default::default(),
    };
    let mut core = core_with(None, None);
    core.apply(restore, at(0));
    let mut run_count = |engine| {
        let before = trail_engine_runs(&core);
        let change = ChangeAircraft {
            aircraft_id: AircraftId(ID),
            change: AircraftChange::Engine { engine },
        };
        let effects = core.apply(change, at(0)).effects;
        let runs = trail_engine_runs(&core);
        let is_emitted = effects.contains(&Effect::emit(Topic::TrailEngineRuns(runs.clone())));
        assert_eq!(is_emitted, runs != before);
        let flight = core.apply(GetScoredFlight, at(0)).response;
        assert_eq!(runs.len(), flight.engine_runs.len());
        runs.len()
    };
    assert_eq!(run_count(Some(Engine::None)), 0);
    assert_eq!(run_count(None), 1);
    let drive = Drive::Petrol;
    assert_eq!(run_count(Some(Engine::Sustainer { drive })), 1);
}
