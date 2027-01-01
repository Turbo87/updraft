use crate::AirspaceStatus;
use crate::external_device::PublishedExternalDevice;
use crate::fix::FixTime as CoreFixTime;
use crate::settings::Settings;
use crate::traffic::TrafficUpdate;
use serde::{Deserialize, Serialize};
use updraft_units::Speed;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LatLon {
    pub latitude_degrees: f64,
    pub longitude_degrees: f64,
}

impl From<updraft_geo::LatLon> for LatLon {
    fn from(position: updraft_geo::LatLon) -> Self {
        Self {
            latitude_degrees: position.latitude().as_degrees(),
            longitude_degrees: position.longitude().as_degrees(),
        }
    }
}

impl From<LatLon> for updraft_geo::LatLon {
    fn from(position: LatLon) -> Self {
        Self::from_degrees(position.latitude_degrees, position.longitude_degrees)
    }
}

/// A canonical GPS fix time at the frontend boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FixTime {
    UtcInstant {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        unix_milliseconds: i64,
    },
    UtcTimeOfDay {
        milliseconds_since_midnight: u32,
    },
}

impl From<CoreFixTime> for FixTime {
    fn from(value: CoreFixTime) -> Self {
        match value {
            CoreFixTime::UtcInstant(time) => Self::UtcInstant {
                unix_milliseconds: time.unix_milliseconds(),
            },
            CoreFixTime::UtcTimeOfDay(time) => Self::UtcTimeOfDay {
                milliseconds_since_midnight: time.milliseconds_since_midnight(),
            },
        }
    }
}

/// The selected GPS domain at the frontend boundary.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GpsInstruments {
    pub position: LatLon,
    pub altitude_meters: Option<f64>,
    pub ground_speed_meters_per_second: Option<f64>,
    pub track_degrees: Option<f64>,
    /// Ground-track turn rate, clockwise positive.
    pub turn_rate_degrees_per_second: Option<f64>,
    pub fix_time: Option<FixTime>,
    pub stale: bool,
}

/// An altitude with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AltitudeInstrument {
    pub meters: f64,
    pub stale: bool,
}

/// A speed with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SpeedInstrument {
    pub meters_per_second: f64,
    pub stale: bool,
}

/// The sun's position at ownship with the ownship location freshness.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SolarPositionInstruments {
    pub azimuth_degrees: f64,
    pub elevation_degrees: f64,
    pub stale: bool,
}

/// Values that the sensor-fusion estimate derives from selected sensor data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedInstruments {
    pub raw_vertical_speed: Option<SpeedInstrument>,
    pub vertical_speed: Option<SpeedInstrument>,
    pub vario: Option<SpeedInstrument>,
    pub average_vario: Option<SpeedInstrument>,
    pub wind: Option<DerivedWindInstruments>,
    pub airspeed: Option<SpeedInstrument>,
    pub heading: Option<DerivedHeadingInstruments>,
    pub altitude: Option<DerivedAltitudeInstruments>,
    pub bank: Option<DerivedBankInstruments>,
    pub netto: Option<SpeedInstrument>,
    pub relative_vario: Option<SpeedInstrument>,
    pub estimated_netto: Option<SpeedInstrument>,
    pub estimated_relative_vario: Option<SpeedInstrument>,
}

/// Derived wind values with their shared freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedWindInstruments {
    /// Direction that the wind comes from.
    pub direction_degrees: f64,
    pub speed_meters_per_second: f64,
    pub stale: bool,
}

/// Derived heading with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedHeadingInstruments {
    pub degrees: f64,
    pub stale: bool,
}

/// Derived altitude with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedAltitudeInstruments {
    pub altitude_msl_meters: f64,
    pub stale: bool,
}

/// Derived bank angle with its freshness state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DerivedBankInstruments {
    pub angle_degrees: f64,
    pub stale: bool,
}

/// Fast-changing instrument values grouped by source-selection domain.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Instruments {
    pub gps: Option<GpsInstruments>,
    pub pressure_altitude: Option<AltitudeInstrument>,
    pub true_airspeed: Option<SpeedInstrument>,
    pub derived: Option<Box<DerivedInstruments>>,
    pub terrain_elevation: Option<AltitudeInstrument>,
    pub altitude_agl: Option<AltitudeInstrument>,
    pub solar_position: Option<SolarPositionInstruments>,
}

impl Instruments {
    pub fn as_topic(&self) -> Topic {
        Topic::Instruments(self.clone())
    }

