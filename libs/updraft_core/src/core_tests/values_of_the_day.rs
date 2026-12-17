use super::super::*;
use super::support::*;
use crate::{RestoreValuesOfTheDay, StartNewFlight, ValuesOfTheDay};
use claims::{assert_none, assert_some};

/// 2026-01-01T12:00:00Z
const UTC: i64 = 1_767_268_800_000;
const SECONDS: i64 = 1_000;
const HOURS: i64 = 60 * 60 * SECONDS;

/// Applies a tick at `utc` and returns the values that the core persists.
fn tick(core: &mut Core, utc: i64) -> Option<ValuesOfTheDay> {
    let utc = UtcInstant::from_unix_milliseconds(utc);
    persisted(core.apply(UtcTick::new(utc), at(0)).effects)
}

fn persisted(effects: Vec<Effect>) -> Option<ValuesOfTheDay> {
    effects.into_iter().find_map(|effect| match effect {
        Effect::PersistValuesOfTheDay(values) => Some(values),
        _ => None,
    })
}

/// Returns the values that a core persists when it last runs at `UTC`.
fn stored() -> ValuesOfTheDay {
    let mut core = Core::new(SettingsSnapshot::default());
    set_values_of_the_day(&mut core);
    assert_some!(tick(&mut core, UTC))
}

fn restart_at(utc: i64) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let restore = RestoreValuesOfTheDay {
        values: stored(),
        utc: UtcInstant::from_unix_milliseconds(utc),
    };
    core.apply(restore, at(0));
    core
}

#[test]
fn restart_within_3_hours_keeps_the_values() {
    let mut expected = Core::new(SettingsSnapshot::default());
    set_values_of_the_day(&mut expected);
    fly(&mut expected);

    let mut core = restart_at(UTC + 3 * HOURS - 1);
    fly(&mut core);

    assert_eq!(values_of_the_day(&core), values_of_the_day(&expected));
    assert_eq!(core.instruments(), expected.instruments());
}

#[test]
fn restart_3_hours_after_the_last_run_resets_the_values() {
    let core = restart_at(UTC + 3 * HOURS);
    let defaults = values_of_the_day(&Core::new(SettingsSnapshot::default()));
    assert_eq!(values_of_the_day(&core), defaults);
}

#[test]
fn restart_with_a_clock_that_moved_back_keeps_the_values() {
    let core = restart_at(UTC - 24 * HOURS);
    let mut expected = Core::new(SettingsSnapshot::default());
    set_values_of_the_day(&mut expected);
    assert_eq!(values_of_the_day(&core), values_of_the_day(&expected));
}

#[test]
fn restart_reduces_the_water_to_the_tanks_of_the_aircraft() {
    let stored = claims::assert_ok!(serde_json::from_value(serde_json::json!({
        "lastRan": UTC,
        "glidePerformance": {
            "macCready": 0.0,
            "bugs": 0.0,
            "water": { "wing": 5_000.0, "unknown": 10.0 },
        },
        "qnh": 1013.0,
    })));
    let mut core = Core::new(SettingsSnapshot::default());
    let restore = RestoreValuesOfTheDay {
        values: stored,
        utc: UtcInstant::from_unix_milliseconds(UTC),
    };
    core.apply(restore, at(0));
    let values = assert_some!(tick(&mut core, UTC));
    insta::assert_json_snapshot!(values.glide_performance.water, @r#"
    {
      "wing": 190.0
    }
    "#);
}

#[test]
fn restart_persists_the_new_time_at_the_first_tick() {
    let mut core = restart_at(UTC + HOURS);
    let utc = UTC + HOURS;
    let expected = ValuesOfTheDay {
        last_ran: UtcInstant::from_unix_milliseconds(utc),
        ..stored()
    };
    assert_eq!(tick(&mut core, utc), Some(expected));
}

#[test]
fn time_of_the_last_run_is_persisted_once_per_minute() {
    let mut core = Core::new(SettingsSnapshot::default());
    assert_some!(tick(&mut core, UTC));
    assert_none!(tick(&mut core, UTC + 60 * SECONDS - 1));

    let values = assert_some!(tick(&mut core, UTC + 60 * SECONDS));
    assert_eq!(values.last_ran.unix_milliseconds(), UTC + 60 * SECONDS);
    assert_none!(tick(&mut core, UTC + 61 * SECONDS));

    // The system clock moves back.
    assert_some!(tick(&mut core, UTC - HOURS));
}

#[test]
fn each_changed_value_is_persisted_immediately() {
    let mut core = Core::new(SettingsSnapshot::default());
    assert_some!(tick(&mut core, UTC));

    let mac_cready = stored().glide_performance.mac_cready;
    let effects = core.apply(SetMacCready { mac_cready }, at(0)).effects;
    let values = assert_some!(persisted(effects));
    assert_eq!(values.glide_performance.mac_cready, mac_cready);
    let repeated = core.apply(SetMacCready { mac_cready }, at(0)).effects;
    assert_none!(persisted(repeated));

    let qnh = stored().qnh;
    let values = assert_some!(persisted(core.apply(SetQnh { qnh }, at(0)).effects));
    assert_eq!(values.qnh, qnh);

    let values = assert_some!(persisted(core.apply(StartNewFlight, at(0)).effects));
    assert_eq!(values.glide_performance, GlidePerformance::default());
    assert_eq!(values.qnh, Qnh::default());
}

#[test]
fn stored_values_round_trip_as_json() {
    let json = claims::assert_ok!(serde_json::to_string_pretty(&stored()));
    insta::assert_snapshot!(json, @r#"
    {
      "lastRan": 1767268800000,
      "glidePerformance": {
        "macCready": 1.5,
        "bugs": 10.0,
        "water": {
          "tail": 2.8273657289002556,
          "wing": 97.67263427109974
        }
      },
      "qnh": 1008.0,
      "load": {
        "secondPerson": null,
        "baggage": 0.0,
        "fuelLiters": 0.0
      }
    }
    "#);
    claims::assert_ok_eq!(serde_json::from_str::<ValuesOfTheDay>(&json), stored());
}
