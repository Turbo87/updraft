use super::super::*;
use super::support::*;
use crate::{
    ChangeTask, ContinueFlight, EngineNoiseSample, FlightBoundaryQuestion, MicrophoneEngineNoise,
    NavigationTarget, RestoreRecording, RestoreTasks, RuleSet, Sample, StartNewFlight,
    StoredSample, Task, TaskCommand, TaskId, TaskPoint, TaskProgress, TaskRules, TaskTime, Tasks,
    Velocity,
};
use claims::{assert_none, assert_some, assert_some_eq};
use updraft_geo::LatLon;
use updraft_units::Speed;

/// 2026-01-01T12:00:00Z
const UTC: i64 = 1_767_268_800_000;
const HOURS: i64 = 60 * 60 * 1000;
const DAYS: i64 = 24 * HOURS;

fn utc_fix(utc: i64, latitude_degrees: f64) -> InternalGps {
    InternalGps::new(Fix {
        fix_time: Some(UtcInstant::from_unix_milliseconds(utc)),
        ..fix(latitude_degrees, 6.0)
    })
}

fn recording_effects(effects: Vec<Effect>) -> Vec<Effect> {
    effects
        .into_iter()
        .filter(|effect| matches!(effect, Effect::StartRecording(_) | Effect::RecordSample(_)))
        .collect()
}

fn record(core: &mut Core, utc: i64, at_millis: u64) -> Vec<Effect> {
    recording_effects(core.apply(utc_fix(utc, 50.0), at(at_millis)).effects)
}

#[test]
fn first_fix_starts_a_recording_and_later_fixes_append() {
    let mut core = Core::new(SettingsSnapshot::default());
    let mut effects = record(&mut core, UTC, 0);
    effects.extend(record(&mut core, UTC + 1_000, 1_000));
    insta::assert_debug_snapshot!(effects);
}

/// Records a fix at the time `at_millis` and returns the engine noise level of its sample.
fn recorded_engine_noise(core: &mut Core, at_millis: u64) -> Option<u16> {
    let effects = record(core, UTC + at_millis as i64, at_millis);
    let [Effect::StartRecording(sample) | Effect::RecordSample(sample)] = effects[..] else {
        panic!("expected one sample, got {effects:?}");
    };
    sample.engine_noise_level
}

#[test]
fn sample_has_the_engine_noise_level_of_a_device() {
    let (mut core, device_id) = core_with_external_device();
    assert_none!(recorded_engine_noise(&mut core, 0));

    core.apply(Bytes::new(device_id, b"$PCAID,N,,999,\r\n"), at(1_000));
    assert_some_eq!(recorded_engine_noise(&mut core, 1_000), 999);
    core.apply(Bytes::new(device_id, b"$PCAID,N,,0,\r\n"), at(2_000));
    assert_some_eq!(recorded_engine_noise(&mut core, 2_000), 0);
}

#[test]
fn engine_noise_level_stays_for_less_than_3_seconds_without_a_new_value() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(Bytes::new(device_id, b"$PCAID,N,,345,\r\n"), at(0));

    core.apply(Bytes::new(device_id, b"$PCAID,N,,,\r\n"), at(1_000));
    core.apply(Bytes::new(device_id, b"$PCAID,N,,1000,\r\n"), at(2_000));

    assert_some_eq!(recorded_engine_noise(&mut core, 2_999), 345);
    assert_none!(recorded_engine_noise(&mut core, 3_000));
}

#[test]
fn sample_has_the_engine_noise_level_of_the_first_device_with_a_current_value() {
    let (mut core, first, second) = core_with_two_external_devices();
    core.apply(Bytes::new(first, b"$PCAID,N,,100,\r\n"), at(0));
    core.apply(Bytes::new(second, b"$PCAID,N,,200,\r\n"), at(1_000));

    assert_some_eq!(recorded_engine_noise(&mut core, 1_000), 100);
    assert_some_eq!(recorded_engine_noise(&mut core, 3_000), 200);
}

fn microphone(levels: &[u16]) -> MicrophoneEngineNoise {
    let sample = |level: &u16| EngineNoiseSample {
        measured_at: Duration::ZERO,
        level: *level,
    };
    MicrophoneEngineNoise(levels.iter().map(sample).collect())
}