    /// The vario, or the vertical speed without a fresh vario. It is `None` when both are stale.
    ///
    /// This is the fresh value of the Vario infobox.
    pub fn fresh_vario(&self) -> Option<Speed> {
        let derived = self.derived.as_ref()?;
        [derived.vario, derived.vertical_speed]
            .into_iter()
            .flatten()
            .find(|value| !value.stale)
            .map(|value| Speed::from_meters_per_second(value.meters_per_second))
    }
}

/// The newest sample of the current flight recording.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Trail {
    /// The UTC of the first sample in Unix milliseconds. It identifies the
    /// recording.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub recording_start: i64,
    pub sample: TrailSample,
    /// The maximum MSL altitude of all samples of the recording.
    pub max_altitude_msl_meters: Option<f64>,
    /// The maximum AGL altitude of all samples of the recording.
    pub max_altitude_agl_meters: Option<f64>,
}

impl Trail {
    /// Returns the trail with `sample` as the newest sample. `previous` is the
    /// trail of the same recording, or `None` for the first sample.
    pub(crate) fn new(previous: Option<Trail>, sample: TrailSample) -> Self {
        let max = |previous: Option<f64>, value: Option<f64>| {
            previous.into_iter().chain(value).reduce(f64::max)
        };
        let recording_start = previous.map(|trail| trail.recording_start);
        Self {
            recording_start: recording_start.unwrap_or(sample.unix_milliseconds),
            sample,
            max_altitude_msl_meters: max(
                previous.and_then(|trail| trail.max_altitude_msl_meters),
                sample.altitude_msl_meters,
            ),
            max_altitude_agl_meters: max(
                previous.and_then(|trail| trail.max_altitude_agl_meters),
                sample.altitude_agl_meters,
            ),
        }
    }
}

/// A confirmed engine run. The trail shows it, unless the pilot removed it.
///
/// The segments that end after the start and not after the stop belong to the engine run.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TrailEngineRun {
    /// The UTC of the first sample with engine noise in Unix milliseconds.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub start: i64,
    /// The MSL altitude of the sample at the start, or `None` without a fresh altitude.
    pub start_altitude_msl_meters: Option<f64>,
    /// The UTC of the last sample with engine noise in Unix milliseconds, or `None` while the
    /// engine runs.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub stop: Option<i64>,
    /// The MSL altitude of the sample at the stop, or `None` while the engine runs and without a
    /// fresh altitude.
    pub stop_altitude_msl_meters: Option<f64>,
    /// Whether the engine run is a part of a self-launch, which ends with the release.
    pub is_self_launch: bool,
    /// Whether the engine run started after the release of the present flight. With an unknown
    /// release, the takeoff counts, or the first sample when the recording starts in the air.
    ///
    /// This is `false` before the takeoff is confirmed, after a confirmed landing, and for a
    /// self-launch.
    pub is_in_free_flight: bool,
}

impl TrailEngineRun {
    pub(crate) fn new(run: &crate::EngineRun, is_in_free_flight: bool) -> Self {
        Self {
            start: run.start.utc.unix_milliseconds(),
            start_altitude_msl_meters: altitude_msl_meters(&run.start),
            stop: run.stop.map(|sample| sample.utc.unix_milliseconds()),
            stop_altitude_msl_meters: run.stop.as_ref().and_then(altitude_msl_meters),
            is_self_launch: run.is_self_launch,
            is_in_free_flight,
        }
    }
}

/// One flight recording sample at the frontend boundary.
///
/// A value is `None` when it was unavailable or stale.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TrailSample {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unix_milliseconds: i64,
    pub position: LatLon,
    pub altitude_msl_meters: Option<f64>,
    /// The MSL altitude above the terrain elevation, or the MSL altitude
    /// when the terrain elevation is not available.
    pub altitude_agl_meters: Option<f64>,
    pub vario_meters_per_second: Option<f64>,
    pub vertical_speed_meters_per_second: Option<f64>,
    pub netto_meters_per_second: Option<f64>,
    pub relative_vario_meters_per_second: Option<f64>,
    pub estimated_netto_meters_per_second: Option<f64>,
    pub estimated_relative_vario_meters_per_second: Option<f64>,
}

