use super::super::*;
use super::flight_state::{UTC, record};
use super::support::*;
use crate::{FlightStateStatus, RestoreRecording, RestoreTasks, StoredSample};
use claims::assert_some;

/// A flight to the north from 50° N, 6° E that records one fix for each second.
pub struct Flight {
    pub core: Core,
    samples: Vec<StoredSample>,
    north: f64,
    altitude: f64,
}

impl Flight {
    /// Starts on the ground.
    pub fn parked(core: Core) -> Self {
        let mut flight = Self {
            core,
            samples: Vec::new(),
            north: 0.,
            altitude: 100.,
        };
        flight.park(10);
        flight
    }

    /// Moves with a ground speed and a climb rate in m/s. Returns the effects of the last fix and its sample.
    pub fn fly(&mut self, seconds: usize, speed: f64, climb: f64) -> Vec<Effect> {
        let mut effects = Vec::new();
        for _ in 0..seconds {
            self.north += speed;
            self.altitude += climb;
            let utc = UTC + self.samples.len() as i64 * 1_000;
            let position = (self.north, 0.);
            let recorded;
            (recorded, effects) = record(&mut self.core, utc, position, self.altitude, None);
            self.samples.push(recorded.stored);
        }
        effects
    }

    /// Returns the UTC of the last fix in Unix milliseconds.
    pub fn last_utc(&self) -> i64 {
        UTC + (self.samples.len() as i64 - 1) * 1_000
    }

    pub fn park(&mut self, seconds: usize) {
        self.fly(seconds, 0., 0.);
    }

    /// Takes off, which the detection confirms.
    pub fn take_off(&mut self) {
        self.fly(30, 28., 2.);
        self.assert_airborne(true, FlightStateStatus::Confirmed);
    }

    /// Rolls out and stands still for `seconds`.
    pub fn land(&mut self, seconds: usize) {
        for speed in [21., 14., 7.] {
            self.fly(3, speed, 0.);
        }
        self.park(seconds);
    }

    #[track_caller]
    pub fn assert_airborne(&self, value: bool, status: FlightStateStatus) {
        let state = assert_some!(self.core.flight_state());
        let airborne = assert_some!(state.airborne);
        assert_eq!((airborne.value, airborne.status), (value, status));
    }

    /// Starts another core with the recorded samples and the stored tasks, as after a restart of the
    /// app `seconds` after the last sample.
    pub fn restart(&mut self, seconds: i64) {
        let tasks = self.core.task.tasks();
        self.core = Core::new(SettingsSnapshot::default());
        let stored_utc = assert_some!(self.samples.last()).sample.utc;
        let utc = stored_utc.unix_milliseconds() + seconds * 1_000;
        let recording = RestoreRecording {
            samples: self.samples.clone(),
            stored_utc: Some(stored_utc),
            utc: UtcInstant::from_unix_milliseconds(utc),
            removed_engine_runs: Default::default(),
        };
        self.core.apply(recording, at(0));
        self.core.apply(RestoreTasks(tasks), at(0));
    }
}
