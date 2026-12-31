use super::*;
use crate::climb::Velocity;
use crate::sensor_fusion::polar_support::polar;
use crate::{NavigationTarget, RuleSet, Task, TaskPoint, TaskRules, Zone};
use approx::assert_abs_diff_eq;
use claims::{assert_ge, assert_gt, assert_le, assert_lt, assert_ok, assert_some};
use serde_json::json;
use updraft_units::{Angle, Length, Speed};

/// A place in km to the east and to the north of the start.
type Place = (f64, f64);

/// The outer radius, half the angle, the inner radius, and the direction of a zone, in km and in degrees.
type ZoneValues = (f64, f64, f64, f64);

const CYLINDER: ZoneValues = (20., 180., 0., 0.);
const SECTOR: ZoneValues = (40., 45., 0., 0.);
const RING: ZoneValues = (30., 60., 10., 0.);

const START: Place = (0., 0.);
const AREA: Place = (0., 60.);
const NEXT_AREA: Place = (50., 30.);
const FINISH: Place = (5., 0.);

fn position((east, north): Place) -> LatLon {
    let start = LatLon::from_degrees(50., 10.);
    let bearing = Angle::from_radians(east.atan2(north));
    start.destination(bearing, Length::from_kilometers(east.hypot(north)))
}

/// Returns an AAT over these areas. The distances end 5 km before the center of the finish.
fn course(areas: &[(Place, ZoneValues)]) -> Course {
    let point = |id, place, zone| {
        let position = position(place);
        let target = NavigationTarget::MapPosition {
            latitude_degrees: position.latitude().as_degrees(),
            longitude_degrees: position.longitude().as_degrees(),
        };
        TaskPoint {
            zone,
            ..TaskPoint::new(id, target)
        }
    };
    let mut points = vec![point(0, START, None)];
    for (id, &(place, (outer, angle, inner, direction))) in (1..).zip(areas) {
        let zone: Zone = assert_ok!(serde_json::from_value(json!({
            "style": "fixed", "r1Meters": outer * 1000., "a1Degrees": angle, "r2Meters": inner * 1000., "a2Degrees": 0,
            "a12Degrees": (direction + 180.) % 360., "line": false, "distanceToEdge": false,
        })));
        points.push(point(id, place, Some(zone)));
    }
    points.push(point(areas.len() as u32 + 1, FINISH, None));
    Course::of_task(&Task {
        points,
        rules: TaskRules {
            rule_set: RuleSet::Aat,
            ..Default::default()
        },
        ..Default::default()
    })
}

/// Returns a prediction in calm air. Without a height, the time is the distance divided by a constant speed.
fn prediction() -> Prediction {
    let mac_cready = Speed::from_meters_per_second(1.);
    Prediction::new(
        &polar(),
        mac_cready,
        Length::ZERO,
        Length::ZERO,
        Velocity::default(),
    )
}

fn seconds_for(kilometers: f64) -> f64 {
    prediction().time([[0., kilometers * 1000.]])
}

fn moment(glider: Place, kilometers: f64) -> PlanMoment {
    PlanMoment {
        place: position(glider),
        prediction: prediction(),
        available_seconds: seconds_for(kilometers),
    }
}

/// Returns the targets of a glider on the leg to the first area, when it has the time for a way of this length.
fn targets(course: &Course, glider: Place, kilometers: f64) -> Vec<LatLon> {
    let plan = assert_some!(TimePlan::new(course));
    let inputs = PlanInputs {
        previous: position(START),
        entry: None,
        now: moment(glider, kilometers),
        best: None,
    };
    plan.targets(1, &inputs)
}

/// Returns the length of the way through these places in km, without the 5 km in the finish.
fn way(from: LatLon, places: &[LatLon]) -> f64 {
    let places = [&[from], places].concat();
    let legs = places.windows(2).map(|leg| leg[0].distance(leg[1]));
    legs.map(Length::as_kilometers).sum::<f64>() - 5.
}

/// Tasks with one to three areas.
fn tasks() -> [Vec<(Place, ZoneValues)>; 5] {
    [
        vec![(AREA, CYLINDER)],
        vec![(AREA, CYLINDER), (NEXT_AREA, CYLINDER)],
        vec![(AREA, SECTOR), (NEXT_AREA, CYLINDER)],
        vec![(AREA, RING), (NEXT_AREA, SECTOR)],
        vec![(AREA, RING), (NEXT_AREA, SECTOR), ((60., -50.), CYLINDER)],
    ]
}

