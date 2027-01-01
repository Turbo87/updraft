//! The targets that the pilot moved.

use super::*;
use crate::{
    ChangeTask, CopySetup, CopyTask, OpenTask, PreviewTarget, RestoreTasks, StartNewFlight,
    TargetPreview, Task, TaskId, Tick,
};
use claims::assert_err;

const PLACES: [Place; 4] = [START, AREA, NEXT_AREA, FINISH];
/// Places in the two areas of [`PLACES`]
const IN_AREA: Place = (6., 52.);
const IN_NEXT_AREA: Place = (55., 40.);

fn lat_lon(place: Place) -> crate::LatLon {
    position(place).into()
}

fn set_target(id: u32, place: Option<Place>) -> TaskCommand {
    let position = place.map(lat_lon);
    TaskCommand::SetTarget { id, position }
}

fn move_target(core: &mut Core, id: u32, place: Place) {
    change_task(core, set_target(id, Some(place)), at(0));
}

/// Edits the open task without a change of its rules.
fn edit(core: &mut Core, change: impl FnOnce(&mut Vec<TaskPoint>)) {
    let Task {
        mut points, rules, ..
    } = core.task.route().clone();
    change(&mut points);
    change_task(core, TaskCommand::Edit { points, rules }, at(0));
}

fn zone(json: serde_json::Value) -> Zone {
    assert_ok!(serde_json::from_value(json))
}

fn cylinder(kilometers: f64) -> Zone {
    zone(json!({
        "style": "symmetrical", "r1Meters": kilometers * 1000., "a1Degrees": 180, "r2Meters": 0, "a2Degrees": 0,
        "a12Degrees": 0, "line": false, "distanceToEdge": false,
    }))
}

#[test]
fn a_manual_target_stays_when_the_glider_flies_deeper_or_past_it() {
    // One core has no time plan.
    let cores = [core_on_aat(&PLACES), core_with_plan(&PLACES, 1.5, 200)];
    for mut core in cores {
        start(&mut core, &[]);
        move_target(&mut core, 1, IN_AREA);
        for (index, glider) in [(3, (5., 30.)), (4, (0., 75.)), (5, (20., 50.))] {
            fly(&mut core, index, &[glider]);
            let deviation = target(&core).distance(position(IN_AREA)).as_meters();
            assert_abs_diff_eq!(deviation, 0., epsilon = 0.01);
        }

        change_task(&mut core, set_target(1, None), at(5_000_000));
        let deviation = target(&core).distance(position(IN_AREA)).as_meters();
        assert_gt!(deviation, 10_000.);
    }
}

#[test]
fn the_way_goes_through_each_manual_target_without_a_plan() {
    let mut core = core_on_aat(&PLACES);
    move_target(&mut core, 2, IN_NEXT_AREA);
    assert_route(&core, &[START, AREA, IN_NEXT_AREA, FINISH]);
    move_target(&mut core, 1, IN_AREA);
    let way = [START, IN_AREA, IN_NEXT_AREA, FINISH];
    assert_route(&core, &way);
    let distance = assert_some!(core.task_values().distance_meters);
    assert_abs_diff_eq!(distance, way_through(&way), epsilon = 0.1);

    start(&mut core, &[(3., 30.)]);
    assert_way(&core, (3., 30.), &way[1..]);
    // The scored place counts after the area, and not the target that the glider did not reach.
    let deep = (0., 70.);
    fly(&mut core, 4, &[deep, (25., 45.)]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(5_000_000));
    assert_route(&core, &[START, deep, IN_NEXT_AREA, FINISH]);
    assert_way(&core, (25., 45.), &way[2..]);
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(5_000_000));
    assert_route(&core, &way);
}

#[test]
fn a_manual_target_counts_on_the_task_without_a_start() {
    let mut core = core_with_plan(&PLACES, 1.5, 200);
    move_target(&mut core, 1, IN_AREA);
    fly(&mut core, 1, &[(30., 60.)]);
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(1_000_000));
    assert_way(&core, (30., 60.), &[IN_AREA, NEXT_AREA, FINISH]);
}

