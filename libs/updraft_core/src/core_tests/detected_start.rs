use super::super::*;
use super::flight::Flight;
use super::flight_state::{UTC, record};
use super::support::*;
use crate::{
    FlightStateStatus, NavigationTarget, OpenTask, RestoreTasks, SetNavigationTarget,
    StartNewFlight, Task, TaskCommand, TaskId, TaskPoint, TaskTime, Tasks,
};
use claims::{assert_none, assert_ok, assert_some, assert_some_eq};

fn point(id: u32, north: f64) -> TaskPoint {
    let target = NavigationTarget::MapPosition {
        latitude_degrees: 50. + north / 111_195.,
        longitude_degrees: 6.,
    };
    TaskPoint::new(id, target)
}

impl Flight {
    /// Starts on the ground, 3 km before the start line of a racing task to the north.
    fn before_the_start() -> Self {
        Self::with_start_at(3_000.)
    }

    fn with_start_at(north: f64) -> Self {
        let mut core = Core::new(SettingsSnapshot::default());
        let points = vec![point(0, north), point(1, 20_000.), point(2, 40_000.)];
        let rules = Default::default();
        change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
        Self::parked(core)
    }

    /// Flies a winch launch until the detection confirms the release. The glider is then 1.5 km from the
    /// first fix, and the release was after 1 km.
    fn launch(&mut self) {
        self.fly(4, 28., 0.);
        self.fly(34, 25., 11.);
        self.fly(20, 28., -1.);
        assert_some!(assert_some!(self.core.flight_state()).release);
    }

    /// Returns the time of the published start in seconds after the first fix.
    fn detected_start(&self) -> Option<f64> {
        let topics = self.core.topics();
        let start = topics.iter().find_map(|topic| match topic {
            Topic::DetectedStart(start) => Some(*start),
            _ => None,
        });
        let start: TaskTime = assert_some!(start)?;
        Some((start.unix_milliseconds - UTC) as f64 / 1_000.)
    }

    fn change(&mut self, command: TaskCommand) {
        change_task(&mut self.core, command, at(0));
    }
}

#[test]
fn the_app_asks_after_each_start_until_the_pilot_accepts_one() {
    let mut flight = Flight::before_the_start();
    flight.launch();
    assert_none!(flight.detected_start());

    let emitted = |effects: &[Effect]| {
        effects.iter().find_map(|effect| match effect {
            Effect::Emit(Topic::DetectedStart(start)) => Some(*start),
            _ => None,
        })
    };
    let first = (0..200).find_map(|_| {
        // The fix changes the task, and the recorded sample after it does not.
        flight.fly(1, 25., 0.);
        flight.detected_start()
    });
    let first = assert_some!(first);
    flight.fly(10, 25., 0.);
    assert_some_eq!(flight.detected_start(), first);

    // The glider crosses the line in the opposite direction and starts again.
    flight.fly(30, -25., 0.);
    assert_none!(flight.detected_start());
    flight.fly(30, 25., 0.);
    let second = assert_some!(flight.detected_start());
    assert!(second > first);

    let accept = crate::ChangeTask::new(TaskId::default(), TaskCommand::AcceptStart);
    let update = flight.core.apply(accept, at(0));
    assert_ok!(update.response);
    assert_some_eq!(emitted(&update.effects), None);
    assert_none!(flight.detected_start());
    flight.fly(30, -25., 0.);
    flight.fly(30, 25., 0.);
    assert_none!(flight.detected_start());
}

#[test]
fn the_problems_of_a_start_arrive_before_the_app_asks_and_the_speed_later() {
    let mut flight = Flight::before_the_start();
    let points = flight.core.task.route().points.clone();
    let rules = crate::TaskRules {
        maximum_start_height_meters: assert_ok!(serde_json::from_str("0")),
        maximum_start_speed_meters_per_second: assert_ok!(serde_json::from_str("20")),
        ..Default::default()
    };
    flight.change(TaskCommand::Edit { points, rules });
    flight.launch();

    let values_before_question = |effects: Vec<Effect>| {
        let asks = |it: &Effect| matches!(it, Effect::Emit(Topic::DetectedStart(Some(_))));
        let question = effects.iter().position(asks)?;
        let mut earlier = effects.into_iter().take(question).rev();
        earlier.find_map(|effect| match effect {
            Effect::Emit(Topic::TaskValues(values)) => Some(values),
            _ => None,
        })
    };
    let values = (0..200).find_map(|_| values_before_question(flight.fly(1, 25., 0.)));
    let values = assert_some!(values);
    assert_some!(values.above_maximum_start_height_meters);
    assert_none!(values.above_maximum_start_speed_meters_per_second);

    flight.fly(9, 25., 0.);
    assert_some!(flight.detected_start());
    let too_fast = flight
        .core
        .task_values()
        .above_maximum_start_speed_meters_per_second;
    approx::assert_abs_diff_eq!(assert_some!(too_fast), 5., epsilon = 0.1);
}

