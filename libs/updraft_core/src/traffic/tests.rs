use super::TrafficPositionReference::{Aligned, Unavailable, Uncorrected};
use super::*;
use crate::time::Timestamp;
use approx::assert_abs_diff_eq;
use claims::{assert_err, assert_none, assert_ok, assert_ok_eq, assert_some, assert_some_eq};
use updraft_geo::LatLon as GeoLatLon;
use updraft_nmea::{FlarmAircraftType, FlarmAlarmLevel, FlarmId, FlarmIdType, FlarmSource, Pflaa};
use updraft_units::{Angle, Length, MslAltitude, Speed};

fn pflaa() -> Pflaa {
    Pflaa {
        alarm_level: FlarmAlarmLevel::None,
        relative_north: Some(Length::from_meters(1_000.0)),
        relative_east: Some(Length::from_meters(1_000.0)),
        relative_vertical: Some(Length::from_meters(150.0)),
        id_type: Some(FlarmIdType::Flarm),
        id: Some(FlarmId {
            address: 0xDD8F12,
            callsign: Some("IGNORED".into()),
        }),
        track: Some(Angle::from_degrees(180.0)),
        turn_rate: Some(2.0),
        ground_speed: Some(Speed::from_meters_per_second(30.0)),
        climb_rate: Some(Speed::from_meters_per_second(-1.4)),
        aircraft_type: FlarmAircraftType::Glider,
        no_track: Some(true),
        source: Some(FlarmSource::Flarm),
        rssi: Some(-58.5),
    }
}

fn target(value: u32) -> TrafficTarget {
    TrafficTarget {
        climb: None,
        id: TrafficTargetId::new(TrafficTargetIdType::Address, value),
        position: GeoLatLon::from_degrees(50.823, 6.186),
        altitude_msl: Some(MslAltitude::new(Length::from_meters(200.0))),
        altitude_source: None,
        traffic_type: TrafficType::Glider,
        track: Some(Angle::from_degrees(180.0)),
        ground_speed: Some(Speed::from_meters_per_second(30.0)),
        alarm_level: TrafficAlarmLevel::None,
        stale: false,
    }
}

#[test]
fn projects_pflaa_with_typed_reference_values() {
    let target_pflaa = pflaa();
    let ownship_position = GeoLatLon::from_degrees(50.0, 6.0);
    let ownship_altitude = Some(MslAltitude::new(Length::from_meters(200.0)));

    let target = assert_some!(target_from_pflaa(
        &target_pflaa,
        ownship_position,
        ownship_altitude
    ));
    let distance = ownship_position.distance(target.position);
    let bearing = ownship_position.bearing(target.position);

    assert_eq!(
        target.id,
        TrafficTargetId::new(TrafficTargetIdType::Address, 0xDD8F12)
    );
    assert_abs_diff_eq!(distance.as_meters(), 1_414.214, epsilon = 0.001);
    assert_abs_diff_eq!(bearing.as_degrees(), 45.0, epsilon = 0.001);
    assert_some_eq!(
        target.altitude_msl,
        MslAltitude::new(Length::from_meters(350.0))
    );
    assert_eq!(target.traffic_type, TrafficType::Glider);
    assert_some_eq!(target.track, Angle::from_degrees(180.0));
    assert_some_eq!(target.ground_speed, Speed::from_meters_per_second(30.0));
    assert_eq!(target.alarm_level, TrafficAlarmLevel::None);
    assert!(!target.stale);
}

#[test]
fn normalizes_unsupported_pflaa_values() {
    let mut target_pflaa = pflaa();
    target_pflaa.id_type = Some(FlarmIdType::Other(7));
    target_pflaa.aircraft_type = FlarmAircraftType::Other(14);
    target_pflaa.alarm_level = FlarmAlarmLevel::Other(4);

    let target = assert_some!(target_from_pflaa(
        &target_pflaa,
        GeoLatLon::from_degrees(51.0, 7.0),
        None
    ));

    assert_eq!(
        target.id,
        TrafficTargetId::new(TrafficTargetIdType::Other(7), 0xDD8F12)
    );
    assert_eq!(target.traffic_type, TrafficType::Unknown);
    assert_eq!(target.alarm_level, TrafficAlarmLevel::Unknown);
}

