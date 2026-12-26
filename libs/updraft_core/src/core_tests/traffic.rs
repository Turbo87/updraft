use super::super::*;
use super::support::*;
use crate::connection::{ConnectionSpec, ConnectionState};
use crate::settings::SettingsSnapshot;
use crate::traffic::TrafficAlarmLevel;
use crate::{AddExternalDevice, ReplaceFlarmnetDatabase, SetExternalDeviceEnabled};
use approx::assert_abs_diff_eq;
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
use std::assert_matches;
use updraft_flarmnet::FlarmnetDatabase;

#[test]
fn traffic_prefers_the_sending_devices_ownship_references() {
    let (mut core, first_device_id, second_device_id) = core_with_two_external_devices();
    core.apply(Bytes::new(first_device_id, RMC), at(0));
    core.apply(Bytes::new(first_device_id, GGA), at(1));
    core.apply(Bytes::new(second_device_id, RMC_SECOND_DEVICE), at(2));
    core.apply(Bytes::new(second_device_id, GGA_SECOND_DEVICE), at(3));

    let effects = core
        .apply(Bytes::new(first_device_id, PFLAA_A), at(4))
        .effects;
    let delta = traffic_delta(&effects);
    let [target] = delta.upserts.as_slice() else {
        panic!("one accepted observation should produce one upsert");
    };

    assert_abs_diff_eq!(target.position.latitude_degrees, 50.832, epsilon = 1e-3);
    assert_abs_diff_eq!(target.position.longitude_degrees, 6.189, epsilon = 1e-3);
    assert_some_eq!(target.altitude_msl_meters, 250.0);
}

#[test]
fn traffic_falls_back_to_displayed_ownship_references() {
    let (mut core, first_device_id, second_device_id) = core_with_two_external_devices();
    core.apply(Bytes::new(second_device_id, RMC_SECOND_DEVICE), at(0));
    core.apply(Bytes::new(second_device_id, GGA_SECOND_DEVICE), at(1));

    let effects = core
        .apply(Bytes::new(first_device_id, PFLAA_A), at(2))
        .effects;
    let delta = traffic_delta(&effects);
    let [target] = delta.upserts.as_slice() else {
        panic!("one accepted observation should produce one upsert");
    };

    assert_abs_diff_eq!(target.position.latitude_degrees, 51.009, epsilon = 1e-3);
    assert_abs_diff_eq!(target.position.longitude_degrees, 7.003, epsilon = 1e-3);
    assert_some_eq!(target.altitude_msl_meters, 350.0);
}

#[test]
fn traffic_selects_horizontal_and_vertical_references_independently() {
    let (mut core, first_device_id, second_device_id) = core_with_two_external_devices();
    core.apply(Bytes::new(first_device_id, RMC), at(0));
    core.apply(Bytes::new(first_device_id, GGA), at(1));
    core.apply(Bytes::new(second_device_id, RMC_SECOND_DEVICE), at(1));

    let effects = core
        .apply(Bytes::new(second_device_id, PFLAA_A), at(3))
        .effects;
    let delta = traffic_delta(&effects);
    let [target] = delta.upserts.as_slice() else {
        panic!("one accepted observation should produce one upsert");
    };

    assert_abs_diff_eq!(target.position.latitude_degrees, 51.009, epsilon = 1e-3);
    assert_abs_diff_eq!(target.position.longitude_degrees, 7.003, epsilon = 1e-3);
    assert_some_eq!(target.altitude_msl_meters, 250.0);
}

#[test]
fn accepted_traffic_holds_its_absolute_position_when_ownship_moves() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(1));
    let accepted = traffic_snapshot(&core);
    let [accepted] = accepted.as_slice() else {
        panic!("the accepted target should be in the snapshot");
    };
    let accepted_position = accepted.position;

    core.apply(Bytes::new(device_id, RMC_SECOND_DEVICE), at(2));

    let held = traffic_snapshot(&core);
    let [held] = held.as_slice() else {
        panic!("the accepted target should remain in the snapshot");
    };
    assert_eq!(held.position, accepted_position);
}

