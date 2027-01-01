use super::super::*;
use super::support::*;
use crate::{
    Airborne, AircraftChange, ChangeAircraft, Drive, Engine, EngineRun, FlightState,
    FlightStateStatus, GetEngineRuns, GetScoredFlight, RecordedSample, RestoreRecording, Sample,
    ScoreStart, ScoredFlight, SetEngineRunRemoved, StartNewFlight, StoredSample, TrailEngineRun,
    TurnValue,
};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
use updraft_units::EllipsoidAltitude;

/// 2026-01-01T12:00:00Z
pub const UTC: i64 = 1_767_268_800_000;

/// The seconds, the ground speed in m/s, the climb in m/s, and the turn rate in degrees per second
/// of each part of two flights. The first flight has a pause that looks like a landing. The second
/// flight has circles and a figure-eight pattern after the release.
const PARTS: &[(i64, f64, f64, f64)] = &[
    (10, 0., 0., 0.),
    (40, 28., 1., 0.),
    (3, 21., 0., 0.),
    (3, 14., 0., 0.),
    (3, 7., 0., 0.),
    (11, 0., 0., 0.),
    (30, 28., 0., 0.),
    (3, 21., 0., 0.),
    (3, 14., 0., 0.),
    (3, 7., 0., 0.),
    (20, 0., 0., 0.),
    (60, 28., 1., 0.),
    (40, 28., 1., 12.),
    (20, 28., 0., -12.),
    (10, 28., 0., 0.),
    (20, 28., 0., 12.),
    (10, 28., 0., 0.),
    (20, 28., 0., -12.),
    (3, 21., 0., 0.),
    (3, 14., 0., 0.),
    (3, 7., 0., 0.),
    (20, 0., 0., 0.),
];

/// The engine runs during the first parts of [`PARTS`] up to this time in seconds.
const ENGINE_STOP: usize = 50;

/// Returns a core whose scores use the detected engine runs. The example aircraft has no engine.
pub fn core_with_engine() -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let drive = Drive::Petrol;
    let engine = Some(Engine::SelfLaunch { drive });
    let change = ChangeAircraft {
        aircraft_id: core.aircraft.active_aircraft_id(),
        change: AircraftChange::Engine { engine },
    };
    assert_ok!(core.apply(change, at(0)).response);
    core
}

fn flight_state(core: &Core) -> Option<FlightState> {
    let mut topics = core.topics().into_iter();
    topics
        .find_map(|topic| match topic {
            Topic::FlightState(state) => Some(state),
            _ => None,
        })
        .expect("the flight state topic should be published")
}

fn scored_flight(core: &mut Core) -> ScoredFlight {
    core.apply(GetScoredFlight, at(0)).response
}

/// Applies a fix and its recorded sample, like the shell does. Returns the sample and the effects of both.
pub fn record(
    core: &mut Core,
    utc: i64,
    (north, east): (f64, f64),
    altitude: f64,
    engine_noise_level: Option<u16>,
) -> (RecordedSample, Vec<Effect>) {
    let fix = InternalGps::new(Fix {
        fix_time: Some(UtcInstant::from_unix_milliseconds(utc)),
        altitude_ellipsoid: Some(EllipsoidAltitude::new(Length::from_meters(altitude))),
        ..fix(50. + north / 111_195., 6. + east / 71_474.)
    });
    let at = at((utc - UTC) as u64);
    let mut effects = core.apply(fix, at).effects;
    let recorded = effects.iter().find_map(|effect| {
        let (&sample, starts_recording) = match effect {
            Effect::StartRecording(sample) => (sample, true),
            Effect::RecordSample(sample) => (sample, false),
            _ => return None,
        };
        let sample = Sample {
            engine_noise_level,
            ..sample
        };
        let stored = StoredSample {
            sample,
            terrain_elevation_meters: Some(0.),
        };
        Some(RecordedSample {
            stored,
            starts_recording,
        })
    });
    let recorded = assert_some!(recorded);
    effects.extend(core.apply(recorded, at).effects);
    (recorded, effects)
}

