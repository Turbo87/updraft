//! The flight recording, the question about a new flight, and the contest result.
//!
//! The task also observes the recorded samples here, because a new recording clears the progress of
//! the task. The position jump check observes the same fixes, because a jump opens the question.

use super::Core;
use crate::effect::Effect;
use crate::fix::UtcInstant;
use crate::input::private::Sealed;
use crate::input::{Input, Update};
use crate::ownship::{DomainState, GpsSnapshot};
use crate::recording::RecordedFix;
use crate::time::Timestamp;
use crate::topic::Topic;
use crate::{Engine, GlidePerformance, Load, Qnh, Sample};
use std::collections::BTreeSet;

impl Core {
    /// Observes the selected fix if it is new.
    ///
    /// Each tick selects the same fix again, and its other values can change or expire meanwhile.
    /// Only the source, the ingest time, and the position identify the fix.
    pub(super) fn observe_selected_fix(&mut self) {
        let DomainState::Current(fix) = self.gps else {
            return;
        };
        if self.observed_fix.is_some_and(|previous| {
            previous.source == fix.source
                && previous.ingested_at == fix.ingested_at
                && previous.value.position == fix.value.position
        }) {
            return;
        }
        self.observe_fix(fix);
    }

    /// Passes a new fix of the selected source to the position jump check and the recorder.
    ///
    /// Call this once for each fix. Without a fix time, a repeated fix can get a later UTC, and one
    /// bad fix then confirms its own position jump.
    pub(super) fn observe_fix(&mut self, fix: crate::ownship::Selected<GpsSnapshot>) {
        self.observed_fix = Some(fix);
        let Some(utc) = self.fix_utc(fix) else {
            return;
        };
        let check = self.position_jump_check.observe(utc, fix.value.position);
        if let crate::PositionCheck::Jump(distance) = check {
            self.sensor_fusion.reset();
            let meters = distance.as_meters();
            self.ask(crate::FlightBoundaryQuestion::PositionJump { meters });
        }
        let shell_utc = self.device_utc_at(fix.ingested_at);
        let observation = self.recorder.observe(utc, fix.value.position, shell_utc);
        if observation.shell_gap_exceeded {
            self.sensor_fusion.reset();
        }
        if let Some(milliseconds) = observation.fix_utc_jump {
            self.ask(crate::FlightBoundaryQuestion::FixUtcJump { milliseconds });
        }
        if observation.starts_recording == Some(true) {
            self.flight_boundary_question = None;
        }
    }

    /// Passes new samples to the task, in the same form as [`RestoreRecording`] does after a restart.
    pub(super) fn observe_task_samples(&mut self, samples: &[(RecordedFix, Sample)]) {
        for (fix, sample) in samples {
            if fix.starts_recording {
                self.task.start_recording();
            }
            self.task.observe(sample);
            self.stop_task_navigation_without_next_point();
        }
    }

    /// The fix UTC, or the device UTC without a fix time. A fix time of day
    /// takes its date from the device UTC.
    pub(super) fn fix_utc(&self, fix: crate::ownship::Selected<GpsSnapshot>) -> Option<UtcInstant> {
        let utc = fix
            .value
            .fix_time
            .and_then(|time| match time.value {
                crate::FixTime::UtcInstant(utc) => Some(
                    utc.saturating_add(fix.ingested_at.saturating_since(time.ingested_at))
                        .unix_milliseconds(),
                ),
                _ => None,
            })
            .or_else(|| {
                let utc = self.device_utc_at(fix.ingested_at);
                utc.map(UtcInstant::unix_milliseconds)
            });
        let time_of_day = fix.value.fix_time.and_then(|time| match time.value {
            crate::FixTime::UtcTimeOfDay(time) => Some(time),
            _ => None,
        });
        let utc = match (utc, time_of_day) {
            (Some(reference), Some(time)) => Some(
                UtcInstant::from_unix_milliseconds(reference)
                    .nearest_with_time_of_day(time)
                    .unix_milliseconds(),
            ),
            _ => utc,
        };
        utc.map(UtcInstant::from_unix_milliseconds)
    }

    /// Updates the values that the core derives from the recorded samples.
    fn observe_sample(&mut self, stored: &crate::StoredSample) {
        let sample = crate::TrailSample::new(&stored.sample, stored.terrain_elevation_meters);
        self.trail = Some(crate::Trail::new(self.trail, sample));
        self.flight_state.get_or_insert_default().observe(stored);
    }

    pub(super) fn flight_state(&self) -> Option<crate::FlightState> {
        self.flight_state.as_ref().map(|it| it.state())
    }