#[test]
fn missing_required_traffic_fields_do_not_change_an_existing_target() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(1));
    let accepted = traffic_snapshot(&core);
    let [accepted] = accepted.as_slice() else {
        panic!("the accepted target should be in the snapshot");
    };
    let accepted = accepted.clone();

    let mut input = PFLAA_A_MISSING_EAST.to_vec();
    input.extend_from_slice(PFLAA_B);
    let effects = core.apply(Bytes::new(device_id, input), at(2)).effects;

    let delta = traffic_delta(&effects);
    let [upsert] = delta.upserts.as_slice() else {
        panic!("the usable observation after the ignored one should be published");
    };
    assert_eq!(upsert.id, "DEF456");
    let snapshot = traffic_snapshot(&core);
    assert_eq!(snapshot.len(), 2);
    assert_eq!(snapshot[0], accepted);
}

#[test]
fn batches_all_traffic_changes_from_one_bytes_input() {
    let (mut core, device_id) = core_with_external_device();
    let mut input = RMC.to_vec();
    input.extend_from_slice(PFLAA_A);
    input.extend_from_slice(PFLAA_B);

    let effects = emissions(core.apply(Bytes::new(device_id, input), at(100)).effects);

    let [
        Effect::Emit(Topic::Traffic(TrafficUpdate::Delta(delta))),
        Effect::Emit(Topic::Instruments(_)),
    ] = effects.as_slice()
    else {
        panic!("one input should emit one traffic delta before the instruments");
    };
    assert_eq!(delta.upserts.len(), 2);
    assert!(delta.removed.is_empty());
}

#[test]
fn one_bytes_input_publishes_only_the_final_upsert_for_each_target() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    let mut input = PFLAA_A.to_vec();
    input.extend_from_slice(PFLAA_A_REPLACEMENT);

    let effects = core.apply(Bytes::new(device_id, input), at(1)).effects;
    let delta = traffic_delta(&effects);

    let [target] = delta.upserts.as_slice() else {
        panic!("the final observation should replace the earlier upsert");
    };
    assert_eq!(delta.upserts, traffic_snapshot(&core));
    assert_eq!(target.id, "ABC123");
    assert!(delta.removed.is_empty());
}

#[test]
fn later_device_input_replaces_the_previous_target_with_the_same_id() {
    let (mut core, first_device_id, second_device_id) = core_with_two_external_devices();
    core.apply(Bytes::new(first_device_id, RMC), at(0));
    core.apply(Bytes::new(second_device_id, RMC_SECOND_DEVICE), at(1));
    core.apply(Bytes::new(first_device_id, PFLAA_A), at(2));

    let effects = core
        .apply(Bytes::new(second_device_id, PFLAA_A), at(3))
        .effects;
    let delta = traffic_delta(&effects);
    let [target] = delta.upserts.as_slice() else {
        panic!("the later device input should replace the target");
    };
    assert_abs_diff_eq!(target.position.latitude_degrees, 51.009, epsilon = 1e-3);
    assert_abs_diff_eq!(target.position.longitude_degrees, 7.003, epsilon = 1e-3);
}

#[test]
fn reports_with_the_same_flarm_and_icao_address_are_one_target() {
    const PFLAA_A_AS_FLARM: &[u8] = b"$PFLAA,0,2000,400,100,2,ABC123,180,0,30,0,1,0\r\n";
    const PFLAA_A_AS_RANDOM: &[u8] = b"$PFLAA,0,2000,400,100,0,ABC123,180,0,30,0,1,0\r\n";

    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(1));
    core.apply(Bytes::new(device_id, PFLAA_A_AS_FLARM), at(2));
    core.apply(Bytes::new(device_id, PFLAA_A_AS_RANDOM), at(3));

    let targets = traffic_snapshot(&core);
    let ids: Vec<_> = targets.iter().map(|target| target.id.as_str()).collect();
    assert_eq!(ids, ["random:ABC123", "ABC123"]);
}

#[test]
fn device_disconnection_does_not_remove_traffic() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(1));

    let input = ConnectionChanged::new(device_id, ConnectionState::Disconnected);
    let effects = core.apply(input, at(2)).effects;

    assert!(effects.is_empty());
    assert_eq!(traffic_snapshot(&core).len(), 1);
}

#[test]
fn stale_tick_emits_one_complete_stale_upsert() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(100));

    let effects = core.apply(Tick, at(5_100)).effects;
    let delta = traffic_delta(&effects);

    let [target] = delta.upserts.as_slice() else {
        panic!("the stale transition should upsert the complete target");
    };
    assert!(target.stale);
    assert_eq!(target.id, "ABC123");
    assert_abs_diff_eq!(target.position.latitude_degrees, 50.832, epsilon = 1e-3);
    assert!(delta.removed.is_empty());
}

