use super::super::*;
use super::flight::Flight;
use super::flight_state::UTC;
use super::support::*;
use crate::{
    MacCready, NavigationTarget, PredictedFinish, RuleSet, SetMacCready, TaskCommand, TaskPoint,
    TaskPointElevation, TaskRules, Tick,
};
use approx::assert_abs_diff_eq;
use claims::{assert_gt, assert_none, assert_ok, assert_some, assert_some_eq};
use serde_json::json;
use updraft_geo::LatLon;
use updraft_units::{Angle, Length, Speed};

/// A place in km to the east and to the north of the airfield, where each [`Flight`] begins.
type Place = (f64, f64);

/// A task whose last leg goes back to the south.
const PLACES: [Place; 3] = [(0., 2.), (0., 100.), (10., 50.)];

const MAC_CREADY: f64 = 1.5;
const MINIMUM_MINUTES: u16 = 45;

fn position((east, north): Place) -> LatLon {
    let airfield = LatLon::from_degrees(50., 6.);
    let bearing = Angle::from_radians(east.atan2(north));
    airfield.destination(bearing, Length::from_kilometers(east.hypot(north)))
}

/// Returns a core with a task over these places. Each point has an elevation of 0 m.
fn core_with_task(rule_set: RuleSet, places: &[Place]) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let points = (0..).zip(places).map(|(id, place)| {
        let position = position(*place);
        let target = NavigationTarget::Waypoint {
            name: format!("Point {id}"),
            latitude_degrees: position.latitude().as_degrees(),
            longitude_degrees: position.longitude().as_degrees(),
            elevation_meters: Some(0.),
        };
        TaskPoint::new(id, target)
    });
    let points = points.collect();
    let rules = TaskRules {
        rule_set,
        minimum_minutes: assert_ok!(serde_json::from_value(json!(MINIMUM_MINUTES))),
        ..Default::default()
    };
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    set_mac_cready(&mut core, MAC_CREADY);
    core
}

fn set_mac_cready(core: &mut Core, meters_per_second: f64) {
    let mac_cready = assert_ok!(MacCready::try_from(meters_per_second));
    core.apply(SetMacCready { mac_cready }, at(0));
}

/// Returns a flight over the start line with an accepted start. The glider flies to the second point.
fn flight_after_the_start(rule_set: RuleSet) -> Flight {
    let mut flight = Flight::parked(core_with_task(rule_set, &PLACES));
    flight.take_off();
    flight.fly(100, 28., 0.);
    change_task(&mut flight.core, TaskCommand::AcceptStart, at(0));
    flight
}

#[track_caller]
fn finish(core: &Core) -> PredictedFinish {
    assert_some!(core.task_values().predicted_finish)
}

/// Returns the seconds from the last fix to the predicted finish.
#[track_caller]
fn seconds_left(flight: &Flight) -> f64 {
    let finish = finish(&flight.core);
    (finish.time.unix_milliseconds - flight.last_utc()) as f64 / 1000.
}

/// Returns the seconds for a way without wind. The glider first climbs to the arrival altitude of 200 m, or needs
/// fewer climbs because it is higher.
fn expected_seconds(core: &Core, meters: f64, altitude: f64) -> f64 {
    let polar = assert_some!(core.glide_polar);
    let speed = polar.cross_country_speed(Speed::from_meters_per_second(MAC_CREADY));
    meters / speed.as_meters_per_second() + (200. - altitude) / MAC_CREADY
}

#[track_caller]
fn altitude(core: &Core) -> f64 {
    let derived = assert_some!(instruments(core).derived);
    assert_some!(derived.altitude).altitude_msl_meters
}

#[test]
fn the_finish_before_the_start_is_for_a_start_now() {
    let mut flight = Flight::parked(core_with_task(RuleSet::Racing, &PLACES));
    let distance = assert_some!(flight.core.task_values().distance_meters);
    // On the ground, the altitude does not count.
    let expected = expected_seconds(&flight.core, distance, 200.);
    assert_abs_diff_eq!(seconds_left(&flight), expected, epsilon = 30.);
    let before = finish(&flight.core);
    flight.park(60);
    let after = finish(&flight.core);
    assert_eq!(
        after.time.unix_milliseconds - before.time.unix_milliseconds,
        60_000
    );
    assert_eq!(after.duration_seconds, before.duration_seconds);

    flight.take_off();
    let expected = expected_seconds(&flight.core, distance, altitude(&flight.core));
    assert_abs_diff_eq!(seconds_left(&flight), expected, epsilon = 30.);
    let duration = assert_some!(finish(&flight.core).duration_seconds);
    assert_abs_diff_eq!(f64::from(duration), seconds_left(&flight), epsilon = 0.5);
}

