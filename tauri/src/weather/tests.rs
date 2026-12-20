use super::images::IMAGE_INTERVAL;
use super::*;
use crate::test_support::{invoke, modes, spawn_driver};
use crate::viewport::viewport;
use claims::{assert_err, assert_le, assert_ok, assert_some};
use serde_json::json;
use tempfile::TempDir;
use time::format_description::well_known::Rfc3339;
use time::macros::datetime;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use tokio::time::timeout;
use updraft_core::{AirspaceState, ChangeSetting, Fix, InternalGps, SettingsSnapshot};

const NEWEST: OffsetDateTime = datetime!(2026-12-19 12:10 UTC);

/// A position in the tile 67/43.
const OWNSHIP: LatLon = LatLon {
    latitude_degrees: 50.5,
    longitude_degrees: 9.5,
};

/// Answers the requests with the status, the media type, and the body that `answer` returns.
///
/// A request with the status 0 gets no answer.
async fn server(
    answer: impl Fn(&str) -> (u16, &'static str, &'static str) + Send + 'static,
) -> Eumetview {
    let listener = assert_ok!(TcpListener::bind("127.0.0.1:0").await);
    let url = format!("http://{}", assert_ok!(listener.local_addr()));
    tokio::spawn(async move {
        let mut unanswered = Vec::new();
        loop {
            let (mut stream, _) = assert_ok!(listener.accept().await);
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(assert_ok!(stream.read_u8().await));
            }
            let request = assert_ok!(String::from_utf8(request));
            let (status, media_type, body) = answer(assert_some!(request.lines().next()));
            if status == 0 {
                unanswered.push(stream);
                continue;
            }
            let length = body.len();
            let response = format!(
                "HTTP/1.1 {status} Response\r\nContent-Type: {media_type}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
            assert_ok!(stream.write_all(response.as_bytes()).await);
        }
    });
    assert_ok!(Eumetview::with_url(url))
}

const CAPABILITIES: (u16, &str, &str) = (
    200,
    "text/xml",
    r#"<Dimension name="time" default="2026-12-19T12:10:00Z" units="ISO8601">"#,
);

/// Answers all requests, and returns their request lines.
///
/// The newest image has the time `newest`. For the image of the time in `refused`, the server
/// answers with the status in `refused`.
async fn image_server(
    newest: OffsetDateTime,
    refused: Option<(OffsetDateTime, u16)>,
) -> (Eumetview, UnboundedReceiver<String>) {
    let (sender, requests) = unbounded_channel();
    let newest = assert_ok!(newest.format(&Rfc3339));
    let capabilities = format!(r#"<Dimension name="time" default="{newest}" units="ISO8601">"#);
    let capabilities: &str = capabilities.leak();
    let refused = refused.map(|(time, status)| (assert_ok!(time.format(&Rfc3339)), status));
    let eumetview = server(move |request| {
        let _ = sender.send(request.to_owned());
        if request.contains("GetCapabilities") {
            (200, "text/xml", capabilities)
        } else if let Some((time, status)) = &refused
            && request.contains(time)
        {
            (*status, "text/html", "")
        } else {
            (200, "image/jpeg", "tile")
        }
    });
    (eumetview.await, requests)
}

fn driver() -> DriverHandle {
    spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    )
}

/// Starts a service without an open view. It stores the images in `directory`.
fn start(
    eumetview: Eumetview,
    network: &watch::Sender<NetworkState>,
    directory: &TempDir,
) -> (Arc<LayerService>, Arc<Modes>) {
    let service = Arc::new(LayerService::with_server(eumetview));
    let driver = driver();
    let database = directory.path().join("satellite.sqlite");
    let mut loader = Loader::new(service.clone(), &driver, network.subscribe(), database);
    // `logs_contain()` finds only the logs of the test runtime.
    tokio::spawn(async move { loader.run().await });
    (service, modes(driver))
}

/// Opens the view with a map that one tile fills.
fn open(service: &LayerService, modes: &Modes) {
    service.view.send_replace(Some(OpenView {
        page: modes.page(),
        viewport: assert_ok!(viewport([9., 50., 9.5, 50.5])),
        selected: None,
    }));
}

fn select(service: &LayerService, time: OffsetDateTime) {
    let select = |view: &mut Option<OpenView>| assert_some!(view.as_mut()).selected = Some(time);
    service.view.send_modify(select);
}

