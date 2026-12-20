use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;

/// One device in the Android bonded Bluetooth set.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BondedBluetoothDevice {
    pub address: String,
    pub name: Option<String>,
}

/// The current bonded Bluetooth devices or the reason they are unavailable.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase", deny_unknown_fields)]
pub enum BondedBluetoothDevices {
    Unsupported,
    PermissionDenied,
    Disabled,
    Available { devices: Vec<BondedBluetoothDevice> },
}

/// A position report from the device's own GNSS receiver.
///
/// Fielded as `Location.toFix()` fields it in
/// `libs/tauri_plugin_updraft/android/src/main/java/GpsSource.kt`, which is
/// the other half of this contract.
///
/// `deny_unknown_fields` is what makes a rename there loud. Without it a
/// renamed optional field deserializes to `None`, and because the core writes
/// only the values a fix carries, that instrument would hold its last reading
/// while the position kept moving. A frozen track beside a live position
/// reads as a working receiver. Rejecting the whole fix costs a log line
/// once a second instead.
///
/// Altitude is height above the WGS84 ellipsoid, which is what the platform
/// reports. Correcting it to mean sea level is a domain conversion and stays
/// out of the plugin.
///
/// Track, speed, and altitude are optional. A receiver can have a position
/// and time without those values. A placeholder would be indistinguishable
/// from a real reading.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fix {
    pub latitude_degrees: f64,
    pub longitude_degrees: f64,
    pub unix_time_milliseconds: i64,
    pub altitude_ellipsoid_meters: Option<f64>,
    pub track_degrees: Option<f64>,
    pub ground_speed_meters_per_second: Option<f64>,
    /// The time at which the app received the fix, in nanoseconds of the
    /// Android `CLOCK_MONOTONIC` clock.
    pub received_at_nanos: u64,
}

/// The state of the internal GPS after a session start.
///
/// `InternalGpsStatus.kt` sends it. A change of the fields must include both files.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase", deny_unknown_fields)]
pub enum InternalGpsStatus {
    Running,
    /// The pilot did not allow precise location.
    PermissionDenied,
    /// Android could not start the receiver, for example because the device has none.
    Unavailable {
        reason: String,
    },
}

/// The network that Android currently uses for the requests of the app.
///
/// `NetworkSource.kt` sends these reports. A change of the fields must include both files.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase", deny_unknown_fields)]
pub enum DefaultNetwork {
    /// The device has no default network.
    Absent,
    Present {
        /// The network is configured to reach the internet. This does not prove that it can.
        internet: bool,
        /// The last connection check of Android reached the internet.
        validated: bool,
        /// The network cannot transfer data for now, for example after a loss of the
        /// mobile signal. Always `false` before Android 9.
        suspended: bool,
        /// Android blocks the network for this app, for example to save data. Always
        /// `false` before Android 10.
        blocked: bool,
    },
}

/// One event from an Android Bluetooth SPP connection attempt.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SppEvent {
    Connected,
    Bytes {
        data: String,
        /// The time of the read, in nanoseconds of the Android
        /// `CLOCK_MONOTONIC` clock.
        received_at_nanos: u64,
    },
    Disconnected {
        error: Option<String>,
    },
}

/// Identifies one maintained Bluetooth SPP connection by its Tauri channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct SppConnectionId(u32);

impl SppConnectionId {
    pub fn from_channel(channel: &Channel) -> Self {
        Self(channel.id())
    }
}

#[cfg(test)]
mod tests {
    use super::{BondedBluetoothDevices, DefaultNetwork, InternalGpsStatus, SppEvent};
    use claims::{assert_err, assert_ok};
    use tauri::ipc::InvokeResponseBody;

    fn bonded_devices(payload: &str) -> BondedBluetoothDevices {
        InvokeResponseBody::Json(payload.to_owned())
            .deserialize()
            .expect("payload is a valid bonded-device result")
    }

