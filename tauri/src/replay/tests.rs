use super::profile::replay_profile_response;
use super::*;
use crate::driver::{DriverHandle, StoredState};
use crate::file_picker::{FileBytesPicker, FileBytesPickerFuture, OnRead};
use crate::flight_recording::FlightRecordingPath;
use crate::navigation::NavigationFile;
use crate::ogn::OgnService;
use crate::pinned_targets::PinnedTargetsFile;
use crate::task::TaskFile;
use crate::terrain::tests::{elevation_webp, write_terrain};
use crate::test_support::{capture_channels, invoke, modes};
use crate::trail_resource::trail_resource_response;
use claims::{assert_err, assert_lt, assert_ok, assert_ok_eq, assert_some};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::Duration;
use tauri::Manager as _;
use tauri::http::StatusCode;
use tauri::test::MockRuntime;
use updraft_core::{AircraftProfiles, Qnh, SetQnh, SettingsSnapshot, Topic};
use updraft_units::Pressure;
use uuid::Uuid;

const PATIENCE: Duration = Duration::from_secs(5);

/// Has fixes at 12:00:00 and 12:00:01, and then data until 13:00:00.
const FLIGHT: &str = "$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n\
    $GPRMC,120001.00,A,5049.38,N,00611.15,E,45.0,270.0,010126,,,A\r\n\
    $GPRMC,130000.00,V,,,,,,,010126,,,N\r\n";
/// 2026-01-01T12:00:00Z
const START: i64 = 1_767_268_800_000;

/// Supplies the files in order. Without a file, the picker stays open.
#[derive(Clone, Default)]
struct Picker(Arc<Mutex<VecDeque<PickedFileBytes>>>);

impl Picker {
    fn add(&self, name: &str, text: &str) {
        self.0.lock().unwrap().push_back(PickedFileBytes {
            display_name: Some(name.to_owned()),
            bytes: text.as_bytes().to_vec(),
        });
    }
}

impl FileBytesPicker for Picker {
    fn pick_file_bytes(&self, on_read: OnRead) -> FileBytesPickerFuture {
        let file = self.0.lock().unwrap().pop_front();
        Box::pin(async move {
            let Some(file) = file else {
                return std::future::pending().await;
            };
            on_read(file.display_name.as_deref());
            Ok(Some(file))
        })
    }
}

struct TestApp {
    app: tauri::App<MockRuntime>,
    normal: DriverHandle,
    picker: Picker,
    messages: mpsc::Receiver<Value>,
    /// The aircraft, pilots, and settings that the app saves.
    saved: mpsc::Receiver<Value>,
    /// The directory of the files with the task and the targets.
    files: tempfile::TempDir,
}

/// Returns callbacks that report what normal mode saves.
fn callbacks(saved: mpsc::Sender<Value>) -> Callbacks {
    fn report<T: serde::Serialize>(saved: &mpsc::Sender<Value>) -> Box<dyn Fn(T) + Send> {
        let saved = saved.clone();
        Box::new(move |value| {
            let _ = saved.send(json!(value));
        })
    }
    Callbacks {
        persist_settings: report(&saved),
        persist_aircraft: report(&saved),
        persist_pilots: report(&saved),
        ..Callbacks::default()
    }
}

/// The active LS 8 has two configurations, and the ASK 21 has one.
const LS_8: Uuid = Uuid::from_u128(1);
const LS_8_15M: Uuid = Uuid::from_u128(2);
const LS_8_18M: Uuid = Uuid::from_u128(3);
const ASK_21: Uuid = Uuid::from_u128(4);
const ASK_21_DEFAULT: Uuid = Uuid::from_u128(5);

