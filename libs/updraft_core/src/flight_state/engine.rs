//! Detects engine runs from the engine noise level.
//!
//! A high level alone does not show an engine, because open vents are also loud in a fast glide. An
//! engine run therefore also needs a flight path that no fast glide has.
//!
//! A low level does not show that the engine is off. Jets and some electric engines are too quiet
//! for the sensor, and a broken sensor can give a constant 0.

use super::{Fix, MAX_GAP, seconds_between};
use crate::topic::{EngineRunning, FlightStateStatus};
use crate::{EngineRun, Sample, UtcInstant};

// All times are in seconds, and all speeds in meters per second.

/// The noise level that starts an engine run. With a lower limit, open vents turn some aerotows into
/// engine runs.
const START_LEVEL: u16 = 500;
/// A lower noise level can end an engine run. The IGC specification permits no higher level without
/// an engine.
const STOP_LEVEL: u16 = 300;
/// A lower noise level usually shows that also an electric engine stopped. At less power, such an
/// engine is often quieter than [`STOP_LEVEL`].
const SILENT_LEVEL: u16 = 50;
/// The noise that makes an engine run provisional.
const PROVISIONAL_TIME: f64 = 10.;
/// The noise that confirms an engine run.
const CONFIRMED_TIME: f64 = 30.;
/// The quiet time that ends an engine run. It bridges a moment with less power.
const STOP_TIME: f64 = 8.;
/// The mean climb rate that a glider without an engine does not reach in a fast glide.
const MIN_CLIMB: f64 = -0.5;

/// Derives the [`EngineRunning`] value from the fixes of one flight recording.
#[derive(Clone, Debug, Default)]
pub struct EngineDetection {
    /// The last fix with a noise level.
    last: Option<UtcInstant>,
    noise: Option<Noise>,
    /// The last fix with at least [`SILENT_LEVEL`].
    last_audible: Option<UtcInstant>,
    /// The end of the last confirmed engine run.
    stopped: Option<UtcInstant>,
    /// All confirmed engine runs, also before a time without a noise level.
    runs: Vec<EngineRun>,
}

/// A time with a high noise level.
#[derive(Clone, Copy, Debug)]
struct Noise {
    start: Fix,
    last_loud: Sample,
    /// The status of the engine run, or `None` while the noise does not show one.
    run: Option<FlightStateStatus>,
}

impl EngineDetection {
    /// Adds the next fix. Its UTC must be later than the UTC of the fix before it.
    pub fn observe(&mut self, fix: &Fix) {
        let utc = fix.sample.utc;
        let is_outdated = |last| seconds_between(last, utc) > MAX_GAP;
        if self.last.is_some_and(is_outdated) {
            self.end_noise();
            *self = Self {
                runs: std::mem::take(&mut self.runs),
                ..Self::default()
            };
        }
        let Some(level) = fix.sample.engine_noise_level else {
            return;
        };
        let previous = self.last.replace(utc);
        if level >= SILENT_LEVEL {
            self.last_audible = Some(utc);
        }
        let Some(noise) = &mut self.noise else {
            self.noise = (level >= START_LEVEL).then_some(Noise {
                start: *fix,
                last_loud: fix.sample,
                run: None,
            });
            return;
        };
        if noise.run != Some(FlightStateStatus::Confirmed) {
            if level >= START_LEVEL {
                noise.last_loud = fix.sample;
                noise.run = noise.run_at(fix);
                if noise.run == Some(FlightStateStatus::Confirmed) {
                    self.runs.push(EngineRun {
                        start: noise.start.sample,
                        stop: None,
                        is_self_launch: false,
                    });
                }
            } else {
                self.noise = None;
            }
        } else if level >= STOP_LEVEL {
            noise.last_loud = fix.sample;
        } else if previous > Some(noise.last_loud.utc)
            && seconds_between(noise.last_loud.utc, utc) >= STOP_TIME
        {
            // With a long fix interval, a single quiet level can be a moment with less power.
            self.stopped = Some(noise.last_loud.utc);
            self.end_noise();
        }
    }

    /// Ends the noise. A confirmed engine run then stops at the last loud fix.
    fn end_noise(&mut self) {
        let last_loud = self.noise.take().map(|noise| noise.last_loud);
        if let Some(run) = self.runs.last_mut().filter(|run| run.stop.is_none()) {
            run.stop = last_loud;
        }
    }

    /// Marks the newest confirmed engine run as a part of a self-launch.
    pub fn mark_self_launch(&mut self) {
        if let Some(run) = self.runs.last_mut() {
            run.is_self_launch = true;
        }
    }

    /// Returns all confirmed engine runs in time order.
    pub fn confirmed_runs(&self) -> &[EngineRun] {
        &self.runs
    }

    /// Returns the start and the status of the present engine run.
    pub fn run(&self) -> Option<(UtcInstant, FlightStateStatus)> {
        let noise = self.noise?;
        Some((noise.start.sample.utc, noise.run?))
    }

    /// Returns the last fix with at least [`SILENT_LEVEL`], or `None` before [`STOP_TIME`] of silence.
    pub fn silent_since(&self) -> Option<UtcInstant> {
        let since = self.last_audible?;
        let duration = seconds_between(since, self.last?);
        (duration >= STOP_TIME).then_some(since)
    }

    pub fn state(&self) -> Option<EngineRunning> {
        let run = self.run().map(|(since, status)| (true, since, status));
        let stop = |since| (false, since, FlightStateStatus::Confirmed);
        let (value, since, status) = run.or(self.stopped.map(stop))?;
        Some(EngineRunning {
            value,
            since: since.unix_milliseconds(),
            status,
        })
    }
}

impl Noise {
    /// Returns the status of an engine run that continues up to `fix`.
    fn run_at(&self, fix: &Fix) -> Option<FlightStateStatus> {
        let climb = self.start.climb_to(fix);
        let is_powered = climb.is_none_or(|climb| climb >= MIN_CLIMB);
        let duration = self.start.seconds_until(fix);
        if !is_powered || duration < PROVISIONAL_TIME {
            None
        } else if duration < CONFIRMED_TIME {
            Some(FlightStateStatus::Provisional)
        } else {
            Some(FlightStateStatus::Confirmed)
        }
    }
}
