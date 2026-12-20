use crate::json_file;
use std::path::PathBuf;
use updraft_core::ValuesOfTheDay;

const FILE_NAME: &str = "values-of-the-day.json";

/// The file that stores the values of the day and the time when Updraft last
/// ran.
#[derive(Clone, Debug)]
pub struct ValuesOfTheDayFile {
    path: PathBuf,
}

impl ValuesOfTheDayFile {
    pub fn new(config_dir: impl Into<PathBuf>) -> Self {
        Self {
            path: config_dir.into().join(FILE_NAME),
        }
    }

    /// Loads the stored values, or `None` without a usable file.
    ///
    /// An invalid value loads its default. Without a valid time, the age of the values is not
    /// known, so this returns `None`.
    pub fn load(&self) -> Option<ValuesOfTheDay> {
        json_file::load(&self.path, "values of the day")
    }

    pub fn writer(self) -> impl Fn(ValuesOfTheDay) + Send + 'static {
        json_file::writer(self.path, "values of the day")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
    use serde_json::json;
    use tempfile::tempdir;
    use tracing_test::traced_test;

    #[test]
    #[traced_test]
    fn missing_file_loads_no_values() {
        let directory = assert_ok!(tempdir());

        assert_none!(ValuesOfTheDayFile::new(directory.path()).load());
        assert!(!logs_contain("WARN"));
    }

    #[test]
    #[traced_test]
    fn stored_values_load_again() {
        let directory = assert_ok!(tempdir());
        let file = ValuesOfTheDayFile::new(directory.path());
        let values: ValuesOfTheDay = assert_ok!(serde_json::from_value(json!({
            "lastRan": 1_767_268_800_000_i64,
            "glidePerformance": { "macCready": 1.5, "bugs": 10.0, "water": { "wing": 100.5 } },
            "qnh": 1008.0,
        })));

        assert_ok!(json_file::write(&file.path, &values));

        assert_some_eq!(file.load(), values);
        assert!(!logs_contain("WARN"));
    }

    #[test]
    #[traced_test]
    fn unreadable_file_warns_and_loads_no_values() {
        let directory = assert_ok!(tempdir());
        assert_ok!(std::fs::write(directory.path().join(FILE_NAME), "{"));

        assert_none!(ValuesOfTheDayFile::new(directory.path()).load());
        assert!(logs_contain("Could not load values of the day"));
    }

    /// Loads values with this change of one field.
    fn load_changed(field: &str, value: serde_json::Value) -> Option<ValuesOfTheDay> {
        let directory = assert_ok!(tempdir());
        let mut stored = json!({
            "lastRan": 1_767_268_800_000_i64,
            "glidePerformance": { "macCready": 1.5, "bugs": 10.0, "water": { "wing": 100.5 } },
            "qnh": 1008.0,
            "load": { "secondPerson": null, "baggage": 5.0 },
        });
        *assert_some!(stored.pointer_mut(field)) = value;
        let path = directory.path().join(FILE_NAME);
        assert_ok!(std::fs::write(path, stored.to_string()));
        ValuesOfTheDayFile::new(directory.path()).load()
    }

    #[test]
    #[traced_test]
    fn invalid_values_load_their_defaults_and_the_other_values_stay() {
        for (field, default) in [
            ("/glidePerformance/macCready", json!(0.0)),
            ("/glidePerformance/bugs", json!(0.0)),
            ("/qnh", json!(1013.0)),
            ("/load/baggage", json!(0.0)),
        ] {
            let values = assert_some!(load_changed(field, json!("invalid")));
            assert_some_eq!(load_changed(field, default), values);
        }
        assert!(logs_contain("glidePerformance.macCready"));
    }

    #[test]
    #[traced_test]
    fn invalid_time_loads_no_values() {
        assert_none!(load_changed("/lastRan", json!("invalid")));
        assert!(logs_contain("Could not load values of the day"));
    }
}
