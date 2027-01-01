//! Detects circling from the rotation of the ground velocity.
//!
//! This is independent of the circling wind, which fits circles to the live ground velocity. The
//! samples do not contain that velocity, so a restart cannot repeat the fit.

use super::figure_eight::FigureEightDetection;
use super::{Fix, MAX_GAP, MAX_SPEED};
use crate::topic::{FlightStateStatus, Turn, TurnValue};
use crate::{Sample, UtcInstant};
use updraft_geo::CheapRuler;

// All times are in seconds, all speeds in meters per second, and all angles in degrees. Angles and
// turn rates to the right are positive.

/// The time constant of the turn rate filter. It suppresses gusts and short corrections.
const FILTER_TIME: f64 = 4.;
/// The turn rate that starts a turn. A circle at this rate takes 72 s.
const START_RATE: f64 = 5.;
/// The turn rate that ends a turn. A circle at this rate takes 180 s.
const END_RATE: f64 = 2.;
/// The time below [`END_RATE`] that ends a turn. It bridges a correction of the circle.
const STRAIGHT_TIME: f64 = 8.;
/// The time that the filtered rate of a normal circle needs to fall below [`END_RATE`].
const FILTER_DELAY: f64 = 2. * FILTER_TIME;
/// The angle that confirms circling. A course reversal has less.
const CIRCLING_ANGLE: f64 = 180.;
/// The lowest airspeed of a glider in a turn.
const MIN_AIRSPEED: f64 = 20.;
/// A longer interval between two fixes shows no turn and no straight flight, because the glider can
/// fly most of a circle in it. The value stays the same.
const MAX_INTERVAL: f64 = 15.;
/// With longer fix intervals, a glider can turn by half a circle between two fixes. The side of the
/// rotation is then not clear.
const MAX_CLEAR_INTERVAL: f64 = 5.;
/// A larger rotation to the other side after such an interval continues the turn.
const MAX_CLEAR_ANGLE: f64 = 120.;

/// Derives the [`Turn`] from the fixes of one flight recording.
#[derive(Clone, Debug, Default)]
pub struct TurnDetection {
    /// The last fix with a new position.
    last: Option<Fix>,
    /// The ground velocity up to `last`.
    velocity: Option<Velocity>,
    /// The filtered turn rate.
    rate: f64,
    /// The rotation to the side of `rate`.
    rotation: Option<Rotation>,
    /// The present turn. Its angle has the sign of its side, except for corrections.
    turn: Option<(Side, Rotation)>,
    straight_since: Option<UtcInstant>,
    confirmed: Option<(TurnValue, UtcInstant)>,
    figure_eight: FigureEightDetection,
}

