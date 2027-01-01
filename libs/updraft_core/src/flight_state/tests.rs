use super::*;
use crate::Sample;
use updraft_units::{Length, MslAltitude, Speed};

mod climb;
mod engine;
mod figure_eight;
mod launch;
mod score_start;
mod turn;

/// Builds the samples of a simulated flight.
///
/// Speeds are in m/s, times in seconds, and altitudes in meters. The positions have the resolution
/// of an IGC file.
struct Track {
    samples: Vec<StoredSample>,
    interval: f64,
    /// The speed of the air mass to the north.
    wind: f64,
    /// The heading in degrees. It is north until the first turn.
    heading: f64,
    /// The turn rate in degrees per second. Right is positive.
    turn_rate: f64,
    time: f64,
    north: f64,
    east: f64,
    altitude: f64,
    terrain: Option<f64>,
    engine_noise: Option<u16>,
}

impl Track {
    fn new(interval: f64) -> Self {
        Self {
            samples: Vec::new(),
            interval,
            wind: 0.,
            heading: 0.,
            turn_rate: 0.,
            time: 0.,
            north: 0.,
            east: 0.,
            altitude: 500.,
            terrain: None,
            engine_noise: None,
        }
    }

    fn at(self, altitude: f64) -> Self {
        Self { altitude, ..self }
    }

    fn headwind(self, speed: f64) -> Self {
        Self {
            wind: -speed,
            ..self
        }
    }

    fn terrain(self, elevation: f64) -> Self {
        let terrain = Some(elevation);
        Self { terrain, ..self }
    }

    /// Sets the engine noise level of the next samples.
    fn noise(self, level: impl Into<Option<u16>>) -> Self {
        let engine_noise = level.into();
        Self {
            engine_noise,
            ..self
        }
    }

    /// Moves with an airspeed that changes evenly, and with a constant climb rate.
    fn fly(mut self, seconds: f64, airspeed: (f64, f64), climb: f64) -> Self {
        let count = (seconds / self.interval).round();
        for index in 0..count as usize {
            let share = (index as f64 + 0.5) / count;
            let airspeed = airspeed.0 + (airspeed.1 - airspeed.0) * share;
            let heading = (self.heading + self.turn_rate * self.interval / 2.).to_radians();
            self.heading += self.turn_rate * self.interval;
            self.north += (airspeed * heading.cos() + self.wind) * self.interval;
            self.east += airspeed * heading.sin() * self.interval;
            self.altitude += climb * self.interval;
            self.time += self.interval;
            self.samples.push(self.sample(climb));
        }
        self
    }

    fn straight(self, seconds: f64) -> Self {
        self.fly(seconds, (28., 28.), 0.)
    }

    /// Turns by an angle in degrees at a rate in degrees per second. Right is positive.
    fn turn(mut self, angle: f64, rate: f64) -> Self {
        self.turn_rate = rate.copysign(angle);
        self = self.fly((angle / rate).abs(), (28., 28.), 0.);
        self.turn_rate = 0.;
        self
    }

    /// Stands on the ground, where the wind does not move the glider.
    fn parked(self, seconds: f64) -> Self {
        let wind = -self.wind;
        self.fly(seconds, (wind, wind), 0.)
    }

    /// Flies with a receiver that repeats its last position and altitude. `vertical_speed` comes
    /// from the pressure altitude, or is 0 in a GPS-only setup.
    fn frozen(mut self, seconds: f64, vertical_speed: f64) -> Self {
        let altitude = self.altitude;
        let count = self.samples.len();
        self = self.fly(seconds, (0., 0.), vertical_speed);
        for stored in &mut self.samples[count..] {
            stored.sample.altitude_msl = Some(MslAltitude::new(Length::from_meters(altitude)));
        }
        self
    }

    fn gap(mut self, seconds: f64) -> Self {
        self.time += seconds;
        self
    }

    /// A takeoff run from 0 s to 12 s, with the liftoff at about 10 s.
    fn takeoff(self) -> Self {
        self.fly(12., (0., 28.), 0.).fly(60., (28., 28.), 2.)
    }

    /// A descent and a landing roll of 20 s.
    fn landing(self) -> Self {
        self.fly(60., (28., 25.), -2.).fly(20., (22., 0.), 0.)
    }

