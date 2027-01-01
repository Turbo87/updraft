//! Detects takeoff, landing, the launch, circling, figure-eight patterns, and engine runs from the
//! recorded samples.
//!
//! The detection uses only the samples and their terrain elevations, so it gives the same state
//! live, after a restart, and in a replay. It does not use the true airspeed.
//!
//! A landing needs a standstill: the position and the height stay the same for some time. A low
//! ground speed is not sufficient, because a glider can hover in wave.
//!
//! The height is the sum of the recorded vertical speed over time. A GPS receiver can repeat its
//! last position and altitude in flight, and the fused altitude then stops too. The vertical speed
//! comes from the pressure altitude when a device supplies it, so it still shows a climb.

use crate::topic::{
    Airborne, FigureEight, FlightState, FlightStateStatus, LaunchInProgress, LaunchMethod, Turn,
    TurnValue,
};
use crate::{EngineRun, Sample, ScoreStart, ScoredFlight, StoredSample, UtcInstant};
use std::collections::VecDeque;
use updraft_geo::LatLon;

mod climb;
mod engine;
mod figure_eight;
mod launch;
mod turn;

pub use climb::Climb;

// All times are in seconds, all distances in meters, and all speeds in meters per second.

/// Samples that follow faster than this are not used. The value is below 1 s because the fix times
/// of a 1 Hz source vary.
const MIN_INTERVAL: f64 = 0.9;
/// After a longer gap, the movement before it is no evidence.
const MAX_GAP: f64 = 30.;
/// A higher speed is a position error.
const MAX_SPEED: f64 = 120.;
/// The time base of the ground speed. It suppresses the resolution of the positions.
const SPEED_WINDOW: f64 = 5.;

/// The largest distance from the newest position in a standstill, above the GPS noise.
const STILL_RADIUS: f64 = 15.;
/// The largest height difference in a standstill, above the noise of a parked glider.
const STILL_HEIGHT: f64 = 3.;
/// The standstill that confirms the ground when no flight came before it.
const STILL_WITHOUT_FLIGHT: f64 = 5.;
/// The standstill that makes a landing provisional. It is longer than a pause in a hover.
const STILL_PROVISIONAL: f64 = 10.;
/// The standstill that confirms a landing after a landing roll.
const STILL_AFTER_ROLL: f64 = 15.;
/// The standstill that confirms a landing without a visible landing roll. Hovers at a constant
/// height are shorter.
const STILL_WITHOUT_ROLL: f64 = 60.;
/// The longest time from [`FAST_SPEED`] to the standstill in a landing roll.
const ROLL_TIME: f64 = 40.;
/// The largest height difference in a landing roll, for the slope of the runway and the delay of
/// the vertical speed.
const ROLL_HEIGHT: f64 = 10.;
/// The largest deceleration of a landing roll in m/s². [`SPEED_NOISE`] also covers a short, harder
/// stop.
const MAX_BRAKING: f64 = 3.;
/// The largest error of the difference of two speeds, for the resolution of the positions and a
/// short hard stop.
const SPEED_NOISE: f64 = 5.;

/// The longest time that a repeated position counts as an error of the receiver. A glider that
/// really stopped is then on the ground.
const MAX_FROZEN: f64 = 300.;

/// Faster than a glider is pushed or towed on an airfield.
const MOVING_SPEED: f64 = 10.;
/// Near the stall speed of gliders.
const FAST_SPEED: f64 = 15.;
/// A glider at this ground speed flies, also without a visible climb.
const FLYING_SPEED: f64 = 20.;
/// The movement that confirms a takeoff.
const MOVING_TIME: f64 = 12.;
/// The climb that separates a takeoff from a drive, above the height noise.
const CLIMB: f64 = 10.;
/// The largest AGL altitude of a glider on the ground. It includes the errors of the altitude and
/// of the terrain data.
const MAX_GROUND_AGL: f64 = 200.;

