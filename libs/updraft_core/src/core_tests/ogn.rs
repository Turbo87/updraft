use super::super::*;
use super::support::*;
use crate::traffic::{PublishedTrafficTarget, TrafficAlarmLevel, TrafficSource, TrafficType};
use crate::{
    CopySetup, NavigationTarget, OgnReport, OgnTraffic, PinTarget, ReceivedValue,
    ReceivedValueSource, ReplaceFlarmnetDatabase, RestoreRecentTargets, SetNavigationTarget,
    UnpinTarget,
};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
use std::sync::Arc;
use updraft_flarmnet::FlarmnetDatabase;
use updraft_geo::LatLon;
use updraft_units::Angle;

/// The server time at the monotonic time 0.
const SERVER_UTC: i64 = 1_797_626_700_000;

/// Returns a report for the target `ABC123` from `seconds` after `SERVER_UTC`.
pub(super) fn report(seconds: i64, altitude_meters: f64) -> OgnReport {
    OgnReport {
        radio_id: assert_ok!("ABC123".parse()),
        name: Some("AB".into()),
        utc: UtcInstant::from_unix_milliseconds(SERVER_UTC + seconds * 1_000),
        position: LatLon::from_degrees(50. + seconds as f64 / 1_000., 7.),
        altitude_msl: MslAltitude::new(Length::from_meters(altitude_meters)),
        track: Angle::from_degrees(-90.),
        climb: Speed::from_meters_per_second(1.5),
    }
}

/// Applies a server response `seconds` after the start.
pub(super) fn receive(core: &mut Core, seconds: i64, reports: Vec<OgnReport>) -> Vec<Effect> {
    let server_utc = UtcInstant::from_unix_milliseconds(SERVER_UTC + seconds * 1_000);
    let input = OgnTraffic {
        server_utc,
        reports,
    };
    core.apply(input, at(seconds as u64 * 1_000)).effects
}

fn target(core: &Core) -> PublishedTrafficTarget {
    let targets = traffic_snapshot(core);
    assert_eq!(targets.len(), 1);
    targets[0].clone()
}

/// Returns the source of the target `ABC123` and its latitude in millidegrees.
fn source(core: &Core) -> (TrafficSource, f64) {
    let target = target(core);
    let latitude = target.position.latitude_degrees * 1_000.;
    (target.source, latitude.round())
}

/// Returns a core with a direct report for the target `ABC123` at the time 0.
fn core_with_direct_target() -> (Core, ExternalDeviceId) {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, GGA), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A_REPLACEMENT), at(0));
    (core, device_id)
}

#[test]
fn publishes_a_new_ogn_target_with_the_age_on_the_server_clock() {
    let mut core = Core::new(SettingsSnapshot::default());

    let effects = receive(&mut core, 10, vec![report(6, 1_200.)]);

    let upserts = &traffic_delta(&effects).upserts;
    assert_eq!(*upserts, [target(&core)]);
    insta::assert_json_snapshot!(upserts[0]);
}

#[test]
fn the_age_is_correct_for_a_position_from_before_the_start() {
    let mut core = Core::new(SettingsSnapshot::default());

    receive(&mut core, 1, vec![report(-299, 1_200.)]);
    let old = target(&core);
    assert_eq!(
        (old.position_age_seconds, old.stale, old.old),
        (300, true, true)
    );
    core.apply(Tick, at(62_000));
    assert_eq!(target(&core).position_age_seconds, 361);

    let mut core = Core::new(SettingsSnapshot::default());
    receive(&mut core, 1, vec![report(-3_599, 1_200.)]);
    assert!(traffic_snapshot(&core).is_empty());
}

#[test]
fn the_position_time_is_on_the_core_clock_for_both_sources() {
    let (mut core, device_id) = core_with_direct_target();
    assert_eq!(target(&core).position_time_milliseconds, 0);

    receive(&mut core, 10, vec![report(6, 1_200.)]);
    assert_eq!(target(&core).position_time_milliseconds, 6_000);

    core.apply(Bytes::new(device_id, GGA), at(11_000));
    core.apply(Bytes::new(device_id, PFLAA_A), at(11_000));
    assert_eq!(target(&core).position_time_milliseconds, 11_000);
    core.apply(Tick, at(16_000));
    assert!(target(&core).stale);
    assert_eq!(target(&core).position_time_milliseconds, 11_000);

    let mut core = Core::new(SettingsSnapshot::default());
    receive(&mut core, 1, vec![report(-299, 1_200.)]);
    assert_eq!(target(&core).position_time_milliseconds, -299_000);
}

