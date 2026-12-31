use super::super::*;
use super::support::*;
use crate::{
    InternalGps, NavigationTarget, RuleSet, TaskCommand, TaskPoint, TaskRules, TaskTargetElevation,
    Zone,
};
use approx::assert_abs_diff_eq;
use claims::{assert_none, assert_ok, assert_some};
use serde_json::json;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length};

/// A place in km to the east and to the north of the start.
type Place = (f64, f64);

const START: Place = (0., 0.);
const AREA: Place = (0., 60.);
const NEXT_AREA: Place = (50., 30.);
const FINISH: Place = (5., 0.);

fn position((east, north): Place) -> LatLon {
    let start = LatLon::from_degrees(50., 10.);
    let bearing = Angle::from_radians(east.atan2(north));
    start.destination(bearing, Length::from_kilometers(east.hypot(north)))
}

/// Returns the length in meters of the way through these places to the edge of the finish.
fn way_through(places: &[Place]) -> f64 {
    let legs = places.windows(2);
    let legs = legs.map(|leg| position(leg[0]).distance(position(leg[1])).as_meters());
    legs.sum::<f64>() - 5000.
}

/// Returns a core with an AAT over these places. The areas have a radius of 20 km. The aircraft has no polar, so there
/// is no time plan.
fn core_on_aat(places: &[Place]) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let points = (0..).zip(places).map(|(id, place)| {
        let position = position(*place);
        let target = NavigationTarget::Waypoint {
            name: format!("Point {id}"),
            latitude_degrees: position.latitude().as_degrees(),
            longitude_degrees: position.longitude().as_degrees(),
            elevation_meters: 100.,
        };
        TaskPoint::new(id, target)
    });
    let points = points.collect();
    let rules = TaskRules {
        rule_set: RuleSet::Aat,
        ..Default::default()
    };
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    core.glide_polar = None;
    core
}

/// Flies through these places with one fix each 1000 s, so that no position jump is possible. `index` is the number of
/// the first fix.
fn fly(core: &mut Core, index: u64, track: &[Place]) {
    for (index, place) in (index..).zip(track) {
        let millis = 1_000_000 * index;
        let fix = Fix {
            position: position(*place),
            fix_time: Some(UtcInstant::from_unix_milliseconds(millis as i64)),
            ..fix(0., 0.)
        };
        core.apply(InternalGps::new(fix), at(millis));
    }
}

/// Flies over the start line to the first of these places, accepts the start, and flies on. The first place gets the fix
/// with the number 3.
fn start(core: &mut Core, track: &[Place]) {
    fly(core, 1, &[(0., -0.1), (0., 0.1)]);
    change_task(core, TaskCommand::AcceptStart, at(2_000_000));
    fly(core, 3, track);
}

/// Expects that the guidance and the remaining distance go from the glider over the first of these places to the finish.
#[track_caller]
fn assert_way(core: &Core, glider: Place, places: &[Place]) {
    let navigation = core.task_navigation();
    assert_eq!(navigation.target, NavigationTarget::Task);
    let target = assert_some!(navigation.position);
    let target = LatLon::from_degrees(target.latitude_degrees, target.longitude_degrees);
    let deviation = target.distance(position(places[0])).as_meters();
    assert_abs_diff_eq!(deviation, 0., epsilon = 0.01);
    let guidance = assert_some!(navigation.guidance);
    let distance = position(glider).distance(position(places[0])).as_meters();
    assert_abs_diff_eq!(guidance.distance_meters, distance, epsilon = 0.01);
    let remaining = assert_some!(core.task_values().remaining_distance);
    let expected = way_through(&[&[glider], places].concat());
    assert_abs_diff_eq!(remaining.meters, expected, epsilon = 0.1);
}