/// Derives the [`FlightState`] from the samples of one flight recording.
#[derive(Clone, Debug, Default)]
pub struct FlightStateDetection {
    /// The used samples of the last [`STILL_WITHOUT_ROLL`], without a gap.
    fixes: VecDeque<Fix>,
    first: Option<Sample>,
    /// The height of the last standstill on the ground, or the first height.
    ground_height: Option<f64>,
    moving: Option<Moving>,
    /// The last fix that cannot be part of a standstill.
    excluded: Option<UtcInstant>,
    /// The first fix that the GPS receiver repeats although the glider moves.
    frozen: Option<Fix>,
    /// The last fix at [`FAST_SPEED`] or more.
    last_fast: Option<Fix>,
    confirmed: Option<Phase>,
    /// The evidence for a change from the confirmed phase.
    provisional: Option<Phase>,
    takeoff: Option<Sample>,
    landing: Option<UtcInstant>,
    /// The launch of the latest flight with a known takeoff.
    launch: Option<launch::LaunchDetection>,
    /// The first fix after the last gap.
    resumed: Option<UtcInstant>,
    turn: turn::TurnDetection,
    engine: engine::EngineDetection,
    climb: climb::ClimbDetection,
}

#[derive(Clone, Copy, Debug)]
struct Fix {
    sample: Sample,
    /// The height for comparisons between fixes. It starts at the first altitude, and its
    /// absolute value drifts.
    height: Option<f64>,
}

/// A movement that can be a takeoff.
#[derive(Clone, Copy, Debug)]
struct Moving {
    since: Sample,
    liftoff: Option<Sample>,
}

/// The time on the ground or in the air.
#[derive(Clone, Copy, Debug)]
struct Phase {
    airborne: bool,
    since: Sample,
}

impl FlightStateDetection {
    /// Adds the next sample of the recording. Its UTC must be later than the UTC of the sample
    /// before it.
    pub fn observe(&mut self, stored: &StoredSample) {
        let sample = stored.sample;
        let altitude = altitude_meters(&sample);
        let mut fix = Fix {
            sample,
            height: altitude,
        };
        if let Some(previous) = self.fixes.back() {
            let interval = previous.seconds_until(&fix);
            if interval < MIN_INTERVAL {
                return;
            }
            let vertical_speed = sample.vertical_speed.filter(|_| interval <= MAX_GAP);
            let previous_altitude = altitude_meters(&previous.sample);
            let climb = match vertical_speed {
                Some(speed) => Some(speed.as_meters_per_second() * interval),
                None => altitude.zip(previous_altitude).map(|(new, old)| new - old),
            };
            if let Some(height) = previous.height {
                fix.height = Some(height + climb.unwrap_or(0.));
            }
            if interval > MAX_GAP {
                self.fixes.clear();
                self.moving = None;
                self.resumed = Some(sample.utc);
            }
        }
        let speed_before = self.speed();
        self.remember(fix);

        let terrain = stored.terrain_elevation_meters;
        let agl = altitude.zip(terrain).map(|(msl, terrain)| msl - terrain);
        let is_high = agl.is_some_and(|agl| agl > MAX_GROUND_AGL);
        if self.update_frozen(speed_before) || is_high {
            self.excluded = Some(sample.utc);
        }
        let speed = self.speed();
        self.update_moving(&fix, speed);
        let previous = self.provisional.take();
        if !self.observe_standstill(&fix, previous) {
            self.observe_movement(&fix, speed);
        }
        self.turn.observe(&fix);
        self.engine.observe(&fix);
        self.observe_launch(&fix);
        self.observe_climb();
    }

    pub fn state(&self) -> FlightState {
        let provisional = self.provisional.zip(Some(FlightStateStatus::Provisional));
        let confirmed = self.confirmed.zip(Some(FlightStateStatus::Confirmed));
        let airborne = provisional.or(confirmed).map(|(phase, status)| Airborne {
            value: phase.airborne,
            since: phase.since.utc.unix_milliseconds(),
            status,
        });
        let release = self.launch.and_then(|launch| launch.release());
        FlightState {
            airborne,
            takeoff: self.takeoff.map(|it| it.utc.unix_milliseconds()),
            landing: self.landing.map(|utc| utc.unix_milliseconds()),
            launch_in_progress: self.launch_in_progress(),
            launch_method: self.launch_method(),
            release: release.map(|utc| utc.unix_milliseconds()),
            turn: self.turn(),
            figure_eight: self.figure_eight(),
            engine_running: self.engine.state(),
        }
    }