#[test]
fn the_way_over_the_targets_takes_the_available_time() {
    for areas in tasks() {
        let course = course(&areas);
        let way_for = |kilometers| {
            let targets = targets(&course, START, kilometers);
            assert_eq!(targets.len(), areas.len() + 1);
            for (target, zone) in targets.iter().zip(&course.zones[1..=areas.len()]) {
                assert_le!(assert_some!(zone).distance(*target).as_meters(), 1e-3);
            }
            way(position(START), &targets)
        };
        let (shortest, longest) = (way_for(0.), way_for(1000.));
        assert_gt!(longest - shortest, 50.);
        for part in [0.1, 0.5, 0.9] {
            let kilometers = shortest + (longest - shortest) * part;
            assert_abs_diff_eq!(way_for(kilometers), kilometers, epsilon = 0.1);
        }
    }
}

#[test]
fn the_ends_of_the_range_are_those_of_a_complete_search() {
    for areas in tasks() {
        let course = course(&areas);
        // Places at most 1.4 km apart in the zones
        let places = course.zones[1..].iter().zip(&areas).map(|(zone, area)| {
            let (east, north) = area.0;
            let grid = (-40..=40).flat_map(|x| (-40..=40).map(move |y| (x.into(), y.into())));
            let grid = grid.map(|(x, y): Place| position((east + x, north + y)));
            let zone = assert_some!(zone);
            let inside = grid.filter(|place| zone.contains(*place));
            let edges = zone.edges().into_iter().flatten();
            inside
                .chain(edges)
                .map(EarthVector::from)
                .collect::<Vec<_>>()
        });
        let start = EarthVector::from(position(START));
        let mut ways = vec![(start, 0., 0.)];
        for places in places.chain([vec![position(FINISH).into()]]) {
            let way_to = |to: EarthVector| {
                let legs = ways.iter().map(|&(from, shortest, longest)| {
                    let leg = from.distance(to);
                    (shortest + leg, longest + leg)
                });
                let (shortest, longest) = legs.fold((f64::INFINITY, 0.), |ends, way| {
                    (f64::min(ends.0, way.0), f64::max(ends.1, way.1))
                });
                (to, shortest, longest)
            };
            ways = places.into_iter().map(way_to).collect();
        }
        let (_, shortest, longest) = ways[0];
        let way_for = |kilometers| way(position(START), &targets(&course, START, kilometers));
        assert_abs_diff_eq!(way_for(0.), shortest / 1000. - 5., epsilon = 0.1);
        assert_abs_diff_eq!(way_for(1000.), longest / 1000. - 5., epsilon = 0.1);
    }
}

#[test]
fn a_target_goes_around_the_hole_of_an_area() {
    let ring = (30., 180., 10., 0.);
    let wide_sector = (30., 150., 0., 0.);
    let half_ring = (30., 90., 10., 90.);
    for zone in [ring, wide_sector, half_ring] {
        let course = course(&[(AREA, zone)]);
        let way_for = |kilometers| {
            let target = targets(&course, START, kilometers);
            (target[0], way(position(START), &target))
        };
        let (mut previous, shortest) = way_for(0.);
        let (_, longest) = way_for(1000.);
        for step in 1..100 {
            let kilometers = shortest + (longest - shortest) * f64::from(step) / 100.;
            let (target, way) = way_for(kilometers);
            assert_abs_diff_eq!(way, kilometers, epsilon = 0.1);
            assert_lt!(target.distance(previous).as_kilometers(), 5.);
            previous = target;
        }
    }
}

#[test]
fn all_areas_share_the_available_time() {
    let course = course(&[(AREA, CYLINDER), (NEXT_AREA, CYLINDER)]);
    let [near, far] = [130., 180.].map(|kilometers| targets(&course, START, kilometers));
    for (near, far) in near.iter().zip(&far).take(2) {
        assert_gt!(near.distance(*far).as_kilometers(), 5.);
    }
}

