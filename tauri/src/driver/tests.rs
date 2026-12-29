use super::*;
use crate::contest::ContestWorker;
use crate::flight_recording::{self, FlightRecording};
use crate::terrain::{
    Terrain,
    tests::{elevation_webp, write_terrain},
};
use crate::test_support::{example_aircraft, spawn_driver};
use crate::values_of_the_day::ValuesOfTheDayFile;
use approx::assert_abs_diff_eq;
use claims::{assert_ge, assert_none, assert_ok, assert_some, assert_some_eq};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;
use updraft_airspace::AirspaceDataset;
use updraft_core::{
    AddExternalDevice, AircraftChange, AirspaceLoadError, AirspaceSource, AirspaceState,
    AirspaceStatus, Bytes, ChangeSetting, ConnectionSpec, ContestResult, DeleteExternalDevice,
    Drive, EditExternalDevice, Engine, ExternalDeviceConfig, ExternalDeviceId, Fix,
    GetScoredFlight, InternalGps, LatLon, Locale, PublishedExternalDevice, Sample,
    SetEngineRunRemoved, SetExternalDeviceEnabled, SettingsSnapshot, Topic, TrafficUpdate,
    UtcInstant,
};
use updraft_units::{EllipsoidAltitude, Length, MslAltitude, Speed};

const RMC: &[u8] = b"$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n";
const PATIENCE: Duration = Duration::from_secs(5);

impl Driver {
    /// Runs the driver as a task of the test runtime, so a paused clock also applies to it.
    ///
    /// The driver stops with the runtime.
    pub fn spawn(
        state: StoredState,
        callbacks: Callbacks,
        tick_interval: Duration,
    ) -> DriverHandle {
        let (handle, driver) = Self::create(state, callbacks, tick_interval);
        tokio::spawn(driver);
        handle
    }
}

pub struct TestDriver {
    pub handle: DriverHandle,
    task: tokio::task::JoinHandle<()>,
}