#[test]
fn the_finish_on_the_task_ends_where_the_remaining_distance_ends() {
    // The distances of a racing task end 5 km before the center of the finish, and those of a DMSt task end there.
    for rule_set in [RuleSet::Racing, RuleSet::Dmst] {
        let mut flight = flight_after_the_start(rule_set);
        for id in [1, 2] {
            change_task(&mut flight.core, TaskCommand::MakeNext { id }, at(0));
            let values = flight.core.task_values();
            let remaining = assert_some!(values.remaining_distance).meters;
            let expected = expected_seconds(&flight.core, remaining, altitude(&flight.core));
            assert_abs_diff_eq!(seconds_left(&flight), expected, epsilon = 30.);

            let start = assert_some!(values.last_start);
            let finish = finish(&flight.core);
            let duration = finish.time.unix_milliseconds - start.unix_milliseconds;
            let seconds = f64::from(assert_some!(finish.duration_seconds));
            assert_abs_diff_eq!(seconds, duration as f64 / 1000., epsilon = 0.5);
        }
    }
}

#[test]
fn the_finish_depends_on_the_wind_along_and_across_each_leg() {
    // The wind blows to the northwest with 5 m/s.
    for (to_place, tailwind, crosswind) in [
        ((-36., 48.), 5., 0.),
        ((36., -48.), -5., 0.),
        ((48., 36.), 0., 5.),
    ] {
        let mut core = core_with_task(RuleSet::Racing, &[(0., 0.), to_place]);
        restore_wind(&mut core, UTC - 1_000);
        let flight = Flight::parked(core);
        let distance = assert_some!(flight.core.task_values().distance_meters);
        let air_speed = distance / expected_seconds(&flight.core, distance, 200.);
        let along: f64 = air_speed * air_speed - crosswind * crosswind;
        let expected = distance / (along.sqrt() + tailwind);
        assert_abs_diff_eq!(seconds_left(&flight), expected, epsilon = 30.);
    }
}

#[test]
fn the_finish_of_an_aat_is_the_time_reserve_after_the_minimum_time() {
    let expected = u32::from(MINIMUM_MINUTES) * 60 + 8 * 60;
    // On long legs, the distances on the flat map of the time plan are some meters shorter than the remaining distance.
    // Without this error, the plan ends some milliseconds before the available time.
    let places = [(0., 2.), (0., 25.), (20., 15.), (5., 0.)];
    let mut flight = Flight::parked(core_with_task(RuleSet::Aat, &places));
    assert_some_eq!(finish(&flight.core).duration_seconds, expected);
    flight.take_off();
    flight.fly(100, 28., 0.);
    assert_some_eq!(finish(&flight.core).duration_seconds, expected);
    change_task(&mut flight.core, TaskCommand::AcceptStart, at(0));
    for _ in 0..50 {
        flight.fly(7, 31.3, 0.7);
        assert_some_eq!(finish(&flight.core).duration_seconds, expected);
    }
}

#[test]
fn a_finish_without_a_start_has_no_duration() {
    let mut flight = Flight::parked(core_with_task(RuleSet::Racing, &PLACES));
    flight.take_off();
    change_task(&mut flight.core, TaskCommand::MakeNext { id: 1 }, at(0));
    assert_none!(finish(&flight.core).duration_seconds);
    assert_gt!(seconds_left(&flight), 3600.);
}

#[test]
fn a_stale_finish_does_not_change() {
    for rule_set in [RuleSet::Racing, RuleSet::Aat] {
        let mut flight = flight_after_the_start(rule_set);
        let before = finish(&flight.core);
        assert!(!before.stale);
        flight.core.apply(Tick, at(1_000_000));
        let stale = PredictedFinish {
            stale: true,
            ..before
        };
        assert_eq!(finish(&flight.core), stale);
    }
}

#[test]
fn there_is_no_predicted_finish_without_a_position() {
    let core = core_with_task(RuleSet::Racing, &PLACES);
    assert_none!(core.task_values().predicted_finish);
    // The position before the restart is known, but it is not the present one.
    let mut flight = flight_after_the_start(RuleSet::Racing);
    finish(&flight.core);
    flight.restart(10);
    set_mac_cready(&mut flight.core, MAC_CREADY);
    assert_none!(flight.core.task_values().predicted_finish);
    flight.fly(1, 28., 0.);
    finish(&flight.core);
}

#[test]
fn there_is_no_predicted_finish_without_a_polar_or_a_climb_rate() {
    for rule_set in [RuleSet::Racing, RuleSet::Aat] {
        let mut flight = flight_after_the_start(rule_set);
        set_mac_cready(&mut flight.core, 0.);
        assert_none!(flight.core.task_values().predicted_finish);
        set_mac_cready(&mut flight.core, MAC_CREADY);
        finish(&flight.core);
        flight.core.glide_polar = None;
        assert_none!(flight.core.task_values().predicted_finish);
    }
}