#[test]
fn a_stale_target_has_no_warning() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A_REPLACEMENT), at(0));
    core.apply(Tick, at(4_999));
    let alarm_level = traffic_snapshot(&core)[0].alarm_level;
    assert_eq!(alarm_level, TrafficAlarmLevel::Important);

    let effects = core.apply(Tick, at(5_000)).effects;

    let target = &traffic_delta(&effects).upserts[0];
    assert_eq!(target.alarm_level, TrafficAlarmLevel::None);
}

#[test]
fn an_old_target_publishes_its_age_each_minute() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(0));

    let mut published = Vec::new();
    for seconds in 1..=180 {
        let effects = core.apply(Tick, at(seconds * 1_000)).effects;
        published.extend(effects.into_iter().filter_map(|effect| match effect {
            Effect::Emit(Topic::Traffic(TrafficUpdate::Delta(delta))) => {
                let target = &delta.upserts[0];
                Some((target.position_age_seconds, target.stale, target.old))
            }
            _ => None,
        }));
    }
    let expected = [
        (5, true, false),
        (60, true, true),
        (120, true, true),
        (180, true, true),
    ];
    assert_eq!(published, expected);

    core.apply(Tick, at(200_000));
    assert_eq!(traffic_snapshot(&core)[0].position_age_seconds, 200);

    let effects = core
        .apply(Bytes::new(device_id, PFLAA_A), at(201_000))
        .effects;
    let target = &traffic_delta(&effects).upserts[0];
    assert_eq!(
        (target.position_age_seconds, target.stale, target.old),
        (0, false, false)
    );
}

#[test]
fn removal_tick_emits_one_target_id() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(100));

    let effects = core.apply(Tick, at(3_600_100)).effects;
    let delta = traffic_delta(&effects);

    assert!(delta.upserts.is_empty());
    assert_eq!(delta.removed.len(), 1);
    assert_eq!(delta.removed, vec!["ABC123"]);
}

#[test]
fn fresh_observation_after_a_stale_tick_emits_a_fresh_upsert() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(100));
    core.apply(Tick, at(5_100));

    let effects = core
        .apply(Bytes::new(device_id, PFLAA_A), at(5_200))
        .effects;
    let delta = traffic_delta(&effects);

    let [target] = delta.upserts.as_slice() else {
        panic!("the fresh observation should replace the stale target");
    };
    assert!(!target.stale);
}

#[test]
fn input_without_a_traffic_change_emits_no_traffic_topic() {
    let (mut core, device_id) = core_with_external_device();
    let mut input = RMC.to_vec();
    input.extend_from_slice(PFLAA_A_MISSING_EAST);

    let effects = emissions(core.apply(Bytes::new(device_id, input), at(100)).effects);

    assert_matches!(effects.as_slice(), [Effect::Emit(Topic::Instruments(_))]);
}

#[test]
fn traffic_without_an_ownship_position_is_ignored() {
    let (mut core, device_id) = core_with_external_device();

    let effects = core.apply(Bytes::new(device_id, PFLAA_A), at(100)).effects;

    assert!(effects.is_empty());
    assert!(traffic_snapshot(&core).is_empty());
}

#[test]
fn new_core_exposes_an_empty_traffic_snapshot() {
    let core = Core::new(SettingsSnapshot::default());

    assert!(
        core.topics()
            .contains(&Topic::Traffic(TrafficUpdate::Snapshot(Vec::new())))
    );
}

#[test]
fn tick_emits_nothing() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(100));
    core.apply(Tick, at(100));

    assert_eq!(core.apply(Tick, at(200)).effects, vec![]);
}

