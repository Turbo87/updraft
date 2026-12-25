use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
use updraft_core::{
    ChangeTask, Core, Effect, GetNavigationTarget, GetRecentTargets, GetTask, NavigationTarget,
    PublishedTask, RestoreTask, SetNavigationTarget, SettingsSnapshot, StartNewFlight, Task,
    TaskCommand, TaskPoint, TaskProgress, TaskTime, Tick, Timestamp, Topic, TrafficTargetId,
    TrafficTargetIdType, Update, UtcInstant, UtcTick,
};

fn waypoint(name: &str) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.into(),
        latitude_degrees: 50.,
        longitude_degrees: 6.,
        elevation_meters: 100.,
    }
}

#[test]
fn a_task_can_be_edited_selected_and_pinned_independently_of_goto() {
    let mut core = Core::new(SettingsSnapshot::default());
    let at = Timestamp::default();
    assert_ok!(
        core.apply(
            ChangeTask(TaskCommand::Add {
                target: waypoint("Start")
            }),
            at
        )
        .response
    );
    assert_err!(
        core.apply(ChangeTask(TaskCommand::Select { id: 0 }), at)
            .response
    );
    assert_ok!(
        core.apply(
            ChangeTask(TaskCommand::Add {
                target: waypoint("Finish")
            }),
            at
        )
        .response
    );
    assert_ok!(
        core.apply(ChangeTask(TaskCommand::Select { id: 1 }), at)
            .response
    );
    let task = core.apply(GetTask, at).response;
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
    assert_eq!(core.apply(GetTask, at).response, task);
    assert_ok!(core.apply(ChangeTask(TaskCommand::Stop), at).response);
    assert_eq!(core.apply(GetTask, at).response, PublishedTask::default());
}

/// Adds waypoints at the given latitudes and longitudes as a task.
fn route_through(points: &[(f64, f64)]) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    for &(latitude_degrees, longitude_degrees) in points {
        let target = NavigationTarget::Waypoint {
            name: "Point".into(),
            latitude_degrees,
            longitude_degrees,
            elevation_meters: 0.,
        };
        let add = ChangeTask(TaskCommand::Add { target });
        assert_ok!(core.apply(add, Timestamp::default()).response);
    }
    core
}

/// A start, a turnpoint, and a finish 2.2 km apart along the equator.
fn route() -> Core {
    route_through(&[(0., 0.), (0., 0.02), (0., 0.04)])
}

fn task(core: &mut Core) -> PublishedTask {
    core.apply(GetTask, Timestamp::default()).response
}

fn change(core: &mut Core, command: TaskCommand) {
    let at = Timestamp::default();
    assert_ok!(core.apply(ChangeTask(command), at).response);
}

fn navigation_target(core: &mut Core) -> Option<NavigationTarget> {
    let at = Timestamp::default();
    core.apply(GetNavigationTarget, at).response
}

fn time(unix_milliseconds: i64) -> Option<TaskTime> {
    Some(TaskTime { unix_milliseconds })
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
        Effect::Emit(Topic::Task(task)) => Some(task),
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
    assert_some_eq!(start_exit, task(&mut core));
    assert_some_eq!(task(&mut core).target, 1);
    let same_leg = emitted_task(fix_with_utc(&mut core, 0., 0.007, Some(3000), 3000));
    assert_none!(same_leg);
    assert_none!(emitted_task(core.apply(Tick, Timestamp::from_millis(3100))));
    let select = ChangeTask(TaskCommand::Select { id: 2 });
    let selected = emitted_task(core.apply(select, Timestamp::from_millis(3200)));
    assert_some_eq!(assert_some!(selected).target, 2);
}

#[test]
fn task_advances_through_a_cylinder_between_reports_while_goto_remains_primary() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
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
    assert_eq!(
        task.progress,
        TaskProgress {
            reached: 3,
            start: time(1749),
            finish: time(4679),
        }
    );
    assert_some_eq!(
        core.apply(GetNavigationTarget, Timestamp::from_millis(5000))
            .response,
        waypoint("Elsewhere")
    );
}