    /// Returns whether the glider is in the air, also when the takeoff is provisional. A provisional
    /// landing can be a hover, so the glider is then still in the air.
    pub fn is_in_flight(&self) -> bool {
        let phases = [self.provisional, self.confirmed];
        phases.iter().flatten().any(|phase| phase.airborne)
    }

    /// Returns all confirmed engine runs of the recording in time order.
    pub fn engine_runs(&self) -> &[EngineRun] {
        self.engine.confirmed_runs()
    }

    /// Returns the completed climbs of the latest flight in time order. Climbs of the launch are not in it, but
    /// climbs with a running engine are.
    pub fn climbs(&self) -> &[Climb] {
        self.climb.climbs()
    }

    /// Forgets the climbs, for example at the start of a new flight.
    pub fn forget_climbs(&mut self) {
        self.climb = Default::default();
    }

    /// Returns the latest flight for the contest scores.
    pub fn scored_flight(&self) -> ScoredFlight {
        ScoredFlight {
            takeoff: self.takeoff,
            start: self.free_flight_start(),
            engine_runs: self.engine.confirmed_runs().to_vec(),
        }
    }

    /// Returns where the latest flight continues without the launch.
    ///
    /// This is the confirmed release, because a provisional one can disappear again. When the release stays
    /// unknown, it is the takeoff, so no free flight is lost.
    fn free_flight_start(&self) -> ScoreStart {
        let release = self.launch.and_then(|launch| launch.release());
        match (self.takeoff, release) {
            (None, _) => ScoreStart::FirstFix,
            (_, Some(release)) => ScoreStart::At(release),
            (Some(_), None) if self.launch_in_progress().is_some() => ScoreStart::NewestFix,
            (Some(takeoff), None) => ScoreStart::At(takeoff.utc),
        }
    }

    /// Returns whether the glider is confirmed as airborne and `utc` is not before the
    /// [free flight](Self::free_flight_start). A provisional landing can be a hover, so it changes nothing.
    pub fn is_in_free_flight_since(&self, utc: UtcInstant) -> bool {
        let is_airborne = self.confirmed.is_some_and(|phase| phase.airborne);
        is_airborne
            && match self.free_flight_start() {
                ScoreStart::FirstFix => true,
                ScoreStart::At(start) => start <= utc,
                ScoreStart::NewestFix => false,
            }
    }

    /// Returns the turn value while the glider is confirmed as airborne. A provisional landing can be
    /// a hover, so it keeps the value.
    fn turn(&self) -> Option<Turn> {
        let flight = self.confirmed.filter(|phase| phase.airborne)?;
        let mut turn = self.turn.state()?;
        turn.since = turn.since.max(flight.since.utc.unix_milliseconds());
        Some(turn)
    }

    /// Returns the figure-eight pattern under the same conditions as [`Self::turn`].
    fn figure_eight(&self) -> Option<FigureEight> {
        let flight = self.confirmed.filter(|phase| phase.airborne)?;
        let since = self.turn.figure_eight_since()?.max(flight.since.utc);
        let since = since.unix_milliseconds();
        Some(FigureEight { since })
    }

    fn launch_in_progress(&self) -> Option<LaunchInProgress> {
        self.confirmed.filter(|phase| phase.airborne)?;
        self.launch?.in_progress()
    }

    /// Returns the launch method. A landing before the method is confirmed leaves it unknown.
    fn launch_method(&self) -> Option<LaunchMethod> {
        let flying = self.confirmed.is_some_and(|phase| phase.airborne);
        let is_final = |it: &LaunchMethod| it.status == FlightStateStatus::Confirmed;
        self.launch?.method().filter(|it| flying || is_final(it))
    }

    fn observe_launch(&mut self, fix: &Fix) {
        let flying = self.confirmed.is_some_and(|phase| phase.airborne);
        if let Some(launch) = self.launch.as_mut().filter(|_| flying) {
            launch.observe(&self.fixes, fix, self.turn.rate(), &self.engine);
            if launch.is_self_launch_run() {
                self.engine.mark_self_launch();
            }
        }
    }

