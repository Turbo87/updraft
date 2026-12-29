use super::super::*;
use super::support::*;
use crate::connection::ConnectionState;
use crate::{FixTime, UtcInstant, UtcTime};
use approx::assert_abs_diff_eq;
use claims::{assert_none, assert_some, assert_some_eq};
use std::assert_matches;
use updraft_units::{Angle, EllipsoidAltitude, Length, MslAltitude};

fn selected_fix_time(sentence: &[u8]) -> FixTime {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, sentence), at(0));
    let selected = current_selection(core.gps);
    assert_some!(selected.value.fix_time).value
}

fn utc_time(milliseconds_since_midnight: u32) -> UtcTime {
    assert_some!(UtcTime::from_milliseconds_since_midnight(
        milliseconds_since_midnight
    ))
}

#[test]
fn fix_emits_instruments_immediately() {
    let (mut core, device_id) = core_with_external_device();

    let effects = core.apply(Bytes::new(device_id, RMC), at(100)).effects;

    let instruments = single_instruments_emission(&effects);
    let gps = assert_some!(instruments.gps);
    let position = gps.position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
    assert_abs_diff_eq!(position.longitude_degrees, 6.186, epsilon = 1e-3);
    assert_some_eq!(gps.track_degrees, 270.0);
}

#[test]
fn selected_gps_fields_keep_their_ingestion_times() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(100));
    core.apply(Bytes::new(device_id, GGA), at(200));

    let selected = current_selection(core.gps);
    assert_eq!(assert_some!(selected.value.track).ingested_at, at(100));
    assert_eq!(
        assert_some!(selected.value.ground_speed).ingested_at,
        at(100)
    );
    assert_eq!(
        assert_some!(selected.value.altitude_msl).ingested_at,
        at(200)
    );
}

#[test]
fn nmea_sentences_select_canonical_fix_times() {
    assert_eq!(
        selected_fix_time(RMC),
        FixTime::UtcInstant(UtcInstant::from_unix_milliseconds(1_767_268_800_000))
    );
    assert_eq!(
        selected_fix_time(UNDATED_RMC),
        FixTime::UtcTimeOfDay(utc_time(43_201_250))
    );
    assert_eq!(
        selected_fix_time(GGA),
        FixTime::UtcTimeOfDay(utc_time(43_200_000))
    );
}

#[test]
fn fix_time_follows_the_last_sentence_of_one_read() {
    for (sentences, expected) in [
        ([RMC, GGA_LATER_TIME], 1_767_268_801_500),
        ([GGA_LATER_TIME, RMC], 1_767_268_800_000),
    ] {
        let (mut core, device_id) = core_with_external_device();
        core.apply(Bytes::new(device_id, sentences.concat()), at(0));
        let selected = current_selection(core.gps);
        assert_some_eq!(
            selected.value.fix_time.map(|time| time.value),
            FixTime::UtcInstant(UtcInstant::from_unix_milliseconds(expected))
        );
    }
}

#[test]
fn newer_time_of_day_updates_the_full_fix_time_then_falls_back() {
    let (mut core, device_id) = core_with_external_device();
    let full = FixTime::UtcInstant(UtcInstant::from_unix_milliseconds(1_767_268_801_500));
    let time_only = FixTime::UtcTimeOfDay(utc_time(43_201_500));

    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, GGA_LATER_TIME), at(1_000));
    core.apply(Bytes::new(device_id, GGA_WITHOUT_TIME), at(2_500));

    let selected = current_selection(core.gps);
    assert_some_eq!(selected.value.fix_time.map(|time| time.value), full);

    let effects = emissions(core.apply(Tick, at(3_000)).effects);
    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);

    let selected = current_selection(core.gps);
    assert_some_eq!(selected.value.fix_time.map(|time| time.value), time_only);

    let effects = core.apply(Tick, at(4_000)).effects;

    let selected = current_selection(core.gps);
    assert_none!(selected.value.fix_time);
    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
}