#[test]
fn a_target_begins_at_the_center_and_moves_with_the_glider_to_the_best_place() {
    let way = [START, AREA, NEXT_AREA, FINISH];
    let mut core = core_on_aat(&way);
    fly(&mut core, 1, &[(0., -0.1)]);
    assert_way(&core, (0., -0.1), &way);
    let distance = assert_some!(core.task_values().distance_meters);
    assert_abs_diff_eq!(distance, way_through(&way), epsilon = 0.1);

    let mut core = core_on_aat(&way);
    let before_the_center = (-2., 50.);
    start(&mut core, &[before_the_center]);
    assert_way(&core, before_the_center, &way[1..]);
    // The route has no task distance until the finish.
    assert_none!(core.task_values().distance_meters);

    // The best place stays the target when the glider turns back, and after it left the area.
    let (deep, deeper) = ((-10., 60.), (-12., 66.));
    for (index, glider, target) in [
        (4, deep, deep),
        (5, deeper, deeper),
        (6, (0., 60.), deeper),
        (7, (25., 50.), deeper),
    ] {
        fly(&mut core, index, &[glider]);
        assert_way(&core, glider, &[target, NEXT_AREA, FINISH]);
    }

    change_task(&mut core, TaskCommand::Select { id: 2 }, at(7_000_000));
    assert_way(&core, (25., 50.), &[NEXT_AREA, FINISH]);
    // The best place of the area before counts for the next target.
    fly(&mut core, 8, &[(52., 32.)]);
    assert_way(&core, (52., 32.), &[(52., 32.), FINISH]);
}

#[test]
fn a_target_can_be_behind_the_glider_in_an_area_on_the_direct_way() {
    let next_area = (0., 120.);
    let mut core = core_on_aat(&[START, AREA, next_area, FINISH]);
    let near_the_entry = (15., 48.);
    start(&mut core, &[near_the_entry, (1., 85.)]);
    assert_way(&core, (1., 85.), &[near_the_entry, next_area, FINISH]);
}

#[test]
fn a_target_begins_at_the_inner_edge_when_the_center_is_outside_of_the_area() {
    // The zones open to the north. The center of a sector is its corner and belongs to it.
    for (inner_radius_meters, target) in [(10_000, (0., 70.)), (0, AREA)] {
        let zone = json!({
            "style": "fixed", "r1Meters": 30_000, "a1Degrees": 45, "r2Meters": inner_radius_meters, "a2Degrees": 0,
            "a12Degrees": 180, "line": false, "distanceToEdge": false,
        });
        let zone: Zone = assert_ok!(serde_json::from_value(zone));
        let mut core = core_on_aat(&[START, AREA, FINISH]);
        let mut points = core.task.route().points.clone();
        points[1].zone = Some(zone);
        let rules = core.task.route().rules;
        change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
        core.glide_polar = None;
        start(&mut core, &[(3., 40.)]);
        assert_way(&core, (3., 40.), &[target, FINISH]);
    }
}

#[test]
fn a_target_moves_with_the_glider_without_a_start() {
    let mut core = core_on_aat(&[START, AREA, NEXT_AREA, FINISH]);
    fly(&mut core, 1, &[(30., 60.)]);
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(1_000_000));
    assert_way(&core, (30., 60.), &[AREA, NEXT_AREA, FINISH]);
    fly(&mut core, 2, &[(0., 75.), (0., 65.)]);
    assert_way(&core, (0., 65.), &[(0., 75.), NEXT_AREA, FINISH]);
}

#[test]
fn the_arrival_height_at_a_moved_target_uses_the_terrain_there() {
    let mut core = core_on_aat(&[START, AREA, NEXT_AREA, FINISH]);
    core.glide_polar = Core::new(SettingsSnapshot::default()).glide_polar;
    start(&mut core, &[(0., 85.)]);
    // No terrain is known, but the center has the elevation of its waypoint.
    let margin = |core: &Core| Some(core.task_navigation().arrival?.margin_meters);
    assert_none!(margin(&core));

    let elevation = |core: &Core, meters| TaskTargetElevation {
        position: assert_some!(core.task_navigation().position),
        meters,
    };
    let input = elevation(&core, Some(300.));
    core.apply(input, at(3_000_000));
    let at_300 = assert_some!(margin(&core));
    let input = elevation(&core, Some(500.));
    core.apply(input, at(3_000_000));
    assert_abs_diff_eq!(assert_some!(margin(&core)), at_300 - 200., epsilon = 1e-9);

    // An answer for an earlier position has no effect. The last elevation counts until the answer for the new one.
    fly(&mut core, 4, &[(0., 79.)]);
    core.apply(input, at(4_000_000));
    assert_some!(margin(&core));
    let input = elevation(&core, None);
    core.apply(input, at(4_000_000));
    assert_none!(margin(&core));

    let input = elevation(&core, Some(300.));
    core.apply(input, at(4_000_000));
    change_task(&mut core, TaskCommand::Select { id: 3 }, at(4_000_000));
    assert_some!(margin(&core));
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(4_000_000));
    fly(&mut core, 5, &[(55., 30.)]);
    // The elevation of another area does not count.
    assert_none!(margin(&core));
}