    /// Passes the newest fix to the climb detection, after all values that it uses.
    fn observe_climb(&mut self) {
        let free_flight_start = match self.free_flight_start() {
            // A provisional release can disappear again.
            ScoreStart::NewestFix => return self.climb.cancel_circling(),
            ScoreStart::At(utc) => Some(utc),
            ScoreStart::FirstFix => None,
        };
        let flying = self.confirmed.is_some_and(|phase| phase.airborne);
        match self.turn.confirmed().filter(|_| flying) {
            Some((TurnValue::CirclingLeft | TurnValue::CirclingRight, since)) => {
                let since = free_flight_start.map_or(since, |start| start.max(since));
                self.climb.circle(&self.fixes, since);
            }
            Some((TurnValue::Straight, since)) => {
                self.climb.end_circling(&self.fixes, Some(since));
            }
            None => self.climb.end_circling(&self.fixes, None),
        }
    }

    fn remember(&mut self, fix: Fix) {
        self.first.get_or_insert(fix.sample);
        self.ground_height = self.ground_height.or(fix.height);
        self.fixes.push_back(fix);
        while self.fixes.len() > 2 && self.fixes[1].seconds_until(&fix) >= STILL_WITHOUT_ROLL {
            self.fixes.pop_front();
        }
    }

    /// Returns whether the receiver repeats its last position, until the position changes.
    ///
    /// `speed_before` is the ground speed at the fix before the newest one. It is the mean of some
    /// seconds, so a single wrong position of a parked glider does not count as a fast glider.
    fn update_frozen(&mut self, speed_before: Option<f64>) -> bool {
        let mut newest = self.fixes.iter().rev();
        if let (Some(c), Some(b), Some(a)) = (newest.next(), newest.next(), newest.next()) {
            let slowdown = a.speed_to(b) - b.speed_to(c);
            // The two speeds are the speeds at the centers of the intervals.
            let interval = a.seconds_until(c) / 2.;
            let was_fast = speed_before.is_some_and(|speed| speed >= FAST_SPEED);
            if was_fast && slowdown > SPEED_NOISE + MAX_BRAKING * interval {
                self.frozen = Some(*c);
            }
            self.frozen.take_if(|frozen| {
                distance(frozen.sample.position, c.sample.position) > STILL_RADIUS
                    || frozen.seconds_until(c) > MAX_FROZEN
            });
        }
        self.frozen.is_some()
    }

    /// Returns the mean ground speed of the last seconds, or `None` after a position error.
    fn speed(&self) -> Option<f64> {
        let start = fix_before(&self.fixes, SPEED_WINDOW)?;
        let speed = start.speed_to(self.fixes.back()?);
        Some(speed).filter(|speed| *speed < MAX_SPEED)
    }

    fn update_moving(&mut self, fix: &Fix, speed: Option<f64>) {
        let Some(speed) = speed else {
            return;
        };
        if speed >= FAST_SPEED {
            self.last_fast = Some(*fix);
        }
        let climb = fix.height.zip(self.ground_height);
        let rises = climb.is_some_and(|(height, ground)| height - ground >= CLIMB / 2.);
        // In a strong headwind, the climb shows the flight before the ground speed does.
        if speed < MOVING_SPEED && !(rises && speed >= MOVING_SPEED / 2.) {
            self.moving = None;
            return;
        }
        let start = fix_before(&self.fixes, SPEED_WINDOW);
        let since = start.map_or(fix.sample, |start| start.sample);
        let moving = self.moving.get_or_insert(Moving {
            since,
            liftoff: None,
        });
        if speed >= FAST_SPEED || rises {
            moving.liftoff.get_or_insert(fix.sample);
        }
    }

    /// Returns whether the glider stands still long enough to be on the ground.
    ///
    /// `previous` is the provisional phase before this fix.
    fn observe_standstill(&mut self, fix: &Fix, previous: Option<Phase>) -> bool {
        let Some(start) = self.standstill_start(fix) else {
            return false;
        };
        let duration = start.seconds_until(fix);
        let flying = self.confirmed.is_some_and(|phase| phase.airborne);
        let roll = self
            .last_fast
            .filter(|fast| flying && fast.seconds_until(&start) <= ROLL_TIME);
        let is_level = roll
            .and_then(|fast| fast.height.zip(fix.height))
            .is_some_and(|(before, now)| (before - now).abs() <= ROLL_HEIGHT);
        let confirmation = match (flying, is_level) {
            (false, _) => STILL_WITHOUT_FLIGHT,
            (true, true) => STILL_AFTER_ROLL,
            (true, false) => STILL_WITHOUT_ROLL,
        };
        let ground = Phase {
            airborne: false,
            since: roll.map_or(start.sample, |fast| fast.sample),
        };
        if duration >= confirmation {
            self.ground_height = fix.height;
            self.confirm(ground);
        } else if duration >= STILL_PROVISIONAL {
            // In a slow hover, the start of the standstill moves with each fix.
            let previous = previous.filter(|phase| !phase.airborne);
            self.provisional = previous.or(Some(ground));
        } else {
            return false;
        }
        true
    }

