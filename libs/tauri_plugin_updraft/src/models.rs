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
/// Track, speed, altitude, accuracy, and satellites are optional. A receiver
/// can have a position and time without those values. A placeholder would be
/// indistinguishable from a real reading.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Fix {
    pub latitude_degrees: f64,
    pub longitude_degrees: f64,
    pub unix_time_milliseconds: i64,
    pub altitude_ellipsoid_meters: Option<f64>,
    pub track_degrees: Option<f64>,
    pub ground_speed_meters_per_second: Option<f64>,
    /// The radius around the position that contains the true position with a
    /// probability of 68 %.
    pub horizontal_accuracy_meters: Option<f64>,
    /// The satellites that the receiver used, each listed once.
    ///
    /// Android reports them separately from the fix, so they can belong to an
    /// earlier or a later fix. `None` means that the last report is missing or
    /// more than 3 s older than the fix. An empty list means that the last report
    /// contained no used satellite.
    pub used_satellites: Option<Vec<Satellite>>,
    /// Another app supplied the position through a test provider of Android.
    /// `used_satellites` can still contain the satellites of the real receiver.
    ///
    /// The plugin always sends a value. `None` means that the fix comes from an
    /// older debug recording without this field.
    pub mock: Option<bool>,
    /// The time of the fix, in nanoseconds of the Android `elapsedRealtimeNanos`
    /// clock. This clock also counts deep sleep, so the value is not comparable
    /// with `received_at_nanos`.
    ///
    /// Some older Android versions use the time at which they got the fix from
    /// the receiver. `None` has the same meaning as for `mock`.
    pub elapsed_realtime_nanos: Option<u64>,
    /// The time at which the app received the fix, in nanoseconds of the
    /// Android `CLOCK_MONOTONIC` clock.
    pub received_at_nanos: u64,
}

/// A block of continuous sound from the microphone.
///
/// `SoundSource.kt` sends it. A change of the fields must include both files.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SoundBlock {
    /// The time at which the block ended, in nanoseconds of the Android `elapsedRealtimeNanos` clock.
    pub elapsed_realtime_nanos: u64,
    /// 12000 samples at 48 kHz in Base64. Each sample is a little-endian `i16`.
    pub samples: String,
}

/// A navigation satellite.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Satellite {
    pub constellation: Constellation,
    /// The number from the Android method `GnssStatus.getSvid()`, which is only
    /// unique within the constellation.
    ///
    /// For GLONASS, this is the orbital slot. If the slot is unknown, it is the
    /// frequency channel plus 100, from 93 to 106.
    pub number: i32,
}

/// The satellite system that a [`Satellite`] belongs to.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Constellation {
    Gps,
    Sbas,
    Glonass,
    Qzss,
    Beidou,
    Galileo,
    Irnss,
    /// Android does not know the constellation, or the plugin has no name for it.
    Unknown,
}

/// The state of the internal GPS.
///
/// `InternalGpsStatus.kt` sends it. A change of the fields must include both files.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase", deny_unknown_fields)]
pub enum InternalGpsStatus {
    Running,
    /// The pilot did not allow precise location.
    PermissionDenied,
    /// Location is off for the whole device. A session start does not report this state, because the
    /// receiver starts and sends its fixes when the pilot turns location on.
    LocationOff,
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

/// The names of the phone, of its GNSS receiver, and of its barometer, and its Android version.
///
/// `UpdraftMobilePlugin.phoneInfo()` sends them. A change of the fields must include both files.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PhoneInfo {
    pub manufacturer: String,
    pub model: String,
    /// The Android version that the phone shows in its settings, for example `16`.
    pub android_version: String,
    /// `None` before Android 9, or when the driver of the receiver does not supply its name.
    pub gnss_receiver: Option<String>,
    /// `None` when the phone has no barometer.
    pub barometer: Option<BarometerInfo>,
}

/// The names that the driver of a barometer supplies. Android does not define their format.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BarometerInfo {
    pub manufacturer: String,
    pub name: String,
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

#[cfg(test)]
mod tests {
    use super::{
        BondedBluetoothDevices, DefaultNetwork, Fix, InternalGpsStatus, PhoneInfo, SppEvent,
    };
    use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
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
            r#"{"status":"locationOff"}"#,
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
            InternalGpsStatus::LocationOff,
            unavailable,
        ];
        assert_eq!(states, expected);
    }

    #[test]
    fn phone_info_can_lack_the_names_of_the_sensors() {
        let phone_info = |receiver: &str, barometer: &str| {
            let payload = format!(
                r#"{{"manufacturer":"samsung","model":"SM-S911B","androidVersion":"16","gnssReceiver":{receiver},"barometer":{barometer}}}"#
            );
            assert_ok!(InvokeResponseBody::Json(payload).deserialize::<PhoneInfo>())
        };

        let barometer = r#"{"manufacturer":"STMicro","name":"lps22hh"}"#;
        let named = phone_info(r#""Qualcomm GNSS GEN9""#, barometer);
        assert_eq!(
            (&*named.manufacturer, &*named.model),
            ("samsung", "SM-S911B")
        );
        assert_some_eq!(named.gnss_receiver, "Qualcomm GNSS GEN9");
        let barometer = assert_some!(named.barometer);
        let barometer = (&*barometer.manufacturer, &*barometer.name);
        assert_eq!(barometer, ("STMicro", "lps22hh"));

        let unnamed = phone_info("null", "null");
        assert_none!(unnamed.gnss_receiver);
        assert_none!(unnamed.barometer);
    }

    const FIX: &str = r#"{
        "latitudeDegrees": 50.823,
        "longitudeDegrees": 6.186,
        "unixTimeMilliseconds": 1767268800000,
        "altitudeEllipsoidMeters": 247.0,
        "trackDegrees": 270.0,
        "groundSpeedMetersPerSecond": 23.15,
        "horizontalAccuracyMeters": 3.79,
        "usedSatellites": [
            {"constellation": "gps", "number": 12},
            {"constellation": "sbas", "number": 123},
            {"constellation": "glonass", "number": 93},
            {"constellation": "qzss", "number": 194},
            {"constellation": "beidou", "number": 12},
            {"constellation": "galileo", "number": 36},
            {"constellation": "irnss", "number": 5},
            {"constellation": "unknown", "number": 1}
        ],
        "mock": true,
        "elapsedRealtimeNanos": 2000000000,
        "receivedAtNanos": 1000000000
    }"#;

    fn fix(payload: &str) -> Result<Fix, impl std::fmt::Debug> {
        InvokeResponseBody::Json(payload.to_owned()).deserialize()
    }

    #[test]
    fn fixes_use_a_camel_case_contract() {
        insta::assert_debug_snapshot!(assert_ok!(fix(FIX)));
    }

    #[test]
    fn fixes_keep_missing_values_apart_from_zero() {
        let payload = r#"{"latitudeDegrees":50.823,"longitudeDegrees":6.186,"unixTimeMilliseconds":1767268800000,"altitudeEllipsoidMeters":null,"trackDegrees":null,"groundSpeedMetersPerSecond":null,"horizontalAccuracyMeters":null,"usedSatellites":null,"mock":false,"elapsedRealtimeNanos":2000000000,"receivedAtNanos":1000000000}"#;
        let missing = assert_ok!(fix(payload));
        assert_none!(missing.horizontal_accuracy_meters);
        assert_none!(missing.used_satellites);

        let payload = payload.replace(r#""usedSatellites":null"#, r#""usedSatellites":[]"#);
        assert_some_eq!(assert_ok!(fix(&payload)).used_satellites, vec![]);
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
