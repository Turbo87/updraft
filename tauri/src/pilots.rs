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

    /// Loads the pilots, or creates one pilot without a usable file.
    ///
    /// This renames an unreadable file to `pilots.json.broken`.
    pub fn load(&self) -> Pilots {
        crate::json_file::load_or_rename(&self.path, "pilots")
            .unwrap_or_else(|| Pilots::new_installation(PilotId(Uuid::new_v4())))
    }

    pub fn writer(self) -> impl Fn(Pilots) + Send + 'static {
        crate::json_file::writer(self.path, "pilots")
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
    use crate::json_file;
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

    #[test]
    #[traced_test]
    fn file_without_the_active_pilot_is_renamed() {
        let directory = assert_ok!(tempdir());
        let stored = json!({ "activePilotId": Uuid::nil(), "pilots": [] }).to_string();
        assert_ok!(std::fs::write(directory.path().join(FILE_NAME), &stored));

        PilotsFile::new(directory.path()).load();

        let broken = std::fs::read_to_string(directory.path().join("pilots.json.broken"));
        assert_eq!(assert_ok!(broken), stored);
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