#[test]
fn ignores_pflaa_without_required_map_fields() {
    let ownship_position = GeoLatLon::from_degrees(51.0, 7.0);

    let mut missing_id_type = pflaa();
    missing_id_type.id_type = None;
    assert_none!(target_from_pflaa(&missing_id_type, ownship_position, None));

    let mut missing_id = pflaa();
    missing_id.id = None;
    assert_none!(target_from_pflaa(&missing_id, ownship_position, None));

    let mut missing_north = pflaa();
    missing_north.relative_north = None;
    assert_none!(target_from_pflaa(&missing_north, ownship_position, None));

    let mut missing_east = pflaa();
    missing_east.relative_east = None;
    assert_none!(target_from_pflaa(&missing_east, ownship_position, None));
}

#[test]
fn projects_pflaa_without_optional_track_or_altitude() {
    let ownship_position = GeoLatLon::from_degrees(50.0, 6.0);
    let ownship_altitude = Some(MslAltitude::new(Length::from_meters(200.0)));
    let mut missing_track = pflaa();
    missing_track.track = None;
    let target = assert_some!(target_from_pflaa(
        &missing_track,
        ownship_position,
        ownship_altitude
    ));
    assert_none!(target.track);

    let mut missing_vertical = pflaa();
    missing_vertical.relative_vertical = None;
    let target = assert_some!(target_from_pflaa(
        &missing_vertical,
        ownship_position,
        ownship_altitude
    ));
    assert_none!(target.altitude_msl);

    let target = assert_some!(target_from_pflaa(&pflaa(), ownship_position, None));
    assert_none!(target.altitude_msl);
}

#[test]
fn replaces_a_target_and_resets_its_stale_state() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let original = target(1);
    let id = original.id;
    state.observe(
        original,
        Timestamp::from_millis(0),
        Uncorrected,
        &mut changes,
    );
    let stale = state.expire(Timestamp::from_millis(5_000));
    assert!(stale.upserts[&id].target.stale);

    let mut replacement = target(1);
    replacement.position = GeoLatLon::from_degrees(51.0, 7.0);
    replacement.altitude_msl = None;
    replacement.traffic_type = TrafficType::TowPlane;
    replacement.track = None;
    replacement.alarm_level = TrafficAlarmLevel::Urgent;
    let at = Timestamp::from_millis(6_000);
    state.observe(replacement, at, Uncorrected, &mut changes);

    assert_eq!(changes.upserts[&id].target, replacement);
    assert!(!changes.upserts[&id].target.stale);
}

#[test]
fn keeps_a_target_fresh_before_the_stale_boundary() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let target = target(1);
    state.observe(target, Timestamp::from_millis(0), Uncorrected, &mut changes);

    let expired = state.expire(Timestamp::from_millis(4_999));

    assert!(expired.upserts.is_empty());
    assert!(expired.removed.is_empty());
    assert_eq!(state.snapshot(), vec![target]);
}

#[test]
fn identical_observation_refreshes_the_position_age_and_the_stale_deadline() {
    let mut state = TrafficState::default();
    let target = target(1);
    state.observe(
        target,
        Timestamp::from_millis(0),
        Uncorrected,
        &mut TrafficChanges::default(),
    );

    let mut changes = TrafficChanges::default();
    state.observe(
        target,
        Timestamp::from_millis(1_000),
        Uncorrected,
        &mut changes,
    );

    assert!(changes.upserts.contains_key(&target.id));
    assert!(changes.removed.is_empty());
    let fresh = state.expire(Timestamp::from_millis(5_999));
    assert!(fresh.upserts.is_empty());
    let stale = state.expire(Timestamp::from_millis(6_000));
    assert!(stale.upserts[&target.id].target.stale);
}

#[test]
fn an_older_observation_does_not_replace_or_refresh_a_target() {
    let mut state = TrafficState::default();
    let current = target(1);
    state.observe(
        current,
        Timestamp::from_millis(2_000),
        Uncorrected,
        &mut TrafficChanges::default(),
    );

    let mut older = current;
    older.position = GeoLatLon::from_degrees(51.0, 7.0);
    let mut changes = TrafficChanges::default();
    state.observe(
        older,
        Timestamp::from_millis(1_000),
        Uncorrected,
        &mut changes,
    );

    assert_eq!(state.snapshot(), vec![current]);
    assert!(changes.upserts.is_empty());
    assert!(changes.removed.is_empty());
    let stale = state.expire(Timestamp::from_millis(7_000));
    assert!(stale.upserts[&current.id].target.stale);
}