/// The mean ground velocity between two fixes.
#[derive(Clone, Copy, Debug)]
struct Velocity {
    /// The time between the fixes.
    interval: f64,
    east: f64,
    north: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Rotation {
    pub since: UtcInstant,
    pub angle: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl TurnDetection {
    /// Adds the next fix. Its UTC must be later than the UTC of the fix before it.
    pub fn observe(&mut self, fix: &Fix) {
        let last = self.last.filter(|it| it.seconds_until(fix) <= MAX_GAP);
        let Some(last) = last else {
            *self = Self::starting_at(*fix);
            return;
        };
        // A GPS receiver can repeat its last position in flight. Such a fix counts as missing.
        if fix.sample.position == last.sample.position {
            if self.velocity.is_none() && self.state().is_none() {
                *self = Self::starting_at(*fix);
            }
            return;
        }
        self.last = Some(*fix);
        if last.speed_to(fix) > MAX_SPEED || last.seconds_until(fix) > MAX_INTERVAL {
            self.velocity = None;
            self.straight_since = None;
            return;
        }
        let velocity = Velocity::between(&last, fix);
        if let Some(previous) = self.velocity.replace(velocity) {
            let Sample { position, utc, .. } = fix.sample;
            self.update(&previous, &velocity, last.sample.utc, utc);
            self.figure_eight.observe(self.turn, position, utc);
        }
    }

    /// Returns the filtered turn rate in degrees per second.
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// Returns the start of the present figure-eight pattern.
    pub fn figure_eight_since(&self) -> Option<UtcInstant> {
        self.figure_eight.since()
    }

    /// Returns the confirmed value and its start.
    pub fn confirmed(&self) -> Option<(TurnValue, UtcInstant)> {
        self.confirmed
    }

    pub fn state(&self) -> Option<Turn> {
        let confirmed = self.confirmed.map(|(value, _)| value);
        let turn = self.turn.map(|(side, turn)| (side.value(), turn.since));
        let provisional = turn.filter(|(value, _)| Some(*value) != confirmed);
        let status = match provisional {
            Some(_) => FlightStateStatus::Provisional,
            None => FlightStateStatus::Confirmed,
        };
        let (value, since) = provisional.or(self.confirmed)?;
        Some(Turn {
            value,
            since: since.unix_milliseconds(),
            status,
        })
    }

    fn starting_at(fix: Fix) -> Self {
        Self {
            last: Some(fix),
            straight_since: Some(fix.sample.utc),
            ..Self::default()
        }
    }

    /// Adds the velocity from `start` to `end`.
    fn update(&mut self, old: &Velocity, new: &Velocity, start: UtcInstant, end: UtcInstant) {
        let angle = self.rotation_between(old, new);
        // The two velocities are the velocities at the centers of their intervals.
        let interval = (old.interval + new.interval) / 2.;
        let weight = 1. - (-interval / FILTER_TIME).exp();
        self.rate += weight * (angle / interval - self.rate);

        let is_slow = self.rate.abs() < END_RATE;
        let same_side = |it: &Rotation| !is_slow && self.rate * it.angle >= 0.;
        let mut rotation = self.rotation.filter(same_side).unwrap_or(Rotation {
            since: start,
            angle: 0.,
        });
        rotation.angle += angle;
        self.rotation = Some(rotation);
        if let Some((_, turn)) = &mut self.turn {
            turn.angle += angle;
        }

        let side = Side::of(self.rate);
        let turns_back = self.turn.is_some_and(|(turn_side, _)| turn_side != side);
        if self.rate.abs() >= START_RATE {
            self.straight_since = None;
            if self.turn.is_none() || turns_back {
                self.turn = Some((side, rotation));
            }
        } else if is_slow || turns_back {
            let since = *self.straight_since.get_or_insert(start);
            if super::seconds_between(since, end) >= STRAIGHT_TIME {
                self.turn = None;
                self.confirm_straight(since);
            }
        } else {
            self.straight_since = None;
        }

        if let Some((side, turn)) = self.turn
            && turn.angle * side.sign() >= CIRCLING_ANGLE
        {
            self.confirm(side.value(), turn.since);
        }
    }

    fn confirm_straight(&mut self, since: UtcInstant) {
        let delay = if self.confirmed.is_some() {
            FILTER_DELAY
        } else {
            0.
        };
        let since = since.unix_milliseconds() - (delay * 1_000.) as i64;
        let since = UtcInstant::from_unix_milliseconds(since);
        self.confirm(TurnValue::Straight, since);
    }

    fn confirm(&mut self, value: TurnValue, since: UtcInstant) {
        if self.confirmed.is_none_or(|(before, _)| before != value) {
            self.confirmed = Some((value, since));
        }
    }

    /// Returns the rotation from the old to the new velocity.
    ///
    /// Near zero ground speed, a small change of the heading can reverse the track. A turn at
    /// [`MIN_AIRSPEED`] changes the velocity by a known amount in any wind, so the change of the
    /// velocity limits the rotation.
    fn rotation_between(&self, old: &Velocity, new: &Velocity) -> f64 {
        let cross = old.north * new.east - old.east * new.north;
        let dot = old.north * new.north + old.east * new.east;
        let angle = cross.atan2(dot).to_degrees();
        if let Some((side, _)) = self.turn {
            let is_clear = new.interval <= MAX_CLEAR_INTERVAL || angle.abs() <= MAX_CLEAR_ANGLE;
            if !is_clear && Side::of(angle) != side {
                return angle + 360. * side.sign();
            }
        }
        let change = (new.east - old.east).hypot(new.north - old.north);
        let half_turn = (change / (2. * MIN_AIRSPEED)).min(1.).asin();
        let limit = 2. * half_turn.to_degrees();
        angle.clamp(-limit, limit)
    }
}

impl Velocity {
    fn between(from: &Fix, to: &Fix) -> Self {
        let (start, end) = (from.sample.position, to.sample.position);
        let ruler = CheapRuler::new(start.latitude());
        let bearing = ruler.bearing(start, end);
        let interval = from.seconds_until(to);
        let speed = ruler.distance(start, end).as_meters() / interval;
        let (sin, cos) = bearing.sin_cos();
        Self {
            interval,
            east: speed * sin,
            north: speed * cos,
        }
    }
}

impl Side {
    fn of(angle: f64) -> Self {
        if angle < 0. { Self::Left } else { Self::Right }
    }

    pub fn sign(self) -> f64 {
        match self {
            Self::Left => -1.,
            Self::Right => 1.,
        }
    }

    fn value(self) -> TurnValue {
        match self {
            Self::Left => TurnValue::CirclingLeft,
            Self::Right => TurnValue::CirclingRight,
        }
    }
}
