use super::super::*;
use super::ogn::{core_with_navigation_to_traffic, database, navigation_name, receive, report};
use super::support::*;
use crate::{
    BuddyColor, ChangeSetting, EnteredValues, GetEnteredChanges, RadioId, SetBuddyColor,
    SetEnteredValues, TrafficRecord,
};
use claims::{assert_ok, assert_some, assert_some_eq};
use serde_json::{Value, json};

fn set(core: &mut Core, radio_id: &str, color: Option<BuddyColor>) -> Vec<Effect> {
    let radio_id: RadioId = assert_ok!(radio_id.parse());
    core.apply(SetBuddyColor { radio_id, color }, at(0)).effects
}

/// Stores the values as the shell does it after an edit in this core.
fn enter(core: &mut Core, values: Value) -> Vec<Effect> {
    let radio_id: RadioId = assert_ok!("ABC123".parse());
    let values: EnteredValues = assert_ok!(serde_json::from_value(values));
    let changes = GetEnteredChanges { radio_id, values };
    let values = core.apply(changes, at(0)).response;
    core.apply(SetEnteredValues { radio_id, values }, at(0))
        .effects
}

/// Returns a serialized record with these fields. All others have no value.
fn record(fields: Value) -> Value {
    let record: TrafficRecord = assert_ok!(serde_json::from_value(fields));
    assert_ok!(serde_json::to_value(record))
}

/// Returns the records that the effects publish and store.
#[track_caller]
fn published_and_persisted(effects: &[Effect]) -> Value {
    let persisted = effects.iter().find_map(|effect| match effect {
        Effect::PersistTrafficRecords(records) => Some(records.clone()),
        _ => None,
    });
    let persisted = assert_some!(persisted);
    assert!(effects.contains(&Effect::emit(Topic::TrafficRecords(persisted.clone()))));
    assert_ok!(serde_json::to_value(persisted))
}

#[test]
fn removed_buddy_keeps_its_last_color() {
    let mut core = Core::new(SettingsSnapshot::default());
    let green = record(json!({ "buddyColor": "green" }));

    let effects = set(&mut core, "DD1234", Some(BuddyColor::Green));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "DD1234": green })
    );

    let effects = set(&mut core, "3E0001", Some(BuddyColor::Blue));
    let blue = record(json!({ "buddyColor": "blue" }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "3E0001": blue, "DD1234": green })
    );

    let effects = set(&mut core, "3E0001", None);
    let removed = record(json!({ "lastBuddyColor": "blue" }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "3E0001": removed, "DD1234": green })
    );

    let effects = set(&mut core, "3E0001", Some(BuddyColor::Yellow));
    let yellow = record(json!({ "buddyColor": "yellow" }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "3E0001": yellow, "DD1234": green })
    );
}

#[test]
fn equal_buddy_color_changes_nothing() {
    let mut core = Core::new(SettingsSnapshot::default());
    assert_eq!(set(&mut core, "DD1234", None), []);

    set(&mut core, "DD1234", Some(BuddyColor::Green));
    assert_eq!(set(&mut core, "DD1234", Some(BuddyColor::Green)), []);

    set(&mut core, "DD1234", None);
    assert_eq!(set(&mut core, "DD1234", None), []);
}

#[test]
fn entered_values_replace_the_values_from_all_sources_until_the_pilot_removes_them() {
    let aircraft = json!({
        "flarm_id": "ABC123",
        "call_sign": "DB",
        "registration": "D-DATA",
        "plane_type": "LS 8",
        "frequency": "123.500",
    });
    let (mut core, device_id) = core_with_navigation_to_traffic(aircraft);
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(0));
    core.apply(Bytes::new(device_id, PFLAM_A_PILOT_NAME), at(0));
    receive(&mut core, 0, vec![report(0, 1_200.)]);
    let received = traffic_snapshot(&core).remove(0);

    let values = json!({
        "competitionId": "TOW1",
        "registration": "ABC",
        "pilot": "Example Pilot",
        "aircraftModel": "ASK 21",
        "frequency": "122.205",
        "note": "Flies on Saturdays",
    });
    let effects = enter(&mut core, values.clone());

    let stored = record(json!({ "entered": values }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "ABC123": stored })
    );
    let target = &traffic_delta(&effects).upserts[0];
    insta::assert_json_snapshot!(target.identity, @r#"
    {
      "competitionId": "TOW1",
      "registration": "ABC",
      "pilot": "Example Pilot",
      "aircraftModel": "ASK 21",
      "frequency": "122.205"
    }
    "#);
    assert_eq!(target.received, received.received);
    assert_eq!(traffic_snapshot(&core)[0], *target);
    assert_some_eq!(navigation_name(&core), "TOW1");
    assert_some_eq!(&core.recent_targets[0].traffic_name, "TOW1");

    let effects = enter(&mut core, json!({}));

    assert_eq!(published_and_persisted(&effects), json!({}));
    assert_eq!(traffic_delta(&effects).upserts, [received]);
    assert_some_eq!(navigation_name(&core), "DB");
    assert_some_eq!(&core.recent_targets[0].traffic_name, "DB");
}