#[test]
fn sample_has_the_last_engine_noise_level_of_the_microphone_for_less_than_3_seconds() {
    let mut core = Core::new(SettingsSnapshot::default());
    core.apply(microphone(&[100, 200]), at(0));
    core.apply(microphone(&[]), at(1_000));

    assert_some_eq!(recorded_engine_noise(&mut core, 2_999), 200);
    assert_none!(recorded_engine_noise(&mut core, 3_000));
}

#[test]
fn current_engine_noise_level_of_a_device_replaces_the_level_of_the_microphone() {
    let (mut core, device_id) = core_with_external_device();
    core.apply(microphone(&[900]), at(0));
    assert_some_eq!(recorded_engine_noise(&mut core, 0), 900);

    core.apply(Bytes::new(device_id, b"$PCAID,N,,0,\r\n"), at(1_000));
    core.apply(microphone(&[901]), at(3_000));

    assert_some_eq!(recorded_engine_noise(&mut core, 3_999), 0);
    assert_some_eq!(recorded_engine_noise(&mut core, 4_000), 901);
}

#[test]
fn fix_without_utc_is_not_recorded() {
    let mut core = Core::new(SettingsSnapshot::default());
    let effects = core.apply(InternalGps::new(fix(50.0, 6.0)), at(0)).effects;
    assert_eq!(recording_effects(effects), []);
}

#[test]
fn fix_at_or_up_to_30_seconds_before_the_last_sample_is_dropped() {
    let mut core = Core::new(SettingsSnapshot::default());
    record(&mut core, UTC, 0);
    assert_eq!(record(&mut core, UTC, 1_000), []);
    assert_eq!(record(&mut core, UTC - 30_000, 2_000), []);
    assert_none!(question(&core));
}

fn question_emissions(effects: &[Effect]) -> Vec<Option<FlightBoundaryQuestion>> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Emit(Topic::FlightBoundaryQuestion(question)) => Some(*question),
            _ => None,
        })
        .collect()
}

#[test]
fn fix_more_than_3_hours_after_the_last_sample_asks_the_pilot_and_continues_the_recording() {
    let mut core = Core::new(SettingsSnapshot::default());
    record(&mut core, UTC, 0);
    assert_eq!(starts(record(&mut core, UTC + 3 * HOURS, 1_000)), [false]);
    assert_none!(question(&core));

    let effects = core
        .apply(utc_fix(UTC + 6 * HOURS + 1, 50.0), at(2_000))
        .effects;

    let question = FlightBoundaryQuestion::FixUtcJump {
        milliseconds: 3 * HOURS + 1,
    };
    assert_eq!(question_emissions(&effects), [Some(question)]);
    assert_eq!(starts(effects), [false]);
}

#[test]
fn fix_more_than_30_seconds_before_the_last_sample_asks_the_pilot_and_is_dropped() {
    let mut core = Core::new(SettingsSnapshot::default());
    record(&mut core, UTC, 0);

    let effects = core.apply(utc_fix(UTC - 30_001, 50.0), at(1_000)).effects;

    let question = FlightBoundaryQuestion::FixUtcJump {
        milliseconds: -30_001,
    };
    assert_eq!(question_emissions(&effects), [Some(question)]);
    assert_eq!(starts(effects), [false; 0]);
}

#[test]
fn continue_flight_after_a_backward_jump_records_no_fix_before_the_last_sample() {
    let mut core = Core::new(SettingsSnapshot::default());
    record(&mut core, UTC, 0);
    record(&mut core, UTC - 3 * DAYS, 1_000);

    let effects = core.apply(ContinueFlight, at(2_000)).effects;

    assert_eq!(question_emissions(&effects), [None]);
    assert_eq!(record(&mut core, UTC - 3 * DAYS + 1_000, 3_000), []);
    assert_none!(question(&core));
    assert_eq!(starts(record(&mut core, UTC + 1_000, 4_000)), [false]);
}

