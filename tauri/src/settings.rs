use crate::json_file;
use serde::Deserialize;
use std::path::PathBuf;
use updraft_core::{ExternalDeviceConfig, SettingsSnapshot};

const FILE_NAME: &str = "settings.json";

#[derive(Clone, Debug)]
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: config_dir.into().join(FILE_NAME),
        }
    }

    /// Loads the settings and the external devices.
    ///
    /// Each invalid setting loads its default. An external device with an invalid value is
    /// left out.
    pub fn load(&self) -> SettingsSnapshot {
        #[derive(Default, Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct ExternalDevices {
            #[serde(default)]
            external_devices: Vec<ExternalDeviceConfig>,
        }

        let Some(json) = json_file::read(&self.path, "settings") else {
            return SettingsSnapshot::default();
        };
        // `SettingsSnapshot` flattens the settings, and serde does not report the location of an
        // error in a flattened struct.
        let devices: Option<ExternalDevices> = json_file::parse(json.clone(), "settings");
        SettingsSnapshot {
            settings: json_file::parse(json, "settings").unwrap_or_default(),
            external_devices: devices.unwrap_or_default().external_devices,
        }
    }

    pub fn writer(self) -> impl Fn(SettingsSnapshot) + Send + 'static {
        json_file::writer(self.path, "settings")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};
    use serde_json::json;
    use tempfile::tempdir;
    use tracing_test::traced_test;
    use updraft_core::{
        AltitudeUnit, CenterOfGravityUnit, ConnectionSpec, DistanceUnit, Locale, MassUnit,
        STANDARD_SPP_SERVICE_UUID, Settings, SettingsSnapshot, SpeedUnit, UnitSettings,
        VerticalSpeedUnit, VolumeUnit, WingLoadingUnit,
    };
    use uuid::uuid;

    #[test]
    fn missing_file_loads_default_settings() {
        let directory = assert_ok!(tempdir());
        let file = SettingsFile::new(directory.path());

        assert_eq!(file.load(), SettingsSnapshot::default());
        assert!(!directory.path().join("settings.json").exists());
    }

    #[test]
    fn file_without_units_keeps_locale_and_external_devices() {
        let directory = assert_ok!(tempdir());
        assert_ok!(std::fs::write(
            directory.path().join("settings.json"),
            concat!(
                "{\"locale\":\"de\",\"externalDevices\":[{",
                "\"enabled\":true,",
                "\"type\":\"tcp\",",
                "\"host\":\"127.0.0.1\",",
                "\"port\":4353",
                "}]}"
            ),
        ));
        let file = SettingsFile::new(directory.path());

        assert_eq!(
            file.load(),
            SettingsSnapshot {
                settings: Settings {
                    locale: Some(Locale::De),
                    units: UnitSettings::default(),
                    ..Settings::default()
                },
                external_devices: vec![ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::tcp("127.0.0.1", 4353),
                }],
            }
        );
    }

    #[test]
    fn partial_units_file_defaults_missing_selections() {
        let directory = assert_ok!(tempdir());
        assert_ok!(std::fs::write(
            directory.path().join("settings.json"),
            r#"{"locale":"de","units":{"altitude":"ft"}}"#,
        ));
        let file = SettingsFile::new(directory.path());

        assert_eq!(
            file.load(),
            SettingsSnapshot {
                settings: Settings {
                    locale: Some(Locale::De),
                    units: UnitSettings {
                        altitude: AltitudeUnit::Feet,
                        ..UnitSettings::default()
                    },
                    ..Settings::default()
                },
                external_devices: Vec::new(),
            }
        );
    }

    #[test]
    fn bluetooth_without_service_uuid_loads_the_standard_uuid() {
        let directory = assert_ok!(tempdir());
        assert_ok!(std::fs::write(
            directory.path().join("settings.json"),
            concat!(
                "{\"externalDevices\":[{",
                "\"enabled\":true,",
                "\"type\":\"bluetooth\",",
                "\"address\":\"00:11:22:33:44:55\"",
                "}]}"
            ),
        ));
        let file = SettingsFile::new(directory.path());

        assert_eq!(
            file.load(),
            SettingsSnapshot {
                settings: Settings::default(),
                external_devices: vec![ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::BluetoothSpp {
                        address: "00:11:22:33:44:55".to_owned(),
                        service_uuid: STANDARD_SPP_SERVICE_UUID,
                    },
                }],
            }
        );
    }

    #[test]
    #[traced_test]
    fn invalid_devices_are_dropped_and_the_other_devices_stay() {
        let directory = assert_ok!(tempdir());
        let stored = json!({
            "locale": "de",
            "externalDevices": [
                {
                    "enabled": true,
                    "type": "bluetooth",
                    "address": "00:11:22:33:44:55",
                    "serviceUuid": "invalid",
                },
                { "enabled": true, "type": "unknown" },
                { "enabled": true, "type": "tcp", "host": "127.0.0.1", "port": 4353 },
            ],
        });
        assert_ok!(std::fs::write(
            directory.path().join("settings.json"),
            stored.to_string(),
        ));

        assert_eq!(
            SettingsFile::new(directory.path()).load(),
            SettingsSnapshot {
                settings: Settings {
                    locale: Some(Locale::De),
                    ..Settings::default()
                },
                external_devices: vec![ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::tcp("127.0.0.1", 4353),
                }],
            }
        );
        assert!(logs_contain("Ignored an invalid value in settings"));
        assert!(logs_contain("externalDevices[0]"));
    }

    #[test]
    #[traced_test]
    fn file_without_valid_json_warns_and_loads_defaults() {
        let directory = assert_ok!(tempdir());
        let path = directory.path().join("settings.json");
        assert_ok!(std::fs::write(&path, r#"{"locale":"de""#));

        assert_eq!(
            SettingsFile::new(directory.path()).load(),
            SettingsSnapshot::default()
        );
        assert!(logs_contain("Could not load settings"));
        assert_eq!(
            assert_ok!(std::fs::read_to_string(path)),
            r#"{"locale":"de""#
        );
    }

    #[test]
    #[traced_test]
    fn invalid_settings_load_their_defaults_and_the_other_settings_stay() {
        let directory = assert_ok!(tempdir());
        let stored = json!({
            "locale": "es",
            "trailLength": -1,
            "hillshadeDirection": { "wind": 1 },
            "ognTraffic": "no",
            "debugRecording": true,
            "units": { "altitude": "yards", "speed": "kt" },
        });
        assert_ok!(std::fs::write(
            directory.path().join("settings.json"),
            stored.to_string(),
        ));

        assert_eq!(
            SettingsFile::new(directory.path()).load(),
            SettingsSnapshot {
                settings: Settings {
                    debug_recording: true,
                    units: UnitSettings {
                        speed: SpeedUnit::Knots,
                        ..UnitSettings::default()
                    },
                    ..Settings::default()
                },
                external_devices: Vec::new(),
            }
        );
        assert!(logs_contain("units.altitude"));
    }

    #[test]
    fn writing_creates_the_directory_and_settings_file() {
        let parent = assert_ok!(tempdir());
        let config_dir = parent.path().join("missing");
        let file = SettingsFile::new(&config_dir);
        let snapshot = SettingsSnapshot {
            settings: Settings {
                hillshade_direction: updraft_core::HillshadeDirection::Wind,
                trail_color_mode: updraft_core::TrailColorMode::Netto,
                trail_length: assert_ok!(updraft_core::TrailLength::try_from(300)),
                trail_drift_compensation: true,
                relative_altitude_distance: assert_ok!(
                    updraft_core::RelativeAltitudeDistance::try_from(18_520.0)
                ),
                traffic_trail_mode: updraft_core::TrafficTrailMode::Solid,
                ogn_traffic: false,
                ownship_dead_reckoning: false,
                distance_circles: false,
                weather_background_loading: false,
                developer_mode: true,
                debug_panel: true,
                tile_boundaries: true,
                hit_areas: true,
                collision_boxes: true,
                map_padding: true,
                overdraw: true,
                continuous_redraw: true,
                debug_recording: true,
                audio_vario: true,
                microphone_engine_noise: false,
                flarm_position_correction: false,
                climb_average_method: updraft_core::ClimbAverageMethod::Average30s,
                energy_compensation: false,
                automatic_mac_cready: false,
                locale: Some(Locale::De),
                arrival_reserve: assert_ok!(updraft_core::ArrivalReserve::try_from(304.8)),
                time_reserve: assert_ok!(updraft_core::TimeReserve::try_from(5)),
                units: UnitSettings {
                    altitude: AltitudeUnit::Feet,
                    distance: DistanceUnit::NauticalMiles,
                    speed: SpeedUnit::Knots,
                    vertical_speed: VerticalSpeedUnit::FeetPerMinute,
                    mass: MassUnit::Pounds,
                    wing_loading: WingLoadingUnit::PoundsPerSquareFoot,
                    volume: VolumeUnit::UsGallons,
                    center_of_gravity: CenterOfGravityUnit::Inches,
                },
            },
            external_devices: vec![
                ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::tcp("127.0.0.1", 4353),
                },
                ExternalDeviceConfig {
                    enabled: false,
                    spec: ConnectionSpec::bluetooth_spp("00:11:22:33:44:55"),
                },
                ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::BluetoothSpp {
                        address: "00:11:22:33:44:66".to_owned(),
                        service_uuid: uuid!("e56617bf-f548-4f7c-9cef-4a26eec19b04"),
                    },
                },
            ],
        };

        assert_ok!(json_file::write(&file.path, &snapshot));
        let contents = assert_ok!(std::fs::read_to_string(config_dir.join("settings.json")));
        insta::assert_snapshot!(contents);
        assert_eq!(file.load(), snapshot);
    }

    #[test]
    fn writing_atomically_replaces_the_previous_snapshot() {
        let directory = assert_ok!(tempdir());
        let file = SettingsFile::new(directory.path());

        assert_ok!(json_file::write(
            &file.path,
            &SettingsSnapshot {
                settings: Settings {
                    locale: Some(Locale::De),
                    ..Settings::default()
                },
                external_devices: vec![ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::tcp("127.0.0.1", 4353),
                }],
            }
        ));
        assert_ok!(json_file::write(
            &file.path,
            &SettingsSnapshot {
                settings: Settings {
                    locale: Some(Locale::En),
                    ..Settings::default()
                },
                external_devices: Vec::new(),
            }
        ));

        assert_eq!(
            file.load(),
            SettingsSnapshot {
                settings: Settings {
                    locale: Some(Locale::En),
                    ..Settings::default()
                },
                external_devices: Vec::new(),
            }
        );
    }

    #[test]
    fn writing_fails_when_the_configuration_path_is_not_a_directory() {
        let directory = assert_ok!(tempdir());
        let config_dir = directory.path().join("not-a-directory");
        assert_ok!(std::fs::write(&config_dir, b"file"));
        let file = SettingsFile::new(config_dir);

        assert_err!(json_file::write(&file.path, &SettingsSnapshot::default()));
    }
}