#[test]
fn the_best_reached_place_is_the_one_on_the_way_to_a_manual_target() {
    // The way to the center of the next area is longer over the first place, and the way to its north side over the
    // second one.
    let (north, west) = ((0., 62.), (-15., 50.));
    for (next_target, best) in [(None, north), (Some((50., 49.)), west)] {
        let mut core = core_on_aat(&PLACES);
        change_task(&mut core, set_target(2, next_target), at(0));
        start(&mut core, &[north, west, (5., 60.)]);
        let deviation = target(&core).distance(position(best)).as_meters();
        assert_abs_diff_eq!(deviation, 0., epsilon = 0.01);
    }
}

#[test]
fn the_automatic_targets_balance_a_manual_one() {
    let distance = |core: &Core| assert_some!(core.task_values().distance_meters);
    let mut core = core_with_plan(&PLACES, 1.5, 90);
    let before = distance(&core);
    let next_target = |core: &Core| core.task_values().route[2];
    let automatic = next_target(&core);
    move_target(&mut core, 1, IN_AREA);
    assert_route_place(&core, 1, IN_AREA);
    assert_relative_eq!(distance(&core), before, max_relative = 0.01);
    assert_ne!(next_target(&core), automatic);

    // Without an automatic target, nothing can balance the change.
    move_target(&mut core, 2, (60., 45.));
    let way = way_through(&[START, IN_AREA, (60., 45.), FINISH]);
    assert_abs_diff_eq!(distance(&core), way, epsilon = 0.1);
    set_mac_cready(&mut core, 0.);
    assert_abs_diff_eq!(distance(&core), way, epsilon = 0.1);
}

/// Expects the place of the route in flight at the point with this index.
#[track_caller]
fn assert_route_place(core: &Core, index: usize, expected: Place) {
    let place = LatLon::from(core.task_values().route[index]);
    let deviation = place.distance(position(expected)).as_meters();
    assert_abs_diff_eq!(deviation, 0., epsilon = 1.);
}

#[test]
fn a_target_outside_of_the_area_moves_to_its_edge() {
    let mut core = core_on_aat(&PLACES);
    move_target(&mut core, 1, (0., 90.));
    assert_route_place(&core, 1, (0., 80.));
    // It still counts after an edit that does not change the area.
    edit(&mut core, |points| points[2].zone = Some(cylinder(10.)));
    assert_route_place(&core, 1, (0., 80.));
}

#[test]
fn a_manual_target_outside_of_its_area_is_automatic_until_an_undo() {
    let mut core = core_on_aat(&PLACES);
    let before = core.task.route().points.clone();
    let undo = |points: &mut Vec<TaskPoint>| points.clone_from(&before);
    move_target(&mut core, 1, IN_AREA);
    assert_route(&core, &[START, IN_AREA, NEXT_AREA, FINISH]);

    edit(&mut core, |points| points[1].zone = Some(cylinder(5.)));
    assert_route(&core, &PLACES);
    edit(&mut core, undo);
    assert_route_place(&core, 1, IN_AREA);

    // The point is the finish, and then it does not exist.
    edit(&mut core, |points| points.truncate(2));
    assert_eq!(core.task_values().route[1], lat_lon(AREA));
    edit(&mut core, |points| _ = points.remove(1));
    edit(&mut core, undo);
    assert_route_place(&core, 1, IN_AREA);

    let aat = core.task.route().rules;
    for rules in [TaskRules::default(), aat] {
        let points = before.clone();
        change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    }
    assert_route_place(&core, 1, IN_AREA);
}

#[test]
fn the_values_tell_which_targets_ahead_are_manual() {
    let manual = |core: &Core| core.task_values().manual_targets;
    let mut core = core_on_aat(&PLACES);
    assert!(manual(&core).is_empty());
    move_target(&mut core, 2, IN_NEXT_AREA);
    move_target(&mut core, 1, IN_AREA);
    assert_eq!(manual(&core), [1, 2]);
    edit(&mut core, |points| points[1].zone = Some(cylinder(5.)));
    assert_eq!(manual(&core), [2]);
    edit(&mut core, |points| points[1].zone = None);

    start(&mut core, &[(0., 70.)]);
    assert_eq!(manual(&core), [1, 2]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(3_000_000));
    assert_eq!(manual(&core), [2]);
    fly(&mut core, 4, &[NEXT_AREA, FINISH]);
    assert_none!(core.task.target());
    assert!(manual(&core).is_empty());
}

