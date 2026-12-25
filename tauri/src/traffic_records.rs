use crate::json_file;
use crate::modes::{CommandMode, SharedSetup};
use std::path::PathBuf;
use updraft_core::{
    BuddyColor, EnteredValues, GetEnteredChanges, RadioId, SetBuddyColor, SetEnteredValues,
    TrafficRecords,
};

const FILE_NAME: &str = "traffic_records.json";

/// The file that stores the data that the pilot saved for traffic targets.
#[derive(Clone, Debug)]
pub struct TrafficRecordsFile {
    path: PathBuf,
}

impl TrafficRecordsFile {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: config_dir.into().join(FILE_NAME),
        }
    }

    /// Loads the records, or returns no records without a usable file.
    ///
    /// This ignores a record with an invalid radio ID. In other records, it ignores only the
    /// invalid values.
    pub fn load(&self) -> TrafficRecords {
        json_file::load(&self.path, "traffic records").unwrap_or_default()
    }

    pub fn writer(self) -> impl Fn(TrafficRecords) + Send + 'static {
        json_file::writer(self.path, "traffic records")
    }
}

/// Marks an aircraft as a buddy, or removes the mark with `null`.
///
/// # Errors
///
/// Returns an error if the driver stopped.
#[tauri::command]
pub async fn set_buddy_color(
    radio_id: RadioId,
    color: Option<BuddyColor>,
    setup: SharedSetup,
) -> Result<(), String> {
    let modes = setup.lock().await;
    let result = modes.send(SetBuddyColor { radio_id, color }).await;
    result.map_err(|error| error.to_string())
}

/// Replaces all values that the pilot entered for an aircraft.
///
/// This does not store a value that is equal to the received one in the mode that the pilot sees.
///
/// # Errors
///
/// Returns an error if a driver stopped.
#[tauri::command]
pub async fn set_entered_values(
    radio_id: RadioId,
    values: EnteredValues,
    mode: CommandMode,
    setup: SharedSetup,
) -> Result<(), String> {
    let modes = setup.lock().await;
    let changes = GetEnteredChanges { radio_id, values };
    let values = mode.driver.send(changes).await;
    let values = values.map_err(|error| error.to_string())?;
    let result = modes.send(SetEnteredValues { radio_id, values }).await;
    result.map_err(|error| error.to_string())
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
    use updraft_core::TrafficRecord;

    #[test]
    #[traced_test]
    fn missing_file_loads_no_records_and_the_stored_records_load_again() {
        let directory = assert_ok!(tempdir());
        let file = TrafficRecordsFile::new(directory.path());
        assert_eq!(file.load(), TrafficRecords::default());

        let mut records = TrafficRecords::default();
        let [green, removed] = ["DD1234", "3E0001"].map(|id| assert_ok!(id.parse()));
        let entered = json!({ "pilot": "Example Pilot", "frequency": "123.505" });
        records.set_entered_values(green, assert_ok!(serde_json::from_value(entered)));
        records.set_buddy_color(green, Some(BuddyColor::Green));
        records.set_buddy_color(removed, Some(BuddyColor::Blue));
        records.set_buddy_color(removed, None);
        assert_ok!(json_file::write(&file.path, &records));

        assert_eq!(file.load(), records);
        assert!(!logs_contain("WARN"));
    }

    /// Returns a complete record with these fields. All others have no value.
    fn record(fields: serde_json::Value) -> serde_json::Value {
        let record: TrafficRecord = assert_ok!(serde_json::from_value(fields));
        assert_ok!(serde_json::to_value(record))
    }

    /// Loads a file with this content.
    fn load(stored: &str) -> serde_json::Value {
        let directory = assert_ok!(tempdir());
        assert_ok!(std::fs::write(directory.path().join(FILE_NAME), stored));
        let records = TrafficRecordsFile::new(directory.path()).load();
        assert_ok!(serde_json::to_value(records))
    }

    #[test]
    #[traced_test]
    fn invalid_values_are_ignored_and_the_other_values_stay() {
        let green = record(json!({ "buddyColor": "green" }));
        let stored = json!({
            "DD1234": green,
            "3E0001": { "buddyColor": "brown", "lastBuddyColor": "blue" },
            "3E0002": { "entered": { "pilot": 5, "frequency": "99.5", "note": "Tow pilot" } },
            "random:ABC123": green,
        });

        let expected = json!({
            "DD1234": green,
            "3E0001": record(json!({ "lastBuddyColor": "blue" })),
            "3E0002": record(json!({ "entered": { "note": "Tow pilot" } })),
        });
        assert_eq!(load(&stored.to_string()), expected);
        assert!(logs_contain("3E0001.buddyColor"));
        assert!(logs_contain("3E0002.entered.pilot"));
        assert!(logs_contain("3E0002.entered.frequency"));
        assert!(logs_contain("random:ABC123"));
    }

    #[test]
    #[traced_test]
    fn unusable_file_loads_no_records() {
        assert_eq!(load("{"), json!({}));
        assert!(logs_contain("Could not load traffic records"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn command_sets_and_removes_the_color_of_a_radio_id() {
        let (persisted_tx, mut persisted_rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = Driver::spawn(
            StoredState::default(),
            Callbacks {
                persist_traffic_records: Box::new(move |records| {
                    assert_ok!(persisted_tx.send(records))
                }),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(handle))
            .invoke_handler(tauri::generate_handler![set_buddy_color])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the mock app should build");
        let set = |radio_id, color| {
            let arguments = json!({ "radioId": radio_id, "color": color });
            invoke(&app, "set_buddy_color", arguments)
        };

        for (color, fields) in [
            (json!("cyan"), json!({ "buddyColor": "cyan" })),
            (json!(null), json!({ "lastBuddyColor": "cyan" })),
        ] {
            assert_ok!(set("DD1234", color));
            let persisted = assert_some!(persisted_rx.recv().await);
            let persisted = assert_ok!(serde_json::to_value(persisted));
            assert_eq!(persisted, json!({ "DD1234": record(fields) }));
        }
        assert_err!(set("random:ABC123", json!("cyan")));
        assert_err!(set("DD1234", json!("brown")));
    }
}
