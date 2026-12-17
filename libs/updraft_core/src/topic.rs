use crate::AirspaceStatus;
use crate::external_device::PublishedExternalDevice;
use crate::fix::FixTime as CoreFixTime;
use crate::settings::Settings;
use crate::traffic::TrafficUpdate;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LatLon {
    pub latitude_degrees: f64,
    pub longitude_degrees: f64,
}

/// A canonical GPS fix time at the frontend boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FixTime {
    UtcInstant {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        unix_milliseconds: i64,
    },
    UtcTimeOfDay {
        milliseconds_since_midnight: u32,
    },
}

impl From<CoreFixTime> for FixTime {
    fn from(value: CoreFixTime) -> Self {
        match value {
            CoreFixTime::UtcInstant(time) => Self::UtcInstant {
                unix_milliseconds: time.unix_milliseconds(),
            },
            CoreFixTime::UtcTimeOfDay(time) => Self::UtcTimeOfDay {
                milliseconds_since_midnight: time.milliseconds_since_midnight(),
            },
        }
    }
}

/// The selected GPS domain at the frontend boundary.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GpsInstruments {
    pub position: LatLon,
    pub altitude_meters: Option<f64>,
    pub ground_speed_meters_per_second: Option<f64>,
    pub track_degrees: Option<f64>,
    /// Ground-track turn rate, clockwise positive.
    pub turn_rate_degrees_per_second: Option<f64>,
    pub fix_time: Option<FixTime>,
    pub stale: bool,
}

/// An altitude with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AltitudeInstrument {
    pub meters: f64,
    pub stale: bool,
}

/// A speed with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SpeedInstrument {
    pub meters_per_second: f64,
    pub stale: bool,
}

/// The sun's position at ownship with the ownship location freshness.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SolarPositionInstruments {
    pub azimuth_degrees: f64,
    pub elevation_degrees: f64,
    pub stale: bool,
}

/// Values that the sensor-fusion estimate derives from selected sensor data.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedInstruments {
    pub raw_vertical_speed: Option<SpeedInstrument>,
    pub vertical_speed: Option<SpeedInstrument>,
    pub vario: Option<SpeedInstrument>,
    pub average_vario: Option<SpeedInstrument>,
    pub wind: Option<DerivedWindInstruments>,
    pub airspeed: Option<SpeedInstrument>,
    pub heading: Option<DerivedHeadingInstruments>,
    pub altitude: Option<DerivedAltitudeInstruments>,
    pub bank: Option<DerivedBankInstruments>,
    pub netto: Option<SpeedInstrument>,
    pub relative_vario: Option<SpeedInstrument>,
    pub estimated_netto: Option<SpeedInstrument>,
    pub estimated_relative_vario: Option<SpeedInstrument>,
}

/// Derived wind values with their shared freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedWindInstruments {
    /// Direction that the wind comes from.
    pub direction_degrees: f64,
    pub speed_meters_per_second: f64,
    pub stale: bool,
}

/// Derived heading with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedHeadingInstruments {
    pub degrees: f64,
    pub stale: bool,
}

/// Derived altitude with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedAltitudeInstruments {
    pub altitude_msl_meters: f64,
    pub stale: bool,
}

/// Derived bank angle with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedBankInstruments {
    pub angle_degrees: f64,
    pub stale: bool,
}

/// Fast-changing instrument values grouped by source-selection domain.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Instruments {
    pub gps: Option<GpsInstruments>,
    pub pressure_altitude: Option<AltitudeInstrument>,
    pub true_airspeed: Option<SpeedInstrument>,
    pub derived: Option<Box<DerivedInstruments>>,
    pub terrain_elevation: Option<AltitudeInstrument>,
    pub altitude_agl: Option<AltitudeInstrument>,
    pub solar_position: Option<SolarPositionInstruments>,
}

impl Instruments {
    pub fn as_topic(&self) -> Topic {
        Topic::Instruments(self.clone())
    }
}

