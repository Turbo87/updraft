use crate::driver::DriverHandle;
use std::fs::File;
use std::io::{BufReader, ErrorKind};
use std::path::PathBuf;
use updraft_core::{
    AircraftConfigurationId, AircraftId, AircraftPresetOption, AircraftProfiles, ReplaceAircraft,
};
use uuid::Uuid;

const FILE_NAME: &str = "aircraft.json";

/// The file that stores all aircraft and the active selection.
#[derive(Clone, Debug)]
pub struct AircraftFile {
    path: PathBuf,
}

impl AircraftFile {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: config_dir.into().join(FILE_NAME),
        }
    }

    /// Loads the aircraft, or creates the example aircraft without a usable
    /// file.
    ///
    /// This renames an unreadable file to `aircraft.json.broken`, so that the
    /// next write does not destroy the data that the pilot entered.
    pub fn load(&self) -> AircraftProfiles {
        match self.read() {
            Ok(Some(profiles)) => {
                self.warn_about_unknown_presets(&profiles);
                return profiles;
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(path = %self.path.display(), %error, "Could not load aircraft");
                let broken = self.path.with_added_extension("broken");
                if let Err(error) = std::fs::rename(&self.path, &broken) {
                    tracing::warn!(path = %broken.display(), %error, "Could not rename aircraft file");
                }
            }
        }
        let (id, configuration_id) = new_ids();
        AircraftProfiles::example(id, configuration_id)
    }

    fn read(&self) -> std::io::Result<Option<AircraftProfiles>> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(Some(serde_json::from_reader(BufReader::new(file))?))
    }

    fn warn_about_unknown_presets(&self, profiles: &AircraftProfiles) {
        for aircraft in profiles.aircraft() {
            for configuration in &aircraft.configurations {
                if aircraft.preset_configuration(configuration).is_none() {
                    tracing::warn!(
                        preset_id = aircraft.preset_id,
                        configuration_id = configuration.preset_configuration_id,
                        "Aircraft preset is unknown"
                    );
                }
            }
        }
    }

    pub fn writer(self) -> impl Fn(AircraftProfiles) + Send + 'static {
        crate::json_file::writer(self.path, "aircraft")
    }
}

/// Creates the permanent IDs of a new aircraft with one configuration.
pub fn new_ids() -> (AircraftId, AircraftConfigurationId) {
    (
        AircraftId(Uuid::new_v4()),
        AircraftConfigurationId(Uuid::new_v4()),
    )
}

#[tauri::command]
pub fn get_aircraft_presets() -> Vec<AircraftPresetOption> {
    AircraftPresetOption::all().collect()
}

