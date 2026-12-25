//! The input that changes the data that the pilot saved for traffic targets.

use super::Core;
use crate::effect::Effect;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::time::Timestamp;
use crate::topic::Topic;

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
        if records == *core.traffic.records() {
            return Update::empty();
        }
        core.traffic.set_records(records.clone());
        Update::effects(vec![
            Effect::emit(Topic::TrafficRecords(records.clone())),
            Effect::PersistTrafficRecords(records),
        ])
    }
}
