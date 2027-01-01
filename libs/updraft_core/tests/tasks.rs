use approx::assert_abs_diff_eq;
use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
use serde_json::{Value, json};
use updraft_core::{
    ChangeTask, CopyTask, Core, Effect, GetNavigationTarget, GetRecentTargets, MacCready,
    NavigationTarget, OpenNewTask, OpenTask, OtherTask, PublishedTask, RemoveTask, RenameTask,
    RestoreRecording, RestoreTasks, RuleSet, Sample, SetMacCready, SetNavigationTarget,
    SettingsSnapshot, StartNewFlight, StoredSample, Task, TaskCommand, TaskId, TaskName, TaskPoint,
    TaskProgress, TaskRules, TaskTiming, TaskValues, Tasks, Tick, Timestamp, Topic,
    TrafficTargetId, TrafficTargetIdType, UndoTaskRemoval, Update, UtcInstant, UtcTick, Zone,
};
use updraft_geo::LatLon;
use updraft_units::{Angle, EllipsoidAltitude, Length};

fn waypoint(name: &str) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.into(),
        latitude_degrees: 50.,
        longitude_degrees: 6.,
        elevation_meters: Some(100.),
    }
}

#[test]
fn a_task_can_be_edited_selected_and_pinned_independently_of_goto() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    add(&mut core, waypoint("Start"));
    assert_err!(
        core.apply(
            ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 0 }),
            at
        )
        .response
    );
    add(&mut core, waypoint("Finish"));
    change(&mut core, TaskCommand::Select { id: 1 });
    let task = task(&mut core);
    assert_some_eq!(task.target, 1);
    assert_ok!(
        core.apply(updraft_core::PinTarget(NavigationTarget::Task), at)
            .response
    );
    assert_ok!(
        core.apply(
            updraft_core::SetNavigationTarget(Some(waypoint("Elsewhere"))),
            at
        )
        .response
    );
    assert_eq!(self::task(&mut core), task);
    set_points(&mut core, &[]);
    let empty = self::task(&mut core);
    assert_eq!(empty.route.points, []);
    assert_none!(empty.target);
}

fn waypoint_at(latitude_degrees: f64, longitude_degrees: f64) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: "Point".into(),
        latitude_degrees,
        longitude_degrees,
        elevation_meters: Some(0.),
    }
}

/// Returns a command for a racing task with these points.
fn edit(points: Vec<TaskPoint>) -> TaskCommand {
    let rules = TaskRules::default();
    TaskCommand::Edit { points, rules }
}

/// Returns the default rules with this minimum finish height above MSL.
fn rules_with_finish_height(meters: f64) -> TaskRules {
    TaskRules {
        minimum_finish_height_meters: assert_ok!(serde_json::from_value(json!(meters))),
        ..Default::default()
    }
}

/// Returns the default rules with these limits of the start: a height above MSL in meters and a ground speed in
/// meters per second.
fn rules_with_start_limits(height: Option<f64>, speed: Option<f64>) -> TaskRules {
    TaskRules {
        maximum_start_height_meters: assert_ok!(serde_json::from_value(json!(height))),
        maximum_start_speed_meters_per_second: assert_ok!(serde_json::from_value(json!(speed))),
        ..Default::default()
    }
}

/// Adds `target` as the last point of the task, with a cylinder of 500 m as its zone.
fn add(core: &mut Core, target: NavigationTarget) {
    let route = task(core).route;
    let mut points = route.points;
    let zone = Some(RuleSet::GrandPrix.zones().turnpoint);
    points.push(TaskPoint {
        zone,
        ..TaskPoint::new(route.next_id, target)
    });
    change(core, edit(points));
}

/// Returns the points of the task with the given IDs, in the order of the IDs.
fn points(core: &mut Core, ids: &[u32]) -> Vec<TaskPoint> {
    let points = task(core).route.points;
    let find = |id: &u32| points.iter().find(|point| point.id == *id).cloned();
    ids.iter().map(|id| assert_some!(find(id))).collect()
}

/// Keeps only the points with the given IDs, in the order of the IDs.
fn set_points(core: &mut Core, ids: &[u32]) {
    let points = points(core, ids);
    change(core, edit(points));
}

/// Returns a core with a task through the given latitudes and longitudes. Each point has a cylinder of
/// 500 m.
fn route_through(points: &[(f64, f64)]) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    for &(latitude_degrees, longitude_degrees) in points {
        add(&mut core, waypoint_at(latitude_degrees, longitude_degrees));
    }
    core
}

/// A start, a turnpoint, and a finish 2.2 km apart along the equator, each with a cylinder of 500 m.
fn route() -> Core {
    route_through(&[(0., 0.), (0., 0.02), (0., 0.04)])
}

fn task(core: &mut Core) -> PublishedTask {
    let mut topics = core.topics().into_iter();
    let task = topics.find_map(|topic| match topic {
        Topic::Task(task) => Some(*task),
        _ => None,
    });
    assert_some!(task)
}

fn tasks(open: Task, others: Vec<Task>) -> Tasks {
    Tasks {
        open,
        others,
        at_takeoff: None,
    }
}

/// Restores the open task without other tasks.
fn restore(core: &mut Core, open: Task) {
    let others = Vec::new();
    core.apply(RestoreTasks(tasks(open, others)), Timestamp::default());
}

fn change(core: &mut Core, command: TaskCommand) {
    let at = Timestamp::default();
    assert_ok!(
        core.apply(ChangeTask::new(TaskId::default(), command), at)
            .response
    );
}

/// Accepts the last start. A late accept gives the same result as an early one.
fn accept(core: &mut Core) {
    change(core, TaskCommand::AcceptStart);
}

/// Expects that there is no start to accept.
#[track_caller]
fn assert_no_start(core: &mut Core) {
    let accept = ChangeTask::new(TaskId::default(), TaskCommand::AcceptStart);
    assert_err!(core.apply(accept, Timestamp::default()).response);
}

fn navigation_target(core: &mut Core) -> Option<NavigationTarget> {
    let at = Timestamp::default();
    core.apply(GetNavigationTarget, at).response
}

/// Returns the time at which the glider reached each point, in Unix milliseconds.
fn times(core: &mut Core) -> Vec<Option<i64>> {
    let reached = task(core).progress.reached.into_iter();
    reached.map(|it| Some(it?.unix_milliseconds)).collect()
}

fn reached_count(core: &mut Core) -> usize {
    times(core).into_iter().flatten().count()
}

fn finish_time(core: &mut Core) -> Option<i64> {
    times(core).last().copied().flatten()
}

fn fix(core: &mut Core, longitude: f64, millis: u64) {
    position_fix(core, 0., longitude, millis);
}

fn position_fix(core: &mut Core, latitude: f64, longitude: f64, millis: u64) {
    fix_with_utc(core, latitude, longitude, Some(millis as i64), millis);
}

/// Returns the task of a `Task` topic that an update emits.
fn emitted_task<R>(update: Update<R>) -> Option<PublishedTask> {
    update.effects.into_iter().find_map(|effect| match effect {
        Effect::Emit(Topic::Task(task)) => Some(*task),
        _ => None,
    })
}

fn fix_with_utc(
    core: &mut Core,
    latitude: f64,
    longitude: f64,
    utc: Option<i64>,
    millis: u64,
) -> Update<()> {
    core.apply(
        updraft_core::InternalGps::new(updraft_core::Fix {
            position: updraft_geo::LatLon::from_degrees(latitude, longitude),
            altitude_ellipsoid: None,
            track: None,
            ground_speed: None,
            fix_time: utc.map(updraft_core::UtcInstant::from_unix_milliseconds),
        }),
        Timestamp::from_millis(millis),
    )
}

#[test]
fn the_task_topic_follows_only_changes_of_the_task() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    let start_exit = emitted_task(fix_with_utc(&mut core, 0., 0.006, Some(2000), 2000));
    assert_none!(start_exit);
    let accept = ChangeTask::new(TaskId::default(), TaskCommand::AcceptStart);
    let accepted = emitted_task(core.apply(accept, Timestamp::from_millis(2100)));
    assert_some_eq!(accepted, task(&mut core));
    assert_some_eq!(task(&mut core).target, 1);
    let same_leg = emitted_task(fix_with_utc(&mut core, 0., 0.007, Some(3000), 3000));
    assert_none!(same_leg);
    assert_none!(emitted_task(core.apply(Tick, Timestamp::from_millis(3100))));
    let select = ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 2 });
    let selected = emitted_task(core.apply(select, Timestamp::from_millis(3200)));
    assert_some_eq!(assert_some!(selected).target, 2);
}

#[test]
fn task_advances_through_a_cylinder_between_reports_while_goto_remains_primary() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    assert_ok!(
        core.apply(
            updraft_core::SetNavigationTarget(Some(waypoint("Elsewhere"))),
            Timestamp::from_millis(2000)
        )
        .response
    );
    fix(&mut core, 0.014, 3000);
    fix(&mut core, 0.026, 4000);
    assert_some_eq!(task(&mut core).target, 2);
    fix(&mut core, 0.04, 5000);
    let task = task(&mut core);
    assert_none!(task.target);
    assert_eq!(times(&mut core), [Some(1749), Some(3126), Some(4679)]);
    assert_some_eq!(
        core.apply(GetNavigationTarget, Timestamp::from_millis(5000))
            .response,
        waypoint("Elsewhere")
    );
}

#[test]
fn the_start_is_the_last_start_exit_before_the_second_point() {
    let mut core = route();
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    fix(&mut core, 0., 150_000);
    fix(&mut core, 0.006, 200_000);
    assert_some_eq!(times(&mut core)[0], 187_430);
    fix(&mut core, 0.02, 250_000);
    fix(&mut core, 0., 300_000);
    fix(&mut core, -0.006, 350_000);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(times(&mut core)[0], 187_430);
}

#[test]
fn the_second_point_of_a_two_point_task_is_the_finish() {
    let mut core = route_through(&[(0., 0.), (0., 0.02)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.02, 100_000);
    accept(&mut core);
    fix(&mut core, 0., 150_000);
    fix(&mut core, -0.006, 200_000);
    assert_eq!(times(&mut core), [Some(61_229), Some(88_771)]);
}

#[test]
fn points_count_only_in_route_order_and_the_first_finish_entry_counts() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04)]);
    position_fix(&mut core, 0., 0.04, 50_000);
    position_fix(&mut core, 0., 0., 100_000);
    position_fix(&mut core, 0., 0.006, 150_000);
    accept(&mut core);
    position_fix(&mut core, 0., 0.04, 200_000);
    assert_eq!(reached_count(&mut core), 1);
    position_fix(&mut core, 0.02, 0.02, 250_000);
    position_fix(&mut core, 0., 0.04, 300_000);
    position_fix(&mut core, 0., 0.03, 350_000);
    position_fix(&mut core, 0., 0.04, 400_000);
    assert_eq!(
        times(&mut core),
        [Some(137_430), Some(242_033), Some(292_033)]
    );
}

#[test]
fn a_crossing_counts_after_a_gap_longer_than_10_seconds() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 61_000);
    accept(&mut core);
    assert_some_eq!(times(&mut core)[0], 45_916);
}

#[test]
fn fixes_that_the_recorder_does_not_record_do_not_count() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    // The fix time of a source is fresh for 3 s, so the fix at 5 s has no UTC.
    fix_with_utc(&mut core, 0., 0.006, None, 5000);
    fix(&mut core, 0., 6000);
    fix_with_utc(&mut core, 0., 0.006, Some(1000), 7000);
    fix(&mut core, 0., 8000);
    assert_no_start(&mut core);
}

#[test]
fn a_selection_of_the_start_keeps_the_progress_until_the_next_accepted_start() {
    let mut core = route();
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    fix(&mut core, 0.02, 150_000);
    let progress = task(&mut core).progress;
    let select = ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 0 });
    assert_ok!(core.apply(select, Timestamp::from_millis(150_000)).response);
    assert_eq!(task(&mut core).progress, progress);
    fix(&mut core, 0., 200_000);
    assert_eq!(task(&mut core).progress, progress);
    fix(&mut core, 0.006, 250_000);
    assert_eq!(task(&mut core).progress, progress);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    assert_eq!(times(&mut core), [Some(237_430), None, None]);
}