#[test]
fn new_flight_starts_a_recording_at_the_next_fix() {
    let mut core = Core::new(SettingsSnapshot::default());
    record(&mut core, UTC, 0);
    record(&mut core, UTC - 3 * DAYS, 1_000);

    let effects = core.apply(StartNewFlight, at(2_000)).effects;

    assert_eq!(question_emissions(&effects), [None]);
    assert_eq!(starts(effects), [false; 0]);
    assert_eq!(
        starts(record(&mut core, UTC - 3 * DAYS + 1_000, 3_000)),
        [true]
    );
    assert_eq!(
        starts(record(&mut core, UTC - 3 * DAYS + 2_000, 4_000)),
        [false]
    );
}

#[test]
fn new_flight_resets_the_wind() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, UTC, UTC + HOURS);
    assert_some!(assert_some!(instruments(&core).derived).wind);

    core.apply(StartNewFlight, at(0));

    assert_eq!(
        instruments(&core).derived.and_then(|derived| derived.wind),
        None
    );
}

#[test]
fn new_flight_resets_the_values_of_the_day() {
    let mut core = Core::new(SettingsSnapshot::default());
    let defaults = values_of_the_day(&core);
    set_values_of_the_day(&mut core);

    let effects = core.apply(StartNewFlight, at(1_000)).effects;

    let expected: Vec<_> = defaults.iter().cloned().map(Effect::Emit).collect();
    assert_eq!(effects, expected);
    assert_eq!(values_of_the_day(&core), defaults);
    assert_eq!(core.apply(StartNewFlight, at(2_000)).effects, []);
}

#[test]
fn new_recording_keeps_the_values_of_the_day() {
    let mut core = Core::new(SettingsSnapshot::default());
    set_values_of_the_day(&mut core);
    let before = values_of_the_day(&core);

    shell_utc(&mut core, UTC, 0);
    assert_eq!(starts(record(&mut core, UTC, 0)), [true]);
    assert_eq!(values_of_the_day(&core), before);

    // A resume after a suspend of more than 3 h starts a new recording.
    shell_utc(&mut core, UTC + 3 * HOURS + 1_000, 1_000);
    assert_eq!(starts(record(&mut core, UTC + 4 * HOURS, 1_000)), [true]);
    assert_eq!(values_of_the_day(&core), before);
}

/// Returns `true` for each recorded fix that starts a recording.
fn starts(effects: Vec<Effect>) -> Vec<bool> {
    recording_effects(effects)
        .iter()
        .map(|effect| matches!(effect, Effect::StartRecording(_)))
        .collect()
}

fn shell_utc(core: &mut Core, utc: i64, at_millis: u64) {
    let utc = UtcInstant::from_unix_milliseconds(utc);
    core.apply(UtcTick::new(utc), at(at_millis));
}

#[test]
fn fix_more_than_3_hours_of_shell_time_after_the_last_sample_starts_a_recording() {
    let mut core = Core::new(SettingsSnapshot::default());
    shell_utc(&mut core, UTC, 0);
    record(&mut core, UTC, 0);
    shell_utc(&mut core, UTC + 3 * HOURS, 1_000);
    assert_eq!(starts(record(&mut core, UTC + 1_000, 1_000)), [false]);
    shell_utc(&mut core, UTC + 6 * HOURS + 1, 2_000);
    assert_eq!(starts(record(&mut core, UTC + 2_000, 2_000)), [true]);
}

#[test]
fn new_recording_after_more_than_3_hours_of_shell_time_resets_the_wind() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, UTC, UTC + HOURS);
    shell_utc(&mut core, UTC + 3 * HOURS + 1, 0);

    let effects = core.apply(utc_fix(UTC + 1_000, 50.0), at(0)).effects;

    let instruments = single_instruments_emission(&effects);
    assert_none!(
        instruments
            .derived
            .as_ref()
            .and_then(|derived| derived.wind)
    );
    assert_eq!(starts(effects), [true]);
}

#[test]
fn first_sample_after_more_than_3_hours_of_shell_time_has_the_altitude_of_its_fix() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, UTC, UTC + HOURS);
    shell_utc(&mut core, UTC + 3 * HOURS + 1, 0);

    let effects = core.apply(utc_fix(UTC + 1_000, 50.0), at(0)).effects;

    let sample = effects.iter().find_map(|effect| match effect {
        Effect::StartRecording(sample) => Some(sample),
        _ => None,
    });
    assert_some!(assert_some!(sample).altitude_msl);
}

