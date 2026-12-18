//! Replays recorded flights through [`SensorFusion`] and measures what the
//! setups without an airspeed source lose.
//!
//! The Reference scenario uses every recorded input. The other scenarios
//! remove inputs from the same flight. The bench scores each value against
//! the Reference output, so that errors that all scenarios share cancel.
//! Derived airspeed is scored against the recorded TAS. A last section
//! compares the Reference output with the vario and wind that the recorder
//! wrote, as a sanity check.
//!
//! All values are in m/s. Wind takes its bias from the wind speed and its
//! RMS from the vector difference. Each cell pools the samples of all
//! flights. The `min` and `max` columns are the lowest and highest RMS of a
//! single flight.
//!
//! A section splits derived airspeed and wind of the no-airspeed-source
//! scenario by the wind age: the time since the wind filter last accepted a
//! measurement. This section derives airspeed from the internal wind
//! estimate, also after the fusion stops reporting the wind. The GPS-only
//! scenario has the same wind.
//!
//! The bench also counts the position jumps in the fixes of each flight.
//!
//! The estimated rows show Estimated netto and Estimated relative vario,
//! which the core publishes for setups without an airspeed.
//!
//! The vertical-speed smoothing is tuned for 1 Hz fixes. Files with a
//! longer fix interval count only for derived airspeed and wind.
//!
//! Run the bench on a directory of IGC files:
//!
//! ```sh
//! cargo run -p updraft_core --example replay_bench -- <directory>
//! ```
//!
//! The output holds only aggregate values, because a collection of
//! recorded flights can hold personal data.

use igcfile::{
    EngineNoiseLevel, ExtensionRecord, ExtensionValue, GroundSpeed, HValue, InvalidExtensionValue,
    Policy, Reader, Record, Tlc, TotalEnergyVario, TrueAirspeed, TrueTrack, WindDirection,
    WindSpeed,
};
use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::path::Path;
use std::time::Duration;
use updraft_aircraft_presets::match_type_name;
use updraft_core::{
    DomainState, FusionInputs, GpsSnapshot, PositionCheck, PositionJumpCheck, Selected,
    SensorFusion, SourceId, SpeedInstrument, Timed, Timestamp, UtcInstant,
};
use updraft_geo::LatLon;
use updraft_polar::{GlidePolar, PolarCoefficients};
use updraft_units::{Angle, EllipsoidAltitude, Length, MslAltitude, PressureAltitude, Speed};

/// Engine noise level above which the engine counts as running.
const ENGINE_RUNNING: f64 = 200.;

/// How long the engine has to have been quiet before scoring resumes.
const ENGINE_SETTLING: Duration = Duration::from_secs(60);

/// How far above the lowest pressure altitude so far the glider counts as
/// airborne.
const AIRBORNE_ALTITUDE_GAIN: Length = Length::from_meters(100.);

/// The wind age buckets by their upper limit.
const WIND_AGE_BUCKETS: [(&str, Duration); 6] = [
    ("0-2 min", Duration::from_secs(2 * 60)),
    ("2-5 min", Duration::from_secs(5 * 60)),
    ("5-10 min", Duration::from_secs(10 * 60)),
    ("10-20 min", Duration::from_secs(20 * 60)),
    ("20-40 min", Duration::from_secs(40 * 60)),
    ("over 40 min", Duration::MAX),
];

/// Track rate below which a sample does not continue a turn, in degrees
/// per second.
const MIN_TURN_RATE: f64 = 3.;

/// How far a turn in one direction has to go to count as circling, in
/// degrees.
const CIRCLING_TURN: f64 = 360.;

/// How long before and after a circling run the samples count as a
/// transition.
const TRANSITION_MARGIN: Duration = Duration::from_secs(20);

fn main() {
    let directory = std::env::args_os()
        .nth(1)
        .expect("usage: replay_bench <directory>");
    let mut paths = std::fs::read_dir(directory)
        .expect("the directory is readable")
        .map(|entry| entry.expect("the directory entry is readable").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("igc"))
        })
        .collect::<Vec<_>>();
    paths.sort();

    let mut bench = Bench::default();
    for path in paths {
        bench.add_file(&path);
    }
    print!("{bench}");
}