impl TestDriver {
    pub async fn terminate(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

pub fn spawn(
    snapshot: SettingsSnapshot,
    open: OpenFn,
    persist: PersistSettingsFn,
    tick_interval: Duration,
) -> TestDriver {
    let (handle, driver) = Driver::create(
        StoredState {
            settings: snapshot,
            ..StoredState::default()
        },
        Callbacks {
            open,
            persist_settings: persist,
            ..Callbacks::default()
        },
        tick_interval,
    );
    let task = tokio::spawn(driver);
    TestDriver { handle, task }
}

/// Answers one catalog query, then stops before the command publishes its change.
pub fn stop_after_next_input(core: Core) -> DriverHandle {
    let (messages, mut receiver) = mpsc::unbounded_channel();
    let handle = DriverHandle { messages };
    let mut state = DriverState::new(core, Callbacks::default(), handle.clone());
    tokio::spawn(async move {
        let Message::Input(input) = receiver.recv().await.unwrap() else {
            panic!("Expected a catalog query");
        };
        receiver.close();
        input.run(&mut state, Timestamp::from_millis(0));
    });
    handle
}

fn no_airspace() -> AirspaceState {
    AirspaceState::none_at_startup()
}

fn snapshot() -> SettingsSnapshot {
    SettingsSnapshot {
        settings: Default::default(),
        external_devices: vec![ExternalDeviceConfig {
            enabled: true,
            spec: ConnectionSpec::tcp("127.0.0.1", 4353),
        }],
    }
}

/// Subscribes and returns a receiver of every topic the driver emits.
fn topic_stream(handle: &DriverHandle) -> mpsc::UnboundedReceiver<Topic> {
    let (sender, receiver) = mpsc::unbounded_channel();
    handle.subscribe(Box::new(move |topic: &Topic| {
        sender.send(topic.clone()).is_ok()
    }));
    receiver
}

/// Awaits topics until one carries a position, so the onboarding
/// emission of empty state does not have to be counted.
async fn next_position(receiver: &mut mpsc::UnboundedReceiver<Topic>) -> LatLon {
    loop {
        let received = timeout(PATIENCE, receiver.recv())
            .await
            .expect("a topic within the timeout");
        let Topic::Instruments(instruments) = assert_some!(received) else {
            continue;
        };
        if let Some(gps) = instruments.gps {
            return gps.position;
        }
    }
}

async fn next_airspace_status(receiver: &mut mpsc::UnboundedReceiver<Topic>) -> AirspaceStatus {
    loop {
        let received = timeout(PATIENCE, receiver.recv())
            .await
            .expect("an airspace topic within the timeout");
        let Topic::Airspace(status) = assert_some!(received) else {
            continue;
        };
        return status;
    }
}

async fn next_device_id(receiver: &mut mpsc::UnboundedReceiver<Topic>) -> ExternalDeviceId {
    loop {
        let received = timeout(PATIENCE, receiver.recv())
            .await
            .expect("a topic within the timeout");
        let Topic::ExternalDevices(devices) = assert_some!(received) else {
            continue;
        };
        return devices[0].device_id;
    }
}

async fn next_external_devices(
    receiver: &mut mpsc::UnboundedReceiver<Topic>,
    matches: impl Fn(&[PublishedExternalDevice]) -> bool,
) -> Vec<PublishedExternalDevice> {
    loop {
        let received = timeout(PATIENCE, receiver.recv())
            .await
            .expect("an external devices topic within the timeout");
        let Topic::ExternalDevices(devices) = assert_some!(received) else {
            continue;
        };
        if matches(&devices) {
            return devices;
        }
    }
}

async fn next_persisted_snapshot(
    receiver: &mut mpsc::UnboundedReceiver<SettingsSnapshot>,
) -> SettingsSnapshot {
    timeout(PATIENCE, receiver.recv())
        .await
        .expect("a persisted snapshot within the timeout")
        .expect("the driver remains active")
}

fn inactive_driver_handle() -> DriverHandle {
    let (messages, _) = mpsc::unbounded_channel();
    DriverHandle { messages }
}

#[tokio::test]
async fn subscribing_delivers_current_state_immediately() {
    let handle = spawn_driver(snapshot(), no_airspace());
    let mut topics = topic_stream(&handle);

    let received = timeout(PATIENCE, topics.recv())
        .await
        .expect("onboarding topic within the timeout");

    assert_some_eq!(received, Topic::Replay(None));
}

#[tokio::test]
async fn new_subscriber_receives_current_airspace_status() {
    let handle = spawn_driver(snapshot(), no_airspace());
    let dataset = Arc::new(AirspaceDataset::default());
    handle
        .send(updraft_core::ReplaceAirspaceCatalog(Arc::new(
            updraft_core::AirspaceCatalog {
                sources: std::collections::BTreeMap::from([(
                    "airspace.txt".into(),
                    AirspaceSource::Active(dataset),
                )]),
            },
        )))
        .await
        .expect("driver remains active");
    let mut topics = topic_stream(&handle);

    let status = next_airspace_status(&mut topics).await;

    assert_eq!(
        status,
        AirspaceStatus {
            generation: 1,
            sources: vec![updraft_core::AirspaceSourceStatus::Active {
                source_name: "airspace.txt".into(),
                airspace_count: 0
            }]
        }
    );
}

#[tokio::test]
async fn driver_starts_with_active_airspace_at_generation_zero() {
    let dataset = Arc::new(AirspaceDataset::default());
    let initial_airspace = AirspaceState::at_startup(updraft_core::AirspaceCatalog {
        sources: std::collections::BTreeMap::from([(
            "Stored airspace.txt".into(),
            AirspaceSource::Active(dataset),
        )]),
    });
    let handle = spawn_driver(snapshot(), initial_airspace);
    let mut topics = topic_stream(&handle);

    assert_eq!(
        next_airspace_status(&mut topics).await,
        AirspaceStatus {
            generation: 0,
            sources: vec![updraft_core::AirspaceSourceStatus::Active {
                source_name: "Stored airspace.txt".into(),
                airspace_count: 0
            }]
        }
    );
}

#[tokio::test]
async fn driver_starts_with_unavailable_airspace() {
    let initial_airspace = AirspaceState::at_startup(updraft_core::AirspaceCatalog {
        sources: std::collections::BTreeMap::from([(
            "Broken airspace.txt".into(),
            AirspaceSource::Unavailable(AirspaceLoadError::ParseFailed),
        )]),
    });
    let handle = spawn_driver(snapshot(), initial_airspace);
    let mut topics = topic_stream(&handle);

    assert_eq!(
        next_airspace_status(&mut topics).await,
        AirspaceStatus {
            generation: 0,
            sources: vec![updraft_core::AirspaceSourceStatus::Unavailable {
                source_name: "Broken airspace.txt".into(),
                error: AirspaceLoadError::ParseFailed
            }]
        }
    );
}

#[tokio::test]
async fn subscription_includes_a_traffic_snapshot() {
    let handle = spawn_driver(snapshot(), no_airspace());
    let mut topics = topic_stream(&handle);

    loop {
        let received = timeout(PATIENCE, topics.recv())
            .await
            .expect("an onboarding topic within the timeout")
            .expect("the driver remains active");
        if received == Topic::Traffic(TrafficUpdate::Snapshot(Vec::new())) {
            break;
        }
    }
}

#[tokio::test]
async fn locale_changes_reach_subscribers_and_persistence() {
    let (persisted_tx, mut persisted_rx) = mpsc::unbounded_channel();
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            ..StoredState::default()
        },
        Callbacks {
            persist_settings: Box::new(move |snapshot| {
                let _ = persisted_tx.send(snapshot);
            }),
            ..Callbacks::default()
        },
        Duration::from_millis(100),
    );
    let mut topics = topic_stream(&handle);

    let input = ChangeSetting::Locale { locale: Locale::De };
    assert_eq!(handle.send(input).await, Ok(()));