/// The newest sample of the current flight recording.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Trail {
    /// The UTC of the first sample in Unix milliseconds. It identifies the
    /// recording.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub recording_start: i64,
    pub sample: TrailSample,
    /// The maximum MSL altitude of all samples of the recording.
    pub max_altitude_msl_meters: Option<f64>,
    /// The maximum AGL altitude of all samples of the recording.
    pub max_altitude_agl_meters: Option<f64>,
}

impl Trail {
    /// Returns the trail with `sample` as the newest sample. The maxima
    /// continue from `previous` when it has the same recording start.
    pub(crate) fn new(previous: Option<Trail>, recording_start: i64, sample: TrailSample) -> Self {
        let previous = previous.filter(|trail| trail.recording_start == recording_start);
        let max = |previous: Option<f64>, value: Option<f64>| {
            previous.into_iter().chain(value).reduce(f64::max)
        };
        Self {
            recording_start,
            sample,
            max_altitude_msl_meters: max(
                previous.and_then(|trail| trail.max_altitude_msl_meters),
                sample.altitude_msl_meters,
            ),
            max_altitude_agl_meters: max(
                previous.and_then(|trail| trail.max_altitude_agl_meters),
                sample.altitude_agl_meters,
            ),
        }
    }
}

/// One flight recording sample at the frontend boundary.
///
/// A value is `None` when it was unavailable or stale.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TrailSample {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unix_milliseconds: i64,
    pub position: LatLon,
    pub altitude_msl_meters: Option<f64>,
    /// The MSL altitude above the terrain elevation, or the MSL altitude
    /// when the terrain elevation is not available.
    pub altitude_agl_meters: Option<f64>,
    pub vario_meters_per_second: Option<f64>,
    pub vertical_speed_meters_per_second: Option<f64>,
    pub netto_meters_per_second: Option<f64>,
    pub relative_vario_meters_per_second: Option<f64>,
    pub estimated_netto_meters_per_second: Option<f64>,
    pub estimated_relative_vario_meters_per_second: Option<f64>,
}

impl TrailSample {
    pub fn new(sample: &crate::Sample, terrain_elevation_meters: Option<f64>) -> Self {
        let altitude_msl_meters = sample
            .altitude_msl
            .map(|altitude| altitude.into_inner().as_meters());
        let speed = |speed: Option<updraft_units::Speed>| speed.map(|s| s.as_meters_per_second());
        Self {
            unix_milliseconds: sample.utc.unix_milliseconds(),
            position: LatLon {
                latitude_degrees: sample.position.latitude().as_degrees(),
                longitude_degrees: sample.position.longitude().as_degrees(),
            },
            altitude_msl_meters,
            altitude_agl_meters: altitude_msl_meters
                .map(|altitude| altitude - terrain_elevation_meters.unwrap_or(0.0)),
            vario_meters_per_second: speed(sample.vario),
            vertical_speed_meters_per_second: speed(sample.vertical_speed),
            netto_meters_per_second: speed(sample.netto),
            relative_vario_meters_per_second: speed(sample.relative_vario),
            estimated_netto_meters_per_second: speed(sample.estimated_netto),
            estimated_relative_vario_meters_per_second: speed(sample.estimated_relative_vario),
        }
    }
}

