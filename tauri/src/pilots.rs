use crate::json_file;
use crate::modes::SharedSetup;
use std::path::PathBuf;
use updraft_core::{ChangePilot, PilotChange, PilotId, Pilots};
use uuid::Uuid;

const FILE_NAME: &str = "pilots.json";

/// The file that stores all pilots and the active selection.
#[derive(Clone, Debug)]
pub struct PilotsFile {
    path: PathBuf,
}

impl PilotsFile {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: config_dir.into().join(FILE_NAME),
        }
    }

    /// Loads the pilots, or creates one pilot without a usable one in the file.
    ///
    /// An invalid value loads its default.
    pub fn load(&self) -> Pilots {
        json_file::load(&self.path, "pilots")
            .unwrap_or_else(|| Pilots::new_installation(PilotId(Uuid::new_v4())))
    }

    pub fn writer(self) -> impl Fn(Pilots) + Send + 'static {
        json_file::writer(self.path, "pilots")
    }
}

/// Changes one value of a pilot.
///
/// # Errors
///
/// Returns an error if the pilot is unknown, or if the driver stopped.
#[tauri::command]
pub async fn change_pilot(
    pilot_id: PilotId,
    change: PilotChange,
    setup: SharedSetup,
) -> Result<(), String> {
    let modes = setup.lock().await;
    let result = modes.send(ChangePilot { pilot_id, change }).await;
    result
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::{Callbacks, Driver, StoredState};
    use crate::test_support::invoke;
    use claims::{assert_err, assert_ok, assert_some};
    use serde_json::json;
    use std::time::Duration;
    use tempfile::tempdir;
    use tracing_test::traced_test;

    #[test]
    #[traced_test]
    fn missing_file_loads_one_pilot_and_the_stored_pilot_loads_again() {
        let directory = assert_ok!(tempdir());
        let file = PilotsFile::new(directory.path());

        let pilots = file.load();
        let json = assert_ok!(serde_json::to_value(&pilots));
        assert_eq!(assert_some!(json["pilots"].as_array()).len(), 1);
        assert_eq!(json["pilots"][0]["mass"], 85.0);

        assert_ok!(json_file::write(&file.path, &pilots));
        assert_eq!(file.load(), pilots);
        assert!(!logs_contain("WARN"));
    }

    /// Loads a file with this content.
    fn load(stored: &str) -> serde_json::Value {
        let directory = assert_ok!(tempdir());
        let path = directory.path().join(FILE_NAME);
        assert_ok!(std::fs::write(&path, stored));
        let pilots = PilotsFile::new(directory.path()).load();
        assert_eq!(assert_ok!(std::fs::read_to_string(path)), stored);
        assert_ok!(serde_json::to_value(pilots))
    }

    #[test]
    #[traced_test]
    fn invalid_masses_load_their_default_and_the_other_values_stay() {
        let id = Uuid::from_u128(1);
        let mut stored = json!({
            "activePilotId": id,
            "pilots": [{ "id": id, "name": "Otto", "mass": -1.0, "secondPersonMass": 70.0 }],
        });

        let pilots = load(&stored.to_string());

        stored["pilots"][0]["mass"] = json!(85.0);
        assert_eq!(pilots, stored);
        assert!(logs_contain("pilots[0].mass"));
    }

    #[test]
    fn missing_active_pilot_selects_the_first_pilot() {
        let id = Uuid::from_u128(1);
        let pilot = json!({ "id": id, "name": "Otto", "mass": 90.0, "secondPersonMass": 70.0 });
        for active in [json!("invalid"), json!(Uuid::from_u128(2))] {
            let stored = json!({ "activePilotId": active, "pilots": [pilot] });
            let pilots = load(&stored.to_string());
            assert_eq!(pilots, json!({ "activePilotId": id, "pilots": [pilot] }));
        }
    }

    #[test]
    #[traced_test]
    fn file_without_usable_pilots_loads_a_new_pilot() {
        for stored in [r#"{"pilots":[]}"#, "{"] {
            let pilots = load(stored);
            assert_eq!(assert_some!(pilots["pilots"].as_array()).len(), 1);
        }
        assert!(logs_contain("Could not load pilots"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn change_command_changes_the_values_of_the_pilot() {
        let id = PilotId(Uuid::new_v4());
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState {
                pilots: Pilots::new_installation(id),
                ..StoredState::default()
            },
            Callbacks {
                persist_pilots: Box::new(move |pilots| assert_ok!(persisted_tx.send(pilots))),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![change_pilot])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let change = |change| {
            let arguments = json!({ "pilotId": id, "change": change });
            invoke(&app, "change_pilot", arguments)
        };

        for (value, field) in [
            (json!({ "type": "name", "name": "Otto" }), "name"),
            (json!({ "type": "mass", "mass": 92.5 }), "mass"),
            (
                json!({ "type": "secondPersonMass", "secondPersonMass": 70.0 }),
                "secondPersonMass",
            ),
        ] {
            assert_ok!(change(value.clone()));
            let persisted = assert_some!(persisted_rx.recv().await);
            let persisted = assert_ok!(serde_json::to_value(persisted));
            assert_eq!(persisted["pilots"][0][field], value[field]);
        }
        assert_err!(change(json!({ "type": "mass", "mass": 0.0 })));
    }
}