/// Returns the past image of this time.
fn past_image(status: &LayerStatus, time: OffsetDateTime) -> Option<&PastImage> {
    let unix_milliseconds = time.unix_timestamp() * 1000;
    let mut images = status.past_images.iter();
    images.find(|past| past.image.unix_milliseconds == unix_milliseconds)
}

async fn send_position(driver: &DriverHandle) {
    let fix = Fix {
        position: updraft_geo::LatLon::from_degrees(
            OWNSHIP.latitude_degrees,
            OWNSHIP.longitude_degrees,
        ),
        altitude_ellipsoid: None,
        track: None,
        ground_speed: None,
        fix_time: None,
    };
    assert_ok!(driver.send(InternalGps::new(fix)).await);
}

/// Waits until the image of this time has all tiles around the ownship.
async fn wait_until_complete(service: &LayerService, time: OffsetDateTime) {
    let complete = async {
        while !service.images().times().contains(&(time, true)) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    assert_ok!(timeout(Duration::from_secs(10), complete).await);
}

async fn wait_for(
    service: &LayerService,
    condition: impl FnMut(&LayerStatus) -> bool,
) -> LayerStatus {
    let mut status = service.status.subscribe();
    let status = timeout(Duration::from_secs(10), status.wait_for(condition)).await;
    assert_ok!(assert_ok!(status)).clone()
}

fn image(time: OffsetDateTime) -> Option<ShownImage> {
    Some(ShownImage {
        unix_milliseconds: time.unix_timestamp() * 1000,
        tiles: vec![ShownTile {
            x: 67,
            y: 43,
            bounds: Tile { x: 67, y: 43 }.bounds(),
        }],
    })
}

#[tokio::test]
async fn loads_the_newest_image_for_the_visible_map() {
    let (eumetview, mut requests) = image_server(NEWEST, None).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);
    // Without a position and without a view, no tiles are necessary.
    assert_err!(timeout(Duration::from_millis(200), requests.recv()).await);

    open(&service, &modes);
    let status = wait_for(&service, |status| status.image.is_some()).await;

    let expected = LayerStatus {
        image: image(NEWEST),
        ..LayerStatus::default()
    };
    assert_eq!(status, expected);
    let request = assert_some!(requests.recv().await);
    insta::assert_snapshot!(request, @"GET /mtg_fd/vis06_hrfi/ows?service=WMS&version=1.3.0&request=GetCapabilities HTTP/1.1");
    let request = assert_some!(requests.recv().await);
    insta::assert_snapshot!(request, @"GET /wms?service=WMS&version=1.3.0&request=GetMap&layers=mtg_fd:vis06_hrfi&styles=&crs=EPSG:3857&bbox=939258.2035682462,6261721.357121638,1252344.2714243282,6574807.42497772&width=512&height=512&format=image/jpeg&time=2026-12-19T12:10:00Z HTTP/1.1");

    // The page that opened the view is gone.
    modes.subscribe(Channel::new(|_| Ok(())));
    assert_eq!(service.viewport(), None);
}

#[tokio::test]
async fn loads_the_tiles_around_the_ownship_while_the_view_is_closed() {
    let (eumetview, mut requests) = image_server(NEWEST, None).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);

    send_position(modes.normal()).await;
    wait_until_complete(&service, NEWEST).await;

    let mut tiles = service.images().tiles(NEWEST).collect::<Vec<_>>();
    let mut expected = tiles_around(OWNSHIP);
    tiles.sort_unstable();
    expected.sort_unstable();
    assert_eq!(tiles, expected);
    assert_eq!(requests.len(), 1 + expected.len());
    while requests.try_recv().is_ok() {}
    assert_err!(timeout(Duration::from_millis(200), requests.recv()).await);
}

#[tokio::test]
async fn loads_nothing_in_the_background_when_the_setting_is_off() {
    let (eumetview, mut requests) = image_server(NEWEST, None).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);
    let driver = modes.normal();
    let background_loading = |enabled| ChangeSetting::WeatherBackgroundLoading { enabled };
    assert_ok!(driver.send(background_loading(false)).await);
    send_position(driver).await;
    assert_err!(timeout(Duration::from_millis(200), requests.recv()).await);

    assert_ok!(driver.send(background_loading(true)).await);
    wait_until_complete(&service, NEWEST).await;
}