#[test]
fn the_target_is_in_front_of_a_glider_beside_the_direct_way() {
    let course = course(&[(AREA, CYLINDER), (NEXT_AREA, CYLINDER)]);
    let side = |target: LatLon| {
        let (distance, bearing) = position(START).distance_bearing(target);
        distance.as_kilometers() * bearing.sin()
    };
    let target = |glider| targets(&course, glider, 150.)[0];
    let direct = side(target((0., 30.)));
    assert_lt!(side(target((-8., 30.))), direct - 4.);
    assert_gt!(side(target((8., 30.))), direct + 4.);

    // A circle near the start moves the target only a little more than the glider.
    let direct = side(target(START));
    for (east, north) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
        assert_abs_diff_eq!(side(target((east, north))), direct, epsilon = 1.2);
    }
}

#[test]
fn a_target_on_the_direct_way_does_not_jump_from_edge_to_edge() {
    let course = course(&[(AREA, CYLINDER), ((1., 150.), CYLINDER)]);
    // The tracks go to a place on the edge and between two of them.
    for (east, kilometers) in [(0., 0.), (0.3, 0.), (0.87, 0.), (1.2, 0.), (0.87, 230.)] {
        let glider = |step| (east, f64::from(step) / 10.);
        let mut previous = targets(&course, START, kilometers)[0];
        for step in 0..=399 {
            let target = targets(&course, glider(step), kilometers)[0];
            assert_lt!(target.distance(previous).as_kilometers(), 1.5);
            previous = target;
        }
    }
}

/// Returns the first target and the way over all targets in km. The glider is in the first area, where `best` is its best
/// place, with the time that it had there in km.
fn plan_in_area(
    course: &Course,
    (entry, best, glider): (Place, Place, Place),
    (at_best, now): (f64, f64),
) -> (LatLon, f64) {
    let plan = assert_some!(TimePlan::new(course));
    let inputs = PlanInputs {
        previous: position(START),
        entry: Some(position(entry)),
        now: moment(glider, now),
        best: Some(moment(best, at_best)),
    };
    let targets = plan.targets(1, &inputs);
    (targets[0], way(position(glider), &targets))
}

#[test]
fn a_flight_through_an_area_uses_the_available_time() {
    let next_areas = [(NEXT_AREA, CYLINDER)];
    let wide = (25., 180., 0., 0.);
    for (areas, kilometers) in [
        ([(AREA, CYLINDER), next_areas[0]], 130.),
        ([((0., 50.), wide), ((65., 110.), CYLINDER)], 230.),
    ] {
        let course = course(&areas);
        let (_, radius) = (areas[0].0, areas[0].1.0);
        let entry = areas[0].0.1 - radius;
        for step in 1..=200 {
            let north = entry + f64::from(step) / 10.;
            let glider = (0., north);
            let available = kilometers - north + entry;
            let places = ((0., entry), glider, glider);
            let (_, way) = plan_in_area(&course, places, (available, available));
            assert_abs_diff_eq!(way, available, epsilon = 0.2);
        }
    }
}

#[test]
fn a_target_does_not_move_away_from_a_glider_that_flies_to_it() {
    let course = course(&[(AREA, CYLINDER), (NEXT_AREA, CYLINDER)]);
    let entry = (0., 40.);
    let place = |target: LatLon| {
        let (distance, bearing) = position(START).distance_bearing(target);
        let (sin, cos) = bearing.sin_cos();
        [sin, cos].map(|part| part * distance.as_kilometers())
    };
    let target_at = |glider, available| {
        plan_in_area(&course, (entry, glider, glider), (available, available)).0
    };
    let first = target_at(entry, 130.);
    let [east, north] = place(first);
    let distance = east.hypot(north - entry.1);
    assert_gt!(distance, 10.);
    for step in 0..=20 {
        let way = distance * f64::from(step) / 20.;
        let glider = (
            east * way / distance,
            entry.1 + (north - entry.1) * way / distance,
        );
        let deviation = target_at(glider, 130. - way).distance(first);
        assert_lt!(deviation.as_kilometers(), 0.2, "{way}");
    }
}

