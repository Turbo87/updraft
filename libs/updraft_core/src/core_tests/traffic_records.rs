use super::super::*;
use super::support::at;
use crate::{BuddyColor, RadioId, SetBuddyColor};
use claims::{assert_ok, assert_some};
use serde_json::json;

fn set(core: &mut Core, radio_id: &str, color: Option<BuddyColor>) -> Vec<Effect> {
    let radio_id: RadioId = assert_ok!(radio_id.parse());
    core.apply(SetBuddyColor { radio_id, color }, at(0)).effects
}

/// Returns the records that the effects publish and store.
#[track_caller]
fn published_and_persisted(effects: &[Effect]) -> serde_json::Value {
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
    let green = json!({ "buddyColor": "green", "lastBuddyColor": null });

    let effects = set(&mut core, "DD1234", Some(BuddyColor::Green));
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "DD1234": green })
    );

    let effects = set(&mut core, "3E0001", Some(BuddyColor::Blue));
    let blue = json!({ "buddyColor": "blue", "lastBuddyColor": null });
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "3E0001": blue, "DD1234": green })
    );

    let effects = set(&mut core, "3E0001", None);
    let removed = json!({ "buddyColor": null, "lastBuddyColor": "blue" });
    assert_eq!(
        published_and_persisted(&effects),
        json!({ "3E0001": removed, "DD1234": green })
    );

    let effects = set(&mut core, "3E0001", Some(BuddyColor::Yellow));
    let yellow = json!({ "buddyColor": "yellow", "lastBuddyColor": null });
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
