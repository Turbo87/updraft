use super::super::*;
use super::flight_state::{UTC, record};
use super::support::*;
use crate::{
    CopyTaskAtTakeoff, FlightStateStatus, NavigationTarget, OpenNewTask, RenameTask,
    RestoreRecording, RestoreTasks, StartNewFlight, StoredSample, Task, TaskCommand, TaskId,
    TaskRules, Tasks,
};
use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};

/// Records one fix for each second of a flight.
struct Flight {
    core: Core,
    samples: Vec<StoredSample>,
    north: f64,
    altitude: f64,
}

impl Flight {
    /// Starts on the ground with an open task from "Start" to "Finish".
    fn new() -> Self {
        let mut core = Core::new(SettingsSnapshot::default());
        for (name, latitude_degrees) in [("Start", 50.), ("Finish", 51.)] {
            add_task_point(&mut core, waypoint(name, latitude_degrees), at(0));
        }
        let mut flight = Self {
            core,
            samples: Vec::new(),
            north: 0.,
            altitude: 100.,
        };
        flight.park(10);
        flight
    }

    /// Moves with a ground speed and a climb rate in m/s. Returns the effects of the last sample.
    fn fly(&mut self, seconds: usize, speed: f64, climb: f64) -> Vec<Effect> {
        let mut effects = Vec::new();
        for _ in 0..seconds {
            self.north += speed;
            self.altitude += climb;
            let utc = UTC + self.samples.len() as i64 * 1_000;
            let position = (self.north, 0.);
            let recorded;
            (recorded, effects) = record(&mut self.core, utc, position, self.altitude, None);
            self.samples.push(recorded.stored);
        }
        effects
    }

    fn park(&mut self, seconds: usize) {
        self.fly(seconds, 0., 0.);
    }

    /// Takes off, which the detection confirms.
    fn take_off(&mut self) {
        self.fly(30, 28., 2.);
        self.assert_airborne(true, FlightStateStatus::Confirmed);
    }

    /// Rolls out and stands still for `seconds`.
    fn land(&mut self, seconds: usize) {
        for speed in [21., 14., 7.] {
            self.fly(3, speed, 0.);
        }
        self.park(seconds);
    }

    #[track_caller]
    fn assert_airborne(&self, value: bool, status: FlightStateStatus) {
        let state = assert_some!(self.core.flight_state());
        let airborne = assert_some!(state.airborne);
        assert_eq!((airborne.value, airborne.status), (value, status));
    }

    fn at_takeoff(&self) -> Option<Task> {
        let copy = self.core.task.snapshot().at_takeoff;
        copy.map(|other| other.task)
    }

    fn route(&self) -> Task {
        self.core.task.route().clone()
    }

    fn remove_all_points(&mut self) {
        let (points, rules) = (Vec::new(), TaskRules::default());
        change_task(&mut self.core, TaskCommand::Edit { points, rules }, at(0));
    }

    fn add_point(&mut self) {
        add_task_point(&mut self.core, waypoint("Added", 52.), at(0));
    }

    /// Starts another core with the recorded samples and the stored tasks, as after a restart of the
    /// app `seconds` after the last sample.
    fn restart(&mut self, seconds: i64) {
        let tasks = self.core.task.tasks();
        self.core = Core::new(SettingsSnapshot::default());
        let stored_utc = assert_some!(self.samples.last()).sample.utc;
        let utc = stored_utc.unix_milliseconds() + seconds * 1_000;
        let recording = RestoreRecording {
            samples: self.samples.clone(),
            stored_utc: Some(stored_utc),
            utc: UtcInstant::from_unix_milliseconds(utc),
        };
        self.core.apply(recording, at(0));
        self.core.apply(RestoreTasks(tasks), at(0));
    }
}

fn waypoint(name: &str, latitude_degrees: f64) -> NavigationTarget {
    NavigationTarget::Waypoint {
        name: name.to_owned(),
        latitude_degrees,
        longitude_degrees: 7.,
        elevation_meters: 100.,
    }
}

#[test]
fn the_task_at_the_takeoff_stays_the_same_after_changes_in_flight() {
    let mut flight = Flight::new();
    assert_none!(flight.at_takeoff());
    let task = flight.route();

    let first = (0..10).find_map(|_| {
        let effects = flight.fly(1, 28., 2.);
        flight.at_takeoff().map(|_| effects)
    });
    let effects = assert_some!(first);
    flight.assert_airborne(true, FlightStateStatus::Provisional);
    assert_some_eq!(flight.at_takeoff(), task.clone());
    let topic = Topic::Task(flight.core.task.snapshot());
    assert!(effects.contains(&Effect::Emit(topic)));

    flight.add_point();
    flight.take_off();
    let new_id = TaskId(uuid::Uuid::from_u128(1));
    flight.core.apply(OpenNewTask(new_id), at(0));
    assert_some_eq!(flight.at_takeoff(), task);
}