#[test]
fn flarmnet_updates_existing_targets_without_refreshing_report_age() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(0));
    core.apply(Tick, at(5_000));
    let mut expected = traffic_snapshot(&core)[0].clone();
    assert!(expected.stale);
    expected.position_age_seconds = 6;

    let json = br#"[{"flarm_id":"ABC123","call_sign":"EL"}]"#;
    let database = Arc::new(assert_ok!(FlarmnetDatabase::from_json(json)));
    let update = core.apply(ReplaceFlarmnetDatabase(database.clone()), at(6_000));
    let [Effect::Emit(Topic::Traffic(TrafficUpdate::Snapshot(targets)))] =
        update.effects.as_slice()
    else {
        panic!("Database replacement should refresh existing traffic");
    };
    let mut target = targets[0].clone();
    let identity = std::mem::take(&mut target.identity);
    assert_some_eq!(identity.competition_id, "EL");
    let received = std::mem::take(&mut target.received);
    assert_some_eq!(received.competition_id.map(|id| id.text), "EL");
    assert_eq!(target, expected);
    assert_eq!(&traffic_snapshot(&core), targets);
    let unchanged = core.apply(ReplaceFlarmnetDatabase(database), at(7_000));
    assert!(unchanged.effects.is_empty());

    let empty = Arc::new(FlarmnetDatabase::default());
    core.apply(ReplaceFlarmnetDatabase(empty), at(8_000));
    assert_none!(&traffic_snapshot(&core)[0].identity.competition_id);
    core.apply(Tick, at(3_600_000));
    assert!(traffic_snapshot(&core).is_empty());
}

#[test]
fn flarmnet_enriches_report_and_expiry_deltas() {
    let (mut core, device_id) = core_with_external_device();
    let json = br#"[{"flarm_id":"ABC123","registration":"D-TEST"}]"#;
    let database = Arc::new(assert_ok!(FlarmnetDatabase::from_json(json)));
    core.apply(ReplaceFlarmnetDatabase(database), at(0));
    core.apply(Bytes::new(device_id, RMC), at(0));
    let report = core.apply(Bytes::new(device_id, PFLAA_A), at(0));
    let reported = traffic_delta(&report.effects).upserts[0].clone();
    assert_some_eq!(&reported.identity.registration, "D-TEST");
    let expiry = core.apply(Tick, at(5_000));
    let stale = traffic_delta(&expiry.effects).upserts[0].clone();
    assert_eq!(stale.identity, reported.identity);
    assert!(stale.stale);
}

#[test]
fn periodic_identity_enriches_a_later_no_track_report() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));

    let identity = [
        PFLAM_A_REGISTRATION,
        PFLAM_A_PILOT_NAME,
        PFLAM_A_AIRCRAFT_TYPE,
        PFLAM_A_CALLSIGN,
    ]
    .concat();
    assert!(
        core.apply(Bytes::new(device_id, identity), at(1))
            .effects
            .is_empty()
    );

    let report = core.apply(Bytes::new(device_id, PFLAA_A_NO_TRACK), at(2));
    let target = &traffic_delta(&report.effects).upserts[0];
    assert_some_eq!(&target.identity.registration, "D-TEST");
    assert_some_eq!(&target.identity.pilot, "Ada Lovelace");
    assert_some_eq!(&target.identity.aircraft_model, "ASW 27");
    assert_some_eq!(&target.identity.competition_id, "XYZ");
}

#[test]
fn periodic_identity_updates_a_target_without_refreshing_report_age() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(0));

    let update = core.apply(Bytes::new(device_id, PFLAM_A_CALLSIGN), at(4_999));
    let target = &traffic_delta(&update.effects).upserts[0];
    assert_some_eq!(&target.identity.competition_id, "XYZ");

    let expiry = core.apply(Tick, at(5_000));
    assert!(traffic_delta(&expiry.effects).upserts[0].stale);
    assert!(
        core.apply(Bytes::new(device_id, PFLAM_A_CALLSIGN), at(5_001))
            .effects
            .is_empty()
    );
}

#[test]
fn climb_uses_altitude_changes_and_rejects_stale_ownship_altitude() {
    let (mut core, device) = core_with_external_device();
    core.apply(Bytes::new(device, GGA), at(0));
    core.apply(Bytes::new(device, PFLAA_A), at(0));
    assert_none!(traffic_snapshot(&core)[0].climb);
    core.apply(Bytes::new(device, PFLAA_A_REPLACEMENT), at(1_000));
    let climb = assert_some!(traffic_snapshot(&core)[0].climb);
    assert_eq!(climb.average_20s, Speed::from_meters_per_second(50.0));
    assert_eq!(climb.average_30s, Speed::from_meters_per_second(50.0));
    assert_eq!(climb.normalized_ema, Speed::from_meters_per_second(50.0));
    insta::assert_json_snapshot!(climb);
    core.apply(Bytes::new(device, PFLAA_A), at(3_000));
    assert_none!(traffic_snapshot(&core)[0].climb);
    core.apply(Bytes::new(device, GGA), at(5_000));
    core.apply(Bytes::new(device, PFLAA_A), at(5_000));
    assert_eq!(
        assert_some!(traffic_snapshot(&core)[0].climb).average_20s,
        Speed::ZERO
    );
}