#[test]
fn nmea_leap_second_reuses_235959_for_fix_time() {
    assert_eq!(
        selected_fix_time(LEAP_SECOND_RMC),
        FixTime::UtcInstant(UtcInstant::from_unix_milliseconds(1_767_311_999_123))
    );
    assert_eq!(
        selected_fix_time(LEAP_SECOND_GGA),
        FixTime::UtcTimeOfDay(utc_time(86_399_123))
    );
}

#[test]
fn first_external_gps_source_has_priority() {
    let (mut core, first, second) = core_with_two_external_devices();

    core.apply(Bytes::new(first, RMC), at(0));
    core.apply(Bytes::new(second, RMC_SECOND_DEVICE), at(1));

    let position = gps_instruments(&core).position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
    assert_abs_diff_eq!(position.longitude_degrees, 6.186, epsilon = 1e-3);
}

#[test]
fn gps_becomes_last_known_at_the_exact_freshness_boundary() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));

    let effects = emissions(core.apply(Tick, at(2_999)).effects);
    assert!(effects.is_empty());
    assert_matches!(core.gps, DomainState::Current(_));

    let effects = core.apply(Tick, at(3_000)).effects;
    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
    let selected = last_known_selection(core.gps);
    assert_some!(selected.value.fix_time);
    assert!(gps_instruments(&core).stale);
}

#[test]
fn valid_gga_position_makes_a_gps_source_eligible() {
    let (mut core, device_id) = core_with_external_device();

    let effects = core.apply(Bytes::new(device_id, GGA), at(0)).effects;

    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
    let gps = gps_instruments(&core);
    let position = gps.position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
    assert_abs_diff_eq!(position.longitude_degrees, 6.186, epsilon = 1e-3);
    assert_some_eq!(gps.altitude_meters, 200.0);
}

#[test]
fn invalid_gga_does_not_replace_or_refresh_valid_data() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, GGA), at(0));

    let effects = core
        .apply(Bytes::new(device_id, INVALID_GGA), at(2_500))
        .effects;
    assert!(effects.is_empty());
    let position = gps_instruments(&core).position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);

    core.apply(Tick, at(3_000));
    assert_matches!(core.gps, DomainState::LastKnown(_));
}

#[test]
fn not_valid_rmc_mode_does_not_replace_or_refresh_valid_data() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));

    let effects = core
        .apply(Bytes::new(device_id, INVALID_MODE_RMC), at(2_500))
        .effects;
    assert!(effects.is_empty());
    let position = gps_instruments(&core).position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);

    core.apply(Tick, at(3_000));
    assert_matches!(core.gps, DomainState::LastKnown(_));
}

#[test]
fn optional_gps_fields_expire_without_values_from_another_source() {
    let (mut core, first, second) = core_with_two_external_devices();
    core.apply(Bytes::new(first, RMC), at(0));
    core.apply(Bytes::new(first, GGA), at(0));
    core.apply(Bytes::new(second, RMC_SECOND_DEVICE), at(1_000));
    core.apply(Bytes::new(second, GGA_SECOND_DEVICE), at(1_000));
    core.apply(Bytes::new(first, POSITION_ONLY_RMC), at(2_500));

    let effects = emissions(core.apply(Tick, at(3_000)).effects);

    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
    let gps = gps_instruments(&core);
    assert_none!(gps.altitude_meters);
    assert_none!(gps.track_degrees);
    assert_none!(gps.ground_speed_meters_per_second);
    let position = gps.position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
}

#[test]
fn optional_fields_without_position_wait_for_their_own_source_position() {
    let (mut core, first, second) = core_with_two_external_devices();
    core.apply(Bytes::new(second, RMC_SECOND_DEVICE), at(0));

    let mut optional_fields = OPTIONAL_ONLY_RMC.to_vec();
    optional_fields.extend_from_slice(ALTITUDE_ONLY_GGA);
    let effects = core
        .apply(Bytes::new(first, optional_fields), at(1))
        .effects;
    assert!(effects.is_empty());
    let position = gps_instruments(&core).position;
    assert_abs_diff_eq!(position.latitude_degrees, 51.0, epsilon = 1e-3);

    let effects = core
        .apply(Bytes::new(first, POSITION_ONLY_RMC), at(2))
        .effects;
    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
    let gps = gps_instruments(&core);
    let position = gps.position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
    assert_some_eq!(gps.altitude_meters, 250.0);
    assert_some_eq!(gps.track_degrees, 90.0);
    assert_some_eq!(gps.ground_speed_meters_per_second, 25.722222222222225);
}

