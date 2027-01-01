use super::super::*;
use super::support::{at, emissions, fix, fly, instruments};
use crate::{
    AircraftChange, ChangeAircraft, GetGlideSnapshot, PublishedWaterDump, RestoreValuesOfTheDay,
    SelectAircraft, SetTankWater, SetWaterDump, StartNewFlight, WaterTanks,
};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
use serde_json::json;
use std::assert_matches;
use uuid::Uuid;

const START: SetWaterDump = SetWaterDump { running: true };
const STOP: SetWaterDump = SetWaterDump { running: false };

const FIRST: u128 = 1;
const LONG_WINGS: u128 = 2;
const SECOND: u128 = 3;

/// Returns a core with two aircraft. The tanks of the first one need 100 s and
/// 20 s. Its second configuration needs 200 s for a larger wing tank. The second
/// aircraft has the same tanks as the first one.
fn core() -> Core {
    let tanks = json!([
        { "name": "Wing", "capacityLiters": 100.0, "dump": { "timeSeconds": 100 } },
        { "name": "Tail", "capacityLiters": 10.0, "dump": { "timeSeconds": 20 } },
        { "name": "Trim", "capacityLiters": 5.0, "dump": null },
        { "name": "Aft", "capacityLiters": 5.0, "dump": { "timeSeconds": null } },
    ]);
    let long_wings = json!([
        { "name": "Wing", "capacityLiters": 200.0, "dump": { "timeSeconds": 100 } },
    ]);
    let configuration = |id, name, tanks| {
        json!({
            "id": Uuid::from_u128(id),
            "presetConfigurationId": null,
            "name": name,
            "waterTanks": tanks,
        })
    };
    let aircraft = |id, registration, configurations: serde_json::Value| {
        json!({
            "id": Uuid::from_u128(id),
            "registration": registration,
            "presetId": null,
            "configurations": configurations,
        })
    };
    let first = json!([
        configuration(FIRST, "15 m", tanks.clone()),
        configuration(LONG_WINGS, "18 m", long_wings),
    ]);
    let second = json!([configuration(SECOND, "15 m", tanks)]);
    let profiles = assert_ok!(serde_json::from_value(json!({
        "activeAircraftId": Uuid::from_u128(FIRST),
        "activeConfigurationId": Uuid::from_u128(FIRST),
        "aircraft": [aircraft(FIRST, "D-1111", first), aircraft(SECOND, "D-2222", second)],
    })));
    Core::with_stored_state(
        SettingsSnapshot::default(),
        profiles,
        Pilots::new_installation(PilotId(Uuid::nil())),
        TrafficRecords::default(),
        AirspaceState::none_at_startup(),
    )
}

/// Returns a core with a dump that started at 0 ms with full tanks.
fn dumping() -> Core {
    let mut core = core();
    for (tank, liters) in [("Wing", 100.), ("Tail", 10.), ("Trim", 5.), ("Aft", 5.)] {
        core.apply(set_tank(tank, liters), at(0));
    }
    core.apply(START, at(0));
    core
}

fn set_tank(tank: &str, liters: f64) -> SetTankWater {
    SetTankWater {
        tank: tank.into(),
        amount: assert_ok!(liters.try_into()),
    }
}

fn select(aircraft: u128, configuration: u128) -> SelectAircraft {
    SelectAircraft {
        aircraft_id: AircraftId(Uuid::from_u128(aircraft)),
        configuration_id: AircraftConfigurationId(Uuid::from_u128(configuration)),
    }
}

fn change_tanks(water_tanks: serde_json::Value) -> ChangeAircraft {
    let water_tanks: WaterTanks = assert_ok!(serde_json::from_value(water_tanks));
    ChangeAircraft {
        aircraft_id: AircraftId(Uuid::from_u128(FIRST)),
        change: AircraftChange::WaterTanks {
            configuration_id: AircraftConfigurationId(Uuid::from_u128(FIRST)),
            water_tanks: Some(water_tanks),
        },
    }
}