    let settings = loop {
        let topic = topics
            .try_recv()
            .expect("a topic emitted before the response");
        if let Topic::Settings(settings) = topic
            && settings.locale == Some(updraft_core::Locale::De)
        {
            break settings;
        }
    };

    assert_eq!(
        persisted_rx
            .try_recv()
            .expect("a persisted snapshot emitted before the response"),
        SettingsSnapshot {
            settings,
            external_devices: snapshot().external_devices,
        }
    );
}

#[tokio::test]
async fn decoded_fixes_reach_subscribers() {
    let handle = spawn_driver(snapshot(), no_airspace());
    let mut topics = topic_stream(&handle);
    let device_id = next_device_id(&mut topics).await;

    let input = Bytes::new(device_id, RMC);
    handle.send(input).await.expect("driver remains active");

    let position = next_position(&mut topics).await;
    assert_abs_diff_eq!(position.latitude_degrees, 50.823, epsilon = 1e-3);
}

#[tokio::test]
async fn replay_writes_one_flight_recording_row_for_each_fix() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let (_, record) = flight_recording::load(path.clone());
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            ..StoredState::default()
        },
        Callbacks {
            record: Box::new(record),
            ..Callbacks::default()
        },
        Duration::from_secs(60),
    );
    let mut topics = topic_stream(&handle);
    let device_id = next_device_id(&mut topics).await;

    for line in include_str!("../../../testdata/flight_1.nmea").lines() {
        let input = Bytes::new(device_id, format!("{line}\r\n").into_bytes());
        handle.send(input).await.expect("driver remains active");
    }

    // The distinct fix times of the RMC and GGA sentences.
    let expected = 468;
    let rows = timeout(PATIENCE, async {
        loop {
            if let Ok(connection) = rusqlite::Connection::open(&path)
                && let Ok(rows) = connection.query_row("SELECT count(*) FROM samples", [], |row| {
                    row.get::<_, i64>(0)
                })
                && rows >= expected
            {
                return rows;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the recording rows within the timeout");
    assert_eq!(rows, expected);
}

#[tokio::test]
async fn fixes_of_one_data_block_get_the_terrain_elevations_of_their_positions() {
    let directory = tempfile::tempdir().unwrap();
    let terrain_path = directory.path().join("enroute/Europe/a.terrain");
    std::fs::create_dir_all(terrain_path.parent().unwrap()).unwrap();
    // The tiles cover 0°E to 2.8°E and 2.8°E to 5.6°E at 46°N.
    write_terrain(
        &terrain_path,
        &[
            (7, 64, 82, &elevation_webp(100)),
            (7, 65, 82, &elevation_webp(200)),
        ],
    );
    let terrain = assert_ok!(Terrain::load(directory.path()));
    let elevations = terrain.elevation_lookups();
    let path = directory.path().join("state.sqlite");
    let (_, record) = flight_recording::load(path.clone());
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            ..StoredState::default()
        },
        Callbacks {
            record: Box::new(record),
            elevations,
            ..Callbacks::default()
        },
        Duration::from_secs(60),
    );
    let mut topics = topic_stream(&handle);
    let device_id = next_device_id(&mut topics).await;

    let data = b"$GPRMC,120000.00,A,4600.00,N,00200.00,E,45.0,270.0,010126,,,A\r\n\
        $GPRMC,120001.00,A,4600.00,N,00400.00,E,45.0,270.0,010126,,,A\r\n\
        $GPRMC,120002.00,A,4600.00,N,02000.00,E,45.0,270.0,010126,,,A\r\n\
        $GPGGA,120003.00,4600.00,N,00201.00,E,1,08,1.0,1000.0,M,48.0,M,,\r\n";
    let input = Bytes::new(device_id, data.to_vec());
    assert_ok!(handle.send(input).await);

    let mut live = Vec::new();
    while let Ok(topic) = topics.try_recv() {
        if let Topic::Trail(Some(trail)) = topic {
            live.push(trail.sample);
        }
    }
    let agl: Vec<_> = live.iter().map(|it| it.altitude_agl_meters).collect();
    assert_eq!(agl, [Some(900.), Some(800.), Some(1_000.), Some(900.)]);
    let stored = timeout(PATIENCE, async {
        loop {
            match flight_recording::trail_samples(&path, 0) {
                Ok(samples) if samples.len() >= live.len() => return samples,
                _ => tokio::time::sleep(Duration::from_millis(10)).await,
            }
        }
    });
    assert_eq!(stored.await.expect("the rows within the timeout"), live);
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_publishes_the_contest_result_for_the_last_fix() {
    let (worker, record) = ContestWorker::new(&StoredRecording::default());
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            ..StoredState::default()
        },
        Callbacks {
            record: Box::new(record),
            ..Callbacks::default()
        },
        Duration::from_secs(60),
    );
    assert_ok!(worker.start(handle.clone(), |_| None));
    let mut topics = topic_stream(&handle);
    let device_id = next_device_id(&mut topics).await;

    for line in include_str!("../../../testdata/flight_1.nmea").lines() {
        let input = Bytes::new(device_id, format!("{line}\r\n").into_bytes());
        handle.send(input).await.expect("driver remains active");
    }

    // The UTC of the last fix in the file.
    let last_fix = 1_735_394_147_600;
    timeout(PATIENCE, async {
        loop {
            let topic = topics.recv().await.expect("driver remains active");
            if let Topic::Contest(Some(contest)) = topic
                && let Some(result) = contest.result
                && result.last_fix == last_fix
            {
                assert_some!(result.home_projection);
                return;
            }
        }
    })
    .await
    .expect("the result within the timeout");
}