#[test]
fn an_edit_renames_the_navigation_to_a_target_that_left_the_traffic() {
    let aircraft = json!({ "flarm_id": "ABC123", "registration": "D-DATA" });
    let (mut core, _) = core_with_navigation_to_traffic(aircraft);
    receive(&mut core, 0, vec![report(0, 1_200.)]);
    core.apply(ChangeSetting::OgnTraffic { enabled: false }, at(0));
    assert!(traffic_snapshot(&core).is_empty());
    assert_some_eq!(navigation_name(&core), "AB");

    enter(&mut core, json!({ "competitionId": "XY" }));
    assert_some_eq!(navigation_name(&core), "XY");
    assert_some_eq!(&core.recent_targets[0].traffic_name, "XY");

    enter(&mut core, json!({ "note": "Tow pilot" }));
    assert_some_eq!(navigation_name(&core), "AB");
    assert_some_eq!(&core.recent_targets[0].traffic_name, "AB");
}

#[test]
fn a_new_database_changes_only_the_values_that_the_pilot_did_not_enter() {
    let aircraft = |id, registration| json!({ "flarm_id": "ABC123", "call_sign": id, "registration": registration });
    let (mut core, _) = core_with_navigation_to_traffic(aircraft("DB", "D-DATA"));
    receive(&mut core, 0, vec![report(0, 1_200.)]);
    enter(&mut core, json!({ "competitionId": "XY" }));
    let names = |core: &Core| {
        let target = traffic_snapshot(core).remove(0);
        let received = assert_some!(target.received.competition_id).text;
        let identity = target.identity;
        [
            identity.competition_id,
            identity.registration,
            Some(received),
        ]
        .map(Option::unwrap)
    };
    assert_eq!(names(&core), ["XY", "D-DATA", "DB"]);

    // An entered value stays when the received value becomes equal, because it can change again.
    core.apply(database(aircraft("XY", "D-TEST")), at(1_000));
    assert_eq!(names(&core), ["XY", "D-TEST", "XY"]);
    core.apply(database(aircraft("CD", "D-TEST")), at(2_000));
    assert_eq!(names(&core), ["XY", "D-TEST", "CD"]);
}

#[test]
fn a_value_that_is_equal_to_the_received_one_is_not_stored() {
    let aircraft = json!({
        "flarm_id": "ABC123",
        "call_sign": "DB",
        "registration": "D-DATA",
        "plane_type": "LS 8",
        "frequency": "123.5",
    });
    let (mut core, device_id) = core_with_navigation_to_traffic(aircraft);
    core.apply(Bytes::new(device_id, PFLAM_A_PILOT_NAME), at(0));

    let values = json!({
        "competitionId": " DB ",
        "registration": "D-DATA",
        "pilot": "Ada Lovelace",
        "aircraftModel": "LS 8",
        "frequency": "123.500",
        "note": " ",
    });
    assert_eq!(enter(&mut core, values), []);

    let effects = enter(
        &mut core,
        json!({ "competitionId": "db", "registration": "D-DATA" }),
    );
    let stored = record(json!({ "entered": { "competitionId": "db" } }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "ABC123": stored })
    );
}

#[test]
fn an_edit_and_a_buddy_color_do_not_change_each_other() {
    let mut core = Core::new(SettingsSnapshot::default());
    let entered = json!({ "pilot": "Example Pilot" });
    set(&mut core, "ABC123", Some(BuddyColor::Green));

    let effects = enter(&mut core, entered.clone());
    let buddy = record(json!({ "buddyColor": "green", "entered": entered }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "ABC123": buddy })
    );

    let effects = set(&mut core, "ABC123", None);
    let removed = record(json!({ "lastBuddyColor": "green", "entered": entered }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "ABC123": removed })
    );

    let effects = enter(&mut core, json!({}));
    let removed = record(json!({ "lastBuddyColor": "green" }));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "ABC123": removed })
    );
}
