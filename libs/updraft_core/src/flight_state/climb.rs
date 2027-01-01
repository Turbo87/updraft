//! Collects the climbs of a flight from its circling phases.

use super::{Fix, seconds_between};
use crate::UtcInstant;
use std::collections::VecDeque;

/// The longest time in seconds between two circling phases of one climb. A pilot often leaves the circle
/// for a moment to center the thermal again.
const MAX_BREAK: f64 = 40.;

/// One or more circling phases with only short breaks between them, also without a gain of height.
#[derive(Clone, Copy, Debug)]
pub struct Climb {
    pub start: UtcInstant,
    pub end: UtcInstant,
    /// The heights in meters. Only their difference has a meaning.
    start_height: f64,
    end_height: f64,
}

impl Climb {
    pub fn seconds(&self) -> f64 {
        seconds_between(self.start, self.end)
    }

    /// Returns the gain of height in meters, which is negative after a loss.
    pub fn gain(&self) -> f64 {
        self.end_height - self.start_height
    }
}

#[derive(Clone, Debug, Default)]
pub struct ClimbDetection {
    /// The first and the last fix of the present circling phase.
    circling: Option<(Fix, Fix)>,
    /// The climbs without the present circling phase. This phase can continue the last climb later.
    climbs: Vec<Climb>,
}

impl ClimbDetection {
    /// Adds the newest of these last `fixes`. `circling_since` is the start of the circling in free flight.
    pub fn circle(&mut self, fixes: &VecDeque<Fix>, circling_since: UtcInstant) {
        let start = self.circling.map(|(start, _)| start);
        let start = start.or_else(|| fix_at(fixes, circling_since));
        self.circling = start.zip(fixes.back().copied());
    }

    /// Ends the present circling phase, if there is one. `straight_since` is the start of the straight flight.
    /// Without it, for example after a gap, the phase ends at its last fix.
    pub fn end_circling(&mut self, fixes: &VecDeque<Fix>, straight_since: Option<UtcInstant>) {
        let Some((start, last)) = self.circling.take() else {
            return;
        };
        let end = straight_since.and_then(|utc| fix_at(fixes, utc));
        let end = end.unwrap_or(last);
        let Some((start_height, end_height)) = start.height.zip(end.height) else {
            return;
        };
        let (start, end) = (start.sample.utc, end.sample.utc);
        match self.climbs.last_mut() {
            Some(climb) if seconds_between(climb.end, start) <= MAX_BREAK => {
                climb.end = end;
                climb.end_height = end_height;
            }
            _ => self.climbs.push(Climb {
                start,
                end,
                start_height,
                end_height,
            }),
        }
    }

    /// Forgets the present circling phase.
    pub fn cancel_circling(&mut self) {
        self.circling = None;
    }

    /// Returns the completed climbs in time order.
    pub fn climbs(&self) -> &[Climb] {
        &self.climbs
    }
}

/// Returns the first fix at or after this time.
fn fix_at(fixes: &VecDeque<Fix>, utc: UtcInstant) -> Option<Fix> {
    fixes.iter().find(|fix| fix.sample.utc >= utc).copied()
}
