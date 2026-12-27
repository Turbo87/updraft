use super::*;
use crate::ogn::tests::{response, server};
use crate::test_support::{invoke, modes, spawn_driver};
use claims::{
    assert_err, assert_err_eq, assert_ge, assert_none, assert_ok, assert_ok_eq, assert_some,
    assert_some_eq,
};
use rusqlite::Connection;
use serde_json::{Value, json};
use std::path::Path;
use tauri::Manager as _;
use tokio::task::JoinHandle;
use updraft_core::{AirspaceState, SettingsSnapshot};

/// A recorded response with invented identities.
///
/// The server leaves out the `user` or its `image` when it has none. A glider that has landed, such as
/// `3E0001`, has the same fields as a glider in the air.
const RANKING: &str = r#"[
    {"id":"DD1234","distance":386.412,"speed":92.16,"takeoff":1798189320,"aircraft":{"name":"LS 8 neo","registration":"D-1234","competition_id":"AB"},"user":{"id":1234,"name":" Jane Doe ","image":"u/profile/Example.jpg"},"takeoff_airport":{"id":5678,"name":"Example Airfield"}},
    {"id":"DD0001","distance":0.0,"speed":0.0,"takeoff":null,"aircraft":{"name":"Discus 2b","registration":"D-0001","competition_id":"D1"},"user":{"id":1,"name":"John Doe"},"takeoff_airport":{"id":5678,"name":"Example Airfield"}},
    {"id":"3E0001","distance":1012.03,"speed":108.0,"takeoff":1798186000,"aircraft":{"name":"Arcus M","registration":"D-KXYZ","competition_id":"XY"},"takeoff_airport":{"id":5678,"name":"Example Airfield"}},
    {"id":"DD0002","distance":0.0,"speed":0.0,"takeoff":1798200000,"aircraft":{"name":"ASK 21","registration":"D-0002","competition_id":"2"}}
]"#;

/// Starts an app that loads the gliders and the pictures from this server. It stores no flight tracks
/// after its end.
fn app(url: &str, network: NetworkState) -> tauri::App<tauri::test::MockRuntime> {
    let directory = assert_ok!(tempfile::tempdir());
    let app = app_with_tracks(url, network, directory.path());
    app.manage(directory);
    app
}

/// Starts an app that stores the flight tracks in this directory.
fn app_with_tracks(
    url: &str,
    network: NetworkState,
    directory: &Path,
) -> tauri::App<tauri::test::MockRuntime> {
    let driver = spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    );
    let network = watch::Sender::new(network).subscribe();
    let tracks = directory.join("flight-tracks.sqlite");
    let client = WeglideClient {
        ranking_url: url.into(),
        pictures_url: url.into(),
        records_url: url.into(),
        ..assert_ok!(WeglideClient::new(network, tracks))
    };
    let app = tauri::test::mock_builder()
        .manage(modes(driver))
        .manage(client)
        .invoke_handler(tauri::generate_handler![
            load_weglide_flight_track,
            load_weglide_glider,
            load_weglide_picture,
            stored_weglide_flight_track
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()));
    assert_ok!(app)
}

/// Returns an app and the requests that its server receives.
async fn app_with_server(
    responses: Vec<String>,
) -> (
    tauri::App<tauri::test::MockRuntime>,
    JoinHandle<Vec<String>>,
) {
    let (url, requests) = server(responses).await;
    (app(&url, NetworkState::Unknown), requests)
}

fn load_glider(app: &tauri::App<tauri::test::MockRuntime>, radio_id: &str) -> Result<Value, Value> {
    let body = json!({ "radioId": radio_id, "latitudeDegrees": 50.05, "longitudeDegrees": 7.05 });
    invoke(app, "load_weglide_glider", body)
}

/// Returns the log lines of the commands. Other tests in this module can also add lines.
fn command_logs() -> String {
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    let logs = assert_ok!(String::from_utf8(logs));
    let lines = logs.lines().filter(|line| line.contains("ogn::flight"));
    lines.collect::<Vec<_>>().join("\n")
}

#[tokio::test(flavor = "multi_thread")]
async fn returns_the_flight_and_the_pilot_of_one_glider() {
    let responses = vec![response(200, "", RANKING); 5];
    let (app, requests) = app_with_server(responses).await;

    let load = |radio_id| assert_ok!(load_glider(&app, radio_id));
    insta::assert_json_snapshot!(json!({
        "in the air": load("DD1234"),
        "before the takeoff": load("DD0001"),
        "after the landing, without a pilot": load("3E0001"),
        "without an airfield": load("DD0002"),
        "not in the response": load("DD9999"),
    }));

    let request = "GET /locations?bbox=6.6%7C49.7%7C7.5%7C50.4 HTTP/1.1";
    assert_eq!(assert_ok!(requests.await), [request; 5]);
}