#[test]
fn an_ogn_target_becomes_stale_only_when_it_is_old() {
    let mut core = Core::new(SettingsSnapshot::default());
    receive(&mut core, 10, vec![report(6, 1_200.)]);

    core.apply(Tick, at(65_999));
    assert!(!target(&core).stale);
    core.apply(Tick, at(66_000));
    assert!(target(&core).stale);
    assert!(target(&core).old);
    core.apply(Tick, at(3_606_000));
    assert!(traffic_snapshot(&core).is_empty());
}

#[test]
fn ogn_takes_over_only_from_a_stale_direct_target_with_a_newer_position() {
    let (mut core, device_id) = core_with_direct_target();
    let direct = source(&core);
    assert_eq!(direct.0, TrafficSource::Direct);
    assert_eq!(target(&core).alarm_level, TrafficAlarmLevel::Important);
    assert_some_eq!(target(&core).ground_speed_meters_per_second, 30.);

    receive(&mut core, 4, vec![report(3, 1_200.)]);
    assert_eq!(source(&core), direct);

    receive(&mut core, 7, vec![report(-1, 1_200.)]);
    assert_eq!(source(&core), direct);

    receive(&mut core, 8, vec![report(6, 1_200.)]);
    assert_eq!(source(&core), (TrafficSource::Ogn, 50_006.));
    let ogn = target(&core);
    assert_eq!(ogn.alarm_level, TrafficAlarmLevel::None);
    assert_eq!(ogn.traffic_type, TrafficType::Glider);
    assert_some_eq!(ogn.altitude_msl_meters, 1_200.);
    assert_some_eq!(ogn.track_degrees, 270.);
    assert_none!(ogn.ground_speed_meters_per_second);

    core.apply(Bytes::new(device_id, PFLAA_A_MISSING_EAST), at(9_000));
    assert_eq!(source(&core).0, TrafficSource::Ogn);
    core.apply(Bytes::new(device_id, PFLAA_A_REPLACEMENT), at(10_000));
    assert_eq!(source(&core), direct);
}

#[test]
fn ogn_keeps_a_known_aircraft_type_and_replaces_an_unknown_one_with_a_glider() {
    let tow_plane: &[u8] = b"$PFLAA,0,1000,200,50,1,ABC123,90,0,25,0,2,0\r\n";
    let unknown: &[u8] = b"$PFLAA,0,1000,200,50,1,ABC123,90,0,25,0,0,0\r\n";
    for (direct, expected) in [
        (tow_plane, TrafficType::TowPlane),
        (unknown, TrafficType::Glider),
    ] {
        let (mut core, device_id) = core_with_external_device();
        core.apply(Bytes::new(device_id, RMC), at(0));
        core.apply(Bytes::new(device_id, direct), at(0));
        receive(&mut core, 8, vec![report(6, 1_200.)]);
        assert_eq!(source(&core).0, TrafficSource::Ogn);
        assert_eq!(target(&core).traffic_type, expected);
    }
}

#[test]
fn repeated_and_earlier_ogn_positions_do_not_change_a_target() {
    let mut core = Core::new(SettingsSnapshot::default());
    receive(&mut core, 10, vec![report(6, 1_200.)]);
    let published = target(&core);

    assert_eq!(receive(&mut core, 10, vec![report(6, 1_300.)]), []);
    assert_eq!(receive(&mut core, 10, vec![report(5, 1_300.)]), []);
    assert_eq!(target(&core), published);
}

#[test]
fn an_ogn_report_changes_only_the_name_of_a_fresh_direct_target() {
    let (mut core, _) = core_with_direct_target();
    let mut expected = target(&core);
    expected.identity.competition_id = Some("AB".into());
    expected.received.competition_id = Some(ReceivedValue {
        text: "AB".into(),
        source: ReceivedValueSource::Ogn,
    });
    expected.position_age_seconds = 4;

    let effects = receive(&mut core, 4, vec![report(3, 1_200.)]);
    assert_eq!(traffic_delta(&effects).upserts, [expected]);
    assert_eq!(receive(&mut core, 4, vec![report(4, 1_200.)]), []);

    core.apply(Tick, at(5_000));
    assert!(target(&core).stale);
}