    fn sample(&self, vertical_speed: f64) -> StoredSample {
        let round = |degrees: f64| (degrees * 60_000.).round() / 60_000.;
        let latitude = 47. + self.north / 111_195.;
        let longitude = 10. + self.east / (111_195. * 47_f64.to_radians().cos());
        let altitude = Length::from_meters(self.altitude);
        StoredSample {
            sample: Sample {
                utc: UtcInstant::from_unix_milliseconds((self.time * 1_000.).round() as i64),
                position: LatLon::from_degrees(round(latitude), round(longitude)),
                altitude_msl: Some(MslAltitude::new(altitude)),
                vario: None,
                vertical_speed: Some(Speed::from_meters_per_second(vertical_speed)),
                netto: None,
                relative_vario: None,
                estimated_netto: None,
                estimated_relative_vario: None,
                engine_noise_level: self.engine_noise,
                wind: None,
            },
            terrain_elevation_meters: self.terrain,
        }
    }

    /// Returns one line for each change of airborne, the takeoff, and the landing.
    fn changes(&self) -> String {
        self.changes_of(describe)
    }

    /// Returns one line for each change of the description of the state.
    fn changes_of(&self, describe: fn(&FlightState) -> String) -> String {
        self.detection_changes(|detection| describe(&detection.state()))
    }

    /// Returns one line for each change of the description of the detection.
    fn detection_changes(&self, describe: impl Fn(&FlightStateDetection) -> String) -> String {
        let mut detection = FlightStateDetection::default();
        let mut last = String::new();
        let mut lines = Vec::new();
        for stored in &self.samples {
            detection.observe(stored);
            let description = describe(&detection);
            if description != last {
                let time = seconds(stored.sample.utc.unix_milliseconds());
                lines.push(format!("{time}: {description}"));
                last = description;
            }
        }
        lines.join("\n")
    }

    /// Returns only the lines of confirmed values.
    fn confirmed(&self) -> String {
        let changes = self.changes();
        let lines = changes.lines().filter(|line| !line.contains("provisional"));
        let lines = lines.filter(|line| !line.contains("unknown"));
        lines.collect::<Vec<_>>().join("\n")
    }
}

fn seconds(unix_milliseconds: i64) -> String {
    format!("{} s", unix_milliseconds as f64 / 1_000.)
}

fn describe(state: &FlightState) -> String {
    let airborne = state.airborne.map(|airborne| {
        let value = if airborne.value { "air" } else { "ground" };
        let status = format!("{:?}", airborne.status).to_lowercase();
        format!("{status} {value} since {}", seconds(airborne.since))
    });
    let mut parts = vec![airborne.unwrap_or_else(|| "unknown".to_owned())];
    parts.extend(state.takeoff.map(|it| format!("takeoff {}", seconds(it))));
    parts.extend(state.landing.map(|it| format!("landing {}", seconds(it))));
    parts.join(", ")
}

/// Takeoff run at 60 s, touchdown at 792 s, standstill at 812 s.
fn ordinary_flight(interval: f64) -> Track {
    Track::new(interval)
        .parked(60.)
        .takeoff()
        .fly(600., (28., 28.), 0.)
        .landing()
        .parked(90.)
}