#[test]
fn climb_history_expires_after_sixty_seconds_without_a_report() {
    let (mut core, device) = core_with_external_device();
    core.apply(Bytes::new(device, GGA), at(0));
    core.apply(Bytes::new(device, PFLAA_A), at(0));
    core.apply(Tick, at(60_000));
    core.apply(Bytes::new(device, GGA), at(60_000));
    core.apply(Bytes::new(device, PFLAA_A_REPLACEMENT), at(60_000));
    let climb = assert_some!(traffic_snapshot(&core)[0].climb);
    assert_abs_diff_eq!(
        climb.average_20s,
        Speed::from_meters_per_second(50.0) / 60.0,
        epsilon = 1e-12
    );
    core.apply(Tick, at(120_001));
    core.apply(Bytes::new(device, GGA), at(120_001));
    core.apply(Bytes::new(device, PFLAA_A), at(120_001));
    assert_none!(traffic_snapshot(&core)[0].climb);
}

#[test]
fn climb_resets_when_reporting_device_or_fallback_altitude_source_changes() {
    let mut core = Core::new(SettingsSnapshot {
        settings: Settings::default(),
        external_devices: (4353..4356)
            .map(|port| device_config(true, ConnectionSpec::tcp("127.0.0.1", port)))
            .collect(),
    });
    let first = device_id(&core, 0);
    let second = device_id(&core, 1);
    let reporter = device_id(&core, 2);
    core.apply(Bytes::new(first, GGA), at(0));
    core.apply(Bytes::new(reporter, PFLAA_A), at(0));
    core.apply(Bytes::new(reporter, PFLAA_A_REPLACEMENT), at(1_000));
    assert_some!(traffic_snapshot(&core)[0].climb);
    core.apply(Bytes::new(reporter, PFLAA_A), at(3_000));
    assert_none!(traffic_snapshot(&core)[0].climb);
    core.apply(Bytes::new(second, GGA_SECOND_DEVICE), at(4_000));
    core.apply(Bytes::new(reporter, PFLAA_A), at(4_000));
    assert_none!(traffic_snapshot(&core)[0].climb);
    core.apply(Bytes::new(reporter, PFLAA_A_REPLACEMENT), at(5_000));
    assert_some!(traffic_snapshot(&core)[0].climb);
    core.apply(Bytes::new(second, PFLAA_A), at(6_000));
    assert_none!(traffic_snapshot(&core)[0].climb);
}

#[test]
fn counts_each_change_of_the_ownship_altitude_or_the_reporting_device() {
    let mut core = Core::new(SettingsSnapshot {
        settings: Settings::default(),
        external_devices: (4353..4355)
            .map(|port| device_config(true, ConnectionSpec::tcp("127.0.0.1", port)))
            .collect(),
    });
    let gps = device_id(&core, 0);
    let reporter = device_id(&core, 1);
    let without_altitude: &[u8] = b"$PFLAA,0,1000,200,,1,ABC123,90,0,25,0,1,0\r\n";
    let changes = |core: &Core| traffic_snapshot(core)[0].altitude_source_changes;

    core.apply(Bytes::new(gps, GGA), at(0));
    core.apply(Bytes::new(reporter, PFLAA_A), at(0));
    core.apply(Bytes::new(reporter, without_altitude), at(1_000));
    core.apply(Bytes::new(reporter, PFLAA_A), at(2_000));
    assert_eq!(changes(&core), 0);

    // While the ownship altitude is too old, each altitude is wrong by another amount.
    core.apply(Bytes::new(reporter, PFLAA_A), at(3_000));
    assert_eq!(changes(&core), 1);
    core.apply(Bytes::new(reporter, PFLAA_A), at(3_500));
    assert_eq!(changes(&core), 2);
    core.apply(Bytes::new(reporter, without_altitude), at(3_600));
    assert_eq!(changes(&core), 2);
    core.apply(Bytes::new(gps, GGA), at(4_000));
    core.apply(Bytes::new(reporter, PFLAA_A), at(4_000));
    assert_eq!(changes(&core), 3);

    core.apply(Bytes::new(gps, PFLAA_A), at(5_000));
    assert_eq!(changes(&core), 4);
}