#[test]
fn a_target_goes_back_to_the_best_place_only_without_time_for_a_better_one() {
    let course = course(&[(AREA, CYLINDER)]);
    let plan = assert_some!(TimePlan::new(&course));
    let best = (7.9, 76.2);
    for kilometers in [77.3, 77.] {
        let inputs = PlanInputs {
            previous: position((-55.9, 79.4)),
            entry: Some(position((-12., 76.))),
            now: moment((9.6, 70.4), kilometers),
            best: Some(moment(best, 81.7)),
        };
        let target = plan.targets(1, &inputs)[0];
        assert_gt!(target.distance(position(best)).as_kilometers(), 5.);
    }
}

#[test]
fn the_shortest_route_needs_no_way_in_an_area_around_the_glider() {
    // The second area contains the start, the first area, and the finish.
    let course = course(&[
        ((0., 40.), (10., 180., 0., 0.)),
        ((0., 10.), (45., 180., 0., 0.)),
    ]);
    let shortest = way(position(START), &targets(&course, START, 0.));
    let direct = 30.
        + position((0., 30.))
            .distance(position(FINISH))
            .as_kilometers()
        - 5.;
    assert_abs_diff_eq!(shortest, direct, epsilon = 0.2);
    let longer = way(position(START), &targets(&course, START, 70.));
    assert_abs_diff_eq!(longer, 70., epsilon = 0.1);
}

#[test]
fn a_target_stays_at_the_best_place_when_the_plan_reached_it() {
    let course = course(&[(AREA, CYLINDER), (NEXT_AREA, CYLINDER)]);
    let turn = (-3., 60.);
    // The way that the glider can fly after the turn, and the present one
    let target = |at_turn, now| {
        let places = ((0., 40.), turn, (15., 50.));
        plan_in_area(&course, places, (at_turn, now))
    };
    let is_at_turn = |place: LatLon| place.distance(position(turn)).as_meters() < 1.;

    // At the turn, the plan had time for a shorter way than over the turn. A gain of time then changes only the next area.
    let ((place, short), (later, long)) = (target(80., 100.), target(80., 150.));
    assert!(is_at_turn(place) && is_at_turn(later));
    assert_ge!(long, short + 10.);
    // The glider turned before the target. The turn counts only when the time is over.
    assert!(!is_at_turn(target(140., 150.).0));
    assert!(is_at_turn(target(140., 90.).0));
}

#[test]
fn the_way_after_the_turn_is_the_shortest_one_without_time() {
    let course = course(&[((0., 80.), CYLINDER), ((5., 100.), CYLINDER)]);
    // The turn is in the second area too, so the direct way to the finish is the shortest one.
    let turn = (0., 95.);
    let (target, way) = plan_in_area(&course, ((0., 60.), turn, turn), (0., 0.));
    assert_eq!(target, position(turn));
    let direct = position(turn).distance(position(FINISH)).as_kilometers();
    assert_abs_diff_eq!(way, direct - 5., epsilon = 0.1);
}

#[test]
fn a_target_far_beside_the_glider_does_not_go_back_to_the_best_place() {
    let area = ((-23.674, 24.67), (7.371, 180., 0., 0.));
    let course = course(&[area]);
    let entry = (-16.357, 25.082);
    for step in 0..100 {
        let available = 51. + f64::from(step) / 20.;
        let places = (entry, entry, (0.272, 36.12));
        let (target, _) = plan_in_area(&course, places, (1000., available));
        assert_gt!(target.distance(position(entry)).as_meters(), 1.);
    }
}

#[test]
fn an_area_without_an_outer_limit_keeps_its_center_until_a_better_place() {
    let mut course = course(&[(AREA, SECTOR), (NEXT_AREA, CYLINDER)]);
    let Some(PlacedZone::Sector(sector)) = &mut course.zones[1] else {
        panic!("the area should have a sector");
    };
    sector.outer_radius = None;
    let targets = targets(&course, START, 160.);
    assert_eq!(targets[0], assert_some!(course.centers[1]));
    assert_abs_diff_eq!(way(position(START), &targets), 160., epsilon = 0.1);

    let target = |entry, glider| plan_in_area(&course, (entry, glider, glider), (90., 90.)).0;
    let behind = (0., 80.);
    assert_eq!(target(AREA, behind), position(behind));
    // This place gives a shorter task distance than the center.
    assert_eq!(
        target((20., 45.), (10., 45.)),
        assert_some!(course.centers[1])
    );
}