#[tokio::test(flavor = "multi_thread")]
async fn confirmed_takeoff_replaces_the_first_fix_as_the_contest_home() {
    let (worker, record) = ContestWorker::new(&StoredRecording::default());
    let callbacks = Callbacks {
        record: Box::new(record),
        ..Callbacks::default()
    };
    let handle = Driver::spawn(StoredState::default(), callbacks, Duration::from_secs(60));
    let (sender, mut homes) = mpsc::unbounded_channel();
    let elevation = move |home: &Sample| {
        let _ = sender.send(*home);
        None
    };
    assert_ok!(worker.start(handle.clone(), elevation));

    /// 2026-01-01T12:00:00Z
    const START: i64 = 1_767_268_800_000;
    let fix = |second: i64, meters_north: f64| {
        InternalGps::new(Fix {
            position: updraft_geo::LatLon::from_degrees(50. + meters_north / 111_195., 6.),
            altitude_ellipsoid: Some(EllipsoidAltitude::new(Length::from_meters(500.))),
            track: None,
            ground_speed: None,
            fix_time: Some(UtcInstant::from_unix_milliseconds(START + second * 1_000)),
        })
    };
    // The glider stands for 10 s and then moves at 30 m/s. The position changes slightly on the
    // ground, because the core ignores an equal position in the same millisecond.
    for second in 0..10 {
        assert_ok!(handle.send(fix(second, second as f64 * 0.1)).await);
    }
    let first = timeout(PATIENCE, homes.recv()).await;
    let first = assert_some!(first.expect("a home within the timeout"));
    assert_eq!(first.utc, UtcInstant::from_unix_milliseconds(START));

    for second in 10..40 {
        let meters_north = (second - 9) as f64 * 30.;
        assert_ok!(handle.send(fix(second, meters_north)).await);
    }
    let flight = assert_ok!(handle.send(GetScoredFlight).await);
    let takeoff = assert_some!(flight.takeoff);
    assert_ne!(takeoff.position, first.position);
    timeout(PATIENCE, async {
        while homes.recv().await.expect("worker remains active") != takeoff {}
    })
    .await
    .expect("the takeoff as home within the timeout");
}

/// Restores the samples in an aircraft with an engine. Returns the topics and the driver.
fn restore_contest(samples: &[StoredSample]) -> (mpsc::UnboundedReceiver<Topic>, DriverHandle) {
    let recording = StoredRecording {
        samples: samples.to_vec(),
        stored_utc: Some(device_utc()),
        ..StoredRecording::default()
    };
    let (worker, record) = ContestWorker::new(&recording);
    // The example aircraft has no engine, so its scores ignore engine runs.
    let mut aircraft = example_aircraft();
    let engine = Some(Engine::SelfLaunch {
        drive: Drive::Petrol,
    });
    let change = AircraftChange::Engine { engine };
    assert_ok!(aircraft.change(aircraft.active_aircraft_id(), change));
    let state = StoredState {
        aircraft,
        recording,
        ..StoredState::default()
    };
    let callbacks = Callbacks {
        record: Box::new(record),
        ..Callbacks::default()
    };
    let handle = Driver::spawn(state, callbacks, Duration::from_secs(60));
    let topics = topic_stream(&handle);
    assert_ok!(worker.start(handle.clone(), |_| None));
    (topics, handle)
}

async fn next_contest_result(topics: &mut mpsc::UnboundedReceiver<Topic>) -> ContestResult {
    let result = async {
        loop {
            let topic = topics.recv().await.expect("driver remains active");
            if let Topic::Contest(Some(contest)) = topic
                && let Some(result) = contest.result
            {
                return *result;
            }
        }
    };
    let result = timeout(PATIENCE, result).await;
    result.expect("the result within the timeout")
}

/// Restores the samples and returns the contest result for the last one.
async fn restored_contest_result(samples: &[StoredSample]) -> ContestResult {
    let (mut topics, _driver) = restore_contest(samples);
    next_contest_result(&mut topics).await
}