/// Returns the sentences of a device that circles with one turn per minute.
fn circling(second: u64) -> String {
    let track = second * 6 % 360;
    format!(
        "$GPRMC,120000.00,A,5049.38,N,00611.16,E,64.7948,{track},010126,,,A\r\n$LXWP0,Y,100,,,,,,,,,,\r\n"
    )
}

fn core_with_traffic_wind() -> (Core, ExternalDeviceId) {
    let (mut core, device) = core_with_external_device();
    for second in 0..60 {
        core.apply(Bytes::new(device, circling(second)), at(second * 1000));
    }
    assert_some!(core.sensor_fusion.current_wind());
    (core, device)
}

#[test]
fn traffic_refreshes_wind_before_using_reports_in_a_navigation_batch() {
    let (mut core, device) = core_with_traffic_wind();
    core.apply(Bytes::new(device, GGA), at(59_000));
    core.apply(Bytes::new(device, PFLAA_A), at(59_000));
    let batch = [GGA, PFLAA_A_REPLACEMENT].concat();
    core.apply(Bytes::new(device, batch), at(70_000));
    assert_none!(core.sensor_fusion.current_wind());
    let climb = assert_some!(traffic_snapshot(&core)[0].climb);
    assert_abs_diff_eq!(
        climb.average_20s,
        Speed::from_meters_per_second(50. / 11.),
        epsilon = 1e-12
    );
}

#[test]
fn derived_traffic_velocity_accounts_for_ownship_motion_when_either_field_is_missing() {
    use updraft_geo::LatLon;
    use updraft_units::{Angle, Length};
    for fields in [",0,25", "90,0,"] {
        let (mut core, device) = core_with_traffic_wind();
        let origin = LatLon::from_degrees(50.823, 6.186);
        for (millis, ownship_north, relative_north) in
            [(60_000, 0., 1000), (62_000, 60., 940), (64_000, 60., 980)]
        {
            let timestamp = at(millis);
            let position = origin.destination(Angle::ZERO, Length::from_meters(ownship_north));
            let gps = &mut assert_some!(core.external_devices.get_mut(device)).gps;
            gps.position = Some(Timed::new(position, timestamp));
            gps.altitude = Some(Timed::new(
                MslAltitude::new(Length::from_meters(200.)),
                timestamp,
            ));
            assert_some!(gps.track.as_mut()).ingested_at = timestamp;
            assert_some!(gps.ground_speed.as_mut()).ingested_at = timestamp;
            let report = format!("$PFLAA,0,{relative_north},0,50,1,ABC123,{fields},0,1,0\r\n");
            core.apply(Bytes::new(device, report.as_bytes()), timestamp);
            assert_some!(core.sensor_fusion.current_wind());
        }
        let climb = assert_some!(traffic_snapshot(&core)[0].climb);
        let wind = assert_some!(core.sensor_fusion.current_wind());
        let wind_north = -wind.speed.as_meters_per_second() * wind.direction.cos();
        let expected =
            Speed::from_meters_per_second((400. - 40. * wind_north) / (2. * 9.80665) / 3.);
        assert_abs_diff_eq!(climb.average_20s, expected, epsilon = 1e-6);
    }
}

/// Returns a report without a track for a target at a constant height.
fn report_without_track(relative_north: u32) -> String {
    format!("$PFLAA,0,{relative_north},0,50,1,ABC123,,0,25,0,1,0\r\n")
}

#[test]
fn derived_traffic_velocity_needs_a_fresh_ownship_position() {
    for (navigation, compensated) in [(GGA, true), (ALTITUDE_ONLY_GGA, false)] {
        let (mut core, circling_device) = core_with_traffic_wind();
        let spec = ConnectionSpec::tcp("127.0.0.1", 4354);
        let input = AddExternalDevice::new(spec);
        let reporter = core.apply(input, at(59_000)).response;
        core.apply(Bytes::new(reporter, GGA), at(60_000));

        for (second, relative_north) in [(63, 1000), (64, 1040), (65, 1060)] {
            let timestamp = at(second * 1_000);
            core.apply(Bytes::new(circling_device, circling(second)), timestamp);
            let report = report_without_track(relative_north);
            let input = [navigation, report.as_bytes()].concat();
            core.apply(Bytes::new(reporter, input), timestamp);
            assert_some!(core.sensor_fusion.current_wind());
        }

        let climb = assert_some!(traffic_snapshot(&core)[0].climb);
        assert_eq!(climb.average_20s != Speed::ZERO, compensated);
    }
}