#[derive(Clone, Copy)]
enum Scenario {
    Reference,
    NoAirspeedSource,
    GpsOnly,
}

const SCENARIOS: [Scenario; 3] = [
    Scenario::Reference,
    Scenario::NoAirspeedSource,
    Scenario::GpsOnly,
];

impl Scenario {
    fn name(self) -> &'static str {
        match self {
            Self::Reference => "reference",
            Self::NoAirspeedSource => "no airspeed source",
            Self::GpsOnly => "gps only",
        }
    }

    fn inputs(self, sample: &Sample) -> FusionInputs {
        let at = sample.time;
        let gps = GpsSnapshot {
            position: sample.position,
            altitude_msl: sample
                .gnss_altitude
                .map(|altitude| Timed::new(altitude, at)),
            track: Some(Timed::new(sample.track, at)),
            turn_rate: None,
            ground_speed: Some(Timed::new(sample.ground_speed, at)),
            fix_time: None,
        };
        let true_airspeed = match self {
            Self::Reference => current(sample.true_airspeed, at),
            Self::NoAirspeedSource | Self::GpsOnly => DomainState::Unavailable,
        };
        let pressure_altitude = match self {
            Self::Reference | Self::NoAirspeedSource => current(sample.pressure_altitude, at),
            Self::GpsOnly => DomainState::Unavailable,
        };
        FusionInputs {
            gps: current(gps, at),
            true_airspeed,
            pressure_altitude,
        }
    }
}

fn current<T>(value: T, at: Timestamp) -> DomainState<T> {
    DomainState::Current(Selected {
        source: SourceId::InternalGps,
        ingested_at: at,
        value,
    })
}

/// One B record and the wind of the K record that follows it.
struct Sample {
    time: Timestamp,
    position: LatLon,
    track: Angle,
    ground_speed: Speed,
    true_airspeed: Speed,
    pressure_altitude: PressureAltitude,
    gnss_altitude: Option<MslAltitude>,
    recorded_vario: Option<f64>,
    recorded_wind: Option<Wind>,
    /// Whether the sample is in soaring flight, which the bench scores.
    scored: bool,
    phase: Phase,
}

/// The flight phase of a sample, labelled from the recorded track.
///
/// The labels can use later samples, so they are not available to the
/// fusion at the time of the sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Cruise,
    Circling,
    /// Close to a circling run. These samples count only in the cells for
    /// all phases.
    Transition,
}

/// Why the bench does not replay a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Exclusion {
    NoTrueAirspeed,
    NoGroundVelocity,
}

impl fmt::Display for Exclusion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoTrueAirspeed => "no TAS",
            Self::NoGroundVelocity => "no GSP or TRT",
        })
    }
}

/// The wind speed (`WSP`) that LXNAV recorders write, in km/h.
///
/// The extension holds hundredths of a km/h, like `WVE`. `igcfile` has no type
/// for this extension.
struct LxnavWindSpeed;

impl ExtensionValue for LxnavWindSpeed {
    const CODE: Tlc = Tlc::new(*b"WSP");
    type Value = f64;

    fn decode(bytes: &[u8]) -> Option<f64> {
        decimal_digits(bytes).map(|value| f64::from(value) / 100.)
    }

    /// The bench never writes IGC files.
    fn encode(_value: f64, _field: &mut [u8]) -> Result<(), InvalidExtensionValue> {
        Err(InvalidExtensionValue)
    }
}