fn aircraft() -> AircraftProfiles {
    let configuration =
        |id: Uuid, preset_id: &str| json!({ "id": id, "presetConfigurationId": preset_id });
    assert_ok!(serde_json::from_value(json!({
        "activeAircraftId": LS_8,
        "activeConfigurationId": LS_8_15M,
        "aircraft": [
            {
                "id": LS_8,
                "presetId": "ls-8",
                "configurations": [
                    configuration(LS_8_15M, "15m"),
                    configuration(LS_8_18M, "18m"),
                ],
            },
            {
                "id": ASK_21,
                "presetId": "ask-21",
                "configurations": [configuration(ASK_21_DEFAULT, "default")],
            },
        ],
    })))
}

impl TestApp {
    /// Shows normal mode on a page.
    fn new(terrain: Terrain) -> Self {
        let (sender, messages) = mpsc::channel();
        let (save, saved) = mpsc::channel();
        let state = StoredState {
            aircraft: aircraft(),
            ..StoredState::default()
        };
        let normal = Driver::spawn(state, callbacks(save), Duration::from_millis(100));
        let picker = Picker::default();
        let files = assert_ok!(tempfile::tempdir());
        let app = capture_channels(move |message| drop(sender.send(message)))
            .manage(modes(normal.clone()))
            .manage(Arc::new(Mutex::new(terrain)))
            .manage(Box::new(picker.clone()) as FileBytesPickerState)
            .manage(ReplayOpening::default())
            .manage(Arc::new(OgnService::default()))
            .manage(Arc::new(TaskFile::new(files.path().to_owned())))
            .manage(NavigationFile::new(files.path().to_owned()))
            .manage(PinnedTargetsFile::new(files.path().to_owned()))
            .invoke_handler(tauri::generate_handler![
                crate::ipc::subscribe,
                crate::ipc::set_qnh,
                crate::ipc::change_setting,
                crate::ipc::start_new_flight,
                crate::ipc::continue_flight,
                crate::ipc::add_external_device,
                crate::ipc::delete_external_device,
                crate::ipc::reorder_external_devices,
                crate::ipc::edit_external_device,
                crate::ipc::set_external_device_enabled,
                crate::ogn::set_traffic_viewport,
                crate::ipc::set_navigation_target,
                crate::task::change_task,
                crate::task::save_task,
                crate::pinned_targets::pin_target,
                crate::pinned_targets::unpin_target,
                crate::pilots::change_pilot,
                crate::aircraft::add_aircraft,
                crate::aircraft::change_aircraft,
                crate::aircraft::select_aircraft,
                crate::aircraft::remove_aircraft,
                crate::aircraft::remove_aircraft_configuration,
                open_replay,
                cancel_replay,
                set_replay_playing,
                set_replay_speed,
                step_replay,
                confirm_replay_clock,
                stop_replay,
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");
        let app = Self {
            app,
            normal,
            picker,
            messages,
            saved,
            files,
        };
        app.load_page();
        app.next_state(0);
        app
    }

    fn load_page(&self) {
        let channel = json!({ "channel": "__CHANNEL__:1" });
        assert_ok!(invoke(&self.app, "subscribe", channel));
    }

    fn open(&self, name: &str, text: &str) -> Result<Value, Value> {
        self.picker.add(name, text);
        invoke(
            &self.app,
            "open_replay",
            json!({ "reading": "__CHANNEL__:2" }),
        )
    }

    fn in_mode(&self, mode: u32, command: &str, mut arguments: Value) -> Result<Value, Value> {
        arguments["mode"] = json!(mode);
        invoke(&self.app, command, arguments)
    }

    /// Returns the next message that `select` accepts.
    fn next<T>(&self, mut select: impl FnMut(&Value) -> Option<T>) -> T {
        loop {
            if let Some(selected) = select(&assert_ok!(self.messages.recv_timeout(PATIENCE))) {
                return selected;
            }
        }
    }

    /// Returns the topics of the next state message, which must be for `mode`.
    fn next_state(&self, mode: u32) -> Vec<Value> {
        let message = self.next(|message| (message["type"] == "state").then(|| message.clone()));
        assert_eq!(message["mode"], mode);
        assert_some!(message["topics"].as_array()).clone()
    }

    /// Returns the next value of a topic after a state message that `select` accepts.
    fn next_topic<T>(&self, topic: &str, mut select: impl FnMut(&Value) -> Option<T>) -> T {
        self.next(|message| {
            let selected = message["topic"] == topic;
            selected.then(|| select(&message["value"])).flatten()
        })
    }
}

fn value<'a>(state: &'a [Value], topic: &str) -> &'a Value {
    let topic = state.iter().find(|it| it["topic"] == topic);
    &assert_some!(topic)["value"]
}