impl TrailSample {
    pub fn new(sample: &crate::Sample, terrain_elevation_meters: Option<f64>) -> Self {
        let altitude_msl_meters = altitude_msl_meters(sample);
        let speed = |speed: Option<updraft_units::Speed>| speed.map(|s| s.as_meters_per_second());
        Self {
            unix_milliseconds: sample.utc.unix_milliseconds(),
            position: sample.position.into(),
            altitude_msl_meters,
            altitude_agl_meters: altitude_msl_meters
                .map(|altitude| altitude - terrain_elevation_meters.unwrap_or(0.0)),
            vario_meters_per_second: speed(sample.vario),
            vertical_speed_meters_per_second: speed(sample.vertical_speed),
            netto_meters_per_second: speed(sample.netto),
            relative_vario_meters_per_second: speed(sample.relative_vario),
            estimated_netto_meters_per_second: speed(sample.estimated_netto),
            estimated_relative_vario_meters_per_second: speed(sample.estimated_relative_vario),
        }
    }
}

fn altitude_msl_meters(sample: &crate::Sample) -> Option<f64> {
    let altitude = sample.altitude_msl?;
    Some(altitude.into_inner().as_meters())
}

/// What the samples of the current flight recording show about the flight.
///
/// All times are fix UTC in Unix milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FlightState {
    /// `None` until the samples show whether the glider is on the ground or in
    /// the air.
    pub airborne: Option<Airborne>,
    /// The confirmed takeoff of the latest flight. This is the estimated
    /// liftoff and not the start of the ground roll.
    ///
    /// `None` before the first takeoff, and when the recording starts in the
    /// air.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub takeoff: Option<i64>,
    /// The confirmed landing of the latest flight. The next confirmed takeoff
    /// removes it.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub landing: Option<i64>,
    /// `None` while the glider is not confirmed as airborne, after a start in
    /// the air, and when a gap in the samples hides the takeoff or the release.
    pub launch_in_progress: Option<LaunchInProgress>,
    /// The method of the latest launch. It stays after the release until the
    /// next confirmed takeoff.
    ///
    /// `None` before the first takeoff and after a start in the air. A gap in
    /// the samples or a landing removes a provisional method.
    pub launch_method: Option<LaunchMethod>,
    /// The confirmed release of the latest flight. The next confirmed takeoff
    /// removes it.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub release: Option<i64>,
    /// `None` while the glider is not confirmed as airborne, and until the
    /// samples show whether it circles. A gap in the samples or a repeated
    /// position for more than 30 seconds also removes the value.
    pub turn: Option<Turn>,
    /// The present figure-eight pattern. It is independent of `turn`, which
    /// still shows circling during the pattern.
    ///
    /// `None` without a pattern, and while `turn` is `None`.
    pub figure_eight: Option<FigureEight>,
    /// `None` until the engine noise level shows an engine run, and again after
    /// more than 30 seconds without a noise level. It does not mean that the
    /// engine is off, because the noise level does not show each engine.
    pub engine_running: Option<EngineRunning>,
}

/// Whether the glider is in the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Airborne {
    pub value: bool,
    /// The estimated start of this value, or the first sample when the
    /// recording starts with this value.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub since: i64,
    pub status: FlightStateStatus,
}

/// Whether the launch of the glider continues.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LaunchInProgress {
    pub value: bool,
    /// The takeoff, or the estimated release.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub since: i64,
    /// A release is first provisional. The launch can then continue again.
    pub status: FlightStateStatus,
}

/// How the glider gets into the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct LaunchMethod {
    pub value: LaunchMethodValue,
    /// An aerotow is provisional until the other methods are excluded. A
    /// self-launch is provisional until the engine run is confirmed.
    pub status: FlightStateStatus,
}

/// The method of a launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum LaunchMethodValue {
    Winch,
    /// Each launch without the climb of a winch launch and without an engine
    /// run at the takeoff. It includes self-launches with an engine that the
    /// noise level does not show.
    Aerotow,
    SelfLaunch,
}

/// Whether the glider circles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Turn {
    pub value: TurnValue,
    /// The estimated start of this value. It is not before the takeoff.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub since: i64,
    /// Circling is provisional from the start of the turn and confirmed after
    /// 180 degrees. Straight flight is always confirmed.
    pub status: FlightStateStatus,
}

/// A pattern of turns to alternating sides in one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct FigureEight {
    /// The estimated start of the first turn. It is not before the takeoff.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub since: i64,
}

/// Whether the engine runs, from the engine noise level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EngineRunning {
    /// `false` only after a confirmed engine run.
    pub value: bool,
    /// The start of the noise, or its end when the engine stopped.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub since: i64,
    /// An engine run is first provisional, because other noise is usually
    /// shorter. A stop is always confirmed.
    pub status: FlightStateStatus,
}