#[test]
fn new_recording_after_more_than_3_hours_of_shell_time_closes_the_question() {
    let mut core = Core::new(SettingsSnapshot::default());
    shell_utc(&mut core, UTC, 0);
    record(&mut core, UTC, 0);
    record(&mut core, UTC - 3 * DAYS, 1_000);
    assert_some!(question(&core));
    shell_utc(&mut core, UTC + 3 * HOURS + 2_001, 2_000);

    let effects = core.apply(utc_fix(UTC + 2_000, 50.0), at(2_000)).effects;

    assert_eq!(question_emissions(&effects), [None]);
    assert_eq!(starts(effects), [true]);
}

fn waypoint(name: &str, latitude_degrees: f64) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.into(),
        latitude_degrees,
        longitude_degrees: 6.0,
        elevation_meters: 0.,
    }
}

#[test]
fn new_flight_resets_task_progress() {
    let mut core = Core::new(SettingsSnapshot::default());
    for (name, latitude_degrees) in [("Start", 50.0), ("Finish", 51.0)] {
        add_task_point(&mut core, waypoint(name, latitude_degrees), at(0));
    }
    change_task(&mut core, TaskCommand::Select { id: 0 }, at(0));
    core.apply(utc_fix(UTC, 49.995), at(0));
    core.apply(utc_fix(UTC + 1_000, 50.005), at(1_000));
    change_task(&mut core, TaskCommand::AcceptStart, at(1_000));
    let started = core.task.snapshot();
    assert_some_eq!(started.target, 1);
    assert_some_eq!(
        started.progress.reached[0],
        TaskTime {
            unix_milliseconds: UTC + 500
        }
    );

    core.apply(StartNewFlight, at(2_000));
    core.apply(utc_fix(UTC + 2_000, 50.0), at(2_000));
    insta::assert_debug_snapshot!(core.task.snapshot());
}

fn restored_sample(utc: i64, latitude_degrees: f64) -> StoredSample {
    let sample = Sample {
        utc: UtcInstant::from_unix_milliseconds(utc),
        position: LatLon::from_degrees(latitude_degrees, 6.0),
        altitude_msl: None,
        vario: None,
        vertical_speed: None,
        netto: None,
        relative_vario: None,
        estimated_netto: None,
        estimated_relative_vario: None,
        engine_noise_level: None,
        wind: Some(Velocity {
            east: Speed::from_meters_per_second(-3.0),
            north: Speed::from_meters_per_second(4.0),
        }),
    };
    StoredSample {
        sample,
        terrain_elevation_meters: None,
    }
}

/// Restores a recording that the shell stored at the UTC of its last sample.
fn restore(core: &mut Core, last_utc: i64, utc: i64) -> Vec<Effect> {
    restore_stored(core, last_utc, last_utc, utc)
}

fn restore_stored(core: &mut Core, last_utc: i64, stored_utc: i64, utc: i64) -> Vec<Effect> {
    let samples = vec![
        restored_sample(last_utc - 1_000, 50.0),
        restored_sample(last_utc, 50.0),
    ];
    let input = RestoreRecording {
        samples,
        stored_utc: Some(UtcInstant::from_unix_milliseconds(stored_utc)),
        utc: UtcInstant::from_unix_milliseconds(utc),
        removed_engine_runs: Default::default(),
    };
    core.apply(input, at(0)).effects
}

#[test]
fn restore_discards_a_recording_that_the_shell_stored_more_than_3_hours_ago() {
    let mut core = Core::new(SettingsSnapshot::default());
    let last_utc = UTC + 3 * HOURS;
    let mut effects = restore_stored(&mut core, last_utc, UTC, UTC + 3 * HOURS + 1);
    effects.extend(record(&mut core, UTC + 1_000, 1_000));
    insta::assert_debug_snapshot!(effects);
}

#[test]
fn restore_continues_a_recording_with_an_old_fix_utc_that_the_shell_stored_recently() {
    let mut core = Core::new(SettingsSnapshot::default());
    let last_utc = UTC - 30 * 24 * HOURS;

    let effects = restore_stored(&mut core, last_utc, UTC, UTC + 3 * HOURS);
    assert_eq!(effects, [Effect::emit(instruments(&core).as_topic())]);

    assert_eq!(record(&mut core, last_utc, 0), []);
}