#[test]
fn the_last_ogn_report_sets_the_name_also_without_a_newer_position() {
    let mut core = Core::new(SettingsSnapshot::default());
    for (seconds, name, expected) in [
        (6, Some("AB"), Some("AB")),
        (6, Some("CD"), Some("CD")),
        (5, Some("EF"), Some("EF")),
        (5, None, None),
        (8, Some("GH"), Some("GH")),
        (-3_590, Some("IJ"), Some("GH")),
    ] {
        let mut report = report(seconds, 1_200.);
        report.name = name.map(Into::into);
        receive(&mut core, 10, vec![report]);
        assert_eq!(target(&core).identity.competition_id.as_deref(), expected);
    }
}

#[test]
fn turning_ogn_off_publishes_a_direct_target_without_its_ogn_name() {
    let (mut core, device_id) = core_with_direct_target();
    receive(&mut core, 8, vec![report(6, 1_200.)]);
    core.apply(Bytes::new(device_id, PFLAA_A_REPLACEMENT), at(8_000));
    assert_eq!(target(&core).source, TrafficSource::Direct);
    assert_some_eq!(target(&core).identity.competition_id, "AB");

    let disable = ChangeSetting::OgnTraffic { enabled: false };
    let effects = core.apply(disable, at(9_000)).effects;
    assert_none!(target(&core).identity.competition_id);
    assert_eq!(traffic_delta(&effects).upserts, [target(&core)]);
}

#[test]
fn ogn_climb_is_reported_until_the_first_average_of_ogn_altitudes() {
    let (mut core, device_id) = core_with_direct_target();
    core.apply(Bytes::new(device_id, GGA), at(1_000));
    core.apply(Bytes::new(device_id, PFLAA_A), at(1_000));
    assert_some!(target(&core).climb);
    let average = |core: &Core| assert_some!(target(core).climb).average_20s;

    receive(&mut core, 8, vec![report(6, 1_200.)]);
    assert_eq!(average(&core), Speed::from_meters_per_second(1.5));
    receive(&mut core, 11, vec![report(10, 1_212.)]);
    assert_eq!(average(&core), Speed::from_meters_per_second(3.));

    // The first direct report after the WeGlide Live reports starts new averages.
    core.apply(Bytes::new(device_id, GGA), at(12_000));
    core.apply(Bytes::new(device_id, PFLAA_A), at(12_000));
    assert_none!(target(&core).climb);
}

#[test]
fn counts_each_change_between_direct_and_ogn_altitudes() {
    let (mut core, device_id) = core_with_direct_target();
    core.apply(Bytes::new(device_id, PFLAA_A), at(1_000));
    assert_eq!(target(&core).altitude_source_changes, 0);

    receive(&mut core, 8, vec![report(6, 1_200.)]);
    assert_eq!(target(&core).altitude_source_changes, 1);
    receive(&mut core, 11, vec![report(10, 1_212.)]);
    assert_eq!(target(&core).altitude_source_changes, 1);

    core.apply(Bytes::new(device_id, GGA), at(12_000));
    core.apply(Bytes::new(device_id, PFLAA_A), at(12_000));
    assert_eq!(target(&core).altitude_source_changes, 2);
}

#[test]
fn navigation_follows_an_ogn_target_and_uses_its_name_and_its_age() {
    let mut core = Core::new(SettingsSnapshot::default());
    let id = assert_ok!(TrafficTargetId::try_from("ABC123".to_owned()));
    let target = SetNavigationTarget(Some(NavigationTarget::Traffic { id }));
    assert_ok!(core.apply(target, at(0)).response);
    let traffic = |core: &Core| assert_some!(assert_some!(core.navigation()).traffic);

    receive(&mut core, 10, vec![report(2, 1_200.)]);
    let current = traffic(&core);
    assert_eq!((current.age_seconds, current.stale), (8, false));
    assert_some_eq!(assert_some!(core.navigation()).traffic_name, "AB");

    core.apply(Tick, at(62_000));
    assert!(traffic(&core).stale);
    assert_eq!(traffic(&core).age_seconds, 60);
}

