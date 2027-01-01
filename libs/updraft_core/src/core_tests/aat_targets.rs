use super::super::*;
use super::flight::Flight;
use super::support::*;
use crate::{
    ChangeSetting, InternalGps, MacCready, NavigationTarget, RuleSet, SetMacCready, TaskCommand,
    TaskPoint, TaskRules, TaskTargetElevation, TimeReserve, Zone,
};
use approx::{assert_abs_diff_eq, assert_relative_eq};
use claims::{assert_gt, assert_lt, assert_none, assert_ok, assert_some};
use serde_json::json;
use updraft_egm96::msl_to_ellipsoidal;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length, MslAltitude, Speed};

mod manual;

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
            elevation_meters: Some(100.),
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
    fly_at(core, index, track, 200.);
}

/// Flies as [`fly()`] at this altitude above MSL in meters.
fn fly_at(core: &mut Core, index: u64, track: &[Place], altitude: f64) {
    for (index, place) in (index..).zip(track) {
        let millis = 1_000_000 * index;
        let position = position(*place);
        let altitude = MslAltitude::new(Length::from_meters(altitude));
        let fix = Fix {
            position,
            altitude_ellipsoid: Some(msl_to_ellipsoidal(position, altitude)),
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

/// Returns the target of the next area.
#[track_caller]
fn target(core: &Core) -> LatLon {
    let target = assert_some!(core.task_navigation().position);
    LatLon::from_degrees(target.latitude_degrees, target.longitude_degrees)
}

/// Expects that the guidance and the remaining distance go from the glider over the first of these places to the finish.
#[track_caller]
fn assert_way(core: &Core, glider: Place, places: &[Place]) {
    let navigation = core.task_navigation();
    assert_eq!(navigation.target, NavigationTarget::Task);
    let deviation = target(core).distance(position(places[0])).as_meters();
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

/// Expects that the route in flight goes through these places.
#[track_caller]
fn assert_route(core: &Core, places: &[Place]) {
    let route = core.task_values().route;
    assert_eq!(route.len(), places.len());
    for (place, expected) in route.iter().zip(places) {
        let place = LatLon::from_degrees(place.latitude_degrees, place.longitude_degrees);
        let deviation = place.distance(position(*expected)).as_meters();
        assert_abs_diff_eq!(deviation, 0., epsilon = 1.);
    }
}

#[test]
fn the_route_goes_through_the_scored_places_and_then_through_the_targets() {
    let way = [START, AREA, NEXT_AREA, FINISH];
    let mut core = core_on_aat(&way);
    assert_route(&core, &way);
    let (deep, back) = ((-10., 65.), (20., 55.));
    start(&mut core, &[deep, back]);
    assert_route(&core, &[START, deep, NEXT_AREA, FINISH]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(4_000_000));
    assert_route(&core, &[START, deep, NEXT_AREA, FINISH]);

    // A better place still counts after the selection.
    let deeper = (-12., 68.);
    fly(&mut core, 5, &[deeper, back]);
    assert_route(&core, &[START, deeper, NEXT_AREA, FINISH]);
    let next = (60., 38.);
    fly(&mut core, 7, &[next]);
    assert_route(&core, &[START, deeper, next, FINISH]);
    change_task(&mut core, TaskCommand::Select { id: 3 }, at(7_000_000));
    assert_route(&core, &[START, deeper, next, FINISH]);

    // After a return, the later areas have their targets, also when the glider reached them.
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(7_000_000));
    assert_route(&core, &[START, deeper, NEXT_AREA, FINISH]);
    // An earlier attempt has no effect.
    change_task(&mut core, TaskCommand::Select { id: 0 }, at(7_000_000));
    assert_route(&core, &way);
}

#[test]
fn the_route_to_a_reached_place_does_not_go_through_later_places() {
    let mut core = core_on_aat(&[START, AREA, NEXT_AREA, FINISH]);
    let (first, next) = ((0., 65.), (60., 38.));
    start(&mut core, &[first]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(3_000_000));
    fly(&mut core, 4, &[next]);
    // The glider returns to a better place in the first area.
    fly(&mut core, 5, &[(-4., 68.)]);
    assert_route(&core, &[START, first, next, FINISH]);
}

#[test]
fn the_route_goes_through_the_closest_place_to_a_skipped_area() {
    let mut core = core_on_aat(&[START, AREA, NEXT_AREA, FINISH]);
    start(&mut core, &[]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(2_000_000));
    let closest = (15., 40.);
    fly(&mut core, 3, &[(10., 20.), closest]);
    assert_route(&core, &[START, closest, NEXT_AREA, FINISH]);
    fly(&mut core, 5, &[(25., 32.)]);
    assert_route(&core, &[START, closest, NEXT_AREA, FINISH]);
    let next = (60., 38.);
    fly(&mut core, 6, &[next, (55., 25.)]);
    assert_route(&core, &[START, closest, next, FINISH]);
    change_task(&mut core, TaskCommand::Select { id: 3 }, at(7_000_000));
    assert_route(&core, &[START, closest, next, FINISH]);
}

#[test]
fn the_route_without_a_start_uses_the_complete_flight_for_a_skipped_area() {
    let way = [START, AREA, NEXT_AREA, FINISH];
    let mut core = core_on_aat(&way);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(0));
    // Without a fix, there is no closest place.
    assert_route(&core, &way);
    let closest = (15., 40.);
    fly(&mut core, 1, &[(10., 20.), closest, (25., 32.)]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(3_000_000));
    assert_route(&core, &[START, closest, NEXT_AREA, FINISH]);
    let next = (60., 38.);
    fly(&mut core, 4, &[next]);
    assert_route(&core, &[START, closest, next, FINISH]);
}

#[test]
fn the_route_does_not_change_at_the_finish() {
    // The last area contains the finish cylinder with a radius of 5 km.
    let mut core = core_on_aat(&[START, AREA, (5., 10.), FINISH]);
    start(&mut core, &[AREA, (5., 20.), (5., 0.1)]);
    assert_none!(core.task.target());
    // The glider returns to the last area. The way to the center of the finish is longer over the new place, but the way
    // to its edge is not.
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(5_000_000));
    fly(&mut core, 6, &[(12., 8.)]);
    change_task(&mut core, TaskCommand::Select { id: 3 }, at(6_000_000));
    let route = [START, AREA, (5., 0.1), FINISH];
    assert_route(&core, &route);
    fly(&mut core, 7, &[(5., 1.)]);
    assert_none!(core.task.target());
    assert_route(&core, &route);
}

#[test]
fn the_route_goes_through_the_places_at_the_reached_times_without_other_places() {
    let mut core = core_on_aat(&[START, (0., 60.), (15., 60.), (30., 60.), FINISH]);
    // The track between these places enters the first area before it leaves the third one. The second area thus has no
    // place between them.
    start(&mut core, &[(25., 60.), (5., 60.)]);
    for id in [2, 3, 4] {
        change_task(&mut core, TaskCommand::Select { id }, at(4_000_000));
    }
    let entry = (20., 60.);
    assert_route(&core, &[START, entry, entry, entry, FINISH]);
}

#[test]
fn a_racing_task_has_no_route_in_flight() {
    let mut core = core_on_aat(&[START, AREA, NEXT_AREA, FINISH]);
    let points = core.task.route().points.clone();
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    assert_eq!(core.task_values().route, []);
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

/// Returns a core with a polar, this MacCready setting, and this minimum time.
fn core_with_plan(places: &[Place], mac_cready: f64, minutes: u16) -> Core {
    let mut core = core_on_aat(places);
    core.glide_polar = Core::new(SettingsSnapshot::default()).glide_polar;
    set_mac_cready(&mut core, mac_cready);
    let points = core.task.route().points.clone();
    let rules = TaskRules {
        minimum_minutes: assert_ok!(serde_json::from_value(json!(minutes))),
        ..core.task.route().rules
    };
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    core
}

fn set_mac_cready(core: &mut Core, meters_per_second: f64) {
    let mac_cready = assert_ok!(MacCready::try_from(meters_per_second));
    core.apply(SetMacCready { mac_cready }, at(0));
}

/// Returns how far the glider flies in this time without a loss of height, in meters.
fn way_in(core: &Core, minutes: f64) -> f64 {
    let mac_cready = core.glide_performance.mac_cready.meters_per_second();
    let mac_cready = Speed::from_meters_per_second(mac_cready);
    let speed = assert_some!(core.glide_polar).cross_country_speed(mac_cready);
    speed.as_meters_per_second() * minutes * 60.
}

#[test]
fn the_task_distance_before_the_start_fits_the_minimum_time() {
    let distance = |core: &Core| assert_some!(core.task_values().distance_meters);
    let places = [START, AREA, NEXT_AREA, FINISH];
    let mut core = core_with_plan(&places, 1.5, 90);
    // The plan ends 8 minutes after the minimum time, or at another time reserve.
    assert_relative_eq!(distance(&core), way_in(&core, 98.), max_relative = 0.01);
    set_mac_cready(&mut core, 2.);
    assert_relative_eq!(distance(&core), way_in(&core, 98.), max_relative = 0.01);
    let reserve = assert_ok!(TimeReserve::try_from(0));
    core.apply(ChangeSetting::TimeReserve { reserve }, at(0));
    assert_relative_eq!(distance(&core), way_in(&core, 90.), max_relative = 0.01);

    // Without a climb rate, and with much too little time, the way is the shortest one.
    let shortest = distance(&core_with_plan(&places, 1.5, 15));
    assert_lt!(shortest, 102_000.);
    set_mac_cready(&mut core, 0.);
    assert_eq!(distance(&core), shortest);

    // The altitude of the airfield does not count on the ground.
    let mut core = core_with_plan(&places, 1.5, 90);
    let before = distance(&core);
    fly_at(&mut core, 1, &[(0., -0.1)], 1500.);
    assert_relative_eq!(distance(&core), before, max_relative = 0.05);
    let mut flight = Flight::parked(core_with_plan(&places, 1.5, 90));
    assert_relative_eq!(distance(&flight.core), before, max_relative = 0.05);
    flight.take_off();
    flight.fly(200, 28., 5.);
    assert_gt!(distance(&flight.core), before * 1.1);
}

#[test]
fn the_targets_follow_the_time_and_the_height_on_the_task() {
    let places = [START, AREA, NEXT_AREA, FINISH];
    let remaining = |core: &Core| assert_some!(core.task_values().remaining_distance).meters;
    let glider = (0., 20.);
    // The arrival height is 300 m: the elevation of the finish and the arrival reserve.
    let core_at = |minutes, altitude| {
        let mut core = core_with_plan(&places, 1.5, minutes);
        start(&mut core, &[]);
        fly_at(&mut core, 3, &[glider], altitude);
        core
    };
    // The glider started 1500 s ago, so 90 minutes are left for the way.
    let core = core_at(107, 300.);
    assert_relative_eq!(remaining(&core), way_in(&core, 90.), max_relative = 0.02);
    let higher = core_at(107, 1200.);
    // The time to climb these 900 m is left for the way too. The air is thinner up there, so the glider is also faster.
    let expected = remaining(&core) + way_in(&core, 900. / 1.5 / 60.);
    assert_relative_eq!(remaining(&higher), expected, max_relative = 0.03);

    // The height above the minimum finish height counts, also when the finish is lower.
    let mut limited = core_at(107, 1200.);
    let points = limited.task.route().points.clone();
    let rules = TaskRules {
        minimum_finish_height_meters: assert_ok!(serde_json::from_value(json!(1200.))),
        ..limited.task.route().rules
    };
    change_task(
        &mut limited,
        TaskCommand::Edit { points, rules },
        at(3_000_000),
    );
    assert_relative_eq!(remaining(&limited), remaining(&core), max_relative = 0.03);

    // After the available time, the target is at the edge of the area. It moves with the glider in the area.
    let mut core = core_at(25, 300.);
    let from_center = position(AREA).distance(target(&core)).as_meters();
    assert_abs_diff_eq!(from_center, 20_000., epsilon = 10.);
    fly_at(&mut core, 4, &[(0., 45.)], 300.);
    assert_way_begins(&core, 0.);
    // It stays there after the turn.
    fly_at(&mut core, 5, &[(5., 42.)], 300.);
    let distance = position((5., 42.)).distance(position((0., 45.)));
    assert_way_begins(&core, distance.as_kilometers());
}

#[test]
fn a_climb_after_the_turn_does_not_move_the_target_away_from_it() {
    let places = [START, AREA, NEXT_AREA, FINISH];
    let mut core = core_with_plan(&places, 1.5, 100);
    start(&mut core, &[]);
    fly_at(&mut core, 3, &[(0., 20.), (0., 55.)], 300.);
    assert_way_begins(&core, 0.);
    fly_at(&mut core, 5, &[(5., 50.)], 6000.);
    let distance = position((5., 50.)).distance(position((0., 55.)));
    assert_way_begins(&core, distance.as_kilometers());
}

#[test]
fn the_plan_goes_on_from_the_best_place_in_the_area_before() {
    let mut core = core_with_plan(&[START, AREA, NEXT_AREA, FINISH], 1.5, 300);
    let best = (-10., 60.);
    start(&mut core, &[best]);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(3_000_000));
    fly(&mut core, 4, &[(22., 48.7)]);
    // With too much time, the target is at the place that is the farthest one from the best place and from the finish.
    let way = |place| {
        let way = position(best).distance(place) + place.distance(position(FINISH));
        way.as_meters()
    };
    let edge = (0..3600).map(|step| {
        let bearing = Angle::from_degrees(f64::from(step) / 10.);
        position(NEXT_AREA).destination(bearing, Length::from_kilometers(20.))
    });
    let farthest = assert_some!(edge.max_by(|a, b| way(*a).total_cmp(&way(*b))));
    let deviation = target(&core).distance(farthest).as_meters();
    assert_abs_diff_eq!(deviation, 0., epsilon = 500.);
}

#[test]
fn a_return_to_a_skipped_area_has_a_plan() {
    let mut core = core_with_plan(&[START, AREA, NEXT_AREA, FINISH], 1.5, 400);
    start(&mut core, &[(10., 20.)]);
    let from_center = |core: &Core| target(core).distance(position(AREA)).as_meters();
    assert_abs_diff_eq!(from_center(&core), 20_000., epsilon = 10.);
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(3_000_000));
    fly(&mut core, 4, &[(32., 30.)]);
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(4_000_000));
    assert_abs_diff_eq!(from_center(&core), 20_000., epsilon = 10.);
}