#[test]
fn a_moved_target_is_no_edit_and_does_not_change_the_progress() {
    let mut core = core_with_plan(&PLACES, 1.5, 200);
    start(&mut core, &[(0., 45.), (0., 70.)]);
    let before = core.task.snapshot();
    let timing = assert_some!(core.task_values().timing);
    assert_some!(timing.speed_meters_per_second);

    change_task(&mut core, set_target(1, Some(IN_AREA)), at(9_000_000));
    let after = core.task.snapshot();
    assert_ne!(after, before);
    let mut route = after.route.clone();
    route.manual_targets.clear();
    assert_eq!(route, before.route);
    assert_eq!(after.progress, before.progress);
    assert_eq!(core.task_values().timing, Some(timing));
}

#[test]
fn a_target_needs_an_area_and_a_valid_position() {
    let mut core = core_on_aat(&PLACES);
    let before = core.task.route().clone();
    let fails = |core: &mut Core, command| {
        let change = ChangeTask::new(TaskId::default(), command);
        assert_err!(core.apply(change, at(0)).response);
    };
    for id in [0, 3, 4] {
        fails(&mut core, set_target(id, Some(IN_AREA)));
    }
    let position = Some(crate::LatLon {
        latitude_degrees: 91.,
        longitude_degrees: 10.,
    });
    fails(&mut core, TaskCommand::SetTarget { id: 1, position });
    assert_eq!(core.task.route(), &before);

    // A sector has no direction when all points are at the same place.
    let mut core = core_on_aat(&[START, START, START]);
    let sector = json!({
        "style": "symmetrical", "r1Meters": 30_000, "a1Degrees": 45, "r2Meters": 0, "a2Degrees": 0,
        "a12Degrees": 0, "line": false, "distanceToEdge": false,
    });
    edit(&mut core, |points| points[1].zone = Some(zone(sector)));
    fails(&mut core, set_target(1, Some(START)));

    let mut core = core_on_aat(&PLACES);
    let points = core.task.route().points.clone();
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    fails(&mut core, set_target(1, Some(IN_AREA)));
}

#[test]
fn a_manual_target_stays_with_its_task() {
    let mut core = core_on_aat(&PLACES);
    start(&mut core, &[(3., 30.)]);
    move_target(&mut core, 1, IN_AREA);
    let assert_target = |core: &Core| assert_route_place(core, 1, IN_AREA);
    assert_target(&core);

    let tasks = core.task.tasks();
    core.apply(RestoreTasks(tasks), at(3_000_000));
    assert_target(&core);
    assert_target(&core.apply(CopySetup, at(3_000_000)).response);
    core.apply(StartNewFlight, at(3_000_000));
    assert_target(&core);

    let copy_id = TaskId(uuid::Uuid::from_u128(1));
    let id = TaskId::default();
    let copied = core.apply(CopyTask { id, copy_id }, at(3_000_000));
    assert_ok!(copied.response);
    assert_target(&core);
    // The copy has targets of its own.
    let reset = ChangeTask::new(copy_id, set_target(1, None));
    assert_ok!(core.apply(reset, at(3_000_000)).response);
    assert_eq!(core.task.route().manual_targets, []);
    assert_ok!(core.apply(OpenTask(id), at(3_000_000)).response);
    assert_target(&core);
}

#[test]
fn a_restart_leaves_out_an_invalid_target() {
    let mut core = core_on_aat(&PLACES);
    move_target(&mut core, 1, IN_AREA);
    let mut tasks = core.task.tasks();
    let valid = tasks.open.manual_targets.clone();
    let mut invalid = valid[0];
    invalid.position.longitude_degrees = 181.;
    tasks.open.manual_targets.push(invalid);
    core.apply(RestoreTasks(tasks), at(0));
    assert_eq!(core.task.route().manual_targets, valid);
}

#[test]
fn the_arrival_height_at_a_manual_target_uses_the_terrain_there() {
    let mut core = core_with_plan(&PLACES, 1.5, 200);
    start(&mut core, &[(3., 30.)]);
    let margin = |core: &Core| Some(core.task_navigation().arrival?.margin_meters);
    // The center has the elevation of the waypoint, also with a rounding error on its way through the frontend.
    let mut center = lat_lon(AREA);
    center.latitude_degrees += 1e-9;
    let position = Some(center);
    change_task(&mut core, TaskCommand::SetTarget { id: 1, position }, at(0));
    assert_some!(margin(&core));

    move_target(&mut core, 1, IN_AREA);
    assert_none!(margin(&core));
    let elevation = TaskTargetElevation {
        position: assert_some!(core.task_navigation().position),
        meters: Some(300.),
    };
    core.apply(elevation, at(3_000_000));
    assert_some!(margin(&core));
}

