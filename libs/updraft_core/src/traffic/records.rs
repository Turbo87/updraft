use crate::RadioId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The color that marks a target as a buddy.
///
/// Most colors are paler than the colors with another meaning on the map, such as the red of an
/// urgent warning. Blue is darker than the light blue of sink.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum BuddyColor {
    Green,
    Blue,
    Yellow,
    Violet,
    Pink,
    Cyan,
    White,
    Grey,
    Peach,
    Red,
}

/// The data that the pilot saved for the aircraft with one [`RadioId`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct TrafficRecord {
    /// The color of a buddy, or `null` if the aircraft is not a buddy.
    pub buddy_color: Option<BuddyColor>,
    /// The last color of a removed buddy. It is `null` for a buddy and for an aircraft that was
    /// never one.
    pub last_buddy_color: Option<BuddyColor>,
}

/// The data that the pilot saved for traffic targets, with at most one record for each radio ID.
///
/// A target with another type of ID has no record, because its ID can change.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TrafficRecords(BTreeMap<RadioId, TrafficRecord>);

impl TrafficRecords {
    /// Marks an aircraft as a buddy, or removes the mark with `None` and keeps its last color.
    pub fn set_buddy_color(&mut self, radio_id: RadioId, color: Option<BuddyColor>) {
        if color.is_some() {
            let record = self.0.entry(radio_id).or_default();
            record.buddy_color = color;
            record.last_buddy_color = None;
        } else if let Some(record) = self.0.get_mut(&radio_id)
            && let Some(color) = record.buddy_color.take()
        {
            record.last_buddy_color = Some(color);
        }
    }
}