    #[test]
    fn bonded_device_results_use_a_tagged_camel_case_contract() {
        let results = [
            bonded_devices(r#"{"status":"unsupported"}"#),
            bonded_devices(r#"{"status":"permissionDenied"}"#),
            bonded_devices(r#"{"status":"disabled"}"#),
            bonded_devices(
                r#"{"status":"available","devices":[{"address":"00:11:22:33:44:55","name":"Flight recorder"},{"address":"AA:BB:CC:DD:EE:FF","name":null}]}"#,
            ),
        ];

        insta::assert_json_snapshot!(results);
    }

    #[test]
    fn bonded_device_results_reject_unknown_fields() {
        let result = InvokeResponseBody::Json(
            r#"{"status":"available","devices":[],"unexpected":true}"#.to_owned(),
        )
        .deserialize::<BondedBluetoothDevices>();

        result.expect_err("unknown bonded-device fields should be rejected");
    }

    #[test]
    fn internal_gps_states_use_a_tagged_camel_case_contract() {
        let states = [
            r#"{"status":"running"}"#,
            r#"{"status":"permissionDenied"}"#,
            r#"{"status":"unavailable","reason":"provider doesn't exist: gps"}"#,
        ]
        .map(|payload| {
            let body = InvokeResponseBody::Json(payload.to_owned());
            assert_ok!(body.deserialize::<InternalGpsStatus>())
        });

        let unavailable = InternalGpsStatus::Unavailable {
            reason: "provider doesn't exist: gps".to_owned(),
        };
        let expected = [
            InternalGpsStatus::Running,
            InternalGpsStatus::PermissionDenied,
            unavailable,
        ];
        assert_eq!(states, expected);
    }

    fn event(payload: &str) -> SppEvent {
        InvokeResponseBody::Json(payload.to_owned())
            .deserialize()
            .expect("payload is a valid SPP event")
    }

    #[test]
    fn spp_events_use_a_tagged_camel_case_contract() {
        let events = [
            event(r#"{"type":"connected"}"#),
            event(r#"{"type":"bytes","data":"JEc=","receivedAtNanos":123456789}"#),
            event(r#"{"type":"disconnected","error":"socket closed"}"#),
            event(r#"{"type":"disconnected"}"#),
        ];

        insta::assert_json_snapshot!(events);
    }

    #[test]
    fn spp_events_reject_unknown_fields() {
        let result = InvokeResponseBody::Json(
            r#"{"type":"bytes","data":"JEc=","receivedAtNanos":123456789,"unexpected":true}"#
                .to_owned(),
        )
        .deserialize::<SppEvent>();

        assert_err!(result);
    }

    #[test]
    fn default_network_reports_use_a_tagged_camel_case_contract() {
        let reports = [
            r#"{"status":"absent"}"#,
            r#"{"status":"present","internet":true,"validated":false,"suspended":true,"blocked":false}"#,
        ]
        .map(|payload| {
            let body = InvokeResponseBody::Json(payload.to_owned());
            assert_ok!(body.deserialize::<DefaultNetwork>())
        });

        let present = DefaultNetwork::Present {
            internet: true,
            validated: false,
            suspended: true,
            blocked: false,
        };
        assert_eq!(reports, [DefaultNetwork::Absent, present]);
    }

    #[test]
    fn default_network_reports_reject_unknown_fields() {
        let payload = r#"{"status":"present","internet":true,"validated":true,"suspended":false,"blocked":false,"unexpected":true}"#;
        let result = InvokeResponseBody::Json(payload.to_owned()).deserialize::<DefaultNetwork>();

        assert_err!(result);
    }
}

/// The state of one microphone segment. Only `Recording` can have more samples.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AudioState {
    Recording,
    Stopped,
    Budget,
    Reserve,
    Permission,
    Gap,
    Failed,
}

/// A position in a mono, 48 kHz FLAC segment.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AudioEvent {
    pub state: AudioState,
    pub segment: String,
    /// Number of frames submitted to the encoder.
    pub frames: u64,
    pub bytes: u64,
    /// At most 100 MB remain for audio.
    pub low: bool,
    /// `CLOCK_MONOTONIC` at the capture frame, or at the report if no timestamp was available.
    pub time_nanos: u64,
    /// Hardware frame position from Android `AudioRecord`, relative to this segment.
    pub capture_frame: Option<u64>,
}