/// Returns the liters in each tank.
fn water(core: &Core) -> Vec<f64> {
    let performance =
        core.glide_performance
            .published(&core.aircraft, None, false, MacCreadySource::Manual);
    performance.water.iter().map(|tank| tank.liters).collect()
}

fn dump(core: &Core) -> Option<PublishedWaterDump> {
    let performance = core.topics().into_iter().find_map(|topic| match topic {
        Topic::GlidePerformance(performance) => Some(performance),
        _ => None,
    });
    assert_some!(performance).dump
}

fn running(remaining_seconds: f64) -> PublishedWaterDump {
    PublishedWaterDump {
        running: true,
        remaining_seconds,
    }
}

fn stopped(remaining_seconds: f64) -> PublishedWaterDump {
    PublishedWaterDump {
        running: false,
        remaining_seconds,
    }
}

#[test]
fn dump_reduces_each_tank_with_a_dump_time_at_its_own_rate() {
    let mut core = dumping();
    assert_some_eq!(dump(&core), running(100.));

    core.apply(Tick, at(10_000));
    assert_eq!(water(&core), [90., 5., 5., 5.]);
    assert_some_eq!(dump(&core), running(90.));

    core.apply(Tick, at(30_000));
    assert_eq!(water(&core), [70., 0., 5., 5.]);
    assert_some_eq!(dump(&core), running(70.));
}

#[test]
fn dump_publishes_the_water_once_per_second() {
    let mut core = dumping();
    for (milliseconds, published) in [(900, false), (1_050, true), (1_950, false), (2_000, true)] {
        let effects = core.apply(Tick, at(milliseconds)).effects;
        let topic = effects
            .iter()
            .any(|effect| matches!(effect, Effect::Emit(Topic::GlidePerformance(_))));
        assert_eq!(topic, published, "at {milliseconds} ms");
    }
    assert_eq!(water(&core), [98., 9., 5., 5.]);
}

#[test]
fn dump_reduces_the_mass_of_the_polar() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(set_tank("Wing", 190.), at(0));
    core.apply(START, at(0));
    core.apply(Tick, at(90_000));
    let polar = assert_some!(core.apply(GetGlideSnapshot, at(90_000)).response.polar);
    // The empty aircraft, the pilot, and the water
    assert_eq!(polar.total_mass().as_kilograms(), 270. + 85. + 95.);
}

#[test]
fn dump_ends_when_the_last_tank_with_a_dump_time_is_empty() {
    let mut core = dumping();
    core.apply(Tick, at(100_000));
    assert_eq!(water(&core), [0., 0., 5., 5.]);
    assert_some_eq!(dump(&core), stopped(0.));

    // Water that the pilot adds later stays.
    core.apply(set_tank("Wing", 50.), at(100_000));
    core.apply(Tick, at(110_000));
    assert_eq!(water(&core), [50., 0., 5., 5.]);
}

#[test]
fn stopped_dump_keeps_the_remaining_water() {
    let mut core = dumping();
    core.apply(Tick, at(10_000));
    core.apply(STOP, at(10_000));
    assert_some_eq!(dump(&core), stopped(90.));
    core.apply(Tick, at(20_000));
    assert_eq!(water(&core), [90., 5., 5., 5.]);

    core.apply(START, at(60_000));
    core.apply(Tick, at(65_000));
    assert_eq!(water(&core), [85., 2.5, 5., 5.]);
}

#[test]
fn second_start_does_not_interrupt_the_dump() {
    let mut core = dumping();
    core.apply(START, at(900));
    core.apply(Tick, at(1_000));
    assert_eq!(water(&core), [99., 9.5, 5., 5.]);
}

#[test]
fn dump_does_not_start_without_water_or_without_a_dump_time() {
    let mut empty = core();
    empty.apply(set_tank("Trim", 5.), at(0));
    empty.apply(START, at(0));
    assert_some_eq!(dump(&empty), stopped(0.));

    let tanks =
        json!([{ "name": "Wing", "capacityLiters": 100.0, "dump": { "timeSeconds": null } }]);
    let mut unknown = core();
    assert_ok!(unknown.apply(change_tanks(tanks), at(0)).response);
    unknown.apply(set_tank("Wing", 100.), at(0));
    unknown.apply(START, at(0));
    assert_none!(dump(&unknown));
    unknown.apply(Tick, at(10_000));
    assert_eq!(water(&unknown), [100.]);
}

