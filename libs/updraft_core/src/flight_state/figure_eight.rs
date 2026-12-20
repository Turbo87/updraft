//! Detects figure-eight patterns from the turns of the turn detection.
//!
//! Pilots fly these patterns to stay in the lift of a ridge or a wave. Turns to alternating sides
//! are not sufficient: a pilot who searches for a thermal also flies them, but moves on. The third
//! turn of a pattern is therefore near the first one.

use super::seconds_between;
use super::turn::{Rotation, Side};
use crate::UtcInstant;
use std::ops::RangeInclusive;
use updraft_geo::{CheapRuler, LatLon};

/// The angle of a turn in the pattern, in degrees. A larger turn is a circle.
const TURN_ANGLE: RangeInclusive<f64> = 120.0..=300.0;
/// The longest straight part between two turns, in seconds.
const MAX_STRAIGHT: f64 = 75.;
/// The largest distance between the first and the third turn, as a share of the mean distance
/// between consecutive turns. Turns that move on in one direction have a share of 2.
const MAX_RETURN_SHARE: f64 = 0.8;

/// Finds the pattern in the turns of one flight recording.
#[derive(Clone, Debug, Default)]
pub struct FigureEightDetection {
    /// The present turn of any angle.
    present: Option<PatternTurn>,
    /// The last two finished turns with a [`TURN_ANGLE`], oldest first. They have alternating sides.
    finished: [Option<PatternTurn>; 2],
    since: Option<UtcInstant>,
}

#[derive(Clone, Copy, Debug)]
struct PatternTurn {
    side: Side,
    since: UtcInstant,
    /// The time of the largest angle. The turn detection ends a turn some seconds later.
    end: UtcInstant,
    /// The largest angle to `side` so far.
    angle: f64,
    /// The mean position up to `end`, and the number of positions in it.
    center: LatLon,
    count: u32,
}

impl FigureEightDetection {
    /// Adds the position at `utc` and the turn that the glider flies there.
    pub fn observe(&mut self, turn: Option<(Side, Rotation)>, position: LatLon, utc: UtcInstant) {
        let is_over =
            |it: &mut PatternTurn| turn.is_none_or(|(side, turn)| (side, turn.since) != it.key());
        let ended = self.present.take_if(is_over);
        if let Some(ended) = ended.filter(|it| TURN_ANGLE.contains(&it.angle)) {
            self.finished = [self.finished[1], Some(ended)];
        }
        if let Some((side, turn)) = turn {
            let new = PatternTurn::new(side, turn.since, position);
            let angle = turn.angle * side.sign();
            self.present.get_or_insert(new).add(angle, position, utc);
        }

        if self.is_interrupted(utc) {
            self.finished = [None; 2];
            self.since = None;
        }
        let present = self.present.filter(|it| TURN_ANGLE.contains(&it.angle));
        if let (None, [Some(first), Some(second)], Some(third)) =
            (self.since, self.finished, present)
            && returns(&first, &second, &third)
        {
            self.since = Some(first.since);
        }
    }

    /// Returns the start of the first turn of the present pattern.
    pub fn since(&self) -> Option<UtcInstant> {
        self.since
    }

    /// Returns whether the present movement cannot continue the pattern.
    fn is_interrupted(&self, utc: UtcInstant) -> bool {
        let circles = |it: PatternTurn| it.angle > *TURN_ANGLE.end();
        let [_, last] = self.finished;
        let is_too_late = |last: PatternTurn| {
            let straight_end = self.present.map_or(utc, |it| it.since);
            seconds_between(last.end, straight_end) > MAX_STRAIGHT
        };
        let repeats_side = |last: PatternTurn| {
            let present = self.present.filter(|it| it.angle >= *TURN_ANGLE.start());
            present.is_some_and(|it| it.side == last.side)
        };
        self.present.is_some_and(circles)
            || last.is_some_and(|last| is_too_late(last) || repeats_side(last))
    }
}

impl PatternTurn {
    fn new(side: Side, since: UtcInstant, position: LatLon) -> Self {
        Self {
            side,
            since,
            end: since,
            angle: 0.,
            center: position,
            count: 0,
        }
    }

    fn key(&self) -> (Side, UtcInstant) {
        (self.side, self.since)
    }

    fn add(&mut self, angle: f64, position: LatLon, utc: UtcInstant) {
        if angle <= self.angle {
            return;
        }
        self.angle = angle;
        self.end = utc;
        self.count += 1;
        let ruler = CheapRuler::new(position.latitude());
        let step = ruler.distance(self.center, position) / f64::from(self.count);
        let bearing = ruler.bearing(self.center, position);
        self.center = ruler.destination(self.center, bearing, step);
    }
}

/// Returns whether the third turn is near the first one.
fn returns(first: &PatternTurn, second: &PatternTurn, third: &PatternTurn) -> bool {
    let distance = |a: &PatternTurn, b: &PatternTurn| super::distance(a.center, b.center);
    let width = (distance(first, second) + distance(second, third)) / 2.;
    distance(first, third) <= MAX_RETURN_SHARE * width
}