#[tokio::test(flavor = "multi_thread")]
async fn failure_does_not_log_the_area_or_personal_data() {
    let too_long = format!("[{}]", " ".repeat(MAX_RANKING_BYTES));
    let wrong_type = r#"[{"id":"DD1234","distance":"Jane Doe"}]"#;
    let responses = [
        response(503, "", "[]"),
        response(200, "", wrong_type),
        response(200, "", &RANKING[..200]),
        response(200, "", &too_long),
    ];
    for response in responses {
        let (app, _requests) = app_with_server(vec![response]).await;
        let error = json!("Could not load the glider from WeGlide");
        assert_err_eq!(load_glider(&app, "DD1234"), error);
    }

    let logs = command_logs();
    let causes = [
        "HTTP status server error (503 Response)",
        "WeGlide ranking has no readable entry",
        "Invalid WeGlide ranking at line 2 column 198",
        "WeGlide ranking exceeds size limit",
    ];
    for cause in causes {
        let line = format!("Could not load a glider from WeGlide error=\"{cause}\"");
        assert!(logs.contains(&line), "{line}\n{logs}");
    }
    assert!(!logs.contains("bbox"));
    assert!(!logs.contains("Jane Doe"));
}

#[tokio::test(flavor = "multi_thread")]
async fn sends_no_request_without_a_network() {
    let (url, _requests) = server(vec![response(200, "", RANKING)]).await;
    let app = app(&url, NetworkState::Unavailable);

    // With a request, the glider of the response would be here.
    assert_ok_eq!(load_glider(&app, "DD1234"), Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn rejects_an_invalid_position() {
    let (app, _requests) = app_with_server(vec![response(200, "", RANKING)]).await;

    let body = json!({ "radioId": "DD1234", "latitudeDegrees": 91, "longitudeDegrees": 0 });
    let error = json!("Invalid position");
    assert_err_eq!(invoke(&app, "load_weglide_glider", body), error);
}

#[tokio::test(flavor = "multi_thread")]
async fn returns_the_picture_as_a_data_url() {
    let too_long = "x".repeat(MAX_PICTURE_BYTES + 1);
    let responses = vec![
        response(200, "", "JPEG"),
        response(404, "", ""),
        response(200, "", &too_long),
    ];
    let (app, requests) = app_with_server(responses).await;
    let load = || {
        let body = json!({ "path": "u/profile/Example.jpg" });
        invoke(&app, "load_weglide_picture", body)
    };

    assert_ok_eq!(load(), json!("data:image/jpeg;base64,SlBFRw=="));
    assert_err!(load());
    assert_err!(load());

    let request = "GET /locations/u/profile/Example.jpg HTTP/1.1";
    assert_eq!(assert_ok!(requests.await), [request; 3]);
    let logs = command_logs();
    assert!(logs.contains("Could not load a profile picture from WeGlide"));
    assert!(!logs.contains("Example.jpg"));
}

/// A recorded response with an invented identity and a moved position. WeGlide sends `enl` only for
/// some gliders. The last positions follow after a gap.
const RECORD: &str = r#"{"DD1234":[
    {"time":1798231400,"longitude":7.05,"latitude":50.05,"altitude":902,"ground":310,"enl":12},
    {"time":1798231401,"longitude":7.0503,"latitude":50.05,"altitude":901,"ground":310,"enl":12},
    {"time":1798231402,"longitude":7.0506,"latitude":50.05,"altitude":900,"ground":311},
    {"time":1798231500,"longitude":7.08,"latitude":50.06,"altitude":820,"ground":305},
    {"time":1798231501,"longitude":7.0803,"latitude":50.06,"altitude":821,"ground":305}
]}"#;

const DATE: &str = "Date: Fri, 25 Dec 2026 20:45:40 GMT\r\n";
const DATE_UNIX_MILLISECONDS: i64 = 1_798_231_540_000;

fn load_track(app: &tauri::App<tauri::test::MockRuntime>, radio_id: &str) -> Result<Value, Value> {
    invoke(
        app,
        "load_weglide_flight_track",
        json!({ "radioId": radio_id }),
    )
}

fn stored_track(app: &tauri::App<tauri::test::MockRuntime>, radio_id: &str) -> Value {
    let body = json!({ "radioId": radio_id });
    assert_ok!(invoke(app, "stored_weglide_flight_track", body))
}

#[tokio::test(flavor = "multi_thread")]
async fn returns_the_flight_track() {
    let (app, requests) = app_with_server(vec![response(200, DATE, RECORD)]).await;

    let track = assert_ok!(load_track(&app, "DD1234"));
    insta::assert_json_snapshot!(track["parts"]);
    // The time between the response and the result is not constant.
    let server_time = assert_some!(track["serverUnixMilliseconds"].as_i64());
    assert_ge!(server_time, DATE_UNIX_MILLISECONDS);

    let request = "GET /locations/DD1234 HTTP/1.1";
    assert_eq!(assert_ok!(requests.await), [request]);
}