#[test]
fn restore_seeds_the_wind_from_the_last_sample() {
    let mut core = Core::new(SettingsSnapshot::default());
    let effects = restore(&mut core, UTC, UTC + 3 * HOURS);
    assert_eq!(effects, [Effect::emit(instruments(&core).as_topic())]);
    let derived = assert_some!(instruments(&core).derived);
    insta::assert_debug_snapshot!(derived.wind);
}

/// Rounds the sample wind to 1 µm/s. The wind passes through `atan2()`,
/// `sin()`, and `cos()`, and their last bit differs between platforms.
fn round_wind(mut effects: Vec<Effect>) -> Vec<Effect> {
    let round = |speed: Speed| {
        Speed::from_meters_per_second((speed.as_meters_per_second() * 1e6).round() / 1e6)
    };
    for effect in &mut effects {
        if let Effect::StartRecording(sample) | Effect::RecordSample(sample) = effect
            && let Some(wind) = &mut sample.wind
        {
            wind.east = round(wind.east);
            wind.north = round(wind.north);
        }
    }
    effects
}

#[test]
fn live_fix_after_restore_appends_to_the_recording() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, UTC, UTC + HOURS);
    assert_eq!(record(&mut core, UTC, 0), []);
    insta::assert_debug_snapshot!(round_wind(record(&mut core, UTC + 1_000, 1_000)));
}

/// Restores a recording that crosses the start line and enters `TP1`.
fn restore_flight(core: &mut Core) {
    let samples = [
        (0, 49.995),
        (1_000, 50.005),
        (120_000, 50.095),
        (121_000, 50.1),
    ]
    .map(|(offset, latitude_degrees)| restored_sample(UTC + offset, latitude_degrees));
    let input = RestoreRecording {
        samples: samples.into(),
        stored_utc: Some(UtcInstant::from_unix_milliseconds(UTC + 121_000)),
        utc: UtcInstant::from_unix_milliseconds(UTC + HOURS),
        removed_engine_runs: Default::default(),
    };
    core.apply(input, at(0));
}

fn restore_route(core: &mut Core, route: &[(&str, f64)]) {
    let points = route
        .iter()
        .zip(0..)
        .map(|(&(name, latitude_degrees), id)| TaskPoint::new(id, waypoint(name, latitude_degrees)))
        .collect::<Vec<_>>();
    let open = Task {
        next_id: points.len() as u32,
        points,
        ..Default::default()
    };
    let tasks = Tasks {
        open,
        others: Vec::new(),
        at_takeoff: None,
    };
    core.apply(RestoreTasks(tasks), at(0));
}

#[test]
fn restore_derives_task_progress_from_the_recording() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore_route(
        &mut core,
        &[("Start", 50.0), ("TP1", 50.1), ("Finish", 50.2)],
    );
    restore_flight(&mut core);
    change_task(&mut core, TaskCommand::AcceptStart, at(0));
    let task = core.task.snapshot();
    insta::assert_debug_snapshot!((task.target, task.progress));
}