    /// Returns the first fix of the standstill up to now, or `None` when the newest fix cannot be
    /// part of a standstill.
    fn standstill_start(&self, newest: &Fix) -> Option<Fix> {
        let is_still = |fix: &&Fix| {
            let height = fix.height.zip(newest.height);
            self.excluded
                .is_none_or(|excluded| fix.sample.utc > excluded)
                && distance(fix.sample.position, newest.sample.position) <= STILL_RADIUS
                && height.is_none_or(|(a, b)| (a - b).abs() <= STILL_HEIGHT)
        };
        self.fixes.iter().rev().take_while(is_still).last().copied()
    }

    fn observe_movement(&mut self, fix: &Fix, speed: Option<f64>) {
        let (Some(moving), Some(first)) = (self.moving, self.first) else {
            return;
        };
        let since = match self.confirmed {
            Some(Phase { airborne: true, .. }) => return,
            Some(_) => moving.liftoff.unwrap_or(moving.since),
            None => first,
        };
        let air = Phase {
            airborne: true,
            since,
        };
        let climb = fix.height.zip(self.ground_height);
        let flies = climb.is_none_or(|(height, ground)| (height - ground).abs() >= CLIMB)
            || speed.is_some_and(|speed| speed >= FLYING_SPEED);
        if flies && seconds_between(moving.since.utc, fix.sample.utc) >= MOVING_TIME {
            self.confirm(air);
        } else {
            self.provisional = Some(air);
        }
    }

    fn confirm(&mut self, phase: Phase) {
        let previous = self.confirmed.map(|phase| phase.airborne);
        if previous == Some(phase.airborne) {
            return;
        }
        self.confirmed = Some(phase);
        match (previous, phase.airborne) {
            (Some(false), true) => {
                self.takeoff = Some(phase.since);
                self.landing = None;
                self.forget_climbs();
                let moving_since = self.moving.map(|moving| moving.since.utc);
                let is_hidden = self.resumed.is_some() && moving_since == self.resumed;
                let launch = launch::LaunchDetection::new(phase.since.utc, is_hidden);
                self.launch = Some(launch);
            }
            (Some(true), false) => self.landing = Some(phase.since.utc),
            // The recording starts on the ground or in the air.
            _ => {}
        }
    }
}

impl Fix {
    fn seconds_until(&self, later: &Self) -> f64 {
        seconds_between(self.sample.utc, later.sample.utc)
    }

    /// Returns the mean climb rate, or `None` without heights.
    fn climb_to(&self, later: &Self) -> Option<f64> {
        let (start, end) = self.height.zip(later.height)?;
        Some((end - start) / self.seconds_until(later))
    }

    fn speed_to(&self, later: &Self) -> f64 {
        distance(self.sample.position, later.sample.position) / self.seconds_until(later)
    }
}

/// Returns the newest fix that is at least `seconds` older than the last fix.
fn fix_before(fixes: &VecDeque<Fix>, seconds: f64) -> Option<&Fix> {
    let newest = fixes.back()?;
    let mut fixes = fixes.iter().rev();
    fixes.find(|fix| fix.seconds_until(newest) >= seconds)
}

fn altitude_meters(sample: &Sample) -> Option<f64> {
    sample.altitude_msl.map(|it| it.into_inner().as_meters())
}

fn seconds_between(from: UtcInstant, to: UtcInstant) -> f64 {
    (to.unix_milliseconds() - from.unix_milliseconds()) as f64 / 1_000.
}

fn distance(from: LatLon, to: LatLon) -> f64 {
    from.haversine_distance(to).as_meters()
}

#[cfg(test)]
mod tests;