#[test]
fn a_selected_target_needs_a_new_entry() {
    let mut core = route();
    fix(&mut core, 0.02, 1000);
    change(&mut core, TaskCommand::Select { id: 1 });
    fix(&mut core, 0.021, 2000);
    assert_some_eq!(task(&mut core).target, 1);
    fix(&mut core, 0.014, 3000);
    fix(&mut core, 0.026, 4000);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn an_exit_from_the_start_counts_in_each_direction() {
    let mut core = route();
    fix(&mut core, 0.02, 50_000);
    fix(&mut core, 0., 100_000);
    assert_some_eq!(task(&mut core).target, 0);
    fix(&mut core, -0.006, 150_000);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn a_free_point_counts_and_is_restored_like_a_waypoint() {
    let mut core = route();
    let mut points = points(&mut core, &[0, 1, 2]);
    points[1].target = NavigationTarget::MapPosition {
        latitude_degrees: 0.,
        longitude_degrees: 0.02,
    };
    change(&mut core, edit(points.clone()));
    assert_eq!(task(&mut core).route.points, points);

    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    fix(&mut core, 0.02, 3000);
    let reached = task(&mut core);
    assert_some_eq!(reached.target, 2);
    assert_eq!(reached_count(&mut core), 2);

    let mut restarted = Core::new(SettingsSnapshot::default());
    restore(&mut restarted, reached.route);
    assert_eq!(task(&mut restarted).route.points, points);
}

#[test]
fn the_target_follows_a_skipped_point_and_clears_task_navigation_at_the_finish() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    let select = ChangeTask::new(TaskId::default(), TaskCommand::Select { id: 2 });
    assert_ok!(core.apply(select, Timestamp::from_millis(100_000)).response);
    fix(&mut core, 0.04, 150_000);
    let task_at_tp3 = task(&mut core);
    assert_some_eq!(task_at_tp3.target, 3);
    fix(&mut core, 0.06, 200_000);
    let finished = task(&mut core);
    assert_none!(finished.target);
    let expected = [Some(87_430), None, Some(143_395), Some(188_771)];
    assert_eq!(times(&mut core), expected);
    assert_none!(
        core.apply(GetNavigationTarget, Timestamp::from_millis(200_000))
            .response
    );
}

#[test]
fn a_route_edit_derives_progress_again_from_the_recorded_fixes() {
    let mut core = route_through(&[(0., 0.), (0., 0.04)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    fix(&mut core, 0.026, 150_000);
    accept(&mut core);
    add(&mut core, waypoint_at(0., 0.02));
    set_points(&mut core, &[0, 2, 1]);
    let task = task(&mut core);
    assert_some_eq!(task.target, 1);
    assert_eq!(times(&mut core), [Some(87_430), Some(123_771), None]);
}

/// Returns [`route()`] after an accepted start toward the turnpoint.
fn started_route() -> Core {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    core
}

#[test]
fn an_edit_before_the_start_targets_the_new_start() {
    let mut core = route();
    set_points(&mut core, &[2, 0, 1]);
    assert_some_eq!(task(&mut core).target, 2);
    set_points(&mut core, &[0, 1]);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn an_edit_before_the_start_keeps_a_selected_point_until_its_removal() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    change(&mut core, TaskCommand::Select { id: 1 });
    set_points(&mut core, &[0, 2, 1]);
    assert_some_eq!(task(&mut core).target, 1);
    // No point follows the removed one.
    set_points(&mut core, &[0, 2]);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn an_edit_after_the_start_targets_the_first_unreached_point() {
    let mut core = started_route();
    add(&mut core, waypoint_at(0., 0.06));
    assert_some_eq!(task(&mut core).target, 1);
    set_points(&mut core, &[0, 3, 1, 2]);
    assert_some_eq!(task(&mut core).target, 3);
    set_points(&mut core, &[0, 1, 2]);
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn a_new_start_that_the_glider_did_not_leave_is_not_reached() {
    let mut core = started_route();
    add(&mut core, waypoint_at(0., 0.06));
    set_points(&mut core, &[3, 0, 1, 2]);
    set_points(&mut core, &[3, 1, 2]);
    let task = task(&mut core);
    assert_eq!(reached_count(&mut core), 0);
    assert_some_eq!(task.target, 1);
}

#[test]
fn an_edit_after_the_start_keeps_a_selected_point() {
    let mut core = started_route();
    change(&mut core, TaskCommand::Select { id: 2 });
    add(&mut core, waypoint_at(0., 0.06));
    assert_some_eq!(task(&mut core).target, 2);
    set_points(&mut core, &[0, 1, 3, 2]);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn removing_a_selected_point_after_the_start_targets_the_following_one() {
    let mut core = started_route();
    add(&mut core, waypoint_at(0., 0.06));
    change(&mut core, TaskCommand::Select { id: 2 });
    set_points(&mut core, &[0, 1, 3]);
    assert_some_eq!(task(&mut core).target, 3);
    set_points(&mut core, &[0, 1]);
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn removing_a_missed_point_does_not_target_a_point_that_then_counts() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    fix(&mut core, 0.04, 150_000);
    fix(&mut core, 0.05, 200_000);
    assert_some_eq!(task(&mut core).target, 1);
    set_points(&mut core, &[0, 2, 3]);
    let task = task(&mut core);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(task.target, 3);
}

#[test]
fn removing_a_selected_point_skips_a_following_point_that_then_counts() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    fix(&mut core, 0.04, 150_000);
    position_fix(&mut core, 0.02, 0.02, 200_000);
    assert_eq!(reached_count(&mut core), 2);
    change(&mut core, TaskCommand::Select { id: 1 });
    set_points(&mut core, &[0, 2, 3]);
    let task = task(&mut core);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(task.target, 3);
}

#[test]
fn a_point_that_the_pilot_adds_after_the_finish_is_the_target() {
    let mut core = started_route();
    fix(&mut core, 0.02, 150_000);
    fix(&mut core, 0.04, 200_000);
    assert_none!(task(&mut core).target);
    add(&mut core, waypoint_at(0., 0.06));
    let task = task(&mut core);
    assert_none!(finish_time(&mut core));
    assert_some_eq!(task.target, 3);
}

#[test]
fn an_edit_that_leaves_one_point_clears_the_target() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    change(&mut core, TaskCommand::Select { id: 2 });
    set_points(&mut core, &[0, 2]);
    set_points(&mut core, &[2]);
    let task = task(&mut core);
    assert_eq!(task.route.points.len(), 1);
    assert_none!(task.target);
}

#[test]
fn a_new_flight_after_the_finish_targets_the_start() {
    let mut core = started_route();
    fix(&mut core, 0.02, 150_000);
    fix(&mut core, 0.04, 200_000);
    core.apply(StartNewFlight, Timestamp::from_millis(250_000));
    fix(&mut core, 0., 300_000);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn a_new_flight_after_a_skipped_point_targets_the_start() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fix(&mut core, 0.04, 150_000);
    assert_some_eq!(task(&mut core).target, 3);
    core.apply(StartNewFlight, Timestamp::from_millis(200_000));
    let task_before_the_fix = task(&mut core);
    assert_some_eq!(task_before_the_fix.target, 0);
    assert_eq!(reached_count(&mut core), 0);
    fix(&mut core, 0., 250_000);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn a_selection_before_the_first_fix_ends_at_this_fix() {
    let mut core = started_route();
    core.apply(StartNewFlight, Timestamp::from_millis(3000));
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_some_eq!(task(&mut core).target, 2);
    assert_eq!(task(&mut core).route.actions, []);
    fix(&mut core, 0., 4000);
    assert_eq!(reached_count(&mut core), 0);
    assert_some_eq!(task(&mut core).target, 0);
}

/// The second flight has the same times as the first one, as a replay server that repeats a file.
#[test]
fn a_new_flight_ends_the_selections_in_all_tasks() {
    let mut core = two_tasks();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0., 2000);
    change(&mut core, TaskCommand::Select { id: 2 });
    let removed = copy(&mut core, TaskId::default(), 2);
    open(&mut core, OTHER_ID);
    remove(&mut core, removed);

    core.apply(StartNewFlight, Timestamp::from_millis(3000));
    for (utc, millis) in [(1000, 4000), (2000, 5000), (3000, 6000)] {
        fix_with_utc(&mut core, 0., 0., Some(utc), millis);
    }
    undo_removal(&mut core, removed);
    for id in [TaskId::default(), removed] {
        open(&mut core, id);
        assert_some_eq!(task(&mut core).target, 0);
    }
}

/// Returns the UTC of the declaration in Unix milliseconds.
fn declared_at(core: &mut Core) -> Option<i64> {
    let declared_at = task(core).route.declared_at;
    declared_at.map(UtcInstant::unix_milliseconds)
}

/// Returns the UTC of the last edit in Unix milliseconds.
fn edited_at(core: &mut Core) -> Option<i64> {
    task(core)
        .route
        .edited_at
        .map(UtcInstant::unix_milliseconds)
}

/// Sets the device clock to `utc` in Unix milliseconds at the start of the core.
fn set_clock(core: &mut Core, utc: i64) {
    let tick = UtcTick::new(UtcInstant::from_unix_milliseconds(utc));
    core.apply(tick, Timestamp::default());
}

#[test]
fn an_edit_sets_its_time_and_only_changed_points_set_that_of_the_declaration() {
    let mut core = Core::new(SettingsSnapshot::default());
    set_clock(&mut core, 1_000_000);
    let point = |id, name| TaskPoint::new(id, waypoint(name));
    let [a, b, c] = [point(0, "A"), point(1, "B"), point(1, "C")];
    let set_points = |points: &[&TaskPoint]| edit(points.iter().copied().cloned().collect());

    for (millis, command, declared, edited) in [
        (100, set_points(&[&a]), 100, 100),
        (200, set_points(&[&a, &b]), 200, 200),
        (300, TaskCommand::Select { id: 1 }, 200, 200),
        (400, set_points(&[&a, &b]), 200, 400),
        (500, set_points(&[&b, &a]), 500, 500),
        (600, set_points(&[&b]), 600, 600),
        (700, set_points(&[&c]), 700, 700),
        (800, set_points(&[]), 800, 800),
    ] {
        let change = ChangeTask::new(TaskId::default(), command.clone());
        assert_ok!(core.apply(change, Timestamp::from_millis(millis)).response);
        let times = [declared_at(&mut core), edited_at(&mut core)];
        let expected = [declared, edited].map(|millis| Some(1_000_000 + millis));
        assert_eq!(times, expected, "{command:?}");
    }
}

#[test]
fn rejected_change_keeps_the_time_of_the_route() {
    let mut core = Core::new(SettingsSnapshot::default());
    let route = Task {
        declared_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
        ..task(&mut route()).route
    };
    restore(&mut core, route);
    set_clock(&mut core, 2_000);

    let points = vec![TaskPoint::new(0, NavigationTarget::Task)];
    for command in [TaskCommand::Select { id: 9 }, edit(points)] {
        let change = ChangeTask::new(TaskId::default(), command);
        assert_err!(core.apply(change, Timestamp::default()).response);
        assert_some_eq!(declared_at(&mut core), 1_000);
    }
}

#[test]
fn a_change_of_another_task_has_no_effect() {
    let mut core = route();
    let before = task(&mut core);
    let other_id = TaskId(uuid::Uuid::from_u128(1));
    for command in [edit(Vec::new()), TaskCommand::Select { id: 1 }] {
        let change = ChangeTask::new(other_id, command);
        assert_err!(core.apply(change, Timestamp::default()).response);
        assert_eq!(task(&mut core), before);
    }
}

#[test]
fn new_points_replace_the_route() {
    let mut core = started_route();
    let added = TaskPoint::new(7, waypoint("Added"));
    let mut points = points(&mut core, &[2, 0]);
    points.insert(1, added);
    change(&mut core, edit(points.clone()));
    let task = task(&mut core);
    assert_eq!(task.route.points, points);
    assert_eq!(task.route.next_id, 8);
    assert_eq!(reached_count(&mut core), 0);
    assert_some_eq!(task.target, 7);
}

#[test]
fn removing_the_selected_and_the_following_point_targets_the_next_one() {
    let mut core = started_route();
    add(&mut core, waypoint_at(0., 0.06));
    add(&mut core, waypoint_at(0., 0.08));
    change(&mut core, TaskCommand::Select { id: 2 });
    set_points(&mut core, &[0, 1, 4]);
    assert_some_eq!(task(&mut core).target, 4);
}

#[test]
fn new_points_keep_the_next_id_above_the_removed_points() {
    let mut core = route();
    set_points(&mut core, &[0, 1]);
    assert_eq!(task(&mut core).route.next_id, 3);
    set_points(&mut core, &[]);
    assert_eq!(task(&mut core).route.next_id, 3);
}

#[test]
fn an_invalid_point_rejects_all_new_points_and_rules() {
    let mut core = route();
    let before = task(&mut core);
    let traffic = NavigationTarget::Traffic {
        id: TrafficTargetId::new(TrafficTargetIdType::Address, 0xABC123),
    };
    let not_on_earth = NavigationTarget::MapPosition {
        latitude_degrees: 50.,
        longitude_degrees: 181.,
    };
    let invalid = [
        (0, waypoint("Same ID")),
        (3, NavigationTarget::Task),
        (4, traffic),
        (5, not_on_earth),
        (u32::MAX, waypoint("Last ID")),
    ];
    for (id, target) in invalid {
        let mut points = points(&mut core, &[1, 0]);
        points.push(TaskPoint::new(id, target));
        let rules = TaskRules {
            rule_set: RuleSet::Aat,
            ..Default::default()
        };
        let change = ChangeTask::new(TaskId::default(), TaskCommand::Edit { points, rules });
        assert_err!(core.apply(change, Timestamp::default()).response);
        assert_eq!(task(&mut core), before, "{id}");
    }
}

#[test]
fn change_without_a_device_clock_removes_the_old_time() {
    let mut core = Core::new(SettingsSnapshot::default());
    let route = Task {
        declared_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
        ..task(&mut route()).route
    };
    restore(&mut core, route);

    set_points(&mut core, &[1, 2]);
    assert_none!(declared_at(&mut core));
}

#[test]
fn a_change_of_only_a_limit_keeps_the_declaration_the_progress_and_the_target() {
    let mut core = Core::new(SettingsSnapshot::default());
    let route = Task {
        declared_at: Some(UtcInstant::from_unix_milliseconds(500)),
        ..task(&mut route()).route
    };
    restore(&mut core, route);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    // The pilot skips the turnpoint. The entry into the finish then removes the target.
    change(&mut core, TaskCommand::Select { id: 2 });
    position_fix(&mut core, 0.01, 0.02, 150_000);
    fix(&mut core, 0.04, 200_000);
    let before = task(&mut core);
    assert_eq!(times(&mut core), [Some(87_430), None, Some(189_943)]);
    assert_none!(before.target);

    let mut with_time = before.clone();
    with_time.route.rules.minimum_minutes = assert_ok!(serde_json::from_str("90"));
    let mut with_height = before.clone();
    with_height.route.rules = rules_with_finish_height(550.);
    let mut with_start_limits = before.clone();
    with_start_limits.route.rules = rules_with_start_limits(Some(1500.), Some(47.));
    for expected in [with_time, with_height, with_start_limits, before] {
        let Task { points, rules, .. } = expected.route.clone();
        let command = ChangeTask::new(TaskId::default(), TaskCommand::Edit { points, rules });
        let update = core.apply(command, Timestamp::from_millis(250_000));
        assert_ok!(update.response);
        assert_some_eq!(emitted_task(update), expected);
        // Without a change, the core does not publish the task again.
        assert_none!(emitted_task(
            core.apply(Tick, Timestamp::from_millis(250_000))
        ));
    }
}

#[test]
fn an_empty_task_has_rules() {
    let mut core = Core::new(SettingsSnapshot::default());
    let rules = TaskRules {
        rule_set: RuleSet::Dmst,
        ..Default::default()
    };
    let points = Vec::new();
    change(&mut core, TaskCommand::Edit { points, rules });
    let task = task(&mut core);
    assert_eq!(task.route.rules, rules);
    assert_eq!(task.zones, RuleSet::Dmst.zones());
}

#[test]
fn a_new_order_keeps_the_zones_of_the_points() {
    let mut core = route();
    let mut points = points(&mut core, &[2, 0, 1]);
    points[1].zone = Some(RuleSet::Racing.zones().finish);
    change(&mut core, edit(points.clone()));
    assert_eq!(task(&mut core).route.points, points);
}

/// Returns the points of [`route()`], each with a line as its own zone.
fn points_with_lines() -> Vec<TaskPoint> {
    let mut points = points(&mut route(), &[0, 1, 2]);
    for point in &mut points {
        point.zone = Some(RuleSet::Racing.zones().start);
    }
    points
}

#[test]
fn an_edit_can_have_a_line_only_at_the_start_and_the_finish() {
    let mut core = route();
    let mut points = points_with_lines();
    let before = task(&mut core);
    let command = ChangeTask::new(TaskId::default(), edit(points.clone()));
    assert_err!(core.apply(command, Timestamp::default()).response);
    assert_eq!(task(&mut core), before);

    points[1].zone = None;
    change(&mut core, edit(points.clone()));
    assert_eq!(task(&mut core).route.points, points);
}

#[test]
fn a_stored_line_stays_only_at_the_start_and_the_finish() {
    let mut core = Core::new(SettingsSnapshot::default());
    let mut points = points_with_lines();
    // Without this invalid point, the point after it is the start.
    let invalid = TaskPoint::new(3, NavigationTarget::Task);
    let route = Task {
        points: [vec![invalid], points.clone()].concat(),
        ..Default::default()
    };
    restore(&mut core, route);
    points[1].zone = None;
    assert_eq!(task(&mut core).route.points, points);
}

#[test]
fn restoring_a_route_targets_its_start() {
    let route = task(&mut route()).route;
    let mut core = Core::new(SettingsSnapshot::default());
    restore(&mut core, route.clone());
    assert_eq!(
        task(&mut core),
        PublishedTask {
            route,
            target: Some(0),
            progress: TaskProgress {
                reached: vec![None; 3]
            },
            zones: RuleSet::Racing.zones(),
            at_takeoff: None,
        }
    );
}

#[test]
fn restoring_a_route_skips_invalid_points_and_corrects_the_next_id() {
    let point = TaskPoint::new;
    let invalid = NavigationTarget::Waypoint {
        name: "Invalid".into(),
        latitude_degrees: 91.,
        longitude_degrees: 6.,
        elevation_meters: Some(100.),
    };
    let points = vec![
        point(4, waypoint("Start")),
        point(5, invalid),
        point(4, waypoint("Same ID")),
        point(6, NavigationTarget::Task),
        point(u32::MAX, waypoint("Last ID")),
        point(2, waypoint("Finish")),
    ];
    let mut core = Core::new(SettingsSnapshot::default());
    restore(
        &mut core,
        Task {
            points,
            declared_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
            ..Default::default()
        },
    );
    let route = task(&mut core).route;
    assert_eq!(
        route,
        Task {
            points: vec![point(4, waypoint("Start")), point(2, waypoint("Finish"))],
            next_id: 5,
            declared_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
            ..Default::default()
        }
    );
}

#[test]
fn restoring_task_navigation_without_a_task_target_selects_nothing() {
    let mut core = Core::new(SettingsSnapshot::default());
    assert_ok!(
        core.apply(
            updraft_core::RestoreNavigationTarget(Some(NavigationTarget::Task)),
            Timestamp::default()
        )
        .response
    );
    assert_none!(
        core.apply(GetNavigationTarget, Timestamp::default())
            .response
    );
}

#[test]
fn selecting_a_moved_point_navigates_to_the_task_without_a_recent_target() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    for name in ["Start", "Turn", "Finish"] {
        add(&mut core, waypoint(name));
    }
    set_points(&mut core, &[0, 2, 1]);
    let task = task(&mut core);
    let ids = task
        .route
        .points
        .iter()
        .map(|point| point.id)
        .collect::<Vec<_>>();
    assert_eq!(ids, [0, 2, 1]);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_some_eq!(self::task(&mut core).target, 2);
    let navigation = core.apply(GetNavigationTarget, at).response;
    assert_some_eq!(navigation, NavigationTarget::Task);
    assert_eq!(core.apply(GetRecentTargets, at).response, vec![]);
}

#[test]
fn removing_all_points_clears_only_task_navigation() {
    let mut core = route();
    let at = Timestamp::default();
    change(&mut core, TaskCommand::Select { id: 0 });
    set_points(&mut core, &[]);
    assert_none!(core.apply(GetNavigationTarget, at).response);
    let mut core = route();
    let traffic = NavigationTarget::Traffic {
        id: TrafficTargetId::new(TrafficTargetIdType::Address, 0xABC123),
    };
    let goto = SetNavigationTarget(Some(traffic.clone()));
    assert_ok!(core.apply(goto, at).response);
    set_points(&mut core, &[]);
    assert_some_eq!(core.apply(GetNavigationTarget, at).response, traffic);
}

#[test]
fn removing_points_stops_task_navigation_below_two_points() {
    let mut core = route();
    change(&mut core, TaskCommand::Select { id: 0 });
    set_points(&mut core, &[0, 1]);
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
    set_points(&mut core, &[0]);
    assert_none!(navigation_target(&mut core));
}

#[test]
fn the_second_point_starts_task_navigation_without_another_target() {
    let mut core = route_through(&[(0., 0.)]);
    assert_none!(navigation_target(&mut core));
    add(&mut core, waypoint_at(0., 0.02));
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);

    let stop = SetNavigationTarget(None);
    assert_ok!(core.apply(stop, Timestamp::default()).response);
    add(&mut core, waypoint_at(0., 0.04));
    assert_none!(navigation_target(&mut core));
}

#[test]
fn the_second_point_keeps_another_target() {
    let mut core = route_through(&[(0., 0.)]);
    let goto = SetNavigationTarget(Some(waypoint("Elsewhere")));
    assert_ok!(core.apply(goto, Timestamp::default()).response);
    add(&mut core, waypoint_at(0., 0.02));
    assert_some_eq!(navigation_target(&mut core), waypoint("Elsewhere"));
}

#[test]
fn an_undo_that_brings_back_all_points_starts_task_navigation() {
    let mut core = route();
    let points = task(&mut core).route.points;
    set_points(&mut core, &[]);
    assert_none!(navigation_target(&mut core));
    change(&mut core, edit(points));
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
}

#[test]
fn points_that_are_all_reached_do_not_start_task_navigation() {
    let mut core = route();
    for (index, longitude) in [0., 0.006, 0.02, 0.04].into_iter().enumerate() {
        fix(&mut core, longitude, 50_000 * (index as u64 + 1));
    }
    accept(&mut core);
    let points = task(&mut core).route.points;
    set_points(&mut core, &[]);
    change(&mut core, edit(points));
    assert_none!(task(&mut core).target);
    assert_none!(navigation_target(&mut core));
}

#[test]
fn restoring_a_route_below_two_points_stops_task_navigation() {
    let mut core = route();
    change(&mut core, TaskCommand::Select { id: 0 });
    let mut route = task(&mut core).route;
    route.points.truncate(2);
    restore(&mut core, route.clone());
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
    route.points.truncate(1);
    restore(&mut core, route);
    assert_none!(navigation_target(&mut core));
}

#[test]
fn a_route_below_two_points_keeps_a_separate_goto() {
    let mut core = route();
    let goto = SetNavigationTarget(Some(waypoint("Elsewhere")));
    assert_ok!(core.apply(goto, Timestamp::default()).response);
    set_points(&mut core, &[0, 1]);
    set_points(&mut core, &[0]);
    assert_some_eq!(navigation_target(&mut core), waypoint("Elsewhere"));
    restore(&mut core, Task::default());
    assert_some_eq!(navigation_target(&mut core), waypoint("Elsewhere"));
}

#[test]
fn a_task_pin_stays_when_the_route_drops_below_two_points() {
    let mut core = route_through(&[(0., 0.), (0., 0.02)]);
    fix(&mut core, 0.01, 1000);
    change(&mut core, TaskCommand::Select { id: 0 });
    let pin = updraft_core::PinTarget(NavigationTarget::Task);
    assert_ok!(core.apply(pin, Timestamp::default()).response);
    let task_pin = |core: &Core| {
        let pins = core.topics().into_iter().find_map(|topic| match topic {
            Topic::PinnedTargets(pins) => Some(pins),
            _ => None,
        });
        let [pin] = &assert_some!(pins)[..] else {
            panic!("The task pin is missing");
        };
        assert_eq!(pin.navigation.target, NavigationTarget::Task);
        (pin.primary, pin.navigation.guidance.is_some())
    };
    assert_eq!(task_pin(&core), (true, true));
    set_points(&mut core, &[0]);
    assert_eq!(task_pin(&core), (false, false));
    add(&mut core, waypoint("Finish"));
    assert_eq!(task_pin(&core), (true, true));
}

const OTHER_ID: TaskId = TaskId(uuid::Uuid::from_u128(1));

/// Returns the tasks that are not open.
fn others(core: &Core) -> Vec<OtherTask> {
    let mut topics = core.topics().into_iter();
    let others = topics.find_map(|topic| match topic {
        Topic::OtherTasks(others) => Some(others),
        _ => None,
    });
    assert_some!(others)
}

fn other_ids(core: &Core) -> Vec<TaskId> {
    others(core).iter().map(|other| other.task.id).collect()
}

fn open(core: &mut Core, id: TaskId) -> Update<Result<(), &'static str>> {
    let update = core.apply(OpenTask(id), Timestamp::default());
    assert_ok!(update.response);
    update
}

/// Returns the core of [`route()`] with another task through the points 0.02° and 0.04° east.
fn two_tasks() -> Core {
    let mut core = route();
    let open = task(&mut core).route;
    let points = points(&mut core, &[1, 2]);
    let rules = TaskRules {
        rule_set: RuleSet::Dmst,
        ..Default::default()
    };
    let other = Task {
        id: OTHER_ID,
        points,
        rules,
        next_id: 3,
        ..Default::default()
    };
    let others = vec![other];
    core.apply(RestoreTasks(tasks(open, others)), Timestamp::default());
    core
}

#[test]
fn opening_a_task_swaps_it_with_the_open_one() {
    let mut core = two_tasks();
    let first = task(&mut core).route;
    let [second] = &others(&core)[..] else {
        panic!("There should be one other task");
    };
    assert_eq!(second.zones, RuleSet::Dmst.zones());

    let update = open(&mut core, OTHER_ID);

    assert_eq!(task(&mut core).route, second.task);
    assert_eq!(task(&mut core).zones, second.zones);
    let zones = RuleSet::Racing.zones();
    let first = vec![OtherTask { task: first, zones }];
    assert_eq!(others(&core), first);
    let topic = Effect::Emit(Topic::OtherTasks(first));
    assert!(update.effects.contains(&topic));
}

#[test]
fn a_change_with_the_id_of_the_earlier_task_does_not_change_the_open_one() {
    let mut core = two_tasks();
    let first = task(&mut core).route.id;
    open(&mut core, OTHER_ID);
    let before = (task(&mut core), others(&core));
    let late = ChangeTask::new(first, edit(Vec::new()));
    assert_err!(core.apply(late, Timestamp::default()).response);
    assert_eq!((task(&mut core), others(&core)), before);
}

#[test]
fn an_unknown_task_does_not_open_and_the_open_task_stays() {
    let mut core = two_tasks();
    change(&mut core, TaskCommand::Select { id: 2 });
    let before = (task(&mut core), others(&core));
    let unknown = OpenTask(TaskId(uuid::Uuid::from_u128(2)));
    assert_err!(core.apply(unknown, Timestamp::default()).response);
    assert_eq!((task(&mut core), others(&core)), before);

    let already_open = before.0.route.id;
    open(&mut core, already_open);
    assert_eq!((task(&mut core), others(&core)), before);
}

#[test]
fn a_new_task_is_empty_and_keeps_the_rules() {
    let mut core = two_tasks();
    open(&mut core, OTHER_ID);
    let new_id = TaskId(uuid::Uuid::from_u128(2));
    core.apply(OpenNewTask(new_id), Timestamp::default());

    let new = task(&mut core);
    let rules = TaskRules {
        rule_set: RuleSet::Dmst,
        ..Default::default()
    };
    let expected = Task {
        id: new_id,
        rules,
        ..Default::default()
    };
    assert_eq!(new.route, expected);
    assert_eq!(other_ids(&core), [TaskId::default(), OTHER_ID]);

    // An empty task is not one of the other tasks.
    open(&mut core, OTHER_ID);
    assert_eq!(other_ids(&core), [TaskId::default()]);
}

#[test]
fn only_a_copy_keeps_the_limits_of_the_start_and_the_finish() {
    let mut core = route();
    let points = task(&mut core).route.points;
    let rules = TaskRules {
        minimum_finish_height_meters: rules_with_finish_height(550.).minimum_finish_height_meters,
        ..rules_with_start_limits(Some(1500.), Some(47.))
    };
    change(&mut core, TaskCommand::Edit { points, rules });

    let copy_id = copy(&mut core, TaskId::default(), 1);
    assert_eq!(task(&mut core).route.rules, rules);
    // The removal of the open task opens an empty one.
    remove(&mut core, copy_id);
    assert_eq!(task(&mut core).route.rules, TaskRules::default());

    open(&mut core, TaskId::default());
    assert_eq!(task(&mut core).route.rules, rules);
    let new_id = TaskId(uuid::Uuid::from_u128(2));
    core.apply(OpenNewTask(new_id), Timestamp::default());
    assert_eq!(task(&mut core).route.rules, TaskRules::default());
}

#[test]
fn an_opened_task_gets_its_progress_from_the_flight_and_its_own_actions() {
    let mut core = two_tasks();
    for (index, longitude) in [0., 0.006, 0.02, 0.026].into_iter().enumerate() {
        fix(&mut core, longitude, 1000 * (index as u64 + 1));
    }
    accept(&mut core);
    assert_eq!(reached_count(&mut core), 2);
    change(&mut core, TaskCommand::Select { id: 0 });
    let first = task(&mut core).progress;

    // The first point of the other task is the turnpoint of the open one.
    open(&mut core, OTHER_ID);
    assert_some_eq!(task(&mut core).target, 1);
    let accept = ChangeTask::new(OTHER_ID, TaskCommand::AcceptStart);
    assert_ok!(core.apply(accept, Timestamp::default()).response);
    let opened = task(&mut core);
    assert_eq!(reached_count(&mut core), 1);
    assert_some_eq!(opened.target, 2);
    fix(&mut core, 0.04, 5000);
    assert_some!(finish_time(&mut core));

    // The first task continues with the selection of the pilot, so the glider did not reach its finish.
    open(&mut core, TaskId::default());
    assert_eq!(task(&mut core).progress, first);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn an_opened_task_becomes_the_target_only_without_a_goto() {
    let task_target = Some(NavigationTarget::Task);
    let goto = Some(waypoint("Elsewhere"));
    for (target, opened, new) in [
        (task_target.clone(), task_target.clone(), None),
        (None, task_target, None),
        (goto.clone(), goto.clone(), goto),
    ] {
        let mut core = two_tasks();
        let set_target = SetNavigationTarget(target);
        assert_ok!(core.apply(set_target, Timestamp::default()).response);
        open(&mut core, OTHER_ID);
        assert_eq!(navigation_target(&mut core), opened);
        let new_id = TaskId(uuid::Uuid::from_u128(2));
        core.apply(OpenNewTask(new_id), Timestamp::default());
        assert_eq!(navigation_target(&mut core), new);
    }
}

#[test]
fn opening_a_task_changes_the_declaration_and_not_the_last_edit() {
    let mut core = two_tasks();
    set_clock(&mut core, 1_000);
    set_points(&mut core, &[1, 0]);
    set_clock(&mut core, 2_000);
    open(&mut core, OTHER_ID);
    assert_some_eq!(declared_at(&mut core), 2_000);
    assert_none!(edited_at(&mut core));

    set_clock(&mut core, 3_000);
    open(&mut core, TaskId::default());
    assert_some_eq!(declared_at(&mut core), 3_000);
    assert_some_eq!(edited_at(&mut core), 1_000);
}

#[test]
fn restoring_leaves_out_other_tasks_without_points_or_with_a_used_id() {
    let mut core = route();
    let open = task(&mut core).route;
    let other = |id, points| Task {
        id,
        points,
        ..Default::default()
    };
    let valid = vec![TaskPoint::new(0, waypoint("Start"))];
    let invalid = vec![TaskPoint::new(0, NavigationTarget::Task)];
    let others = vec![
        other(open.id, valid.clone()),
        other(OTHER_ID, invalid),
        other(OTHER_ID, valid.clone()),
        other(OTHER_ID, valid),
    ];
    core.apply(RestoreTasks(tasks(open, others)), Timestamp::default());
    assert_eq!(other_ids(&core), [OTHER_ID]);
}

fn name(name: &str) -> TaskName {
    assert_ok!(TaskName::try_from(name.to_owned()))
}

fn rename(core: &mut Core, id: TaskId, name: Option<TaskName>) -> Update<Result<(), &'static str>> {
    let update = core.apply(RenameTask { id, name }, Timestamp::default());
    assert_ok!(update.response);
    update
}

#[test]
fn a_new_name_changes_only_the_name() {
    let mut core = two_tasks();
    set_clock(&mut core, 1_000);
    set_points(&mut core, &[1, 0]);
    change(&mut core, TaskCommand::Select { id: 0 });
    let mut open = task(&mut core);
    let mut others = others(&core);
    set_clock(&mut core, 2_000);

    open.route.name = Some(name("Task A"));
    rename(&mut core, TaskId::default(), Some(name("Task A")));
    assert_eq!(task(&mut core), open);
    assert_eq!(self::others(&core), others);

    others[0].task.name = Some(name("Task B"));
    let update = rename(&mut core, OTHER_ID, Some(name("Task B")));
    assert_eq!(task(&mut core), open);
    assert_eq!(self::others(&core), others);
    let topic = Effect::Emit(Topic::OtherTasks(others));
    assert!(update.effects.contains(&topic));

    rename(&mut core, OTHER_ID, None);
    assert_none!(&self::others(&core)[0].task.name);

    let unknown = RenameTask {
        id: TaskId(uuid::Uuid::from_u128(2)),
        name: None,
    };
    assert_err!(core.apply(unknown, Timestamp::default()).response);
}

#[test]
fn a_name_stays_after_an_edit_and_a_new_task_has_none() {
    let mut core = two_tasks();
    rename(&mut core, TaskId::default(), Some(name("Task A")));
    for ids in [&[1, 0][..], &[]] {
        set_points(&mut core, ids);
        assert_some_eq!(task(&mut core).route.name, name("Task A"));
    }

    let new_id = TaskId(uuid::Uuid::from_u128(2));
    core.apply(OpenNewTask(new_id), Timestamp::default());
    assert_none!(task(&mut core).route.name);
}

/// Copies a task and returns the ID of the copy.
fn copy(core: &mut Core, id: TaskId, copy_id: u128) -> TaskId {
    let copy_id = TaskId(uuid::Uuid::from_u128(copy_id));
    let update = core.apply(CopyTask { id, copy_id }, Timestamp::default());
    assert_ok!(update.response);
    let topic = Effect::Emit(Topic::OtherTasks(others(core)));
    assert!(update.effects.contains(&topic));
    copy_id
}

#[test]
fn a_copy_opens_and_has_the_time_of_the_copy() {
    let mut core = two_tasks();
    rename(&mut core, TaskId::default(), Some(name("Task A")));
    set_clock(&mut core, 1_000);
    set_points(&mut core, &[1, 0]);
    let original = task(&mut core).route;
    open(&mut core, OTHER_ID);
    let open = task(&mut core).route;
    set_clock(&mut core, 2_000);

    let copy_id = copy(&mut core, original.id, 2);
    let time = Some(UtcInstant::from_unix_milliseconds(2_000));
    let expected = Task {
        id: copy_id,
        name: Some(name("Task A (2)")),
        edited_at: time,
        declared_at: time,
        ..original.clone()
    };
    assert_eq!(task(&mut core).route, expected);
    let others: Vec<_> = others(&core).into_iter().map(|it| it.task).collect();
    assert_eq!(others, [original, open]);
}

#[test]
fn a_copy_of_the_open_task_keeps_the_selected_point_and_a_goto_stays() {
    let mut core = two_tasks();
    fix(&mut core, 0., 1000);
    change(&mut core, TaskCommand::Select { id: 2 });
    copy(&mut core, TaskId::default(), 2);
    assert_some_eq!(task(&mut core).target, 2);
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);

    let goto = SetNavigationTarget(Some(waypoint("Elsewhere")));
    assert_ok!(core.apply(goto, Timestamp::default()).response);
    copy(&mut core, OTHER_ID, 3);
    assert_some_eq!(navigation_target(&mut core), waypoint("Elsewhere"));
}

