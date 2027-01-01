use super::super::*;
use crate::connection::ConnectionSpec;
use crate::external_device::ExternalDeviceConfig;
use crate::ownship::Selected;
use crate::settings::SettingsSnapshot;
use crate::topic::{GpsInstruments, Instruments};
use crate::traffic::{PublishedTrafficTarget, TrafficDelta, TrafficUpdate};
use crate::{
    AddExternalDevice, Bugs, ChangeTask, MacCready, NavigationTarget, RestoreRecording, Sample,
    StoredSample, TaskCommand, TaskId, TaskPoint, TaskRules, TrailEngineRun, Velocity, Water,
};
use claims::{assert_ok, assert_some};
use updraft_geo::LatLon;
use updraft_units::{Angle, EllipsoidAltitude, Length, Pressure, Speed};

pub const RMC: &[u8] = b"$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n";
pub const RMC_SECOND_DEVICE: &[u8] =
    b"$GPRMC,120000.00,A,5100.00,N,00700.00,E,40.0,180.0,010126,,,A\r\n";
pub const UNDATED_RMC: &[u8] = b"$GPRMC,120001.250,A,5049.38,N,00611.16,E,45.0,270.0,,,,A\r\n";
pub const LEAP_SECOND_RMC: &[u8] =
    b"$GPRMC,235960.123,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n";
pub const INVALID_MODE_RMC: &[u8] =
    b"$GPRMC,120000.00,A,5100.00,N,00700.00,E,40.0,180.0,010126,,,N\r\n";
pub const POSITION_ONLY_RMC: &[u8] = b"$GPRMC,120000.00,A,5049.38,N,00611.16,E,,,010126,,,A\r\n";
pub const OPTIONAL_ONLY_RMC: &[u8] = b"$GPRMC,120000.00,A,,,,,50.0,90.0,010126,,,A\r\n";
pub const GGA: &[u8] = b"$GPGGA,120000.00,5049.38,N,00611.16,E,1,08,0.9,200.0,M,0.0,M,,\r\n";
pub const GGA_LATER_TIME: &[u8] =
    b"$GPGGA,120001.500,5049.38,N,00611.16,E,1,08,0.9,200.0,M,0.0,M,,\r\n";
pub const GGA_WITHOUT_TIME: &[u8] = b"$GPGGA,,5049.38,N,00611.16,E,1,08,0.9,200.0,M,0.0,M,,\r\n";
pub const LEAP_SECOND_GGA: &[u8] =
    b"$GPGGA,235960.123,5049.38,N,00611.16,E,1,08,0.9,200.0,M,0.0,M,,\r\n";
pub const GGA_SECOND_DEVICE: &[u8] =
    b"$GPGGA,120000.00,5100.00,N,00700.00,E,1,08,0.9,300.0,M,0.0,M,,\r\n";
pub const INVALID_GGA: &[u8] =
    b"$GPGGA,120000.00,5100.00,N,00700.00,E,0,08,0.9,300.0,M,0.0,M,,\r\n";
