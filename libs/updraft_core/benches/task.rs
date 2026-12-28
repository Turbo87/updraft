//! Task detection cost over a synthetic task for a recorded flight.

use criterion::{Criterion, criterion_group, criterion_main};
use igcfile::{Policy, Reader, Record};
use std::hint::black_box;
use updraft_core::{
    ChangeTask, Core, Fix, InternalGps, NavigationTarget, RestoreTasks, RuleSet, SettingsSnapshot,
    Task, TaskAction, TaskCommand, TaskId, TaskPoint, TaskRules, Tasks, Timestamp, Topic,
    UtcInstant,
};
use updraft_geo::LatLon;

const RECORDING: &str = include_str!("../../../testdata/weglide_1141558.igc");
/// 2026-07-04, from the `HFDTE` record.
const FLIGHT_DATE: UtcInstant = UtcInstant::from_unix_milliseconds(1_783_123_200_000);
/// The flight reaches each point also with a cylinder of 500 m. The start and
/// finish point is 1.6 km from Stolberg-Diepenlinchen, and the first turnpoint
/// is 1.0 km from Utscheid. The second turnpoint is the most eastern fix.
const FLOWN_TASK: [(f64, f64); 4] = [
    (50.7685, 6.3045),
    (49.9904, 6.3512),
    (50.4664, 8.4747),
    (50.7685, 6.3045),
];
/// The flight starts this task and never reaches its first turnpoint, which is
/// 400 km to the north-east.
const MISSED_TASK: [(f64, f64); 3] = [(50.7685, 6.3045), (53.5, 10.), (50.7685, 6.3045)];

fn points(places: &[(f64, f64)]) -> Vec<TaskPoint> {
    let points = (0..).zip(places);
    let points = points.map(|(id, &(latitude_degrees, longitude_degrees))| {
        let target = NavigationTarget::MapPosition {
            latitude_degrees,
            longitude_degrees,
        };
        TaskPoint::new(id, target)
    });
    points.collect()
}

fn fixes() -> Vec<(Timestamp, Fix)> {
    let mut fixes = Vec::new();
    for line in Reader::new(RECORDING, Policy::lenient()) {
        if let Ok(line) = line
            && let (Record::B(record), Some(timestamp)) = (line.record, line.timestamp)
        {
            let millis = u64::try_from(timestamp.nanoseconds / 1_000_000).unwrap();
            let at = Timestamp::from_millis(millis);
            let fix = Fix {
                position: LatLon::from_degrees(record.lat(), record.lon()),
                altitude_ellipsoid: None,
                track: None,
                ground_speed: None,
                fix_time: Some(FLIGHT_DATE.saturating_add(at.since_start())),
            };
            fixes.push((at, fix));
        }
    }
    fixes
}

fn replay(fixes: &[(Timestamp, Fix)], task: bool) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let start = Timestamp::default();
    if task {
        let points = points(&FLOWN_TASK);
        let rules = TaskRules::default();
        let change = ChangeTask::new(TaskId::default(), TaskCommand::Edit { points, rules });
        core.apply(change, start).response.unwrap();
        let select = ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 0 });
        core.apply(select, start).response.unwrap();
    }
    for &(at, fix) in fixes {
        black_box(core.apply(InternalGps::new(fix), at));
    }
    if task {
        accept_start(&mut core);
    }
    core
}

/// Accepts the last start of the flight.
fn accept_start(core: &mut Core) {
    let accept = ChangeTask::new(TaskId::default(), TaskCommand::AcceptStart);
    core.apply(accept, Timestamp::default()).response.unwrap();
}

fn is_finished(core: &Core) -> bool {
    core.topics().iter().any(|topic| match topic {
        Topic::Task(task) => matches!(task.progress.reached[..], [.., Some(_)]),
        _ => false,
    })
}

fn bench_task(c: &mut Criterion) {
    let fixes = fixes();
    assert!(is_finished(&replay(&fixes, true)));
    let mut group = c.benchmark_group("weglide_1141558");
    group.sample_size(10);
    group.bench_function("without_task", |b| b.iter(|| replay(&fixes, false)));
    group.bench_function("with_task", |b| b.iter(|| replay(&fixes, true)));
    group.finish();
}

/// The time for a task that the pilot opens or edits at the end of a long flight. The turnpoints have
/// sectors without an outer limit. The pilot accepted the start, or did not accept any start yet.
fn bench_open_sectors(c: &mut Criterion) {
    let fixes = fixes();
    let mut core = replay(&fixes, false);
    // The start counts from the first fix until the glider reaches the first turnpoint.
    let utc = FLIGHT_DATE.saturating_add(fixes[0].0.since_start());
    let accepted = vec![TaskAction::AcceptStart { utc }];
    let mut group = c.benchmark_group("open_sectors");
    for (name, places, actions) in [
        ("flown", &FLOWN_TASK[..], accepted.clone()),
        ("missed", &MISSED_TASK, accepted),
        ("not_accepted", &FLOWN_TASK, Vec::new()),
    ] {
        let rules = TaskRules {
            rule_set: RuleSet::Dmst,
            ..Default::default()
        };
        let open = Task {
            points: points(places),
            rules,
            actions,
            ..Default::default()
        };
        let tasks = Tasks {
            open,
            others: Vec::new(),
            at_takeoff: None,
        };
        let mut derive = || core.apply(RestoreTasks(tasks.clone()), Timestamp::default());
        group.bench_function(name, |b| b.iter(&mut derive));
        assert_eq!(is_finished(&core), name == "flown");
    }
    group.finish();
}

criterion_group!(benches, bench_task, bench_open_sectors);
criterion_main!(benches);
