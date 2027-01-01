use super::super::*;
use super::support::*;
use crate::{
    ChangeAircraft, ChangePilot, InternalGps, NavigationElevation, NavigationTarget, PilotChange,
    PinTarget, PinnedTargetElevation, RestoreValuesOfTheDay, RuleSet, SelectAircraft,
    SetNavigationTarget, StartNewFlight, TaskCommand, TaskPoint, TaskPointElevation, TaskRules,
};
use approx::assert_abs_diff_eq;
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};
use serde_json::{Value, json};
use updraft_geo::LatLon;
use updraft_units::Length;
use uuid::Uuid;

const PILOT: PilotId = PilotId(Uuid::from_u128(1));
const LS_8: Uuid = Uuid::from_u128(2);
const SPAN_18M: Uuid = Uuid::from_u128(3);
const ASK_21: Uuid = Uuid::from_u128(4);

/// Returns a core with an active LS 8 and an ASK 21 that flies to a pinned waypoint.
///
/// MC is not zero, because the mass does not change the best glide ratio.
fn core() -> Core {
    let profiles = json!({
        "activeAircraftId": LS_8,
        "activeConfigurationId": LS_8,
        "aircraft": [
            {
                "id": LS_8,
                "registration": "D-1111",
                "presetId": "ls-8",
                "configurations": [
                    { "id": LS_8, "presetConfigurationId": "15m", "emptyMass": 262.5 },
                    { "id": SPAN_18M, "presetConfigurationId": "18m", "emptyMass": 270. },
                ],
            },
            {
                "id": ASK_21,
                "registration": "D-2222",
                "presetId": "ask-21",
                "configurations": [{ "id": ASK_21, "presetConfigurationId": "default" }],
            },
        ],
    });
    let mut core = Core::with_stored_state(
        SettingsSnapshot::default(),
        assert_ok!(serde_json::from_value(profiles)),
        Pilots::new_installation(PILOT),
        TrafficRecords::default(),
        AirspaceState::none_at_startup(),
    );
    let target = NavigationTarget::Waypoint {
        name: "Home".into(),
        latitude_degrees: 50.1,
        longitude_degrees: 6.,
        elevation_meters: Some(0.),
    };
    assert_ok!(core.apply(PinTarget(target.clone()), at(0)).response);
    let navigate = SetNavigationTarget(Some(target));
    assert_ok!(core.apply(navigate, at(0)).response);
    core.apply(set_mac_cready(1.), at(0));
    core.apply(InternalGps::new(fix(50., 6.)), at(0));
    core
}

fn set_mac_cready(meters_per_second: f64) -> SetMacCready {
    SetMacCready {
        mac_cready: assert_ok!(meters_per_second.try_into()),
    }
}

/// Returns the height above the arrival reserve at the waypoint, in meters.
#[track_caller]
fn arrival_margin(core: &Core) -> f64 {
    let navigation = assert_some!(core.navigation());
    assert_eq!(core.pinned_targets()[0].navigation, navigation);
    assert_some!(navigation.arrival).margin_meters
}

/// Applies an input to a new core. Returns the changed arrival margin, in meters.
#[track_caller]
fn margin_after(input: impl Input) -> f64 {
    let mut core = core();
    let before = arrival_margin(&core);
    let effects = core.apply(input, at(0)).effects;
    let after = arrival_margin(&core);
    assert_ne!(after, before);
    for topic in [
        Topic::Navigation(core.navigation()),
        Topic::PinnedTargets(core.pinned_targets()),
    ] {
        assert!(effects.contains(&Effect::emit(topic)));
    }
    after
}

fn select(aircraft: Uuid, configuration: Uuid) -> SelectAircraft {
    SelectAircraft {
        aircraft_id: AircraftId(aircraft),
        configuration_id: AircraftConfigurationId(configuration),
    }
}

fn change_aircraft(change: Value) -> ChangeAircraft {
    ChangeAircraft {
        aircraft_id: AircraftId(LS_8),
        change: assert_ok!(serde_json::from_value(change)),
    }
}

