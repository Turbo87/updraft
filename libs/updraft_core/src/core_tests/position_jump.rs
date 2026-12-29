use super::super::*;
use super::support::*;
use crate::connection::ConnectionSpec;
use crate::{
    DeleteExternalDevice, EditExternalDevice, FlightBoundaryQuestion, RestoreRecording, Sample,
    SetExternalDeviceEnabled, StoredSample, Velocity,
};
use claims::{assert_none, assert_some, assert_some_eq};
use updraft_geo::LatLon;
use updraft_units::Speed;

/// 2026-01-01T12:00:00Z
const UTC: i64 = 1_767_268_800_000;

fn core_with_wind() -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    restore_wind(&mut core);
    core
}

/// Restores a recording with a wind at 2026-01-01T12:00:00Z.
fn restore_wind(core: &mut Core) {
    let sample = Sample {
        utc: UtcInstant::from_unix_milliseconds(UTC),
        position: LatLon::from_degrees(50.0, 6.0),
        altitude_msl: None,
        vario: None,
        vertical_speed: None,
        netto: None,
        relative_vario: None,
        estimated_netto: None,
        estimated_relative_vario: None,
        engine_noise_level: None,
        wind: Some(Velocity {
            east: Speed::from_meters_per_second(-3.0),
            north: Speed::from_meters_per_second(4.0),
        }),
    };
    let input = RestoreRecording {
        samples: vec![StoredSample {
            sample,
            terrain_elevation_meters: None,
        }],
        stored_utc: Some(sample.utc),
        utc: sample.utc,
        removed_engine_runs: Default::default(),
    };
    core.apply(input, at(0));
}

/// Applies one internal fix per second after the restored sample.
fn fly(core: &mut Core, seconds: std::ops::Range<u64>, latitude_degrees: f64) {
    for second in seconds {
        let utc = UtcInstant::from_unix_milliseconds(UTC + second as i64 * 1_000);
        let fix = InternalGps::new(Fix {
            fix_time: Some(utc),
            ..fix(latitude_degrees, 6.0)
        });
        core.apply(fix, at(second * 1_000));
    }
}

fn wind(core: &Core) -> Option<crate::topic::DerivedWindInstruments> {
    instruments(core).derived.and_then(|derived| derived.wind)
}

fn wind_state(core: &Core) -> &'static str {
    match wind(core) {
        Some(wind) if wind.stale => "stale",
        Some(_) => "current",
        None => "unavailable",
    }
}

#[test]
fn only_a_confirmed_position_jump_resets_the_fusion() {
    let mut core = core_with_wind();
    let track = [50.0, 50.0, 51.0, 50.0, 50.0, 51.0, 51.0, 51.0, 51.0];
    let log = track
        .into_iter()
        .zip(1..)
        .map(|(latitude, second)| {
            fly(&mut core, second..second + 1, latitude);
            format!("{second}: {latitude} {}", wind_state(&core))
        })
        .collect::<Vec<_>>();

    insta::assert_snapshot!(log.join("\n"));
}

fn position_jump(from_latitude_degrees: f64, to_latitude_degrees: f64) -> FlightBoundaryQuestion {
    let from = LatLon::from_degrees(from_latitude_degrees, 6.0);
    let to = LatLon::from_degrees(to_latitude_degrees, 6.0);
    FlightBoundaryQuestion::PositionJump {
        meters: from.distance(to).as_meters(),
    }
}

#[test]
fn confirmed_position_jump_asks_the_pilot() {
    let mut core = core_with_wind();
    fly(&mut core, 1..3, 50.0);
    fly(&mut core, 3..6, 51.0);
    assert_none!(question(&core));

    fly(&mut core, 6..7, 51.0);

    assert_some_eq!(question(&core), position_jump(50.0, 51.0));
}

#[test]
fn second_position_jump_keeps_the_open_question() {
    let mut core = core_with_wind();
    fly(&mut core, 1..3, 50.0);
    fly(&mut core, 3..7, 51.0);
    fly(&mut core, 7..11, 52.0);

    assert_some_eq!(question(&core), position_jump(50.0, 51.0));
    assert_none!(wind(&core));
}

#[test]
fn position_jump_check_starts_at_the_restored_sample() {
    let mut core = core_with_wind();

    fly(&mut core, 1..5, 51.0);

    assert_some_eq!(question(&core), position_jump(50.0, 51.0));
}

#[test]
fn position_change_without_an_advancing_fix_utc_keeps_the_wind() {
    let mut core = core_with_wind();
    fly(&mut core, 1..3, 50.0);
    for second in 3..7 {
        let fix = InternalGps::new(Fix {
            fix_time: Some(UtcInstant::from_unix_milliseconds(UTC + 2_000)),
            ..fix(51.0, 6.0)
        });
        core.apply(fix, at(second * 1_000));
    }

    assert!(!assert_some!(wind(&core)).stale);
}