#[test]
fn a_copy_gets_the_lowest_number_that_no_task_has() {
    let mut core = two_tasks();
    rename(&mut core, TaskId::default(), Some(name("Task A")));
    let second = copy(&mut core, TaskId::default(), 2);
    assert_some_eq!(task(&mut core).route.name, name("Task A (2)"));
    copy(&mut core, second, 3);
    assert_some_eq!(task(&mut core).route.name, name("Task A (3)"));
    rename(&mut core, second, Some(name("Task B")));
    copy(&mut core, TaskId::default(), 4);
    assert_some_eq!(task(&mut core).route.name, name("Task A (2)"));

    copy(&mut core, OTHER_ID, 5);
    assert_none!(task(&mut core).route.name);
}

#[test]
fn an_unknown_and_an_empty_task_have_no_copy() {
    let mut core = two_tasks();
    set_points(&mut core, &[]);
    let before = (task(&mut core), others(&core));
    let copy_id = TaskId(uuid::Uuid::from_u128(2));
    for id in [TaskId::default(), copy_id] {
        let copy = CopyTask { id, copy_id };
        assert_err!(core.apply(copy, Timestamp::default()).response);
    }
    assert_eq!((task(&mut core), others(&core)), before);
}

/// Removes a task. An empty task with `EMPTY_ID` opens when it was the open one.
fn remove(core: &mut Core, id: TaskId) {
    let empty_id = EMPTY_ID;
    let update = core.apply(RemoveTask { id, empty_id }, Timestamp::default());
    assert_ok!(update.response);
    let topic = Effect::Emit(Topic::OtherTasks(others(core)));
    assert!(update.effects.contains(&topic));
}

fn undo_removal(core: &mut Core, id: TaskId) {
    let update = core.apply(UndoTaskRemoval(id), Timestamp::default());
    assert_ok!(update.response);
    let topic = Effect::Emit(Topic::OtherTasks(others(core)));
    assert!(update.effects.contains(&topic));
}

const EMPTY_ID: TaskId = TaskId(uuid::Uuid::from_u128(9));

#[test]
fn the_removal_of_another_task_changes_nothing_else_and_the_undo_brings_it_back() {
    let mut core = two_tasks();
    change(&mut core, TaskCommand::Select { id: 2 });
    let stop = SetNavigationTarget(None);
    assert_ok!(core.apply(stop, Timestamp::default()).response);
    let before = (task(&mut core), others(&core));
    set_clock(&mut core, 1_000);

    remove(&mut core, OTHER_ID);
    assert_eq!(others(&core), []);
    assert_eq!(task(&mut core), before.0);
    assert_none!(navigation_target(&mut core));

    undo_removal(&mut core, OTHER_ID);
    assert_eq!((task(&mut core), others(&core)), before);
    assert_none!(navigation_target(&mut core));
    let again = core.apply(UndoTaskRemoval(OTHER_ID), Timestamp::default());
    assert_err!(again.response);
    assert_eq!(others(&core), before.1);
}

#[test]
fn the_removal_of_the_open_task_opens_an_empty_one_and_the_undo_does_not_open_it_again() {
    let task_target = Some(NavigationTarget::Task);
    let goto = Some(waypoint("Elsewhere"));
    for (target, removed) in [(task_target, None), (goto.clone(), goto)] {
        let mut core = two_tasks();
        open(&mut core, OTHER_ID);
        let set_target = SetNavigationTarget(target);
        assert_ok!(core.apply(set_target, Timestamp::default()).response);
        let open = task(&mut core).route;

        remove(&mut core, OTHER_ID);
        let expected = Task {
            id: EMPTY_ID,
            rules: open.rules,
            ..Default::default()
        };
        assert_eq!(task(&mut core).route, expected);
        assert_eq!(other_ids(&core), [TaskId::default()]);
        assert_eq!(navigation_target(&mut core), removed);

        undo_removal(&mut core, OTHER_ID);
        assert_eq!(task(&mut core).route, expected);
        assert_eq!(other_ids(&core), [TaskId::default(), OTHER_ID]);
        assert_eq!(others(&core)[1].task, open);
        assert_eq!(navigation_target(&mut core), removed);
    }
}

#[test]
fn each_of_several_removed_tasks_can_come_back_in_any_order() {
    let mut core = two_tasks();
    let third = copy(&mut core, OTHER_ID, 2);
    for id in [OTHER_ID, third, TaskId::default()] {
        remove(&mut core, id);
    }
    assert_eq!(others(&core), []);
    for id in [third, OTHER_ID] {
        undo_removal(&mut core, id);
    }
    assert_eq!(other_ids(&core), [third, OTHER_ID]);
}

#[test]
fn an_unknown_and_an_empty_task_cannot_be_removed() {
    let mut core = two_tasks();
    set_points(&mut core, &[]);
    let before = (task(&mut core), others(&core));
    for id in [TaskId::default(), TaskId(uuid::Uuid::from_u128(2))] {
        let empty_id = EMPTY_ID;
        let remove = RemoveTask { id, empty_id };
        assert_err!(core.apply(remove, Timestamp::default()).response);
    }
    assert_eq!((task(&mut core), others(&core)), before);
}

/// Returns a core with a task through the given latitudes and longitudes that uses the zones of a rule
/// set.
fn zone_route(rule_set: RuleSet, places: &[(f64, f64)]) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let points = (0..).zip(places);
    let points = points
        .map(|(id, &(latitude, longitude))| TaskPoint::new(id, waypoint_at(latitude, longitude)));
    let points = points.collect();
    let rules = TaskRules {
        rule_set,
        ..Default::default()
    };
    change(&mut core, TaskCommand::Edit { points, rules });
    core
}

/// Flies through the given latitudes and longitudes with one fix every 1000 seconds, so that the glider
/// can fly more than 100 km between two fixes. `index` is the number of the first fix.
fn fly(core: &mut Core, index: u64, track: &[(f64, f64)]) {
    for (index, &(latitude, longitude)) in (index..).zip(track) {
        position_fix(core, latitude, longitude, 1_000_000 * index);
    }
}

/// A start, a turnpoint 111 km to the east, and a finish 111 km to the north of it.
const RIGHT_ANGLE: [(f64, f64); 3] = [(0., 0.), (0., 1.), (1., 1.)];

#[test]
fn a_racing_task_counts_with_the_zones_of_its_points() {
    let mut core = zone_route(RuleSet::Racing, &RIGHT_ANGLE);
    // The start line goes 10 km to the north and to the south. The glider crosses it at 9 km.
    fly(&mut core, 1, &[(0.08, -0.001), (0.08, 0.001)]);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    // The keyhole opens to the south-east. Only the track between the two fixes goes through it.
    fly(&mut core, 3, &[(-0.02, 0.99), (0.01, 1.02)]);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(task(&mut core).target, 2);
    // The finish cylinder starts 5 km before the finish.
    fly(&mut core, 5, &[(0.95, 1.), (0.96, 1.)]);
    let task = task(&mut core);
    assert_none!(task.target);
    let expected = [Some(1_500_000), Some(3_333_333), Some(5_478_166)];
    assert_eq!(times(&mut core), expected);
}

#[test]
fn a_start_line_counts_only_forward_and_not_beside_its_ends() {
    let mut core = zone_route(RuleSet::Racing, &RIGHT_ANGLE);
    fly(&mut core, 1, &[(0., 0.001), (0., -0.001)]);
    fly(&mut core, 3, &[(0.1, -0.001), (0.1, 0.001)]);
    assert_no_start(&mut core);
}

#[test]
fn a_finish_line_counts_only_forward() {
    let mut core = zone_route(RuleSet::Fai, &RIGHT_ANGLE);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    fly(&mut core, 4, &[(1.001, 1.01), (1.001, 1.), (0.999, 1.)]);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(task(&mut core).target, 2);
    fly(&mut core, 7, &[(1.001, 1.)]);
    assert_some_eq!(finish_time(&mut core), 6_500_000);
    assert_none!(task(&mut core).target);
}

#[test]
fn a_glider_that_is_already_in_the_next_zones_reaches_them_at_the_same_moment() {
    // The second turnpoint and the finish are 330 m and 660 m behind the first turnpoint.
    let places = [(0., 0.), (0., 0.02), (0., 0.017), (0., 0.014)];
    let mut core = route_through(&places);
    fly(&mut core, 1, &[(0., 0.), (0., 0.006), (0., 0.016)]);
    accept(&mut core);
    let task = task(&mut core);
    assert_eq!(reached_count(&mut core), 4);
    // The first turnpoint starts at 0.0155°.
    assert_some_eq!(finish_time(&mut core), 2_950_842);
    assert_none!(task.target);
}

#[test]
fn a_reached_area_stays_the_target() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (0.5, 1.), (1., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.9)]);
    accept(&mut core);
    let in_area = task(&mut core);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(in_area.target, 1);

    // An edit does not advance it either.
    let mut points = in_area.route.points;
    points[3].target = waypoint_at(1.1, 1.);
    let rules = in_area.route.rules;
    change(&mut core, TaskCommand::Edit { points, rules });
    assert_some_eq!(task(&mut core).target, 1);

    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0.5, 1.)]);
    assert_eq!(reached_count(&mut core), 3);
    assert_some_eq!(task(&mut core).target, 2);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 5, &[(1.1, 1.)]);
    assert_some!(finish_time(&mut core));
    assert_none!(task(&mut core).target);
}