/// The points of a task by their names and latitudes. All of them are at the same longitude.
type Route = [(&'static str, f64)];

/// Flies through the seconds and the latitudes of `track`, and applies each command after the fix with its index.
///
/// Expects the same state of the task after each fix when the app restarts after one of the fixes in `restarts`,
/// and the same last state after an edit that derives the progress again. Returns the last state.
fn assert_same_task_after_restart_and_edit(
    route: &Route,
    rule_set: RuleSet,
    track: &[(i64, f64)],
    commands: &[(usize, TaskCommand)],
    restarts: impl IntoIterator<Item = usize>,
) -> TaskProgress {
    let samples = track
        .iter()
        .map(|&(second, latitude_degrees)| restored_sample(UTC + second * 1_000, latitude_degrees));
    let samples = samples.collect::<Vec<_>>();
    let state = |core: &Core| {
        let task = core.task.snapshot();
        let (start, distance) = (
            core.task.detected_start(),
            core.task_values().distance_meters,
        );
        (
            task.target,
            task.progress,
            start,
            distance,
            core.route_ahead(),
        )
    };
    // Flies through the fixes from `first` on, and returns the state after each fix.
    let fly = |core: &mut Core, first: usize, commands: &[(usize, TaskCommand)]| {
        let states = (first..track.len()).map(|index| {
            let (second, latitude_degrees) = track[index];
            let fix = utc_fix(UTC + second * 1_000, latitude_degrees);
            core.apply(fix, at(second as u64 * 1_000));
            for (_, command) in commands.iter().filter(|(after, _)| *after == index) {
                // There can be no start to accept yet. The command then changes nothing.
                let change = ChangeTask::new(TaskId::default(), command.clone());
                let _ = core.apply(change, at(0)).response;
            }
            state(core)
        });
        states.collect::<Vec<_>>()
    };

    let mut live = Core::new(SettingsSnapshot::default());
    restore_route(&mut live, route);
    let points = live.task.route().points.clone();
    let rules = TaskRules {
        rule_set,
        ..Default::default()
    };
    change_task(&mut live, TaskCommand::Edit { points, rules }, at(0));
    let states = fly(&mut live, 0, commands);
    let last = assert_some!(states.last());

    for index in restarts {
        let mut core = restart(&live, &samples[..=index]);
        let case = format!("{rule_set:?}, {commands:?}, restart after {index}");
        assert_eq!(state(&core), states[index], "{case}");
        let later_states = fly(&mut core, index + 1, &[]);
        assert_eq!(later_states, states[index + 1..], "{case}");

        // A new name of a point derives the progress again.
        let mut points = core.task.route().points.clone();
        points[1].target = waypoint("Renamed", route[1].1);
        change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
        assert_eq!(state(&core), *last, "{case}");
    }
    last.1.clone()
}

/// The second and the sixth position are wrong. After the seventh one, the position jumps by 4 km, and the
/// glider then enters the finish cylinder at 50.155°.
#[test]
fn position_errors_give_the_same_task_live_after_a_restart_and_after_an_edit() {
    let track = [
        (0, 49.995),
        (1, 51.0),
        (2, 50.005),
        (100, 50.095),
        (101, 50.1),
        (102, 53.0),
        (103, 50.105),
        (104, 50.145),
        (105, 50.15),
        (106, 50.156),
        (107, 50.16),
        (108, 50.165),
    ];
    let route = [("Start", 50.0), ("TP1", 50.1), ("Finish", 50.2)];
    let commands = (0..track.len()).flat_map(|index| {
        let selections = [0, 1, 2].map(|id| TaskCommand::Select { id });
        let commands = selections.into_iter().chain([TaskCommand::AcceptStart]);
        commands.map(move |command| (index, command))
    });
    let cases = commands.flat_map(|it| [(RuleSet::Racing, it.clone()), (RuleSet::Aat, it)]);
    for (rule_set, command) in cases {
        let restarts = command.0..track.len();
        let is_accepted = matches!(command, (2.., TaskCommand::AcceptStart));
        let progress =
            assert_same_task_after_restart_and_edit(&route, rule_set, &track, &[command], restarts);
        if is_accepted && rule_set == RuleSet::Racing {
            assert_some!(progress.reached[2]);
        }
    }
}

/// The areas overlap from 50.42° to 50.48°, and the finish cylinder from 50.705° to 50.795° is partly in the second
/// area, which ends at 50.78°. The glider flies to the finish, back to the first area, and to the finish again. It
/// has a wrong position in the overlap, and a position jump on the way back.
#[test]
fn two_selections_give_the_same_aat_live_after_a_restart_and_after_an_edit() {
    let track = [
        (0, 49.995),
        (1, 50.005),
        (200, 50.15),
        (600, 50.45),
        (601, 52.0),
        (602, 50.45),
        (800, 50.6),
        (1000, 50.72),
        (1200, 50.9),
        (1400, 50.72),
        (1600, 50.55),
        (1601, 50.3),
        (1602, 50.3),
        (1603, 50.3),
        (1604, 50.3),
        (1800, 50.45),
        (2000, 50.6),
        (2200, 50.75),
    ];
    let route = [
        ("Start", 50.0),
        ("Area 1", 50.3),
        ("Area 2", 50.6),
        ("Finish", 50.75),
    ];
    let indexes = 2..track.len();
    let pairs = indexes.flat_map(|first| (first..track.len()).map(move |second| (first, second)));
    for (first, second) in pairs {
        for (first_id, second_id) in [(1, 2), (1, 3), (2, 1), (2, 3), (3, 1), (3, 2)] {
            let commands = [
                (1, TaskCommand::AcceptStart),
                (first, TaskCommand::Select { id: first_id }),
                (second, TaskCommand::Select { id: second_id }),
            ];
            let restarts = second..track.len();
            assert_same_task_after_restart_and_edit(
                &route,
                RuleSet::Aat,
                &track,
                &commands,
                restarts,
            );
        }
    }
}

/// The pilot selects the first area and the finish while the wrong second position is held back. The glider was in both
/// before it. The place of the skipped second area is at the time of these selections, between the first and the third
/// fix.
#[test]
fn a_finish_during_a_wrong_position_gives_the_same_scored_distance_after_a_restart() {
    let track = [(1000, 50.3), (1001, 52.0), (1002, 50.301), (1003, 50.302)];
    let route = [
        ("Start", 50.0),
        ("Area 1", 50.3),
        ("Area 2", 51.0),
        ("Finish", 50.3),
    ];
    let selections = [1, 3].map(|id| (1, TaskCommand::Select { id }));
    let restarts = 1..track.len();
    let progress = assert_same_task_after_restart_and_edit(
        &route,
        RuleSet::Aat,
        &track,
        &selections,
        restarts,
    );
    assert_some!(progress.reached[3]);
}

/// Returns the core after a restart of the app that restores these samples and the tasks of `core`.
fn restart(core: &Core, samples: &[StoredSample]) -> Core {
    let stored_utc = samples.last().map(|it| it.sample.utc);
    let mut restarted = Core::new(SettingsSnapshot::default());
    let recording = RestoreRecording {
        samples: samples.into(),
        stored_utc,
        utc: assert_some!(stored_utc),
        removed_engine_runs: Default::default(),
    };
    restarted.apply(recording, at(0));
    restarted.apply(RestoreTasks(core.task.tasks()), at(0));
    restarted
}

#[test]
fn a_restart_keeps_the_selected_point() {
    let mut core = Core::new(SettingsSnapshot::default());
    let route = [
        ("Start", 50.0),
        ("TP1", 50.1),
        ("TP2", 50.2),
        ("Finish", 50.3),
    ];
    restore_route(&mut core, &route);
    let track = [(0, 49.995), (1_000, 50.005)];
    let samples = track.map(|(offset, latitude)| restored_sample(UTC + offset, latitude));
    for (offset, latitude) in track {
        core.apply(utc_fix(UTC + offset, latitude), at(offset as u64));
    }
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(1_000));
    let target = |samples| restart(&core, samples).task.snapshot().target;
    assert_some_eq!(target(&samples), 2);
    // A crash can lose the last sample.
    assert_some_eq!(target(&samples[..1]), 2);
    // The selection belongs to an earlier recording.
    assert_some_eq!(target(&[restored_sample(UTC + 2_000, 49.995)]), 0);
}

/// Restores the recording before the route, in the order of the shell
/// startup.
#[test]
fn route_change_after_restore_derives_task_progress_from_restored_and_live_samples() {
    let mut core = Core::new(SettingsSnapshot::default());
    restore_flight(&mut core);
    let route = [
        ("Start", 50.0),
        ("TP1", 50.1),
        ("TP2", 50.2),
        ("Finish", 50.3),
    ];
    restore_route(&mut core, &route);
    core.apply(utc_fix(UTC + 240_000, 50.195), at(1_000));
    core.apply(utc_fix(UTC + 241_000, 50.2), at(2_000));
    change_task(&mut core, TaskCommand::AcceptStart, at(2_000));
    let mut points = core.task.route().points.clone();
    points.remove(1);
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(3_000));
    let task = core.task.snapshot();
    insta::assert_debug_snapshot!((task.target, task.progress));
}