#[test]
fn gps_falls_back_then_keeps_the_last_selected_stale_source() {
    let (mut core, first, second) = core_with_two_external_devices();
    core.apply(Bytes::new(first, RMC), at(0));
    core.apply(Bytes::new(second, RMC_SECOND_DEVICE), at(1_000));

    let effects = emissions(core.apply(Tick, at(3_000)).effects);
    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
    let selected = current_selection(core.gps);
    assert_eq!(selected.source, SourceId::External(second));

    let effects = core.apply(Tick, at(4_000)).effects;
    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
    let selected = last_known_selection(core.gps);
    assert_eq!(selected.source, SourceId::External(second));
    assert_eq!(selected.ingested_at, at(1_000));

    let effects = emissions(core.apply(Tick, at(5_000)).effects);
    assert!(effects.is_empty());
    let selected = last_known_selection(core.gps);
    assert_eq!(selected.source, SourceId::External(second));
    assert_some_eq!(gps_instruments(&core).track_degrees, 180.0);
}

#[test]
fn split_gps_sentence_uses_its_first_byte_input_for_freshness() {
    let (mut core, device_id) = core_with_external_device();

    let effects = core.apply(Bytes::new(device_id, &RMC[..24]), at(0)).effects;
    assert!(effects.is_empty());

    let effects = core
        .apply(Bytes::new(device_id, &RMC[24..]), at(3_000))
        .effects;
    assert!(emissions(effects).is_empty());
    assert_matches!(core.gps, DomainState::Unavailable);
}

#[test]
fn disconnected_gps_source_remains_selected_until_it_is_stale() {
    let (mut core, first, second) = core_with_two_external_devices();
    core.apply(Bytes::new(first, RMC), at(0));
    core.apply(Bytes::new(second, RMC_SECOND_DEVICE), at(1_000));

    let input = ConnectionChanged::new(first, ConnectionState::Disconnected);
    let effects = core.apply(input, at(2_500)).effects;
    assert!(effects.is_empty());
    let selected = current_selection(core.gps);
    assert_eq!(selected.source, SourceId::External(first));

    core.apply(Tick, at(3_000));
    let selected = current_selection(core.gps);
    assert_eq!(selected.source, SourceId::External(second));
}

#[test]
fn equal_internal_fallback_changes_the_source_without_an_emission() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    let external = core
        .external_devices
        .get(device_id)
        .expect("the configured external device")
        .gps;
    let equivalent_fix = Fix {
        position: assert_some!(external.position).value,
        altitude_ellipsoid: None,
        track: Some(assert_some!(external.track).value),
        ground_speed: Some(assert_some!(external.ground_speed).value),
        fix_time: external.fix_time.full.map(|time| time.value),
    };

    let effects = core.apply(InternalGps::new(equivalent_fix), at(1)).effects;
    assert!(effects.is_empty());
    let selected = current_selection(core.gps);
    assert_eq!(selected.source, SourceId::External(device_id));

    let effects = emissions(core.apply(Tick, at(3_000)).effects);
    assert!(effects.is_empty());
    let selected = current_selection(core.gps);
    assert_eq!(selected.source, SourceId::InternalGps);
}

#[test]
fn one_byte_input_publishes_only_its_final_gps_snapshot() {
    let (mut core, device_id) = core_with_external_device();
    let mut input = RMC.to_vec();
    input.extend_from_slice(RMC_SECOND_DEVICE);

    let effects = core.apply(Bytes::new(device_id, input), at(0)).effects;

    let instruments = single_instruments_emission(&effects);
    let position = assert_some!(instruments.gps).position;
    assert_abs_diff_eq!(position.latitude_degrees, 51.0, epsilon = 1e-3);
    assert_abs_diff_eq!(position.longitude_degrees, 7.0, epsilon = 1e-3);
}