#[test]
fn a_new_recording_does_not_target_an_area_of_the_earlier_one() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    set_clock(&mut core, 0);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.9)]);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    // A gap of more than 3 hours starts a new recording.
    fly(&mut core, 20, &[(0., -0.001)]);
    assert_eq!(reached_count(&mut core), 0);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn a_change_of_a_zone_or_of_the_rule_set_derives_the_progress_again() {
    let mut core = zone_route(RuleSet::GrandPrix, &RIGHT_ANGLE);
    set_clock(&mut core, 5000);
    let declared_at = task(&mut core).route.declared_at;
    // The glider passes the turnpoint at 1.6 km. This is outside of the cylinder and inside of the keyhole.
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (-0.01, 1.01)]);
    accept(&mut core);
    let Task { points, rules, .. } = task(&mut core).route;
    let keyhole = RuleSet::Racing.zones().turnpoint;
    let mut with_keyhole = points.clone();
    with_keyhole[1].zone = Some(keyhole);
    let racing = TaskRules {
        rule_set: RuleSet::Racing,
        ..rules
    };

    for (points, rules, reached) in [
        (points.clone(), rules, 1),
        (with_keyhole, rules, 2),
        (points.clone(), rules, 1),
        (points, racing, 2),
    ] {
        change(&mut core, TaskCommand::Edit { points, rules });
        let task = task(&mut core);
        assert_eq!(reached_count(&mut core), reached);
        assert_some_eq!(task.target, reached as u32);
        assert_eq!(task.route.declared_at, declared_at);
    }
}

#[test]
fn the_exit_from_the_start_does_not_reach_a_turnpoint_at_the_same_place() {
    let mut core = route_through(&[(0., 0.), (0., 0.), (0., 0.02)]);
    fly(&mut core, 1, &[(0., 0.), (0.001, 0.006)]);
    accept(&mut core);
    assert_eq!(reached_count(&mut core), 1);
    fly(&mut core, 3, &[(0., 0.)]);
    assert_eq!(reached_count(&mut core), 2);
}

#[test]
fn a_reached_area_stays_the_target_only_while_it_is_one() {
    let places = [(0., 0.), (0., 1.), (1., 1.), (2., 1.)];
    let aat = TaskRules {
        rule_set: RuleSet::Aat,
        ..Default::default()
    };
    let racing = TaskRules::default();
    let inserted = TaskPoint::new(4, waypoint_at(0.5, 0.5));
    for (ids, rules, target) in [
        (&[0, 1, 2, 3][..], racing, Some(2)),
        (&[0, 1, 2, 3], aat, Some(1)),
        (&[0, 1], aat, None),
        (&[0, 4, 1, 2, 3], aat, Some(4)),
        (&[0, 1, 4, 2, 3], aat, Some(1)),
    ] {
        let mut core = zone_route(RuleSet::Aat, &places);
        fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
        accept(&mut core);
        let before = task(&mut core);
        assert_some_eq!(before.target, 1);
        let available = [before.route.points, vec![inserted.clone()]].concat();
        let points = ids.iter().map(|id| available[*id].clone()).collect();
        change(&mut core, TaskCommand::Edit { points, rules });
        assert_eq!(task(&mut core).target, target, "{ids:?}");
    }
}

/// Flies through the given latitudes and longitudes with one fix each second, and returns the number of
/// reached points and the next point after each fix. The first fix is at `second`.
fn fly_each_second(
    core: &mut Core,
    second: u64,
    track: &[(f64, f64)],
) -> Vec<(usize, Option<u32>)> {
    let fixes = (second..).zip(track);
    let states = fixes.map(|(second, &(latitude, longitude))| {
        position_fix(core, latitude, longitude, 1000 * second);
        (reached_count(core), task(core).target)
    });
    states.collect()
}

#[test]
fn a_single_wrong_position_has_no_effect() {
    let mut core = zone_route(RuleSet::Racing, &RIGHT_ANGLE);
    // The second fix and the fifth fix are at the turnpoint. The glider crosses the start line after the
    // third fix.
    fly_each_second(&mut core, 1000, &[(0., -0.002), (0., 1.)]);
    assert_no_start(&mut core);
    fly_each_second(&mut core, 1002, &[(0., -0.001), (0., 0.001)]);
    accept(&mut core);
    assert_eq!(times(&mut core), [Some(1_002_500), None, None]);
    assert_eq!(
        fly_each_second(&mut core, 1004, &[(0., 1.), (0., 0.002)]),
        [(1, Some(1)), (1, Some(1))]
    );

    let mut core = zone_route(RuleSet::Racing, &RIGHT_ANGLE);
    fly(&mut core, 0, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    // The first fix is at the finish.
    assert_eq!(
        fly_each_second(&mut core, 2001, &[(1., 1.), (0.001, 1.)]),
        [(2, Some(2)), (2, Some(2))]
    );
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
}

#[test]
fn fixes_count_with_their_own_time_after_they_confirm_a_position_jump() {
    let mut core = route_through(&[(0., 0.), (0., 1.)]);
    // The finish cylinder starts at 0.9955°.
    fly_each_second(&mut core, 1, &[(0., 0.), (0., 0.006)]);
    accept(&mut core);
    let track = [(0., 0.98), (0., 0.99), (0., 1.), (0., 1.01)];
    assert_eq!(
        fly_each_second(&mut core, 3, &track),
        [(1, Some(1)), (1, Some(1)), (1, Some(1)), (2, None),]
    );
    assert_some_eq!(finish_time(&mut core), 4551);
    assert_none!(navigation_target(&mut core));
}

#[test]
fn the_track_over_a_confirmed_position_jump_does_not_count() {
    // The first fix is 111 km in front of the start line, and the other ones are behind it.
    let mut core = zone_route(RuleSet::Racing, &RIGHT_ANGLE);
    let track = [
        (0., -1.),
        (0., 0.001),
        (0., 0.002),
        (0., 0.003),
        (0., 0.004),
        (0., 0.005),
    ];
    fly_each_second(&mut core, 1, &track);
    assert_no_start(&mut core);

    // An edit derives the progress again.
    let mut points = points(&mut core, &[0, 1, 2]);
    points[2].target = waypoint_at(1., 0.9);
    change(&mut core, edit(points));
    assert_no_start(&mut core);
}

/// Returns a task whose turnpoint is 2.2 km beside the way from the start to the finish. The glider started
/// at 87.43 s, passed the turnpoint, and is in the finish cylinder.
fn passed_turnpoint() -> Core {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    fix(&mut core, 0.04, 150_000);
    accept(&mut core);
    core
}

#[test]
fn a_finish_that_the_pilot_selects_too_late_counts_at_the_last_entry() {
    let mut core = passed_turnpoint();
    fix(&mut core, 0.05, 200_000);
    fix(&mut core, 0.04, 250_000);
    fix(&mut core, 0.041, 251_000);
    assert_eq!(times(&mut core), [Some(87_430), None, None]);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_eq!(times(&mut core), [Some(87_430), None, Some(227_542)]);
    // The pilot still needs the way to the airfield.
    assert_some_eq!(task(&mut core).target, 2);
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
}

#[test]
fn a_finish_does_not_count_at_once_after_the_glider_left_its_zone() {
    let mut core = passed_turnpoint();
    fix(&mut core, 0.05, 200_000);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_none!(finish_time(&mut core));
    fix(&mut core, 0.04, 250_000);
    assert_some_eq!(finish_time(&mut core), 227_542);
}

#[test]
fn a_finish_line_that_the_pilot_selects_too_late_counts_at_the_last_crossing() {
    let mut core = zone_route(RuleSet::Fai, &RIGHT_ANGLE);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    accept(&mut core);
    // The glider crosses the line forward, backward, and forward again.
    fly(&mut core, 3, &[(0.999, 1.), (1.001, 1.), (0.999, 1.)]);
    fly(&mut core, 6, &[(1.001, 1.), (1.1, 1.)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_some_eq!(finish_time(&mut core), 5_500_000);
}

#[test]
fn an_entry_into_the_finish_before_the_start_does_not_count() {
    // The start is in the finish cylinder with a radius of 5 km.
    let mut core = zone_route(RuleSet::Racing, &[(0., 0.), (0., 1.), (0., 0.)]);
    fly(&mut core, 1, &[(0., -0.1), (0., -0.001), (0., 0.001)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0., 0.002)]);
    assert_eq!(times(&mut core), [Some(2_500_000), None, None]);
    fly(&mut core, 5, &[(0., 0.1), (0., 0.)]);
    assert_eq!(reached_count(&mut core), 2);
}

#[test]
fn the_start_is_not_also_the_finish_on_the_same_line() {
    // The first and the last leg go to the east.
    let mut core = zone_route(RuleSet::Fai, &[(0., 0.), (0., 1.), (0., -1.), (0., 0.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    assert_eq!(times(&mut core), [Some(1_500_000), None, None, None]);
}

#[test]
fn a_finish_counts_at_the_last_reached_point_when_the_glider_was_in_its_zone_already() {
    // The first turnpoint is in the finish cylinder.
    let places = [(0., 0.), (0., 0.1), (0.1, 0.2), (0., 0.1)];
    let cylinder = Some(RuleSet::GrandPrix.zones().turnpoint);
    let mut core = zone_route(RuleSet::Racing, &places);
    let mut points = task(&mut core).route.points;
    points[1].zone = cylinder;
    change(&mut core, edit(points));
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.07)]);
    fly(&mut core, 4, &[(0., 0.1), (0., 0.11)]);
    accept(&mut core);
    let turnpoint = times(&mut core)[1];
    assert_some!(turnpoint);
    change(&mut core, TaskCommand::Select { id: 3 });
    assert_eq!(finish_time(&mut core), turnpoint);
}

#[test]
fn a_finish_line_does_not_count_at_once_without_a_crossing() {
    let mut core = zone_route(RuleSet::Fai, &[(0., 0.), (0., 1.), (1., 1.), (0., 0.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    assert_eq!(reached_count(&mut core), 2);
    change(&mut core, TaskCommand::Select { id: 3 });
    assert_none!(finish_time(&mut core));
}

#[test]
fn a_position_jump_into_the_finish_zone_is_no_entry() {
    let mut core = route_through(&[(0., 0.), (0., 0.02), (0., 0.5), (0., 1.)]);
    fly_each_second(&mut core, 1, &[(0., 0.), (0., 0.006), (0., 0.02)]);
    accept(&mut core);
    fly_each_second(&mut core, 4, &[(0., 1.); 4]);
    assert_eq!(reached_count(&mut core), 2);
    change(&mut core, TaskCommand::Select { id: 3 });
    assert_none!(finish_time(&mut core));
}

#[test]
fn a_first_start_removes_the_points_that_the_glider_reached_before_it() {
    let mut core = route();
    fix(&mut core, 0.01, 50_000);
    change(&mut core, TaskCommand::Select { id: 1 });
    fix(&mut core, 0.02, 100_000);
    assert_eq!(times(&mut core), [None, Some(77_542), None]);
    assert_some_eq!(task(&mut core).target, 2);
    fix(&mut core, 0., 150_000);
    fix(&mut core, 0.006, 200_000);
    assert_eq!(times(&mut core), [Some(187_430), None, None]);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn an_undo_of_the_removal_selects_the_point_again() {
    let mut core = started_route();
    add(&mut core, waypoint_at(0., 0.06));
    change(&mut core, TaskCommand::Select { id: 2 });
    let points = points(&mut core, &[0, 1, 2, 3]);
    set_points(&mut core, &[0, 1, 3]);
    assert_some_eq!(task(&mut core).target, 3);
    change(&mut core, edit(points.clone()));
    assert_some_eq!(task(&mut core).target, 2);

    // After another new order, a different point follows the removed one.
    set_points(&mut core, &[0, 3, 2, 1]);
    set_points(&mut core, &[0, 3, 1]);
    assert_some_eq!(task(&mut core).target, 1);
}

/// Two areas with a radius of 20 km that overlap. The center of the second one is 33 km behind the first.
const OVERLAPPING_AREAS: [(f64, f64); 4] = [(0., 0.), (0., 1.), (0., 1.3), (1., 1.3)];

#[test]
fn an_entry_into_the_zone_after_a_reached_area_advances_the_target() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0.5, 1.)]);
    assert_some_eq!(task(&mut core).target, 1);
    fly(&mut core, 5, &[(1., 1.)]);
    assert_some_eq!(task(&mut core).target, 2);
    assert_eq!(reached_count(&mut core), 3);
    fly(&mut core, 6, &[(2., 1.)]);
    assert_none!(navigation_target(&mut core));
    let expected = [1_500_000, 2_820_157, 4_638_253, 5_954_782];
    assert_eq!(times(&mut core), expected.map(Some));
}

#[test]
fn a_glider_reaches_two_areas_between_two_fixes_at_their_own_times() {
    let mut core = zone_route(RuleSet::Aat, &OVERLAPPING_AREAS);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.15)]);
    accept(&mut core);
    let expected = [Some(1_500_000), Some(2_713_087), Some(2_974_184), None];
    assert_eq!(times(&mut core), expected);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn a_glider_that_is_already_in_the_next_area_must_enter_it_again() {
    let mut core = in_second_area_first();
    // The second area starts at 1.12°.
    fly(&mut core, 7, &[(0., 1.13), (0., 1.11)]);
    assert_some_eq!(task(&mut core).target, 1);
    fly(&mut core, 9, &[(0., 1.13)]);
    assert_some_eq!(task(&mut core).target, 2);
    // The time is the same as after a selection.
    let times = times(&mut core);
    assert_some!(times[1]);
    assert_eq!(times[2], times[1]);
}

#[test]
fn the_finish_counts_only_after_the_last_area() {
    // The finish is between the areas.
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (0.5, 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0.5, 1.), (0.7, 1.)]);
    assert_some_eq!(task(&mut core).target, 1);
    fly(&mut core, 6, &[(1., 1.)]);
    assert_none!(finish_time(&mut core));
    fly(&mut core, 7, &[(0.5, 1.)]);
    assert_some!(finish_time(&mut core));
    assert_none!(task(&mut core).target);
}

#[test]
fn a_glider_that_reaches_the_last_area_in_the_finish_cylinder_must_enter_the_cylinder_again() {
    // The finish cylinder ends at 0.855°, and the area starts at 0.82°.
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (0., 0.81)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.84)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0., 0.9)]);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(task(&mut core).target, 1);
    fly(&mut core, 5, &[(0., 0.84)]);
    assert_some_eq!(finish_time(&mut core), 4_751_404);
}

#[test]
fn an_edit_after_an_automatic_change_can_target_the_area_before_it() {
    let places = [(0., 0.), (0., 1.), (1., 1.), (2., 1.), (3., 1.)];
    let mut core = zone_route(RuleSet::Aat, &places);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    fly(&mut core, 4, &[(1., 1.)]);
    assert_some_eq!(task(&mut core).target, 2);
    let task = task(&mut core).route;
    let inserted = TaskPoint::new(5, waypoint_at(0.5, 0.));
    for (index, removed, target) in [(2, 0, 1), (2, 1, 1), (1, 1, 5), (3, 0, 2)] {
        let mut points = task.points.clone();
        points.splice(index..index + removed, [inserted.clone()]);
        let rules = task.rules;
        change(&mut core, TaskCommand::Edit { points, rules });
        let target_after = self::task(&mut core).target;
        assert_some_eq!(target_after, target, "{index}, {removed}");
    }
}

#[test]
fn a_return_waits_for_the_selected_area() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    fly(&mut core, 4, &[(1., 1.)]);
    let before = times(&mut core);
    change(&mut core, TaskCommand::Select { id: 1 });
    // The glider leaves the second area and enters it again before it is in the first one.
    fly(&mut core, 5, &[(0.5, 1.), (0.9, 1.), (0.5, 1.)]);
    assert_some_eq!(task(&mut core).target, 1);
    fly(&mut core, 8, &[(0., 1.), (0.5, 1.)]);
    assert_some_eq!(task(&mut core).target, 1);
    fly(&mut core, 10, &[(0.9, 1.)]);
    assert_some_eq!(task(&mut core).target, 2);
    assert_eq!(times(&mut core), before);
    fly(&mut core, 11, &[(2., 1.)]);
    assert_some!(finish_time(&mut core));
}

#[test]
fn a_return_from_the_finish_waits_for_the_selected_area() {
    let (mut core, finished) = finished_aat(None);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 6, &[(1.5, 1.), (2., 1.), (1.5, 1.)]);
    assert_some_eq!(task(&mut core).target, 2);
    assert_eq!(times(&mut core), finished);
    fly(&mut core, 9, &[(1., 1.), (2., 1.)]);
    assert_none!(task(&mut core).target);
    assert_some_eq!(finish_time(&mut core), 9_954_782);
}

#[test]
fn a_selection_that_is_too_early_and_corrected_does_not_wait() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0.5, 1.)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 5, &[(1., 1.)]);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn the_pilot_can_fly_to_the_finish_again_and_its_time_stays() {
    let mut core = route_through(&[(0., 0.), (0., 0.02)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.02, 100_000);
    accept(&mut core);
    let finished = [Some(61_229), Some(88_771)];
    assert_eq!(times(&mut core), finished);
    assert_none!(navigation_target(&mut core));

    fix(&mut core, 0., 150_000);
    change(&mut core, TaskCommand::Select { id: 1 });
    fix(&mut core, 0.02, 200_000);
    assert_eq!(times(&mut core), finished);
    assert_some_eq!(task(&mut core).target, 1);
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
}

#[test]
fn a_start_after_a_finish_without_a_start_does_not_count() {
    let mut core = route();
    fix(&mut core, 0.03, 50_000);
    change(&mut core, TaskCommand::Select { id: 2 });
    fix(&mut core, 0.04, 100_000);
    fix(&mut core, 0., 150_000);
    fix(&mut core, 0.006, 200_000);
    assert_eq!(times(&mut core), [None, None, Some(77_542)]);
}

#[test]
fn a_start_does_not_reach_a_selected_finish_at_the_same_moment() {
    // The start line and the finish cylinder with a radius of 5 km are at the same place.
    let mut core = zone_route(RuleSet::Racing, &[(0., 0.), (0., 1.), (1., 1.), (0., 0.)]);
    fly(&mut core, 1, &[(0., -0.001)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 2, &[(0., 0.001), (0., 0.002)]);
    assert_eq!(times(&mut core), [Some(1_500_000), None, None, None]);
    assert_some_eq!(task(&mut core).target, 3);
}

#[test]
fn an_edit_that_makes_the_finish_count_ends_the_task_navigation() {
    let mut core = passed_turnpoint();
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
    set_points(&mut core, &[0, 2]);
    assert_some!(finish_time(&mut core));
    assert_none!(navigation_target(&mut core));
}

#[test]
fn a_selection_of_the_next_point_does_not_keep_it_after_an_insertion() {
    let mut core = started_route();
    change(&mut core, TaskCommand::Select { id: 1 });
    add(&mut core, waypoint_at(0., 0.06));
    set_points(&mut core, &[0, 3, 1, 2]);
    assert_some_eq!(task(&mut core).target, 3);
}

/// Returns a task with two areas that the glider finished with a tap in each area, and its times. The areas and the
/// finish are 111 km apart.
fn finished_aat(finish_zone: Option<Zone>) -> (Core, Vec<Option<i64>>) {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    let Task {
        mut points, rules, ..
    } = task(&mut core).route;
    points[3].zone = finish_zone;
    change(&mut core, TaskCommand::Edit { points, rules });
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(1., 1.)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 5, &[(2.01, 1.)]);
    let times = times(&mut core);
    assert_eq!(times.iter().flatten().count(), 4);
    (core, times)
}

#[test]
fn a_return_to_an_earlier_area_keeps_the_times_of_all_areas() {
    let (mut core, finished) = finished_aat(None);
    // The finish stays until the glider is in the area.
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 6, &[(1., 1.), (0.5, 1.)]);
    assert_eq!(times(&mut core), finished);
    fly(&mut core, 8, &[(0.1, 1.)]);
    let [areas @ .., _] = &finished[..] else {
        panic!("The task should have points");
    };
    assert_eq!(times(&mut core), [areas, &[None]].concat());
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn a_return_to_an_area_removes_the_finish_at_once_when_the_glider_is_in_the_area() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (0., 1.1)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.9)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0., 1.1)]);
    assert_some!(finish_time(&mut core));
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_none!(finish_time(&mut core));
}

