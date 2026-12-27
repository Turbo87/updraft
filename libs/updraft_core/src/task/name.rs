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

impl TaskName {
    /// Returns the name for a copy of the task: this name with the lowest number from 2 on that is not in
    /// `used`, for example "Task A (2)".
    ///
    /// The number replaces the one that this name has, so a copy of a copy is "Task A (3)".
    pub(super) fn of_copy(&self, used: &[&TaskName]) -> Self {
        let numbered = self.0.strip_suffix(')');
        let numbered = numbered.and_then(|text| text.rsplit_once(" ("));
        let is_number = |text: &str| !text.is_empty() && text.bytes().all(|it| it.is_ascii_digit());
        let base = match numbered {
            Some((base, number)) if is_number(number) => base,
            _ => &self.0,
        };
        let mut names = (2_u32..).map(|number| Self(format!("{base} ({number})")));
        let name = names.find(|name| !used.contains(&name));
        name.expect("there are more numbers than tasks")
    }
}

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

    #[test]
    fn a_copy_replaces_only_a_number_at_the_end_of_the_name() {
        let name = |name: &str| assert_ok!(TaskName::try_from(name.to_owned()));
        let used = [name("Task A"), name("Task A (2)"), name("Task A (4)")];
        for (original, copy) in [
            ("Task A", "Task A (3)"),
            ("Task A (2)", "Task A (3)"),
            ("Task A (4)", "Task A (3)"),
            ("Task B", "Task B (2)"),
            ("Task B (300 km)", "Task B (300 km) (2)"),
            ("Task B ()", "Task B () (2)"),
            ("Task(2)", "Task(2) (2)"),
            ("(2)", "(2) (2)"),
        ] {
            let used: Vec<_> = used.iter().collect();
            assert_eq!(name(original).of_copy(&used), name(copy));
        }
    }
}