#[test]
fn repeated_identical_sentences_emit_only_once() {
    let (mut core, device_id) = core_with_external_device();
    let mut emissions = 0;

    for millis in [0, 2_500] {
        let input = Bytes::new(device_id, RMC);
        emissions += super::support::emissions(core.apply(input, at(millis)).effects).len();
    }

    assert_eq!(emissions, 1, "only the first sentence changed any value");
    let device = core
        .external_devices
        .get(device_id)
        .expect("the configured external device");
    assert_eq!(assert_some!(device.gps.position).ingested_at, at(2_500));

    core.apply(Tick, at(3_000));
    assert_matches!(core.gps, DomainState::Current(_));
    core.apply(Tick, at(5_500));
    assert_matches!(core.gps, DomainState::LastKnown(_));
}

#[test]
fn external_devices_keep_their_timed_gps_candidates() {
    let (mut core, first_device_id, second_device_id) = core_with_two_external_devices();

    core.apply(Bytes::new(first_device_id, RMC), at(0));
    core.apply(Bytes::new(first_device_id, GGA), at(1));
    core.apply(Bytes::new(second_device_id, RMC_SECOND_DEVICE), at(2));
    core.apply(Bytes::new(second_device_id, GGA_SECOND_DEVICE), at(3));

    let first = core
        .external_devices
        .iter()
        .next()
        .expect("the first configured external device");
    let first_position = assert_some!(first.gps.position);
    assert_abs_diff_eq!(
        first_position.value.latitude().as_degrees(),
        50.823,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        first_position.value.longitude().as_degrees(),
        6.186,
        epsilon = 1e-3
    );
    assert_eq!(first_position.ingested_at, at(1));
    assert_eq!(assert_some!(first.gps.track).ingested_at, at(0));
    assert_eq!(assert_some!(first.gps.ground_speed).ingested_at, at(0));
    let first_altitude = assert_some!(first.gps.altitude);
    assert_eq!(
        first_altitude.value,
        MslAltitude::new(Length::from_meters(200.0))
    );
    assert_eq!(first_altitude.ingested_at, at(1));

    let second = core
        .external_devices
        .iter()
        .nth(1)
        .expect("the second configured external device");
    let second_position = assert_some!(second.gps.position);
    assert_abs_diff_eq!(
        second_position.value.latitude().as_degrees(),
        51.0,
        epsilon = 1e-3
    );
    assert_abs_diff_eq!(
        second_position.value.longitude().as_degrees(),
        7.0,
        epsilon = 1e-3
    );
    assert_eq!(second_position.ingested_at, at(3));
    assert_eq!(assert_some!(second.gps.track).ingested_at, at(2));
    assert_eq!(assert_some!(second.gps.ground_speed).ingested_at, at(2));
    let second_altitude = assert_some!(second.gps.altitude);
    assert_eq!(
        second_altitude.value,
        MslAltitude::new(Length::from_meters(300.0))
    );
    assert_eq!(second_altitude.ingested_at, at(3));

    let topics = core.topics();
    let [Topic::Instruments(instruments), ..] = topics.as_slice() else {
        unreachable!()
    };
    let gps = assert_some!(instruments.gps);
    let position = gps.position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
    assert_abs_diff_eq!(position.longitude_degrees, 6.186, epsilon = 1e-3);
    assert_some_eq!(gps.altitude_meters, 200.0);
}

#[test]
fn bytes_from_an_unknown_connection_are_ignored() {
    let mut core = Core::new(config());

    let input = Bytes::new(ExternalDeviceId(99), RMC);
    let effects = core.apply(input, at(100)).effects;

    assert_eq!(effects, vec![]);
}

