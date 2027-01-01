use super::super::*;
use super::flight_state::{UTC, core_with_engine, record};
use super::support::*;
use crate::{
    MacCready, MacCreadySource, NavigationTarget, RestartWithSetup, RestoreRecording,
    RestoreTaskActions, RuleSet, SetEngineRunRemoved, SetMacCready, SetNavigationTarget,
    StartNewFlight, StoredSample, TaskCommand, TaskPoint, TaskRules, UseAutomaticMacCready,
};
use approx::assert_abs_diff_eq;
use claims::{assert_gt, assert_lt, assert_ok, assert_some, assert_some_eq};

/// A glider that flies in calm air, one second after the other.
struct Flight {
    core: Core,
    samples: Vec<StoredSample>,
    north: f64,
    east: f64,
    track: f64,
    altitude: f64,
    engine_noise: u16,
    /// The MacCready values in time order, without consecutive repeats.
    mac_cready: Vec<f64>,
}

impl Flight {
    fn new(core: Core) -> Self {
        Self {
            core,
            samples: Vec::new(),
            north: 0.,
            east: 0.,
            track: 0.,
            altitude: 1000.,
            engine_noise: 20,
            mac_cready: Vec::new(),
        }
    }

    /// Flies with a turn rate in degrees per second and a climb in m/s.
    fn fly(&mut self, seconds: u32, turn_rate: f64, climb: f64) {
        for _ in 0..seconds {
            let utc = UTC + self.samples.len() as i64 * 1_000;
            let (position, noise) = ((self.north, self.east), Some(self.engine_noise));
            let (recorded, _) = record(&mut self.core, utc, position, self.altitude, noise);
            self.samples.push(recorded.stored);
            self.mac_cready.push(mac_cready(&self.core).0);
            self.track += turn_rate.to_radians();
            self.north += 28. * self.track.cos();
            self.east += 28. * self.track.sin();
            self.altitude += climb;
        }
        self.mac_cready.dedup();
    }

    /// Circles with this climb in m/s, and glides then for a minute.
    fn climb(&mut self, seconds: u32, climb: f64) {
        self.fly(seconds, 12., climb);
        self.fly(60, 0., -1.);
    }
}

/// Returns a core with a task over points at these latitudes. They have a longitude of 6 degrees and an elevation of 0 m.
fn core_with_task<const N: usize>(rules: TaskRules, latitudes: [f64; N]) -> Core {
    let mut core = Core::new(SettingsSnapshot::default());
    let points = (0..).zip(latitudes).map(|(id, latitude_degrees)| {
        let target = NavigationTarget::Waypoint {
            name: format!("Point {id}"),
            latitude_degrees,
            longitude_degrees: 6.,
            elevation_meters: Some(0.),
        };
        TaskPoint::new(id, target)
    });
    let points = points.collect();
    change_task(&mut core, TaskCommand::Edit { points, rules }, at(0));
    change_task(&mut core, TaskCommand::Select { id: 0 }, at(0));
    core
}

/// Returns a flight to the second point of a task that begins at this altitude in meters, at 50 degrees north.
fn flight_to_the_second_point(altitude: f64, core: Core) -> Flight {
    let mut flight = Flight::new(core);
    flight.altitude = altitude;
    // A new recording clears the selection.
    flight.fly(1, 0., 0.);
    change_task(&mut flight.core, TaskCommand::Select { id: 1 }, at(0));
    flight
}

/// Returns a flight that begins at this altitude in meters on the only leg of a task, 44 km before the finish.
fn flight_to_the_finish(altitude: f64) -> Flight {
    let core = core_with_task(TaskRules::default(), [49.9, 50.4]);
    flight_to_the_second_point(altitude, core)
}

/// Returns the arrival height at the finish in meters.
fn arrival_height(core: &Core) -> f64 {
    assert_some!(core.task_values().arrival).margin_meters
}