fn preview(
    core: &mut Core,
    id: u32,
    position: crate::LatLon,
) -> Result<TargetPreview, &'static str> {
    core.apply(Tick, at(9_000_000));
    let update = core.apply(
        PreviewTarget::new(TaskId::default(), id, position),
        at(9_000_000),
    );
    assert!(update.effects.is_empty());
    update.response
}

#[test]
fn a_preview_gives_the_values_after_a_move_and_changes_nothing() {
    let before_the_start = core_with_plan(&PLACES, 1.5, 90);
    let mut in_the_area = core_with_plan(&PLACES, 1.5, 200);
    start(&mut in_the_area, &[(0., 45.), (0., 70.)]);
    let mut with_manual_targets = core_with_plan(&PLACES, 1.5, 200);
    move_target(&mut with_manual_targets, 1, (-5., 55.));
    move_target(&mut with_manual_targets, 2, (52., 33.));
    start(&mut with_manual_targets, &[(3., 30.)]);

    // The second place of each area is outside of it.
    let places = [
        (1, IN_AREA),
        (1, (0., 90.)),
        (2, IN_NEXT_AREA),
        (2, (90., 30.)),
    ];
    for mut core in [before_the_start, in_the_area, with_manual_targets] {
        core.apply(Tick, at(9_000_000));
        let before = core.topics();
        let previews = places.map(|(id, place)| assert_ok!(preview(&mut core, id, lat_lon(place))));
        assert_eq!(core.topics(), before);

        for ((id, place), preview) in places.into_iter().zip(previews) {
            let original = core.task.tasks();
            change_task(&mut core, set_target(id, Some(place)), at(9_000_000));
            assert_eq!(preview.task_values, core.task_values());
            assert_eq!(preview.navigation, core.navigation());
            core.apply(RestoreTasks(original), at(9_000_000));
        }
    }
}

#[test]
fn a_preview_needs_an_area_of_the_open_task_and_a_valid_position() {
    let mut core = core_on_aat(&PLACES);
    for id in [0, 3, 4] {
        assert_err!(preview(&mut core, id, lat_lon(IN_AREA)));
    }
    let invalid = crate::LatLon {
        latitude_degrees: 91.,
        longitude_degrees: 10.,
    };
    assert_err!(preview(&mut core, 1, invalid));
    let other_task = TaskId(uuid::Uuid::from_u128(1));
    let preview = PreviewTarget::new(other_task, 1, lat_lon(IN_AREA));
    assert_err!(core.apply(preview, at(0)).response);
}

#[test]
fn a_preview_uses_its_own_terrain_elevation_for_the_arrival_height() {
    let mut core = core_with_plan(&PLACES, 1.5, 200);
    start(&mut core, &[(3., 30.)]);
    move_target(&mut core, 1, IN_AREA);
    let set_elevation = |core: &mut Core, meters| {
        let position = assert_some!(core.task_navigation().position);
        let meters = Some(meters);
        core.apply(TaskTargetElevation { position, meters }, at(3_000_000));
    };
    set_elevation(&mut core, 300.);

    let place = lat_lon((-5., 55.));
    let margin = |preview: TargetPreview| Some(preview.navigation?.arrival?.margin_meters);
    let position = assert_some!(assert_ok!(preview(&mut core, 1, place)).navigation).position;
    let position = assert_some!(position);
    let before = core.task_navigation();
    let mut with_elevation = |meters| {
        let preview = PreviewTarget::new(TaskId::default(), 1, place);
        let preview = preview.with_elevation(TaskTargetElevation { position, meters });
        margin(assert_ok!(core.apply(preview, at(3_000_000)).response))
    };
    assert_none!(with_elevation(None));
    let margin = assert_some!(with_elevation(Some(500.)));
    assert_eq!(core.task_navigation(), before);

    move_target(&mut core, 1, (-5., 55.));
    set_elevation(&mut core, 500.);
    let expected = assert_some!(core.task_navigation().arrival).margin_meters;
    assert_eq!(margin, expected);
}