#[test]
fn marks_and_removes_targets_at_exact_boundaries() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let target = target(1);
    state.observe(target, Timestamp::from_millis(0), Uncorrected, &mut changes);
    assert!(!changes.upserts[&target.id].target.stale);

    let stale = state.expire(Timestamp::from_millis(5_000));
    assert!(stale.upserts[&target.id].target.stale);
    assert!(stale.removed.is_empty());

    let repeated_stale = state.expire(Timestamp::from_millis(6_000));
    assert!(repeated_stale.upserts.is_empty());
    assert!(repeated_stale.removed.is_empty());

    let retained = state.expire(Timestamp::from_millis(3_599_999));
    assert_some_eq!(retained.upserts[&target.id].old_minutes, 59);
    assert!(retained.removed.is_empty());
    assert_eq!(state.snapshot().len(), 1);

    let removed = state.expire(Timestamp::from_millis(3_600_000));
    assert!(removed.upserts.is_empty());
    assert_eq!(
        removed.removed.into_iter().collect::<Vec<_>>(),
        vec![target.id]
    );
    assert!(state.snapshot().is_empty());
}

#[test]
fn removal_wins_when_the_first_tick_crosses_all_boundaries() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let target = target(1);
    state.observe(target, Timestamp::from_millis(0), Uncorrected, &mut changes);

    let expired = state.expire(Timestamp::from_millis(3_600_000));

    assert!(expired.upserts.is_empty());
    assert_eq!(
        expired.removed.into_iter().collect::<Vec<_>>(),
        vec![target.id]
    );
}

#[test]
fn orders_snapshots_and_deltas_by_target_id() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    for value in [3, 1, 2] {
        state.observe(
            target(value),
            Timestamp::from_millis(0),
            Uncorrected,
            &mut changes,
        );
    }

    let snapshot_ids = state
        .snapshot()
        .into_iter()
        .map(|target| target.id.value)
        .collect::<Vec<_>>();
    let upsert_ids = changes
        .upserts
        .keys()
        .map(|id| id.value)
        .collect::<Vec<_>>();
    assert_eq!(snapshot_ids, vec![1, 2, 3]);
    assert_eq!(upsert_ids, vec![1, 2, 3]);

    let expired = state.expire(Timestamp::from_millis(3_600_000));
    let removed_ids = expired
        .removed
        .into_iter()
        .map(|id| id.value)
        .collect::<Vec<_>>();
    assert_eq!(removed_ids, vec![1, 2, 3]);
}

#[test]
fn projects_ordered_and_mutually_exclusive_traffic_deltas() {
    let state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let stored = |value| StoredTrafficTarget {
        target: target(value),
        observed_at: Timestamp::default(),
        position_epoch: None,
        position_observed_at: Timestamp::default(),
        position_delay: Duration::ZERO,
        altitude_source_changes: 0,
        ogn_utc: None,
        old_minutes: None,
    };
    changes.upsert(stored(3));
    changes.upsert(stored(1));
    changes.upsert(stored(2));
    changes.remove(target(2).id);
    changes.upsert(stored(2));
    changes.remove(target(4).id);

    let delta = assert_some!(state.published_delta(
        changes,
        &FlarmnetDatabase::default(),
        Timestamp::default()
    ));
    let upsert_ids = delta
        .upserts
        .into_iter()
        .map(|target| target.id)
        .collect::<Vec<_>>();

    assert_eq!(upsert_ids, vec!["000001", "000002", "000003"]);
    assert_eq!(delta.removed, vec!["000004"]);
}

#[test]
fn converts_target_ids_to_text_and_back() {
    for (id, expected) in [
        (
            TrafficTargetId::new(TrafficTargetIdType::Random, 0x000001),
            "random:000001",
        ),
        (
            TrafficTargetId::new(TrafficTargetIdType::Address, 0x000123),
            "000123",
        ),
        (
            TrafficTargetId::new(TrafficTargetIdType::Other(7), 0x000123),
            "other:7:000123",
        ),
    ] {
        assert_eq!(id.to_string(), expected);
        assert_ok_eq!(TrafficTargetId::try_from(expected.to_owned()), id);
    }
    for invalid in [
        "",
        "12345",
        "12345G",
        ":000123",
        "flarm:000123",
        "other:000123",
    ] {
        assert_err!(TrafficTargetId::try_from(invalid.to_owned()));
    }
}