/// Applies one RMC fix per second at the restored position.
fn fly_device(core: &mut Core, device_id: ExternalDeviceId, seconds: std::ops::Range<u64>) {
    for second in seconds {
        let sentence =
            format!("$GPRMC,1200{second:02}.00,A,5000.00,N,00600.00,E,58.3,90.0,010126,,,A\r\n");
        core.apply(Bytes::new(device_id, sentence), at(second * 1_000));
    }
}

fn wind_after_gps_source_change<I: Input>(change: impl FnOnce(ExternalDeviceId) -> I) {
    let (mut core, device_id) = core_with_external_device();
    restore_wind(&mut core);
    fly_device(&mut core, device_id, 1..3);
    core.apply(change(device_id), at(3_000));
    fly(&mut core, 3..5, 50.0);

    assert!(!assert_some!(wind(&core)).stale);
}

#[test]
fn internal_gps_takeover_keeps_the_wind() {
    let (mut core, device_id) = core_with_external_device();
    restore_wind(&mut core);
    fly_device(&mut core, device_id, 1..3);
    fly(&mut core, 3..7, 50.0);

    assert!(!assert_some!(wind(&core)).stale);
}

#[test]
fn disabling_the_selected_gps_device_without_a_fallback_keeps_the_wind() {
    wind_after_gps_source_change(SetExternalDeviceEnabled::disabled);
}

#[test]
fn editing_the_selected_gps_device_keeps_the_wind() {
    wind_after_gps_source_change(|device_id| {
        EditExternalDevice::new(device_id, ConnectionSpec::tcp("127.0.0.1", 4354))
    });
}

#[test]
fn deleting_the_selected_gps_device_keeps_the_wind() {
    wind_after_gps_source_change(DeleteExternalDevice::new);
}

#[test]
fn airspeed_source_change_keeps_the_wind() {
    let (mut core, first_device, second_device) = core_with_two_external_devices();
    restore_wind(&mut core);
    // This TAS agrees with the restored wind and the ground velocity of `fly()`.
    let true_airspeed = b"$LXWP0,Y,119.7\r\n";
    for second in 1..3 {
        core.apply(Bytes::new(first_device, true_airspeed), at(second * 1_000));
        fly(&mut core, second..second + 1, 50.0);
    }
    assert!(!assert_some!(wind(&core)).stale);

    for second in 3..8 {
        core.apply(Bytes::new(second_device, true_airspeed), at(second * 1_000));
        fly(&mut core, second..second + 1, 50.0);
    }

    assert!(!assert_some!(wind(&core)).stale);
}

#[test]
fn ticks_do_not_confirm_one_bad_fix_without_a_fix_time() {
    let (mut core, device_id) = core_with_external_device();
    restore_wind(&mut core);
    for (second, latitude) in [(1, "5000.00"), (2, "5000.00"), (3, "5100.00")] {
        let sentence = format!("$GPGGA,,{latitude},N,00600.00,E,1,08,0.9,200.0,M,0.0,M,,\r\n");
        core.apply(Bytes::new(device_id, sentence), at(second * 1_000));
        for tick in 1..10 {
            let millis = second * 1_000 + tick * 100;
            let utc = UtcInstant::from_unix_milliseconds(UTC + millis as i64);
            core.apply(UtcTick::new(utc), at(millis));
        }
    }

    assert_none!(question(&core));
    assert_some!(wind(&core));
}

#[test]
fn position_jump_in_one_input_is_confirmed() {
    let (mut core, device_id) = core_with_external_device();
    restore_wind(&mut core);
    fly_device(&mut core, device_id, 1..3);
    let sentences = (3..7).map(|second| {
        format!("$GPRMC,1200{second:02}.00,A,5100.00,N,00600.00,E,58.3,90.0,010126,,,A\r\n")
    });

    let input = Bytes::new(device_id, sentences.collect::<String>());
    core.apply(input, at(6_000));

    assert_some_eq!(question(&core), position_jump(50.0, 51.0));
    assert_none!(wind(&core));
}

#[test]
fn position_jump_in_one_input_with_gga_sentences_is_confirmed() {
    let (mut core, device_id) = core_with_external_device();
    restore_wind(&mut core);
    fly_device(&mut core, device_id, 1..3);
    let sentences = (3..7).map(|second| {
        format!("$GPGGA,1200{second:02}.00,5100.00,N,00600.00,E,1,08,0.9,200.0,M,0.0,M,,\r\n")
    });

    let input = Bytes::new(device_id, sentences.collect::<String>());
    // The date comes from the last RMC sentence, which must be fresh.
    core.apply(input, at(4_000));

    assert_some_eq!(question(&core), position_jump(50.0, 51.0));
}
