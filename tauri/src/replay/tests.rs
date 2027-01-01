use super::debug_recording::tests::{BLUETOOTH_1, INTERNAL_GPS, TCP_0, fix, recording};
use super::profile::replay_profile_response;
use super::*;
use crate::debug_recording::DebugRecorder;
use crate::driver::{DriverHandle, StoredState};
use crate::file_picker::{FileBytesPicker, FileBytesPickerFuture, OnRead};
use crate::flight_recording::FlightRecordingPath;
use crate::igc_log::tests::{FIRST, flight_text, new_igc_log, new_writer, sentences};
use crate::navigation::NavigationFile;
use crate::ogn::OgnService;
use crate::pinned_targets::PinnedTargetsFile;
use crate::task::TaskFile;
use crate::terrain::tests::{elevation_webp, write_terrain};
use crate::test_support::{capture_channels, invoke, modes};
use crate::trail_resource::trail_resource_response;
use approx::assert_abs_diff_eq;
use claims::{
    assert_err, assert_err_eq, assert_gt, assert_lt, assert_ok, assert_ok_eq, assert_some,
    assert_some_eq,
};
use serde_json::{Value, json};
use std::assert_matches;
use std::collections::VecDeque;
use std::sync::mpsc;
use std::time::Duration;
use tauri::Manager as _;
use tauri::http::StatusCode;
use tauri::test::MockRuntime;
use updraft_core::{
    AircraftProfiles, Bytes, IgcLogWrite, Qnh, ReplaceFlarmnetDatabase, SetQnh, SettingsSnapshot,
    TaskId, Topic,
};
use updraft_flarmnet::FlarmnetDatabase;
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
    fn add(&self, name: &str, contents: impl AsRef<[u8]>) {
        self.0.lock().unwrap().push_back(PickedFileBytes {
            display_name: Some(name.to_owned()),
            bytes: contents.as_ref().to_vec(),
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
    /// The aircraft, pilots, traffic records, and settings that the app saves.
    saved: mpsc::Receiver<Value>,
    /// The writes for the IGC files.
    igc_log: mpsc::Receiver<IgcLogWrite>,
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
        persist_traffic_records: report(&saved),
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
            igc_log: Some(new_igc_log()),
            ..StoredState::default()
        };
        let (write_igc_log, igc_log) = mpsc::channel();
        let callbacks = Callbacks {
            write_igc_log: Box::new(move |write| drop(write_igc_log.send(write))),
            ..callbacks(save)
        };
        let normal = Driver::spawn(state, callbacks, Duration::from_millis(100));
        let picker = Picker::default();
        let files = assert_ok!(tempfile::tempdir());
        let recorder = DebugRecorder::spawn(files.path().into(), "Updraft".to_owned());
        let recorder = assert_ok!(recorder);
        let app = capture_channels(move |message| drop(sender.send(message)))
            .manage(modes(normal.clone()))
            .manage(Arc::new(Mutex::new(terrain)))
            .manage(Box::new(picker.clone()) as FileBytesPickerState)
            .manage(ReplayOpening::default())
            .manage(recorder)
            .manage(new_writer(files.path().to_owned()))
            .manage(Arc::new(OgnService::default()))
            .manage(Arc::new(TaskFile::new(files.path().to_owned())))
            .manage(NavigationFile::new(files.path().to_owned()))
            .manage(PinnedTargetsFile::new(files.path().to_owned()))
            .invoke_handler(tauri::generate_handler![
                crate::ipc::subscribe,
                crate::ipc::set_qnh,
                crate::ipc::change_setting,
                crate::ipc::set_engine_run_removed,
                crate::ipc::start_new_flight,
                crate::ipc::continue_flight,
                crate::igc_log::commands::stop_igc_log,
                crate::ipc::add_external_device,
                crate::ipc::delete_external_device,
                crate::ipc::reorder_external_devices,
                crate::ipc::edit_external_device,
                crate::ipc::set_external_device_enabled,
                crate::ogn::set_traffic_viewport,
                crate::ipc::set_navigation_target,
                crate::task::change_task,
                crate::task::save_task,
                crate::task::open_task,
                crate::task::open_new_task,
                crate::task::copy_task,
                crate::task::copy_task_at_takeoff,
                crate::task::remove_task,
                crate::task::undo_task_removal,
                crate::task::rename_task,
                crate::pinned_targets::pin_target,
                crate::pinned_targets::unpin_target,
                crate::pilots::change_pilot,
                crate::traffic_records::set_buddy_color,
                crate::traffic_records::set_entered_values,
                crate::aircraft::add_aircraft,
                crate::aircraft::change_aircraft,
                crate::aircraft::change_load,
                crate::aircraft::select_aircraft,
                crate::aircraft::remove_aircraft,
                crate::aircraft::remove_aircraft_configuration,
                open_replay,
                replay_debug_recording,
                replay_igc_log,
                cancel_replay,
                set_replay_playing,
                set_replay_speed,
                step_replay,
                seek_replay,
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
            igc_log,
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

    fn open(&self, name: &str, contents: impl AsRef<[u8]>) -> Result<Value, Value> {
        self.picker.add(name, contents);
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
        "seek": null,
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
async fn only_the_data_of_normal_mode_gets_an_igc_file() {
    let app = TestApp::new(Terrain::default());
    let flight: Vec<_> = sentences(60).collect();
    let device = AddExternalDevice::new(ConnectionSpec::tcp("127.0.0.1", 4353));
    let device = assert_ok!(app.normal.send(device).await);

    assert_ok!(app.open("Flight.nmea", flight.concat()));
    app.next_state(1);
    app.seek(1, START + 59_000);
    let state = app.next_state(1);
    assert_eq!(value(&state, "flightState")["airborne"]["value"], true);
    assert_err!(app.igc_log.try_recv());

    for data in flight {
        assert_ok!(app.normal.send(Bytes::new(device, data)).await);
    }
    let write = assert_ok!(app.igc_log.recv_timeout(PATIENCE));
    assert_matches!(write, IgcLogWrite::Start(_));

    assert_ok!(app.in_mode(0, "stop_igc_log", json!({})));
    assert_some_eq!(app.igc_log.try_iter().last(), IgcLogWrite::End);
}

#[tokio::test(flavor = "multi_thread")]
async fn state_starts_with_the_clock() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    assert_eq!(app.next_state(1)[0]["topic"], "replay");

    app.seek(1, START + 1_000);
    assert_eq!(app.next_state(1)[0]["topic"], "replay");

    assert_ok!(app.in_mode(1, "stop_replay", json!({})));
    assert_eq!(app.next_state(0)[0]["topic"], "replay");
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
async fn unusable_debug_recording_gives_the_reason() {
    let app = TestApp::new(Terrain::default());
    let file = recording(&[TCP_0], &[(0, 0, FLIGHT)]);

    let error = assert_err!(app.open("a.pcapng.gz", file.repeat(2)));
    assert_eq!(error, "severalSections");
    let error = assert_err!(app.open(
        "a.pcapng.gz",
        recording(&[TCP_0], &[] as &[(usize, u64, &str)])
    ));
    assert_eq!(error, "noData");
    let error = assert_err!(app.open("a.pcapng.gz", &file[..5]));
    assert_eq!(error, "unusable");
}

#[tokio::test(flavor = "multi_thread")]
async fn stored_debug_recording_opens_by_its_name_after_the_recording_stops() {
    let app = TestApp::new(Terrain::default());
    let recorder = app.app.state::<DebugRecorder>();
    let mut status = recorder.status();
    recorder.start();
    let device = recorder.external_device(&ConnectionSpec::tcp("flarm", 4353), 0);
    device.record(FLIGHT.as_bytes());
    let active = assert_ok!(status.wait_for(|status| status.active_file.is_some()).await);
    let name = json!({ "name": active.active_file });
    drop(active);

    let open = |name: &Value| invoke(&app.app, "replay_debug_recording", name.clone());
    assert_err_eq!(open(&name), json!("unusable"));
    assert_err_eq!(open(&json!({ "name": "../a.nmea" })), json!("unusable"));
    assert_ok!(recorder.stop().await);
    assert_ok_eq!(open(&name), json!(true));

    let state = app.next_state(1);
    assert_eq!(value(&state, "replay")["fileName"], name["name"]);
    assert_eq!(
        longitude(&app.next_topic("instruments", |it| Some(it.clone()))),
        Some(6. + 11.15 / 60.)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn stored_igc_log_opens_by_its_name() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(std::fs::write(app.files.path().join(FIRST), flight_text()));
    let open = |name: &str| invoke(&app.app, "replay_igc_log", json!({ "name": name }));

    // The file exists, but the name is not the name of an IGC log.
    let path = app.files.path().join(FIRST);
    assert_err_eq!(open(&path.to_string_lossy()), json!("unusable"));
    assert_ok_eq!(open(FIRST), json!(true));

    let state = app.next_state(1);
    assert_eq!(value(&state, "replay")["fileName"], FIRST);
}

#[tokio::test(flavor = "multi_thread")]
async fn debug_recording_uses_the_source_priority_and_starts_at_the_first_packet() {
    let app = TestApp::new(Terrain::default());
    let mut sentences = FLIGHT.split_inclusive('\n');
    let (first, second) = (
        assert_some!(sentences.next()),
        assert_some!(sentences.next()),
    );
    let file = recording(
        &[BLUETOOTH_1, TCP_0, INTERNAL_GPS],
        &[
            (0, 0, "$PFLAU,0\r\n"),
            (1, 40_000, second),
            (0, 40_000, first),
            (2, 40_000, &fix(1)),
        ],
    );

    assert_ok!(app.open("a.pcapng.gz", file));
    let state = app.next_state(1);
    assert_eq!(value(&state, "externalDevices"), &json!([]));
    let clock = &value(&state, "replay")["unixMilliseconds"];
    assert_eq!(clock, START + 1_000 - 40_000);

    app.seek(1, i64::MAX);
    let state = app.next_state(1);
    assert_eq!(value(&state, "replay")["unixMilliseconds"], START + 1_000);
    let position = &value(&state, "instruments")["gps"]["position"];
    assert_abs_diff_eq!(
        assert_some!(position["longitudeDegrees"].as_f64()),
        6. + 11.15 / 60.,
        epsilon = 1e-6
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn jump_of_the_gps_time_in_a_debug_recording_continues_the_flight() {
    let app = TestApp::new(Terrain::default());
    let first = assert_some!(FLIGHT.split_inclusive('\n').next());
    let later = first.replace("120000", "163000");
    let file = recording(&[TCP_0], &[(0, 0, first), (0, 1_000, &later)]);
    assert_ok!(app.open("a.pcapng.gz", file));
    app.next_state(1);

    app.seek(1, i64::MAX);

    let state = app.next_state(1);
    assert_eq!(value(&state, "flightBoundaryQuestion"), &Value::Null);
    let trail = app
        .app
        .state::<Arc<Modes>>()
        .overlay_trail(assert_ok!("1".parse()));
    assert_eq!(assert_some!(trail).len(), 2);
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
        "engineRuns": [],
    });
    assert_eq!(profile, expected);
    assert_eq!(request(None).status(), StatusCode::BAD_REQUEST);
    assert_eq!(request(Some("mode=0")).status(), StatusCode::NOT_FOUND);

    assert_ok!(app.in_mode(1, "stop_replay", json!({})));
    assert_eq!(request(Some("mode=1")).status(), StatusCode::NOT_FOUND);
}

impl TestApp {
    /// Returns the current value of each topic in a mode.
    async fn topics(&self, mode: u32) -> Vec<Value> {
        let modes = self.app.state::<Arc<Modes>>();
        let driver = assert_some!(modes.driver(assert_ok!(mode.to_string().parse())));
        let (sender, mut states) = tokio::sync::mpsc::unbounded_channel();
        let state_sink = Box::new(move |topics: Vec<Topic>| sender.send(topics).unwrap());
        driver.subscribe_with_state(state_sink, Box::new(|_| false));
        let state = json!(assert_some!(states.recv().await));
        assert_some!(state.as_array()).clone()
    }

    /// Returns the current value of a topic in normal mode and in the first replay.
    async fn in_both_modes(&self, topic: &str) -> [Value; 2] {
        let [normal, replay] = [self.topics(0).await, self.topics(1).await];
        [normal, replay].map(|topics| value(&topics, topic).clone())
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
            "set_buddy_color",
            json!({ "radioId": "DD1234", "color": "green" }),
            "trafficRecords",
        ),
        (
            "set_entered_values",
            json!({ "radioId": "DD1234", "values": { "pilot": "Example Pilot" } }),
            "trafficRecords",
        ),
        (
            "change_aircraft",
            json!({ "aircraftId": LS_8, "change": { "type": "registration", "registration": "D-1234" } }),
            "aircraft",
        ),
        (
            "change_load",
            json!({ "aircraftId": LS_8, "change": { "type": "baggage", "baggage": 5. } }),
            "load",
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
async fn only_the_received_values_of_the_shown_mode_decide_which_entered_values_are_stored() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    let json = br#"[{"flarm_id":"DD1234","call_sign":"AB"}]"#;
    let database = Arc::new(assert_ok!(FlarmnetDatabase::from_json(json)));
    let replace = ReplaceFlarmnetDatabase(database);
    assert_ok!(app.normal.send(replace).await);
    let enter = |mode, values| {
        let arguments = json!({ "radioId": "DD1234", "values": values });
        app.in_mode(mode, "set_entered_values", arguments)
    };

    assert_ok!(enter(1, json!({ "competitionId": "AB" })));
    let [normal, replay] = app.in_both_modes("trafficRecords").await;
    assert_eq!(normal["DD1234"]["entered"]["competitionId"], "AB");
    assert_eq!(normal, replay);

    assert_ok!(enter(0, json!({ "competitionId": "AB" })));
    assert_eq!(
        app.in_both_modes("trafficRecords").await,
        [json!({}), json!({})]
    );
    assert_err!(enter(0, json!({ "frequency": "99.5" })));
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
            json!({ "taskId": TaskId::default(), "command": { "type": "edit", "points": [{ "id": 0, "target": target }], "rules": {} } }),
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
async fn replay_rejects_the_commands_for_devices_the_flight_live_traffic_and_other_tasks() {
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
        ("stop_igc_log", json!({})),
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
        ("open_task", json!({ "taskId": TaskId::default() })),
        ("open_new_task", json!({})),
        ("copy_task", json!({ "taskId": TaskId::default() })),
        ("copy_task_at_takeoff", json!({})),
        ("remove_task", json!({ "taskId": TaskId::default() })),
        ("undo_task_removal", json!({ "taskId": TaskId::default() })),
        (
            "rename_task",
            json!({ "taskId": TaskId::default(), "name": "Task A" }),
        ),
    ] {
        let error = assert_err!(app.in_mode(1, command, arguments), "{command}");
        assert_eq!(error, json!("Not available in a replay"), "{command}");
    }
    assert!(!ogn.has_viewport());
}

/// The first 2 minutes of a recorded flight with traffic.
fn recorded_flight() -> String {
    let nmea = include_str!("../../../testdata/flight_1.nmea");
    let first = assert_some!(nmea.lines().find(|line| line.starts_with("$GPRMC")));
    let seconds = |line: &str| -> Option<u32> {
        let time = line.strip_prefix("$GPRMC,")?.get(..6)?;
        let part = |range: std::ops::Range<usize>| time.get(range)?.parse::<u32>().ok();
        Some(part(0..2)? * 3_600 + part(2..4)? * 60 + part(4..6)?)
    };
    let end = assert_some!(seconds(first)) + 120;
    let lines = nmea.split_inclusive('\n');
    lines
        .take_while(|line| seconds(line).is_none_or(|it| it <= end))
        .collect()
}

impl TestApp {
    fn seek(&self, mode: u32, unix_milliseconds: i64) {
        let target = json!({ "unixMilliseconds": unix_milliseconds });
        assert_ok!(self.in_mode(mode, "seek_replay", target));
    }

    /// Pauses a replay and returns its clock.
    fn pause(&self, mode: u32) -> i64 {
        let playing = json!({ "playing": false });
        assert_ok!(self.in_mode(mode, "set_replay_playing", playing));
        self.next_topic("replay", |status| {
            let paused = status["playback"] == "paused";
            paused.then(|| assert_some!(status["unixMilliseconds"].as_i64()))
        })
    }

    /// Returns all topics and the trail of a paused replay after the contest calculation.
    async fn finished_state(&self, mode: u32) -> (Vec<Value>, Vec<Value>) {
        let modes = self.app.state::<Arc<Modes>>();
        let trail = assert_some!(modes.overlay_trail(assert_ok!(mode.to_string().parse())));
        let trail: Vec<_> = trail.iter().map(|sample| json!(sample)).collect();
        let newest = &assert_some!(trail.last())["unixMilliseconds"];
        let calculated = async {
            loop {
                let topics = self.topics(mode).await;
                if &value(&topics, "contest")["result"]["lastFix"] == newest {
                    return topics;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        (
            assert_ok!(tokio::time::timeout(PATIENCE, calculated).await),
            trail,
        )
    }
}

/// Returns a debug recording of the first 2 minutes of a flight. A device sends the flight in
/// pieces that split the sentences. A vario and the internal GPS send data at the same times.
fn recorded_debug_data() -> Vec<u8> {
    let flight = recorded_flight();
    let pieces: Vec<_> = flight.as_bytes().chunks(70).collect();
    let mut packets = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        let at = index as u64 * 120_000 / pieces.len() as u64;
        packets.push((0, at, str::from_utf8(piece).unwrap().to_owned()));
        if index % 10 == 0 {
            let altitude = 300 + index;
            packets.push((1, at, format!("$LXWP0,N,90.0,{altitude}.0,1.5,,,,,,,,\r\n")));
            packets.push((2, at, fix(index as i64 / 10)));
        }
    }
    recording(&[TCP_0, BLUETOOTH_1, INTERNAL_GPS], &packets)
}

#[tokio::test(flavor = "multi_thread")]
async fn seek_in_both_directions_gives_the_state_of_the_playback() {
    assert_seek_gives_the_state_of_the_playback("Flight.nmea", recorded_flight().as_bytes()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn seek_in_a_debug_recording_gives_the_state_of_the_playback() {
    assert_seek_gives_the_state_of_the_playback("Flight.pcapng.gz", &recorded_debug_data()).await;
}

async fn assert_seek_gives_the_state_of_the_playback(file_name: &str, flight: &[u8]) {
    let directory = assert_ok!(tempfile::tempdir());
    let path = directory.path().join("enroute/Europe/a.terrain");
    assert_ok!(std::fs::create_dir_all(path.parent().unwrap()));
    write_terrain(&path, &[(0, 0, 0, &elevation_webp(100))]);
    let app = TestApp::new(assert_ok!(Terrain::load(directory.path())));
    let waypoint = |name: &str, latitude: f64| {
        json!({
            "type": "waypoint",
            "name": name,
            "latitudeDegrees": latitude,
            "longitudeDegrees": 6.2,
            "elevationMeters": 200.,
        })
    };
    let free_place =
        json!({ "type": "mapPosition", "latitudeDegrees": 50.9, "longitudeDegrees": 6.2 });
    let points = [
        json!({ "id": 0, "target": waypoint("Start", 50.8) }),
        json!({ "id": 1, "target": free_place }),
        json!({ "id": 2, "target": waypoint("Finish", 51.) }),
    ];
    let command = json!({ "type": "edit", "points": points, "rules": {} });
    assert_ok!(app.in_mode(
        0,
        "change_task",
        json!({ "taskId": TaskId::default(), "command": command })
    ));
    let select = json!({ "type": "select", "id": 1 });
    assert_ok!(app.in_mode(
        0,
        "change_task",
        json!({ "taskId": TaskId::default(), "command": select })
    ));
    let position =
        json!({ "type": "mapPosition", "latitudeDegrees": 50.7, "longitudeDegrees": 6.1 });
    assert_ok!(app.in_mode(0, "pin_target", json!({ "target": position })));

    assert_ok!(app.open(file_name, flight));
    let start = assert_some!(value(&app.next_state(1), "replay")["unixMilliseconds"].as_i64());
    assert_ok!(app.in_mode(1, "set_replay_speed", json!({ "speed": 50 })));
    app.next_topic("replay", |status| {
        let clock = json!({ "unixMilliseconds": status["unixMilliseconds"] });
        assert_ok!(app.in_mode(1, "confirm_replay_clock", clock));
        (status["unixMilliseconds"].as_i64() > Some(start + 60_000)).then_some(())
    });
    let clock = app.pause(1);
    let played = app.finished_state(1).await;
    assert_ne!(value(&played.0, "traffic")["value"], json!([]));
    assert_some!(value(&played.0, "instruments")["altitudeAgl"]["meters"].as_f64());

    app.seek(1, i64::MAX);
    let state = app.next_state(1);
    assert_eq!(value(&state, "replay")["playback"], "ended");
    app.seek(1, clock);
    app.next_state(1);
    let backward = app.finished_state(1).await;

    assert_ok!(app.open(file_name, flight));
    app.next_state(2);
    assert_ok!(app.in_mode(2, "set_replay_speed", json!({ "speed": 50 })));
    app.pause(2);
    app.seek(2, clock);
    app.next_state(2);
    let forward = app.finished_state(2).await;

    for (name, sought) in [("backward", backward), ("forward", forward)] {
        for (played, sought) in played.0.iter().zip(&sought.0) {
            assert_eq!(sought, played, "{name}");
        }
        assert_eq!(sought.1, played.1, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn page_gets_one_state_after_a_seek_and_then_the_waiting_commands() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    let before = app.pause(1);

    for target in [1_800_000, 600_000, 3_600_000] {
        app.seek(1, START + target);
    }
    let modes = app.app.state::<Arc<Modes>>();
    let driver = assert_some!(modes.driver(assert_ok!("1".parse())));
    let commands = tokio::join!(set_qnh(&driver, 1000.), set_qnh(&driver, 1010.));
    assert_eq!(commands, ((), ()));

    let mut targets = Vec::new();
    let state = app.next(|message| {
        if message["type"] == "state" {
            return Some(assert_some!(message["topics"].as_array()).clone());
        }
        assert_eq!(message["topic"], "replay", "{message}");
        let status = &message["value"];
        assert_eq!(status["unixMilliseconds"], before);
        targets.push(assert_some!(status["seek"]["target"].as_i64()) - START);
        None
    });
    assert_some_eq!(targets.last().copied(), 3_600_000);
    assert_eq!(
        value(&state, "replay")["unixMilliseconds"],
        START + 3_600_000
    );
    assert_eq!(value(&state, "replay")["seek"], Value::Null);
    assert_eq!(value(&state, "qnh"), 1013.);
    for qnh in [1000., 1010.] {
        let message = assert_ok!(app.messages.recv_timeout(PATIENCE));
        assert_eq!(
            (&message["topic"], &message["value"]),
            (&json!("qnh"), &json!(qnh))
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn backward_seek_applies_the_choices_of_the_pilot_from_the_start() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    app.pause(1);
    app.seek(1, START + 3_600_000);
    app.next_state(1);
    assert_ok!(app.in_mode(1, "set_qnh", json!({ "qnh": 1020. })));
    let compensation = json!({ "type": "trailLength", "length": 10 });
    assert_ok!(app.in_mode(1, "change_setting", json!({ "change": compensation })));

    app.seek(1, START);

    let state = app.next_state(1);
    assert_eq!(value(&state, "replay")["unixMilliseconds"], START);
    assert_eq!(value(&state, "qnh"), 1020.);
    assert_eq!(value(&state, "settings")["trailLength"], 10);
    assert_eq!(value(&state, "trail")["sample"]["unixMilliseconds"], START);
    let trail = app
        .app
        .state::<Arc<Modes>>()
        .overlay_trail(assert_ok!("1".parse()));
    assert_eq!(assert_some!(trail).len(), 1);
    assert_eq!(app.saved().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn removal_of_an_engine_run_lasts_until_the_replay_ends() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    app.pause(1);
    let removal = json!({ "start": START, "removed": true });
    assert_ok!(app.in_mode(1, "set_engine_run_removed", removal));
    let removed = |mode| value(&app.next_state(mode), "removedEngineRuns").clone();

    for time in [START + 3_600_000, START] {
        app.seek(1, time);
        assert_eq!(removed(1), json!([START]));
    }

    assert_ok!(app.in_mode(1, "stop_replay", json!({})));
    assert_eq!(removed(0), json!([]));
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    assert_eq!(removed(2), json!([]));
}

/// Returns a flight that goes 0.35° to the north from 50° in 350 seconds, with one fix every 10 seconds.
fn flight_to_the_north() -> String {
    let fixes = (0..=35).map(|index| {
        let (minutes, seconds) = (index / 6, index % 6 * 10);
        let latitude_minutes = f64::from(index) * 0.6;
        format!(
            "$GPRMC,12{minutes:02}{seconds:02}.00,A,50{latitude_minutes:05.2},N,00600.00,E,210.0,0.0,010126,,,A\r\n"
        )
    });
    fixes.collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn backward_seek_keeps_the_actions_of_the_pilot_before_the_new_time() {
    let app = TestApp::new(Terrain::default());
    let zone = json!({ "style": "symmetrical", "r1Meters": 500., "a1Degrees": 180., "r2Meters": 0., "a2Degrees": 0., "a12Degrees": 0., "line": false, "distanceToEdge": false });
    let point = |id: u32| {
        let latitude = 50. + 0.1 * f64::from(id);
        let place =
            json!({ "type": "mapPosition", "latitudeDegrees": latitude, "longitudeDegrees": 6. });
        json!({ "id": id, "target": place, "zone": zone })
    };
    let change = |mode, command| {
        let change = json!({ "taskId": TaskId::default(), "command": command });
        assert_ok!(app.in_mode(mode, "change_task", change));
    };
    let points = [0, 1, 2, 3].map(point);
    change(0, json!({ "type": "edit", "points": points, "rules": {} }));
    assert_ok!(app.open("Flight.nmea", flight_to_the_north()));
    app.next_state(1);
    app.pause(1);
    let seek = |second: i64| {
        app.seek(1, START + second * 1_000);
        task_state(&app.next_state(1))
    };
    let select = |id: u32| change(1, json!({ "type": "select", "id": id }));

    // The glider is at a point every 100 seconds.
    let not_started = (json!(0), vec![], json!("task"));
    let started = (json!(1), vec![0], json!("task"));
    assert_eq!(seek(60), not_started);
    change(1, json!({ "type": "acceptStart" }));
    // The glider left the start zone after 5 seconds. The time of the tap does not count.
    assert_eq!(seek(30), started);
    assert_eq!(seek(2), not_started);

    // The selection also accepts the start.
    assert_eq!(seek(60), not_started);
    select(2);
    let skipped = (json!(3), vec![0, 2], json!("task"));
    assert_eq!(seek(290), skipped);
    select(1);
    assert_eq!(seek(250), skipped);
    assert_eq!(seek(290), skipped);
    assert_eq!(seek(30), started);

    // The finish ends the task navigation, and a later selection starts it again.
    let all = vec![0, 1, 2, 3];
    assert_eq!(seek(310), (json!(null), all.clone(), json!(null)));
    select(1);
    assert_eq!(seek(350), (json!(1), all.clone(), json!("task")));
    assert_eq!(seek(330), (json!(1), all.clone(), json!("task")));
    assert_eq!(seek(300), (json!(null), all, json!(null)));
}

/// Returns the ID of the next point, the indexes of the reached points, and the type of the navigation
/// target.
fn task_state(topics: &[Value]) -> (Value, Vec<usize>, Value) {
    let task = value(topics, "task");
    let reached = assert_some!(task["progress"]["reached"].as_array());
    let is_reached = |index: &usize| !reached[*index].is_null();
    let reached = (0..reached.len()).filter(is_reached).collect();
    let navigation = value(topics, "navigation")["target"]["type"].clone();
    (task["target"].clone(), reached, navigation)
}

#[tokio::test(flavor = "multi_thread")]
async fn free_point_keeps_its_elevation_after_a_backward_seek_without_terrain() {
    let directory = assert_ok!(tempfile::tempdir());
    let name = "enroute/Europe/a.terrain";
    let path = directory.path().join(name);
    assert_ok!(std::fs::create_dir_all(path.parent().unwrap()));
    write_terrain(&path, &[(0, 0, 0, &elevation_webp(100))]);
    let app = TestApp::new(assert_ok!(Terrain::load(directory.path())));
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    app.pause(1);

    let free_place =
        json!({ "type": "mapPosition", "latitudeDegrees": 50.9, "longitudeDegrees": 6.2 });
    let points = [json!({ "id": 0, "target": free_place })];
    let command = json!({ "type": "edit", "points": points, "rules": {} });
    assert_ok!(app.in_mode(
        1,
        "change_task",
        json!({ "taskId": TaskId::default(), "command": command })
    ));
    let terrain = app.app.state::<Arc<Mutex<Terrain>>>().inner().clone();
    assert_ok!(terrain.lock().unwrap().set_enabled(name, false));

    app.seek(1, START + 1_000);
    app.next_state(1);
    app.seek(1, START);
    app.next_state(1);
    let topics = app.topics(1).await;
    assert_eq!(value(&topics, "task")["points"][0]["elevationMeters"], 100.);
}

#[tokio::test(flavor = "multi_thread")]
async fn terrain_change_during_a_backward_seek_applies_from_the_start() {
    let directory = assert_ok!(tempfile::tempdir());
    let name = "enroute/Europe/a.terrain";
    let path = directory.path().join(name);
    assert_ok!(std::fs::create_dir_all(path.parent().unwrap()));
    write_terrain(&path, &[(0, 0, 0, &elevation_webp(100))]);
    let app = TestApp::new(assert_ok!(Terrain::load(directory.path())));
    assert_ok!(app.open("Flight.nmea", recorded_flight()));
    let state = app.next_state(1);
    let start = assert_some!(value(&state, "replay")["unixMilliseconds"].as_i64());
    app.seek(1, i64::MAX);
    app.next_state(1);
    let modes = app.app.state::<Arc<Modes>>();
    let mode = assert_ok!("1".parse());
    // Without terrain, the AGL altitude of a sample is the altitude above MSL.
    let samples_with_terrain = || {
        let trail = assert_some!(modes.overlay_trail(mode));
        let samples = trail.iter();
        samples
            .filter(|sample| sample.altitude_agl_meters != sample.altitude_msl_meters)
            .count()
    };
    assert_gt!(samples_with_terrain(), 100);

    // The driver calls this sink in the middle of the seek.
    let terrain = app.app.state::<Arc<Mutex<Terrain>>>().inner().clone();
    let samples = Mutex::new(0);
    assert_some!(modes.driver(mode)).subscribe(Box::new(move |topic| {
        let Topic::Trail(Some(_)) = topic else {
            return true;
        };
        *samples.lock().unwrap() += 1;
        if *samples.lock().unwrap() == 50 {
            assert_ok!(terrain.lock().unwrap().set_enabled(name, false));
        }
        true
    }));
    app.seek(1, start + 100_000);

    app.next_state(1);
    assert_eq!(samples_with_terrain(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn replay_ends_during_a_seek() {
    let app = TestApp::new(Terrain::default());
    assert_ok!(app.open("Flight.nmea", FLIGHT));
    app.next_state(1);
    let modes = app.app.state::<Arc<Modes>>();
    let driver = assert_some!(modes.driver(assert_ok!("1".parse())));

    app.seek(1, START + 3_600_000);
    assert_ok!(app.in_mode(1, "stop_replay", json!({})));

    app.next_state(0);
    let stopped = async {
        while driver.is_running() {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    assert_ok!(tokio::time::timeout(PATIENCE, stopped).await);
}