#[test]
fn a_position_jump_into_the_area_of_a_return_removes_the_finish() {
    let (mut core, _) = finished_aat(None);
    change(&mut core, TaskCommand::Select { id: 1 });
    fly_each_second(&mut core, 5001, &[(0., 1.); 4]);
    assert_none!(finish_time(&mut core));
}

#[test]
fn a_finish_cylinder_counts_again_after_a_return_when_the_glider_did_not_leave_it() {
    // The finish cylinder is in the area.
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (0., 1.1)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.9)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0., 1.1)]);
    let finished = times(&mut core);
    for (index, longitude) in [(5, 1.11), (6, 1.12)] {
        change(&mut core, TaskCommand::Select { id: 1 });
        fly(&mut core, index, &[(0., longitude)]);
        assert_none!(finish_time(&mut core));
        change(&mut core, TaskCommand::Select { id: 2 });
        assert_eq!(times(&mut core), finished);
    }
}

#[test]
fn a_finish_line_needs_a_new_crossing_after_a_return() {
    let line = RuleSet::Fai.zones().finish;
    for crossings in [0, 1] {
        let (mut core, _) = finished_aat(Some(line));
        change(&mut core, TaskCommand::Select { id: 2 });
        // Without the second crossing, only the finish itself is before the return.
        let track = [(1.99, 1.), (2.01, 1.)].repeat(crossings);
        let index = 6 + track.len() as u64;
        fly(&mut core, 6, &track);
        fly(&mut core, index, &[(1.1, 1.)]);
        change(&mut core, TaskCommand::Select { id: 3 });
        assert_none!(finish_time(&mut core));
        fly(&mut core, index + 1, &[(2.01, 1.)]);
        assert_some!(finish_time(&mut core));
    }
}

#[test]
fn a_return_to_an_earlier_area_removes_the_finish() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.)]);
    accept(&mut core);
    let first = times(&mut core);
    // The time of the area stays while the glider flies in and out of it.
    fly(&mut core, 4, &[(0.3, 1.), (0., 1.)]);
    assert_eq!(times(&mut core), first);

    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 6, &[(1., 1.)]);
    assert_some!(finish_time(&mut core));
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 7, &[(0.1, 1.)]);
    assert_none!(finish_time(&mut core));
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 8, &[(1., 1.)]);
    assert_some_eq!(finish_time(&mut core), 7_949_757);
}

#[test]
fn an_area_that_the_pilot_selects_too_late_counts_at_the_first_entry() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0.5, 0.5), (0., 1.), (1., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    accept(&mut core);
    // The glider misses the first area and flies two times through the second one.
    fly(&mut core, 3, &[(0., 0.5), (0., 1.), (0., 1.5), (0., 1.)]);
    fly(&mut core, 7, &[(0., 0.5)]);
    assert_eq!(reached_count(&mut core), 1);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_eq!(
        times(&mut core),
        [Some(1_500_000), None, Some(3_640_674), None]
    );
    assert_some_eq!(task(&mut core).target, 2);
}

/// Flies into the second one of [`OVERLAPPING_AREAS`] from the north, and then into the first one.
fn in_second_area_first() -> Core {
    let mut core = zone_route(RuleSet::Aat, &OVERLAPPING_AREAS);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0.3, 0.6)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0.3, 1.3), (0., 1.3), (0., 1.15)]);
    assert_eq!(reached_count(&mut core), 2);
    assert_some_eq!(task(&mut core).target, 1);
    core
}

#[test]
fn an_area_that_the_glider_is_in_at_the_last_reached_point_has_the_time_of_this_point() {
    let mut core = in_second_area_first();
    fly(&mut core, 7, &[(0., 0.9)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    let times = times(&mut core);
    assert_some!(times[1]);
    assert_eq!(times[2], times[1]);
}

#[test]
fn an_area_that_the_pilot_selects_without_a_start_counts_only_when_the_glider_is_in_it() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    fly(&mut core, 1, &[(0., 0.5), (0., 1.), (0., 1.5)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(reached_count(&mut core), 0);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0., 1.1)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(times(&mut core), [None, Some(4_000_000), None]);
}

#[test]
fn a_visit_after_a_position_jump_needs_an_entry() {
    for (leaves, reached) in [(false, Some(8000)), (true, None)] {
        let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0.5, 0.5), (0., 1.), (1., 1.)]);
        fly_each_second(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
        accept(&mut core);
        fly_each_second(&mut core, 3, &[(0., 1.17); 4]);
        // The area ends at 1.1797°.
        let longitude = if leaves { 1.181 } else { 1.171 };
        fly_each_second(&mut core, 7, &[(0., longitude); 2]);
        change(&mut core, TaskCommand::Select { id: 2 });
        assert_eq!(times(&mut core)[2], reached);
    }
}

#[test]
fn an_area_at_the_place_of_the_start_cylinder_is_not_reached_at_the_start() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 0.), (0., 1.), (1., 1.)]);
    let Task {
        mut points, rules, ..
    } = task(&mut core).route;
    let cylinder = RuleSet::GrandPrix.zones().turnpoint;
    points[0].zone = Some(cylinder);
    points[1].zone = Some(cylinder);
    change(&mut core, TaskCommand::Edit { points, rules });
    // The exact time of the exit is between two milliseconds.
    for (index, longitude) in (1..).zip([0.006, 0.0061, 0.0062]) {
        fly(&mut core, 2 * index - 1, &[(0., 0.), (0., longitude)]);
        change(&mut core, TaskCommand::Select { id: 2 });
        change(&mut core, TaskCommand::Select { id: 1 });
        assert_eq!(reached_count(&mut core), 1);
        change(&mut core, TaskCommand::Select { id: 0 });
    }
}

#[test]
fn a_late_selection_keeps_the_later_points_that_the_glider_reached_after_the_area() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 3, &[(0., 1.), (1., 1.)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 5, &[(2., 1.), (1.5, 1.)]);
    let [start, None, second, finish] = times(&mut core)[..] else {
        panic!("The glider should not reach the first area");
    };
    change(&mut core, TaskCommand::Select { id: 1 });
    let first = Some(2_820_157);
    assert_eq!(times(&mut core), [start, first, second, finish]);
    assert_some!(finish);
    // The finish goes away when the glider is in the first area again.
    fly(&mut core, 7, &[(0.5, 1.), (0.1, 1.)]);
    assert_eq!(times(&mut core), [start, first, second, None]);
}

#[test]
fn a_late_selection_of_the_last_area_keeps_an_earlier_crossing_of_the_finish_line() {
    // The finish line is in the second area.
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0.5, 0.5), (0., 1.), (0., 1.05)]);
    let Task {
        mut points, rules, ..
    } = task(&mut core).route;
    points[3].zone = Some(RuleSet::Fai.zones().finish);
    change(&mut core, TaskCommand::Edit { points, rules });
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.5)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0., 1.), (0., 1.1)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    change(&mut core, TaskCommand::Select { id: 3 });
    let expected = [Some(1_500_000), None, Some(3_640_674), Some(4_500_000)];
    assert_eq!(times(&mut core), expected);
}

#[test]
fn a_late_start_does_not_reach_an_area_before_its_turn() {
    // The second area is on the way to the first one.
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.2), (0., 0.5), (0., 2.)]);
    fly(&mut core, 1, &[(0.3, 0.8)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 2, &[(0., 1.2)]);
    assert_eq!(reached_count(&mut core), 1);
    fly(
        &mut core,
        3,
        &[(0.3, 0.5), (0.1, -0.1), (0., -0.001), (0., 1.2)],
    );
    let [Some(_), Some(_), None, None] = times(&mut core)[..] else {
        panic!("The glider should reach only the first area after the start");
    };
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn the_finish_is_never_before_an_area_that_the_pilot_selects_during_a_wrong_position() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0.5, 0.5), (0., 1.), (0., 1.2)]);
    fly_each_second(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    accept(&mut core);
    // The finish cylinder starts at 1.1551°. The last fix is a wrong position.
    fly_each_second(&mut core, 3, &[(0., 1.1545); 4]);
    fly_each_second(&mut core, 7, &[(0.5, 0.)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly_each_second(&mut core, 8, &[(0., 1.1562)]);
    let expected = [Some(1500), None, Some(7000), Some(7000)];
    assert_eq!(times(&mut core), expected);
}

#[test]
fn a_later_area_counts_only_with_a_visit_after_the_first_visit_to_an_earlier_one() {
    let places = [(0., 0.), (0., 1.), (1., 1.), (2., 1.), (3., 1.)];
    let is_reached = |core: &mut Core| {
        let reached = times(core).into_iter().map(|time| time.is_some());
        reached.collect::<Vec<_>>()
    };
    // Flies from the second area to the third one and to the first one, and then through these latitudes.
    let fly_back = |later: &[f64]| {
        let mut core = zone_route(RuleSet::Aat, &places);
        fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0.7, 0.7)]);
        change(&mut core, TaskCommand::Select { id: 2 });
        fly(&mut core, 4, &[(1., 1.)]);
        change(&mut core, TaskCommand::Select { id: 3 });
        fly(&mut core, 5, &[(2., 1.)]);
        assert_eq!(is_reached(&mut core), [true, false, true, true, false]);
        // The glider goes back beside the second area.
        fly(&mut core, 6, &[(1.5, 1.5), (0.5, 1.5), (0., 1.)]);
        let later = later.iter().map(|latitude| (*latitude, 1.));
        fly(&mut core, 9, &later.collect::<Vec<_>>());
        core
    };

    let mut core = fly_back(&[]);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(is_reached(&mut core), [true, true, false, false, false]);

    let mut core = fly_back(&[1.]);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(is_reached(&mut core), [true, true, true, false, false]);

    // The glider is in the third area before and after the visit to the second one.
    let mut core = fly_back(&[1., 2.]);
    change(&mut core, TaskCommand::Select { id: 1 });
    let reached = times(&mut core);
    assert!(reached[..4].is_sorted(), "{reached:?}");
    assert_eq!(is_reached(&mut core), [true, true, true, true, false]);
}

#[test]
fn a_later_area_counts_again_when_the_glider_reaches_an_earlier_one_in_it() {
    let mut core = zone_route(RuleSet::Aat, &OVERLAPPING_AREAS);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0.3, 0.6)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0.3, 1.3), (0., 1.3)]);
    let second = times(&mut core)[2];
    assert_some!(second);
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 6, &[(0., 1.15)]);
    let entry = Some(5_802_246);
    assert_eq!(times(&mut core), [Some(1_500_000), entry, entry, None]);
}

#[test]
fn a_start_in_the_first_area_reaches_it_again() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 0.1), (1., 1.)]);
    fly(&mut core, 1, &[(0., -0.01)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(times(&mut core), [None, Some(1_000_000), None]);
    fly(&mut core, 2, &[(0., 0.01)]);
    assert_eq!(times(&mut core), [Some(1_500_000), Some(1_500_000), None]);
}

#[test]
fn a_finish_counts_after_the_selection_of_the_last_area_in_the_finish_zone() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (0., 1.3), (0., 1.1)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.12)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0., 1.13)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    change(&mut core, TaskCommand::Select { id: 3 });
    assert_eq!(times(&mut core)[2..], [Some(3_033_694), Some(3_033_694)]);
}

