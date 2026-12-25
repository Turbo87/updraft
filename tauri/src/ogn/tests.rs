use super::*;
use crate::test_support::{invoke, modes, spawn_driver};
use crate::viewport::viewport;
use claims::{assert_err, assert_ok, assert_some};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use updraft_core::{AirspaceState, SettingsSnapshot, TrafficUpdate};

const BODY: &str = r#"[{"id":"DD1234","name":"AB","time":1797626737,"longitude":7.5,"latitude":50.5,"altitude":1702,"bearing":42,"vario":1.4}]"#;

/// Answers one request per response and returns the request lines.
pub async fn server(responses: Vec<String>) -> (String, JoinHandle<Vec<String>>) {
    let listener = assert_ok!(TcpListener::bind("127.0.0.1:0").await);
    let url = format!("http://{}/locations", assert_ok!(listener.local_addr()));
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for response in responses {
            let (mut stream, _) = assert_ok!(listener.accept().await);
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(assert_ok!(stream.read_u8().await));
            }
            let request = assert_ok!(String::from_utf8(request));
            requests.push(assert_some!(request.lines().next()).to_owned());
            assert_ok!(stream.write_all(response.as_bytes()).await);
        }
        requests
    });
    (url, task)
}

pub fn response(status: u16, headers: &str, body: &str) -> String {
    let length = body.len();
    format!(
        "HTTP/1.1 {status} Response\r\n{headers}Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    )
}

const DATE: &str = "Date: Fri, 18 Dec 2026 20:45:40 GMT\r\n";

struct Inputs {
    enabled: watch::Sender<bool>,
    network: watch::Sender<NetworkState>,
    viewport: watch::Sender<Option<BoundingBox>>,
    ownship: watch::Sender<Option<LatLon>>,
    foreground: watch::Sender<bool>,
}

async fn wait_for_status(
    status: &mut watch::Receiver<OgnStatus>,
    state: &RequestState,
) -> OgnStatus {
    let status = status.wait_for(|status| status.state == *state);
    let status = assert_ok!(timeout(Duration::from_secs(10), status).await);
    assert_ok!(status).clone()
}

/// Returns conditions that permit a request.
fn conditions() -> (Inputs, RequestConditions) {
    let bounds = assert_ok!(viewport([6., 50., 7., 51.]));
    let inputs = Inputs {
        enabled: watch::Sender::new(true),
        network: watch::Sender::new(NetworkState::Unknown),
        viewport: watch::Sender::new(Some(bounds)),
        ownship: watch::Sender::new(None),
        foreground: watch::Sender::new(true),
    };
    let conditions = RequestConditions {
        enabled: inputs.enabled.subscribe(),
        network: inputs.network.subscribe(),
        viewport: inputs.viewport.subscribe(),
        ownship: inputs.ownship.subscribe(),
        foreground: inputs.foreground.subscribe(),
        status: watch::Sender::default(),
    };
    (inputs, conditions)
}

/// Returns the time until the next request, or `None` without a request in one hour.
async fn wait_time(conditions: &mut RequestConditions, last: Option<Instant>) -> Option<Duration> {
    let start = Instant::now();
    let areas = timeout(Duration::from_secs(3600), conditions.wait(last)).await;
    let areas = areas.ok()?;
    assert_eq!(areas.len(), 1);
    Some(start.elapsed())
}

/// Checks that no request starts and that the status shows the reason.
async fn assert_paused(conditions: &mut RequestConditions, reason: PauseReason) {
    assert_eq!(wait_time(conditions, None).await, None);
    let paused = RequestState::Paused { reason };
    assert_eq!(conditions.status.borrow().state, paused);
}

#[tokio::test(start_paused = true)]
async fn requests_immediately_and_then_at_the_interval_of_the_app_state() {
    let (inputs, mut conditions) = conditions();
    assert_eq!(wait_time(&mut conditions, None).await, Some(Duration::ZERO));

    let now = Some(Instant::now());
    assert_eq!(
        wait_time(&mut conditions, now).await,
        Some(FOREGROUND_INTERVAL)
    );
    inputs.foreground.send_replace(false);
    let now = Some(Instant::now());
    assert_eq!(
        wait_time(&mut conditions, now).await,
        Some(BACKGROUND_INTERVAL)
    );

    // The return to the app does not wait for the rest of the background interval.
    let last = Instant::now();
    let waiting = tokio::spawn(async move { conditions.wait(Some(last)).await });
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(!waiting.is_finished());
    inputs.foreground.send_replace(true);
    assert_ok!(waiting.await);
    assert_eq!(last.elapsed(), Duration::from_secs(5));
}

#[tokio::test(start_paused = true)]
async fn pauses_without_network_setting_or_area_and_resumes_immediately() {
    async fn check(reason: PauseReason, stop: impl Fn(&Inputs), resume: impl Fn(&Inputs)) {
        let (inputs, mut conditions) = conditions();
        stop(&inputs);
        let last = Some(Instant::now());
        assert_paused(&mut conditions, reason).await;
        resume(&inputs);
        assert_eq!(wait_time(&mut conditions, last).await, Some(Duration::ZERO));
        assert_eq!(conditions.status.borrow().state, RequestState::Waiting);
    }
    fn set_network(state: NetworkState) -> impl Fn(&Inputs) {
        move |inputs| {
            inputs.network.send_replace(state);
        }
    }
    for state in [
        NetworkState::Unvalidated,
        NetworkState::Validated,
        NetworkState::Unknown,
    ] {
        let stop = set_network(NetworkState::Unavailable);
        check(PauseReason::NoNetwork, stop, set_network(state)).await;
    }
    check(
        PauseReason::Disabled,
        |inputs| {
            inputs.enabled.send_replace(false);
        },
        |inputs| {
            inputs.enabled.send_replace(true);
        },
    )
    .await;
    check(
        PauseReason::NoArea,
        |inputs| {
            inputs.viewport.send_replace(None);
        },
        |inputs| {
            inputs
                .viewport
                .send_replace(viewport([0., 0., 1., 1.]).ok());
        },
    )
    .await;
}

#[tokio::test(start_paused = true)]
async fn status_shows_the_first_of_several_pause_reasons() {
    let (inputs, mut conditions) = conditions();
    inputs.enabled.send_replace(false);
    inputs.network.send_replace(NetworkState::Unavailable);
    inputs.viewport.send_replace(None);

    assert_paused(&mut conditions, PauseReason::Disabled).await;
    inputs.enabled.send_replace(true);
    assert_paused(&mut conditions, PauseReason::NoNetwork).await;
    inputs.network.send_replace(NetworkState::Validated);
    assert_paused(&mut conditions, PauseReason::NoArea).await;
}

#[tokio::test(start_paused = true)]
async fn status_keeps_the_result_of_the_last_cycle_without_a_pause() {
    let (_inputs, mut conditions) = conditions();
    let status = conditions.status.clone();
    let working = OgnStatus {
        state: RequestState::Working,
        last_success: None,
    };
    status.send_replace(working.clone());

    assert_some!(wait_time(&mut conditions, Some(Instant::now())).await);

    assert_eq!(*status.borrow(), working);
}

#[tokio::test]
async fn rejects_responses_without_usable_traffic() {
    let client = assert_ok!(crate::http::client().build());
    let bounds = assert_ok!(viewport([6., 50., 7., 51.]));
    let area = request_areas(Some(bounds), None)[0];
    for response in [
        response(503, DATE, "[]"),
        response(200, "", "[]"),
        response(200, DATE, "invalid"),
    ] {
        let (url, server) = server(vec![response]).await;
        let service = OgnService {
            url,
            ..OgnService::default()
        };
        assert_err!(service.request(&client, area).await);
        assert_ok!(server.await);
    }
}

#[tokio::test]
#[tracing_test::traced_test]
async fn sends_traffic_to_the_core_after_a_failed_request() {
    let failure = response(503, DATE, "[]");
    let (url, server) = server(vec![failure, response(200, DATE, BODY)]).await;
    let service = Arc::new(OgnService {
        url,
        ..OgnService::default()
    });
    service
        .viewport
        .send_replace(viewport([6., 50., 7., 51.]).ok());
    let driver = spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    );
    let (sender, mut deltas) = tokio::sync::mpsc::unbounded_channel();
    driver.subscribe(Box::new(move |topic| {
        if let Topic::Traffic(TrafficUpdate::Delta(delta)) = topic {
            let _ = sender.send(delta.clone());
        }
        true
    }));
    let mut status = service.status.subscribe();
    let network = watch::Sender::new(NetworkState::Unknown);
    let conditions = service.conditions(&driver, network.subscribe());
    let worker = tokio::spawn(async move { service.run(driver, conditions).await });

    // The text has no URL, because the URL contains the requested area.
    let error = "HTTP status server error (503 Response)".into();
    let failing = OgnStatus {
        state: RequestState::Failing { error },
        last_success: None,
    };
    assert_eq!(wait_for_status(&mut status, &failing.state).await, failing);

    let delta = assert_ok!(timeout(Duration::from_secs(10), deltas.recv()).await);
    let working = wait_for_status(&mut status, &RequestState::Working).await;
    assert_eq!(assert_some!(working.last_success).reports, 1);
    worker.abort();

    let target = &assert_some!(delta).upserts[0];
    assert_eq!(target.id, "DD1234");
    assert_eq!(target.position_age_seconds, 3);
    let request = "GET /locations?format=json&bbox=1.0%7C45.0%7C12.0%7C56.0 HTTP/1.1";
    assert_eq!(assert_ok!(server.await), [request; 2]);
    assert!(logs_contain("Could not request OGN traffic"));
    assert!(logs_contain("OGN traffic is available again"));
}

