//! Detects the launch method and the release.
//!
//! A winch launch has a climb that no other launch reaches, and it ends when this climb stops.
//!
//! A self-launch has an engine run from about the takeoff, and it ends when the engine stops. The
//! pilot can stop the engine for a moment and start it again, so the release also needs a weaker
//! climb or some time in silence. Some electric engines are quiet at less power. A low noise level
//! without silence therefore does not show the release, and the signs of an aerotow decide.
//!
//! The release of each other launch has only weak signs. No sign alone is sufficient: a tow can
//! turn, fly level, or sink, and a glider can climb directly after the release. The detection
//! therefore adds up the evidence of all signs over time. The weights come from a logistic
//! regression on recorded aerotows with a known release.

use super::engine::EngineDetection;
use super::{Fix, MAX_GAP, MAX_SPEED, fix_before, seconds_between};
use crate::topic::{FlightStateStatus, LaunchInProgress, LaunchMethod, LaunchMethodValue};
use crate::{Sample, UtcInstant};
use std::collections::VecDeque;
use updraft_geo::LatLon;

// All times are in seconds, all distances in meters, and all speeds in meters per second.

/// The climb rate over [`WINDOW`] that only a winch launch reaches.
const WINCH_CLIMB: f64 = 10.;
/// A winch launch reaches [`WINCH_CLIMB`] before this time after the takeoff.
const WINCH_TIME: f64 = 90.;
/// A lower climb rate over [`WINCH_END_WINDOW`] ends a winch launch.
const WINCH_END_CLIMB: f64 = 1.5;
/// The climb of a winch launch stops within seconds, so a short time base is sufficient.
const WINCH_END_WINDOW: f64 = 5.;

/// The longest time from the takeoff to the start of the engine run in a self-launch. A quiet engine
/// needs full power for a high noise level.
const ENGINE_START_DELAY: f64 = 5.;
/// A lower share of the usual climb rate after the engine stop confirms the release of a self-launch.
const ENGINE_STOP_CLIMB: f64 = 0.5;
/// The longest time without the engine that can be a pause in a self-launch.
const MAX_ENGINE_PAUSE: f64 = 60.;

/// The time base of the climb rate and the ground speed. It suppresses gusts.
const WINDOW: f64 = 10.;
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

/// Derives the launch method and the release from the fixes after a takeoff.
#[derive(Clone, Copy, Debug)]
pub struct LaunchDetection {
    takeoff: UtcInstant,
    /// The confirmed method.
    method: Option<LaunchMethodValue>,
    /// Whether the engine of the glider runs, as far as the last fix shows.
    has_engine_run: bool,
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
        Self {
            takeoff,
            method: None,
            has_engine_run: false,
            release,
        }
    }

    /// Adds the next fix in the air.
    ///
    /// `fixes` are the last fixes up to `fix`. `turn_rate` is in degrees per second.
    pub fn observe(
        &mut self,
        fixes: &VecDeque<Fix>,
        fix: &Fix,
        turn_rate: f64,
        engine: &EngineDetection,
    ) {
        let Release::Pending(evidence) = &mut self.release else {
            return;
        };
        let run = engine.run().filter(|(since, _)| match self.method {
            Some(method) => method == LaunchMethodValue::SelfLaunch,
            // A later engine run is noise on an aerotow.
            None => seconds_between(self.takeoff, *since) <= ENGINE_START_DELAY,
        });
        self.has_engine_run = run.is_some();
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
        let start = fix_before(fixes, WINDOW);
        if self.method.is_none() {
            let climb = start.and_then(|start| start.climb_to(fix));
            if climb.is_some_and(|climb| climb >= WINCH_CLIMB) {
                self.method = Some(LaunchMethodValue::Winch);
                evidence.sum = 0.;
            } else if seconds_between(self.takeoff, utc) >= WINCH_TIME {
                self.method = Some(LaunchMethodValue::Aerotow);
            }
        }
        if self.method == Some(LaunchMethodValue::Winch) {
            let start = fix_before(fixes, WINCH_END_WINDOW);
            let climb = start.and_then(|start| start.climb_to(fix));
            if let Some(start) = start.filter(|_| climb.is_some_and(|it| it < WINCH_END_CLIMB)) {
                self.release = Release::Confirmed(start.sample.utc);
            }
            return;
        }
        let climb = start.and_then(|start| start.climb_to(fix));
        if let Some((_, status)) = run {
            if status == FlightStateStatus::Confirmed {
                self.method = Some(LaunchMethodValue::SelfLaunch);
            }
            evidence.sum = 0.;
            evidence.since = utc;
            if let Some((start, climb)) = start.zip(climb) {
                evidence.usual.add(climb, start.speed_to(fix), interval);
            }
            return;
        }
        if self.method == Some(LaunchMethodValue::SelfLaunch)
            && let Some(stop) = engine.silent_since()
        {
            let limit = ENGINE_STOP_CLIMB * evidence.usual.climb.max(MIN_USUAL_CLIMB);
            let is_weak = climb.is_some_and(|climb| climb < limit);
            if is_weak || seconds_between(stop, utc) >= MAX_ENGINE_PAUSE {
                self.release = Release::Confirmed(stop);
            } else {
                evidence.sum = PROVISIONAL_EVIDENCE;
                evidence.since = stop;
            }
            return;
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
            self.method.get_or_insert(LaunchMethodValue::Aerotow);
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

    /// Returns the confirmed method, or a provisional one while the launch is visible.
    pub fn method(&self) -> Option<LaunchMethod> {
        let is_visible = matches!(self.release, Release::Pending(_));
        let likely = if self.has_engine_run {
            LaunchMethodValue::SelfLaunch
        } else {
            LaunchMethodValue::Aerotow
        };
        let provisional = is_visible.then_some((likely, FlightStateStatus::Provisional));
        let confirmed = self.method.zip(Some(FlightStateStatus::Confirmed));
        let (value, status) = confirmed.or(provisional)?;
        Some(LaunchMethod { value, status })
    }

    /// Returns whether the present engine run is a part of a confirmed self-launch.
    pub fn is_self_launch_run(&self) -> bool {
        let is_visible = matches!(self.release, Release::Pending(_));
        is_visible && self.has_engine_run && self.method == Some(LaunchMethodValue::SelfLaunch)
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
        let Some((climb, height)) = start.climb_to(fix).zip(fix.height) else {
            return;
        };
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