/// Returns the MacCready value in m/s with its source.
fn mac_cready(core: &Core) -> (f64, MacCreadySource) {
    let mut topics = core.topics().into_iter();
    let performance = topics.find_map(|topic| match topic {
        Topic::GlidePerformance(performance) => Some(performance),
        _ => None,
    });
    let performance = assert_some!(performance);
    let value = performance.mac_cready.meters_per_second();
    (value, performance.mac_cready_source)
}

fn set_mac_cready(meters_per_second: f64) -> SetMacCready {
    SetMacCready {
        mac_cready: assert_ok!(MacCready::try_from(meters_per_second)),
    }
}

/// Returns the automatic mode that the shell must store, or `None` without a change.
fn stored_mode(effects: &[Effect]) -> Option<bool> {
    effects.iter().find_map(|effect| match effect {
        Effect::PersistSettings(snapshot) => Some(snapshot.settings.automatic_mac_cready),
        _ => None,
    })
}

#[test]
fn each_climb_has_a_share_of_30_percent() {
    let mut flight = Flight::new(Core::new(SettingsSnapshot::default()));
    flight.fly(60, 0., 0.);
    flight.climb(300, 2.);
    flight.climb(300, 3.);
    flight.climb(300, 0.4);
    // 1.0, 1.3, 1.81, and 1.387 without the rounding
    assert_eq!(flight.mac_cready, [1., 1.3, 1.8, 1.4]);
    assert_eq!(mac_cready(&flight.core), (1.4, MacCreadySource::Climbs));
}

#[test]
fn average_can_be_below_the_default() {
    let mut flight = Flight::new(Core::new(SettingsSnapshot::default()));
    flight.fly(60, 0., 0.);
    flight.climb(300, 0.4);
    assert_eq!(flight.mac_cready, [1., 0.8]);
}

#[test]
fn short_and_low_climbs_do_not_count() {
    let mut flight = Flight::new(Core::new(SettingsSnapshot::default()));
    flight.fly(60, 0., 0.);
    flight.climb(45, 5.);
    flight.climb(200, 0.4);
    flight.climb(200, -0.5);
    assert_eq!(flight.mac_cready, [1.]);
}

#[test]
fn restart_gives_the_same_value() {
    let mut flight = Flight::new(Core::new(SettingsSnapshot::default()));
    flight.fly(60, 0., 0.);
    flight.climb(300, 3.);

    let utc = assert_some!(flight.samples.last()).sample.utc;
    let mut restarted = Core::new(SettingsSnapshot::default());
    let restore = RestoreRecording {
        samples: flight.samples,
        stored_utc: Some(utc),
        utc,
        removed_engine_runs: Default::default(),
    };
    restarted.apply(restore, at(0));
    assert_eq!(mac_cready(&restarted), (1.6, MacCreadySource::Climbs));
    assert_eq!(mac_cready(&restarted), mac_cready(&flight.core));
}

#[test]
fn climb_with_an_engine_counts_only_after_the_pilot_removes_the_engine_run() {
    let mut flight = Flight::new(core_with_engine());
    flight.fly(60, 0., 0.);
    flight.engine_noise = 999;
    flight.fly(150, 12., 3.);
    flight.engine_noise = 20;
    flight.climb(150, 3.);
    assert_eq!(flight.mac_cready, [1.]);

    let start = trail_engine_runs(&flight.core)[0].start;
    let start = UtcInstant::from_unix_milliseconds(start);
    for (removed, expected) in [(true, 1.6), (false, 1.)] {
        let change = SetEngineRunRemoved { start, removed };
        flight.core.apply(change, at(600_000));
        assert_eq!(mac_cready(&flight.core).0, expected);
    }
}

#[test]
fn manual_value_turns_the_mode_off_until_the_pilot_turns_it_on() {
    let mut flight = Flight::new(Core::new(SettingsSnapshot::default()));
    flight.fly(60, 0., 0.);
    flight.climb(300, 3.);

    // Also a value that changes nothing
    let effects = flight.core.apply(set_mac_cready(1.6), at(400_000)).effects;
    assert_some_eq!(stored_mode(&effects), false);
    assert_eq!(mac_cready(&flight.core), (1.6, MacCreadySource::Manual));
    flight.core.apply(set_mac_cready(0.5), at(400_000));
    flight.climb(300, 3.);
    assert_eq!(mac_cready(&flight.core), (0.5, MacCreadySource::Manual));

    let effects = flight
        .core
        .apply(UseAutomaticMacCready, at(800_000))
        .effects;
    assert_some_eq!(stored_mode(&effects), true);
    assert_eq!(mac_cready(&flight.core), (2., MacCreadySource::Climbs));
}