/// The direction of circling, or straight flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum TurnValue {
    /// Flight without circling. It includes course changes of less than 180
    /// degrees.
    Straight,
    CirclingLeft,
    CirclingRight,
}

/// Whether a detected value can still change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum FlightStateStatus {
    /// The value can change its start time or disappear again.
    Provisional,
    /// The value is final until the movement of the glider changes.
    Confirmed,
}

/// The contest routes and scores of the current flight recording.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Contest {
    /// The UTC of the first sample in Unix milliseconds. It identifies the
    /// recording.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub recording_start: i64,
    /// `None` until the first calculation for this recording is complete.
    pub result: Option<Box<ContestResult>>,
}

/// The complete result of one calculation.
///
/// [`aeroscore::Routes`] describes the routes and the scores of each contest.
/// The projections use only the current part of the flight.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ContestResult {
    /// The UTC of the last fix that the calculation used, in Unix
    /// milliseconds.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub last_fix: i64,
    /// The best scores of all parts of the flight.
    pub best: ContestScores,
    /// The last part of the flight, or `None` when the flight has only one part.
    pub current_part: Option<ContestPart>,
    /// `None` when a value for the glide to home is missing, or when the wind
    /// prevents the glide.
    pub home_projection: Option<HomeProjection>,
    /// The largest FAI triangle that the glider can still complete. `None`
    /// when no triangle is larger than the completed one.
    pub closing_triangle: Option<ClosingRoute>,
    /// The out-and-return with the longest leg that the glider can still
    /// complete. `None` when no leg is longer than the completed one.
    pub closing_out_and_return: Option<ClosingRoute>,
}

/// One part of a flight that position jumps or engine runs divide.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ContestPart {
    /// The UTC of the first fix, in Unix milliseconds.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub start: i64,
    pub scores: ContestScores,
}

/// The free distance if the glider flies home now.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct HomeProjection {
    /// The distance that the glider must fly without a loss of altitude before
    /// it can glide home. It is 0 when the glider can glide home now.
    pub level_distance_meters: f64,
    pub free_distance_5_turnpoints: ProjectedRoute,
    pub free_distance_3_turnpoints: ProjectedRoute,
}

/// A free distance route that can finish on the way home.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ProjectedRoute {
    pub distance_meters: f64,
    /// The recorded points in time order. They include the finish when the way
    /// home does not give a longer route.
    pub points: Vec<ContestRoutePoint>,
    /// The finish when it is at home or on the way home.
    pub finish_on_way_home: Option<LatLon>,
}

/// A closed route that is complete when the glider is back at the start.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ClosingRoute {
    /// The distance of the complete route.
    pub distance_meters: f64,
    pub start: ContestRoutePoint,
    /// The recorded turnpoints in time order.
    pub turnpoints: Vec<ContestRoutePoint>,
    /// The distance from the last fix to the start.
    pub distance_to_start_meters: f64,
    /// The direction from the last fix to the start, from 0 to 360 and
    /// clockwise from true north.
    pub bearing_to_start_degrees: f64,
    /// The lowest altitude that the contests permit at the finish: 1000 m below
    /// the altitude of the start. It can be below the ground.
    pub min_finish_altitude_msl_meters: f64,
}

/// The routes and the points of all contests.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ContestScores {
    /// The best route of each kind that has a distance above zero.
    ///
    /// When a flight has more than one part, a score can use a route that is not
    /// the best one of its kind. The list then also contains this route.
    pub routes: Vec<ContestRoute>,
    pub weglide_free: ContestScore,
    pub dmst_free: ContestScore,
    pub olc_plus: ContestScore,
    pub weglide_speed: ContestScore,
    pub dmst_speed: ContestScore,
    pub speed_olc: ContestScore,
}

/// The points of one contest.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ContestScore {
    /// The points for a handicap of 100, without rounding.
    pub points: f64,
    /// The routes that give the points, as indices into
    /// [`ContestScores::routes`] that count from 0.
    pub routes: Vec<usize>,
}

/// A route through recorded fixes that obeys the rules of an online contest.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ContestRoute {
    pub kind: ContestRouteKind,
    /// The scored distance. For an FAI triangle, this is the perimeter
    /// between the turnpoints. For an out-and-return, it is two times the
    /// longer leg.
    pub distance_meters: f64,
    /// The start, the turnpoints, and the finish in time order.
    ///
    /// In a closed route, the same fix can occur two times, for example as
    /// the start and the first turnpoint.
    pub points: Vec<ContestRoutePoint>,
}