/// Starts a worker that requests an area for the visible map and one for the ownship.
fn start_with_two_areas(url: String) -> (watch::Receiver<OgnStatus>, JoinHandle<Result<()>>) {
    let service = OgnService {
        url,
        ..OgnService::default()
    };
    let (inputs, mut conditions) = conditions();
    inputs.ownship.send_replace(Some(LatLon {
        latitude_degrees: 0.05,
        longitude_degrees: 0.05,
    }));
    conditions.status = service.status.clone();
    let driver = spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    );
    let status = service.status.subscribe();
    let worker = tokio::spawn(async move { service.run(driver, conditions).await });
    (status, worker)
}

#[tokio::test]
#[tracing_test::traced_test]
async fn success_for_one_of_two_areas_does_not_end_a_failure() {
    let responses = [200, 503, 200, 503].map(|status| response(status, DATE, "[]"));
    let (url, server) = server(responses.into()).await;
    let (mut status, worker) = start_with_two_areas(url);

    let error = "HTTP status server error (503 Response)".into();
    let failing = wait_for_status(&mut status, &RequestState::Failing { error }).await;
    assert_eq!(failing.last_success, None);
    let requests = assert_ok!(timeout(Duration::from_secs(10), server).await);
    worker.abort();

    let viewport = "GET /locations?format=json&bbox=1.0%7C45.0%7C12.0%7C56.0 HTTP/1.1";
    let ownship = "GET /locations?format=json&bbox=-0.3%7C-0.3%7C0.4%7C0.4 HTTP/1.1";
    assert_eq!(assert_ok!(requests), [viewport, ownship, viewport, ownship]);
    assert!(logs_contain("Could not request OGN traffic"));
    assert!(!logs_contain("OGN traffic is available again"));
}

#[tokio::test]
async fn status_adds_up_the_reports_of_both_areas() {
    let (url, _server) = server(vec![response(200, DATE, BODY); 2]).await;
    let (mut status, worker) = start_with_two_areas(url);

    let working = wait_for_status(&mut status, &RequestState::Working).await;
    worker.abort();

    assert_eq!(assert_some!(working.last_success).reports, 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_viewport_command_validates_the_bounds() {
    let service = Arc::new(OgnService::default());
    let driver = spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    );
    let app = assert_ok!(
        tauri::test::mock_builder()
            .manage(service.clone())
            .manage(modes(driver))
            .invoke_handler(tauri::generate_handler![set_traffic_viewport])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
    );
    let command = "set_traffic_viewport";
    assert_err!(invoke(&app, command, json!({ "bounds": [0, 10, 1, -10] })));
    assert!(service.viewport.borrow().is_none());
    assert_ok!(invoke(&app, command, json!({ "bounds": [0, 0, 1, 1] })));
    assert!(service.viewport.borrow().is_some());
}
