use super::{ReceivedValue, ReceivedValues};
use crate::{RadioFrequency, RadioId};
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

/// The data of an aircraft that the pilot entered.
///
/// Each value replaces the value from all other sources. The rule that a short text is a
/// competition ID does not apply, because the pilot selects the field.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct EnteredValues {
    pub competition_id: Option<String>,
    pub registration: Option<String>,
    pub pilot: Option<String>,
    pub aircraft_model: Option<String>,
    pub frequency: Option<RadioFrequency>,
    /// A text about the aircraft, which has no other source.
    pub note: Option<String>,
}

impl EnteredValues {
    /// Removes each value that is equal to the received one, so that a later correction of the
    /// received value arrives. This also removes blank texts and the whitespace around a text.
    pub fn without_received(self, received: &ReceivedValues) -> Self {
        let trimmed = |text: Option<String>| {
            let text = text.map(|text| text.trim().to_owned());
            text.filter(|text| !text.is_empty())
        };
        let changed = |entered, received: &Option<ReceivedValue>| {
            let received = received.as_ref().map(|value| &value.text);
            trimmed(entered).filter(|text| Some(text) != received)
        };
        let frequency = received.frequency.as_ref();
        let frequency = frequency.and_then(|value| value.text.parse().ok());
        Self {
            competition_id: changed(self.competition_id, &received.competition_id),
            registration: changed(self.registration, &received.registration),
            pilot: changed(self.pilot, &received.pilot),
            aircraft_model: changed(self.aircraft_model, &received.aircraft_model),
            frequency: self.frequency.filter(|entered| Some(*entered) != frequency),
            note: trimmed(self.note),
        }
    }
}

/// The data that the pilot saved for the aircraft with one [`RadioId`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct TrafficRecord {
    /// The color of a buddy, or `null` if the aircraft is not a buddy.
    pub buddy_color: Option<BuddyColor>,
    /// The last color of a removed buddy. It is `null` for a buddy and for an aircraft that was
    /// never one.
    pub last_buddy_color: Option<BuddyColor>,
    pub entered: EnteredValues,
}

/// The data that the pilot saved for traffic targets, with at most one record for each radio ID.
///
/// A target with another type of ID has no record, because its ID can change.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TrafficRecords(BTreeMap<RadioId, TrafficRecord>);

impl TrafficRecords {
    /// Returns the values that the pilot entered for an aircraft, or `None` without a record.
    pub fn entered_values(&self, radio_id: RadioId) -> Option<&EnteredValues> {
        self.0.get(&radio_id).map(|record| &record.entered)
    }

    /// Replaces all values that the pilot entered for an aircraft. This removes a record without
    /// any data.
    pub fn set_entered_values(&mut self, radio_id: RadioId, values: EnteredValues) {
        let record = self.0.entry(radio_id).or_default();
        record.entered = values;
        if *record == TrafficRecord::default() {
            self.0.remove(&radio_id);
        }
    }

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