/// The kind of a contest route.
///
/// [`aeroscore::ContestOptimizer`] describes the complete rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub enum ContestRouteKind {
    /// A route with at most 5 turnpoints.
    FreeDistance5Turnpoints,
    /// A route with at most 3 turnpoints.
    FreeDistance3Turnpoints,
    /// A closed route around three turnpoints with legs of similar length.
    FaiTriangle,
    /// A closed route with one turnpoint.
    OutAndReturn,
    /// A line between two fixes.
    StraightLine,
    /// A line from the first fix of the flight, or from the first fix after a
    /// position jump.
    OlcDistance,
    /// A route with at most 2 turnpoints that takes at most 2 hours. The finish
    /// is at least as high as the start.
    Speed2Turnpoints,
    /// A route with at most 3 turnpoints that takes at most 2 hours. The finish
    /// is at least as high as the start.
    Speed3Turnpoints,
}

/// A recorded fix that is a point of a contest route.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ContestRoutePoint {
    /// The UTC of the fix.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub unix_milliseconds: i64,
    pub position: LatLon,
}

/// One group of client-visible state.
///
/// Topics are grouped by how often they change, so a fast instrument
/// update does not pay to re-serialize slow-changing state.
/// Most topics carry complete state. Traffic sends a complete onboarding
/// snapshot and then sends deltas.
///
/// Adjacently tagged so the wire form is `{ topic, value }` in both JSON
/// and the generated TypeScript. An internally tagged enum would generate
/// an intersection type, which is awkward to narrow on in the frontend.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "topic", content = "value", rename_all = "camelCase")]
pub enum Topic {
    Navigation(Option<crate::Navigation>),
    PinnedTargets(Vec<crate::PinnedTarget>),
    /// The open task.
    Task(Box<crate::PublishedTask>),
    /// The tasks that are not open, in any order. A replay has none.
    OtherTasks(Vec<crate::OtherTask>),
    TaskSaveFailed(bool),
    TaskValues(crate::TaskValues),
    /// The time of the start that the pilot can accept or ignore, or `None` when the app must not ask.
    DetectedStart(Option<crate::TaskTime>),
    /// `None` when no question is open.
    FlightBoundaryQuestion(Option<crate::FlightBoundaryQuestion>),
    RecentTargets(Vec<crate::RecentTarget>),
    Instruments(Instruments),
    Settings(Settings),
    Aircraft(crate::PublishedAircraftProfiles),
    Pilots(crate::Pilots),
    ExternalDevices(Vec<PublishedExternalDevice>),
    Airspace(AirspaceStatus),
    Waypoints(crate::WaypointStatus),
    Traffic(TrafficUpdate),
    TrafficRecords(crate::TrafficRecords),
    Qnh(crate::Qnh),
    GlidePerformance(crate::PublishedGlidePerformance),
    Load(crate::PublishedLoad),
    /// `None` when no flight recording exists.
    Trail(Option<Trail>),
    /// All confirmed engine runs of the flight recording in time order, also the removed ones.
    ///
    /// The list is empty when the active aircraft has no engine.
    TrailEngineRuns(Vec<TrailEngineRun>),
    /// The starts of the engine runs that the pilot removed, as UTC in Unix milliseconds.
    ///
    /// The list can have runs that are not in [`Self::TrailEngineRuns`], for example after a replay
    /// went back to a time before the run.
    RemovedEngineRuns(#[cfg_attr(feature = "ts", ts(type = "number[]"))] Vec<i64>),
    /// `None` when no flight recording exists.
    Contest(Option<Contest>),
    /// `None` when no flight recording exists.
    FlightState(Option<FlightState>),
    /// `None` in normal mode. The shell publishes this topic, because it owns the mode clock.
    Replay(Option<crate::ReplayStatus>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Locale;
    use crate::traffic::{
        PublishedTrafficTarget, TrafficAlarmLevel, TrafficDelta, TrafficTarget, TrafficTargetId,
        TrafficTargetIdType, TrafficType, TrafficUpdate,
    };
    use crate::{AirspaceLoadError, AirspaceStatus};
    use claims::assert_none;
    use updraft_geo::LatLon as GeoLatLon;
    use updraft_units::{Angle, Length, MslAltitude};

    fn published_target(id_type: TrafficTargetIdType) -> PublishedTrafficTarget {
        TrafficTarget {
            climb: None,
            id: TrafficTargetId {
                id_type,
                value: 0xABC123,
            },
            position: GeoLatLon::from_degrees(50.832, 6.189),
            altitude_msl: Some(MslAltitude::new(Length::from_meters(350.0))),
            altitude_source: None,
            traffic_type: TrafficType::Glider,
            track: Some(Angle::from_degrees(90.0)),
            ground_speed: Some(Speed::from_meters_per_second(30.0)),
            alarm_level: TrafficAlarmLevel::Low,
            stale: false,
        }
        .into()
    }

    #[test]
    fn topic_serializes_to_tagged_camel_case_json() {
        let topic = Instruments {
            solar_position: Some(SolarPositionInstruments {
                azimuth_degrees: 194.3,
                elevation_degrees: 39.9,
                stale: false,
            }),
            terrain_elevation: Some(AltitudeInstrument {
                meters: 100.0,
                stale: false,
            }),
            altitude_agl: Some(AltitudeInstrument {
                meters: 200.0,
                stale: false,
            }),
            gps: Some(GpsInstruments {
                position: LatLon {
                    latitude_degrees: 50.823,
                    longitude_degrees: 6.186,
                },
                altitude_meters: None,
                ground_speed_meters_per_second: Some(45.0),
                track_degrees: Some(270.0),
                turn_rate_degrees_per_second: None,
                fix_time: Some(FixTime::UtcInstant {
                    unix_milliseconds: 1_767_268_800_000,
                }),
                stale: false,
            }),
            pressure_altitude: Some(AltitudeInstrument {
                meters: 1_000.0,
                stale: true,
            }),
            true_airspeed: Some(SpeedInstrument {
                meters_per_second: 50.0,
                stale: false,
            }),
            derived: Some(Box::new(DerivedInstruments {
                raw_vertical_speed: Some(SpeedInstrument {
                    meters_per_second: 1.2,
                    stale: false,
                }),
                vertical_speed: Some(SpeedInstrument {
                    meters_per_second: 1.1,
                    stale: false,
                }),
                vario: Some(SpeedInstrument {
                    meters_per_second: 1.5,
                    stale: true,
                }),
                average_vario: Some(SpeedInstrument {
                    meters_per_second: 1.4,
                    stale: false,
                }),
                wind: Some(DerivedWindInstruments {
                    direction_degrees: 240.0,
                    speed_meters_per_second: 5.0,
                    stale: false,
                }),
                airspeed: Some(SpeedInstrument {
                    meters_per_second: 28.0,
                    stale: false,
                }),
                heading: Some(DerivedHeadingInstruments {
                    degrees: 265.0,
                    stale: false,
                }),
                altitude: Some(DerivedAltitudeInstruments {
                    altitude_msl_meters: 1_234.5,
                    stale: false,
                }),
                bank: Some(DerivedBankInstruments {
                    angle_degrees: -42.0,
                    stale: false,
                }),
                netto: Some(SpeedInstrument {
                    meters_per_second: 2.1,
                    stale: false,
                }),
                relative_vario: Some(SpeedInstrument {
                    meters_per_second: 1.4,
                    stale: false,
                }),
                estimated_netto: Some(SpeedInstrument {
                    meters_per_second: 1.9,
                    stale: true,
                }),
                estimated_relative_vario: Some(SpeedInstrument {
                    meters_per_second: 1.2,
                    stale: true,
                }),
            })),
        }
        .as_topic();

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn fix_time_variants_serialize_to_tagged_scalar_values() {
        insta::assert_json_snapshot!([
            FixTime::UtcInstant {
                unix_milliseconds: 1_767_268_800_000,
            },
            FixTime::UtcTimeOfDay {
                milliseconds_since_midnight: 43_201_250,
            },
        ]);
    }

    #[test]
    fn settings_locale_serializes_in_lowercase() {
        let topic = Settings {
            locale: Some(Locale::De),
            ..Settings::default()
        }
        .as_topic();

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "settings",
          "value": {
            "flarmPositionCorrection": true,
            "energyCompensation": true,
            "automaticMacCready": true,
            "climbAverageMethod": "smoothed20s",
            "hillshadeDirection": "fixed",
            "trailColorMode": "relativeVario",
            "trailLength": 60,
            "trailDriftCompensation": false,
            "relativeAltitudeDistance": 10000.0,
            "trafficTrailMode": "vario",
            "ognTraffic": true,
            "ownshipDeadReckoning": true,
            "distanceCircles": true,
            "weatherBackgroundLoading": true,
            "developerMode": false,
            "debugPanel": false,
            "tileBoundaries": false,
            "hitAreas": false,
            "collisionBoxes": false,
            "mapPadding": false,
            "overdraw": false,
            "continuousRedraw": false,
            "debugRecording": false,
            "audioVario": false,
            "microphoneEngineNoise": true,
            "locale": "de",
            "arrivalReserve": 200.0,
            "timeReserve": 8,
            "units": {
              "altitude": "m",
              "distance": "km",
              "speed": "km/h",
              "verticalSpeed": "m/s",
              "mass": "kg",
              "wingLoading": "kg/m²",
              "volume": "L",
              "centerOfGravity": "mm"
            }
          }
        }
        "#);
    }

    #[test]
    fn airspace_none_status_serializes_to_json() {
        let topic = Topic::Airspace(AirspaceStatus::default());

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "airspace",
          "value": {
            "generation": 0,
            "sources": []
          }
        }
        "#);
    }

    #[test]
    fn airspace_active_status_serializes_to_json() {
        let topic = Topic::Airspace(AirspaceStatus {
            generation: 7,
            sources: vec![crate::AirspaceSourceStatus::Active {
                source_name: "Local airspace.txt".into(),
                airspace_count: 42,
            }],
        });

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "airspace",
          "value": {
            "generation": 7,
            "sources": [
              {
                "type": "active",
                "sourceName": "Local airspace.txt",
                "airspaceCount": 42
              }
            ]
          }
        }
        "#);
    }