#[test]
fn a_selection_during_a_position_jump_counts_at_the_new_position() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    fly_each_second(&mut core, 1, &[(0., -0.001), (0., 0.001), (1., 1.)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_eq!(times(&mut core), [Some(1500), None, None, None]);
    // These fixes confirm the jump.
    fly_each_second(&mut core, 4, &[(1., 1.), (1., 1.), (1., 1.)]);
    assert_eq!(times(&mut core), [Some(1500), None, Some(3000), None]);
}

#[test]
fn an_area_that_the_pilot_selects_during_a_position_jump_keeps_its_time() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    // The second fix is 13 km from the first one. Both are in the area.
    fly_each_second(&mut core, 1, &[(0., 0.9), (0., 1.02)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(times(&mut core), [None, Some(2000), None]);
    // These fixes confirm the jump.
    fly_each_second(&mut core, 3, &[(0., 1.02); 3]);
    assert_eq!(times(&mut core), [None, Some(2000), None]);
}

#[test]
fn the_start_stays_the_next_point_until_the_pilot_accepts_it() {
    let mut core = route();
    fix(&mut core, 0., 50_000);
    let accept_start = ChangeTask::new(TaskId::default(), TaskCommand::AcceptStart);
    let ignore_start = ChangeTask::new(TaskId::default(), TaskCommand::IgnoreStart);
    for command in [&accept_start, &ignore_start] {
        assert_err!(core.apply(command.clone(), Timestamp::default()).response);
    }

    fix(&mut core, 0.006, 100_000);
    assert_some_eq!(task(&mut core).target, 0);
    assert_eq!(times(&mut core), [None; 3]);
    accept(&mut core);
    assert_some_eq!(task(&mut core).target, 1);
    assert_eq!(times(&mut core), [Some(87_430), None, None]);

    for command in [accept_start, ignore_start] {
        assert_err!(core.apply(command, Timestamp::default()).response);
    }
}

#[test]
fn a_late_accept_gives_the_same_result_as_an_early_one() {
    let track = [0., 0.006, 0.02, 0.026, 0.04];
    let progress = |accept_after: usize| {
        let mut core = route();
        for (index, longitude) in track.into_iter().enumerate() {
            fix(&mut core, longitude, 50_000 * (index as u64 + 1));
            if index == accept_after {
                accept(&mut core);
            }
        }
        assert_none!(navigation_target(&mut core));
        task(&mut core)
    };
    let early = progress(1);
    assert_none!(early.target);
    for accept_after in 2..track.len() {
        assert_eq!(progress(accept_after), early);
    }
}

#[test]
fn only_the_last_start_before_the_accept_counts() {
    let mut core = route();
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    // The glider reaches the turnpoint after the first start and then starts again.
    fix(&mut core, 0.02, 150_000);
    fix(&mut core, 0., 200_000);
    fix(&mut core, 0.006, 250_000);
    accept(&mut core);
    assert_eq!(times(&mut core), [Some(237_430), None, None]);
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn a_selection_of_another_point_accepts_the_last_start() {
    let mut core = route_through(&[(0., 0.), (0., 0.02), (0.02, 0.04), (0., 0.06)]);
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    fix(&mut core, 0.02, 150_000);
    change(&mut core, TaskCommand::IgnoreStart);
    // The glider goes back into the start zone.
    fix(&mut core, 0., 200_000);
    change(&mut core, TaskCommand::Select { id: 3 });
    let expected = [Some(87_430), Some(133_959), None, None];
    assert_eq!(times(&mut core), expected);
    assert_some_eq!(task(&mut core).target, 3);

    // The accepted start and the selection apply again after an edit.
    add(&mut core, waypoint_at(0., 0.08));
    assert_eq!(times(&mut core)[..4], expected);
    assert_some_eq!(task(&mut core).target, 3);
}

#[test]
fn a_selection_of_another_point_without_a_new_start_keeps_the_progress() {
    let mut core = started_route();
    fix(&mut core, 0.02, 3000);
    let before = task(&mut core);
    change(&mut core, TaskCommand::Select { id: 0 });
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_eq!(task(&mut core).progress, before.progress);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn an_accepted_start_makes_the_first_point_the_target_after_each_edit() {
    let mut core = started_route();
    add(&mut core, waypoint_at(0., 0.06));
    for ids in [&[0, 3, 1, 2][..], &[0, 2, 1], &[0, 1, 2]] {
        set_points(&mut core, ids);
        assert_some_eq!(task(&mut core).target, ids[1]);
        assert_some_eq!(times(&mut core)[0], 1749);
    }

    // The glider did not leave the new start yet.
    let mut points = points(&mut core, &[0, 1, 2]);
    points[0].target = waypoint_at(0., 0.006);
    change(&mut core, edit(points));
    assert_some_eq!(task(&mut core).target, 1);
    assert_eq!(times(&mut core), [None; 3]);
    fix(&mut core, 0.012, 3000);
    assert_some_eq!(task(&mut core).target, 1);
    assert_eq!(times(&mut core), [Some(2749), None, None]);
}

#[test]
fn a_copy_has_the_accepted_start() {
    let mut core = started_route();
    let progress = task(&mut core).progress;
    copy(&mut core, TaskId::default(), 2);
    assert_some_eq!(task(&mut core).target, 1);
    assert_eq!(task(&mut core).progress, progress);
}

#[test]
fn a_removal_of_the_start_keeps_the_second_attempt() {
    let mut core = route_through(&[(0., 0.), (0., 0.02), (0., 0.04), (0., 0.06)]);
    for (index, longitude) in [0., 0.006, 0.02, 0.04].into_iter().enumerate() {
        fix(&mut core, longitude, 50_000 * (index as u64 + 1));
    }
    accept(&mut core);
    assert_eq!(reached_count(&mut core), 3);

    change(&mut core, TaskCommand::Select { id: 0 });
    fix(&mut core, 0., 250_000);
    fix(&mut core, 0.006, 300_000);
    accept(&mut core);
    set_points(&mut core, &[1, 2, 3]);
    assert_eq!(times(&mut core)[1..], [None, None]);
    assert_some_eq!(task(&mut core).target, 2);
}

fn task_values(core: &Core) -> TaskValues {
    let mut topics = core.topics().into_iter();
    let values = topics.find_map(|topic| match topic {
        Topic::TaskValues(values) => Some(values),
        _ => None,
    });
    assert_some!(values)
}

/// Returns the time of the last start in Unix milliseconds.
fn last_start(core: &Core) -> Option<i64> {
    Some(task_values(core).last_start?.unix_milliseconds)
}

/// Returns the length of a way along the equator in meters, as the sum of its legs.
fn way(longitudes: &[f64]) -> f64 {
    let places = longitudes.iter().map(|it| LatLon::from_degrees(0., *it));
    let places: Vec<_> = places.collect();
    let legs = places.windows(2).map(|leg| leg[0].distance(leg[1]));
    legs.map(|leg| leg.as_meters()).sum()
}

#[test]
fn the_task_values_have_the_task_distance_and_the_remaining_distance() {
    let mut core = route();
    let distance_meters = Some(way(&[0., 0.02, 0.04]));
    let values = task_values(&core);
    assert_eq!(values.distance_meters, distance_meters);
    assert_none!(values.remaining_distance);

    let assert_remaining = |core: &Core, meters: f64| {
        let values = task_values(core);
        assert_eq!(values.distance_meters, distance_meters);
        let remaining = assert_some!(values.remaining_distance);
        assert_abs_diff_eq!(remaining.meters, meters, epsilon = 1e-6);
        assert!(!remaining.stale);
    };
    fix(&mut core, -0.002, 50_000);
    assert_remaining(&core, way(&[-0.002, 0., 0.02, 0.04]));
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    assert_remaining(&core, way(&[0.006, 0.02, 0.04]));
    // The way back to a missed turnpoint counts too.
    change(&mut core, TaskCommand::Select { id: 2 });
    fix(&mut core, 0.03, 150_000);
    assert_remaining(&core, way(&[0.03, 0.04]));
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_remaining(&core, way(&[0.03, 0.02, 0.04]));

    core.apply(Tick, Timestamp::from_millis(200_000));
    assert!(assert_some!(task_values(&core).remaining_distance).stale);

    change(&mut core, TaskCommand::Select { id: 2 });
    fix(&mut core, 0.04, 250_000);
    assert_none!(task(&mut core).target);
    let finished = task_values(&core);
    assert_eq!(finished.distance_meters, distance_meters);
    assert_none!(finished.remaining_distance);
}

#[test]
fn the_task_values_follow_an_edit() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    set_points(&mut core, &[0, 1]);
    let values = task_values(&core);
    assert_some_eq!(values.distance_meters, way(&[0., 0.02]));
    let remaining = assert_some!(values.remaining_distance);
    assert_eq!(remaining.meters, way(&[0., 0.02]));

    set_points(&mut core, &[0]);
    assert_eq!(task_values(&core), TaskValues::default());
}

/// Returns `route()` with a finish cylinder of 1 km whose distances end at its edge. `values` replaces the
/// values of this zone.
fn route_to_the_edge(values: Value) -> Core {
    let mut zone = json!({
        "style": "symmetrical", "r1Meters": 1000., "a1Degrees": 180., "r2Meters": 0.,
        "a2Degrees": 0., "a12Degrees": 0., "line": false, "distanceToEdge": true,
    });
    for (field, value) in values.as_object().unwrap() {
        zone[field] = value.clone();
    }
    let mut core = route();
    let mut points = task(&mut core).route.points;
    points[2].zone = Some(assert_ok!(serde_json::from_value(zone)));
    change(&mut core, edit(points));
    core
}

#[test]
fn the_task_values_can_end_at_the_edge_of_the_finish_cylinder() {
    let mut core = route_to_the_edge(json!({}));
    let distance_meters = way(&[0., 0.02, 0.04]) - 1000.;
    let assert_values = |core: &Core, remaining_meters: f64| {
        let values = task_values(core);
        let distance = assert_some!(values.distance_meters);
        assert_abs_diff_eq!(distance, distance_meters, epsilon = 1e-6);
        let remaining = assert_some!(values.remaining_distance);
        assert_abs_diff_eq!(remaining.meters, remaining_meters, epsilon = 1e-6);
    };
    fix(&mut core, 0., 50_000);
    assert_values(&core, distance_meters);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    assert_values(&core, way(&[0.006, 0.02, 0.04]) - 1000.);
    fix(&mut core, 0.02, 150_000);
    assert_values(&core, way(&[0.02, 0.04]) - 1000.);
}

#[test]
fn the_way_to_the_edge_is_never_negative() {
    // The turnpoint and the start are inside of the finish cylinder.
    let mut core = route_to_the_edge(json!({"r1Meters": 10_000.}));
    let values = task_values(&core);
    assert_some_eq!(values.distance_meters, way(&[0., 0.02]));
    fix(&mut core, 0., 50_000);
    change(&mut core, TaskCommand::Select { id: 2 });
    let remaining = assert_some!(task_values(&core).remaining_distance);
    assert_eq!(remaining.meters, 0.);
}

#[test]
fn only_a_finish_cylinder_can_shorten_the_last_leg() {
    let keyhole = json!({"a1Degrees": 45., "r2Meters": 500., "a2Degrees": 180.});
    for (values, reduction) in [
        (json!({"distanceToEdge": false}), 0.),
        (json!({"line": true}), 0.),
        (json!({"a1Degrees": 45.}), 0.),
        (keyhole, 0.),
        // A ring is no cylinder, but a cylinder can consist of two parts.
        (json!({"r2Meters": 500.}), 0.),
        (json!({"r2Meters": 500., "a2Degrees": 180.}), 1000.),
    ] {
        let core = route_to_the_edge(values);
        let distance = assert_some!(task_values(&core).distance_meters);
        let expected = way(&[0., 0.02, 0.04]) - reduction;
        assert_abs_diff_eq!(distance, expected, epsilon = 1e-6);
    }

    // The start and the turnpoint have no edge that counts.
    let to_edge = task(&mut route_to_the_edge(json!({}))).route.points[2].zone;
    let mut core = route_to_the_edge(json!({"distanceToEdge": false}));
    let mut points = task(&mut core).route.points;
    points[0].zone = to_edge;
    points[1].zone = to_edge;
    change(&mut core, edit(points));
    assert_some_eq!(task_values(&core).distance_meters, way(&[0., 0.02, 0.04]));
}

#[test]
fn the_german_contest_rules_measure_to_the_edge_of_the_finish() {
    for (rule_set, reduction) in [
        (RuleSet::Racing, 5000.),
        (RuleSet::Aat, 5000.),
        (RuleSet::Dmst, 0.),
        (RuleSet::Fai, 0.),
        (RuleSet::GrandPrix, 0.),
    ] {
        let core = zone_route(rule_set, &[(0., 0.), (0., 1.), (0., 2.)]);
        let distance = assert_some!(task_values(&core).distance_meters);
        assert_abs_diff_eq!(distance, way(&[0., 1., 2.]) - reduction, epsilon = 1e-6);
    }
}

#[test]
fn the_distances_of_an_aat_go_through_the_targets_of_the_areas() {
    // With a MacCready setting of 0, the target is at the nearest place: 20 km from the center in the direction between
    // the two legs.
    let [start, area, finish] = RIGHT_ANGLE;
    let center = LatLon::from_degrees(area.0, area.1);
    let nearest = center.destination(Angle::from_degrees(-45.), Length::from_kilometers(20.));
    let nearest = (
        nearest.latitude().as_degrees(),
        nearest.longitude().as_degrees(),
    );
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    let mac_cready = assert_ok!(MacCready::try_from(0.));
    core.apply(SetMacCready { mac_cready }, Timestamp::default());
    let distance = assert_some!(task_values(&core).distance_meters);
    let expected = way_through(&[start, nearest, finish]) - 5000.;
    assert_abs_diff_eq!(distance, expected, epsilon = 10.);

    let assert_remaining = |core: &Core, places: &[(f64, f64)], epsilon: f64| {
        let values = task_values(core);
        assert_none!(values.distance_meters);
        let remaining = assert_some!(values.remaining_distance);
        let expected = way_through(places) - 5000.;
        assert_abs_diff_eq!(remaining.meters, expected, epsilon = epsilon);
    };
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    accept(&mut core);
    assert_remaining(&core, &[(0., 0.001), nearest, finish], 10.);
    // The target is at the glider when this gives a longer task distance.
    fly(&mut core, 3, &[(0., 0.9), (-0.1, 1.05)]);
    assert_eq!(reached_count(&mut core), 2);
    assert_remaining(&core, &[(-0.1, 1.05), finish], 1e-6);
}

/// Expects that the route and the task distance go through these latitudes and longitudes. The distance ends at the edge
/// of a finish cylinder of 5 km.
#[track_caller]
fn assert_scored(core: &Core, places: &[(f64, f64)]) {
    let values = task_values(core);
    let distance = assert_some!(values.distance_meters);
    // The start at a place has a rounding error of up to 1 ms.
    assert_abs_diff_eq!(distance, way_through(places) - 5000., epsilon = 0.1);
    assert_eq!(values.route.len(), places.len());
    for (place, (latitude, longitude)) in values.route.iter().zip(places) {
        assert_abs_diff_eq!(place.latitude_degrees, latitude, epsilon = 1e-6);
        assert_abs_diff_eq!(place.longitude_degrees, longitude, epsilon = 1e-6);
    }
}

#[test]
fn the_task_distance_of_a_finished_aat_goes_through_the_best_fix_in_each_area() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    let planned = assert_some!(task_values(&core).distance_meters);
    // The glider crosses the start line beside its center.
    fly(&mut core, 1, &[(0.05, -0.001), (0.05, 0.001)]);
    accept(&mut core);
    fly(&mut core, 3, &[(0., 0.9), (-0.1, 1.1), (0.05, 1.05)]);
    // A better place still counts after the selection of the next point.
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 6, &[(-0.12, 1.12), (1.02, 1.1), (1., 0.85)]);
    assert_none!(task_values(&core).distance_meters);
    fly(&mut core, 9, &[(1.97, 1.)]);
    assert_none!(task(&mut core).target);
    let scored = [(0., 0.), (-0.12, 1.12), (1., 0.85), (2., 1.)];
    assert_scored(&core, &scored);

    // A place after the finish does not count.
    fly(&mut core, 10, &[(1., 0.83)]);
    core.apply(Tick, Timestamp::from_millis(10_001_000));
    assert_scored(&core, &scored);

    // The finish is the next point again, and then an area and the start of the next attempt.
    change(&mut core, TaskCommand::Select { id: 3 });
    assert_scored(&core, &scored);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_none!(task_values(&core).distance_meters);
    change(&mut core, TaskCommand::Select { id: 0 });
    assert_some_eq!(task_values(&core).distance_meters, planned);
}

#[test]
fn the_scored_distance_follows_an_edit_and_a_second_finish() {
    let (mut core, _) = finished_aat(None);
    assert_scored(&core, &[(0., 0.), (0., 1.), (1., 1.), (2., 1.)]);
    // The glider goes back to the second area and finishes again.
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 6, &[(1.1, 1.1), (1., 1.15)]);
    assert_none!(finish_time(&mut core));
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 8, &[(1.99, 1.)]);
    assert_scored(&core, &[(0., 0.), (0., 1.), (1., 1.15), (2., 1.)]);

    let mut points = points(&mut core, &[0, 1, 2, 3]);
    points[3].target = waypoint_at(2.01, 1.);
    let rules = task(&mut core).route.rules;
    change(&mut core, TaskCommand::Edit { points, rules });
    assert_scored(&core, &[(0., 0.), (0., 1.), (1., 1.15), (2.01, 1.)]);

    // An edit can change the distance without a new time.
    let finished = times(&mut core);
    let to_the_edge = assert_some!(task_values(&core).distance_meters);
    let Task {
        mut points, rules, ..
    } = task(&mut core).route;
    let mut to_the_center = json!(RuleSet::Aat.zones().finish);
    to_the_center["distanceToEdge"] = json!(false);
    points[3].zone = Some(assert_ok!(serde_json::from_value(to_the_center)));
    change(&mut core, TaskCommand::Edit { points, rules });
    assert_eq!(times(&mut core), finished);
    let distance = assert_some!(task_values(&core).distance_meters);
    assert_abs_diff_eq!(distance, to_the_edge + 5000., epsilon = 1e-6);
}

#[test]
fn the_places_in_the_areas_are_in_the_order_of_the_flight() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (0., 0.)]);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 0.9)]);
    accept(&mut core);
    fly(&mut core, 4, &[(0.9, 1.)]);
    // The best place in the first area is after the only place in the second one.
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 5, &[(-0.1, 1.1)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 6, &[(0., 0.03)]);
    assert_scored(&core, &[(0., 0.), (0., 0.9), (0.9, 1.), (0., 0.)]);

    // With another place in the second area, it counts.
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 7, &[(0.9, 1.)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 8, &[(0., 0.03)]);
    assert_scored(&core, &[(0., 0.), (-0.1, 1.1), (0.9, 1.), (0., 0.)]);
}

/// Returns where the glider leaves a cylinder on the equator in the east.
fn exit_to_the_east(longitude: f64, radius_kilometers: f64) -> (f64, f64) {
    let center = LatLon::from_degrees(0., longitude);
    let radius = Length::from_kilometers(radius_kilometers);
    let exit = center.destination(Angle::from_degrees(90.), radius);
    (0., exit.longitude().as_degrees())
}

#[test]
fn an_area_without_a_fix_counts_with_the_track() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.3)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0.97, 1.)]);
    assert_scored(&core, &[(0., 0.), exit_to_the_east(1., 20.), (1., 1.)]);
}

#[test]
fn a_skipped_area_counts_with_the_closest_or_the_best_place() {
    let task = [(0., 0.), (0., 1.), (1., 1.), (1., 0.)];
    for (track, scored) in [
        // The glider passes the first area in the south.
        ([(-0.3, 0.7), (-0.2, 1.), (-0.2, 1.4)], (-0.2, 1.)),
        // It flies through the area after the pilot skipped it.
        ([(0.1, 0.9), (0., 1.1), (0., 1.05)], (0., 1.1)),
        // Only the track between two fixes goes through the area.
        ([(0., 0.3), (0., 0.7), (0., 1.3)], exit_to_the_east(1., 20.)),
    ] {
        let mut core = zone_route(RuleSet::Aat, &task);
        fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
        accept(&mut core);
        change(&mut core, TaskCommand::Select { id: 2 });
        fly(&mut core, 3, &track);
        fly(&mut core, 6, &[(1., 1.1), (1., 0.03)]);
        assert_none!(times(&mut core)[1]);
        assert_scored(&core, &[(0., 0.), scored, (1., 1.1), (1., 0.)]);
    }
}

#[test]
fn a_skipped_area_near_the_start_line_counts_with_a_place_of_the_glider() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 0.02), (1., 0.), (2., 0.)]);
    let mut points = points(&mut core, &[0, 1, 2, 3]);
    points[1].zone = Some(RuleSet::GrandPrix.zones().turnpoint);
    let rules = task(&mut core).route.rules;
    change(&mut core, TaskCommand::Edit { points, rules });
    // The center of the line is nearer to the area, but the glider crosses the line 5.5 km beside it.
    fly(&mut core, 1, &[(0.05, -0.001), (0.05, 0.001)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 3, &[(1., 0.1), (1.97, 0.)]);
    assert_scored(&core, &[(0., 0.), (0.05, 0.001), (1., 0.1), (2., 0.)]);
}

#[test]
fn a_finished_aat_without_reached_areas_has_a_scored_distance() {
    // Without a start, the complete flight before the finish counts.
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0., 1.), (1., 1.), (1., 0.)]);
    fly(&mut core, 1, &[(0., 0.75), (0.8, 0.8), (1., 0.4)]);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 4, &[(1., 0.03)]);
    assert_eq!(reached_count(&mut core), 1);
    assert_scored(&core, &[(0., 0.), (0., 0.75), (0.8, 0.8), (1., 0.)]);
}

#[test]
fn the_scored_distance_begins_at_the_place_of_the_start() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    let mut points = points(&mut core, &[0, 1, 2]);
    points[0].zone = Some(RuleSet::Dmst.zones().start);
    let rules = task(&mut core).route.rules;
    change(&mut core, TaskCommand::Edit { points, rules });
    fly(&mut core, 1, &[(0., 0.), (0., 1.1)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 3, &[(0.97, 1.)]);
    assert_scored(&core, &[exit_to_the_east(0., 1.), (0., 1.1), (1., 1.)]);
}

#[test]
fn an_aat_without_a_start_has_a_scored_distance() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    // The place before the selection of the area does not count.
    fly(&mut core, 1, &[(-0.15, 1.), (0., 0.9), (0., 1.1)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    fly(&mut core, 4, &[(0.05, 1.05)]);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 5, &[(0.97, 1.)]);
    assert_none!(task_values(&core).timing);
    assert_scored(&core, &[(0., 0.), (0., 1.1), (1., 1.)]);
}

#[test]
fn an_area_selected_during_a_position_jump_counts_with_the_last_place_before_it() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    // The pilot selects the area while the third fix is held back. The next fixes confirm a jump out of the area.
    fly_each_second(&mut core, 1, &[(0., 1.1), (0., 1.1001), (3., 3.)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    fly_each_second(&mut core, 4, &[(0.5, 1.); 4]);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 1, &[(0.97, 1.)]);
    assert_scored(&core, &[(0., 0.), (0., 1.1001), (1., 1.)]);
}

#[test]
fn a_fix_after_a_position_jump_counts_in_an_area() {
    let mut core = zone_route(RuleSet::Aat, &[(0., 0.), (0.5, 0.5), (0., 1.), (1., 1.)]);
    fly_each_second(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
    accept(&mut core);
    // The glider reaches the first area. The jump then goes into the second one.
    fly(&mut core, 1, &[(0.5, 0.5)]);
    let track = [(0., 1.15), (0., 1.14), (0., 1.13), (0., 1.12)];
    fly_each_second(&mut core, 1001, &track);
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_some_eq!(times(&mut core)[2], 1_004_000);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 2, &[(0.97, 1.)]);
    // The first fix after the jump is before the selection that reached the area.
    assert_scored(&core, &[(0., 0.), (0.5, 0.5), (0., 1.15), (1., 1.)]);
}

#[test]
fn the_task_values_have_the_start_that_the_next_selection_accepts() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    assert_none!(last_start(&core));
    fix(&mut core, 0.006, 2000);
    assert_some_eq!(last_start(&core), 1749);
    change(&mut core, TaskCommand::IgnoreStart);
    assert_some_eq!(last_start(&core), 1749);
    // The app does not ask about this start while the glider is back in the start zone.
    fix(&mut core, 0.004, 2500);
    assert_some_eq!(last_start(&core), 1749);
    accept(&mut core);
    assert_some_eq!(last_start(&core), 1749);

    // The start of the earlier attempt stays until the glider starts again.
    change(&mut core, TaskCommand::Select { id: 0 });
    fix(&mut core, 0., 3000);
    assert_some_eq!(last_start(&core), 1749);
    fix(&mut core, 0.006, 4000);
    assert_some_eq!(last_start(&core), 3749);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_some_eq!(last_start(&core), 3749);
    assert_some_eq!(times(&mut core)[0], 3749);
}

/// Returns the time and the speed of the task, which needs both.
#[track_caller]
fn timing(core: &Core) -> TaskTiming {
    assert_some!(task_values(core).timing)
}

/// Expects this speed for a covered distance in meters since a time in Unix milliseconds.
#[track_caller]
fn assert_speed(core: &Core, covered_meters: f64, start: i64, now: i64) {
    let speed = assert_some!(timing(core).speed_meters_per_second);
    let expected = covered_meters / ((now - start) as f64 / 1000.);
    assert_abs_diff_eq!(speed, expected, epsilon = 1e-3);
}

#[test]
fn the_task_speed_counts_from_the_place_of_the_start() {
    let mut core = route();
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    assert_none!(task_values(&core).timing);
    accept(&mut core);
    let start = assert_some!(times(&mut core)[0]);
    let center = LatLon::from_degrees(0., 0.);
    let edge = center.destination(Angle::from_degrees(90.), Length::from_meters(500.));
    let edge = edge.longitude().as_degrees();
    assert_speed(&core, way(&[edge, 0.006]), start, 100_000);

    fix(&mut core, 0.012, 150_000);
    assert_speed(&core, way(&[edge, 0.012]), start, 150_000);
    assert_eq!(start, 87_430);
    assert_eq!(timing(&core).elapsed_seconds, 63);
    assert!(!timing(&core).stale);

    // The way to the next point and back does not count.
    fix(&mut core, 0.002, 200_000);
    assert_speed(&core, 0., start, 200_000);

    core.apply(Tick, Timestamp::from_millis(300_000));
    let stale = timing(&core);
    assert!(stale.stale);
    assert_eq!(stale.elapsed_seconds, 113);
}