#[test]
fn each_input_of_the_glide_performance_changes_the_arrival_height() {
    let polar = json!({
        "type": "polar",
        "configurationId": LS_8,
        "polar": {
            "points": [
                { "speedMetersPerSecond": 25., "sinkMetersPerSecond": 0.8 },
                { "speedMetersPerSecond": 35., "sinkMetersPerSecond": 1.3 },
                { "speedMetersPerSecond": 45., "sinkMetersPerSecond": 2.6 },
            ],
            "referenceMassKilograms": 333.,
        },
    });
    let empty_mass = json!({ "type": "emptyMass", "configurationId": LS_8, "emptyMass": 300. });
    let mass = assert_ok!(110_f64.try_into());
    let pilot = ChangePilot {
        pilot_id: PILOT,
        change: PilotChange::Mass { mass },
    };
    let baggage = json!({ "type": "baggage", "baggage": 20. });
    let load = ChangeLoad {
        aircraft_id: AircraftId(LS_8),
        change: assert_ok!(serde_json::from_value(baggage)),
    };
    let tank = SetTankWater {
        tank: "Wing".into(),
        amount: assert_ok!(50_f64.try_into()),
    };
    let bugs = SetBugs {
        bugs: assert_ok!(10_f64.try_into()),
    };
    let margins = [
        ("no change", arrival_margin(&core())),
        ("aircraft", margin_after(select(ASK_21, ASK_21))),
        ("configuration", margin_after(select(LS_8, SPAN_18M))),
        ("polar", margin_after(change_aircraft(polar))),
        ("empty mass", margin_after(change_aircraft(empty_mass))),
        ("pilot", margin_after(pilot)),
        ("load", margin_after(load)),
        ("water", margin_after(fill(100.))),
        ("tank", margin_after(tank)),
        ("bugs", margin_after(bugs)),
        ("MacCready", margin_after(set_mac_cready(2.))),
    ];
    let margins = margins.map(|(input, margin)| format!("{input}: {margin:.1} m"));
    insta::assert_snapshot!(margins.join("\n"), @r"
    no change: -290.4 m
    aircraft: -372.2 m
    configuration: -268.4 m
    polar: -368.2 m
    empty mass: -287.7 m
    pilot: -288.6 m
    load: -288.9 m
    water: -284.3 m
    tank: -287.1 m
    bugs: -316.8 m
    MacCready: -352.2 m
    ");
}

#[test]
fn water_dump_changes_the_arrival_height() {
    let mut core = core();
    core.apply(fill(100.), at(0));
    let full = arrival_margin(&core);
    core.apply(SetWaterDump { running: true }, at(0));
    core.apply(Tick, at(1_000));
    let dumped = arrival_margin(&core);
    assert_ne!(dumped, full);

    let remaining = core.glide_performance.water.total();
    assert_eq!(dumped, margin_after(fill(remaining)));
}

#[test]
fn restored_values_of_the_day_change_the_arrival_height() {
    let utc = UtcInstant::from_unix_milliseconds(1_767_268_800_000);
    let mut before = core();
    set_values_of_the_day(&mut before);
    let effects = before.apply(UtcTick::new(utc), at(0)).effects;
    let values = assert_some!(effects.into_iter().find_map(|effect| match effect {
        Effect::PersistValuesOfTheDay(values) => Some(values),
        _ => None,
    }));

    let margin = margin_after(RestoreValuesOfTheDay { values, utc });
    assert_eq!(margin, arrival_margin(&before));
}

#[test]
fn new_flight_resets_the_arrival_height() {
    // The start value is the default
    let expected = core();

    let mut core = core();
    set_values_of_the_day(&mut core);
    assert_ne!(arrival_margin(&core), arrival_margin(&expected));

    core.apply(StartNewFlight, at(0));
    core.apply(InternalGps::new(fix(50., 6.)), at(1_000));
    assert_eq!(arrival_margin(&core), arrival_margin(&expected));
}

/// Returns the arrival margin of the task and of its pin, in meters.
#[track_caller]
fn task_margin(core: &Core) -> Option<f64> {
    let navigation = assert_some!(core.navigation());
    assert_eq!(navigation.target, NavigationTarget::Task);
    let pins = core.pinned_targets();
    assert_eq!(assert_some!(pins.last()).navigation, navigation);
    navigation.arrival.map(|arrival| arrival.margin_meters)
}

#[test]
fn free_point_has_an_arrival_height_with_its_first_elevation() {
    let position = |latitude_degrees| crate::LatLon {
        latitude_degrees,
        longitude_degrees: 6.,
    };
    let free_point = |id, latitude_degrees| {
        let target = NavigationTarget::MapPosition {
            latitude_degrees,
            longitude_degrees: 6.,
        };
        TaskPoint::new(id, target)
    };
    let elevation = |id, latitude, meters| TaskPointElevation {
        id,
        position: position(latitude),
        meters,
    };
    let mut core = core();
    assert_ok!(
        core.apply(PinTarget(NavigationTarget::Task), at(0))
            .response
    );
    let points = vec![free_point(0, 50.1), free_point(1, 50.2)];
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    change_task(&mut core, TaskCommand::Select { id: 0 }, at(0));
    assert_none!(task_margin(&core));

    for ignored in [
        elevation(0, 50.2, Some(100.)),
        elevation(1, 50.1, Some(100.)),
        elevation(2, 50.1, Some(100.)),
        elevation(0, 50.1, None),
        elevation(0, 50.1, Some(f64::NAN)),
    ] {
        assert_eq!(core.apply(ignored, at(0)).effects, []);
    }

    // The waypoint of `core()` is at the same position with an elevation of 0 m.
    let waypoint_margin = assert_some!(core.pinned_targets()[0].navigation.arrival).margin_meters;
    let effects = core.apply(elevation(0, 50.1, Some(100.)), at(0)).effects;
    let task = Box::new(core.task.snapshot());
    assert!(effects.contains(&Effect::emit(Topic::Task(task))));
    assert_some_eq!(task_margin(&core), waypoint_margin - 100.);

    let later = core.apply(elevation(0, 50.1, Some(200.)), at(0));
    assert_eq!(later.effects, []);
    // The undo steps of the task editor can have a point from before its elevation.
    let points = vec![free_point(1, 50.2), free_point(0, 50.1)];
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    change_task(&mut core, TaskCommand::Select { id: 0 }, at(0));
    assert_some_eq!(task_margin(&core), waypoint_margin - 100.);

    let copy = core.apply(crate::RestartWithSetup, at(0)).response;
    assert_eq!(copy.task.route(), core.task.route());

    change_task(&mut core, TaskCommand::Select { id: 1 }, at(0));
    assert_none!(task_margin(&core));
}

/// Returns a core that flies to a task point and has a pin at the same waypoint, with an elevation
/// of 0 m.
fn core_with_task() -> Core {
    let mut core = core();
    let home = assert_some!(core.navigation_target.clone());
    let finish = NavigationTarget::MapPosition {
        latitude_degrees: 50.2,
        longitude_degrees: 6.,
    };
    let points = vec![TaskPoint::new(0, home), TaskPoint::new(1, finish)];
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    core
}

/// Reports the terrain elevation at the waypoint for each of its uses.
fn set_waypoint_terrain(core: &mut Core, meters: Option<f64>) {
    let position = crate::LatLon {
        latitude_degrees: 50.1,
        longitude_degrees: 6.,
    };
    core.apply(NavigationElevation { position, meters }, at(0));
    let pin = PinnedTargetElevation {
        id: 0,
        position,
        meters,
    };
    core.apply(pin, at(0));
    let point = TaskPointElevation {
        id: 0,
        position,
        meters,
    };
    core.apply(point, at(0));
}

#[test]
fn waypoint_targets_with_an_unknown_elevation_follow_the_terrain() {
    let mut core = core_with_task();
    let margin = arrival_margin(&core);

    // The last value is the terrain elevation after the removal of the file.
    for (terrain, elevation) in [(Some(100.), 100.), (Some(150.), 150.), (None, 0.)] {
        set_waypoint_terrain(&mut core, terrain);

        assert_abs_diff_eq!(arrival_margin(&core), margin - elevation, epsilon = 1e-9);
        let task = assert_some!(core.task_navigation().arrival);
        assert_eq!(task.margin_meters, arrival_margin(&core));
    }
    assert_none!(core.task.route().points[0].elevation_meters);
}

#[test]
fn waypoint_target_without_an_elevation_has_an_arrival_only_with_terrain() {
    let mut core = core_with_task();
    let margin = arrival_margin(&core);
    let target = NavigationTarget::Waypoint {
        name: "Home".into(),
        latitude_degrees: 50.1,
        longitude_degrees: 6.,
        elevation_meters: None,
    };
    let navigate = SetNavigationTarget(Some(target));
    assert_ok!(core.apply(navigate, at(0)).response);
    assert_none!(assert_some!(core.navigation()).arrival);

    // Terrain of at most 20 m does not replace an elevation of 0 m, but it replaces a missing one.
    set_waypoint_terrain(&mut core, Some(10.));
    let arrival = assert_some!(assert_some!(core.navigation()).arrival);
    assert_abs_diff_eq!(arrival.margin_meters, margin - 10., epsilon = 1e-9);

    set_waypoint_terrain(&mut core, None);
    assert_none!(assert_some!(core.navigation()).arrival);
}

#[test]
fn target_at_the_same_position_keeps_the_terrain_elevation() {
    let mut core = core_with_task();
    set_waypoint_terrain(&mut core, Some(100.));
    let margin = assert_some!(assert_some!(core.navigation()).arrival);

    // The same airfield from another file. The shell looks up the terrain only at new positions.
    let target = NavigationTarget::Waypoint {
        name: "Home Airfield".into(),
        latitude_degrees: 50.1,
        longitude_degrees: 6.,
        elevation_meters: Some(0.),
    };
    assert_ok!(
        core.apply(SetNavigationTarget(Some(target)), at(0))
            .response
    );

    assert_some_eq!(assert_some!(core.navigation()).arrival, margin);
}

fn task_waypoint(id: u32, latitude_degrees: f64, elevation_meters: f64) -> TaskPoint {
    let target = NavigationTarget::Waypoint {
        name: format!("Point {id}"),
        latitude_degrees,
        longitude_degrees: 6. + f64::from(id) / 10.,
        elevation_meters: Some(elevation_meters),
    };
    TaskPoint::new(id, target)
}

/// Returns a core with a wind, an altitude, and a task from 50.1° N, 6.0° E over 50.2° N, 6.1° E to
/// 49.9° N, 6.2° E. The first turnpoint is the next point, and the task is the navigation target.
fn core_on_task(rule_set: RuleSet) -> Core {
    let mut core = core();
    restore_wind(&mut core, 1_767_268_800_000);
    let points = vec![
        task_waypoint(0, 50.1, 300.),
        task_waypoint(1, 50.2, 700.),
        task_waypoint(2, 49.9, 150.),
    ];
    let rules = TaskRules {
        rule_set,
        ..TaskRules::default()
    };
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    change_task(&mut core, TaskCommand::Select { id: 1 }, at(0));
    core.apply(InternalGps::new(fix(50., 6.)), at(1_000));
    core
}

#[test]
fn arrival_height_of_the_task_is_a_glide_along_all_remaining_legs() {
    let places = [(50., 6.), (50.2, 6.1), (49.9, 6.2)];
    let [glider, turnpoint, finish] = places.map(|(lat, lon)| LatLon::from_degrees(lat, lon));
    let legs = [
        glider.distance_bearing(turnpoint),
        turnpoint.distance_bearing(finish),
    ];
    let elevation = Length::from_meters(150.);
    // The distances of a racing task and of an AAT end at the edge of the finish, and those of a DMSt task at its
    // center.
    for rule_set in [RuleSet::Racing, RuleSet::Aat, RuleSet::Dmst] {
        let mut core = core_on_task(rule_set);
        let snapshot = core.glide_snapshot();
        assert_some!(assert_some!(snapshot.instruments.derived.as_ref()).wind);
        let expected = assert_some!(snapshot.arrival_after(legs, elevation, None));
        let arrival = assert_some!(core.task_values().arrival);
        let expected = expected.margin.as_meters();
        assert_abs_diff_eq!(arrival.margin_meters, expected, epsilon = 1e-9);
        assert!(!arrival.stale);

        change_task(&mut core, TaskCommand::Select { id: 2 }, at(1_000));
        let target_bar = assert_some!(core.navigation()).arrival;
        assert_eq!(core.task_values().arrival, target_bar);
        assert_some!(target_bar);
    }
}

#[test]
fn arrival_height_of_the_task_uses_the_elevation_of_the_finish_and_the_reserve() {
    let mut core = core_on_task(RuleSet::Racing);
    let margin = |core: &Core| Some(core.task_values().arrival?.margin_meters);
    let before = assert_some!(margin(&core));

    let mut points = core.task.route().points.clone();
    points[2].target = NavigationTarget::MapPosition {
        latitude_degrees: 49.9,
        longitude_degrees: 6.2,
    };
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(1_000));
    assert_none!(margin(&core));
    let elevation = TaskPointElevation {
        id: 2,
        position: crate::LatLon {
            latitude_degrees: 49.9,
            longitude_degrees: 6.2,
        },
        meters: Some(250.),
    };
    let effects = core.apply(elevation, at(1_000)).effects;
    assert!(effects.contains(&Effect::emit(Topic::TaskValues(core.task_values()))));
    let higher_finish = assert_some!(margin(&core));
    assert_abs_diff_eq!(higher_finish, before - 100., epsilon = 1e-9);

    core.settings.arrival_reserve = assert_ok!(crate::ArrivalReserve::try_from(300.));
    let higher_reserve = assert_some!(margin(&core));
    assert_abs_diff_eq!(higher_reserve, before - 200., epsilon = 1e-9);
}