/// One group of client-visible state.
///
/// Topics are grouped by how often they change, so a fast instrument
/// update does not pay to re-serialize slow-changing state.
/// Most topics carry complete state. Traffic sends a complete onboarding
/// snapshot and then sends deltas.
///
/// Adjacently tagged so the wire form is `{ topic, value }` in both JSON
/// and the generated TypeScript. An internally tagged enum would generate
/// an intersection type, which is awkward to narrow on in the frontend.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "topic", content = "value", rename_all = "camelCase")]
pub enum Topic {
    Navigation(Option<crate::Navigation>),
    PinnedTargets(Vec<crate::PinnedTarget>),
    Task(crate::PublishedTask),
    TaskSaveFailed(bool),
    /// `None` when no question is open.
    FlightBoundaryQuestion(Option<crate::FlightBoundaryQuestion>),
    RecentTargets(Vec<crate::NavigationTarget>),
    Instruments(Instruments),
    Settings(Settings),
    Aircraft(crate::PublishedAircraftProfiles),
    Pilots(crate::Pilots),
    ExternalDevices(Vec<PublishedExternalDevice>),
    Airspace(AirspaceStatus),
    Waypoints(crate::WaypointStatus),
    Traffic(TrafficUpdate),
    Qnh(crate::Qnh),
    GlidePerformance(crate::PublishedGlidePerformance),
    Load(crate::PublishedLoad),
    /// `None` when no flight recording exists.
    Trail(Option<Trail>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Locale;
    use crate::traffic::{
        PublishedTrafficTarget, TrafficAlarmLevel, TrafficDelta, TrafficTarget, TrafficTargetId,
        TrafficTargetIdType, TrafficType, TrafficUpdate,
    };
    use crate::{AirspaceLoadError, AirspaceStatus};
    use updraft_geo::LatLon as GeoLatLon;
    use updraft_units::{Angle, Length, MslAltitude};

    fn published_target(id_type: TrafficTargetIdType) -> PublishedTrafficTarget {
        TrafficTarget {
            climb: None,
            id: TrafficTargetId {
                id_type,
                value: 0xABC123,
            },
            position: GeoLatLon::from_degrees(50.832, 6.189),
            altitude_msl: Some(MslAltitude::new(Length::from_meters(350.0))),
            traffic_type: TrafficType::Glider,
            track: Some(Angle::from_degrees(90.0)),
            alarm_level: TrafficAlarmLevel::Low,
            stale: false,
        }
        .into()
    }

    #[test]
    fn topic_serializes_to_tagged_camel_case_json() {
        let topic = Instruments {
            solar_position: Some(SolarPositionInstruments {
                azimuth_degrees: 194.3,
                elevation_degrees: 39.9,
                stale: false,
            }),
            terrain_elevation: Some(AltitudeInstrument {
                meters: 100.0,
                stale: false,
            }),
            altitude_agl: Some(AltitudeInstrument {
                meters: 200.0,
                stale: false,
            }),
            gps: Some(GpsInstruments {
                position: LatLon {
                    latitude_degrees: 50.823,
                    longitude_degrees: 6.186,
                },
                altitude_meters: None,
                ground_speed_meters_per_second: Some(45.0),
                track_degrees: Some(270.0),
                turn_rate_degrees_per_second: None,
                fix_time: Some(FixTime::UtcInstant {
                    unix_milliseconds: 1_767_268_800_000,
                }),
                stale: false,
            }),
            pressure_altitude: Some(AltitudeInstrument {
                meters: 1_000.0,
                stale: true,
            }),
            true_airspeed: Some(SpeedInstrument {
                meters_per_second: 50.0,
                stale: false,
            }),
            derived: Some(Box::new(DerivedInstruments {
                raw_vertical_speed: Some(SpeedInstrument {
                    meters_per_second: 1.2,
                    stale: false,
                }),
                vertical_speed: Some(SpeedInstrument {
                    meters_per_second: 1.1,
                    stale: false,
                }),
                vario: Some(SpeedInstrument {
                    meters_per_second: 1.5,
                    stale: true,
                }),
                average_vario: Some(SpeedInstrument {
                    meters_per_second: 1.4,
                    stale: false,
                }),
                wind: Some(DerivedWindInstruments {
                    direction_degrees: 240.0,
                    speed_meters_per_second: 5.0,
                    stale: false,
                }),
                airspeed: Some(SpeedInstrument {
                    meters_per_second: 28.0,
                    stale: false,
                }),
                heading: Some(DerivedHeadingInstruments {
                    degrees: 265.0,
                    stale: false,
                }),
                altitude: Some(DerivedAltitudeInstruments {
                    altitude_msl_meters: 1_234.5,
                    stale: false,
                }),
                bank: Some(DerivedBankInstruments {
                    angle_degrees: -42.0,
                    stale: false,
                }),
                netto: Some(SpeedInstrument {
                    meters_per_second: 2.1,
                    stale: false,
                }),
                relative_vario: Some(SpeedInstrument {
                    meters_per_second: 1.4,
                    stale: false,
                }),
                estimated_netto: Some(SpeedInstrument {
                    meters_per_second: 1.9,
                    stale: true,
                }),
                estimated_relative_vario: Some(SpeedInstrument {
                    meters_per_second: 1.2,
                    stale: true,
                }),
            })),
        }
        .as_topic();

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn fix_time_variants_serialize_to_tagged_scalar_values() {
        insta::assert_json_snapshot!([
            FixTime::UtcInstant {
                unix_milliseconds: 1_767_268_800_000,
            },
            FixTime::UtcTimeOfDay {
                milliseconds_since_midnight: 43_201_250,
            },
        ]);
    }

    #[test]
    fn settings_locale_serializes_in_lowercase() {
        let topic = Settings {
            locale: Some(Locale::De),
            ..Settings::default()
        }
        .as_topic();

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "settings",
          "value": {
            "flarmPositionCorrection": true,
            "energyCompensation": true,
            "climbAverageMethod": "smoothed20s",
            "hillshadeDirection": "fixed",
            "trailColorMode": "relativeVario",
            "trailLength": 60,
            "trailDriftCompensation": false,
            "ownshipDeadReckoning": true,
            "debugRecording": false,
            "locale": "de",
            "arrivalReserve": 200.0,
            "units": {
              "altitude": "m",
              "distance": "km",
              "speed": "km/h",
              "verticalSpeed": "m/s",
              "mass": "kg",
              "wingLoading": "kg/m²",
              "volume": "L",
              "centerOfGravity": "mm"
            }
          }
        }
        "#);
    }

    #[test]
    fn airspace_none_status_serializes_to_json() {
        let topic = Topic::Airspace(AirspaceStatus::default());

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "airspace",
          "value": {
            "generation": 0,
            "sources": []
          }
        }
        "#);
    }