#[test]
fn the_task_speed_counts_from_the_center_of_a_start_line_and_of_a_dmst_start() {
    let places = [(0., 0.), (0., 1.), (0., 2.)];
    for (rule_set, start_longitudes, latitude) in [
        // The glider crosses the line 5 km beside its center.
        (RuleSet::Racing, [-0.01, 0.01], 0.045),
        (RuleSet::Dmst, [0., 0.018], 0.),
    ] {
        let mut core = zone_route(rule_set, &places);
        for (longitude, millis) in start_longitudes.into_iter().zip([50_000, 100_000]) {
            position_fix(&mut core, latitude, longitude, millis);
        }
        accept(&mut core);
        position_fix(&mut core, latitude, 0.2, 600_000);
        let start = assert_some!(times(&mut core)[0]);
        let glider = LatLon::from_degrees(latitude, 0.2);
        let to_turnpoint = glider.distance(LatLon::from_degrees(0., 1.)).as_meters();
        assert_speed(&core, way(&[0., 1.]) - to_turnpoint, start, 600_000);
    }
}

#[test]
fn an_impossible_task_speed_is_empty_in_the_first_five_minutes() {
    let mut core = zone_route(RuleSet::Dmst, &[(0., 0.), (0., 1.), (0., 2.)]);
    // The glider flies at 100 m/s, which is above VNE, and leaves the cylinder of 1 km after 10 s.
    let place = |second: u64| 0.0009 * second as f64;
    for second in [0, 5, 10, 11] {
        fix(&mut core, place(second), 1000 * second);
    }
    accept(&mut core);
    let start = assert_some!(times(&mut core)[0]);
    assert_eq!(start, 9981);
    let early = timing(&core);
    assert_eq!(early.elapsed_seconds, 2);
    assert_none!(early.speed_meters_per_second);
    fix(&mut core, place(308), 308_000);
    assert_none!(timing(&core).speed_meters_per_second);
    fix(&mut core, place(309), 309_000);
    assert_speed(&core, way(&[0., place(309)]), start, 309_000);

    // A slower glider has a speed after some seconds.
    let mut core = zone_route(RuleSet::Dmst, &[(0., 0.), (0., 1.), (0., 2.)]);
    fix(&mut core, 0., 0);
    fix(&mut core, 0.0092, 30_000);
    accept(&mut core);
    let start = assert_some!(times(&mut core)[0]);
    assert_none!(timing(&core).speed_meters_per_second);
    fix(&mut core, 0.012, 50_000);
    assert_speed(&core, way(&[0., 0.012]), start, 50_000);
}

#[test]
fn the_task_speed_after_the_finish_is_the_task_distance_divided_by_the_duration() {
    let mut core = route();
    for (longitude, millis) in [(0., 50_000), (0.006, 100_000), (0.026, 200_000)] {
        fix(&mut core, longitude, millis);
    }
    accept(&mut core);
    fix(&mut core, 0.04, 300_000);
    let [start, _, finish] = times(&mut core)[..] else {
        panic!("the task should have three points");
    };
    let [start, finish] = [start, finish].map(|time| assert_some!(time));
    let distance = way(&[0., 0.02, 0.04]);
    assert_speed(&core, distance, start, finish);
    // The seconds are those between the times that the app shows, 87 and 267.
    assert_eq!((start, finish), (87_430, 267_917));
    assert_eq!(timing(&core).elapsed_seconds, 180);

    let finished = timing(&core);
    fix(&mut core, 0.045, 400_000);
    core.apply(Tick, Timestamp::from_millis(500_000));
    assert_eq!(timing(&core), finished);
    assert!(!finished.stale);

    // The finish is the next point again, for example for the guidance to the airfield.
    change(&mut core, TaskCommand::Select { id: 2 });
    assert_eq!(timing(&core), finished);
    // The pilot goes back to the turnpoint.
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_eq!(timing(&core).elapsed_seconds, 313);
}

#[test]
fn the_task_has_no_time_and_no_speed_without_a_start() {
    let mut core = route();
    fix(&mut core, 0.01, 50_000);
    change(&mut core, TaskCommand::Select { id: 1 });
    assert_none!(task_values(&core).timing);
    fix(&mut core, 0.02, 100_000);
    fix(&mut core, 0.04, 150_000);
    assert_some!(finish_time(&mut core));
    assert_none!(task_values(&core).timing);

    // The pilot wants to start again.
    let mut core = route();
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    accept(&mut core);
    assert_some!(task_values(&core).timing);
    change(&mut core, TaskCommand::Select { id: 0 });
    assert_none!(task_values(&core).timing);
}

/// Returns the length of the way through these places and the covered part of the way from the last one to the next area,
/// which is a cylinder of 20 km. The part goes to the place in this area that is nearest to the glider.
fn covered_distance(places: &[(f64, f64)], next_area: (f64, f64), glider: (f64, f64)) -> f64 {
    let [center, position] = [next_area, glider].map(|(lat, lon)| LatLon::from_degrees(lat, lon));
    let radius = Length::from_kilometers(20.);
    let nearest = center.destination(center.bearing(position), radius);
    let [latitude, longitude] = [nearest.latitude(), nearest.longitude()];
    let nearest = (latitude.as_degrees(), longitude.as_degrees());
    way_through(&[places, &[nearest]].concat()) - way_through(&[glider, nearest])
}

#[test]
fn the_task_speed_of_an_aat_counts_the_covered_distance() {
    let [start, area, next_area, finish] = [(0., 0.), (0., 1.), (1., 1.), (2., 1.)];
    let mut core = zone_route(RuleSet::Aat, &[start, area, next_area, finish]);
    // The glider crosses the start line beside its center.
    fly(&mut core, 1, &[(0.05, -0.001), (0.05, 0.001)]);
    accept(&mut core);
    let mut assert_covered = |select: Option<u32>, index: u64, glider, covered: f64| {
        if let Some(id) = select {
            change(&mut core, TaskCommand::Select { id });
        }
        fly(&mut core, index, &[glider]);
        assert_speed(&core, covered, 1_500_000, 1_000_000 * index as i64);
    };
    let glider = (0.1, 0.5);
    assert_covered(None, 3, glider, covered_distance(&[start], area, glider));
    // The way to a place in the area counts, also after the glider flew back toward the start.
    let best = (0., 1.1);
    let to_best = way_through(&[start, best]);
    assert_covered(None, 4, best, to_best);
    assert_covered(None, 5, (0., 0.4), to_best);

    let glider = (0.4, 1.1);
    let toward_next = covered_distance(&[start, best], next_area, glider);
    assert_covered(Some(2), 6, glider, toward_next);
    assert_covered(None, 7, (-0.3, 1.), to_best);
    // The glider reaches the next area.
    let second = (1.1, 0.9);
    let to_second = way_through(&[start, best, second]);
    assert_covered(None, 9, second, to_second);

    // The way goes to the center of the finish, although the task distance ends at the edge.
    let glider = (1.9, 1.);
    let to_finish = to_second + way_through(&[second, finish]) - way_through(&[glider, finish]);
    assert_covered(Some(3), 10, glider, to_finish);
}

#[test]
fn an_area_that_the_pilot_skips_counts_at_once_in_the_task_speed() {
    let [start, skipped, area] = [(0., 0.), (0., 1.), (1., 1.)];
    // The glider passes the first area in the south.
    let track = [(-0.3, 0.7), (-0.2, 1.), (0., 1.5), (0.4, 1.3)];
    let glider = track[3];
    let covered = covered_distance(&[start, track[1]], area, glider);
    // The time of the selection does not matter.
    for tap in 0..=track.len() {
        let mut core = zone_route(RuleSet::Aat, &[start, skipped, area, (1., 0.)]);
        fly(&mut core, 1, &[(0., -0.001), (0., 0.001)]);
        accept(&mut core);
        fly(&mut core, 3, &track[..tap]);
        change(&mut core, TaskCommand::Select { id: 2 });
        fly(&mut core, 3 + tap as u64, &track[tap..]);
        assert_speed(&core, covered, 1_500_000, 6_000_000);
    }
}

#[test]
fn an_area_that_the_pilot_selects_after_the_finish_is_not_skipped() {
    let [start, area, next_area, finish] = [(0., 0.), (0., 1.), (1., 1.), (0., 2.)];
    let mut core = zone_route(RuleSet::Aat, &[start, area, next_area, finish]);
    let best = (0., 1.1);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), best]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 3 });
    fly(&mut core, 4, &[(0., 1.98)]);
    assert_some!(finish_time(&mut core));

    change(&mut core, TaskCommand::Select { id: 2 });
    let glider = (0.4, 1.5);
    fly(&mut core, 5, &[glider]);
    let covered = covered_distance(&[start, best], next_area, glider);
    assert_speed(&core, covered, 1_500_000, 5_000_000);
}

#[test]
fn the_covered_distance_of_an_aat_begins_at_the_place_of_the_start() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    let mut points = points(&mut core, &[0, 1, 2]);
    points[0].zone = Some(RuleSet::Dmst.zones().start);
    let rules = task(&mut core).route.rules;
    change(&mut core, TaskCommand::Edit { points, rules });
    let glider = (0., 0.3);
    fly(&mut core, 1, &[(0., 0.), glider]);
    accept(&mut core);
    let start = assert_some!(times(&mut core)[0]);
    let covered = way_through(&[exit_to_the_east(0., 1.), glider]);
    assert_speed(&core, covered, start, 2_000_000);
}

#[test]
fn the_speed_of_a_finished_aat_counts_at_least_the_minimum_time() {
    let mut core = zone_route(RuleSet::Aat, &RIGHT_ANGLE);
    fly(&mut core, 1, &[(0., -0.001), (0., 0.001), (0., 1.1)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    fly(&mut core, 4, &[(0.95, 1.), (0.96, 1.)]);
    let finish = assert_some!(finish_time(&mut core));
    let duration = (finish - 1_500_000) as f64 / 1000.;
    let distance = way_through(&[(0., 0.), (0., 1.1), (1., 1.)]) - 5000.;
    // The glider needs almost 50 minutes.
    for (minimum_minutes, seconds) in [(180, 10_800.), (50, 3000.), (49, duration)] {
        let rules = json!({"ruleSet": "aat", "minimumMinutes": minimum_minutes});
        set_rules(&mut core, assert_ok!(serde_json::from_value(rules)));
        let timing = timing(&core);
        assert_eq!(timing.elapsed_seconds, 2978);
        let speed = assert_some!(timing.speed_meters_per_second);
        assert_abs_diff_eq!(speed, distance / seconds, epsilon = 1e-3);
        assert_none!(timing.last_hour_speed_meters_per_second);
    }
}

/// Flies to a longitude with this altitude above the ellipsoid, or without a new one. Returns the sample that the
/// core records.
fn fix_with_altitude(
    core: &mut Core,
    longitude: f64,
    altitude_meters: Option<f64>,
    millis: u64,
) -> Sample {
    let altitude = altitude_meters.map(Length::from_meters);
    let fix = updraft_core::Fix {
        position: LatLon::from_degrees(0., longitude),
        altitude_ellipsoid: altitude.map(EllipsoidAltitude::new),
        track: None,
        ground_speed: None,
        fix_time: Some(UtcInstant::from_unix_milliseconds(millis as i64)),
    };
    let gps = updraft_core::InternalGps::new(fix);
    let effects = core.apply(gps, Timestamp::from_millis(millis)).effects;
    let mut samples = effects.into_iter().filter_map(|effect| match effect {
        Effect::StartRecording(sample) | Effect::RecordSample(sample) => Some(sample),
        _ => None,
    });
    assert_some!(samples.next())
}

/// Changes only the rules of the task.
fn set_rules(core: &mut Core, rules: TaskRules) {
    let points = task(core).route.points;
    change(core, TaskCommand::Edit { points, rules });
}

/// Returns a core after a restart with this task and with the samples of a flight.
fn restarted(route: Task, samples: Vec<Sample>) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let utc = assert_some!(samples.last()).utc;
    let samples = samples.into_iter().map(|sample| StoredSample {
        sample,
        terrain_elevation_meters: None,
    });
    let recording = RestoreRecording {
        samples: samples.collect(),
        stored_utc: Some(utc),
        utc,
        removed_engine_runs: Default::default(),
    };
    core.apply(recording, Timestamp::default());
    restore(&mut core, route);
    core
}

/// Returns the MSL altitude at `utc` in meters, on the straight line between two samples.
fn altitude_between(before: &Sample, after: &Sample, utc: i64) -> f64 {
    let [from, to] = [before, after].map(|sample| sample.utc.unix_milliseconds() as f64);
    let fraction = (utc as f64 - from) / (to - from);
    let [from, to] = [before, after].map(|sample| {
        let altitude = assert_some!(sample.altitude_msl);
        altitude.into_inner().as_meters()
    });
    from + fraction * (to - from)
}

#[test]
fn the_task_values_tell_how_much_the_glider_was_too_low_at_the_finish() {
    let mut core = route();
    set_rules(&mut core, rules_with_finish_height(1000.));
    let mut samples = vec![
        fix_with_altitude(&mut core, 0., Some(900.), 50_000),
        fix_with_altitude(&mut core, 0.006, Some(900.), 100_000),
    ];
    change(&mut core, TaskCommand::Select { id: 2 });
    samples.push(fix_with_altitude(&mut core, 0.03, Some(800.), 150_000));
    assert_none!(task_values(&core).below_minimum_finish_height_meters);
    samples.push(fix_with_altitude(&mut core, 0.04, Some(700.), 200_000));

    let finish = assert_some!(finish_time(&mut core));
    let altitude = altitude_between(&samples[2], &samples[3], finish);
    let too_low = assert_some!(task_values(&core).below_minimum_finish_height_meters);
    assert_abs_diff_eq!(too_low, 1000. - altitude, epsilon = 1e-9);

    // The value stays after the finish and after a restart.
    samples.push(fix_with_altitude(&mut core, 0.05, Some(300.), 250_000));
    let restarted = restarted(task(&mut core).route, samples);
    for core in [&core, &restarted] {
        let values = task_values(core);
        assert_some_eq!(values.below_minimum_finish_height_meters, too_low);
    }

    // The pilot corrects the value after the finish.
    set_rules(&mut core, rules_with_finish_height(altitude - 1.));
    assert_none!(task_values(&core).below_minimum_finish_height_meters);
}

#[test]
fn a_finish_without_a_fresh_altitude_is_not_too_low() {
    let mut core = route();
    set_rules(&mut core, rules_with_finish_height(1000.));
    fix_with_altitude(&mut core, 0., Some(900.), 50_000);
    change(&mut core, TaskCommand::Select { id: 2 });
    fix_with_altitude(&mut core, 0.03, Some(800.), 100_000);
    let sample = fix_with_altitude(&mut core, 0.04, None, 150_000);
    assert_none!(sample.altitude_msl);
    assert_some!(finish_time(&mut core));
    assert_none!(task_values(&core).below_minimum_finish_height_meters);
}

#[test]
fn the_task_values_tell_how_much_the_glider_was_too_high_at_the_start() {
    let mut core = route();
    set_rules(&mut core, rules_with_start_limits(Some(1000.), None));
    let mut samples = vec![fix_with_altitude(&mut core, 0., Some(1100.), 50_000)];
    assert_none!(task_values(&core).above_maximum_start_height_meters);
    samples.push(fix_with_altitude(&mut core, 0.006, Some(1200.), 100_000));

    // The value belongs to the last start, so it is there before the pilot accepts it.
    let start = assert_some!(last_start(&core));
    let altitude = altitude_between(&samples[0], &samples[1], start);
    let too_high = assert_some!(task_values(&core).above_maximum_start_height_meters);
    assert_abs_diff_eq!(too_high, altitude - 1000., epsilon = 1e-9);

    // The value stays on the task and after a restart.
    accept(&mut core);
    samples.push(fix_with_altitude(&mut core, 0.01, Some(300.), 150_000));
    let restarted = restarted(task(&mut core).route, samples);
    for core in [&core, &restarted] {
        let values = task_values(core);
        assert_some_eq!(values.above_maximum_start_height_meters, too_high);
    }

    // The pilot corrects the limit after the start.
    set_rules(
        &mut core,
        rules_with_start_limits(Some(altitude + 1.), None),
    );
    assert_none!(task_values(&core).above_maximum_start_height_meters);
}

/// Returns the place of the glider at a time in seconds. The ground speed is about 44.5 m/s. The glider crosses the
/// start line at 0.5 s and turns to the north at 4 s.
fn place_at_start(seconds: f64) -> (f64, f64) {
    let north = (seconds - 4.).max(0.);
    let east = seconds - 0.5 - north;
    (north * 0.0004, east * 0.0004)
}

/// Returns a core after a flight with one fix at each of these seconds of [`place_at_start()`]. The task has this
/// maximum ground speed at the start in meters per second.
fn fly_start(seconds: std::ops::RangeInclusive<i32>, maximum_speed: f64) -> Core {
    let mut core = zone_route(RuleSet::Racing, &RIGHT_ANGLE);
    let rules = rules_with_start_limits(None, Some(maximum_speed));
    set_rules(&mut core, rules);
    let first = (1000 + seconds.start()) as u64;
    let track: Vec<_> = seconds.map(|it| place_at_start(it.into())).collect();
    fly_each_second(&mut core, first, &track);
    assert_some_eq!(last_start(&core), 1_000_500);
    core
}

#[test]
fn the_speed_at_the_start_is_the_average_along_the_track_in_the_16_seconds_around_it() {
    let too_fast = |core: &Core| task_values(core).above_maximum_start_speed_meters_per_second;
    let speed = way_through(&[-7.5, 4., 8.5].map(place_at_start)) / 16.;
    let above_limit = assert_some!(too_fast(&fly_start(-8..=9, 40.)));
    assert_abs_diff_eq!(above_limit, speed - 40., epsilon = 1e-6);
    // Later fixes do not change the value.
    assert_some_eq!(too_fast(&fly_start(-8..=20, 40.)), above_limit);
    assert_none!(too_fast(&fly_start(-8..=9, speed + 0.01)));

    // The fixes must cover the complete 16 seconds.
    assert_none!(too_fast(&fly_start(-8..=8, 40.)));
    assert_none!(too_fast(&fly_start(-7..=9, 40.)));
}

#[test]
fn the_speed_at_the_start_is_that_of_the_last_start() {
    let mut core = fly_start(-8..=9, 10.);
    let first = task_values(&core).above_maximum_start_speed_meters_per_second;
    assert_some!(first);
    // The glider flies back over the line and starts again with half of the speed.
    let back = (0..14).map(|step| (0.002, 0.0011 - 0.0004 * f64::from(step)));
    let again = (0..31).map(|step| (0.002, -0.0041 + 0.0002 * f64::from(step)));
    fly_each_second(&mut core, 1010, &back.chain(again).collect::<Vec<_>>());
    let speed = way_through(&[(0.002, 0.), (0.002, 0.0002)]);
    let above_limit = task_values(&core).above_maximum_start_speed_meters_per_second;
    assert_abs_diff_eq!(assert_some!(above_limit), speed - 10., epsilon = 1e-6);

    // The pilot corrects the limit after the start.
    set_rules(&mut core, rules_with_start_limits(None, Some(30.)));
    assert_none!(task_values(&core).above_maximum_start_speed_meters_per_second);
}

#[test]
fn a_position_jump_near_the_start_gives_no_speed() {
    let mut core = fly_start(-8..=4, 40.);
    let after_jump = (5..=12).map(|second| {
        let (latitude, longitude) = place_at_start(second.into());
        (latitude + 1., longitude)
    });
    fly_each_second(&mut core, 1005, &after_jump.collect::<Vec<_>>());
    assert_some_eq!(last_start(&core), 1_000_500);
    assert_none!(task_values(&core).above_maximum_start_speed_meters_per_second);
}

#[test]
fn the_task_values_arrive_before_the_finish() {
    // The message for the finish shows the speed.
    let mut core = route();
    fix(&mut core, 0., 50_000);
    fix(&mut core, 0.006, 100_000);
    change(&mut core, TaskCommand::Select { id: 2 });
    let update = fix_with_utc(&mut core, 0., 0.04, Some(200_000), 200_000);
    let topics = update
        .effects
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::Emit(Topic::Task(_)) => Some("task"),
            Effect::Emit(Topic::TaskValues(_)) => Some("task values"),
            _ => None,
        });
    assert_eq!(topics.collect::<Vec<_>>(), ["task values", "task"]);
}

