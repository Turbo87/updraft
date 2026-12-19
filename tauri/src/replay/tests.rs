use super::*;
use crate::driver::DriverHandle;
use crate::file_picker::{FileBytesPicker, FileBytesPickerFuture, OnRead};
use crate::flight_recording::FlightRecordingPath;
use crate::terrain::tests::{elevation_webp, write_terrain};
use crate::test_support::{capture_channels, invoke, modes, spawn_driver};
use crate::trail_resource::trail_resource_response;
use claims::{assert_err, assert_ok, assert_ok_eq, assert_some};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::Duration;
use tauri::Manager as _;
use tauri::http::StatusCode;
use tauri::test::MockRuntime;
use updraft_core::{AirspaceState, Qnh, SetQnh, SettingsSnapshot};
use updraft_units::Pressure;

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
}

impl TestApp {
    /// Shows normal mode on a page.
    fn new(terrain: Terrain) -> Self {
        let (sender, messages) = mpsc::channel();
        let normal = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let picker = Picker::default();
        let app = capture_channels(move |message| sender.send(message).unwrap())
            .manage(modes(normal.clone()))
            .manage(Arc::new(Mutex::new(terrain)))
            .manage(Box::new(picker.clone()) as FileBytesPickerState)
            .manage(ReplayOpening::default())
            .invoke_handler(tauri::generate_handler![
                crate::ipc::subscribe,
                crate::ipc::set_qnh,
                open_replay,
                cancel_replay,
                set_replay_playing,
                stop_replay,
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");
        let app = Self {
            app,
            normal,
            picker,
            messages,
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
    let paused =
        json!({ "fileName": "Flight.nmea", "unixMilliseconds": START, "playback": "paused" });
    assert_eq!(status, &paused);

    let first = app.next_topic("instruments", longitude);
    app.next_topic("replay", |status| {
        assert_eq!(status["playback"], "playing");
        (status["unixMilliseconds"] == START + 1_000).then_some(())
    });
    let modes = app.app.state::<Modes>();
    let trail = assert_some!(modes.overlay_trail(assert_ok!("1".parse())));
    let longitudes = trail.iter().map(|sample| sample.position.longitude_degrees);
    let longitudes: Vec<_> = longitudes.collect();
    assert_eq!(longitudes.len(), 2);
    assert_eq!(longitudes[0], first);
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
    let first = assert_some!(app.app.state::<Modes>().driver(assert_ok!("1".parse())));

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
    let question = |topic: &updraft_core::Topic| {
        matches!(topic, updraft_core::Topic::FlightBoundaryQuestion(Some(_)))
    };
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