#[test]
fn the_start_is_the_last_start_exit_before_the_second_point() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    fix(&mut core, 0., 3000);
    fix(&mut core, 0.006, 4000);
    assert_eq!(task(&mut core).progress.start, time(3749));
    fix(&mut core, 0.02, 5000);
    fix(&mut core, 0., 6000);
    fix(&mut core, -0.006, 7000);
    let progress = task(&mut core).progress;
    assert_eq!(progress.reached, 2);
    assert_eq!(progress.start, time(3749));
}

#[test]
fn the_second_point_of_a_two_point_task_is_the_finish() {
    let mut core = route_through(&[(0., 0.), (0., 0.02)]);
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.02, 2000);
    fix(&mut core, 0., 3000);
    fix(&mut core, -0.006, 4000);
    assert_eq!(
        task(&mut core).progress,
        TaskProgress {
            reached: 2,
            start: time(1225),
            finish: time(1775),
        }
    );
}

#[test]
fn points_count_only_in_route_order_and_the_first_finish_entry_counts() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04)]);
    position_fix(&mut core, 0., 0.04, 1000);
    position_fix(&mut core, 0., 0., 2000);
    position_fix(&mut core, 0., 0.006, 3000);
    position_fix(&mut core, 0., 0.04, 4000);
    let progress = task(&mut core).progress;
    assert_eq!(progress.reached, 1);
    assert_none!(progress.finish);
    position_fix(&mut core, 0.02, 0.02, 5000);
    position_fix(&mut core, 0., 0.04, 6000);
    position_fix(&mut core, 0., 0.03, 7000);
    position_fix(&mut core, 0., 0.04, 8000);
    assert_eq!(
        task(&mut core).progress,
        TaskProgress {
            reached: 3,
            start: time(2749),
            finish: time(5841),
        }
    );
}

#[test]
fn a_crossing_counts_after_a_gap_longer_than_10_seconds() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 61_000);
    assert_eq!(task(&mut core).progress.start, time(45_916));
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
    assert_eq!(task(&mut core).progress, TaskProgress::default());
}

#[test]
fn manual_selection_does_not_change_progress() {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    fix(&mut core, 0.02, 3000);
    let progress = task(&mut core).progress;
    let select = ChangeTask(TaskCommand::Select { id: 0 });
    assert_ok!(core.apply(select, Timestamp::from_millis(3000)).response);
    assert_eq!(task(&mut core).progress, progress);
    fix(&mut core, 0., 4000);
    fix(&mut core, 0.006, 5000);
    let task = task(&mut core);
    assert_some_eq!(task.target, 1);
    assert_eq!(task.progress, progress);
}