/// Flies through the given latitudes and longitudes with one fix every 10 minutes. The place 60 minutes ago
/// is thus that of the sixth fix before the last one.
fn fly_each_ten_minutes(core: &mut Core, index: u64, track: &[(f64, f64)]) {
    for (index, &(latitude, longitude)) in (index..).zip(track) {
        position_fix(core, latitude, longitude, 600_000 * index);
    }
}

/// Returns the length of the way through these latitudes and longitudes in meters.
fn way_through(places: &[(f64, f64)]) -> f64 {
    let places = places
        .iter()
        .map(|&(lat, lon)| LatLon::from_degrees(lat, lon));
    let places: Vec<_> = places.collect();
    let legs = places.windows(2).map(|leg| leg[0].distance(leg[1]));
    legs.map(|leg| leg.as_meters()).sum()
}

/// Expects that the way to the finish became shorter by this number of meters in the last 60 minutes.
#[track_caller]
fn assert_last_hour(core: &Core, meters: f64) {
    let speed = assert_some!(timing(core).last_hour_speed_meters_per_second);
    assert_abs_diff_eq!(speed, meters / 3600., epsilon = 1e-3);
}

#[test]
fn the_speed_of_the_last_hour_counts_the_covered_distance() {
    let mut core = route_through(&RIGHT_ANGLE);
    fly_each_ten_minutes(&mut core, 0, &[(0., 0.), (0., 0.2)]);
    accept(&mut core);
    let track = [(0., 0.4), (0., 0.6), (0., 0.8), (0., 1.), (0.2, 1.)];
    fly_each_ten_minutes(&mut core, 2, &track);
    let start = assert_some!(times(&mut core)[0]);
    let hour_after_start = u64::try_from(start).unwrap() + 3_600_000;
    position_fix(&mut core, 0.21, 1., hour_after_start - 1);
    assert_none!(timing(&core).last_hour_speed_meters_per_second);
    position_fix(&mut core, 0.21, 1., hour_after_start);
    let center = LatLon::from_degrees(0., 0.);
    let edge = center.destination(Angle::from_degrees(90.), Length::from_meters(500.));
    let edge = (0., edge.longitude().as_degrees());
    assert_last_hour(&core, way_through(&[edge, (0., 1.), (0.21, 1.)]));

    fly_each_ten_minutes(&mut core, 7, &[(0.4, 1.)]);
    assert_last_hour(&core, way_through(&[(0., 0.2), (0., 1.), (0.4, 1.)]));
    // The glider was between two fixes 60 minutes ago.
    position_fix(&mut core, 0.5, 1., 4_500_000);
    assert_last_hour(&core, way_through(&[(0., 0.3), (0., 1.), (0.5, 1.)]));

    let before = timing(&core).last_hour_speed_meters_per_second;
    core.apply(Tick, Timestamp::from_millis(4_600_000));
    assert!(timing(&core).stale);
    assert_eq!(timing(&core).last_hour_speed_meters_per_second, before);

    // The glider reached the turnpoint more than 60 minutes ago.
    fly_each_ten_minutes(
        &mut core,
        8,
        &[(0.5, 1.), (0.6, 1.), (0.7, 1.), (0.8, 1.), (0.9, 1.)],
    );
    assert_last_hour(&core, way_through(&[(0.2, 1.), (0.9, 1.)]));

    fly_each_ten_minutes(&mut core, 13, &[(1., 1.)]);
    assert_some!(finish_time(&mut core));
    assert_none!(timing(&core).last_hour_speed_meters_per_second);
}

const AAT: [(f64, f64); 4] = [(0., 0.), (0., 1.), (1., 1.), (2., 1.)];
/// A flight through both areas of [`AAT`]. The glider reaches the first area at the fifth place, and the second one at
/// the last place.
const AAT_FLIGHT: [(f64, f64); 9] = [
    (0., -0.001),
    (0., 0.001),
    (0., 0.3),
    (0., 0.6),
    (0., 0.9),
    (0., 1.1),
    (0.2, 1.1),
    (0.5, 1.1),
    (0.9, 1.),
];

/// Edits [`AAT`] in a way that does not change the covered distance before the last area.
fn move_finish(core: &mut Core) {
    let Task {
        mut points, rules, ..
    } = task(core).route;
    points[3].target = waypoint_at(3., 1.);
    change(core, TaskCommand::Edit { points, rules });
}

#[test]
fn the_speed_of_the_last_hour_of_an_aat_counts_the_covered_distance() {
    let [start, _, next_area, _] = AAT;
    let mut core = zone_route(RuleSet::Aat, &AAT);
    fly_each_ten_minutes(&mut core, 0, &AAT_FLIGHT[..2]);
    accept(&mut core);
    fly_each_ten_minutes(&mut core, 2, &AAT_FLIGHT[2..7]);
    assert_none!(timing(&core).last_hour_speed_meters_per_second);
    change(&mut core, TaskCommand::Select { id: 2 });
    let (best, glider) = (AAT_FLIGHT[5], AAT_FLIGHT[7]);
    fly_each_ten_minutes(&mut core, 7, &[glider]);
    let between_areas = covered_distance(&[start, best], next_area, glider);
    let growth = between_areas - way_through(&[start, AAT_FLIGHT[1]]);
    assert_last_hour(&core, growth);
    // Between two fixes, the earlier one counts, also after an edit that begins the calculation again.
    position_fix(&mut core, glider.0, glider.1, 4_500_000);
    assert_last_hour(&core, growth);
    move_finish(&mut core);
    assert_last_hour(&core, growth);

    // The glider flies back, and only the way to the place in the first area is left.
    fly_each_ten_minutes(&mut core, 8, &[(0., 1.3); 6]);
    assert_last_hour(&core, way_through(&[start, best]) - between_areas);
}

#[test]
fn a_late_selection_does_not_change_the_speed_of_the_last_hour_of_an_aat() {
    // The glider was before the first area 60 minutes ago.
    let covered = way_through(&[AAT[0], AAT_FLIGHT[5], AAT_FLIGHT[8]]);
    let covered = covered - way_through(&[AAT[0], AAT_FLIGHT[2]]);
    for tap in 5..=AAT_FLIGHT.len() {
        let mut core = zone_route(RuleSet::Aat, &AAT);
        fly_each_ten_minutes(&mut core, 0, &AAT_FLIGHT[..2]);
        accept(&mut core);
        fly_each_ten_minutes(&mut core, 2, &AAT_FLIGHT[2..tap]);
        change(&mut core, TaskCommand::Select { id: 2 });
        fly_each_ten_minutes(&mut core, tap as u64, &AAT_FLIGHT[tap..]);
        assert_last_hour(&core, covered);

        move_finish(&mut core);
        assert_last_hour(&core, covered);
    }
}

#[test]
fn the_speed_of_the_last_hour_measures_to_the_edge_of_the_finish() {
    let mut core = zone_route(RuleSet::Racing, &[(0., 0.), (0., 1.)]);
    fly_each_ten_minutes(&mut core, 0, &[(0., -0.1), (0., 0.1)]);
    accept(&mut core);
    let longitudes = [0.2, 0.3, 0.4, 0.5, 0.6, 0.7];
    fly_each_ten_minutes(&mut core, 2, &longitudes.map(|longitude| (0., longitude)));
    assert_last_hour(&core, way_through(&[(0., 0.1), (0., 0.7)]));
}

/// Expects that `closest` replaces the turnpoints of the task in the last hour of the `flight`. The pilot skips all
/// turnpoints. The speed must not depend on the time of this selection.
#[track_caller]
fn assert_closest(task: &[(f64, f64)], flight: &[(f64, f64); 8], closest: &[(f64, f64)]) {
    let finish = task[task.len() - 1];
    let way = [&[flight[1]], closest, &[finish]].concat();
    let covered = way_through(&way) - way_through(&[flight[7], finish]);
    for tap in 2..=8 {
        let mut core = route_through(task);
        fly_each_ten_minutes(&mut core, 0, &flight[..2]);
        accept(&mut core);
        fly_each_ten_minutes(&mut core, 2, &flight[2..tap]);
        let id = task.len() as u32 - 1;
        change(&mut core, TaskCommand::Select { id });
        fly_each_ten_minutes(&mut core, tap as u64, &flight[tap..]);
        assert_last_hour(&core, covered);

        // An edit derives the progress again. A point behind the finish does not count.
        add(&mut core, waypoint_at(1., 0.));
        assert_last_hour(&core, covered);
    }
}

#[test]
fn a_skipped_point_counts_with_the_closest_place_in_the_last_hour() {
    let task = [(0., 0.), (0., 1.), (0.4, 0.)];
    let [a, b, c, d] = [(0., 0.), (0., 0.2), (0., 0.4), (0., 0.6)];
    let turns_back = [
        a,
        b,
        c,
        d,
        (0.1, 0.45),
        (0.2, 0.3),
        (0.3, 0.15),
        (0.35, 0.075),
    ];
    assert_closest(&task, &turns_back, &[d]);
    let misses = [a, b, c, d, (0., 0.8), (0.01, 1.), (0.1, 0.8), (0.2, 0.6)];
    assert_closest(&task, &misses, &[(0.01, 1.)]);
}

#[test]
fn several_skipped_points_count_in_their_order_in_the_last_hour() {
    let task = [(0., 0.), (0., 0.6), (0., 1.2), (0., 0.)];
    // The glider comes closer to the first turnpoint on the way back from the second one.
    let [first, second] = [(0.015, 0.6), (0.006, 1.2)];
    let back = [(0., 0.9), (0.01, 0.6), (0., 0.4)];
    let flight = [
        (0., 0.),
        (0., 0.3),
        first,
        (0., 0.9),
        second,
        back[0],
        back[1],
        back[2],
    ];
    assert_closest(&task, &flight, &[first, second]);

    // The glider is closest to the second turnpoint before it comes to the first one.
    let task = [(0., 0.), (0., 0.6), (0.1, -0.05), (0.6, 0.3)];
    let back = [(0., 0.45), (0.1, 0.4), (0.2, 0.35), (0.3, 0.3), (0.4, 0.3)];
    let flight = [
        (0., 0.),
        (0., 0.3),
        first,
        back[0],
        back[1],
        back[2],
        back[3],
        back[4],
    ];
    assert_closest(&task, &flight, &[first, back[3]]);
}

#[test]
fn a_skipped_point_counts_before_a_reached_one_in_the_last_hour() {
    let [start, missed, turnpoint] = [(0., 0.), (0.1, 0.6), (0., 1.2)];
    let mut core = route_through(&[start, (0., 0.6), turnpoint, start]);
    fly_each_ten_minutes(&mut core, 0, &[start, (0., 0.2), missed]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    let track = [(0., 0.9), turnpoint, (0., 0.9), (0., 0.7), (0., 0.4)];
    fly_each_ten_minutes(&mut core, 3, &track);
    assert_some_eq!(task(&mut core).target, 3);
    let way = way_through(&[(0., 0.2), missed, turnpoint, start]);
    assert_last_hour(&core, way - way_through(&[(0., 0.4), start]));
}

#[test]
fn a_skipped_point_counts_only_after_the_last_start_in_the_last_hour() {
    let finish = (0., 1.);
    let mut core = route_through(&[(0., 0.), (0.3, 0.1), finish]);
    fly_each_ten_minutes(&mut core, 0, &[(0., 0.), (0., 0.1)]);
    accept(&mut core);
    change(&mut core, TaskCommand::Select { id: 2 });
    // The glider is closest to the turnpoint before it starts again.
    fly_each_ten_minutes(&mut core, 2, &[(0.2, 0.1), (0., 0.), (0., 0.1)]);
    let track = [
        (0.1, 0.1),
        (0.2, 0.2),
        (0.1, 0.4),
        (0., 0.5),
        (0., 0.6),
        (0., 0.7),
    ];
    fly_each_ten_minutes(&mut core, 5, &track);
    let way = way_through(&[(0., 0.1), (0.2, 0.2), finish]);
    let covered = way - way_through(&[(0., 0.7), finish]);
    assert_last_hour(&core, covered);
    for id in [1, 2] {
        change(&mut core, TaskCommand::Select { id });
    }
    assert_last_hour(&core, covered);
}

#[test]
fn a_reached_point_before_a_late_start_counts_as_skipped_in_the_last_hour() {
    let finish = (0., 1.);
    let mut core = route_through(&[(0., 0.3), (0., 0.1), finish]);
    fly_each_ten_minutes(&mut core, 0, &[(0., 0.)]);
    change(&mut core, TaskCommand::Select { id: 1 });
    fly_each_ten_minutes(&mut core, 1, &[(0., 0.1), (0., 0.3)]);
    assert_some_eq!(task(&mut core).target, 2);
    // The first start removes the turnpoint from the reached points.
    let track = [
        (0., 0.2),
        (0., 0.15),
        (0.1, 0.3),
        (0.1, 0.4),
        (0., 0.5),
        (0., 0.6),
        (0., 0.7),
    ];
    fly_each_ten_minutes(&mut core, 3, &track);
    assert_eq!(reached_count(&mut core), 1);
    let way = way_through(&[(0., 0.2), (0., 0.15), finish]);
    assert_last_hour(&core, way - way_through(&[(0., 0.7), finish]));
}

#[test]
fn a_corrected_selection_does_not_change_the_speed_of_the_last_hour() {
    let places = [(0., 0.), (0., 0.6), (0., 1.2), (0., 0.)];
    // The glider misses the first turnpoint, and comes closer to it on the way back.
    let outbound = [(0., 0.), (0., 0.2), (0., 0.4), (0.05, 0.6), (0., 0.9)];
    let back = [(0., 1.2), (0., 0.9), (0.02, 0.6), (0., 0.5), (0., 0.4)];
    let speeds = |taps: &[u32]| {
        let mut core = route_through(&places);
        fly_each_ten_minutes(&mut core, 0, &outbound);
        accept(&mut core);
        change(&mut core, TaskCommand::Select { id: 2 });
        fly_each_ten_minutes(&mut core, 5, &back[..3]);
        for &id in taps {
            change(&mut core, TaskCommand::Select { id });
        }
        let track = back[3..].iter().chain([&(0., 0.3); 6]);
        let speeds = (8..).zip(track).map(|(index, place)| {
            fly_each_ten_minutes(&mut core, index, &[*place]);
            assert_some!(timing(&core).last_hour_speed_meters_per_second)
        });
        speeds.collect::<Vec<_>>()
    };
    let expected = speeds(&[]);
    assert_eq!(expected.len(), 8);
    assert_eq!(speeds(&[2, 3]), expected);
    assert_eq!(speeds(&[2, 1, 2, 3]), expected);
}

#[test]
fn a_way_back_to_an_earlier_point_gives_a_negative_speed_of_the_last_hour() {
    let mut core = route_through(&RIGHT_ANGLE);
    let track = [(0., 0.), (0., 0.2), (0., 0.4), (0., 0.7), (0., 0.8)];
    fly_each_ten_minutes(&mut core, 0, &track);
    accept(&mut core);
    let track = [(0., 1.), (0.2, 1.), (0.4, 1.), (0.6, 1.)];
    fly_each_ten_minutes(&mut core, 5, &track);
    assert_eq!(reached_count(&mut core), 2);
    // The pilot wants to reach the turnpoint again, which is farther away than 60 minutes ago.
    change(&mut core, TaskCommand::Select { id: 1 });
    fly_each_ten_minutes(&mut core, 9, &[(0.6, 1.)]);
    let [before, now] = [(0., 0.7), (0.6, 1.)].map(|place| way_through(&[place, (0., 1.)]));
    assert_last_hour(&core, before - now);
}

#[test]
fn a_new_position_changes_the_task_values_but_not_the_task() {
    let emitted = |update: Update<()>| {
        let topics = update
            .effects
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::Emit(topic @ (Topic::Task(_) | Topic::TaskValues(_))) => Some(topic),
                _ => None,
            });
        topics.collect::<Vec<_>>()
    };
    let mut core = route();
    fix(&mut core, 0., 1000);
    let update = fix_with_utc(&mut core, 0., 0.001, Some(2000), 2000);
    assert_eq!(emitted(update), [Topic::TaskValues(task_values(&core))]);
    let tick = core.apply(Tick, Timestamp::from_millis(2100));
    assert_eq!(emitted(tick), []);
}

#[test]
fn a_new_next_point_keeps_a_goto() {
    let mut core = route();
    let goto = SetNavigationTarget(Some(waypoint("Elsewhere")));
    assert_ok!(core.apply(goto, Timestamp::default()).response);
    change(&mut core, TaskCommand::MakeNext { id: 1 });
    assert_some_eq!(task(&mut core).target, 1);
    assert_some_eq!(navigation_target(&mut core), waypoint("Elsewhere"));
}

#[test]
fn a_new_next_point_starts_task_navigation_without_another_target() {
    let mut core = route();
    for (index, longitude) in [0., 0.006, 0.02, 0.04].into_iter().enumerate() {
        fix(&mut core, longitude, 50_000 * (index as u64 + 1));
    }
    accept(&mut core);
    let reached = times(&mut core);
    assert_none!(navigation_target(&mut core));
    // The pilot returns to the finish for the guidance to the airfield.
    change(&mut core, TaskCommand::MakeNext { id: 2 });
    assert_some_eq!(task(&mut core).target, 2);
    assert_eq!(times(&mut core), reached);
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
}

#[test]
fn a_new_next_point_accepts_the_last_start_and_is_remembered() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    change(&mut core, TaskCommand::IgnoreStart);
    change(&mut core, TaskCommand::MakeNext { id: 1 });
    let expected = task(&mut core);
    assert_eq!(times(&mut core), [Some(1749), None, None]);
    assert_some_eq!(expected.target, 1);
    // A restart derives the next point from the stored actions.
    restore(&mut core, expected.route.clone());
    assert_eq!(task(&mut core), expected);
}

#[test]
fn a_late_step_from_the_start_gives_the_same_result_as_an_early_one() {
    let late = |command| {
        let mut core = route();
        fix(&mut core, 0., 50_000);
        fix(&mut core, 0.006, 100_000);
        fix(&mut core, 0.026, 150_000);
        change(&mut core, command);
        core
    };
    let mut accepted = late(TaskCommand::AcceptStart);
    let mut core = late(TaskCommand::MakeNext { id: 1 });
    assert_eq!(task(&mut core), task(&mut accepted));
    assert_some_eq!(task(&mut core).target, 2);
    assert_eq!(reached_count(&mut core), 2);

    // The pilot can still skip the first turnpoint, or go back to it.
    let mut core = late(TaskCommand::MakeNext { id: 2 });
    assert_some_eq!(task(&mut core).target, 2);
    change(&mut core, TaskCommand::MakeNext { id: 1 });
    assert_some_eq!(task(&mut core).target, 1);
}