/// Returns the time of an image that is between 20 and 30 minutes old.
fn recent_time() -> OffsetDateTime {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    assert_ok!(OffsetDateTime::from_unix_timestamp(now - now % 600 - 1200))
}

#[tokio::test]
async fn loads_the_images_of_the_past_2_hours_after_the_newest_one() {
    let newest = recent_time();
    let refused = newest - IMAGE_INTERVAL;
    let (eumetview, mut requests) = image_server(newest, Some((refused, 502))).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);

    send_position(modes.normal()).await;
    wait_until_complete(&service, newest - IMAGE_INTERVAL * 12).await;

    let times = service.images().times();
    let expected = [12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 0];
    assert_eq!(
        times,
        expected.map(|index| (newest - IMAGE_INTERVAL * index, true))
    );
    let status = service.status.borrow().clone();
    assert_eq!(
        status.image.map(|image| image.unix_milliseconds),
        Some(newest.unix_timestamp() * 1000)
    );
    assert_eq!(status.problem, None);
    let refused = assert_ok!(refused.format(&Rfc3339));
    let mut refused_requests = 0;
    while let Ok(request) = requests.try_recv() {
        refused_requests += usize::from(request.contains(&refused));
    }
    assert_le!(refused_requests, MAX_PARALLEL_REQUESTS);
}

#[tokio::test]
async fn a_past_image_without_an_answer_does_not_stop_the_other_images() {
    let newest = recent_time();
    let silent = (newest - IMAGE_INTERVAL, 0);
    let (mut eumetview, _requests) = image_server(newest, Some(silent)).await;
    eumetview.timeout = Duration::from_secs(1);
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);

    send_position(modes.normal()).await;
    wait_until_complete(&service, newest - IMAGE_INTERVAL * 2).await;

    assert_eq!(service.status.borrow().problem, None);
}

#[tokio::test]
async fn loads_no_past_images_when_background_loading_is_off() {
    let newest = recent_time();
    let (eumetview, _requests) = image_server(newest, None).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);
    let driver = modes.normal();
    let background_loading = ChangeSetting::WeatherBackgroundLoading { enabled: false };
    assert_ok!(driver.send(background_loading).await);
    send_position(driver).await;

    open(&service, &modes);
    wait_until_complete(&service, newest).await;

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(service.images().times(), [(newest, true)]);

    // The pilot waits for a selected image, so it loads without the setting.
    let selected = newest - IMAGE_INTERVAL * 4;
    select(&service, selected);
    let status = wait_for(&service, |status| {
        past_image(status, selected).is_some_and(|past| !past.image.tiles.is_empty())
    });
    let status = status.await;
    let expected = PastImage {
        image: assert_some!(image(selected)),
        gaps: None,
    };
    assert_eq!(past_image(&status, selected), Some(&expected));
    assert_eq!(status.past_images.len(), 12);
    assert_eq!(
        status.image.map(|image| image.unix_milliseconds),
        Some(newest.unix_timestamp() * 1000)
    );
    assert_eq!(
        service.images().times(),
        [(selected, false), (newest, true)]
    );
}

#[tokio::test]
async fn loads_the_selected_image_before_the_newest_one() {
    let newest = recent_time();
    let service = Arc::new(assert_ok!(LayerService::new()));
    let modes = modes(driver());
    let network = watch::Sender::new(NetworkState::Unknown);
    let mut loader = Loader::new(
        service.clone(),
        modes.normal(),
        network.subscribe(),
        PathBuf::new(),
    );
    loader.newest = Some(newest);
    let [visible, shown_only] = [43, 44].map(|y| Tile { x: 67, y });
    let image = TileImage {
        media_type: "image/jpeg".into(),
        bytes: b"tile".to_vec(),
    };
    let shown = ImageTile {
        time: newest,
        tile: shown_only,
    };
    service.images().insert(shown, image);
    let wanted = WantedTiles {
        ownship: vec![],
        visible: vec![visible],
    };
    service.images().update(Some(newest), &wanted, newest);
    open(&service, &modes);
    let selected = newest - IMAGE_INTERVAL * 3;
    select(&service, selected);

    let missing = loader.missing_tiles(&wanted);

    let times: Vec<_> = missing.iter().map(|tile| tile.time).collect();
    assert_eq!(times, [selected, newest]);
}