fn longitude(instruments: &Value) -> Option<f64> {
    instruments["gps"]["position"]["longitudeDegrees"].as_f64()
}

async fn set_qnh(driver: &DriverHandle, hectopascals: f64) {
    let qnh = assert_ok!(Qnh::try_from(Pressure::from_hectopascals(hectopascals)));
    assert_ok!(driver.send(SetQnh { qnh }).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_starts_with_the_setup_of_normal_mode_and_plays() {
    let app = TestApp::new(Terrain::default());
    set_qnh(&app.normal, 1000.).await;

    assert_ok_eq!(app.open("Flight.nmea", FLIGHT), json!(true));

    app.next(|message| (message == "Flight.nmea").then_some(()));
    let state = app.next_state(1);
    assert_eq!(value(&state, "qnh"), 1000.);
    assert_eq!(value(&state, "externalDevices"), &json!([]));
    assert_eq!(value(&state, "instruments")["gps"], Value::Null);
    let status = value(&state, "replay");
    let paused = json!({
        "fileName": "Flight.nmea",
        "unixMilliseconds": START,
        "playback": "paused",
        "speed": 1,
    });
    assert_eq!(status, &paused);

    let first = app.next_topic("instruments", longitude);
    app.next_topic("replay", |status| {
        assert_eq!(status["playback"], "playing");
        (status["unixMilliseconds"] == START + 1_000).then_some(())
    });
    let modes = app.app.state::<Arc<Modes>>();
    let trail = assert_some!(modes.overlay_trail(assert_ok!("1".parse())));
    let longitudes = trail.iter().map(|sample| sample.position.longitude_degrees);
    let longitudes: Vec<_> = longitudes.collect();
    assert_eq!(longitudes.len(), 2);
    assert_eq!(longitudes[0], first);
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_changes_its_speed() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);

    assert_ok!(app.in_mode(1, "set_replay_speed", json!({ "speed": 50 })));
    app.next_topic("replay", |status| (status["speed"] == 50).then_some(()));
    assert_err!(app.in_mode(1, "set_replay_speed", json!({ "speed": 0 })));
}

#[tokio::test(flavor = "multi_thread")]
async fn paused_replay_advances_by_a_single_step() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    assert_ok!(app.in_mode(1, "set_replay_playing", json!({ "playing": false })));
    let paused_at = app.next_topic("replay", |status| {
        let paused = status["playback"] == "paused";
        paused.then(|| assert_some!(status["unixMilliseconds"].as_i64()))
    });

    // The only other fix is at 1 s, and the pause came before it.
    assert_lt!(paused_at, START + 1_000);
    assert_ok!(app.in_mode(1, "step_replay", json!({})));

    let status = app.next_topic("replay", |status| Some(status.clone()));
    assert_eq!(status["unixMilliseconds"], START + 1_000);
    assert_eq!(status["playback"], "paused");
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_waits_until_the_page_confirms_the_clock() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    assert_ok!(app.in_mode(1, "set_replay_speed", json!({ "speed": 50 })));
    let reach = |seconds: i64| {
        app.next_topic("replay", |status| {
            (status["unixMilliseconds"] == START + seconds * 1_000).then_some(())
        });
    };

    reach(10);
    assert_err!(app.messages.recv_timeout(Duration::from_millis(100)));

    let clock = json!({ "unixMilliseconds": START + 5_000 });
    assert_ok!(app.in_mode(1, "confirm_replay_clock", clock));
    reach(15);
}

