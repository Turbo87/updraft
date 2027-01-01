use super::super::*;
use super::flight_state::{UTC, core_with_engine, record};
use super::support::*;
use crate::{
    MacCready, MacCreadySource, RestoreRecording, SetEngineRunRemoved, SetMacCready,
    StartNewFlight, StoredSample, UseAutomaticMacCready,
};
use claims::{assert_ok, assert_some, assert_some_eq};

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