#[tokio::test]
async fn reports_the_gaps_of_the_selected_image() {
    let newest = recent_time();
    let selected = newest - IMAGE_INTERVAL;
    let (eumetview, _requests) = image_server(newest, Some((selected, 502))).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);
    open(&service, &modes);
    let status = wait_for(&service, |status| status.image.is_some()).await;
    assert_eq!(assert_some!(past_image(&status, selected)).gaps, None);

    select(&service, selected);
    let gaps = |status: &LayerStatus| past_image(status, selected).and_then(|past| past.gaps);
    let status = wait_for(&service, |status| gaps(status) == Some(Gaps::Unavailable)).await;
    assert_eq!(status.problem, None);

    // Without a network, the tiles of the next image stay missing.
    network.send_replace(NetworkState::Unavailable);
    select(&service, newest - IMAGE_INTERVAL * 2);
    let next = |status: &LayerStatus| {
        past_image(status, newest - IMAGE_INTERVAL * 2).and_then(|past| past.gaps)
    };
    let status = wait_for(&service, |status| next(status) == Some(Gaps::Loading)).await;
    assert_eq!(gaps(&status), None);
}

#[tokio::test]
async fn an_old_selection_moves_to_the_oldest_past_image() {
    let service = assert_ok!(LayerService::new());
    let tile = Tile { x: 67, y: 43 };
    let image = TileImage {
        media_type: "image/jpeg".into(),
        bytes: b"tile".to_vec(),
    };
    let time = NEWEST;
    service.images().insert(ImageTile { time, tile }, image);
    let wanted = WantedTiles::default();
    service.images().update(Some(NEWEST), &wanted, NEWEST);
    open(&service, &modes(driver()));
    assert_eq!(service.selected(NEWEST), None);

    let oldest = NEWEST - IMAGE_INTERVAL * 12;
    for (time, expected) in [
        (NEWEST, None),
        (NEWEST - IMAGE_INTERVAL, Some(NEWEST - IMAGE_INTERVAL)),
        (oldest, Some(oldest)),
        (oldest - IMAGE_INTERVAL, Some(oldest)),
    ] {
        select(&service, time);
        assert_eq!(service.selected(NEWEST), expected, "{time}");
    }
    // All past images are older than 3 hours.
    assert_eq!(service.selected(NEWEST + time::Duration::hours(3)), None);
}

#[tokio::test]
#[tracing_test::traced_test]
async fn shows_the_previous_image_when_the_server_does_not_deliver_the_newest_one() {
    let eumetview = server(|request| {
        if request.contains("GetCapabilities") {
            CAPABILITIES
        } else if request.contains("time=2026-12-19T12:10:00Z") {
            (502, "text/html", "")
        } else {
            (200, "image/jpeg", "tile")
        }
    })
    .await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);
    open(&service, &modes);

    let status = wait_for(&service, |status| status.image.is_some()).await;
    assert_eq!(status.image, image(NEWEST - IMAGE_INTERVAL));
    assert!(logs_contain("Could not load weather image"));
}

#[tokio::test]
#[tracing_test::traced_test]
async fn reports_an_answer_that_is_not_an_image() {
    let eumetview = server(|request| match request.contains("GetCapabilities") {
        true => CAPABILITIES,
        false => (200, "text/xml", "<ServiceException/>"),
    })
    .await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(eumetview, &network, &directory);
    open(&service, &modes);

    let status = wait_for(&service, |status| status.problem.is_some()).await;
    assert_eq!(status.problem, Some(LayerProblem::Unavailable));
    assert_eq!(status.image, None);
    assert!(logs_contain("instead of an image"));
}

#[tokio::test]
async fn loads_immediately_when_the_network_returns() {
    let eumetview = server(|request| match request.contains("GetCapabilities") {
        true => CAPABILITIES,
        false => (200, "image/jpeg", "tile"),
    })
    .await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unavailable);
    let (service, modes) = start(eumetview, &network, &directory);
    open(&service, &modes);
    let status = wait_for(&service, |status| status.problem.is_some()).await;
    assert_eq!(status.problem, Some(LayerProblem::Offline));

    network.send_replace(NetworkState::Validated);
    let status = wait_for(&service, |status| status.image.is_some()).await;
    assert_eq!(status.problem, None);
}