/// Flies to the north. Each part has a duration in seconds, a speed and a climb rate in m/s, and an
/// engine noise level.
pub fn flown_samples(parts: &[(usize, f64, f64, u16)]) -> Vec<StoredSample> {
    let mut samples = Vec::new();
    let (mut utc, mut north, mut altitude) = (0, 0., 500.);
    for &(seconds, speed, climb, engine_noise_level) in parts {
        for _ in 0..seconds {
            utc += 1_000;
            north += speed;
            altitude += climb;
            let mut stored = stale_sample();
            stored.sample.utc = UtcInstant::from_unix_milliseconds(utc);
            stored.sample.position = updraft_geo::LatLon::from_degrees(50. + north / 111_195., 6.);
            stored.sample.altitude_msl = Some(MslAltitude::new(Length::from_meters(altitude)));
            stored.sample.vertical_speed = Some(Speed::from_meters_per_second(climb));
            stored.sample.engine_noise_level = Some(engine_noise_level);
            samples.push(stored);
        }
    }
    samples
}

#[tokio::test(flavor = "multi_thread")]
async fn restored_contest_score_starts_at_the_release() {
    let samples = flown_samples(&[(20, 0., 0., 20), (200, 36., 2.5, 20), (120, 27., -0.8, 20)]);
    let in_launch = restored_contest_result(&samples[..220]).await;
    assert_eq!(in_launch.best.routes, []);

    let after_release = restored_contest_result(&samples).await;
    let start = after_release.best.routes[0].points[0].unix_milliseconds;
    // The tow ends at 220 s. The detected release is the last fix without a sign of it.
    assert_eq!(start, 224_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn contest_score_is_divided_by_an_engine_run_until_the_pilot_removes_it() {
    let tow = [(20, 0., 0., 20), (200, 36., 2.5, 20), (120, 27., -0.8, 20)];
    let engine_run = [(60, 27., 2., 900), (60, 27., -0.8, 20)];
    let samples = flown_samples(&[&tow[..], &engine_run].concat());
    let (mut topics, driver) = restore_contest(&samples);
    let result = next_contest_result(&mut topics).await;
    assert_eq!(assert_some!(result.current_part).start, 400_000);

    // The scores change without a new sample, for example while a replay is paused.
    let start = UtcInstant::from_unix_milliseconds(341_000);
    let set = |removed| driver.send(SetEngineRunRemoved { start, removed });
    assert_ok!(set(true).await);
    assert_none!(next_contest_result(&mut topics).await.current_part);
    assert_ok!(set(false).await);
    let result = next_contest_result(&mut topics).await;
    assert_eq!(assert_some!(result.current_part).start, 400_000);
}

/// A sample that ended more than 3 h before any test run.
fn stale_sample() -> StoredSample {
    let sample = Sample {
        utc: UtcInstant::from_unix_milliseconds(0),
        position: updraft_geo::LatLon::from_degrees(50.0, 6.0),
        altitude_msl: None,
        vario: None,
        vertical_speed: None,
        netto: None,
        relative_vario: None,
        estimated_netto: None,
        estimated_relative_vario: None,
        engine_noise_level: None,
        wind: None,
    };
    StoredSample {
        sample,
        terrain_elevation_meters: None,
    }
}

#[tokio::test]
async fn driver_restores_the_recording_before_it_starts_transports() {
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let opened = sender.clone();
    let _handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            recording: StoredRecording {
                samples: vec![stale_sample()],
                stored_utc: Some(UtcInstant::from_unix_milliseconds(0)),
                ..StoredRecording::default()
            },
            ..StoredState::default()
        },
        Callbacks {
            open: Box::new(move |_, _, _, _| {
                let _ = opened.send("open transport".to_owned());
                Box::new(|| {})
            }),
            record: Box::new(move |write| {
                let _ = sender.send(format!("{write:?}"));
            }),
            ..Callbacks::default()
        },
        Duration::from_secs(60),
    );

    for expected in ["DiscardRecording", "open transport"] {
        let event = timeout(PATIENCE, receiver.recv()).await;
        assert_some_eq!(event.expect("an event within the timeout"), expected);
    }
}

#[tokio::test]
async fn relaunch_empties_a_recording_that_the_shell_stored_more_than_3_hours_ago() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("state.sqlite");
    let mut previous = assert_ok!(FlightRecording::open(&path));
    let stored_utc = UtcInstant::from_unix_milliseconds(0);
    assert_ok!(previous.write(&RecordingWrite::StartRecording(stale_sample()), stored_utc));
    drop(previous);

    let (stored, record) = flight_recording::load(path.clone());
    assert_eq!(stored.samples.len(), 1);
    let _handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            recording: stored,
            ..StoredState::default()
        },
        Callbacks {
            record: Box::new(record),
            ..Callbacks::default()
        },
        Duration::from_secs(60),
    );

    timeout(PATIENCE, async {
        let connection = assert_ok!(rusqlite::Connection::open(&path));
        while assert_ok!(
            connection.query_row("SELECT count(*) FROM samples", [], |row| {
                row.get::<_, i64>(0)
            })
        ) > 0
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("an empty recording within the timeout");
}

#[tokio::test]
async fn start_asks_for_a_transport_per_configured_connection() {
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            ..StoredState::default()
        },
        Callbacks {
            open: Box::new(move |device_id, spec, _position, _handle| {
                let _ = sender.send((device_id, spec));
                Box::new(|| {})
            }),
            ..Callbacks::default()
        },
        Duration::from_millis(100),
    );
    let mut topics = topic_stream(&handle);
    let expected_device_id = next_device_id(&mut topics).await;

    let requested = timeout(PATIENCE, receiver.recv())
        .await
        .expect("an open request within the timeout");
    assert_some_eq!(
        requested,
        (expected_device_id, ConnectionSpec::tcp("127.0.0.1", 4353))
    );
}