#[test]
fn the_setting_is_on_by_default_and_turning_it_off_removes_ogn_targets() {
    let (mut core, _) = core_with_direct_target();
    let mut other = report(6, 1_200.);
    other.radio_id = assert_ok!("DD1234".parse());
    receive(&mut core, 8, vec![other.clone()]);
    assert_eq!(traffic_snapshot(&core).len(), 2);
    let change = |enabled| {
        let change = serde_json::json!({ "type": "ognTraffic", "enabled": enabled });
        assert_ok!(serde_json::from_value::<ChangeSetting>(change))
    };

    let effects = core.apply(change(false), at(9_000)).effects;
    assert_eq!(traffic_delta(&effects).removed, ["DD1234"]);
    assert_eq!(source(&core).0, TrafficSource::Direct);
    other.utc = UtcInstant::from_unix_milliseconds(SERVER_UTC + 9_000);
    assert_eq!(receive(&mut core, 10, vec![other.clone()]), []);

    core.apply(change(true), at(11_000));
    receive(&mut core, 12, vec![other]);
    assert_eq!(traffic_snapshot(&core).len(), 2);
}

/// Returns a core with navigation to the target `ABC123` and a pin of this target, before any
/// position of the target. The aircraft database has only the given record.
pub(super) fn core_with_navigation_to_traffic(
    record: serde_json::Value,
) -> (Core, ExternalDeviceId) {
    let (mut core, device_id) = core_with_external_device();
    let id = assert_ok!(TrafficTargetId::try_from("ABC123".to_owned()));
    let target = NavigationTarget::Traffic { id };
    assert_ok!(core.apply(PinTarget(target.clone()), at(0)).response);
    let navigate = SetNavigationTarget(Some(target));
    assert_ok!(core.apply(navigate, at(0)).response);

    core.apply(database(record), at(0));
    (core, device_id)
}

/// Returns an input that replaces the aircraft database with one that has only the given record.
pub(super) fn database(record: serde_json::Value) -> ReplaceFlarmnetDatabase {
    let json = serde_json::json!([record]).to_string();
    let database = assert_ok!(FlarmnetDatabase::from_json(json.as_bytes()));
    ReplaceFlarmnetDatabase(Arc::new(database))
}

/// Returns the name of the navigation target, which must also be the name of its pin.
pub(super) fn navigation_name(core: &Core) -> Option<String> {
    let pinned = core.pinned_targets().remove(0).navigation.traffic_name;
    let current = assert_some!(core.navigation()).traffic_name;
    assert_eq!(pinned, current);
    current
}

#[test]
fn navigation_and_pins_show_the_competition_id_or_the_registration() {
    let id = serde_json::json!({ "flarm_id": "ABC123" });
    let registered = serde_json::json!({ "flarm_id": "ABC123", "registration": "D-DATA" });
    let mut complete = registered.clone();
    complete["call_sign"] = "DB".into();
    for (broadcast, record, ogn_name, expected) in [
        (PFLAM_A_REGISTRATION, &complete, Some("AB"), Some("DB")),
        (b"", &registered, Some("AB"), Some("AB")),
        (b"", &registered, None, Some("D-DATA")),
        (b"", &id, None, None),
    ] {
        let (mut core, device_id) = core_with_navigation_to_traffic(record.clone());
        core.apply(Bytes::new(device_id, broadcast), at(0));
        let mut report = report(6, 1_200.);
        report.name = ogn_name.map(Into::into);
        receive(&mut core, 8, vec![report]);
        assert_eq!(navigation_name(&core).as_deref(), expected);
    }
}

#[test]
fn navigation_to_a_target_without_a_position_uses_all_known_names() {
    let record = serde_json::json!({ "flarm_id": "ABC123", "call_sign": "DB" });
    let (mut core, device_id) = core_with_navigation_to_traffic(record);
    assert_some_eq!(navigation_name(&core), "DB");

    core.apply(Bytes::new(device_id, PFLAM_A_CALLSIGN), at(0));
    assert_some_eq!(navigation_name(&core), "XYZ");
}

#[test]
fn navigation_keeps_the_name_of_a_target_that_leaves_the_traffic() {
    let record = serde_json::json!({ "flarm_id": "ABC123" });
    let (mut core, _) = core_with_navigation_to_traffic(record);
    receive(&mut core, 10, vec![report(6, 1_200.)]);
    core.apply(Tick, at(3_606_000));
    assert!(traffic_snapshot(&core).is_empty());
    assert_some_eq!(navigation_name(&core), "AB");
}

