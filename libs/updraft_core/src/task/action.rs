use super::TaskPoint;
use crate::UtcInstant;
use serde::{Deserialize, Serialize};

/// An action of the pilot in flight that changes the progress of the task.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TaskAction {
    Select(TaskSelection),
    /// The pilot accepted a start.
    AcceptStart {
        /// The UTC of the start, and not of the tap, in Unix milliseconds.
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        utc: UtcInstant,
    },
}

impl TaskAction {
    /// Returns the time from which the action applies.
    pub fn utc(&self) -> UtcInstant {
        match self {
            Self::Select(selection) => selection.utc,
            Self::AcceptStart { utc } => *utc,
        }
    }

    /// Returns whether the action applies before the track between two fixes with these times.
    ///
    /// The track with an accepted start comes before the action.
    pub fn is_before_track(&self, from: UtcInstant, to: UtcInstant) -> bool {
        match self {
            Self::Select(selection) => selection.utc < to,
            Self::AcceptStart { utc } => *utc < from,
        }
    }
}

/// A selection of the next point by the pilot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaskSelection {
    /// The ID of the selected point. When an edit removes this point, the ID of the following one comes
    /// after it, and so on.
    ///
    /// The selection applies to the first of these points that the task has. The undo of a removal thus
    /// also brings the selection back.
    pub points: Vec<u32>,
    /// The UTC of the last recorded fix before the selection, in Unix milliseconds.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub utc: UtcInstant,
}

impl TaskSelection {
    pub fn new(id: u32, utc: UtcInstant) -> Self {
        let points = vec![id];
        Self { points, utc }
    }

    /// Returns the index in [`Self::points`] and the index in the `route` of the point to which the
    /// selection applies, or `None` when the route has none of its points.
    pub fn find(&self, route: &[TaskPoint]) -> Option<(usize, usize)> {
        let mut ids = self.points.iter().enumerate();
        ids.find_map(|(entry, id)| Some((entry, route.iter().position(|it| it.id == *id)?)))
    }

    /// Adds the following point when an edit removes the point to which the selection applies.
    pub fn follow_edit(&mut self, before: &[TaskPoint], after: &[TaskPoint]) {
        let Some((entry, index)) = self.find(before) else {
            return;
        };
        let mut remaining = before[index..].iter().map(|point| point.id);
        let following = remaining.find(|id| after.iter().any(|point| point.id == *id));
        if following != Some(self.points[entry]) {
            self.points.truncate(entry + 1);
            self.points.extend(following);
        }
    }
}