#[tokio::test(flavor = "multi_thread")]
async fn hidden_topics_do_not_reach_the_webview_and_stop_shows_normal_mode() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);

    set_qnh(&app.normal, 1000.).await;
    assert_ok!(app.in_mode(1, "set_qnh", json!({ "qnh": 1020. })));
    assert_eq!(app.next_topic("qnh", Value::as_f64), 1020.);

    assert_ok!(app.in_mode(1, "stop_replay", json!({})));
    let state = app.next_state(0);
    assert_eq!(value(&state, "qnh"), 1000.);
    assert_eq!(value(&state, "replay"), &Value::Null);
    assert_eq!(value(&state, "instruments")["gps"], Value::Null);
    assert_err!(app.in_mode(1, "set_qnh", json!({ "qnh": 1020. })));

    set_qnh(&app.normal, 1010.).await;
    assert_eq!(app.next_topic("qnh", Value::as_f64), 1010.);
}

#[tokio::test(flavor = "multi_thread")]
async fn new_page_shows_the_running_replay() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    let position = app.next_topic("instruments", longitude);

    app.load_page();

    let state = app.next_state(1);
    assert_some!(longitude(value(&state, "instruments")).filter(|it| *it <= position));
}

#[tokio::test(flavor = "multi_thread")]
async fn second_replay_ends_the_first_one() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("First.nmea", FLIGHT));
    app.next_state(1);
    let first = assert_some!(
        app.app
            .state::<Arc<Modes>>()
            .driver(assert_ok!("1".parse()))
    );

    assert_ok!(app.open("Second.nmea", FLIGHT));

    let state = app.next_state(2);
    assert_eq!(value(&state, "replay")["fileName"], "Second.nmea");
    let stopped = tokio::time::timeout(PATIENCE, async {
        while first.is_running() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    });
    assert_ok!(stopped.await);
    // The late command of the pilot must not end the second replay.
    assert_err!(app.in_mode(1, "stop_replay", json!({})));
    assert_ok!(app.in_mode(2, "set_replay_playing", json!({ "playing": false })));
}

#[tokio::test(flavor = "multi_thread")]
#[tracing_test::traced_test]
async fn unusable_file_changes_nothing() {
    let app = TestApp::new(Terrain::default());

    for name in ["Broken.igc", "Broken.nmea"] {
        assert_err!(app.open(name, "broken"));
        app.next(|message| (message == name).then_some(()));
    }
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    assert!(String::from_utf8_lossy(&logs).contains("Could not open the replay"));

    assert_ok!(app.in_mode(0, "set_qnh", json!({ "qnh": 1000. })));
    let message = assert_ok!(app.messages.recv_timeout(PATIENCE));
    assert_eq!(message["topic"], "qnh");
}