#[test]
fn restart_after_any_sample_gives_the_state_of_an_uninterrupted_run() {
    let mut core = core_with_engine();
    let (mut utc, mut north, mut east, mut altitude) = (UTC, 0., 0., 100.);
    let mut track = 0_f64;
    let mut samples = Vec::new();
    let mut states = Vec::new();
    let mut flights = Vec::new();
    let mut engine_runs = Vec::new();
    for &(seconds, speed, climb, turn_rate) in PARTS {
        for _ in 0..seconds {
            let before = flight_state(&core);
            let runs_before = trail_engine_runs(&core);
            let noise = if samples.len() < ENGINE_STOP { 999 } else { 20 };
            let (recorded, effects) = record(&mut core, utc, (north, east), altitude, Some(noise));
            let state = flight_state(&core);
            let is_emitted = effects.contains(&Effect::emit(Topic::FlightState(state)));
            assert_eq!(is_emitted, state != before);
            let runs = trail_engine_runs(&core);
            let is_emitted = effects.contains(&Effect::emit(Topic::TrailEngineRuns(runs.clone())));
            assert_eq!(is_emitted, runs != runs_before);
            samples.push(recorded.stored);
            states.push(state);
            flights.push(scored_flight(&mut core));
            engine_runs.push(runs);
            utc += 1_000;
            track += turn_rate.to_radians();
            north += speed * track.cos();
            east += speed * track.sin();
            altitude += climb;
        }
    }
    let shown = |value, status| {
        let mut airborne = states.iter().flatten().filter_map(|state| state.airborne);
        airborne.any(|it| it.value == value && it.status == status)
    };
    assert!(shown(false, FlightStateStatus::Provisional));
    let circles = |status| {
        let mut turns = states.iter().flatten().filter_map(|state| state.turn);
        turns.any(|it| it.value == TurnValue::CirclingRight && it.status == status)
    };
    assert!(circles(FlightStateStatus::Provisional));
    assert!(circles(FlightStateStatus::Confirmed));
    let mut patterns = states.iter().flatten().filter_map(|it| it.figure_eight);
    assert_some!(patterns.next());
    let engine = |value, status| {
        let mut engines = states.iter().flatten().filter_map(|it| it.engine_running);
        engines.any(|it| it.value == value && it.status == status)
    };
    assert!(engine(true, FlightStateStatus::Provisional));
    assert!(engine(true, FlightStateStatus::Confirmed));
    assert!(engine(false, FlightStateStatus::Confirmed));
    let released = |status| {
        let launches = states.iter().flatten();
        let mut launches = launches.filter_map(|state| state.launch_in_progress);
        launches.any(|it| !it.value && it.status == status)
    };
    assert!(released(FlightStateStatus::Provisional));
    assert!(released(FlightStateStatus::Confirmed));
    let last = assert_some!(assert_some!(states.last()).as_ref());
    assert!(last.takeoff > Some(UTC + 100_000), "{last:?}");
    assert_some!(last.landing);
    assert_some!(last.release);
    assert_some!(last.launch_method);
    let starts_at_release = |(state, flight): (&FlightState, &ScoredFlight)| {
        let release = state.release.map(UtcInstant::from_unix_milliseconds);
        release.is_some_and(|utc| flight.start == ScoreStart::At(utc))
    };
    assert!(states.iter().flatten().zip(&flights).any(starts_at_release));
    assert!(flights.iter().any(|flight| !flight.engine_runs.is_empty()));
    let altitude =
        |sample: &Sample| Some(assert_some!(sample.altitude_msl).into_inner().as_meters());
    let run = |stop: Option<Sample>| {
        vec![TrailEngineRun {
            start: UTC,
            start_altitude_msl_meters: altitude(&samples[0].sample),
            stop: stop.map(|sample| sample.utc.unix_milliseconds()),
            stop_altitude_msl_meters: stop.as_ref().and_then(altitude),
            is_self_launch: true,
            is_in_free_flight: false,
        }]
    };
    let stop = samples[ENGINE_STOP - 1].sample;
    let mut engine_runs_at_changes = engine_runs.clone();
    engine_runs_at_changes.dedup();
    assert_eq!(engine_runs_at_changes, [vec![], run(None), run(Some(stop))]);
    for (state, flight) in states.iter().flatten().zip(&flights) {
        let mut recorded = samples.iter().map(|stored| stored.sample);
        let expected =
            recorded.find(|sample| Some(sample.utc.unix_milliseconds()) == state.takeoff);
        assert_eq!(flight.takeoff, expected);
    }

    for count in 1..=samples.len() {
        let (stored, later) = samples.split_at(count);
        let last_utc = stored[count - 1].sample.utc;
        let mut restarted = core_with_engine();
        let restore = RestoreRecording {
            samples: stored.to_vec(),
            stored_utc: Some(last_utc),
            utc: last_utc,
            removed_engine_runs: Default::default(),
        };
        restarted.apply(restore, at(0));
        assert_eq!(flight_state(&restarted), states[count - 1]);
        assert_eq!(scored_flight(&mut restarted), flights[count - 1]);
        assert_eq!(trail_engine_runs(&restarted), engine_runs[count - 1]);
        for stored in later {
            let recorded = RecordedSample {
                stored: *stored,
                starts_recording: false,
            };
            restarted.apply(recorded, at(0));
        }
        assert_eq!(flight_state(&restarted).as_ref(), Some(last));
        assert_eq!(scored_flight(&mut restarted), flights[samples.len() - 1]);
        assert_eq!(
            trail_engine_runs(&restarted),
            engine_runs[samples.len() - 1]
        );
    }
}

#[test]
fn new_recording_clears_the_trail_engine_runs() {
    let mut core = core_with_engine();
    for second in 0..=30 {
        record(&mut core, UTC + second * 1_000, (0., 0.), 100., Some(999));
    }
    assert_eq!(trail_engine_runs(&core).len(), 1);

    core.apply(StartNewFlight, at(30_500));
    let (_, effects) = record(&mut core, UTC + 31_000, (0., 0.), 100., Some(999));

    assert!(effects.contains(&Effect::emit(Topic::TrailEngineRuns(Vec::new()))));
    assert_eq!(trail_engine_runs(&core), []);
}

