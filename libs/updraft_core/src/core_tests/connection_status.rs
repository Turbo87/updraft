use super::super::*;
use super::support::*;
use crate::SetExternalDeviceEnabled;
use crate::connection::ConnectionState::{Connected, Connecting, Disconnected};
use crate::connection_status::ConnectionStatus::{
    self, NoData, NotConnected, ReceivingData, UnreadableData,
};
use claims::{assert_none, assert_some_eq};

/// The bytes of a receiver with a wrong baud rate. They contain a sentence of an unknown type,
/// because the parser also accepts sentences without a checksum.
const NOISE: &[u8] = b"\x86\xe6\x1e$\x98\x06f\xe0\r\x9e\x18";

fn tick(core: &mut Core, millis: u64) -> Vec<Effect> {
    core.apply(Tick, at(millis)).effects
}

/// Returns the status of the first device that a tick publishes.
fn published_status(core: &mut Core, millis: u64) -> Option<ConnectionStatus> {
    tick(core, millis).into_iter().find_map(|effect| {
        let Effect::Emit(Topic::ExternalDevices(devices)) = effect else {
            return None;
        };
        Some(devices[0].connection_status)
    })
}

fn current_status(core: &Core) -> ConnectionStatus {
    core.external_devices.published_devices()[0].connection_status
}

#[test]
fn known_sentence_changes_only_the_published_status() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    core.apply(
        Bytes::new(device_id, b"$PFLAU,0,1,0,1,0,,0,,,\r\n"),
        at(100),
    );

    assert_eq!(current_status(&core), NotConnected);
    assert_eq!(
        tick(&mut core, 100),
        [Effect::emit(core.external_devices.as_topic())]
    );
    assert_eq!(current_status(&core), ReceivingData);
    assert_eq!(tick(&mut core, 200), []);
}

#[test]
fn each_device_has_its_own_status() {
    let (mut core, first, second) = core_with_two_external_devices();
    core.apply(ConnectionChanged::new(second, Connected), at(0));
    core.apply(ConnectionChanged::new(first, Connected), at(0));
    core.apply(Bytes::new(first, RMC), at(0));

    assert_some_eq!(published_status(&mut core, 0), ReceivingData);

    let devices = core.external_devices.published_devices();
    assert_eq!(devices[1].connection_status, NotConnected);
}

#[test]
fn unknown_sentences_beside_a_known_sentence_do_not_change_the_status() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    let bytes = [b"$PXXXX,1\r\n", RMC, b"$PXXXX,2\r\n"].concat();
    core.apply(Bytes::new(device_id, bytes), at(0));

    assert_some_eq!(published_status(&mut core, 0), ReceivingData);
}

#[test]
fn sentences_with_gaps_below_the_limit_keep_the_status() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    core.apply(Bytes::new(device_id, RMC), at(0));
    assert_some_eq!(published_status(&mut core, 0), ReceivingData);

    assert_none!(published_status(&mut core, 4_999));
    core.apply(Bytes::new(device_id, RMC), at(4_999));
    assert_none!(published_status(&mut core, 9_998));
}

#[test]
fn silent_device_has_no_data_after_the_limit() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(1_000));

    assert_none!(published_status(&mut core, 5_999));
    assert_some_eq!(published_status(&mut core, 6_000), NoData);
}

#[test]
fn noise_is_unreadable_data() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    for second in 0..5 {
        core.apply(Bytes::new(device_id, NOISE), at(second * 1_000));
        assert_none!(published_status(&mut core, second * 1_000));
    }

    assert_some_eq!(published_status(&mut core, 5_000), UnreadableData);

    core.apply(Bytes::new(device_id, b"\r\n"), at(5_100));
    core.apply(Bytes::new(device_id, RMC), at(5_200));
    assert_some_eq!(published_status(&mut core, 5_200), ReceivingData);
}

#[test]
fn device_that_stops_within_a_sentence_has_no_data() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    core.apply(Bytes::new(device_id, RMC), at(10_000));
    core.apply(Bytes::new(device_id, &GGA[..20]), at(10_900));
    assert_some_eq!(published_status(&mut core, 10_900), ReceivingData);

    assert_none!(published_status(&mut core, 14_999));
    assert_some_eq!(published_status(&mut core, 15_000), NoData);
}

#[test]
fn lost_connection_removes_the_data_status() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    assert_some_eq!(published_status(&mut core, 5_000), NoData);

    core.apply(ConnectionChanged::new(device_id, Disconnected), at(6_000));
    assert_some_eq!(published_status(&mut core, 6_000), NotConnected);
}

#[test]
fn retries_do_not_change_the_status() {
    let (mut core, device_id) = core_with_external_device();
    // The device accepts each connection and closes it at once.
    for second in 0..30 {
        let millis = second * 1_000;
        for (offset, state) in [(0, Connecting), (100, Connected), (200, Disconnected)] {
            core.apply(
                ConnectionChanged::new(device_id, state),
                at(millis + offset),
            );
            assert_none!(published_status(&mut core, millis + offset));
        }
    }
}

#[test]
fn short_reconnect_keeps_receiving_data() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    core.apply(Bytes::new(device_id, RMC), at(0));
    assert_some_eq!(published_status(&mut core, 0), ReceivingData);

    core.apply(ConnectionChanged::new(device_id, Disconnected), at(100));
    assert_none!(published_status(&mut core, 100));
    core.apply(ConnectionChanged::new(device_id, Connected), at(1_000));
    core.apply(Bytes::new(device_id, RMC), at(1_100));
    assert_none!(published_status(&mut core, 6_099));

    core.apply(ConnectionChanged::new(device_id, Disconnected), at(6_099));
    assert_some_eq!(published_status(&mut core, 6_100), NotConnected);
}

#[test]
fn disabled_device_is_not_connected() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(ConnectionChanged::new(device_id, Connected), at(0));
    core.apply(Bytes::new(device_id, RMC), at(0));
    assert_some_eq!(published_status(&mut core, 0), ReceivingData);

    core.apply(SetExternalDeviceEnabled::disabled(device_id), at(100));

    assert_eq!(current_status(&core), NotConnected);
    assert_none!(published_status(&mut core, 200));
}