pub const ALTITUDE_ONLY_GGA: &[u8] = b"$GPGGA,120000.00,,,,,1,08,0.9,250.0,M,0.0,M,,\r\n";
pub const PFLAA_A: &[u8] = b"$PFLAA,0,1000,200,50,1,ABC123,90,0,25,0,1,0\r\n";
pub const PFLAA_A_NO_TRACK: &[u8] = b"$PFLAA,0,1000,200,50,1,ABC123,90,0,25,0,1,1\r\n";
pub const PFLAA_B: &[u8] = b"$PFLAA,1,-500,300,-20,2,DEF456,225,0,30,0,6,0\r\n";
pub const PFLAA_A_REPLACEMENT: &[u8] = b"$PFLAA,2,2000,400,100,1,ABC123,180,0,30,0,1,0\r\n";
pub const PFLAA_A_MISSING_EAST: &[u8] = b"$PFLAA,3,2000,,100,1,ABC123,180,0,30,0,1,0\r\n";
pub const PFLAM_A_REGISTRATION: &[u8] = b"$PFLAM,U,1,ABC123,AREG,442D54455354\r\n";
pub const PFLAM_A_PILOT_NAME: &[u8] = b"$PFLAM,U,1,ABC123,PNAME,416461204C6F76656C616365\r\n";
pub const PFLAM_A_AIRCRAFT_TYPE: &[u8] = b"$PFLAM,U,1,ABC123,ATYPE,415357203237\r\n";
pub const PFLAM_A_CALLSIGN: &[u8] = b"$PFLAM,U,1,ABC123,ACALL,58595A\r\n";
pub const TRACE_TIMESTAMP_FILTER: (&str, &str) =
    (r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z", "[TIME]");

pub fn device_config(enabled: bool, spec: ConnectionSpec) -> ExternalDeviceConfig {
    ExternalDeviceConfig { enabled, spec }
}

pub fn config() -> SettingsSnapshot {
    SettingsSnapshot {
        settings: Settings::default(),
        external_devices: vec![device_config(true, ConnectionSpec::tcp("127.0.0.1", 4353))],
    }
}

pub fn device_id(core: &Core, index: usize) -> ExternalDeviceId {
    let Some(Topic::ExternalDevices(devices)) = core
        .topics()
        .into_iter()
        .find(|topic| matches!(topic, Topic::ExternalDevices(_)))
    else {
        panic!("the configured external devices topic should be published");
    };
    devices[index].device_id
}

/// Changes the task of a core whose task has the nil ID.
pub fn change_task(core: &mut Core, command: TaskCommand, at: Timestamp) {
    let change = ChangeTask::new(TaskId::default(), command);
    assert_ok!(core.apply(change, at).response);
}

/// Adds `target` as the last point of the task.
pub fn add_task_point(core: &mut Core, target: NavigationTarget, at: Timestamp) {
    let route = core.task.route();
    let id = route.next_id;
    let mut points = route.points.clone();
    points.push(TaskPoint::new(id, target));
    let rules = TaskRules::default();
    change_task(core, TaskCommand::Edit { points, rules }, at);
}

pub fn core_with_external_device() -> (Core, ExternalDeviceId) {
    let core = Core::new(config());
    let device_id = device_id(&core, 0);
    (core, device_id)
}

pub fn core_with_two_external_devices() -> (Core, ExternalDeviceId, ExternalDeviceId) {
    let core = Core::new(SettingsSnapshot {
        settings: Settings::default(),
        external_devices: vec![
            device_config(true, ConnectionSpec::tcp("127.0.0.1", 4353)),
            device_config(true, ConnectionSpec::tcp("127.0.0.1", 4354)),
        ],
    });
    let first = device_id(&core, 0);
    let second = device_id(&core, 1);
    (core, first, second)
}

pub fn instruments(core: &Core) -> Instruments {
    let Topic::Instruments(instruments) = &core.topics()[0] else {
        panic!("the first topic should contain instruments");
    };
    instruments.clone()
}

pub fn question(core: &Core) -> Option<crate::FlightBoundaryQuestion> {
    core.topics()
        .into_iter()
        .find_map(|topic| match topic {
            Topic::FlightBoundaryQuestion(question) => Some(question),
            _ => None,
        })
        .expect("the flight boundary question topic should be published")
}

pub fn gps_instruments(core: &Core) -> GpsInstruments {
    assert_some!(instruments(core).gps)
}

pub fn traffic_delta(effects: &[Effect]) -> &TrafficDelta {
    effects
        .iter()
        .find_map(|effect| {
            let Effect::Emit(Topic::Traffic(TrafficUpdate::Delta(delta))) = effect else {
                return None;
            };
            Some(delta)
        })
        .expect("a traffic delta")
}

pub fn traffic_snapshot(core: &Core) -> Vec<PublishedTrafficTarget> {
    core.topics()
        .into_iter()
        .find_map(|topic| {
            let Topic::Traffic(TrafficUpdate::Snapshot(targets)) = topic else {
                return None;
            };
            Some(targets)
        })
        .expect("a traffic snapshot")
}

pub fn at(millis: u64) -> Timestamp {
    Timestamp::from_millis(millis)
}

pub fn fix(latitude_degrees: f64, longitude_degrees: f64) -> Fix {
    Fix {
        position: LatLon::from_degrees(latitude_degrees, longitude_degrees),
        altitude_ellipsoid: Some(EllipsoidAltitude::new(Length::from_meters(247.0))),
        track: Some(Angle::from_degrees(90.0)),
        ground_speed: Some(Speed::from_meters_per_second(30.0)),
        fix_time: None,
    }
}

/// Restores a recording with one fix at 50° N, 6° E, and with a wind of 5 m/s at this time in Unix
/// milliseconds.
pub fn restore_wind(core: &mut Core, unix_milliseconds: i64) {
    let utc = UtcInstant::from_unix_milliseconds(unix_milliseconds);
    let sample = Sample {
        utc,
        position: LatLon::from_degrees(50.0, 6.0),
        altitude_msl: None,
        vario: None,
        vertical_speed: None,
        netto: None,
        relative_vario: None,
        estimated_netto: None,
        estimated_relative_vario: None,
        engine_noise_level: None,
        wind: Some(Velocity {
            east: Speed::from_meters_per_second(-3.0),
            north: Speed::from_meters_per_second(4.0),
        }),
    };
    let input = RestoreRecording {
        samples: vec![StoredSample {
            sample,
            terrain_elevation_meters: None,
        }],
        stored_utc: Some(utc),
        utc,
        removed_engine_runs: Default::default(),
    };
    core.apply(input, at(0));
}

#[track_caller]
pub fn current_selection<T: std::fmt::Debug>(state: DomainState<T>) -> Selected<T> {
    let DomainState::Current(selected) = state else {
        panic!("expected a current selection, got {state:?}");
    };
    selected
}

#[track_caller]
pub fn last_known_selection<T: std::fmt::Debug>(state: DomainState<T>) -> Selected<T> {
    let DomainState::LastKnown(selected) = state else {
        panic!("expected a last-known selection, got {state:?}");
    };
    selected
}

/// Returns the settings after the pilot turned the automatic MacCready mode off.
pub fn manual_mac_cready() -> SettingsSnapshot {
    let settings = Settings {
        automatic_mac_cready: false,
        ..Settings::default()
    };
    SettingsSnapshot {
        settings,
        ..SettingsSnapshot::default()
    }
}

/// Sets MC, bugs, water, and the QNH to values that are not the defaults.
pub fn set_values_of_the_day(core: &mut Core) {
    let mac_cready = assert_ok!(MacCready::try_from(1.5));
    core.apply(SetMacCready { mac_cready }, at(0));
    let bugs = assert_ok!(Bugs::try_from(10.0));
    core.apply(SetBugs { bugs }, at(0));
    core.apply(fill(100.5), at(0));
    let qnh = assert_ok!(Qnh::try_from(Pressure::from_hectopascals(1008.0)));
    core.apply(SetQnh { qnh }, at(0));
}

/// Fills all tanks to the same share of their capacity.
pub fn fill(liters: f64) -> SetWater {
    SetWater {
        total: assert_ok!(liters.try_into()),
        start: Water::default(),
    }
}

/// Returns the topics with MC, bugs, water, the takeoff mass that follows the water, and the QNH.
pub fn values_of_the_day(core: &Core) -> Vec<Topic> {
    let mut topics = core.topics();
    topics.retain(|topic| {
        matches!(
            topic,
            Topic::GlidePerformance(_) | Topic::Load(_) | Topic::Qnh(_)
        )
    });
    topics
}

/// Adds a device that supplies airspeed, vario, and pressure altitude for 1 s.
pub fn fly(core: &mut Core) {
    let input = b"$LXWP0,Y,108,1000,1,1,1,1,1,1,239,174,10\r\n$PGRMZ,1000,m,2\r\n";
    let connection = ConnectionSpec::tcp("127.0.0.1", 4353);
    let device = core
        .apply(AddExternalDevice::new(connection), at(0))
        .response;
    core.apply(Bytes::new(device, input), at(0));
    core.apply(Bytes::new(device, input), at(1_000));
}

/// Returns the topic emissions without the trail and contest topics, which
/// follow the recording effects, and without the external devices, which follow
/// the connection status.
pub fn emissions(effects: Vec<Effect>) -> Vec<Effect> {
    effects.into_iter().filter(is_other_emission).collect()
}

fn is_other_emission(effect: &Effect) -> bool {
    matches!(effect, Effect::Emit(topic) if !matches!(
        topic,
        Topic::Trail(_) | Topic::Contest(_) | Topic::ExternalDevices(_)
    ))
}

#[track_caller]
pub fn single_instruments_emission(effects: &[Effect]) -> &Instruments {
    let mut emissions = effects.iter().filter(|effect| is_other_emission(effect));
    let (Some(Effect::Emit(Topic::Instruments(instruments))), None) =
        (emissions.next(), emissions.next())
    else {
        panic!("expected exactly one instruments emission, got {effects:?}");
    };
    instruments
}

/// Installs the log subscriber that all traced tests share.
///
/// This is a separate function, because `ctor!` ignores the `traced_test` attribute.
#[tracing_test::traced_test]
fn install_log_subscriber() {}

ctor::declarative::ctor! {
    /// Installs the log subscriber before the first test starts.
    ///
    /// Otherwise, the first traced test installs it while other tests run. `tracing` can then
    /// permanently disable a log statement that another test runs for the first time.
    #[ctor(unsafe)]
    fn prepare_tests() {
        install_log_subscriber();
    }
}

pub fn trail_engine_runs(core: &Core) -> Vec<TrailEngineRun> {
    let mut topics = core.topics().into_iter();
    topics
        .find_map(|topic| match topic {
            Topic::TrailEngineRuns(runs) => Some(runs),
            _ => None,
        })
        .expect("the trail engine runs topic should be published")
}
