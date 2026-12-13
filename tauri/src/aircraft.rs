use std::fs::File;
use std::io::{BufReader, ErrorKind};
use std::path::PathBuf;
use updraft_core::{AircraftConfigurationId, AircraftId, AircraftProfiles};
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_file;
    use claims::assert_ok;
    use serde_json::json;
    use std::path::Path;
    use tempfile::tempdir;
    use tracing_test::traced_test;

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
}