#[test]
fn a_selected_target_needs_a_new_entry() {
    let mut core = route();
    let select = ChangeTask(TaskCommand::Select { id: 1 });
    assert_ok!(core.apply(select, Timestamp::default()).response);
    fix(&mut core, 0.02, 1000);
    fix(&mut core, 0.021, 2000);
    assert_some_eq!(task(&mut core).target, 1);
    fix(&mut core, 0.014, 3000);
    fix(&mut core, 0.026, 4000);
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn a_start_exit_moves_the_target_from_the_start_to_the_second_point() {
    let mut core = route();
    fix(&mut core, 0.02, 1000);
    fix(&mut core, 0., 2000);
    assert_some_eq!(task(&mut core).target, 0);
    fix(&mut core, -0.006, 3000);
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn the_target_follows_a_skipped_point_and_clears_task_navigation_at_the_finish() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    assert_some_eq!(task(&mut core).target, 1);
    let select = ChangeTask(TaskCommand::Select { id: 2 });
    assert_ok!(core.apply(select, Timestamp::from_millis(2000)).response);
    fix(&mut core, 0.04, 3000);
    let task_at_tp3 = task(&mut core);
    assert_some_eq!(task_at_tp3.target, 3);
    assert_eq!(task_at_tp3.progress.reached, 1);
    fix(&mut core, 0.06, 4000);
    let finished = task(&mut core);
    assert_none!(finished.target);
    assert_eq!(finished.progress.reached, 1);
    assert_none!(finished.progress.finish);
    assert_none!(
        core.apply(GetNavigationTarget, Timestamp::from_millis(4000))
            .response
    );
}

#[test]
fn a_route_edit_derives_progress_again_from_the_recorded_fixes() {
    let mut core = route_through(&[(0., 0.), (0., 0.04)]);
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    fix(&mut core, 0.026, 3000);
    let target = NavigationTarget::Waypoint {
        name: "Turn".into(),
        latitude_degrees: 0.,
        longitude_degrees: 0.02,
        elevation_meters: 0.,
    };
    let at = Timestamp::from_millis(3000);
    assert_ok!(
        core.apply(ChangeTask(TaskCommand::Add { target }), at)
            .response
    );
    let move_up = ChangeTask(TaskCommand::Move { id: 2, index: 1 });
    assert_ok!(core.apply(move_up, at).response);
    let task = task(&mut core);
    assert_some_eq!(task.target, 1);
    assert_eq!(
        task.progress,
        TaskProgress {
            reached: 2,
            start: time(1749),
            finish: None,
        }
    );
}

/// Adds a waypoint on the equator as the last point.
fn add(core: &mut Core, longitude_degrees: f64) {
    let target = NavigationTarget::Waypoint {
        name: "Added".into(),
        latitude_degrees: 0.,
        longitude_degrees,
        elevation_meters: 0.,
    };
    change(core, TaskCommand::Add { target });
}

/// Returns [`route()`] after an exit from the start toward the turnpoint.
fn started_route() -> Core {
    let mut core = route();
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    assert_some_eq!(task(&mut core).target, 1);
    core
}

#[test]
fn an_edit_before_the_start_targets_the_new_start() {
    let mut core = route();
    change(&mut core, TaskCommand::Move { id: 2, index: 0 });
    assert_some_eq!(task(&mut core).target, 2);
    change(&mut core, TaskCommand::Remove { id: 2 });
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn an_edit_before_the_start_keeps_a_selected_point_until_its_removal() {
    let mut core = route();
    change(&mut core, TaskCommand::Select { id: 1 });
    change(&mut core, TaskCommand::Move { id: 1, index: 2 });
    assert_some_eq!(task(&mut core).target, 1);
    change(&mut core, TaskCommand::Remove { id: 1 });
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn an_edit_after_the_start_targets_the_first_unreached_point() {
    let mut core = started_route();
    add(&mut core, 0.06);
    assert_some_eq!(task(&mut core).target, 1);
    change(&mut core, TaskCommand::Move { id: 3, index: 1 });
    assert_some_eq!(task(&mut core).target, 3);
    change(&mut core, TaskCommand::Remove { id: 3 });
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn a_new_start_that_the_glider_did_not_leave_is_the_target() {
    let mut core = started_route();
    add(&mut core, 0.06);
    change(&mut core, TaskCommand::Move { id: 3, index: 0 });
    change(&mut core, TaskCommand::Remove { id: 0 });
    let task = task(&mut core);
    assert_eq!(task.progress, TaskProgress::default());
    assert_some_eq!(task.target, 3);
}

#[test]
fn an_edit_after_the_start_keeps_a_selected_point() {
    let mut core = started_route();
    change(&mut core, TaskCommand::Select { id: 2 });
    add(&mut core, 0.06);
    assert_some_eq!(task(&mut core).target, 2);
    change(&mut core, TaskCommand::Move { id: 2, index: 3 });
    assert_some_eq!(task(&mut core).target, 2);
}

#[test]
fn removing_a_selected_point_after_the_start_targets_the_following_one() {
    let mut core = started_route();
    add(&mut core, 0.06);
    change(&mut core, TaskCommand::Select { id: 2 });
    change(&mut core, TaskCommand::Remove { id: 2 });
    assert_some_eq!(task(&mut core).target, 3);
    change(&mut core, TaskCommand::Remove { id: 3 });
    assert_some_eq!(task(&mut core).target, 1);
}

#[test]
fn removing_a_missed_point_does_not_target_a_point_that_then_counts() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    fix(&mut core, 0.04, 3000);
    fix(&mut core, 0.05, 4000);
    assert_some_eq!(task(&mut core).target, 1);
    change(&mut core, TaskCommand::Remove { id: 1 });
    let task = task(&mut core);
    assert_eq!(task.progress.reached, 2);
    assert_some_eq!(task.target, 3);
}

#[test]
fn removing_a_selected_point_skips_a_following_point_that_then_counts() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    fix(&mut core, 0.04, 3000);
    position_fix(&mut core, 0.02, 0.02, 4000);
    assert_eq!(task(&mut core).progress.reached, 2);
    change(&mut core, TaskCommand::Select { id: 1 });
    change(&mut core, TaskCommand::Remove { id: 1 });
    let task = task(&mut core);
    assert_eq!(task.progress.reached, 2);
    assert_some_eq!(task.target, 3);
}

#[test]
fn a_point_that_the_pilot_adds_after_the_finish_is_the_target() {
    let mut core = started_route();
    fix(&mut core, 0.02, 3000);
    fix(&mut core, 0.04, 4000);
    assert_none!(task(&mut core).target);
    add(&mut core, 0.06);
    let task = task(&mut core);
    assert_none!(task.progress.finish);
    assert_some_eq!(task.target, 3);
}

#[test]
fn an_edit_that_leaves_one_point_clears_the_target() {
    let mut core = route();
    change(&mut core, TaskCommand::Select { id: 2 });
    change(&mut core, TaskCommand::Remove { id: 1 });
    change(&mut core, TaskCommand::Remove { id: 0 });
    let task = task(&mut core);
    assert_eq!(task.route.points.len(), 1);
    assert_none!(task.target);
}

#[test]
fn a_new_flight_after_the_finish_targets_the_start() {
    let mut core = started_route();
    fix(&mut core, 0.02, 3000);
    fix(&mut core, 0.04, 4000);
    core.apply(StartNewFlight, Timestamp::from_millis(5000));
    fix(&mut core, 0., 6000);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn a_new_flight_after_a_skipped_point_targets_the_start() {
    let mut core = route_through(&[(0., 0.), (0.02, 0.02), (0., 0.04), (0., 0.06)]);
    fix(&mut core, 0., 1000);
    fix(&mut core, 0.006, 2000);
    change(&mut core, TaskCommand::Select { id: 2 });
    fix(&mut core, 0.04, 3000);
    assert_some_eq!(task(&mut core).target, 3);
    core.apply(StartNewFlight, Timestamp::from_millis(4000));
    let task_before_the_fix = task(&mut core);
    assert_some_eq!(task_before_the_fix.target, 0);
    assert_eq!(task_before_the_fix.progress, TaskProgress::default());
    fix(&mut core, 0., 5000);
    assert_some_eq!(task(&mut core).target, 0);
}

#[test]
fn a_new_flight_keeps_a_point_that_the_pilot_selects_after_it() {
    let mut core = started_route();
    core.apply(StartNewFlight, Timestamp::from_millis(3000));
    change(&mut core, TaskCommand::Select { id: 2 });
    fix(&mut core, 0., 4000);
    let task = task(&mut core);
    assert_eq!(task.progress, TaskProgress::default());
    assert_some_eq!(task.target, 2);
}

/// Returns the UTC of the last route change in Unix milliseconds.
fn changed_at(core: &mut Core) -> Option<i64> {
    let changed_at = task(core).route.changed_at;
    changed_at.map(UtcInstant::unix_milliseconds)
}

#[test]
fn only_a_changed_route_gets_the_time_of_the_device_clock() {
    let mut core = Core::new(SettingsSnapshot::default());
    let tick = UtcTick::new(UtcInstant::from_unix_milliseconds(1_000_000));
    core.apply(tick, Timestamp::default());
    let add = |name| TaskCommand::Add {
        target: waypoint(name),
    };
    let point = |id, name| TaskPoint {
        id,
        target: waypoint(name),
    };
    let set_points = |points: &[TaskPoint]| TaskCommand::SetPoints {
        points: points.to_vec(),
    };

    for (millis, command, expected) in [
        (100, add("A"), Some(1_000_100)),
        (200, add("B"), Some(1_000_200)),
        (300, TaskCommand::Select { id: 1 }, Some(1_000_200)),
        (400, TaskCommand::Move { id: 1, index: 1 }, Some(1_000_200)),
        (500, TaskCommand::Move { id: 1, index: 0 }, Some(1_000_500)),
        (600, TaskCommand::Remove { id: 0 }, Some(1_000_600)),
        (700, set_points(&[point(1, "B")]), Some(1_000_600)),
        (800, set_points(&[point(1, "C")]), Some(1_000_800)),
        (900, TaskCommand::Stop, None),
    ] {
        let change = ChangeTask(command.clone());
        assert_ok!(core.apply(change, Timestamp::from_millis(millis)).response);
        assert_eq!(changed_at(&mut core), expected, "{command:?}");
    }
}

#[test]
fn rejected_change_keeps_the_time_of_the_route() {
    let mut core = Core::new(SettingsSnapshot::default());
    let route = Task {
        changed_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
        ..task(&mut route()).route
    };
    core.apply(RestoreTask(route), Timestamp::default());
    let tick = UtcTick::new(UtcInstant::from_unix_milliseconds(2_000));
    core.apply(tick, Timestamp::default());

    for command in [
        TaskCommand::Move { id: 0, index: 3 },
        TaskCommand::Move { id: 9, index: 0 },
        TaskCommand::Remove { id: 9 },
        TaskCommand::Add {
            target: NavigationTarget::Task,
        },
    ] {
        let change = ChangeTask(command);
        assert_err!(core.apply(change, Timestamp::default()).response);
        assert_some_eq!(changed_at(&mut core), 1_000);
    }
}

/// Returns the points of the task with the given IDs, in the order of the IDs.
fn points(core: &mut Core, ids: &[u32]) -> Vec<TaskPoint> {
    let points = task(core).route.points;
    let find = |id: &u32| points.iter().find(|point| point.id == *id).cloned();
    ids.iter().map(|id| assert_some!(find(id))).collect()
}

#[test]
fn new_points_replace_the_route() {
    let mut core = started_route();
    let added = TaskPoint {
        id: 7,
        target: waypoint("Added"),
    };
    let mut points = points(&mut core, &[2, 0]);
    points.insert(1, added);
    let set_points = TaskCommand::SetPoints {
        points: points.clone(),
    };
    change(&mut core, set_points);
    let task = task(&mut core);
    assert_eq!(task.route.points, points);
    assert_eq!(task.route.next_id, 8);
    assert_eq!(task.progress, TaskProgress::default());
    assert_some_eq!(task.target, 2);
}

#[test]
fn removing_the_selected_and_the_following_point_targets_the_next_one() {
    let mut core = started_route();
    add(&mut core, 0.06);
    add(&mut core, 0.08);
    change(&mut core, TaskCommand::Select { id: 2 });
    let points = points(&mut core, &[0, 1, 4]);
    change(&mut core, TaskCommand::SetPoints { points });
    assert_some_eq!(task(&mut core).target, 4);
}

#[test]
fn new_points_keep_the_next_id_above_the_removed_points() {
    let mut core = route();
    let points = points(&mut core, &[0, 1]);
    change(&mut core, TaskCommand::SetPoints { points });
    assert_eq!(task(&mut core).route.next_id, 3);
}

#[test]
fn an_invalid_point_rejects_all_new_points() {
    let mut core = route();
    let before = task(&mut core);
    let invalid = [
        (0, waypoint("Same ID")),
        (3, NavigationTarget::Task),
        (u32::MAX, waypoint("Last ID")),
    ];
    for (id, target) in invalid {
        let mut points = points(&mut core, &[1, 0]);
        points.push(TaskPoint { id, target });
        let change = ChangeTask(TaskCommand::SetPoints { points });
        assert_err!(core.apply(change, Timestamp::default()).response);
        assert_eq!(task(&mut core), before, "{id}");
    }
}

#[test]
fn change_without_a_device_clock_removes_the_old_time() {
    let mut core = Core::new(SettingsSnapshot::default());
    let route = Task {
        changed_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
        ..task(&mut route()).route
    };
    core.apply(RestoreTask(route), Timestamp::default());

    change(&mut core, TaskCommand::Remove { id: 0 });
    assert_none!(changed_at(&mut core));
}

#[test]
fn restoring_a_route_targets_its_start() {
    let route = task(&mut route()).route;
    let mut core = Core::new(SettingsSnapshot::default());
    let restore = updraft_core::RestoreTask(route.clone());
    core.apply(restore, Timestamp::default());
    assert_eq!(
        task(&mut core),
        PublishedTask {
            route,
            target: Some(0),
            progress: TaskProgress::default(),
        }
    );
}

#[test]
fn restoring_a_route_skips_invalid_points_and_corrects_the_next_id() {
    let point = |id, target| TaskPoint { id, target };
    let invalid = NavigationTarget::Waypoint {
        name: "Invalid".into(),
        latitude_degrees: 91.,
        longitude_degrees: 6.,
        elevation_meters: 100.,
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
    let restore = RestoreTask(Task {
        points,
        next_id: 0,
        changed_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
    });
    core.apply(restore, Timestamp::default());
    let route = task(&mut core).route;
    assert_eq!(
        route,
        Task {
            points: vec![point(4, waypoint("Start")), point(2, waypoint("Finish"))],
            next_id: 5,
            changed_at: Some(UtcInstant::from_unix_milliseconds(1_000)),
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
        let target = waypoint(name);
        let add = ChangeTask(TaskCommand::Add { target });
        assert_ok!(core.apply(add, at).response);
    }
    let move_up = ChangeTask(TaskCommand::Move { id: 2, index: 1 });
    assert_ok!(core.apply(move_up, at).response);
    let task = core.apply(GetTask, at).response;
    let ids = task
        .route
        .points
        .iter()
        .map(|point| point.id)
        .collect::<Vec<_>>();
    assert_eq!(ids, [0, 2, 1]);
    let select = ChangeTask(TaskCommand::Select { id: 2 });
    assert_ok!(core.apply(select, at).response);
    assert_some_eq!(core.apply(GetTask, at).response.target, 2);
    let navigation = core.apply(GetNavigationTarget, at).response;
    assert_some_eq!(navigation, NavigationTarget::Task);
    assert_eq!(core.apply(GetRecentTargets, at).response, vec![]);
}

#[test]
fn stopping_a_task_clears_only_task_navigation() {
    let mut core = route();
    let at = Timestamp::default();
    let select = ChangeTask(TaskCommand::Select { id: 0 });
    assert_ok!(core.apply(select, at).response);
    assert_ok!(core.apply(ChangeTask(TaskCommand::Stop), at).response);
    assert_none!(core.apply(GetNavigationTarget, at).response);
    let mut core = route();
    let traffic = NavigationTarget::Traffic {
        id: TrafficTargetId::new(TrafficTargetIdType::Address, 0xABC123),
    };
    let goto = SetNavigationTarget(Some(traffic.clone()));
    assert_ok!(core.apply(goto, at).response);
    assert_ok!(core.apply(ChangeTask(TaskCommand::Stop), at).response);
    assert_some_eq!(core.apply(GetNavigationTarget, at).response, traffic);
}

#[test]
fn removing_points_stops_task_navigation_below_two_points() {
    let mut core = route();
    change(&mut core, TaskCommand::Select { id: 0 });
    change(&mut core, TaskCommand::Remove { id: 2 });
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
    change(&mut core, TaskCommand::Remove { id: 1 });
    assert_none!(navigation_target(&mut core));
    let target = waypoint("Finish");
    change(&mut core, TaskCommand::Add { target });
    assert_none!(navigation_target(&mut core));
}

#[test]
fn restoring_a_route_below_two_points_stops_task_navigation() {
    let mut core = route();
    change(&mut core, TaskCommand::Select { id: 0 });
    let mut route = task(&mut core).route;
    route.points.truncate(2);
    let restore = RestoreTask(route.clone());
    core.apply(restore, Timestamp::default());
    assert_some_eq!(navigation_target(&mut core), NavigationTarget::Task);
    route.points.truncate(1);
    let restore = RestoreTask(route);
    core.apply(restore, Timestamp::default());
    assert_none!(navigation_target(&mut core));
}

#[test]
fn a_route_below_two_points_keeps_a_separate_goto() {
    let mut core = route();
    let goto = SetNavigationTarget(Some(waypoint("Elsewhere")));
    assert_ok!(core.apply(goto, Timestamp::default()).response);
    change(&mut core, TaskCommand::Remove { id: 2 });
    change(&mut core, TaskCommand::Remove { id: 1 });
    assert_some_eq!(navigation_target(&mut core), waypoint("Elsewhere"));
    let restore = RestoreTask(Task::default());
    core.apply(restore, Timestamp::default());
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
    change(&mut core, TaskCommand::Remove { id: 1 });
    assert_eq!(task_pin(&core), (false, false));
    let target = waypoint("Finish");
    change(&mut core, TaskCommand::Add { target });
    assert_eq!(task_pin(&core), (false, true));
}