#[test]
fn flarmnet_does_not_match_random_and_other_ids() {
    let json = br#"[{"flarm_id":"ABC123","call_sign":"EL"}]"#;
    let database = assert_ok!(FlarmnetDatabase::from_json(json));
    let competition_id = |id_type, value| {
        let id = TrafficTargetId::new(id_type, value);
        let identity = TrafficState::default().identity(id, &database);
        identity.competition_id
    };
    assert_some_eq!(competition_id(TrafficTargetIdType::Address, 0xABC123), "EL");
    assert_none!(competition_id(TrafficTargetIdType::Random, 0xABC123));
    assert_none!(competition_id(TrafficTargetIdType::Other(4), 0xABC123));
    assert_none!(competition_id(TrafficTargetIdType::Address, 1));
}

#[test]
fn wind_compensation_requires_nearby_targets_with_known_geometry() {
    let mut report = pflaa();
    report.relative_north = Some(Length::from_meters(6000.));
    report.relative_east = Some(Length::from_meters(8000.));
    for height in [-1500., 1500.] {
        report.relative_vertical = Some(Length::from_meters(height));
        assert!(within_wind_range(&report));
    }
    for height in [-1500.01, 1500.01] {
        report.relative_vertical = Some(Length::from_meters(height));
        assert!(!within_wind_range(&report));
    }
    report.relative_vertical = Some(Length::ZERO);
    report.relative_east = Some(Length::from_meters(8000.01));
    assert!(!within_wind_range(&report));
    report.relative_east = None;
    assert!(!within_wind_range(&report));
    report.relative_east = Some(Length::ZERO);
    report.relative_vertical = None;
    assert!(!within_wind_range(&report));
}

#[test]
fn advancing_position_epoch_uses_the_last_accepted_position() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let original = target(1);
    let source = ExternalDeviceId(1);
    state.observe(
        original,
        Timestamp::from_millis(0),
        Aligned { source, epoch: 10 },
        &mut changes,
    );
    let mut revision = original;
    revision.position = original
        .position
        .destination(Angle::from_degrees(90.), Length::from_meters(40.));
    state.observe(
        revision,
        Timestamp::from_millis(100),
        Aligned { source, epoch: 10 },
        &mut changes,
    );
    let mut next = original;
    next.position = original
        .position
        .destination(Angle::ZERO, Length::from_meters(40.));
    state.observe(
        next,
        Timestamp::from_millis(1_000),
        Aligned { source, epoch: 11 },
        &mut changes,
    );
    assert_eq!(state.snapshot()[0].position, next.position);
    assert_some_eq!(
        state.snapshot()[0].track,
        original.position.bearing(next.position)
    );
}

#[test]
fn position_epochs_do_not_cross_clock_source_or_expiry_resets() {
    for reset in ["rewind", "source", "connection", "setting", "expiry"] {
        let mut state = TrafficState::default();
        let mut changes = TrafficChanges::default();
        let original = target(1);
        let source = ExternalDeviceId(1);
        state.observe(
            original,
            Timestamp::from_millis(0),
            Aligned { source, epoch: 10 },
            &mut changes,
        );
        let epoch = match reset {
            "rewind" => Aligned { source, epoch: 9 },
            "source" => Aligned {
                source: ExternalDeviceId(2),
                epoch: 10,
            },
            "connection" => {
                state.reset_position_epochs(Some(source));
                Aligned { source, epoch: 10 }
            }
            "setting" => {
                state.reset_position_epochs(None);
                Aligned { source, epoch: 10 }
            }
            _ => {
                state.expire(Timestamp::from_millis(60_000));
                Aligned { source, epoch: 10 }
            }
        };
        let mut next = original;
        next.position = original
            .position
            .destination(Angle::ZERO, Length::from_meters(40.));
        state.observe(next, Timestamp::from_millis(61_000), epoch, &mut changes);
        assert_eq!(state.snapshot(), vec![next]);
    }
}

#[test]
fn missing_reference_reports_do_not_extend_the_position_hold() {
    let mut state = TrafficState::default();
    let mut changes = TrafficChanges::default();
    let original = target(1);
    let source = ExternalDeviceId(1);
    let reference = Aligned { source, epoch: 10 };
    state.observe(original, Timestamp::from_millis(0), reference, &mut changes);
    let mut next = original;
    next.position = original
        .position
        .destination(Angle::ZERO, Length::from_meters(100.));
    let missing = Unavailable { source };
    for millis in [1_000, 1_999] {
        state.observe(next, Timestamp::from_millis(millis), missing, &mut changes);
        assert_eq!(state.snapshot()[0].position, original.position);
    }
    state.observe(next, Timestamp::from_millis(2_000), missing, &mut changes);
    assert_eq!(state.snapshot()[0].position, next.position);
}