#[tokio::test]
async fn shows_the_stored_image_without_a_network_after_a_restart() {
    let eumetview = server(|request| match request.contains("GetCapabilities") {
        true => CAPABILITIES,
        false => (200, "image/jpeg", "tile"),
    })
    .await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Validated);
    let (service, modes) = start(eumetview.clone(), &network, &directory);
    open(&service, &modes);
    wait_for(&service, |status| status.image.is_some()).await;
    let path = directory.path().join("satellite.sqlite");
    let written = async {
        while storage::load(&path).0.newest().is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    assert_ok!(timeout(Duration::from_secs(10), written).await);

    let network = watch::Sender::new(NetworkState::Unavailable);
    let (service, modes) = start(eumetview, &network, &directory);
    open(&service, &modes);

    let status = wait_for(&service, |status| status.image.is_some()).await;
    let expected = LayerStatus {
        image: image(NEWEST),
        problem: Some(LayerProblem::Offline),
        ..LayerStatus::default()
    };
    assert_eq!(status, expected);
    let tile = Tile { x: 67, y: 43 };
    let time = NEWEST;
    let image = assert_some!(service.images().get(ImageTile { time, tile }).cloned());
    assert_eq!(image.bytes, b"tile");
}

#[tokio::test]
#[tracing_test::traced_test]
async fn an_unreachable_server_is_offline() {
    // Nothing listens on the port after the drop.
    let listener = assert_ok!(TcpListener::bind("127.0.0.1:0").await);
    let url = format!("http://{}", assert_ok!(listener.local_addr()));
    drop(listener);
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(assert_ok!(Eumetview::with_url(url)), &network, &directory);
    open(&service, &modes);

    let status = wait_for(&service, |status| status.problem.is_some()).await;
    assert_eq!(status.problem, Some(LayerProblem::Offline));
    assert!(logs_contain("Could not load weather image"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_viewport_command_opens_and_closes_the_view() {
    let service = Arc::new(assert_ok!(LayerService::new()));
    let app = assert_ok!(
        tauri::test::mock_builder()
            .manage(WeatherLayers::new(service.clone()))
            .manage(modes(driver()))
            .invoke_handler(tauri::generate_handler![
                select_weather_image,
                set_weather_viewport
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
    );
    let command = "set_weather_viewport";
    assert_err!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "bounds": [0, 10, 1, -10] })
    ));
    assert_eq!(service.viewport(), None);
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "bounds": [0, 0, 1, 1] })
    ));
    assert_some!(service.viewport());

    let selected = || {
        service
            .view
            .borrow()
            .as_ref()
            .and_then(|view| view.selected)
    };
    let select = |time: serde_json::Value| {
        invoke(
            &app,
            "select_weather_image",
            json!({ "layer": "satellite", "unixMilliseconds": time }),
        )
    };
    assert_ok!(select(json!(NEWEST.unix_timestamp() * 1000)));
    assert_err!(select(json!(i64::MAX)));
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "bounds": [0, 0, 2, 2] })
    ));
    assert_eq!(selected(), Some(NEWEST));
    assert_ok!(select(json!(null)));
    assert_eq!(selected(), None);

    assert_ok!(select(json!(NEWEST.unix_timestamp() * 1000)));
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "bounds": null })
    ));
    assert_eq!(service.viewport(), None);
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "bounds": [0, 0, 1, 1] })
    ));
    assert_eq!(selected(), None);
}

#[test]
fn serves_loaded_tiles() {
    let service = Arc::new(assert_ok!(LayerService::new()));
    let tile = Tile { x: 67, y: 43 };
    let image = TileImage {
        media_type: "image/jpeg".into(),
        bytes: b"tile".to_vec(),
    };
    let time = NEWEST;
    service.images().insert(ImageTile { time, tile }, image);
    let app = tauri::test::mock_app();
    app.manage(WeatherLayers::new(service));

    let get = |path: &str| weather_resource_response(app.handle(), Layer::Satellite, path);
    let milliseconds = NEWEST.unix_timestamp() * 1000;
    let response = get(&format!("{milliseconds}/67/43"));
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(response.body(), b"tile");
    assert_eq!(
        get(&format!("{milliseconds}/67/44")).status(),
        StatusCode::NOT_FOUND
    );
    for path in ["", "now/67/43", "0/67", "0/67/43/1", "0/-1/43"] {
        assert_eq!(get(path).status(), StatusCode::BAD_REQUEST, "{path}");
    }
}