    #[test]
    fn airspace_unavailable_status_serializes_to_json() {
        let topic = Topic::Airspace(AirspaceStatus {
            generation: 0,
            sources: vec![crate::AirspaceSourceStatus::Unavailable {
                source_name: "airspace.txt".into(),
                error: AirspaceLoadError::GeometryFailed,
            }],
        });

        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "airspace",
          "value": {
            "generation": 0,
            "sources": [
              {
                "type": "unavailable",
                "sourceName": "airspace.txt",
                "error": "geometryFailed"
              }
            ]
          }
        }
        "#);
    }

    #[test]
    fn empty_traffic_snapshot_serializes_to_json() {
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(Vec::new()));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn non_empty_traffic_snapshot_serializes_typed_values_as_scalars() {
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(vec![published_target(
            TrafficTargetIdType::Address,
        )]));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn traffic_delta_serializes_complete_upserts_and_id_removals() {
        let topic = Topic::Traffic(TrafficUpdate::Delta(TrafficDelta {
            upserts: vec![published_target(TrafficTargetIdType::Address)],
            removed: vec!["DEF456".into()],
        }));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn other_traffic_target_id_type_serializes_its_value() {
        let topic = Topic::Traffic(TrafficUpdate::Snapshot(vec![published_target(
            TrafficTargetIdType::Other(7),
        )]));

        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn trail_engine_runs_serialize_to_camel_case_json() {
        let stopped = TrailEngineRun {
            start: 1_000,
            start_altitude_msl_meters: Some(800.),
            stop: Some(2_000),
            stop_altitude_msl_meters: Some(950.),
            is_self_launch: true,
            is_in_free_flight: false,
        };
        let running = TrailEngineRun {
            start: 3_000,
            start_altitude_msl_meters: None,
            stop: None,
            stop_altitude_msl_meters: None,
            is_self_launch: false,
            is_in_free_flight: true,
        };
        let topic = Topic::TrailEngineRuns(vec![stopped, running]);
        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "trailEngineRuns",
          "value": [
            {
              "start": 1000,
              "startAltitudeMslMeters": 800.0,
              "stop": 2000,
              "stopAltitudeMslMeters": 950.0,
              "isSelfLaunch": true,
              "isInFreeFlight": false
            },
            {
              "start": 3000,
              "startAltitudeMslMeters": null,
              "stop": null,
              "stopAltitudeMslMeters": null,
              "isSelfLaunch": false,
              "isInFreeFlight": true
            }
          ]
        }
        "#);
    }

    #[test]
    fn flight_state_serializes_to_camel_case_json() {
        let topic = Topic::FlightState(Some(FlightState {
            airborne: Some(Airborne {
                value: false,
                since: 1_767_272_400_000,
                status: FlightStateStatus::Provisional,
            }),
            takeoff: Some(1_767_268_800_000),
            landing: None,
            launch_in_progress: Some(LaunchInProgress {
                value: false,
                since: 1_767_269_100_000,
                status: FlightStateStatus::Confirmed,
            }),
            launch_method: Some(LaunchMethod {
                value: LaunchMethodValue::Winch,
                status: FlightStateStatus::Confirmed,
            }),
            release: Some(1_767_269_100_000),
            turn: Some(Turn {
                value: TurnValue::CirclingLeft,
                since: 1_767_272_300_000,
                status: FlightStateStatus::Confirmed,
            }),
            figure_eight: Some(FigureEight {
                since: 1_767_272_200_000,
            }),
            engine_running: Some(EngineRunning {
                value: true,
                since: 1_767_272_350_000,
                status: FlightStateStatus::Provisional,
            }),
        }));
        insta::assert_json_snapshot!(topic, @r#"
        {
          "topic": "flightState",
          "value": {
            "airborne": {
              "value": false,
              "since": 1767272400000,
              "status": "provisional"
            },
            "takeoff": 1767268800000,
            "landing": null,
            "launchInProgress": {
              "value": false,
              "since": 1767269100000,
              "status": "confirmed"
            },
            "launchMethod": {
              "value": "winch",
              "status": "confirmed"
            },
            "release": 1767269100000,
            "turn": {
              "value": "circlingLeft",
              "since": 1767272300000,
              "status": "confirmed"
            },
            "figureEight": {
              "since": 1767272200000
            },
            "engineRunning": {
              "value": true,
              "since": 1767272350000,
              "status": "provisional"
            }
          }
        }
        "#);
    }

    #[test]
    fn contest_serializes_to_camel_case_json() {
        let score = |points, routes| ContestScore { points, routes };
        let point = ContestRoutePoint {
            unix_milliseconds: 1_767_268_800_000,
            position: LatLon {
                latitude_degrees: 50.,
                longitude_degrees: 6.,
            },
        };
        let topic = Topic::Contest(Some(Contest {
            recording_start: 1_767_268_800_000,
            result: Some(Box::new(ContestResult {
                last_fix: 1_767_268_860_000,
                best: ContestScores {
                    routes: vec![ContestRoute {
                        kind: ContestRouteKind::FreeDistance5Turnpoints,
                        distance_meters: 1_400.,
                        points: vec![point],
                    }],
                    weglide_free: score(1.4, vec![0]),
                    dmst_free: score(0., vec![]),
                    olc_plus: score(1.4, vec![0]),
                    weglide_speed: score(0., vec![]),
                    dmst_speed: score(0., vec![]),
                    speed_olc: score(0., vec![]),
                },
                current_part: Some(ContestPart {
                    start: 1_767_268_800_000,
                    scores: ContestScores::default(),
                }),
                home_projection: Some(HomeProjection {
                    level_distance_meters: 500.,
                    free_distance_5_turnpoints: ProjectedRoute {
                        distance_meters: 2_800.,
                        points: vec![point],
                        finish_on_way_home: Some(point.position),
                    },
                    free_distance_3_turnpoints: ProjectedRoute {
                        distance_meters: 1_400.,
                        points: vec![point],
                        finish_on_way_home: None,
                    },
                }),
                closing_triangle: None,
                closing_out_and_return: Some(ClosingRoute {
                    distance_meters: 2_800.,
                    start: point,
                    turnpoints: vec![point],
                    distance_to_start_meters: 1_400.,
                    bearing_to_start_degrees: 270.,
                    min_finish_altitude_msl_meters: 200.,
                }),
            })),
        }));
        insta::assert_json_snapshot!(topic);
    }

    #[test]
    fn fresh_vario_prefers_the_vario_and_ignores_stale_values() {
        let speed = |meters_per_second, stale| {
            Some(SpeedInstrument {
                meters_per_second,
                stale,
            })
        };
        let cases = [
            (speed(1.0, false), speed(2.0, false), Some(1.0)),
            (speed(1.0, true), speed(2.0, false), Some(2.0)),
            (None, speed(2.0, false), Some(2.0)),
            (speed(1.0, true), speed(2.0, true), None),
            (None, None, None),
        ];
        for (vario, vertical_speed, expected) in cases {
            let instruments = Instruments {
                derived: Some(Box::new(DerivedInstruments {
                    vario,
                    vertical_speed,
                    ..DerivedInstruments::default()
                })),
                ..Instruments::default()
            };
            let expected = expected.map(Speed::from_meters_per_second);
            assert_eq!(instruments.fresh_vario(), expected);
        }
        assert_none!(Instruments::default().fresh_vario());
    }
}