/// Sets the minimum finish height of the task in meters above MSL.
fn set_minimum_finish_height(core: &mut Core, meters: f64) {
    let route = core.task.route();
    let points = route.points.clone();
    let rules = TaskRules {
        minimum_finish_height_meters: assert_ok!(serde_json::from_value(json!(meters))),
        ..route.rules
    };
    change_task(core, TaskCommand::Edit { points, rules }, at(1_000));
}

#[test]
fn arrival_height_above_the_minimum_ends_where_the_distances_end() {
    let places = [(50., 6.), (50.2, 6.1), (49.9, 6.2)];
    let [glider, turnpoint, finish] = places.map(|(lat, lon)| LatLon::from_degrees(lat, lon));
    let to_turnpoint = glider.distance_bearing(turnpoint);
    // A racing task ends at the edge of its finish cylinder of 5 km, and a DMSt task at the center.
    for (rule_set, radius) in [(RuleSet::Racing, 5.), (RuleSet::Dmst, 0.)] {
        let to_finish = |from: LatLon| {
            let (distance, bearing) = from.distance_bearing(finish);
            (distance - Length::from_kilometers(radius), bearing)
        };
        let mut core = core_on_task(rule_set);
        change_task(&mut core, TaskCommand::Select { id: 2 }, at(1_000));
        let target_bar = assert_some!(core.navigation()).arrival;
        set_minimum_finish_height(&mut core, 550.);
        let snapshot = core.glide_snapshot();
        let assert_arrival = |core: &Core, legs: &[_]| {
            let elevation = Length::from_meters(550.);
            let above_reserve = snapshot.arrival_after(legs.iter().copied(), elevation, None);
            let expected = assert_some!(above_reserve).margin.as_meters();
            let expected = expected + snapshot.arrival_reserve.meters();
            let arrival = assert_some!(core.task_values().arrival);
            assert_abs_diff_eq!(arrival.margin_meters, expected, epsilon = 1e-9);
            assert!(!arrival.stale);
        };
        assert_arrival(&core, &[to_finish(glider)]);
        assert_eq!(assert_some!(core.navigation()).arrival, target_bar);
        assert_some!(target_bar);

        change_task(&mut core, TaskCommand::Select { id: 1 }, at(1_000));
        assert_arrival(&core, &[to_turnpoint, to_finish(turnpoint)]);
    }
}