/// Returns the number that `bytes` spell, or `None` when a byte is not an
/// ASCII digit or the number does not fit in a `u32`.
fn decimal_digits(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

/// Checks that a B record layout declares the extensions that the bench
/// needs.
fn check_fix_layout(layout: &ExtensionRecord) -> Result<(), Exclusion> {
    let declares = |code| layout.entries().iter().any(|entry| entry.code == code);
    if !declares(Tlc::TAS) {
        return Err(Exclusion::NoTrueAirspeed);
    }
    if !declares(Tlc::GSP) || !declares(Tlc::TRT) {
        return Err(Exclusion::NoGroundVelocity);
    }
    Ok(())
}

/// Reads the samples of one recording.
///
/// The IGC reader dates the B records. The bench skips B records with an
/// unreadable extension.
fn parse(recording: Vec<u8>) -> Result<Flight, Exclusion> {
    let mut layout = Err(Exclusion::NoTrueAirspeed);
    let mut samples = Vec::<Sample>::new();
    let mut glider_type = None;
    let mut soaring = SoaringWindow::default();

    for line in Reader::new(recording, Policy::lenient()) {
        let Ok(line) = line else {
            continue;
        };
        match (line.record, line.timestamp) {
            (Record::H(header), _) => {
                if let HValue::GliderType(text) = header.value {
                    glider_type = Some(text.decode().trim().to_owned());
                }
            }
            (Record::I(definition), _) => layout = check_fix_layout(&definition),
            (Record::B(record), Some(timestamp)) => {
                layout?;
                let extensions = &record.extensions;
                let (Some(true_airspeed), Some(ground_speed), Some(track)) = (
                    extensions.get::<TrueAirspeed>(),
                    extensions.get::<GroundSpeed>(),
                    extensions.get::<TrueTrack>(),
                ) else {
                    continue;
                };

                let time = Duration::from_nanos(timestamp.nanoseconds.try_into().unwrap());
                let pressure_altitude = Length::from_meters(f64::from(record.pressure_altitude));
                let engine_noise = extensions.get::<EngineNoiseLevel>().map(f64::from);
                let position = LatLon::from_degrees(record.lat(), record.lon());
                // A zero GNSS altitude means the recorder had no fix.
                let gnss_altitude = (record.gnss_altitude != 0).then(|| {
                    let altitude = Length::from_meters(f64::from(record.gnss_altitude));
                    updraft_egm96::ellipsoidal_to_msl(position, EllipsoidAltitude::new(altitude))
                });
                samples.push(Sample {
                    time: Timestamp::from_millis(time.as_millis().try_into().unwrap()),
                    position,
                    track: Angle::from_degrees(f64::from(track)),
                    ground_speed: Speed::from_kilometers_per_hour(ground_speed),
                    true_airspeed: Speed::from_kilometers_per_hour(true_airspeed),
                    pressure_altitude: PressureAltitude::new(pressure_altitude),
                    gnss_altitude,
                    recorded_vario: extensions.get::<TotalEnergyVario>(),
                    recorded_wind: None,
                    scored: soaring.observe(time, pressure_altitude, engine_noise),
                    phase: Phase::Cruise,
                });
            }
            (Record::K(record), _) => {
                let extensions = &record.extensions;
                let speed = extensions
                    .get::<LxnavWindSpeed>()
                    .or_else(|| extensions.get::<WindSpeed>());
                if let (Some(sample), Some(direction), Some(speed)) =
                    (samples.last_mut(), extensions.get::<WindDirection>(), speed)
                {
                    let direction = Angle::from_degrees(f64::from(direction));
                    let speed = Speed::from_kilometers_per_hour(speed);
                    sample.recorded_wind = Some(Wind::new(direction, speed));
                }
            }
            _ => {}
        }
    }
    label_phases(&mut samples);
    let mut intervals = samples
        .windows(2)
        .map(|pair| pair[1].time.saturating_since(pair[0].time))
        .collect::<Vec<_>>();
    intervals.sort();
    let median_interval = intervals.get(intervals.len() / 2).copied();
    Ok(Flight {
        polar: glider_type.as_deref().and_then(find_polar),
        one_hertz: median_interval == Some(Duration::from_secs(1)),
        samples,
    })
}

struct Flight {
    /// The polar of the recorded glider type at reference mass, without
    /// water and bugs.
    polar: Option<GlidePolar>,
    /// Whether the median fix interval is one second.
    one_hertz: bool,
    samples: Vec<Sample>,
}

impl Flight {
    fn scope(&self) -> Scope {
        Scope {
            vertical_speed: self.one_hertz,
            netto: self.one_hertz && self.polar.is_some(),
        }
    }
}

/// The values that a flight scores besides derived airspeed and wind.
#[derive(Clone, Copy)]
struct Scope {
    /// Vario and vertical speed.
    vertical_speed: bool,
    /// Netto and Relative vario.
    netto: bool,
}

/// Finds the aircraft preset for a glider type and returns its polar.
///
/// Recorders often write the span behind the type, for example "JS-3-18m". This
/// selects the configuration. Otherwise, the first configuration applies.
fn find_polar(glider_type: &str) -> Option<GlidePolar> {
    let result = match_type_name(glider_type)?;
    let mut presets = result.presets.into_iter().chain(result.family.presets);
    let configurations = presets.next()?.configurations;
    let glider_type = glider_type.replace(' ', "").to_lowercase();
    let configuration = configurations
        .iter()
        .find(|configuration| {
            let name = configuration.name.unwrap_or_default().replace(' ', "");
            !name.is_empty() && glider_type.contains(&name.to_lowercase())
        })
        .or(configurations.first())?;
    let polar = configuration.polar;
    let coefficients = PolarCoefficients::from_points(polar.points)?;
    GlidePolar::new(coefficients, polar.reference_mass)
}

/// Labels each sample inside a turn in one direction that reaches
/// [`CIRCLING_TURN`] as circling, and the samples within
/// [`TRANSITION_MARGIN`] of such a turn as a transition.
fn label_phases(samples: &mut [Sample]) {
    let runs = circling_runs(samples);
    for run in &runs {
        let start = samples[run.start]
            .time
            .since_start()
            .saturating_sub(TRANSITION_MARGIN);
        let end = samples[run.end - 1].time.since_start() + TRANSITION_MARGIN;
        for sample in samples.iter_mut() {
            if (start..=end).contains(&sample.time.since_start()) {
                sample.phase = Phase::Transition;
            }
        }
    }
    for run in runs {
        for sample in &mut samples[run] {
            sample.phase = Phase::Circling;
        }
    }
}

/// Finds the sample ranges that turn in one direction by at least
/// [`CIRCLING_TURN`].
fn circling_runs(samples: &[Sample]) -> Vec<Range<usize>> {
    let mut runs = Vec::new();
    let mut start = 0;
    let mut direction = 0.;
    let mut turned = 0.;
    for (index, pair) in samples.windows(2).enumerate() {
        let interval = pair[1].time.saturating_since(pair[0].time).as_secs_f64();
        if interval == 0. {
            continue;
        }
        let change = (pair[1].track - pair[0].track)
            .normalized_signed()
            .as_degrees();
        let turning = (change / interval).abs() >= MIN_TURN_RATE;
        if turning && change.signum() == direction {
            turned += change.abs();
            continue;
        }
        if turned >= CIRCLING_TURN {
            runs.push(start..index + 1);
        }
        start = index;
        direction = if turning { change.signum() } else { 0. };
        turned = if turning { change.abs() } else { 0. };
    }
    if turned >= CIRCLING_TURN {
        runs.push(start..samples.len());
    }
    runs
}

/// Finds the soaring flight: the engine is quiet for the settling time,
/// and the glider is airborne above the lowest altitude so far.
#[derive(Default)]
struct SoaringWindow {
    quiet_since: Option<Duration>,
    lowest: Option<Length>,
}

impl SoaringWindow {
    /// A recording without engine noise has no engine to run.
    fn observe(&mut self, time: Duration, altitude: Length, engine_noise: Option<f64>) -> bool {
        let lowest = match self.lowest {
            Some(lowest) if lowest <= altitude => lowest,
            _ => altitude,
        };
        self.lowest = Some(lowest);
        self.quiet_since = match engine_noise.is_none_or(|noise| noise < ENGINE_RUNNING) {
            true => self.quiet_since.or(Some(time)),
            false => None,
        };
        self.quiet_since
            .is_some_and(|since| time.saturating_sub(since) >= ENGINE_SETTLING)
            && altitude >= lowest + AIRBORNE_ALTITUDE_GAIN
    }
}

/// The wind vector in m/s towards east and north.
#[derive(Clone, Copy)]
struct Wind {
    east: f64,
    north: f64,
}

impl Wind {
    /// Converts the direction that the wind comes from and its speed.
    fn new(direction: Angle, speed: Speed) -> Self {
        let (sin, cos) = direction.sin_cos();
        let speed = speed.as_meters_per_second();
        Self {
            east: -speed * sin,
            north: -speed * cos,
        }
    }

    fn speed(self) -> f64 {
        self.east.hypot(self.north)
    }
}

/// The values of one scenario that are current after a sample.
#[derive(Clone, Copy, Default)]
struct Outputs {
    vario: Option<f64>,
    vertical_speed: Option<f64>,
    netto: Option<f64>,
    relative_vario: Option<f64>,
    estimated_netto: Option<f64>,
    estimated_relative_vario: Option<f64>,
    derived_airspeed: Option<f64>,
    wind: Option<Wind>,
    wind_age: Option<Duration>,
    wind_estimate: Option<Wind>,
}

impl Outputs {
    fn read(fusion: &SensorFusion) -> Self {
        let wind_age = fusion.wind_age();
        let wind_estimate = fusion.wind_estimate().map(|wind| Wind {
            east: wind.east.as_meters_per_second(),
            north: wind.north.as_meters_per_second(),
        });
        let Some(instruments) = fusion.instruments() else {
            return Self {
                wind_age,
                wind_estimate,
                ..Self::default()
            };
        };
        let current = |instrument: Option<SpeedInstrument>| {
            instrument
                .filter(|instrument| !instrument.stale)
                .map(|instrument| instrument.meters_per_second)
        };
        Self {
            vario: current(instruments.vario),
            vertical_speed: current(instruments.vertical_speed),
            netto: current(instruments.netto),
            relative_vario: current(instruments.relative_vario),
            estimated_netto: current(instruments.estimated_netto),
            estimated_relative_vario: current(instruments.estimated_relative_vario),
            derived_airspeed: current(instruments.airspeed),
            wind: instruments.wind.filter(|wind| !wind.stale).map(|wind| {
                let direction = Angle::from_degrees(wind.direction_degrees);
                Wind::new(
                    direction,
                    Speed::from_meters_per_second(wind.speed_meters_per_second),
                )
            }),
            wind_age,
            wind_estimate,
        }
    }
}

/// Error statistics of one value against its reference.
#[derive(Clone, Copy, Default)]
struct Cell {
    /// Scored samples.
    samples: usize,
    /// Scored samples where the value is current.
    available: usize,
    /// Scored samples where the value and its reference are current.
    compared: usize,
    error_sum: f64,
    square_sum: f64,
    /// The lowest and highest RMS of a single flight.
    flight_rms: Option<(f64, f64)>,
}

impl Cell {
    fn add_scalar(&mut self, estimate: Option<f64>, reference: Option<f64>) {
        self.add(estimate, reference, |estimate, reference| {
            let error = estimate - reference;
            (error, error * error)
        });
    }

    /// Takes the bias from the wind speed and the RMS from the vector.
    fn add_wind(&mut self, estimate: Option<Wind>, reference: Option<Wind>) {
        self.add(estimate, reference, |estimate, reference| {
            let east = estimate.east - reference.east;
            let north = estimate.north - reference.north;
            (
                estimate.speed() - reference.speed(),
                east * east + north * north,
            )
        });
    }

    fn add<T: Copy>(
        &mut self,
        estimate: Option<T>,
        reference: Option<T>,
        errors: impl FnOnce(T, T) -> (f64, f64),
    ) {
        self.samples += 1;
        self.available += usize::from(estimate.is_some());
        if let Some((estimate, reference)) = estimate.zip(reference) {
            let (error, square) = errors(estimate, reference);
            self.compared += 1;
            self.error_sum += error;
            self.square_sum += square;
        }
    }

    /// Pools the samples of one flight.
    fn merge(&mut self, flight: &Self) {
        self.samples += flight.samples;
        self.available += flight.available;
        self.compared += flight.compared;
        self.error_sum += flight.error_sum;
        self.square_sum += flight.square_sum;
        if let Some(rms) = flight.rms() {
            let (min, max) = self.flight_rms.unwrap_or((rms, rms));
            self.flight_rms = Some((min.min(rms), max.max(rms)));
        }
    }

    fn rms(&self) -> Option<f64> {
        (self.compared > 0).then(|| (self.square_sum / self.compared as f64).sqrt())
    }

    fn availability(&self) -> String {
        match self.samples {
            0 => "-".to_owned(),
            samples => format!("{:.1}%", 100. * self.available as f64 / samples as f64),
        }
    }

    fn errors(&self) -> String {
        let (Some(rms), Some((min, max))) = (self.rms(), self.flight_rms) else {
            return format!("{:7} {:>6} {:>6} {:>6} {:>6}", 0, "-", "-", "-", "-");
        };
        let bias = self.error_sum / self.compared as f64;
        format!(
            "{:7} {bias:+6.2} {rms:6.2} {min:6.2} {max:6.2}",
            self.compared
        )
    }
}

/// The cells of one scenario and phase.
#[derive(Clone, Copy, Default)]
struct ValueCells {
    vario: Cell,
    vertical_speed: Cell,
    netto: Cell,
    relative_vario: Cell,
    estimated_netto: Cell,
    estimated_relative_vario: Cell,
    derived_airspeed: Cell,
    wind: Cell,
}

impl ValueCells {
    const COUNT: usize = 8;

    fn add(&mut self, estimate: &Outputs, reference: &Outputs, sample: &Sample, scope: Scope) {
        let true_airspeed = sample.true_airspeed.as_meters_per_second();
        if scope.vertical_speed {
            self.vario.add_scalar(estimate.vario, reference.vario);
            self.vertical_speed
                .add_scalar(estimate.vertical_speed, reference.vario);
        }
        if scope.netto {
            self.netto.add_scalar(estimate.netto, reference.netto);
            self.relative_vario
                .add_scalar(estimate.relative_vario, reference.relative_vario);
            self.estimated_netto
                .add_scalar(estimate.estimated_netto, reference.netto);
            self.estimated_relative_vario
                .add_scalar(estimate.estimated_relative_vario, reference.relative_vario);
        }
        self.derived_airspeed
            .add_scalar(estimate.derived_airspeed, Some(true_airspeed));
        self.wind.add_wind(estimate.wind, reference.wind);
    }

    fn merge(&mut self, flight: &Self) {
        self.vario.merge(&flight.vario);
        self.vertical_speed.merge(&flight.vertical_speed);
        self.netto.merge(&flight.netto);
        self.relative_vario.merge(&flight.relative_vario);
        self.estimated_netto.merge(&flight.estimated_netto);
        self.estimated_relative_vario
            .merge(&flight.estimated_relative_vario);
        self.derived_airspeed.merge(&flight.derived_airspeed);
        self.wind.merge(&flight.wind);
    }

    fn rows(&self) -> [(&'static str, &Cell); Self::COUNT] {
        [
            ("vario", &self.vario),
            ("vertical speed", &self.vertical_speed),
            ("netto", &self.netto),
            ("relative vario", &self.relative_vario),
            ("estimated netto", &self.estimated_netto),
            ("estimated relative vario", &self.estimated_relative_vario),
            ("derived airspeed", &self.derived_airspeed),
            ("wind", &self.wind),
        ]
    }
}

/// The cells of one scenario.
#[derive(Clone, Copy, Default)]
struct ScenarioCells {
    cruise: ValueCells,
    circling: ValueCells,
    all: ValueCells,
}

impl ScenarioCells {
    fn add(&mut self, estimate: &Outputs, reference: &Outputs, sample: &Sample, scope: Scope) {
        self.all.add(estimate, reference, sample, scope);
        match sample.phase {
            Phase::Cruise => self.cruise.add(estimate, reference, sample, scope),
            Phase::Circling => self.circling.add(estimate, reference, sample, scope),
            Phase::Transition => {}
        }
    }

    fn merge(&mut self, flight: &Self) {
        self.cruise.merge(&flight.cruise);
        self.circling.merge(&flight.circling);
        self.all.merge(&flight.all);
    }

    fn phases(&self) -> [(&'static str, &ValueCells); 3] {
        [
            ("cruise", &self.cruise),
            ("circling", &self.circling),
            ("all", &self.all),
        ]
    }
}

/// Derived airspeed and wind cells of one wind age bucket.
#[derive(Clone, Copy, Default)]
struct WindAgeCells {
    derived_airspeed: Cell,
    wind: Cell,
}

impl WindAgeCells {
    /// Derives airspeed from the ground velocity and the internal wind
    /// estimate.
    fn add(&mut self, estimate: &Outputs, reference: &Outputs, sample: &Sample) {
        let (sin, cos) = sample.track.sin_cos();
        let ground_speed = sample.ground_speed.as_meters_per_second();
        let air_speed = estimate
            .wind_estimate
            .map(|wind| (ground_speed * sin - wind.east).hypot(ground_speed * cos - wind.north));
        let true_airspeed = sample.true_airspeed.as_meters_per_second();
        self.derived_airspeed
            .add_scalar(air_speed, Some(true_airspeed));
        self.wind.add_wind(estimate.wind_estimate, reference.wind);
    }

    fn merge(&mut self, flight: &Self) {
        self.derived_airspeed.merge(&flight.derived_airspeed);
        self.wind.merge(&flight.wind);
    }

    fn rows(&self) -> [(&'static str, &Cell); 2] {
        [
            ("derived airspeed", &self.derived_airspeed),
            ("wind", &self.wind),
        ]
    }
}

/// The cells of one flight, or of all flights.
#[derive(Default)]
struct Results {
    scenarios: [ScenarioCells; SCENARIOS.len()],
    wind_ages: [WindAgeCells; WIND_AGE_BUCKETS.len()],
    recorded_vario: Cell,
    recorded_wind: Cell,
}

impl Results {
    /// Feeds every sample to every scenario, so that the fusion state
    /// matches a full flight, and scores the samples in soaring flight.
    fn replay(flight: &Flight) -> Self {
        let mut results = Self::default();
        let scope = flight.scope();
        let mut fusions = SCENARIOS.map(|_| SensorFusion::default());
        if let Some(polar) = flight.polar {
            for fusion in &mut fusions {
                fusion.set_polar(Some(polar));
            }
        }
        for sample in &flight.samples {
            let outputs: [Outputs; SCENARIOS.len()] = std::array::from_fn(|index| {
                fusions[index].update(SCENARIOS[index].inputs(sample));
                Outputs::read(&fusions[index])
            });
            if !sample.scored {
                continue;
            }
            let reference = &outputs[0];
            for (cells, estimate) in results.scenarios.iter_mut().zip(&outputs) {
                cells.add(estimate, reference, sample, scope);
            }
            let estimate = &outputs[1];
            if let Some(age) = estimate.wind_age {
                let bucket = WIND_AGE_BUCKETS
                    .iter()
                    .position(|(_, limit)| age < *limit)
                    .expect("the last bucket has no limit");
                results.wind_ages[bucket].add(estimate, reference, sample);
            }
            if scope.vertical_speed {
                results
                    .recorded_vario
                    .add_scalar(reference.vario, sample.recorded_vario);
            }
            if sample.recorded_wind.is_some() {
                results
                    .recorded_wind
                    .add_wind(reference.wind, sample.recorded_wind);
            }
        }
        results
    }

    fn merge(&mut self, flight: &Self) {
        for (cells, flight) in self.scenarios.iter_mut().zip(&flight.scenarios) {
            cells.merge(flight);
        }
        for (cells, flight) in self.wind_ages.iter_mut().zip(&flight.wind_ages) {
            cells.merge(flight);
        }
        self.recorded_vario.merge(&flight.recorded_vario);
        self.recorded_wind.merge(&flight.recorded_wind);
    }
}

/// Aggregate results over all replayed files.
#[derive(Default)]
struct Bench {
    included: usize,
    without_polar: usize,
    not_one_hertz: usize,
    excluded: BTreeMap<Exclusion, usize>,
    position_jumps: usize,
    results: Results,
}

impl Bench {
    fn add_file(&mut self, path: &Path) {
        let recording = std::fs::read(path).expect("the recording is readable");
        match parse(recording) {
            Ok(flight) => {
                self.included += 1;
                self.without_polar += usize::from(flight.polar.is_none());
                self.not_one_hertz += usize::from(!flight.one_hertz);
                // The IGC fix time takes the place of the fix UTC, because
                // only the differences between fixes matter.
                let mut check = PositionJumpCheck::default();
                for sample in &flight.samples {
                    let milliseconds = sample.time.since_start().as_millis();
                    let utc = UtcInstant::from_unix_milliseconds(milliseconds.try_into().unwrap());
                    let check = check.observe(utc, sample.position);
                    self.position_jumps += usize::from(matches!(check, PositionCheck::Jump(_)));
                }
                self.results.merge(&Results::replay(&flight));
            }
            Err(exclusion) => *self.excluded.entry(exclusion).or_default() += 1,
        }
    }
}

impl fmt::Display for Bench {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let excluded = self.excluded.values().sum::<usize>();
        write!(
            f,
            "files: {} included ({} without a polar, {} not 1 Hz), {excluded} excluded",
            self.included, self.without_polar, self.not_one_hertz,
        )?;
        for (exclusion, count) in &self.excluded {
            write!(f, ", {count} {exclusion}")?;
        }
        writeln!(f)?;
        writeln!(f, "position jumps: {}", self.position_jumps)?;
        writeln!(f)?;
        writeln!(
            f,
            "scenario            value                    phase      avail       n   bias    rms    min    max"
        )?;
        for (scenario, cells) in SCENARIOS.iter().zip(&self.results.scenarios) {
            for index in 0..ValueCells::COUNT {
                for (phase, cells) in cells.phases() {
                    let (value, cell) = cells.rows()[index];
                    writeln!(
                        f,
                        "{:19} {value:24} {phase:8} {:>7} {}",
                        scenario.name(),
                        cell.availability(),
                        cell.errors(),
                    )?;
                }
            }
        }
        writeln!(f)?;
        writeln!(
            f,
            "no airspeed source by wind age            n   bias    rms    min    max"
        )?;
        for index in 0..2 {
            for ((bucket, _), cells) in WIND_AGE_BUCKETS.iter().zip(&self.results.wind_ages) {
                let (value, cell) = cells.rows()[index];
                writeln!(f, "{value:18} {bucket:15} {}", cell.errors())?;
            }
        }
        writeln!(f)?;
        writeln!(
            f,
            "reference against the recorder           n   bias    rms    min    max"
        )?;
        for (value, cell) in [
            ("vario", &self.results.recorded_vario),
            ("wind", &self.results.recorded_wind),
        ] {
            writeln!(f, "{value:34} {}", cell.errors())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glider_type_selects_the_configuration_with_its_span() {
        let polar = |glider_type| find_polar(glider_type).expect("a preset has this type");
        assert_ne!(polar("JS-3-18m"), polar("JS-3-15m"));
        assert_eq!(polar("JS3 18 m"), polar("JS-3-18m"));
        assert!(find_polar("Cessna 172").is_none());
    }

    #[test]
    fn committed_fixtures() {
        let testdata = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let mut bench = Bench::default();
        bench.add_file(&testdata.join("weglide_1141558.igc"));
        bench.add_file(&testdata.join("weglide_1015312.igc"));

        insta::assert_snapshot!(bench.to_string());
    }
}