    #[test]
    fn airspace_active_status_serializes_to_json() {
        let topic = Topic::Airspace(AirspaceStatus {
            generation: 7,
            sources: vec![crate::AirspaceSourceStatus::Active {
                source_name: "Local airspace.txt".into(),
                airspace_count: 42,
            }],
        });

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "airspace",
          "value": {
            "generation": 7,
            "sources": [
              {
                "type": "active",
                "sourceName": "Local airspace.txt",
                "airspaceCount": 42
              }
            ]
          }
        }
        "#);
    }

    #[test]
    fn airspace_unavailable_status_serializes_to_json() {
        let topic = Topic::Airspace(AirspaceStatus {
            generation: 0,
            sources: vec![crate::AirspaceSourceStatus::Unavailable {
                source_name: "airspace.txt".into(),
                error: AirspaceLoadError::GeometryFailed,
            }],
        });

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "airspace",
          "value": {
            "generation": 0,
            "sources": [
              {
                "type": "unavailable",
                "sourceName": "airspace.txt",
                "error": "geometryFailed"
              }
            ]
          }
        }
        "#);
    }

    #[test]
    fn empty_traffic_snapshot_serializes_to_json() {
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(Vec::new()));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn non_empty_traffic_snapshot_serializes_typed_values_as_scalars() {
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(vec![published_target(
            TrafficTargetIdType::Flarm,
        )]));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn traffic_delta_serializes_complete_upserts_and_id_removals() {
        let topic = Topic::Traffic(TrafficUpdate::Delta(TrafficDelta {
            upserts: vec![published_target(TrafficTargetIdType::Flarm)],
            removed: vec!["icao:DEF456".into()],
        }));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn other_traffic_target_id_type_serializes_its_value() {
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(vec![published_target(
            TrafficTargetIdType::Other(7),
        )]));

        insta::assert_json_snapshot!(topic);
    }
}