#[test]
fn derived_traffic_velocity_ignores_a_change_of_the_ownship_position_source() {
    let (mut core, circling_device) = core_with_traffic_wind();
    let spec = ConnectionSpec::tcp("127.0.0.1", 4354);
    let input = AddExternalDevice::new(spec);
    let reporter = core.apply(input, at(59_000)).response;

    for (second, relative_north) in [(60, 1000), (61, 1040), (62, 1060), (63, 1100)] {
        let timestamp = at(second * 1_000);
        if second < 62 {
            core.apply(Bytes::new(circling_device, circling(second)), timestamp);
        } else {
            let input = SetExternalDeviceEnabled::disabled(circling_device);
            core.apply(input, timestamp);
            core.apply(InternalGps::new(fix(50.824, 6.186)), timestamp);
        }
        let report = report_without_track(relative_north);
        let input = [ALTITUDE_ONLY_GGA, report.as_bytes()].concat();
        core.apply(Bytes::new(reporter, input), timestamp);
        assert_some!(core.sensor_fusion.current_wind());
    }

    let climb = assert_some!(traffic_snapshot(&core)[0].climb);
    assert_eq!(climb.average_20s, Speed::ZERO);
}

#[test]
fn energy_compensation_stops_outside_the_wind_range() {
    for (relative_north, compensated) in [(10_000, true), (10_001, false)] {
        let (mut core, device) = core_with_traffic_wind();
        for (second, speed) in [(60, 40), (61, 30)] {
            let report = format!("$PFLAA,0,{relative_north},0,50,1,ABC123,0,0,{speed},0,1,0\r\n");
            let input = [circling(second).as_bytes(), GGA, report.as_bytes()].concat();
            core.apply(Bytes::new(device, input), at(second * 1_000));
            assert_some!(core.sensor_fusion.current_wind());
        }

        let climb = assert_some!(traffic_snapshot(&core)[0].climb);
        assert_eq!(climb.average_20s != Speed::ZERO, compensated);
    }
}

#[test]
fn energy_compensation_switch_resets_all_estimates_and_uses_raw_height_when_disabled() {
    let (mut core, device) = core_with_traffic_wind();
    for (index, enabled) in [true, false, true].into_iter().enumerate() {
        let millis = 60_000 + index as u64 * 2_000;
        let effects = core
            .apply(ChangeSetting::EnergyCompensation { enabled }, at(millis))
            .effects;
        if index > 0 {
            assert_none!(traffic_snapshot(&core)[0].climb);
            assert_matches!(&effects[2], Effect::Emit(Topic::Traffic(TrafficUpdate::Delta(delta))) if delta.upserts.len() == 1 && delta.upserts[0].climb.is_none());
        }
        for (offset, speed) in [(0, 40), (1_000, 30)] {
            let timestamp = at(millis + offset);
            let gps = &mut assert_some!(core.external_devices.get_mut(device)).gps;
            assert_some!(gps.track.as_mut()).ingested_at = timestamp;
            assert_some!(gps.ground_speed.as_mut()).ingested_at = timestamp;
            let report = format!("$PFLAA,0,1000,0,50,1,ABC123,0,0,{speed},0,1,0\r\n");
            core.apply(
                Bytes::new(device, [GGA, report.as_bytes()].concat()),
                timestamp,
            );
            assert_some!(core.sensor_fusion.current_wind());
            if offset == 0 {
                assert_none!(traffic_snapshot(&core)[0].climb);
            }
        }
        let climb = assert_some!(traffic_snapshot(&core)[0].climb);
        for estimate in [
            climb.average_20s,
            climb.average_30s,
            climb.normalized_ema,
            climb.smoothed_20s,
        ] {
            if enabled {
                claims::assert_lt!(estimate, Speed::ZERO);
            } else {
                assert_eq!(estimate, Speed::ZERO);
            }
        }
        assert!(
            core.apply(
                ChangeSetting::EnergyCompensation { enabled },
                at(millis + 1_001)
            )
            .effects
            .is_empty()
        );
        assert_some_eq!(traffic_snapshot(&core)[0].climb, climb);
    }
}
