use std::fs::File;
use std::io::{BufReader, ErrorKind};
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
    /// The next write replaces an unreadable file.
    pub fn load(&self) -> Option<ValuesOfTheDay> {
        self.read().unwrap_or_else(|error| {
            tracing::warn!(path = %self.path.display(), %error, "Could not load values of the day");
            None
        })
    }

    fn read(&self) -> std::io::Result<Option<ValuesOfTheDay>> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(Some(serde_json::from_reader(BufReader::new(file))?))
    }

    pub fn writer(self) -> impl Fn(ValuesOfTheDay) + Send + 'static {
        crate::json_file::writer(self.path, "values of the day")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_file;
    use claims::{assert_none, assert_ok, assert_some_eq};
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
}