/// Replaces all aircraft with a new aircraft from a preset configuration.
///
/// # Errors
///
/// Returns an error if the preset or its configuration does not exist, or if
/// the driver stopped.
#[tauri::command]
pub async fn set_aircraft_preset(
    preset_id: String,
    configuration_id: String,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), String> {
    let (aircraft_id, aircraft_configuration_id) = new_ids();
    let aircraft = AircraftProfiles::from_preset(
        aircraft_id,
        aircraft_configuration_id,
        preset_id,
        configuration_id,
    )
    .map_err(|error| error.to_string())?;
    handle
        .send(ReplaceAircraft(aircraft))
        .await
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{Callbacks, Driver};
    use crate::json_file;
    use crate::test_support::{example_aircraft, invoke};
    use claims::{assert_err, assert_ok, assert_some};
    use serde_json::json;
    use std::path::Path;
    use std::time::Duration;
    use tempfile::tempdir;
    use tracing_test::traced_test;
    use updraft_core::{AirspaceState, SettingsSnapshot};

    /// Returns the only aircraft as `preset/configuration`.
    fn only_preset(profiles: &AircraftProfiles) -> String {
        let [aircraft] = profiles.aircraft() else {
            panic!("expected one aircraft");
        };
        let [configuration] = aircraft.configurations.as_slice() else {
            panic!("expected one configuration");
        };
        let configuration_id = &configuration.preset_configuration_id;
        format!("{}/{configuration_id}", aircraft.preset_id)
    }

    fn file_names(directory: &Path) -> Vec<String> {
        assert_ok!(std::fs::read_dir(directory))
            .map(|entry| assert_ok!(entry).file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    #[traced_test]
    fn missing_file_loads_the_example_aircraft() {
        let directory = assert_ok!(tempdir());

        let profiles = AircraftFile::new(directory.path()).load();

        assert_eq!(only_preset(&profiles), "ls-8/15m");
        assert!(file_names(directory.path()).is_empty());
        assert!(!logs_contain("WARN"));
    }

    #[test]
    #[traced_test]
    fn stored_aircraft_loads_again() {
        let directory = assert_ok!(tempdir());
        let file = AircraftFile::new(directory.path());
        let (id, configuration_id) = new_ids();
        let profiles = assert_ok!(AircraftProfiles::from_preset(
            id,
            configuration_id,
            "ls-8".into(),
            "18m".into(),
        ));

        assert_ok!(json_file::write(&file.path, &profiles));

        assert_eq!(file.load(), profiles);
        assert!(!logs_contain("WARN"));
    }

    #[test]
    #[traced_test]
    fn unreadable_file_is_renamed_and_loads_the_example_aircraft() {
        let directory = assert_ok!(tempdir());
        let path = directory.path().join("aircraft.json");
        assert_ok!(std::fs::write(path, r#"{"aircraft":[]}"#));

        let profiles = AircraftFile::new(directory.path()).load();

        assert_eq!(only_preset(&profiles), "ls-8/15m");
        assert_eq!(file_names(directory.path()), ["aircraft.json.broken"]);
        let broken = directory.path().join("aircraft.json.broken");
        assert_eq!(
            assert_ok!(std::fs::read_to_string(broken)),
            r#"{"aircraft":[]}"#
        );
        assert!(logs_contain("Could not load aircraft"));
    }

    #[test]
    #[traced_test]
    fn unknown_preset_warns_and_keeps_the_aircraft() {
        let directory = assert_ok!(tempdir());
        let (id, configuration_id) = new_ids();
        let stored = json!({
            "activeAircraftId": id,
            "activeConfigurationId": configuration_id,
            "aircraft": [{
                "id": id,
                "presetId": "unknown",
                "configurations": [{ "id": configuration_id, "presetConfigurationId": "15m" }],
            }],
        });
        let path = directory.path().join("aircraft.json");
        assert_ok!(std::fs::write(path, stored.to_string()));

        let profiles = AircraftFile::new(directory.path()).load();

        assert_eq!(only_preset(&profiles), "unknown/15m");
        assert_eq!(file_names(directory.path()), ["aircraft.json"]);
        assert!(logs_contain("Aircraft preset is unknown"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn preset_commands_select_a_listed_preset() {
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            SettingsSnapshot::default(),
            example_aircraft(),
            AirspaceState::none_at_startup(),
            Default::default(),
            Callbacks {
                persist_aircraft: Box::new(move |aircraft| {
                    assert_ok!(persisted_tx.send(aircraft));
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(handle)
            .invoke_handler(tauri::generate_handler![
                get_aircraft_presets,
                set_aircraft_preset
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");

        let presets = assert_ok!(invoke(&app, "get_aircraft_presets", json!({})));
        let option = json!({ "presetId": "ls-8", "configurationId": "18m", "name": "LS 8, 18 m" });
        assert!(assert_some!(presets.as_array()).contains(&option));

        let unknown = json!({ "presetId": "ls-8", "configurationId": "unknown" });
        let error = assert_err!(invoke(&app, "set_aircraft_preset", unknown));
        assert_eq!(error, json!("Unknown aircraft preset"));

        let known = json!({ "presetId": "ls-8", "configurationId": "18m" });
        assert_ok!(invoke(&app, "set_aircraft_preset", known));
        let persisted = assert_some!(persisted_rx.recv().await);
        assert_eq!(only_preset(&persisted), "ls-8/18m");
    }
}
