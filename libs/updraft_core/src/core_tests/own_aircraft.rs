use super::super::*;
use super::support::*;
use crate::{AircraftChange, ChangeAircraft, RadioId, SetExternalDeviceEnabled};
use claims::{assert_ok, assert_some_eq};
use serde_json::json;

const OWN_ICAO_ID: &[u8] = b"$PFLAL,120000ID 1 ABC123\r\n";
const OWN_RANDOM_ID: &[u8] = b"$PFLAL,120001ID 0 ABC123\r\n";
const PFLAA_A_RANDOM: &[u8] = b"$PFLAA,0,1000,200,50,0,ABC123,90,0,25,0,1,0\r\n";

/// Returns a core with the targets `ABC123` and `DEF456` from one device.
fn core_with_traffic() -> (Core, ExternalDeviceId) {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, RMC), at(0));
    core.apply(Bytes::new(device_id, PFLAA_A), at(1));
    core.apply(Bytes::new(device_id, PFLAA_B), at(1));
    (core, device_id)
}

fn change_aircraft(core: &mut Core, change: AircraftChange) -> Vec<Effect> {
    let aircraft_id = core.aircraft.active_aircraft_id();
    let change = ChangeAircraft {
        aircraft_id,
        change,
    };
    let update = core.apply(change, at(2));
    assert_ok!(update.response);
    update.effects
}

fn traffic_ids(core: &Core) -> Vec<String> {
    let targets = traffic_snapshot(core).into_iter();
    targets.map(|target| target.id).collect()
}

/// Returns the radio ID of the FLARM device in the latest external devices topic.
fn published_flarm_radio_id(effects: &[Effect]) -> Option<serde_json::Value> {
    effects.iter().rev().find_map(|effect| match effect {
        Effect::Emit(topic @ Topic::ExternalDevices(_)) => {
            let topic = assert_ok!(serde_json::to_value(topic));
            Some(topic["value"][0]["flarmRadioId"].clone())
        }
        _ => None,
    })
}

#[test]
fn radio_ids_of_the_active_aircraft_hide_traffic() {
    let (mut core, device_id) = core_with_traffic();
    let radio_id = assert_ok!(RadioId::try_from("ABC123"));

    let effects = change_aircraft(&mut core, AircraftChange::AddRadioId { radio_id });
    assert_eq!(traffic_delta(&effects).removed, ["ABC123"]);
    assert_eq!(traffic_ids(&core), ["DEF456"]);

    let mut reports = PFLAA_A_REPLACEMENT.to_vec();
    reports.extend_from_slice(PFLAA_A_RANDOM);
    let effects = core.apply(Bytes::new(device_id, reports), at(3)).effects;
    let upserts = &traffic_delta(&effects).upserts;
    let ids: Vec<_> = upserts.iter().map(|target| target.id.as_str()).collect();
    assert_eq!(ids, ["random:ABC123"]);

    let effects = change_aircraft(&mut core, AircraftChange::RemoveRadioId { radio_id });
    let upserts = &traffic_delta(&effects).upserts;
    let ids: Vec<_> = upserts.iter().map(|target| target.id.as_str()).collect();
    assert_eq!(ids, ["ABC123"]);
    assert_eq!(traffic_ids(&core), ["random:ABC123", "ABC123", "DEF456"]);
}

#[test]
fn own_id_of_a_flarm_device_hides_traffic_until_the_device_is_disabled() {
    let (mut core, device_id) = core_with_traffic();

    let effects = core
        .apply(Bytes::new(device_id, OWN_ICAO_ID), at(2))
        .effects;
    assert_some_eq!(published_flarm_radio_id(&effects), json!("ABC123"));
    assert_eq!(traffic_delta(&effects).removed, ["ABC123"]);
    assert_eq!(traffic_ids(&core), ["DEF456"]);

    let repeated = core.apply(Bytes::new(device_id, OWN_ICAO_ID), at(3));
    assert_eq!(repeated.effects, []);

    let input = SetExternalDeviceEnabled::disabled(device_id);
    let effects = core.apply(input, at(4)).effects;
    assert_some_eq!(published_flarm_radio_id(&effects), json!(null));
    assert_eq!(traffic_ids(&core), ["ABC123", "DEF456"]);
}

#[test]
fn random_own_id_hides_only_the_random_target_and_is_not_a_radio_id() {
    let (mut core, device_id) = core_with_traffic();
    core.apply(Bytes::new(device_id, PFLAA_A_RANDOM), at(2));

    core.apply(Bytes::new(device_id, OWN_RANDOM_ID), at(3));
    assert_eq!(traffic_ids(&core), ["ABC123", "DEF456"]);
    let devices = assert_ok!(serde_json::to_value(
        core.external_devices.published_devices()
    ));
    assert_eq!(devices[0]["flarmRadioId"], json!(null));
}