#[tokio::test(flavor = "multi_thread")]
async fn cancel_ends_the_opening_and_changes_nothing() {
    let app = TestApp::new(Terrain::default());
    let opening = app.app.state::<ReplayOpening>();
    let window = tauri::WebviewWindowBuilder::new(&app.app, "opening", Default::default());
    let window = assert_ok!(window.build());
    let open = tokio::task::spawn_blocking(move || {
        let body = json!({ "reading": "__CHANNEL__:2" });
        let request = crate::test_support::request("open_replay", body);
        let response = assert_ok!(tauri::test::get_ipc_response(&window, request));
        assert_ok!(response.deserialize::<bool>())
    });
    let started = tokio::time::timeout(PATIENCE, async {
        while opening.0.lock().unwrap().is_none() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    });
    assert_ok!(started.await);

    assert_ok!(invoke(&app.app, "cancel_replay", json!({})));

    assert!(!assert_ok!(open.await));
    assert_err!(app.in_mode(1, "set_qnh", json!({ "qnh": 1000. })));
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_never_asks_the_flight_boundary_question() {
    let mut core = updraft_core::Core::new(SettingsSnapshot::default());
    // The RMC sentences are in one event, because the time goes back.
    let flight = FLIGHT.replace("$GPRMC,120001.00", "$GPRMC,115000.00");
    let device = AddExternalDevice::new(ConnectionSpec::tcp("replay", 0));
    let device_id = core.apply(device, Timestamp::default()).response;
    for line in flight.split_inclusive('\n').take(2) {
        let bytes = updraft_core::Bytes::new(device_id, line.as_bytes());
        core.apply(bytes, Timestamp::default());
    }
    let question = |topic: &Topic| matches!(topic, Topic::FlightBoundaryQuestion(Some(_)));
    assert!(core.topics().iter().any(question), "normal mode should ask");

    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", &flight));
    app.next_state(1);
    app.next(|message| {
        let question = message["topic"] == "flightBoundaryQuestion";
        assert!(!question || message["value"].is_null());
        question.then_some(())
    });
    app.load_page();
    assert_eq!(
        value(&app.next_state(1), "flightBoundaryQuestion"),
        &Value::Null
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn paused_replay_follows_a_terrain_change() {
    let directory = assert_ok!(tempfile::tempdir());
    let path = directory.path().join("enroute/Europe/a.terrain");
    assert_ok!(std::fs::create_dir_all(path.parent().unwrap()));
    write_terrain(&path, &[(0, 0, 0, &elevation_webp(100))]);
    let app = TestApp::new(assert_ok!(Terrain::load(directory.path())));
    let elevation = |instruments: &Value| instruments["terrainElevation"]["meters"].as_f64();

    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    assert_eq!(app.next_topic("instruments", elevation), 100.);
    assert_ok!(app.in_mode(1, "set_replay_playing", json!({ "playing": false })));
    app.next_topic("replay", |status| {
        (status["playback"] == "paused").then_some(())
    });

    let terrain = app.app.state::<Arc<Mutex<Terrain>>>();
    assert_ok!(
        terrain
            .lock()
            .unwrap()
            .set_enabled("enroute/Europe/a.terrain", false)
    );

    app.next_topic("instruments", |it| elevation(it).is_none().then_some(()));
}

#[tokio::test(flavor = "multi_thread")]
async fn trail_resource_serves_the_replay_until_it_ends() {
    let app = TestApp::new(Terrain::default());
    let directory = assert_ok!(tempfile::tempdir());
    let path = directory.path().join("state.sqlite");
    app.app.manage(FlightRecordingPath(path));
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_topic("trail", |trail| {
        (trail["sample"]["unixMilliseconds"] == START + 1_000).then_some(())
    });
    let request = async |since: i64| {
        let query = format!("since={since}&mode=1");
        let response = trail_resource_response(app.app.handle().clone(), Some(query)).await;
        let times = serde_json::from_slice::<Value>(response.body())
            .ok()
            .map(|samples| {
                let samples = assert_some!(samples.as_array()).clone();
                let times = samples
                    .iter()
                    .map(|it| assert_some!(it["unixMilliseconds"].as_i64()));
                times.collect::<Vec<_>>()
            });
        (response.status(), times)
    };

    let all = Some(vec![START, START + 1_000]);
    assert_eq!(request(0).await, (StatusCode::OK, all));
    let last = Some(vec![START + 1_000]);
    assert_eq!(request(START + 1).await, (StatusCode::OK, last));

    assert_ok!(app.in_mode(1, "stop_replay", json!({})));
    assert_eq!(request(0).await, (StatusCode::NOT_FOUND, None));
}

#[tokio::test(flavor = "multi_thread")]
async fn profile_resource_serves_the_complete_file_until_the_replay_ends() {
    let app = TestApp::new(Terrain::default());
    let gga = "$GPGGA,120001.00,5049.38,N,00611.15,E,1,08,1.0,200.0,M,,M,,\r\n";
    let flight = FLIGHT.replacen("$GPRMC,120001.00", &format!("{gga}$GPRMC,120001.00"), 1);
    assert_ok!(app.open("Flight.nmea", &flight));
    let request = |query| replay_profile_response(app.app.handle(), query);

    let response = request(Some("mode=1"));

    assert_eq!(response.status(), StatusCode::OK);
    let profile: Value = assert_ok!(serde_json::from_slice(response.body()));
    let expected = json!({
        "start": START,
        "end": START + 3_600_000,
        "firstFix": START,
        "points": [{ "unixMilliseconds": START + 1_000, "altitudeMeters": 200. }],
    });
    assert_eq!(profile, expected);
    assert_eq!(request(None).status(), StatusCode::BAD_REQUEST);
    assert_eq!(request(Some("mode=0")).status(), StatusCode::NOT_FOUND);

    assert_ok!(app.in_mode(1, "stop_replay", json!({})));
    assert_eq!(request(Some("mode=1")).status(), StatusCode::NOT_FOUND);
}

impl TestApp {
    /// Returns the current value of a topic in normal mode and in the first replay.
    async fn in_both_modes(&self, topic: &str) -> [Value; 2] {
        let modes = self.app.state::<Arc<Modes>>();
        let replay = assert_some!(modes.driver(assert_ok!("1".parse())));
        let mut values = Vec::new();
        for driver in [&self.normal, &replay] {
            let (sender, state) = tokio::sync::oneshot::channel();
            let state_sink = Box::new(move |topics: Vec<Topic>| sender.send(topics).unwrap());
            driver.subscribe_with_state(state_sink, Box::new(|_| false));
            let state = json!(assert_ok!(state.await));
            values.push(value(assert_some!(state.as_array()), topic).clone());
        }
        assert_ok!(values.try_into())
    }

    /// Returns what the app saved since the last call.
    fn saved(&self) -> Vec<Value> {
        self.saved.try_iter().collect()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn lasting_setup_changes_in_both_modes_and_is_saved_once() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    let [pilots, _] = app.in_both_modes("pilots").await;
    let pilot_id = &pilots["activePilotId"];

    for (command, arguments, topic) in [
        (
            "change_setting",
            json!({ "change": { "type": "trailLength", "length": 10 } }),
            "settings",
        ),
        (
            "change_pilot",
            json!({ "pilotId": pilot_id, "change": { "type": "name", "name": "Otto" } }),
            "pilots",
        ),
        (
            "change_aircraft",
            json!({ "aircraftId": LS_8, "change": { "type": "registration", "registration": "D-1234" } }),
            "aircraft",
        ),
    ] {
        let before = app.in_both_modes(topic).await;
        assert_ok!(app.in_mode(1, command, arguments));
        let [normal, replay] = app.in_both_modes(topic).await;
        assert_ne!(normal, before[0], "{command}");
        assert_eq!(normal, replay, "{command}");
        assert_eq!(app.saved().len(), 1, "{command}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn selected_aircraft_stays_in_the_replay_and_both_selections_block_a_removal() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));

    let select = json!({ "aircraftId": ASK_21, "configurationId": ASK_21_DEFAULT });
    assert_ok!(app.in_mode(1, "select_aircraft", select));

    let active = app
        .in_both_modes("aircraft")
        .await
        .map(|it| it["activeAircraftId"].clone());
    assert_eq!(active, [json!(LS_8), json!(ASK_21)]);
    for (id, configuration_id) in [(LS_8, LS_8_15M), (ASK_21, ASK_21_DEFAULT)] {
        let aircraft = json!({ "aircraftId": id });
        assert_err!(app.in_mode(1, "remove_aircraft", aircraft));
        let configuration = json!({ "aircraftId": id, "configurationId": configuration_id });
        assert_err!(app.in_mode(1, "remove_aircraft_configuration", configuration));
    }
    assert_eq!(app.saved(), Vec::<Value>::new());

    let configuration = json!({ "aircraftId": LS_8, "configurationId": LS_8_18M });
    assert_ok!(app.in_mode(1, "remove_aircraft_configuration", configuration));
    let saved = app.saved();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0]["activeAircraftId"], json!(LS_8));
    let lists = app
        .in_both_modes("aircraft")
        .await
        .map(|it| it["aircraft"].clone());
    assert_eq!(
        assert_some!(lists[0][0]["configurations"].as_array()).len(),
        1
    );
    assert_eq!(lists[0], lists[1]);
}

#[tokio::test(flavor = "multi_thread")]
async fn added_aircraft_has_the_same_id_and_becomes_active_in_both_modes() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));

    let aircraft = json!({
        "registration": "D-5678",
        "radioIds": [],
        "presetId": "ls-8",
        "presetConfigurationIds": ["15m"],
        "flyConfiguration": 0,
    });
    let id = assert_ok!(app.in_mode(1, "add_aircraft", json!({ "aircraft": aircraft })));

    let [normal, replay] = app.in_both_modes("aircraft").await;
    assert_eq!(normal["activeAircraftId"], id);
    assert_eq!(normal, replay);
}

#[tokio::test(flavor = "multi_thread")]
async fn task_and_targets_of_a_replay_are_not_saved() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    let target = json!({
        "type": "waypoint",
        "name": "Home",
        "latitudeDegrees": 50.,
        "longitudeDegrees": 6.,
        "elevationMeters": 100.,
    });

    for (command, arguments) in [
        (
            "change_task",
            json!({ "command": { "type": "add", "target": target } }),
        ),
        ("save_task", json!({})),
        ("set_navigation_target", json!({ "target": target })),
        ("pin_target", json!({ "target": target })),
        ("pin_target", json!({ "target": { "type": "task" } })),
        ("unpin_target", json!({ "id": 1 })),
    ] {
        assert_ok_eq!(app.in_mode(1, command, arguments), json!(true));
    }

    let files = assert_ok!(std::fs::read_dir(app.files.path()));
    assert_eq!(files.count(), 0);
    for topic in ["task", "navigation", "pinnedTargets", "recentTargets"] {
        let [normal, replay] = app.in_both_modes(topic).await;
        assert_ne!(normal, replay, "{topic}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_rejects_the_commands_for_devices_the_flight_and_live_traffic() {
    let app = TestApp::new(Terrain::default());
    let bounds = json!({ "bounds": [6, 50, 7, 51] });
    assert_ok!(app.in_mode(0, "set_traffic_viewport", bounds.clone()));
    let ogn = app.app.state::<Arc<OgnService>>();
    assert!(ogn.has_viewport());

    assert_ok!(app.open("Flight.nmea", FLIGHT));

    assert!(!ogn.has_viewport());
    let spec = json!({ "type": "tcp", "host": "127.0.0.1", "port": 4353 });
    for (command, arguments) in [
        ("start_new_flight", json!({})),
        ("continue_flight", json!({})),
        ("add_external_device", json!({ "spec": spec })),
        (
            "edit_external_device",
            json!({ "deviceId": 0, "spec": spec }),
        ),
        ("delete_external_device", json!({ "deviceId": 0 })),
        ("reorder_external_devices", json!({ "order": [0] })),
        (
            "set_external_device_enabled",
            json!({ "deviceId": 0, "enabled": false }),
        ),
        ("set_traffic_viewport", bounds),
    ] {
        let error = assert_err!(app.in_mode(1, command, arguments), "{command}");
        assert_eq!(error, json!("Not available in a replay"), "{command}");
    }
    assert!(!ogn.has_viewport());
}
