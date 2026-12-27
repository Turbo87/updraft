//! The name of a task.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

/// The name that the pilot gave to a task. Two tasks can have the same name.
///
/// It has at least one character, and no spaces at its start and its end. Deserialization fails for
/// another text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TaskName(String);

impl TryFrom<String> for TaskName {
    type Error = &'static str;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        if name.is_empty() || name.trim() != name {
            return Err("A task name must not be empty or have spaces around it");
        }
        Ok(Self(name))
    }
}

impl<'de> Deserialize<'de> for TaskName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::try_from(String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok};

    #[test]
    fn a_name_has_a_text_without_spaces_around_it() {
        assert_ok!(TaskName::try_from("Task A".to_owned()));
        for name in ["", " ", "Task A ", "\tTask A"] {
            assert_err!(TaskName::try_from(name.to_owned()), "{name:?}");
        }
    }
}