#[test]
fn driver_opens_transports_on_its_own_thread_inside_the_runtime() {
    let (sender, opened) = std::sync::mpsc::channel();
    let callbacks = Callbacks {
        open: Box::new(move |_, _, _, _| {
            let thread = std::thread::current().name().map(str::to_owned);
            assert_ok!(sender.send((thread, Handle::try_current().is_ok())));
            Box::new(|| {})
        }),
        ..Callbacks::default()
    };
    let state = StoredState {
        settings: snapshot(),
        ..StoredState::default()
    };
    let tick_interval = Duration::from_secs(60);
    let runtime = tauri::async_runtime::handle().inner().clone();
    assert_ok!(Driver::start(state, callbacks, tick_interval, runtime));

    let opened = assert_ok!(opened.recv_timeout(PATIENCE));
    assert_eq!(opened, (Some("driver".to_owned()), true));
}

#[tokio::test]
async fn transports_receive_the_position_of_their_device() {
    let snapshot = SettingsSnapshot {
        settings: Default::default(),
        external_devices: vec![
            ExternalDeviceConfig {
                enabled: true,
                spec: ConnectionSpec::tcp("127.0.0.1", 4353),
            },
            ExternalDeviceConfig {
                enabled: true,
                spec: ConnectionSpec::tcp("127.0.0.1", 2000),
            },
        ],
    };
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot,
            ..StoredState::default()
        },
        Callbacks {
            open: Box::new(move |_device_id, spec, position, _handle| {
                let _ = sender.send((spec, position));
                Box::new(|| {})
            }),
            ..Callbacks::default()
        },
        Duration::from_millis(100),
    );

    let input = AddExternalDevice::new(ConnectionSpec::tcp("127.0.0.1", 4000));
    assert_ok!(handle.send(input).await);

    let mut opened = Vec::new();
    for _ in 0..3 {
        let request = timeout(PATIENCE, receiver.recv()).await;
        opened.push(assert_some!(assert_ok!(request)));
    }
    assert_eq!(
        opened,
        [
            (ConnectionSpec::tcp("127.0.0.1", 4353), 0),
            (ConnectionSpec::tcp("127.0.0.1", 2000), 1),
            (ConnectionSpec::tcp("127.0.0.1", 4000), 2),
        ]
    );
}

#[tokio::test]
async fn admitted_input_survives_a_dropped_response_receiver() {
    let (persisted_tx, mut persisted_rx) = mpsc::unbounded_channel();
    let handle = Driver::spawn(
        StoredState {
            settings: snapshot(),
            ..StoredState::default()
        },
        Callbacks {
            persist_settings: Box::new(move |snapshot| {
                let _ = persisted_tx.send(snapshot);
            }),
            ..Callbacks::default()
        },
        Duration::from_millis(100),
    );
    let (reply, response) = oneshot::channel();
    drop(response);

    handle
        .messages
        .send(Message::Input(Box::new(Request {
            input: ChangeSetting::Locale { locale: Locale::De },
            reply,
        })))
        .expect("request is admitted");

    assert_eq!(
        timeout(PATIENCE, persisted_rx.recv())
            .await
            .expect("a persisted snapshot within the timeout"),
        Some(SettingsSnapshot {
            settings: updraft_core::Settings {
                locale: Some(updraft_core::Locale::De),
                ..updraft_core::Settings::default()
            },
            external_devices: snapshot().external_devices,
        })
    );
}

/// Occupies the driver for `duration` and reports the time that the driver gave it.
struct Occupy {
    duration: Duration,
    at: oneshot::Sender<Timestamp>,
}

impl ErasedInput for Occupy {
    fn run(self: Box<Self>, _driver: &mut DriverState, at: Timestamp) {
        std::thread::sleep(self.duration);
        assert_ok!(self.at.send(at));
    }
}

#[tokio::test]
async fn inputs_get_the_time_at_which_the_driver_takes_them() {
    let handle = spawn_driver(snapshot(), no_airspace());
    let occupy = |duration| {
        let (at, time) = oneshot::channel();
        let message = Message::Input(Box::new(Occupy { duration, at }));
        assert_ok!(handle.messages.send(message).map_err(|_| DriverStopped));
        time
    };
    let duration = Duration::from_millis(50);
    let (first, second) = (occupy(duration), occupy(Duration::ZERO));

    let (first, second) = (assert_ok!(first.await), assert_ok!(second.await));
    assert_ge!(second.saturating_since(first), duration);
}