#[test]
fn the_targets_after_a_finish_without_a_start_begin_at_the_reached_area() {
    let mut core = core_on_aat(&[START, AREA, NEXT_AREA, FINISH]);
    fly(&mut core, 1, &[(20., 0.)]);
    change_task(&mut core, TaskCommand::Select { id: 3 }, at(1_000_000));
    // The glider reaches the finish and then flies through the first area.
    fly(&mut core, 2, &[(5., 0.), (0., 75.), (-30., 60.)]);
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(4_000_000));
    fly(&mut core, 5, &[(-18., 60.)]);
    let live = target(&core);
    let tasks = core.task.tasks();
    core.task.restore(tasks);
    assert_eq!(target(&core), live);
}

#[test]
fn the_best_place_is_the_one_on_the_way_to_the_next_target() {
    let mut core = core_with_plan(&[START, AREA, NEXT_AREA, FINISH], 1.5, 30);
    start(&mut core, &[(-6., 58.), (17., 66.)]);
    // The next target is at the near edge. The way to the center of the next area is longer over the first place.
    assert_way_begins(&core, 0.);
}

#[test]
fn the_plan_uses_the_wind() {
    // The wind blows to the northwest. The first leg is the longest one.
    let distance = |east: f64, north: f64, has_wind| {
        let finish = (east + 0.8 * north, north - 0.8 * east);
        let mut core = core_with_plan(&[START, (east, north), finish], 1.5, 90);
        if has_wind {
            restore_wind(&mut core, 0);
        }
        assert_some!(core.task_values().distance_meters)
    };
    for (east, north, is_longer) in [(-36., 48., true), (36., -48., false)] {
        let (calm, windy) = (distance(east, north, false), distance(east, north, true));
        assert_eq!(windy > calm, is_longer);
    }
}

/// Expects this distance in km from the glider to the target.
#[track_caller]
fn assert_way_begins(core: &Core, kilometers: f64) {
    let guidance = assert_some!(core.task_navigation().guidance);
    assert_abs_diff_eq!(guidance.distance_meters, kilometers * 1000., epsilon = 150.);
}