#[test]
fn dump_continues_from_water_that_the_pilot_corrects() {
    let mut core = dumping();
    core.apply(Tick, at(10_000));
    core.apply(set_tank("Wing", 50.), at(10_000));
    assert_some_eq!(dump(&core), running(50.));
    core.apply(Tick, at(15_000));
    assert_eq!(water(&core), [45., 2.5, 5., 5.]);

    core.apply(set_tank("Wing", 0.), at(15_000));
    core.apply(set_tank("Tail", 0.), at(15_000));
    assert_some_eq!(dump(&core), stopped(0.));
}

#[test]
fn dump_continues_with_the_tanks_of_another_configuration() {
    let mut core = dumping();
    core.apply(Tick, at(10_000));
    assert_ok!(core.apply(select(FIRST, LONG_WINGS), at(10_000)).response);
    assert_some_eq!(dump(&core), running(45.));
    core.apply(Tick, at(20_000));
    assert_eq!(water(&core), [70.]);
}

#[test]
fn dump_ends_when_no_changed_tank_has_a_dump_time() {
    let mut core = dumping();
    let tanks = json!([{ "name": "Wing", "capacityLiters": 100.0, "dump": null }]);
    assert_ok!(core.apply(change_tanks(tanks), at(0)).response);
    assert_none!(dump(&core));
    let tanks =
        json!([{ "name": "Wing", "capacityLiters": 100.0, "dump": { "timeSeconds": 100 } }]);
    assert_ok!(core.apply(change_tanks(tanks), at(0)).response);
    assert_some_eq!(dump(&core), stopped(100.));
}

#[test]
fn change_of_the_aircraft_ends_the_dump() {
    let mut core = dumping();
    assert_ok!(core.apply(select(SECOND, SECOND), at(0)).response);
    assert_some_eq!(dump(&core), stopped(100.));
    core.apply(Tick, at(10_000));
    assert_eq!(water(&core), [100., 10., 5., 5.]);
}

#[test]
fn new_flight_ends_the_dump() {
    let mut core = dumping();
    core.apply(StartNewFlight, at(0));
    core.apply(set_tank("Wing", 100.), at(0));
    assert_some_eq!(dump(&core), stopped(100.));
}

#[test]
fn restart_keeps_the_water_and_ends_the_dump() {
    let utc = UtcInstant::from_unix_milliseconds(1_767_268_800_000);
    let mut before = dumping();
    let effects = before.apply(UtcTick::new(utc), at(10_000)).effects;
    let values = assert_some!(effects.into_iter().find_map(|effect| match effect {
        Effect::PersistValuesOfTheDay(values) => Some(values),
        _ => None,
    }));

    let mut core = core();
    core.apply(RestoreValuesOfTheDay { values, utc }, at(0));
    core.apply(Tick, at(10_000));
    assert_eq!(water(&core), [90., 5., 5., 5.]);
    assert_some_eq!(dump(&core), stopped(90.));
}

#[test]
fn tick_publishes_the_instruments_with_the_polar_after_the_dump() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(set_tank("Wing", 190.), at(0));
    core.apply(START, at(0));
    fly(&mut core);
    core.apply(InternalGps::new(fix(50.8, 6.2)), at(1_000));

    // The first UTC gives the solar position, and the dump reduces the mass of the polar.
    let utc = UtcInstant::from_unix_milliseconds(1_767_268_800_000);
    let effects = emissions(core.apply(UtcTick::new(utc), at(1_000)).effects);

    assert_matches!(
        effects.as_slice(),
        [
            Effect::Emit(Topic::Load(_)),
            Effect::Emit(Topic::GlidePerformance(_)),
            Effect::Emit(Topic::Instruments(_)),
        ]
    );
    assert_some_eq!(effects.last(), &Effect::emit(instruments(&core).as_topic()));
}