/// Returns a core with the recent target `ABC123`, which is neither the navigation target nor a pin.
fn core_with_recent_traffic() -> (Core, ExternalDeviceId, NavigationTarget) {
    let (mut core, device_id) = core_with_external_device();
    let id = assert_ok!(TrafficTargetId::try_from("ABC123".to_owned()));
    let target = NavigationTarget::Traffic { id };
    core.apply(RestoreRecentTargets(vec![target.clone()]), at(0));
    (core, device_id, target)
}

/// Returns the name of the only recent target.
fn recent_name(core: &Core) -> Option<String> {
    assert_eq!(core.recent_targets.len(), 1);
    core.recent_targets[0].traffic_name.clone()
}

/// Returns the published name of the first recent target, or `None` if the effects do not contain
/// the recent targets.
fn published_recent_name(effects: &[Effect]) -> Option<Option<String>> {
    effects.iter().find_map(|effect| match effect {
        Effect::Emit(Topic::RecentTargets(recents)) => Some(recents[0].traffic_name.clone()),
        _ => None,
    })
}

#[test]
fn a_new_name_of_a_recent_target_publishes_the_recent_targets() {
    let (mut core, device_id, _) = core_with_recent_traffic();
    assert_none!(recent_name(&core));

    let effects = receive(&mut core, 8, vec![report(6, 1_200.)]);
    assert_some_eq!(published_recent_name(&effects), Some("AB".into()));
    let effects = receive(&mut core, 11, vec![report(9, 1_200.)]);
    assert_none!(published_recent_name(&effects));
    let mut unnamed = report(9, 1_200.);
    unnamed.name = None;
    let effects = receive(&mut core, 11, vec![unnamed]);
    assert_some_eq!(published_recent_name(&effects), None);

    let record = serde_json::json!({ "flarm_id": "ABC123", "call_sign": "DB" });
    let effects = core.apply(database(record), at(12_000)).effects;
    assert_some_eq!(published_recent_name(&effects), Some("DB".into()));

    let broadcast = Bytes::new(device_id, PFLAM_A_CALLSIGN);
    let effects = core.apply(broadcast, at(13_000)).effects;
    assert_some_eq!(published_recent_name(&effects), Some("XYZ".into()));
}

#[test]
fn a_recent_target_keeps_its_name_after_it_leaves_the_traffic() {
    let (mut core, device_id, target) = core_with_recent_traffic();
    receive(&mut core, 10, vec![report(6, 1_200.)]);
    core.apply(ChangeSetting::OgnTraffic { enabled: false }, at(11_000));
    assert!(traffic_snapshot(&core).is_empty());

    let record = serde_json::json!({ "flarm_id": "ABC123", "registration": "D-DATA" });
    core.apply(database(record), at(12_000));
    core.apply(Bytes::new(device_id, PFLAM_A_REGISTRATION), at(13_000));
    assert_some_eq!(recent_name(&core), "AB");

    let navigate = SetNavigationTarget(Some(target.clone()));
    assert_ok!(core.apply(navigate, at(14_000)).response);
    assert_ok!(core.apply(PinTarget(target), at(14_000)).response);
    assert_some_eq!(navigation_name(&core), "AB");
    assert_some_eq!(recent_name(&core), "AB");
}

#[test]
fn an_unpinned_target_has_its_name_in_the_recent_targets() {
    let mut core = Core::new(SettingsSnapshot::default());
    let id = assert_ok!(TrafficTargetId::try_from("ABC123".to_owned()));
    let pin = PinTarget(NavigationTarget::Traffic { id });
    let pins = assert_ok!(core.apply(pin, at(0)).response);
    receive(&mut core, 10, vec![report(6, 1_200.)]);

    let effects = core.apply(UnpinTarget(pins[0].id), at(11_000)).effects;
    assert_some_eq!(published_recent_name(&effects), Some("AB".into()));
}

#[test]
fn a_copy_names_the_recent_targets_only_from_the_aircraft_database() {
    let (mut core, _, _) = core_with_recent_traffic();
    receive(&mut core, 10, vec![report(6, 1_200.)]);
    let copy = core.apply(CopySetup, at(11_000)).response;
    assert_none!(recent_name(&copy));

    let record = serde_json::json!({ "flarm_id": "ABC123", "registration": "D-DATA" });
    core.apply(database(record), at(12_000));
    let copy = core.apply(CopySetup, at(13_000)).response;
    assert_some_eq!(recent_name(&copy), "D-DATA");
}