#[test]
fn new_flight_begins_with_the_default_and_keeps_the_mode() {
    let mut flight = Flight::new(Core::new(SettingsSnapshot::default()));
    flight.fly(60, 0., 0.);
    flight.climb(300, 3.);
    flight.core.apply(StartNewFlight, at(400_000));
    assert_eq!(mac_cready(&flight.core), (1., MacCreadySource::Climbs));

    flight.core.apply(set_mac_cready(2.), at(400_000));
    flight.core.apply(StartNewFlight, at(400_000));
    assert_eq!(mac_cready(&flight.core), (1., MacCreadySource::Manual));
}

#[test]
fn spare_height_to_the_finish_raises_the_value_slowly() {
    let mut flight = flight_to_the_finish(1900.);
    flight.fly(20, 0., 0.);
    let (value, source) = mac_cready(&flight.core);
    assert_eq!(source, MacCreadySource::FinalGlide);
    assert_lt!(value, 2.5);
    assert_gt!(arrival_height(&flight.core), 100.);

    flight.fly(100, 0., -1.5);
    let steps = flight.mac_cready.windows(2).map(|it| it[1] - it[0]);
    assert!(steps.into_iter().all(|step| (0. ..0.15).contains(&step)));
    assert_abs_diff_eq!(arrival_height(&flight.core), 0., epsilon = 20.);
}

#[test]
fn final_glide_value_has_a_limit() {
    let mut flight = flight_to_the_finish(5000.);
    flight.fly(200, 0., 0.);
    assert_eq!(mac_cready(&flight.core), (5., MacCreadySource::FinalGlide));
}

#[test]
fn value_stays_at_the_climb_average_below_the_glide_path() {
    let mut flight = flight_to_the_finish(1000.);
    flight.fly(200, 0., 0.);
    assert_eq!(flight.mac_cready, [1.]);
    assert_eq!(mac_cready(&flight.core).1, MacCreadySource::Climbs);
    assert_lt!(arrival_height(&flight.core), 0.);
}

#[test]
fn value_rises_in_the_last_climb() {
    let mut flight = flight_to_the_finish(1000.);
    flight.fly(20, 0., 0.);
    flight.fly(400, 12., 2.5);
    assert_eq!(flight.mac_cready[0], 1.);
    let (value, source) = mac_cready(&flight.core);
    assert_eq!(source, MacCreadySource::FinalGlide);
    assert_gt!(value, 2.);

    // After the climb, the climb average is below the final glide value.
    flight.fly(60, 0., -1.);
    assert_eq!(mac_cready(&flight.core).1, MacCreadySource::FinalGlide);
}

#[test]
fn final_glide_ends_with_the_navigation_to_the_task() {
    let mut flight = flight_to_the_finish(1900.);
    flight.fly(60, 0., 0.);
    assert_gt!(mac_cready(&flight.core).0, 1.);
    let landable = NavigationTarget::MapPosition {
        latitude_degrees: 50.1,
        longitude_degrees: 6.,
    };
    let navigate = SetNavigationTarget(Some(landable));
    assert_ok!(flight.core.apply(navigate, at(60_000)).response);
    assert_eq!(mac_cready(&flight.core), (1., MacCreadySource::Climbs));
}