#[test]
fn there_is_no_predicted_finish_without_the_elevation_of_the_finish() {
    let latitude_degrees = 50.5;
    let longitude_degrees = 6.;
    for (rule_set, before_the_start) in [
        (RuleSet::Racing, true),
        (RuleSet::Racing, false),
        (RuleSet::Aat, false),
    ] {
        let mut flight = flight_after_the_start(rule_set);
        let task = flight.core.task.route();
        let (mut points, mut rules) = (task.points.clone(), task.rules);
        points[2].target = NavigationTarget::MapPosition {
            latitude_degrees,
            longitude_degrees,
        };
        let edit = TaskCommand::Edit {
            points: points.clone(),
            rules,
        };
        change_task(&mut flight.core, edit, at(0));
        if before_the_start {
            change_task(&mut flight.core, TaskCommand::MakeNext { id: 0 }, at(0));
        }
        assert_none!(flight.core.task_values().predicted_finish);

        // A minimum finish height takes the place of the elevation.
        rules.minimum_finish_height_meters = assert_ok!(serde_json::from_value(json!(300.)));
        let edit = TaskCommand::Edit { points, rules };
        change_task(&mut flight.core, edit, at(0));
        finish(&flight.core);
        let points = flight.core.task.route().points.clone();
        rules.minimum_finish_height_meters = None;
        let edit = TaskCommand::Edit { points, rules };
        change_task(&mut flight.core, edit, at(0));
        assert_none!(flight.core.task_values().predicted_finish);
        let elevation = TaskPointElevation {
            id: 2,
            position: crate::LatLon {
                latitude_degrees,
                longitude_degrees,
            },
            meters: Some(100.),
        };
        flight.core.apply(elevation, at(0));
        finish(&flight.core);
    }
}

#[test]
fn there_is_no_predicted_finish_without_an_altitude() {
    let mut core = core_with_task(RuleSet::Racing, &PLACES);
    let without_altitude = Fix {
        altitude_ellipsoid: None,
        fix_time: Some(UtcInstant::from_unix_milliseconds(1_000)),
        ..fix(50., 6.)
    };
    core.apply(crate::InternalGps::new(without_altitude), at(1_000));
    let values = core.task_values();
    assert_some!(values.remaining_distance);
    assert_none!(values.predicted_finish);
}

#[test]
fn a_finish_after_24_hours_is_not_shown() {
    let day = 24. * 60. * 60.;
    let mut flight = flight_after_the_start(RuleSet::Racing);
    // The glider first climbs to the minimum finish height.
    let mut set_minimum_finish_height = |meters: f64| {
        let task = flight.core.task.route();
        let (points, mut rules) = (task.points.clone(), task.rules);
        rules.minimum_finish_height_meters = assert_ok!(serde_json::from_value(json!(meters)));
        change_task(&mut flight.core, TaskCommand::Edit { points, rules }, at(0));
    };
    set_minimum_finish_height(5000.);
    set_mac_cready(&mut flight.core, 0.1);
    let too_late = flight.core.task_values().predicted_finish;
    set_mac_cready(&mut flight.core, 0.3);
    let seconds = seconds_left(&flight);
    assert!(seconds < day, "{seconds}");
    assert_none!(too_late);
}

#[test]
fn there_is_no_predicted_finish_on_the_ground_after_the_start() {
    let mut flight = flight_after_the_start(RuleSet::Racing);
    finish(&flight.core);
    flight.land(120);
    assert_none!(flight.core.task_values().predicted_finish);
    assert_some!(flight.core.task_values().timing);
    // The next start can begin a new attempt.
    change_task(&mut flight.core, TaskCommand::MakeNext { id: 0 }, at(0));
    finish(&flight.core);
}

#[test]
fn there_is_no_predicted_finish_after_the_finish() {
    // The glider flies to the north through the finish cylinder.
    let places = [(0., 2.), (0., 12.)];
    let mut flight = Flight::parked(core_with_task(RuleSet::Racing, &places));
    flight.take_off();
    flight.fly(100, 28., 0.);
    change_task(&mut flight.core, TaskCommand::AcceptStart, at(0));
    finish(&flight.core);
    flight.fly(200, 28., 0.);
    assert_none!(flight.core.task.target());
    assert_none!(flight.core.task_values().predicted_finish);
    change_task(&mut flight.core, TaskCommand::MakeNext { id: 1 }, at(0));
    assert_none!(flight.core.task_values().predicted_finish);
}