#[tokio::test]
async fn send_to_a_stopped_driver_fails() {
    let input = ChangeSetting::Locale { locale: Locale::De };
    assert_eq!(
        inactive_driver_handle().send(input).await,
        Err(DriverStopped)
    );
}

#[tokio::test]
async fn external_device_mutations_drive_one_worker_and_complete_snapshots() {
    let opens = Arc::new(AtomicUsize::new(0));
    let stops = Arc::new(AtomicUsize::new(0));
    let (opened_tx, mut opened_rx) = mpsc::unbounded_channel();
    let (persisted_tx, mut persisted_rx) = mpsc::unbounded_channel();
    let open_count = opens.clone();
    let stop_count = stops.clone();
    let handle = Driver::spawn(
        StoredState::default(),
        Callbacks {
            open: Box::new(move |device_id, spec, _position, _handle| {
                open_count.fetch_add(1, Ordering::SeqCst);
                let _ = opened_tx.send((device_id, spec));
                let stops = stop_count.clone();
                Box::new(move || {
                    stops.fetch_add(1, Ordering::SeqCst);
                })
            }),
            persist_settings: Box::new(move |snapshot| {
                let _ = persisted_tx.send(snapshot);
            }),
            ..Callbacks::default()
        },
        Duration::from_millis(100),
    );
    let mut topics = topic_stream(&handle);

    let first_spec = ConnectionSpec::tcp("127.0.0.1", 4353);
    let input = AddExternalDevice::new(first_spec.clone());
    let device_id = handle.send(input).await.expect("driver remains active");
    let (opened_device_id, opened_spec) = timeout(PATIENCE, opened_rx.recv())
        .await
        .expect("an add open within the timeout")
        .expect("the driver remains active");
    assert_eq!(opened_device_id, device_id);
    assert_eq!(opened_spec, first_spec);
    let published = next_external_devices(&mut topics, |devices| {
        devices.len() == 1 && devices[0].config.spec == first_spec
    })
    .await;
    assert_eq!(published[0].device_id, device_id);
    assert_eq!(
        next_persisted_snapshot(&mut persisted_rx).await,
        SettingsSnapshot {
            settings: Default::default(),
            external_devices: vec![published[0].config.clone()],
        }
    );
    assert_eq!(opens.load(Ordering::SeqCst), 1);
    assert_eq!(stops.load(Ordering::SeqCst), 0);

    let edited_spec = ConnectionSpec::bluetooth_spp("00:11:22:33:44:55");
    let input = EditExternalDevice::new(device_id, edited_spec.clone());
    handle
        .send(input)
        .await
        .expect("driver remains active")
        .expect("external device edit succeeds");
    let (edited_device_id, opened_spec) = timeout(PATIENCE, opened_rx.recv())
        .await
        .expect("an edit open within the timeout")
        .expect("the driver remains active");
    assert_eq!(edited_device_id, device_id);
    assert_eq!(opened_spec, edited_spec);
    let published = next_external_devices(&mut topics, |devices| {
        devices.len() == 1 && devices[0].config.spec == edited_spec
    })
    .await;
    assert_eq!(published[0].device_id, device_id);
    assert_eq!(
        next_persisted_snapshot(&mut persisted_rx).await,
        SettingsSnapshot {
            settings: Default::default(),
            external_devices: vec![published[0].config.clone()],
        }
    );
    assert_eq!(opens.load(Ordering::SeqCst), 2);
    assert_eq!(stops.load(Ordering::SeqCst), 1);

    let input = SetExternalDeviceEnabled::disabled(device_id);
    handle
        .send(input)
        .await
        .expect("driver remains active")
        .expect("external device disable succeeds");
    let published = next_external_devices(&mut topics, |devices| {
        devices.len() == 1 && !devices[0].config.enabled
    })
    .await;
    assert_eq!(published[0].device_id, device_id);
    assert_eq!(
        next_persisted_snapshot(&mut persisted_rx).await,
        SettingsSnapshot {
            settings: Default::default(),
            external_devices: vec![published[0].config.clone()],
        }
    );
    assert_eq!(opens.load(Ordering::SeqCst), 2);
    assert_eq!(stops.load(Ordering::SeqCst), 2);

    let input = SetExternalDeviceEnabled::enabled(device_id);
    handle
        .send(input)
        .await
        .expect("driver remains active")
        .expect("external device enable succeeds");
    let (enabled_device_id, opened_spec) = timeout(PATIENCE, opened_rx.recv())
        .await
        .expect("an enable open within the timeout")
        .expect("the driver remains active");
    assert_eq!(enabled_device_id, device_id);
    assert_eq!(opened_spec, edited_spec);
    let published = next_external_devices(&mut topics, |devices| {
        devices.len() == 1 && devices[0].config.enabled
    })
    .await;
    assert_eq!(published[0].device_id, device_id);
    assert_eq!(
        next_persisted_snapshot(&mut persisted_rx).await,
        SettingsSnapshot {
            settings: Default::default(),
            external_devices: vec![published[0].config.clone()],
        }
    );
    assert_eq!(opens.load(Ordering::SeqCst), 3);
    assert_eq!(stops.load(Ordering::SeqCst), 2);

    let input = DeleteExternalDevice::new(device_id);
    handle
        .send(input)
        .await
        .expect("driver remains active")
        .expect("external device deletion succeeds");
    let published = next_external_devices(&mut topics, |devices| devices.is_empty()).await;
    assert!(published.is_empty());
    assert_eq!(
        next_persisted_snapshot(&mut persisted_rx).await,
        SettingsSnapshot::default()
    );
    assert_eq!(opens.load(Ordering::SeqCst), 3);
    assert_eq!(stops.load(Ordering::SeqCst), 3);
}

