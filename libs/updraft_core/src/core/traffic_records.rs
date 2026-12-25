//! The input that changes the data that the pilot saved for traffic targets.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::traffic::{TrafficRecords, TrafficUpdate};

impl Core {
    fn replace_traffic_records(&mut self, records: TrafficRecords) -> Update<()> {
        if records == *self.traffic.records() {
            return Update::empty();
        }
        self.traffic.set_records(records.clone());
        Update::effects(vec![
            Effect::emit(Topic::TrafficRecords(records.clone())),
            Effect::PersistTrafficRecords(records),
        ])
    }
}

/// Marks an aircraft as a buddy, or removes the mark with `None`.
///
/// The aircraft does not have to be in the traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SetBuddyColor {
    pub radio_id: crate::RadioId,
    pub color: Option<crate::BuddyColor>,
}

impl Sealed for SetBuddyColor {}

impl Input for SetBuddyColor {
    type Response = ();

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let mut records = core.traffic.records().clone();
        records.set_buddy_color(self.radio_id, self.color);
        core.replace_traffic_records(records)
    }
}

/// Replaces all values that the pilot entered for an aircraft.
///
/// The aircraft does not have to be in the traffic. The values must come from
/// [`GetEnteredChanges`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetEnteredValues {
    pub radio_id: crate::RadioId,
    pub values: crate::EnteredValues,
}

impl Sealed for SetEnteredValues {}

impl Input for SetEnteredValues {
    type Response = ();

    fn apply_to(self, core: &mut Core, at: Timestamp) -> Update<()> {
        let mut records = core.traffic.records().clone();
        records.set_entered_values(self.radio_id, self.values);
        let mut update = core.replace_traffic_records(records);
        if update.effects.is_empty() {
            return update;
        }

        let id = self.radio_id.into();
        core.update_recent_names(|recent| recent == id);
        core.update_report_identities(id);
        let changes = core.traffic.republish(id);
        if let Some(delta) = core.traffic.published_delta(changes, &core.flarmnet, at) {
            let topic = Topic::Traffic(TrafficUpdate::Delta(delta));
            update.effects.push(Effect::emit(topic));
        }
        update
    }
}

/// Returns the values that the core must store after an edit, see
/// [`EnteredValues::without_received()`](crate::EnteredValues::without_received).
///
/// Each mode can receive other values. The mode that the pilot sees must handle this input, and
/// then all modes store the response with [`SetEnteredValues`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetEnteredChanges {
    pub radio_id: crate::RadioId,
    pub values: crate::EnteredValues,
}

impl Sealed for GetEnteredChanges {}

impl Input for GetEnteredChanges {
    type Response = crate::EnteredValues;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let received = core
            .traffic
            .received_values(self.radio_id.into(), &core.flarmnet);
        Update::empty().with_response(self.values.without_received(&received))
    }
}