    /// See [`FlightStateDetection::is_in_flight()`](crate::flight_state::FlightStateDetection::is_in_flight).
    pub(super) fn is_in_flight(&self) -> bool {
        self.flight_state
            .as_ref()
            .is_some_and(|it| it.is_in_flight())
    }

    /// Returns the confirmed engine runs of the flight recording in time order.
    ///
    /// The list is empty when the active aircraft has no engine, because other noise, such as open
    /// vents, then caused them.
    fn engine_runs(&self) -> &[crate::EngineRun] {
        match &self.flight_state {
            Some(it) if self.aircraft.active_engine() != Some(Engine::None) => it.engine_runs(),
            _ => &[],
        }
    }

    /// Returns the [engine runs](Self::engine_runs) that the pilot did not remove.
    pub(super) fn counted_engine_runs(&self) -> impl Iterator<Item = crate::EngineRun> + Clone {
        let removed = &self.removed_engine_runs;
        let runs = self.engine_runs().iter().copied();
        runs.filter(|run| !removed.contains(&run.start.utc))
    }

    pub(super) fn trail_engine_runs(&self) -> Vec<crate::TrailEngineRun> {
        let Some(flight) = &self.flight_state else {
            return Vec::new();
        };
        let runs = self.engine_runs().iter().map(|run| {
            let is_in_free_flight =
                !run.is_self_launch && flight.is_in_free_flight_since(run.start.utc);
            crate::TrailEngineRun::new(run, is_in_free_flight)
        });
        runs.collect()
    }

    pub(super) fn removed_engine_runs_topic(&self) -> Topic {
        let starts = self.removed_engine_runs.iter();
        Topic::RemovedEngineRuns(starts.map(|start| start.unix_milliseconds()).collect())
    }

    /// Opens the question unless a question is open already.
    pub(super) fn ask(&mut self, question: crate::FlightBoundaryQuestion) {
        self.flight_boundary_question.get_or_insert(question);
    }
}

/// Completes a sample of [`Effect::StartRecording`] or
/// [`Effect::RecordSample`] with its terrain elevation.
///
/// The shell sends the same terrain elevation that it stores, so the core
/// derives the same values live and after a restart.
#[derive(Clone, Copy, Debug)]
pub struct RecordedSample {
    pub stored: crate::StoredSample,
    /// Whether the sample comes from [`Effect::StartRecording`].
    pub starts_recording: bool,
}

impl Sealed for RecordedSample {}

impl Input for RecordedSample {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let before = core.flight_state();
        let runs_before = core.trail_engine_runs();
        if self.starts_recording {
            core.trail = None;
            core.flight_state = None;
        }
        let was_in_flight = core.is_in_flight();
        core.observe_sample(&self.stored);
        if !core.is_in_flight() {
            core.task.forget_takeoff();
        } else if !was_in_flight {
            core.task.take_off();
        }
        let mut effects = vec![Effect::emit(Topic::Trail(core.trail))];
        let flight_state = core.flight_state();
        if flight_state != before {
            effects.push(Effect::emit(Topic::FlightState(flight_state)));
        }
        let runs = core.trail_engine_runs();
        if runs != runs_before {
            effects.push(Effect::emit(Topic::TrailEngineRuns(runs)));
        }
        Update::effects(effects)
    }
}

/// Continues the flight recording that the shell read at startup.
#[derive(Clone, Debug)]
pub struct RestoreRecording {
    /// The samples in recording order.
    pub samples: Vec<crate::StoredSample>,
    /// The shell UTC at which the shell stored the last sample, or `None`
    /// without samples.
    pub stored_utc: Option<crate::UtcInstant>,
    /// The shell UTC at startup.
    pub utc: crate::UtcInstant,
    /// The starts of the engine runs that the pilot removed.
    pub removed_engine_runs: BTreeSet<UtcInstant>,
}

impl Sealed for RestoreRecording {}

impl Input for RestoreRecording {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let (Some(first), Some(last), Some(stored_utc)) =
            (self.samples.first(), self.samples.last(), self.stored_utc)
        else {
            return Update::empty();
        };
        if !core
            .recorder
            .restore(first.sample.utc, last.sample.utc, stored_utc, self.utc)
        {
            return Update::effects(vec![Effect::DiscardRecording]);
        }
        core.task
            .restore_recording(self.samples.iter().map(|stored| &stored.sample));
        core.trail = None;
        core.flight_state = None;
        for stored in &self.samples {
            core.observe_sample(stored);
        }
        core.removed_engine_runs = self.removed_engine_runs;
        core.contest = Some(crate::Contest::calculating(first.sample.utc));
        if let Some(wind) = last.sample.wind {
            core.sensor_fusion.restore_wind(wind);
        }
        core.position_jump_check
            .observe(last.sample.utc, last.sample.position);
        Update::empty()
    }
}