#[test]
fn active_transports_opening_the_same_id_stops_and_replaces_its_worker() {
    let first_stops = Arc::new(AtomicUsize::new(0));
    let second_stops = Arc::new(AtomicUsize::new(0));
    let next_stops = Arc::new(std::sync::Mutex::new(vec![
        first_stops.clone(),
        second_stops.clone(),
    ]));
    let open: OpenFn = Box::new(move |_, _, _, _| {
        let stops = next_stops.lock().expect("stop counters lock").remove(0);
        Box::new(move || {
            stops.fetch_add(1, Ordering::SeqCst);
        })
    });
    let mut transports = ActiveTransports::default();
    let device_id = ExternalDeviceId(1);
    let spec = ConnectionSpec::tcp("127.0.0.1", 4353);
    let handle = inactive_driver_handle();

    transports.open(device_id, spec.clone(), 0, handle.clone(), &open);
    transports.open(device_id, spec, 0, handle, &open);

    assert_eq!(first_stops.load(Ordering::SeqCst), 1);
    assert_eq!(second_stops.load(Ordering::SeqCst), 0);

    transports.close(device_id);

    assert_eq!(first_stops.load(Ordering::SeqCst), 1);
    assert_eq!(second_stops.load(Ordering::SeqCst), 1);
}

#[test]
fn active_transports_closing_an_active_id_stops_and_removes_its_worker() {
    let stops = Arc::new(AtomicUsize::new(0));
    let open_stops = stops.clone();
    let open: OpenFn = Box::new(move |_, _, _, _| {
        let stops = open_stops.clone();
        Box::new(move || {
            stops.fetch_add(1, Ordering::SeqCst);
        })
    });
    let mut transports = ActiveTransports::default();
    let device_id = ExternalDeviceId(1);
    let handle = inactive_driver_handle();

    transports.open(
        device_id,
        ConnectionSpec::tcp("127.0.0.1", 4353),
        0,
        handle,
        &open,
    );
    transports.close(device_id);
    transports.close(device_id);

    assert_eq!(stops.load(Ordering::SeqCst), 1);
}

#[test]
fn active_transports_closing_an_unknown_id_is_a_no_op() {
    let stops = Arc::new(AtomicUsize::new(0));
    let open_stops = stops.clone();
    let open: OpenFn = Box::new(move |_, _, _, _| {
        let stops = open_stops.clone();
        Box::new(move || {
            stops.fetch_add(1, Ordering::SeqCst);
        })
    });
    let mut transports = ActiveTransports::default();
    let device_id = ExternalDeviceId(1);

    transports.open(
        device_id,
        ConnectionSpec::tcp("127.0.0.1", 4353),
        0,
        inactive_driver_handle(),
        &open,
    );
    transports.close(ExternalDeviceId(99));
    assert_eq!(stops.load(Ordering::SeqCst), 0);

    transports.close(device_id);
    assert_eq!(stops.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn relaunch_restores_the_values_of_the_day_and_persists_them_with_a_new_time() {
    let directory = tempfile::tempdir().unwrap();
    let file = ValuesOfTheDayFile::new(directory.path());
    let spawn = || {
        Driver::spawn(
            StoredState {
                settings: snapshot(),
                values_of_the_day: file.load(),
                ..StoredState::default()
            },
            Callbacks {
                persist_values_of_the_day: Box::new(file.clone().writer()),
                ..Callbacks::default()
            },
            Duration::from_secs(60),
        )
    };
    let first = spawn();
    let pressure = updraft_units::Pressure::from_hectopascals(1008.0);
    let qnh = assert_ok!(updraft_core::Qnh::try_from(pressure));
    assert_ok!(first.send(updraft_core::SetQnh { qnh }).await);
    let stored = timeout(PATIENCE, async {
        loop {
            if let Some(values) = file.load()
                && values.qnh == qnh
            {
                return values;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the stored QNH within the timeout");

    let mut topics = topic_stream(&spawn());

    let restored = timeout(PATIENCE, async {
        loop {
            if let Topic::Qnh(qnh) = assert_some!(topics.recv().await) {
                return qnh;
            }
        }
    })
    .await
    .expect("the QNH topic within the timeout");
    assert_eq!(restored, qnh);
    timeout(PATIENCE, async {
        while assert_some!(file.load()).last_ran == stored.last_ran {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("a new time of the last run within the timeout");
}