#[tokio::test(flavor = "multi_thread")]
async fn returns_the_stored_flight_track_with_its_age_after_a_restart() {
    let (url, requests) = server(vec![response(200, DATE, RECORD)]).await;
    let directory = assert_ok!(tempfile::tempdir());
    let start = || app_with_tracks(&url, NetworkState::Unknown, directory.path());
    let app = start();
    assert_eq!(stored_track(&app, "DD1234"), Value::Null);
    let track = assert_ok!(load_track(&app, "DD1234"));
    drop(app);

    let hour_older = "UPDATE tracks SET loaded_unix_ms = loaded_unix_ms - 3600000";
    let database = Connection::open(directory.path().join("flight-tracks.sqlite"));
    assert_ok_eq!(assert_ok!(database).execute(hour_older, []), 1);

    let app = start();
    let stored = stored_track(&app, "DD1234");
    assert_eq!(stored["track"]["parts"], track["parts"]);
    // The time of the test is not constant.
    let age = assert_some!(stored["ageMilliseconds"].as_i64());
    assert_ge!(age, 3_600_000);
    let server_time = stored["track"]["serverUnixMilliseconds"].as_i64();
    assert_some_eq!(server_time, DATE_UNIX_MILLISECONDS + age);

    assert_eq!(stored_track(&app, "DD5678"), Value::Null);
    assert_eq!(assert_ok!(requests.await).len(), 1);
}

#[test]
fn a_flight_track_from_the_future_has_the_time_of_its_response() {
    let track = LoadedTrack {
        server_unix_milliseconds: DATE_UNIX_MILLISECONDS,
        loaded: UtcInstant::from_unix_milliseconds(3000),
        parts: vec![],
    };
    let stored = track.at(UtcInstant::from_unix_milliseconds(1000));
    assert_eq!(stored.age_milliseconds, -2000);
    let server_time = stored.track.server_unix_milliseconds;
    assert_eq!(server_time, DATE_UNIX_MILLISECONDS);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_an_answer_without_positions_deletes_the_stored_flight_track() {
    let responses = vec![
        response(200, DATE, RECORD),
        response(503, DATE, ""),
        response(200, DATE, r#"{"DD0001":[]}"#),
        response(200, DATE, r#"{"DD1234":[]}"#),
    ];
    let (app, _requests) = app_with_server(responses).await;
    assert_ok!(load_track(&app, "DD1234"));

    assert_err!(load_track(&app, "DD1234"));
    assert_ok_eq!(load_track(&app, "DD0001"), Value::Null);
    assert_ne!(stored_track(&app, "DD1234"), Value::Null);

    assert_ok_eq!(load_track(&app, "DD1234"), Value::Null);
    assert_eq!(stored_track(&app, "DD1234"), Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn track_failure_does_not_log_the_glider() {
    let too_long = format!("{{{}}}", " ".repeat(MAX_RECORD_BYTES));
    let responses = [
        response(200, "", RECORD),
        response(503, DATE, RECORD),
        response(200, DATE, r#"{"DD1234":[{"time":"Jane Doe"}]}"#),
        response(200, DATE, r#"{"DD1234":"Jane Doe"}"#),
        response(200, DATE, &too_long),
    ];
    for response in responses {
        let (app, _requests) = app_with_server(vec![response]).await;
        let error = json!("Could not load the flight track from WeGlide");
        assert_err_eq!(load_track(&app, "DD1234"), error);
    }

    let logs = command_logs();
    let causes = [
        "WeGlide record has no `Date` header",
        "HTTP status server error (503 Response)",
        "WeGlide record has no readable entry",
        "Invalid WeGlide record at line 1 column 20",
        "WeGlide record exceeds size limit",
    ];
    for cause in causes {
        let line = format!("Could not load a flight track from WeGlide error=\"{cause}\"");
        assert!(logs.contains(&line), "{line}\n{logs}");
    }
    assert!(!logs.contains("DD1234"));
    assert!(!logs.contains("Jane Doe"));
}

#[tokio::test(flavor = "multi_thread")]
async fn requests_no_flight_track_without_a_network() {
    let (url, _requests) = server(vec![response(200, DATE, RECORD)]).await;
    let app = app(&url, NetworkState::Unavailable);
    assert_err_eq!(load_track(&app, "DD1234"), json!("No network"));
}

#[test]
fn skips_an_unreadable_glider() {
    let ranking = RANKING.replace("386.412", "null");
    let find = |radio_id: &str| {
        let radio_id = assert_ok!(radio_id.parse());
        assert_ok!(find_glider(ranking.as_bytes(), radio_id))
    };
    assert_none!(find("DD1234"));
    assert_some!(find("DD0001"));
}

#[test]
fn malformed_rankings_do_not_panic() {
    let radio_id = assert_ok!("DD1234".parse());
    for end in 0..RANKING.len() {
        assert_err!(find_glider(&RANKING.as_bytes()[..end], radio_id));
    }
    for ranking in ["{}", "[{}]", "[1]", "\u{0}"] {
        assert_err!(find_glider(ranking.as_bytes(), radio_id));
    }
    let extreme = RANKING.replace("1798189320", "9223372036854775807");
    assert_ok!(find_glider(extreme.as_bytes(), radio_id));
}