#[test]
fn an_ignored_start_stays_hidden_until_the_next_one() {
    let mut flight = Flight::before_the_start();
    flight.launch();
    flight.fly(90, 25., 0.);
    let first = assert_some!(flight.detected_start());
    flight.change(TaskCommand::IgnoreStart);
    assert_none!(flight.detected_start());

    // The start stays hidden after an edit, also when its time changes with the start line.
    let mut points = flight.core.task.route().points.clone();
    points[0] = point(0, 2_900.);
    let rules = Default::default();
    flight.change(TaskCommand::Edit { points, rules });
    flight.fly(5, 25., 0.);
    assert_none!(flight.detected_start());

    flight.fly(60, -25., 0.);
    flight.fly(60, 25., 0.);
    assert!(assert_some!(flight.detected_start()) > first);
}

#[test]
fn a_start_during_the_launch_is_detected_but_the_app_does_not_ask() {
    let mut flight = Flight::with_start_at(500.);
    flight.launch();
    flight.fly(20, 25., 0.);
    assert_none!(flight.detected_start());
    flight.change(TaskCommand::AcceptStart);
    assert_some_eq!(flight.core.task.snapshot().target, 1);
}

#[test]
fn without_a_known_takeoff_the_app_asks_after_each_start() {
    let mut flight = Flight::with_start_at(500.);
    flight.take_off();
    // The launch still continues.
    assert_none!(flight.detected_start());
    // This recording starts in the air.
    flight.core.apply(StartNewFlight, at(0));
    flight.fly(30, -28., 0.);
    flight.fly(30, 28., 0.);
    assert_none!(assert_some!(flight.core.flight_state()).takeoff);
    assert_some!(flight.detected_start());
}

#[test]
fn the_app_asks_only_in_flight_with_the_task_as_the_target() {
    let mut flight = Flight::before_the_start();
    flight.launch();
    flight.fly(90, 25., -4.);
    let start = assert_some!(flight.detected_start());

    for target in [None, Some(point(9, 0.).target)] {
        let goto = SetNavigationTarget(target);
        assert_ok!(flight.core.apply(goto, at(0)).response);
        assert_none!(flight.detected_start());
        let task = SetNavigationTarget(Some(NavigationTarget::Task));
        assert_ok!(flight.core.apply(task, at(0)).response);
        assert_some_eq!(flight.detected_start(), start);
    }

    // A glider can hover in wave, which looks like a landing for a short time.
    flight.land(12);
    flight.assert_airborne(false, FlightStateStatus::Provisional);
    assert_some_eq!(flight.detected_start(), start);
    flight.land(70);
    flight.assert_airborne(false, FlightStateStatus::Confirmed);
    assert_none!(flight.detected_start());
}

#[test]
fn another_task_and_a_restart_show_the_last_start_at_once() {
    let mut flight = Flight::before_the_start();
    let other = Task {
        id: TaskId(uuid::Uuid::from_u128(1)),
        ..flight.core.task.route().clone()
    };
    let tasks = Tasks {
        others: vec![other.clone()],
        ..flight.core.task.tasks()
    };
    flight.core.apply(RestoreTasks(tasks), at(0));
    flight.launch();
    flight.fly(90, 25., 0.);
    let start = assert_some!(flight.detected_start());
    flight.change(TaskCommand::IgnoreStart);
    assert_ok!(flight.core.apply(OpenTask(other.id), at(0)).response);
    assert_some_eq!(flight.detected_start(), start);

    flight.restart(60);
    let task = SetNavigationTarget(Some(NavigationTarget::Task));
    assert_ok!(flight.core.apply(task, at(0)).response);
    assert_some_eq!(flight.detected_start(), start);
}

#[test]
fn a_position_jump_out_of_the_start_zone_does_not_show_the_earlier_start_again() {
    let mut core = Core::new(SettingsSnapshot::default());
    let mut points = vec![point(0, 0.), point(1, 20_000.)];
    points[0].zone = Some(crate::RuleSet::GrandPrix.zones().turnpoint);
    let rules = Default::default();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    // The glider flies out of the zone and back. The position then jumps.
    let far = 111_000.;
    let track = [
        (0, 0.),
        (60, 1_100.),
        (120, 0.),
        (121, far),
        (122, far),
        (123, far),
        (124, far),
    ];
    let starts = track.map(|(second, north)| {
        record(&mut core, UTC + second * 1_000, (north, 0.), 500., None);
        core.task.detected_start().is_some()
    });
    assert_eq!(starts, [false, true, false, false, false, false, false]);
}