#[test]
fn invalid_fix_does_not_publish_a_position() {
    // Fields are populated exactly as in a valid fix, so only the `V`
    // status can be what suppresses the emission.

    let (mut core, device_id) = core_with_external_device();

    let input = Bytes::new(
        device_id,
        b"$GPRMC,120000.00,V,5049.38,N,00611.16,E,45.0,270.0,010126,,,N\r\n".as_slice(),
    );
    let effects = core.apply(input, at(100)).effects;

    assert_eq!(effects, vec![]);
}

#[test]
fn internal_gps_emits_instruments_immediately() {
    let mut core = Core::new(config());

    let input = InternalGps::new(fix(50.823, 6.186));
    let effects = core.apply(input, at(100)).effects;

    let candidate = assert_some!(core.internal_gps.position);
    assert_eq!(candidate.ingested_at, at(100));
    assert_eq!(
        assert_some!(core.internal_gps.altitude).ingested_at,
        at(100)
    );
    assert_eq!(assert_some!(core.internal_gps.track).ingested_at, at(100));
    assert_eq!(
        assert_some!(core.internal_gps.ground_speed).ingested_at,
        at(100)
    );
    let instruments = single_instruments_emission(&effects);
    let gps = assert_some!(instruments.gps);
    let position = gps.position;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-9);
    assert_some_eq!(gps.track_degrees, 90.0);
}

#[test]
fn internal_gps_selects_full_fix_time() {
    let mut core = Core::new(config());
    let fix_time = UtcInstant::from_unix_milliseconds(1_767_268_800_000);
    let mut reported = fix(50.823, 6.186);
    reported.fix_time = Some(fix_time);

    core.apply(InternalGps::new(reported), at(100));

    let selected = current_selection(core.gps);
    assert_some_eq!(
        selected.value.fix_time.map(|time| time.value),
        FixTime::UtcInstant(fix_time)
    );
}

#[test]
fn internal_gps_altitude_is_converted_to_msl() {
    let mut core = Core::new(config());

    let input = InternalGps::new(fix(50.823, 6.186));
    core.apply(input, at(100));

    let topics = core.topics();
    let [
        Topic::Instruments(instruments),
        Topic::Settings(_),
        Topic::Aircraft(_),
        Topic::Pilots(_),
        Topic::ExternalDevices(_),
        Topic::Airspace(_),
        Topic::Waypoints(_),
        Topic::Traffic(_),
        Topic::TrafficRecords(_),
        Topic::Trail(_),
        Topic::TrailEngineRuns(_),
        Topic::RemovedEngineRuns(_),
        Topic::Contest(_),
        Topic::FlightState(_),
        Topic::Navigation(_),
        Topic::PinnedTargets(_),
        Topic::RecentTargets(_),
        Topic::Task(_),
        Topic::OtherTasks(_),
        Topic::TaskSaveFailed(_),
        Topic::TaskValues(_),
        Topic::DetectedStart(_),
        Topic::FlightBoundaryQuestion(_),
        Topic::Qnh(_),
        Topic::Load(_),
        Topic::GlidePerformance(_),
    ] = topics.as_slice()
    else {
        unreachable!()
    };
    // The geoid sits 46.54 m above the ellipsoid at this position, so the
    // 247 m the fix carries lands here. Pinned to the centimetre: a change
    // in what the pilot reads as altitude is a change worth seeing.
    assert_abs_diff_eq!(
        assert_some!(assert_some!(instruments.gps).altitude_meters),
        200.46,
        epsilon = 0.01
    );
}

#[test]
fn gnss_climb_updates_fused_vertical_speed_without_a_barometer() {
    let mut core = Core::new(config());

    for second in 0..60u64 {
        let mut sample = fix(50.823, 6.186);
        sample.altitude_ellipsoid = Some(EllipsoidAltitude::new(Length::from_meters(
            1_000.0 + 2.0 * second as f64,
        )));
        core.apply(InternalGps::new(sample), at(second * 1_000));
    }

    let derived = assert_some!(instruments(&core).derived);
    assert_some!(derived.altitude);
    let raw_vertical_speed = assert_some!(derived.raw_vertical_speed);
    assert_abs_diff_eq!(raw_vertical_speed.meters_per_second, 2.0, epsilon = 0.05);
    assert!(!raw_vertical_speed.stale);
}