#[test]
fn engine_run_is_in_free_flight_from_the_release_to_the_landing() {
    // The seconds, the ground speed in m/s, and the climb in m/s of each part of a winch flight.
    let parts = [
        (10, 0., 0.),
        (30, 28., 12.),
        (60, 28., 0.),
        (40, 28., -9.),
        (3, 21., 0.),
        (3, 14., 0.),
        (3, 7., 0.),
        (20, 0., 0.),
    ];
    // Returns the distinct values of the only engine run, whose noise lasts 40 s.
    let values = |noise_start: i64| {
        let mut core = core_with_engine();
        let (mut second, mut north, mut altitude) = (0, 0., 100.);
        let mut values = Vec::new();
        for (seconds, speed, climb) in parts {
            for _ in 0..seconds {
                let is_loud = (noise_start..noise_start + 40).contains(&second);
                let noise = if is_loud { 999 } else { 20 };
                let utc = UTC + second * 1_000;
                record(&mut core, utc, (north, 0.), altitude, Some(noise));
                let runs = trail_engine_runs(&core);
                values.extend(runs.iter().map(|run| run.is_in_free_flight));
                second += 1;
                north += speed;
                altitude += climb;
            }
        }
        values.dedup();
        values
    };
    assert_eq!(values(50), [true, false]);
    assert_eq!(values(25), [false]);
}

#[test]
fn scores_ignore_a_removed_engine_run_also_after_a_restart() {
    let mut core = core_with_engine();
    let samples: Vec<_> = (0..=30)
        .map(|second| record(&mut core, UTC + second * 1_000, (0., 0.), 100., Some(999)))
        .map(|(recorded, _)| recorded.stored)
        .collect();
    let runs = trail_engine_runs(&core);
    let start = UtcInstant::from_unix_milliseconds(UTC);
    assert_eq!(scored_flight(&mut core).engine_runs.len(), 1);

    let expected = |removed| {
        let starts = if removed { vec![UTC] } else { vec![] };
        let topic = Topic::RemovedEngineRuns(starts);
        let store = Effect::SetEngineRunRemoved { start, removed };
        vec![store, Effect::emit(topic)]
    };
    let mut set = |removed| {
        let effects = core.apply(SetEngineRunRemoved { start, removed }, at(30_000));
        let runs = scored_flight(&mut core).engine_runs;
        (effects.effects, runs.len())
    };
    assert_eq!(set(true), (expected(true), 0));
    assert_eq!(set(true), (vec![], 0));
    assert_eq!(set(false), (expected(false), 1));
    assert_eq!(trail_engine_runs(&core), runs);

    let mut restarted = core_with_engine();
    let utc = samples[30].sample.utc;
    let restore = RestoreRecording {
        samples,
        stored_utc: Some(utc),
        utc,
        removed_engine_runs: [start].into(),
    };
    restarted.apply(restore, at(0));
    assert_eq!(scored_flight(&mut restarted).engine_runs, []);
    assert_eq!(trail_engine_runs(&restarted), runs);
    let removed = Topic::RemovedEngineRuns(vec![UTC]);
    assert!(restarted.topics().contains(&removed));
}

#[test]
fn engine_runs_do_not_depend_on_the_active_aircraft() {
    let mut core = Core::new(SettingsSnapshot::default());
    let (first, _) = record(&mut core, UTC, (0., 0.), 100., Some(999));
    for second in 1..=30 {
        record(&mut core, UTC + second * 1_000, (0., 0.), 100., Some(999));
    }
    assert_eq!(trail_engine_runs(&core), []);

    let start = first.stored.sample;
    let runs = core.apply(GetEngineRuns, at(30_000)).response;
    let expected = EngineRun {
        start,
        stop: None,
        is_self_launch: false,
    };
    assert_eq!(runs, [expected]);
}

#[test]
fn new_recording_starts_without_the_state_of_the_old_one() {
    let mut core = Core::new(SettingsSnapshot::default());
    assert_none!(flight_state(&core));
    for second in 0..10 {
        record(&mut core, UTC + second * 1_000, (0., 0.), 100., None);
    }
    let on_ground = FlightState {
        airborne: Some(Airborne {
            value: false,
            since: UTC,
            status: FlightStateStatus::Confirmed,
        }),
        ..FlightState::default()
    };
    assert_some_eq!(flight_state(&core), on_ground);

    core.apply(StartNewFlight, at(10_000));
    assert_some_eq!(flight_state(&core), on_ground);
    let (_, effects) = record(&mut core, UTC + 11_000, (0., 0.), 100., None);
    assert_some_eq!(flight_state(&core), FlightState::default());
    let topic = Topic::FlightState(Some(FlightState::default()));
    assert!(effects.contains(&Effect::emit(topic)));
}