/// Starts a new flight at the request of the pilot, also as the answer to
/// the flight boundary question.
///
/// This resets the values of the day, the fused values, and the task progress
/// immediately. The next fix starts a new recording.
#[derive(Clone, Debug)]
pub struct StartNewFlight;

impl Sealed for StartNewFlight {}

impl Input for StartNewFlight {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.flight_boundary_question = None;
        core.recorder.start_new_flight();
        core.task.start_new_flight();
        if let Some(flight) = &mut core.flight_state {
            flight.forget_climbs();
        }
        let mut effects = Vec::new();
        if core.qnh != Qnh::default() {
            core.qnh = Qnh::default();
            effects.push(Effect::emit(Topic::Qnh(core.qnh)));
        }
        effects.extend(core.change_glide_performance(|core| {
            core.sensor_fusion.reset();
            core.glide_performance = GlidePerformance::default();
            core.load = Load::default();
        }));
        Update::effects(effects)
    }
}

/// Answers the flight boundary question with Continue flight.
#[derive(Clone, Debug)]
pub struct ContinueFlight;

impl Sealed for ContinueFlight {}

impl Input for ContinueFlight {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        core.flight_boundary_question = None;
        Update::empty()
    }
}

/// Sets whether the pilot removed an engine run, for example because the noise came from open vents.
///
/// The contest scores and the automatic MacCready mode ignore a removed engine run, and
/// [`Topic::RemovedEngineRuns`] tells the trail to ignore it. The flight state does not change.
///
/// The core accepts each start, because a core that keeps the setup of a replay has no flight data.
#[derive(Clone, Copy, Debug)]
pub struct SetEngineRunRemoved {
    /// The UTC of the first sample of the engine run.
    pub start: UtcInstant,
    pub removed: bool,
}

impl Sealed for SetEngineRunRemoved {}

impl Input for SetEngineRunRemoved {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let Self { start, removed } = self;
        let is_changed = match removed {
            true => core.removed_engine_runs.insert(start),
            false => core.removed_engine_runs.remove(&start),
        };
        if !is_changed {
            return Update::empty();
        }
        Update::effects(vec![
            Effect::SetEngineRunRemoved { start, removed },
            Effect::emit(core.removed_engine_runs_topic()),
        ])
    }
}

/// Asks for the part of the flight recording that the contest scores use.
///
/// The response has no engine runs that the pilot removed. It also has none when the active aircraft
/// has no engine, because other noise, such as open vents, then caused them.
#[derive(Clone, Copy, Debug)]
pub struct GetScoredFlight;

impl Sealed for GetScoredFlight {}

impl Input for GetScoredFlight {
    type Response = crate::ScoredFlight;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let flight = core.flight_state.as_ref().map(|it| it.scored_flight());
        let mut flight = flight.unwrap_or_default();
        flight.engine_runs = core.counted_engine_runs().collect();
        Update::empty().with_response(flight)
    }
}

/// Asks for the confirmed engine runs of the flight recording in time order, also the removed ones.
///
/// In contrast to [`Topic::TrailEngineRuns`], the response does not depend on the active aircraft.
#[derive(Clone, Copy, Debug)]
pub struct GetEngineRuns;

impl Sealed for GetEngineRuns {}

impl Input for GetEngineRuns {
    type Response = Vec<crate::EngineRun>;

    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<Self::Response> {
        let runs = core.flight_state.as_ref().map(|it| it.engine_runs());
        Update::empty().with_response(runs.unwrap_or_default().to_vec())
    }
}

/// Reports the result of [`ContestScorer`](crate::ContestScorer) for a flight
/// recording. The core ignores it when this recording is not the current one.
///
/// The core also ignores a result with a fix that it has not recorded yet. A replay that goes back
/// records the same flight again, and a result from before can still arrive.
#[derive(Clone, Debug)]
pub struct ContestCalculated {
    /// The UTC of the first sample of the recording.
    pub recording_start: crate::UtcInstant,
    pub result: crate::ContestResult,
}

impl Sealed for ContestCalculated {}

impl Input for ContestCalculated {
    type Response = ();
    fn apply_to(self, core: &mut Core, _: Timestamp) -> Update<()> {
        let recording_start = self.recording_start.unix_milliseconds();
        let newest = core.recorder.last_utc().map(|utc| utc.unix_milliseconds());
        let Some(contest) = core.contest.as_mut().filter(|contest| {
            contest.recording_start == recording_start && Some(self.result.last_fix) <= newest
        }) else {
            return Update::empty();
        };
        let result = Some(Box::new(self.result));
        if contest.result == result {
            return Update::empty();
        }
        contest.result = result;
        Update::effects(vec![Effect::emit(Topic::Contest(core.contest.clone()))])
    }
}