#[test]
fn arrival_height_above_the_minimum_needs_no_elevation_and_no_glide_in_the_finish() {
    let mut core = core_on_task(RuleSet::Racing);
    let mut points = core.task.route().points.clone();
    // The glider is about 1 km from the finish, and the shell has no terrain data for it.
    points[2].target = NavigationTarget::MapPosition {
        latitude_degrees: 50.01,
        longitude_degrees: 6.,
    };
    let rules = TaskRules::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(1_000));
    change_task(&mut core, TaskCommand::Select { id: 2 }, at(1_000));
    assert_none!(core.task_values().arrival);

    set_minimum_finish_height(&mut core, 150.);
    let altitude = assert_some!(assert_some!(instruments(&core).derived).altitude);
    let arrival = assert_some!(core.task_values().arrival);
    assert_eq!(arrival.margin_meters, altitude.altitude_msl_meters - 150.);
    core.apply(Tick, at(10_000));
    assert!(assert_some!(core.task_values().arrival).stale);
}

#[test]
fn arrival_height_of_the_task_needs_its_inputs_and_can_be_stale() {
    let mut core = core_on_task(RuleSet::Racing);
    let before = assert_some!(core.task_values().arrival);
    core.apply(Tick, at(10_000));
    let stale = assert_some!(core.task_values().arrival);
    assert_eq!(
        stale,
        crate::navigation::NavigationArrival {
            stale: true,
            ..before
        }
    );

    core.glide_polar = None;
    assert_none!(core.task_values().arrival);
    assert_some!(core.task_values().remaining_distance);
}