#[test]
fn ordinary_flight_has_a_takeoff_and_a_landing() {
    insta::assert_snapshot!(ordinary_flight(1.).changes(), @"
    1 s: unknown
    6 s: confirmed ground since 1 s
    67 s: provisional air since 62 s
    69 s: provisional air since 69 s
    74 s: confirmed air since 69 s, takeoff 69 s
    817 s: provisional ground since 800 s, takeoff 69 s
    822 s: confirmed ground since 800 s, takeoff 69 s, landing 800 s
    ");
}

#[test]
fn fix_interval_changes_the_times_only_slightly() {
    let intervals = [0.1, 0.2, 0.5, 2., 4., 10.];
    let results = intervals.map(|it| format!("{it} s:\n{}", ordinary_flight(it).confirmed()));
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.1 s:
    5.5 s: confirmed ground since 0.1 s
    74.8 s: confirmed air since 69.4 s, takeoff 69.4 s
    822.7 s: confirmed ground since 801.1 s, takeoff 69.4 s, landing 801.1 s

    0.2 s:
    5.2 s: confirmed ground since 0.2 s
    74.2 s: confirmed air since 69.2 s, takeoff 69.2 s
    822.2 s: confirmed ground since 800.2 s, takeoff 69.2 s, landing 800.2 s

    0.5 s:
    5.5 s: confirmed ground since 0.5 s
    74.5 s: confirmed air since 69.5 s, takeoff 69.5 s
    822.5 s: confirmed ground since 800.5 s, takeoff 69.5 s, landing 800.5 s

    2 s:
    8 s: confirmed ground since 2 s
    74 s: confirmed air since 70 s, takeoff 70 s
    824 s: confirmed ground since 800 s, takeoff 70 s, landing 800 s

    4 s:
    12 s: confirmed ground since 4 s
    76 s: confirmed air since 72 s, takeoff 72 s
    824 s: confirmed ground since 800 s, takeoff 72 s, landing 800 s

    10 s:
    20 s: confirmed ground since 10 s
    80 s: confirmed air since 80 s, takeoff 80 s
    830 s: confirmed ground since 800 s, takeoff 80 s, landing 800 s
    ");
}

#[test]
fn winch_launch_and_second_flight_replace_the_first_flight() {
    let flight = |track: Track| {
        track
            .fly(4., (0., 25.), 0.)
            .fly(35., (28., 20.), 10.)
            .fly(350., (25., 25.), -1.)
            .fly(15., (22., 0.), 0.)
            .parked(120.)
    };
    let track = flight(flight(Track::new(1.).parked(60.)));
    insta::assert_snapshot!(track.confirmed(), @"
    6 s: confirmed ground since 1 s
    71 s: confirmed air since 65 s, takeoff 65 s
    475 s: confirmed ground since 456 s, takeoff 65 s, landing 456 s
    595 s: confirmed air since 589 s, takeoff 589 s
    999 s: confirmed ground since 980 s, takeoff 589 s, landing 980 s
    ");
}

#[test]
fn hover_in_wave_is_no_confirmed_landing() {
    let mut track = Track::new(1.).headwind(25.).fly(120., (45., 45.), 1.);
    for _ in 0..10 {
        track = track.fly(30., (24., 26.), 0.4).fly(30., (26., 24.), 0.4);
    }
    insta::assert_snapshot!(track.confirmed(), @"13 s: confirmed air since 1 s");
}

#[test]
fn height_above_the_terrain_prevents_a_landing() {
    let track = Track::new(1.)
        .at(3_000.)
        .terrain(1_000.)
        .headwind(25.)
        .fly(120., (50., 50.), 0.)
        .fly(20., (50., 25.), 0.)
        .fly(600., (25., 25.), 0.);
    insta::assert_snapshot!(track.changes(), @"
    1 s: unknown
    6 s: provisional air since 1 s
    13 s: confirmed air since 1 s
    ");
}

#[test]
fn landing_needs_no_terrain_and_no_low_altitude() {
    let track = |track: Track| {
        track
            .at(4_000.)
            .fly(100., (30., 30.), -1.)
            .fly(20., (25., 0.), 0.)
            .parked(90.)
    };
    let with_terrain = track(Track::new(1.).terrain(3_900.)).changes();
    assert_eq!(with_terrain, track(Track::new(1.)).changes());
    insta::assert_snapshot!(with_terrain, @"
    1 s: unknown
    6 s: provisional air since 1 s
    13 s: confirmed air since 1 s
    126 s: provisional ground since 110 s
    131 s: confirmed ground since 110 s, landing 110 s
    ");
}

#[test]
fn takeoff_in_a_strong_headwind_is_confirmed() {
    let track = Track::new(1.)
        .headwind(15.)
        .parked(60.)
        .fly(10., (15., 23.), 0.)
        .fly(60., (23., 23.), 2.);
    insta::assert_snapshot!(track.changes(), @"
    1 s: unknown
    6 s: confirmed ground since 1 s
    73 s: provisional air since 73 s
    80 s: confirmed air since 73 s, takeoff 73 s
    ");
}

#[test]
fn movement_on_the_ground_is_no_confirmed_takeoff() {
    let track = Track::new(1.)
        .parked(60.)
        .fly(300., (7., 7.), 0.)
        .parked(60.)
        .fly(40., (0., 16.), 0.)
        .fly(60., (16., 14.), 0.)
        .parked(60.);
    insta::assert_snapshot!(track.changes(), @"
    1 s: unknown
    6 s: confirmed ground since 1 s
    447 s: provisional air since 442 s
    460 s: provisional air since 460 s
    522 s: confirmed ground since 1 s
    ");
}

#[test]
fn withdrawn_landing_returns_to_the_takeoff_time() {
    let track = Track::new(1.)
        .headwind(25.)
        .parked(60.)
        .fly(10., (25., 45.), 0.)
        .fly(120., (45., 45.), 2.)
        .fly(10., (45., 25.), 0.)
        .fly(11., (25., 25.), 0.)
        .fly(60., (45., 45.), 0.);
    insta::assert_snapshot!(track.changes(), @"
    1 s: unknown
    6 s: confirmed ground since 1 s
    68 s: provisional air since 63 s
    70 s: provisional air since 70 s
    75 s: confirmed air since 70 s, takeoff 70 s
    207 s: provisional ground since 194 s, takeoff 70 s
    212 s: confirmed air since 70 s, takeoff 70 s
    ");
}

#[test]
fn gap_keeps_the_state() {
    let track = |track: Track| track.parked(60.).takeoff().gap(600.);
    let flying = track(Track::new(1.)).fly(60., (28., 28.), 0.);
    insta::assert_snapshot!(flying.confirmed(), @"
    6 s: confirmed ground since 1 s
    74 s: confirmed air since 69 s, takeoff 69 s
    ");
    let parked = track(Track::new(1.)).parked(90.);
    insta::assert_snapshot!(parked.confirmed(), @"
    6 s: confirmed ground since 1 s
    74 s: confirmed air since 69 s, takeoff 69 s
    793 s: confirmed ground since 733 s, takeoff 69 s, landing 733 s
    ");
}

#[test]
fn start_in_the_air_has_no_takeoff() {
    let track = Track::new(1.)
        .fly(300., (30., 30.), 0.)
        .landing()
        .parked(60.);
    insta::assert_snapshot!(track.changes(), @"
    1 s: unknown
    6 s: provisional air since 1 s
    13 s: confirmed air since 1 s
    385 s: provisional ground since 368 s
    390 s: confirmed ground since 368 s, landing 368 s
    ");
}

#[test]
fn repeated_position_in_flight_is_no_landing() {
    let results = [0.2, 1., 2., 4., 10.].map(|interval| {
        let track = Track::new(interval)
            .fly(200., (45., 45.), 0.)
            .frozen(70., 0.)
            .fly(60., (45., 45.), 0.);
        format!("{interval} s:\n{}", track.changes())
    });
    insta::assert_snapshot!(results.join("\n\n"), @"
    0.2 s:
    0.2 s: unknown
    5.2 s: provisional air since 0.2 s
    12.2 s: confirmed air since 0.2 s

    1 s:
    1 s: unknown
    6 s: provisional air since 1 s
    13 s: confirmed air since 1 s

    2 s:
    2 s: unknown
    8 s: provisional air since 2 s
    14 s: confirmed air since 2 s

    4 s:
    4 s: unknown
    12 s: provisional air since 4 s
    16 s: confirmed air since 4 s

    10 s:
    10 s: unknown
    20 s: provisional air since 10 s
    30 s: confirmed air since 10 s
    ");
}

#[test]
fn climb_with_a_repeated_position_is_no_landing() {
    let track = Track::new(12.)
        .fly(240., (26., 26.), 3.)
        .frozen(96., 4.)
        .fly(60., (26., 26.), 3.);
    insta::assert_snapshot!(track.changes(), @"
    12 s: unknown
    24 s: confirmed air since 12 s
    ");
}

#[test]
fn altitude_replaces_a_missing_vertical_speed() {
    let mut track = ordinary_flight(1.);
    let with_vertical_speed = track.changes();
    for stored in &mut track.samples {
        stored.sample.vertical_speed = None;
    }
    assert_eq!(track.changes(), with_vertical_speed);
}

#[test]
fn short_position_error_on_the_ground_changes_nothing() {
    let mut track = Track::new(1.).parked(200.);
    for stored in &mut track.samples[100..103] {
        stored.sample.position = LatLon::from_degrees(47.05, 10.);
    }
    insta::assert_snapshot!(track.changes(), @"
    1 s: unknown
    6 s: confirmed ground since 1 s
    ");
}

#[test]
fn stop_like_a_repeated_position_only_delays_the_landing() {
    let track = Track::new(1.).fly(100., (30., 30.), 0.).parked(600.);
    insta::assert_snapshot!(track.confirmed(), @"
    13 s: confirmed air since 1 s
    462 s: confirmed ground since 402 s, landing 402 s
    ");
}