#[test]
fn a_takeoff_without_a_task_gives_no_task_at_takeoff() {
    let mut flight = Flight::new();
    flight.remove_all_points();
    flight.take_off();
    flight.add_point();
    flight.fly(5, 28., 0.);
    assert_none!(flight.at_takeoff());
}

#[test]
fn a_takeoff_that_disappears_removes_the_task_at_takeoff() {
    let mut flight = Flight::new();
    flight.fly(8, 14., 0.);
    flight.assert_airborne(true, FlightStateStatus::Provisional);
    assert_some!(flight.at_takeoff());

    flight.park(20);
    flight.assert_airborne(false, FlightStateStatus::Confirmed);
    assert_none!(flight.at_takeoff());
}

#[test]
fn only_a_confirmed_landing_removes_the_task_at_takeoff() {
    let mut flight = Flight::new();
    let task = flight.route();
    flight.take_off();
    flight.add_point();

    // A glider can hover in wave, which looks like a landing for a short time.
    flight.land(12);
    flight.assert_airborne(false, FlightStateStatus::Provisional);
    assert_some_eq!(flight.at_takeoff(), task.clone());
    flight.fly(20, 28., 2.);
    assert_some_eq!(flight.at_takeoff(), task);

    flight.land(70);
    flight.assert_airborne(false, FlightStateStatus::Confirmed);
    assert_none!(flight.at_takeoff());

    flight.take_off();
    assert_some_eq!(flight.at_takeoff(), flight.route());
}

#[test]
fn a_new_flight_removes_the_task_at_takeoff() {
    let mut flight = Flight::new();
    flight.take_off();
    assert_some!(flight.at_takeoff());

    flight.core.apply(StartNewFlight, at(0));
    assert_none!(flight.at_takeoff());

    // The new recording starts in the air, so the detection finds a takeoff again.
    flight.add_point();
    flight.take_off();
    assert_some_eq!(flight.at_takeoff(), flight.route());
}

#[test]
fn a_restart_keeps_the_task_at_takeoff_only_in_the_same_flight() {
    let mut flight = Flight::new();
    let task = flight.route();
    flight.take_off();
    flight.add_point();

    flight.restart(60);
    assert_some_eq!(flight.at_takeoff(), task.clone());
    flight.fly(5, 28., 0.);
    assert_some_eq!(flight.at_takeoff(), task);

    flight.restart(4 * 60 * 60);
    assert_none!(flight.at_takeoff());
}

#[test]
fn restoring_leaves_out_invalid_points_of_the_task_at_takeoff() {
    let mut flight = Flight::new();
    flight.take_off();
    let tasks = flight.core.task.tasks();
    let mut copy = assert_some!(tasks.at_takeoff.clone());
    copy.points[1].target = NavigationTarget::Task;
    let mut restore = |copy: &Task| {
        let at_takeoff = Some(copy.clone());
        let tasks = tasks.clone();
        let tasks = Tasks {
            at_takeoff,
            ..tasks
        };
        flight.core.apply(RestoreTasks(tasks), at(0));
        flight.at_takeoff()
    };

    let restored = assert_some!(restore(&copy));
    assert_eq!(restored.points, copy.points[..1]);
    copy.points.remove(0);
    assert_none!(restore(&copy));
}

#[test]
fn a_copy_of_the_task_at_takeoff_opens_and_the_changed_task_stays() {
    let mut flight = Flight::new();
    let copy_id = TaskId(uuid::Uuid::from_u128(1));
    let rename = RenameTask {
        id: flight.route().id,
        name: Some(assert_ok!("Task A".to_owned().try_into())),
    };
    assert_ok!(flight.core.apply(rename, at(0)).response);
    assert_err!(
        flight
            .core
            .apply(CopyTaskAtTakeoff(copy_id), at(0))
            .response
    );

    flight.take_off();
    let at_takeoff = assert_some!(flight.at_takeoff());
    flight.remove_all_points();
    flight.add_point();
    let changed = flight.route();
    assert_none!(&flight.core.navigation_target);

    let utc = UtcInstant::from_unix_milliseconds(UTC);
    flight.core.apply(UtcTick::new(utc), at(0));
    let update = flight.core.apply(CopyTaskAtTakeoff(copy_id), at(0));
    assert_ok!(update.response);
    let others = Topic::OtherTasks(flight.core.task.others());
    assert!(update.effects.contains(&Effect::Emit(others)));
    let copy = Task {
        id: copy_id,
        name: Some(assert_ok!("Task A (2)".to_owned().try_into())),
        edited_at: Some(utc),
        declared_at: Some(utc),
        ..at_takeoff.clone()
    };
    assert_eq!(flight.route(), copy);
    assert_eq!(flight.core.task.tasks().others, [changed]);
    assert_some_eq!(flight.at_takeoff(), at_takeoff);
    assert_some_eq!(&flight.core.navigation_target, &NavigationTarget::Task);
}