#[test]
fn final_glide_ends_at_the_finish() {
    let mut flight = flight_to_the_finish(1900.);
    flight.north = 35_000.;
    flight.fly(60, 0., 0.);
    assert_eq!(mac_cready(&flight.core).1, MacCreadySource::FinalGlide);
    flight.fly(300, 0., 0.);
    assert_eq!(mac_cready(&flight.core), (1., MacCreadySource::Climbs));

    // The pilot can select the finish again for the guidance to the airfield.
    change_task(&mut flight.core, TaskCommand::Select { id: 1 }, at(400_000));
    flight.fly(10, 0., 0.);
    assert_eq!(mac_cready(&flight.core), (1., MacCreadySource::Climbs));
}

#[test]
fn new_flight_ends_the_final_glide_at_once() {
    let mut flight = flight_to_the_finish(1900.);
    flight.fly(60, 0., 0.);
    flight.core.apply(StartNewFlight, at(60_000));
    assert_eq!(mac_cready(&flight.core), (1., MacCreadySource::Climbs));
}

#[test]
fn lower_climb_average_applies_at_once_below_the_glide_path() {
    let mut flight = flight_to_the_finish(1000.);
    flight.north = -400_000.;
    flight.fly(20, 0., 0.);
    flight.climb(300, 0.4);
    assert_eq!(flight.mac_cready, [1., 0.8]);
    assert_eq!(mac_cready(&flight.core).1, MacCreadySource::Climbs);
}

#[test]
fn replay_that_goes_back_restores_the_final_glide_value() {
    let mut flight = flight_to_the_finish(1900.);
    let mut replay = Flight::new(flight.core.apply(RestartWithSetup, at(0)).response);
    replay.altitude = 1900.;
    replay.fly(1, 0., 0.);
    for flight in [&mut flight, &mut replay] {
        flight.fly(120, 0., -1.5);
    }

    assert_eq!(mac_cready(&replay.core).1, MacCreadySource::Climbs);
    let actions = flight.core.task.route().actions.clone();
    replay.core.apply(RestoreTaskActions(actions), at(120_000));
    let (value, source) = mac_cready(&replay.core);
    assert_eq!(source, MacCreadySource::FinalGlide);
    assert_abs_diff_eq!(value, mac_cready(&flight.core).0, epsilon = 0.2);
}

#[test]
fn spare_height_raises_the_value_in_an_aat_with_an_area_ahead() {
    let rules = TaskRules {
        rule_set: RuleSet::Aat,
        ..TaskRules::default()
    };
    let core = core_with_task(rules, [49.9, 50.2, 50.5]);
    let mut flight = flight_to_the_second_point(2500., core);
    flight.fly(200, 0., 0.);
    assert_some_eq!(flight.core.task.target().map(|point| point.id), 1);
    let (value, source) = mac_cready(&flight.core);
    assert_eq!(source, MacCreadySource::FinalGlide);
    assert_gt!(value, 2.);
}

#[test]
fn targets_of_an_aat_do_not_move_the_value_back_and_forth() {
    let rules = TaskRules {
        rule_set: RuleSet::Aat,
        minimum_minutes: assert_ok!(serde_json::from_value(70.into())),
        ..TaskRules::default()
    };
    let mut flight = Flight::new(core_with_task(rules, [49.9, 50.4, 49.9]));
    flight.altitude = 2500.;
    flight.north = -25_000.;
    for _ in 0..4 {
        flight.climb(240, 0.45);
    }
    flight.fly(500, 0., 0.);
    change_task(&mut flight.core, TaskCommand::AcceptStart, at(2_000_000));
    flight.mac_cready.clear();

    flight.fly(1500, 12., 0.5);
    assert_eq!(mac_cready(&flight.core).1, MacCreadySource::FinalGlide);
    assert!(flight.mac_cready.is_sorted(), "{:?}", flight.mac_cready);
}

#[test]
fn predicted_finish_uses_mac_cready_before_its_rounding() {
    let mut flight = flight_to_the_finish(3000.);
    flight.fly(60, 0., -1.);
    let mut finish_with = |meters_per_second| {
        let final_glide = assert_some!(flight.core.final_glide_mac_cready.as_mut());
        final_glide.meters_per_second = meters_per_second;
        assert_some!(flight.core.task_values().predicted_finish).time
    };
    assert_gt!(finish_with(1.46), finish_with(1.54));
}