#[test]
fn repeated_identical_fixes_emit_only_once() {
    let mut core = Core::new(config());
    let mut emissions = 0;

    for millis in 100..105 {
        let input = InternalGps::new(fix(50.823, 6.186));
        emissions += core.apply(input, at(millis)).effects.len();
    }

    assert_eq!(
        emissions, 2,
        "the second fix also establishes vertical speed"
    );
    assert_eq!(
        assert_some!(core.internal_gps.position).ingested_at,
        at(104)
    );
}

/// Publishes the turn rate after each RMC fix of `(seconds, track)` pairs.
///
/// A missing track sends an RMC fix without a course.
fn turn_rates(fixes: &[(u32, Option<f64>)]) -> String {
    let (mut core, device_id) = core_with_external_device();
    fixes
        .iter()
        .enumerate()
        .map(|(index, &(seconds, track))| {
            let time = format!("12{:02}{:02}.00", seconds / 60, seconds % 60);
            let course = track.map_or(String::new(), |track| track.to_string());
            let rmc = format!("$GPRMC,{time},A,5049.38,N,00611.16,E,58.3,{course},010126,,,A\r\n");
            let millis = u64::try_from(index).unwrap() * 1_000;
            core.apply(Bytes::new(device_id, rmc), at(millis));
            let rate = gps_instruments(&core)
                .turn_rate_degrees_per_second
                .map_or("none".to_owned(), |rate| format!("{rate:.1}"));
            format!("{time} {course:>5} {rate:>6}\n")
        })
        .collect()
}

#[test]
fn turn_rate_follows_the_latest_track_change() {
    insta::assert_snapshot!(
        "straight",
        turn_rates(&[(0, Some(90.)), (1, Some(90.)), (2, Some(90.))])
    );
    insta::assert_snapshot!(
        "steady_turn_through_north",
        turn_rates(&[
            (0, Some(320.)),
            (1, Some(340.)),
            (2, Some(0.)),
            (3, Some(20.))
        ])
    );
    insta::assert_snapshot!(
        "turn_entry",
        turn_rates(&[
            (0, Some(90.)),
            (1, Some(90.)),
            (2, Some(85.)),
            (3, Some(70.))
        ])
    );
    insta::assert_snapshot!(
        "two_second_interval",
        turn_rates(&[(0, Some(90.)), (2, Some(130.))])
    );
}

#[test]
fn turn_rate_needs_consecutive_tracks_at_advancing_fix_times() {
    insta::assert_snapshot!(
        "gap",
        turn_rates(&[
            (0, Some(90.)),
            (1, Some(100.)),
            (5, Some(140.)),
            (6, Some(150.))
        ])
    );
    insta::assert_snapshot!(
        "backward_time",
        turn_rates(&[
            (10, Some(90.)),
            (11, Some(100.)),
            (9, Some(80.)),
            (10, Some(90.))
        ])
    );
    insta::assert_snapshot!(
        "missing_course",
        turn_rates(&[(0, Some(90.)), (1, Some(100.)), (2, None), (3, Some(120.))])
    );
}

#[test]
fn internal_gps_turn_rate_uses_the_fix_times() {
    let mut core = Core::new(config());
    for (millis, track) in [(0, 90.), (500, 105.)] {
        let mut reported = fix(50.823, 6.186);
        reported.track = Some(Angle::from_degrees(track));
        reported.fix_time = Some(UtcInstant::from_unix_milliseconds(
            1_767_268_800_000 + millis,
        ));
        core.apply(InternalGps::new(reported), at(millis.unsigned_abs()));
    }

    let rate = assert_some!(gps_instruments(&core).turn_rate_degrees_per_second);
    assert_abs_diff_eq!(rate, 30.0, epsilon = 1e-9);
}
