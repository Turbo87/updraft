//! Detects the release from several weak signs.
//!
//! No sign alone is sufficient: a tow can turn, fly level, or sink, and a glider can climb directly
//! after the release. The detection therefore adds up the evidence of all signs over time. The
//! weights come from a logistic regression on recorded aerotows with a known release.

use super::{Fix, MAX_GAP, MAX_SPEED, seconds_between};
use crate::topic::{FlightStateStatus, LaunchInProgress};
use crate::{Sample, UtcInstant};
use updraft_geo::LatLon;

// All times are in seconds, all distances in meters, and all speeds in meters per second.

/// The time base of the climb rate and the ground speed. It suppresses gusts.
pub const WINDOW: f64 = 10.;
/// The glider still accelerates behind the tow plane before this time after the takeoff.
const ACCELERATION_TIME: f64 = 30.;
/// The time that gives the first usual climb rate and ground speed of the launch.
const MIN_USUAL_TIME: f64 = 20.;
/// The memory of the usual values. They change with the wind and the altitude.
const MAX_USUAL_TIME: f64 = 120.;
/// With a lower usual climb rate, the share of it depends only on gusts.
const MIN_USUAL_CLIMB: f64 = 1.5;
/// The time between two independent observations, because consecutive windows overlap.
const INDEPENDENT_TIME: f64 = 8.;

/// The evidence that makes a release provisional.
const PROVISIONAL_EVIDENCE: f64 = 3.;
/// The evidence that confirms a release.
const CONFIRMED_EVIDENCE: f64 = 6.;
/// The largest evidence of one observation. It prevents a release from a single gust.
const MAX_EVIDENCE: f64 = 4.;

// The weights of the signs, in natural logarithms of the odds for a release.
const BASE_WEIGHT: f64 = 11.4;
/// For the climb rate as a share of the usual climb rate.
const CLIMB_WEIGHT: f64 = -3.5;
/// For the ground speed as a share of the usual ground speed.
const SPEED_WEIGHT: f64 = -11.4;
/// For the turn rate in degrees per second.
const TURN_WEIGHT: f64 = 0.18;
/// For the height below the highest point of the launch.
const LOSS_WEIGHT: f64 = 0.11;

/// Derives the release from the fixes after a takeoff.
#[derive(Clone, Copy, Debug)]
pub struct LaunchDetection {
    takeoff: UtcInstant,
    release: Release,
}

#[derive(Clone, Copy, Debug)]
enum Release {
    /// A gap in the positions hides the takeoff or the release.
    Hidden,
    /// The launch continues, or the release is not confirmed yet.
    Pending(Evidence),
    Confirmed(UtcInstant),
}

#[derive(Clone, Copy, Debug)]
struct Evidence {
    /// The evidence for a release, or 0 while the launch continues.
    sum: f64,
    /// The last fix without evidence for a release.
    since: UtcInstant,
    /// The time and the position of the last fix with a new position.
    last: Option<(UtcInstant, LatLon)>,
    /// The last fix with a position that the GPS receiver repeats.
    repeated: Option<UtcInstant>,
    top: f64,
    usual: Usual,
}

/// The mean values of the launch while it continues.
#[derive(Clone, Copy, Debug, Default)]
struct Usual {
    climb: f64,
    speed: f64,
    /// The time that the values include.
    time: f64,
}

impl LaunchDetection {
    /// `is_hidden` tells whether a gap in the samples hides the start of the launch.
    pub fn new(takeoff: UtcInstant, is_hidden: bool) -> Self {
        let evidence = Evidence {
            sum: 0.,
            since: takeoff,
            last: None,
            repeated: None,
            top: f64::NEG_INFINITY,
            usual: Usual::default(),
        };
        let release = if is_hidden {
            Release::Hidden
        } else {
            Release::Pending(evidence)
        };
        Self { takeoff, release }
    }

    /// Adds the next fix in the air.
    ///
    /// `start` is the fix at the start of the [`WINDOW`]. `turn_rate` is in degrees per second.
    pub fn observe(&mut self, start: Option<&Fix>, fix: &Fix, turn_rate: f64) {
        let Release::Pending(evidence) = &mut self.release else {
            return;
        };
        let Sample { utc, position, .. } = fix.sample;
        let Some((last_utc, last_position)) = evidence.last else {
            evidence.last = Some((utc, position));
            return;
        };
        let interval = seconds_between(last_utc, utc);
        if interval > MAX_GAP {
            self.release = Release::Hidden;
            return;
        }
        // A GPS receiver can repeat its last position in flight. Such a fix counts as missing.
        if position == last_position {
            evidence.repeated = Some(utc);
            return;
        }
        evidence.last = Some((utc, position));
        if let Some(height) = fix.height {
            evidence.top = evidence.top.max(height);
        }
        let is_usable = |start: &&Fix| {
            let time = seconds_between(self.takeoff, start.sample.utc) + WINDOW;
            time >= ACCELERATION_TIME && Some(start.sample.utc) > evidence.repeated
        };
        if let Some(start) = start.filter(is_usable) {
            evidence.add(start, fix, turn_rate, interval);
        }
        if evidence.sum >= CONFIRMED_EVIDENCE {
            self.release = Release::Confirmed(evidence.since);
        }
    }

    pub fn in_progress(&self) -> Option<LaunchInProgress> {
        let (value, since, status) = match self.release {
            Release::Hidden => return None,
            Release::Pending(evidence) if evidence.sum >= PROVISIONAL_EVIDENCE => {
                (false, evidence.since, FlightStateStatus::Provisional)
            }
            Release::Pending(_) => (true, self.takeoff, FlightStateStatus::Confirmed),
            Release::Confirmed(since) => (false, since, FlightStateStatus::Confirmed),
        };
        Some(LaunchInProgress {
            value,
            since: since.unix_milliseconds(),
            status,
        })
    }

    /// Returns the confirmed release.
    pub fn release(&self) -> Option<UtcInstant> {
        match self.release {
            Release::Confirmed(since) => Some(since),
            _ => None,
        }
    }
}

impl Evidence {
    fn add(&mut self, start: &Fix, fix: &Fix, turn_rate: f64, interval: f64) {
        let Some((from, height)) = start.height.zip(fix.height) else {
            return;
        };
        let climb = (height - from) / start.seconds_until(fix);
        let speed = start.speed_to(fix);
        if speed >= MAX_SPEED {
            return;
        }
        if self.usual.time >= MIN_USUAL_TIME {
            let climb_share = climb / self.usual.climb.max(MIN_USUAL_CLIMB);
            let evidence = BASE_WEIGHT
                + CLIMB_WEIGHT * climb_share.clamp(-0.5, 1.2)
                + SPEED_WEIGHT * (speed / self.usual.speed).clamp(0.6, 1.15)
                + TURN_WEIGHT * turn_rate.abs().min(15.)
                + LOSS_WEIGHT * (self.top - height).min(40.);
            let weight = (interval / INDEPENDENT_TIME).min(1.);
            self.sum += weight * evidence.clamp(-MAX_EVIDENCE, MAX_EVIDENCE);
        }
        if self.sum <= 0. {
            self.sum = 0.;
            self.since = fix.sample.utc;
            self.usual.add(climb, speed, interval);
        }
    }
}

impl Usual {
    fn add(&mut self, climb: f64, speed: f64, interval: f64) {
        self.time = (self.time + interval).min(MAX_USUAL_TIME);
        let weight = interval / self.time;
        self.climb += weight * (climb - self.climb);
        self.speed += weight * (speed - self.speed);
    }
}
