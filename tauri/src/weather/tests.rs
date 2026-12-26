use super::images::IMAGE_INTERVAL;
use super::tiles::tiles_around;
use super::*;
use crate::test_support::{invoke, modes, spawn_driver};
use crate::viewport::viewport;
use claims::{assert_err, assert_le, assert_ok, assert_ok_eq, assert_some, assert_some_eq};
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

/// The satellite tile that contains [`OWNSHIP`].
const NEAR: Tile = Tile {
    zoom: 7,
    x: 67,
    y: 43,
};
/// The position of the ownship.
const OWNSHIP: LatLon = LatLon {
    latitude_degrees: 50.5,
    longitude_degrees: 9.5,
};

/// Answers the requests with the status, the media type, and the body that `answer` returns for the
/// request line.
///
/// A request with the status 0 gets no answer.
async fn server(
    answer: impl Fn(&str) -> (u16, &'static str, &'static str) + Send + 'static,
) -> Eumetview {
    let url = listen(move |request| {
        let (status, media_type, body) = answer(assert_some!(request.lines().next()));
        (status, media_type, body.as_bytes())
    });
    assert_ok!(Eumetview::with_url(url.await))
}

/// Answers the requests as [`server()`], but with the complete request, and returns the URL.
async fn listen(
    answer: impl Fn(&str) -> (u16, &'static str, &'static [u8]) + Send + 'static,
) -> String {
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
            let (status, media_type, body) = answer(&assert_ok!(String::from_utf8(request)));
            if status == 0 {
                unanswered.push(stream);
                continue;
            }
            let length = body.len();
            let head = format!(
                "HTTP/1.1 {status} Response\r\nContent-Type: {media_type}\r\nETag: \"1\"\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            assert_ok!(stream.write_all(&[head.as_bytes(), body].concat()).await);
        }
    });
    url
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

impl From<Eumetview> for Source {
    fn from(eumetview: Eumetview) -> Self {
        Self::Eumetview(eumetview)
    }
}

fn layers(satellite: Arc<LayerService>) -> WeatherLayers {
    let rain = assert_ok!(LayerService::new(Layer::Rain));
    WeatherLayers::new(satellite, Arc::new(rain))
}

fn driver() -> DriverHandle {
    spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    )
}

/// Starts a service without an open view. It stores the images in `directory`.
fn start(
    source: impl Into<Source>,
    network: &watch::Sender<NetworkState>,
    directory: &TempDir,
) -> (Arc<LayerService>, Arc<Modes>) {
    let service = Arc::new(LayerService::with_source(source.into()));
    let driver = driver();
    let database = directory.path().join("satellite.sqlite");
    let mut loader = Loader::new(service.clone(), &driver, network.subscribe(), database);
    // `logs_contain()` finds only the logs of the test runtime.
    tokio::spawn(async move { loader.run().await });
    (service, modes(driver))
}

fn visible_map(bounds: [f64; 4]) -> VisibleMap {
    VisibleMap {
        bounds: assert_ok!(viewport(bounds)),
        zoom: 6.,
    }
}

/// Opens the view with a map that one tile fills.
fn open(service: &LayerService, modes: &Modes) {
    service.view.send_replace(Some(OpenView {
        page: modes.page(),
        map: visible_map([9., 50., 9.5, 50.5]),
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
            zoom: 7,
            x: 67,
            y: 43,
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
    insta::assert_snapshot!(request, @"GET /mtg_fd/rgb_geocolour/ows?service=WMS&version=1.3.0&request=GetCapabilities HTTP/1.1");
    let request = assert_some!(requests.recv().await);
    insta::assert_snapshot!(request, @"GET /wms?service=WMS&version=1.3.0&request=GetMap&layers=mtg_fd:rgb_geocolour&styles=&crs=EPSG:3857&bbox=939258.2035682462,6261721.357121638,1252344.2714243282,6574807.42497772&width=512&height=512&format=image/jpeg&time=2026-12-19T12:10:00Z HTTP/1.1");

    // The page that opened the view is gone.
    modes.subscribe(Channel::new(|_| Ok(())));
    assert_eq!(service.visible_map(), None);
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
    let service = Arc::new(assert_ok!(LayerService::new(Layer::Satellite)));
    let modes = modes(driver());
    let network = watch::Sender::new(NetworkState::Unknown);
    let mut loader = Loader::new(
        service.clone(),
        modes.normal(),
        network.subscribe(),
        PathBuf::new(),
    );
    loader.newest = Some(newest);
    let [visible, shown_only] = [43, 44].map(|y| Tile { zoom: 7, x: 67, y });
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

    // The map shows a loaded tile of another zoom level.
    let tile = Tile {
        zoom: 6,
        x: 33,
        y: 21,
    };
    let time = selected;
    let image = TileImage {
        media_type: "image/jpeg".into(),
        bytes: b"tile".to_vec(),
    };
    service.images().insert(ImageTile { time, tile }, image);
    select(&service, selected);
    wait_for(&service, |status| gaps(status).is_none()).await;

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
    let service = assert_ok!(LayerService::new(Layer::Satellite));
    let tile = NEAR;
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
    let tile = NEAR;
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
    let service = Arc::new(assert_ok!(LayerService::new(Layer::Satellite)));
    let app = assert_ok!(
        tauri::test::mock_builder()
            .manage(layers(service.clone()))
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
        json!({ "layer": "satellite", "viewport": { "bounds": [0, 10, 1, -10], "zoom": 6 } })
    ));
    assert_eq!(service.visible_map(), None);
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "viewport": { "bounds": [0, 0, 1, 1], "zoom": 6 } })
    ));
    assert_some_eq!(service.visible_map(), visible_map([0., 0., 1., 1.]));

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
        json!({ "layer": "satellite", "viewport": { "bounds": [0, 0, 2, 2], "zoom": 6 } })
    ));
    assert_eq!(selected(), Some(NEWEST));
    assert_ok!(select(json!(null)));
    assert_eq!(selected(), None);

    assert_ok!(select(json!(NEWEST.unix_timestamp() * 1000)));
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "viewport": null })
    ));
    assert_eq!(service.visible_map(), None);
    assert_ok!(invoke(
        &app,
        command,
        json!({ "layer": "satellite", "viewport": { "bounds": [0, 0, 1, 1], "zoom": 6 } })
    ));
    assert_eq!(selected(), None);
}

#[tokio::test]
async fn serves_loaded_tiles() {
    let service = Arc::new(assert_ok!(LayerService::new(Layer::Satellite)));
    let tile = NEAR;
    let image = TileImage {
        media_type: "image/jpeg".into(),
        bytes: b"tile".to_vec(),
    };
    let time = NEWEST;
    service.images().insert(ImageTile { time, tile }, image);
    let app = tauri::test::mock_app();
    app.manage(layers(service));

    let get = |path: &str| {
        weather_resource_response(app.handle().clone(), Layer::Satellite, path.to_owned())
    };
    let milliseconds = NEWEST.unix_timestamp() * 1000;
    let response = get(&format!("{milliseconds}/7/67/43")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(response.body(), b"tile");
    assert_eq!(
        get(&format!("{milliseconds}/7/67/44")).await.status(),
        StatusCode::NOT_FOUND
    );
    for path in ["", "now/7/67/43", "0/7/67", "0/7/67/43/1", "0/7/-1/43"] {
        assert_eq!(get(path).await.status(), StatusCode::BAD_REQUEST, "{path}");
    }
}

const OPERA_HEADER: &[u8] = include_bytes!("../../../testdata/opera/header.bin");
const OPERA_BLOCK: &[u8] = include_bytes!("../../../testdata/opera/block_3_7.bin");
/// The tile of [`OPERA_BLOCK`].
const RAIN_TILE: Tile = Tile {
    zoom: 0,
    x: 3,
    y: 7,
};

/// Answers a request for the header or the block 3/7 of any OPERA file.
fn opera_answer(request: &str) -> (u16, &'static str, &'static [u8]) {
    let body = if request.contains("range: bytes=0-8191\r\n") {
        OPERA_HEADER
    } else if request.contains("range: bytes=3948428-3969648\r\n") {
        OPERA_BLOCK
    } else {
        return (416, "text/xml", b"");
    };
    (206, "binary/octet-stream", body)
}

fn opera(hosts: &[&str]) -> Opera {
    let hosts = hosts.iter().map(|host| String::from(*host));
    assert_ok!(Opera::with_hosts(hosts.collect()))
}

fn age(time: OffsetDateTime) -> time::Duration {
    OffsetDateTime::now_utc() - time
}

#[tokio::test]
async fn loads_rain_from_the_second_host_when_the_first_one_fails() {
    let failing = listen(|_| (503, "text/xml", b"")).await;
    let working = listen(opera_answer).await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let source = Source::Opera(opera(&[&failing, &working]));
    let (service, modes) = start(source, &network, &directory);
    service.view.send_replace(Some(OpenView {
        page: modes.page(),
        map: visible_map([8., 41., 9., 41.5]),
        selected: None,
    }));

    let status = wait_for(&service, |status| status.image.is_some()).await;

    let image = assert_some!(status.image);
    let expected = ShownTile {
        zoom: 0,
        x: 3,
        y: 7,
    };
    assert_eq!(image.tiles, [expected]);
    assert_eq!(image.unix_milliseconds % (5 * 60 * 1000), 0);
    let time = assert_ok!(image_time(image.unix_milliseconds));
    let tile = RAIN_TILE;
    let image = assert_some!(service.images().get(ImageTile { time, tile }).cloned());
    assert_ok_eq!(updraft_opera::reduce(OPERA_BLOCK), image.bytes);

    // The map tile contains the block and other blocks that are not loaded.
    let app = tauri::test::mock_app();
    app.manage(WeatherLayers::new(
        Arc::new(assert_ok!(LayerService::new(Layer::Satellite))),
        service,
    ));
    let milliseconds = time.unix_timestamp() * 1000;
    let get = |tile| {
        let path = format!("{milliseconds}/{tile}");
        weather_resource_response(app.handle().clone(), Layer::Rain, path)
    };
    let response = get("6/33/23").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
    assert!(response.body().starts_with(b"\x89PNG"));
    // The first tile has no loaded block, and the second one has an unsupported zoom level.
    for tile in ["6/33/20", "5/16/11"] {
        assert_eq!(get(tile).await.status(), StatusCode::NOT_FOUND, "{tile}");
    }
}

#[tokio::test]
async fn looks_for_older_rain_images_until_the_server_has_one() {
    let (sender, mut requests) = unbounded_channel();
    let host = listen(move |request| {
        let path = assert_some!(request.split(' ').nth(1)).to_owned();
        let _ = sender.send(path);
        match sender.is_closed() {
            true => opera_answer(request),
            false => (404, "text/xml", b""),
        }
    })
    .await;
    let opera = opera(&[&host]);
    assert_err!(opera.newest_time(false).await);
    let mut paths = Vec::new();
    while let Ok(path) = requests.try_recv() {
        paths.push(path);
    }
    // The background loads only every second image.
    assert_le!(5, paths.len());
    assert_le!(paths.len(), 6);
    assert!(paths.iter().all(|path| path.contains("0@0@DBZH.tiff")));

    drop(requests);
    let newest = assert_ok!(opera.newest_time(true).await);
    assert_le!(time::Duration::minutes(4), age(newest));
    assert_le!(age(newest), time::Duration::minutes(10));
}

#[tokio::test]
async fn reads_the_layout_again_after_the_server_replaced_the_file() {
    let replaced = std::sync::atomic::AtomicBool::new(true);
    let host = listen(move |request| {
        let condition = request.contains("if-match: \"1\"\r\n");
        if condition && replaced.swap(false, std::sync::atomic::Ordering::Relaxed) {
            return (412, "text/xml", b"");
        }
        opera_answer(request)
    })
    .await;
    let opera = opera(&[&host]);
    let time = NEWEST;
    let tile = ImageTile {
        time,
        tile: RAIN_TILE,
    };
    assert_err!(opera.tile(tile).await);
    assert_ok!(opera.tile(tile).await);
}

#[tokio::test]
async fn reports_a_map_without_radar_coverage() {
    let (sender, mut requests) = unbounded_channel();
    let host = listen(move |request| {
        let _ = sender.send(());
        opera_answer(request)
    })
    .await;
    let directory = assert_ok!(tempfile::tempdir());
    let network = watch::Sender::new(NetworkState::Unknown);
    let (service, modes) = start(Source::Opera(opera(&[&host])), &network, &directory);
    service.view.send_replace(Some(OpenView {
        page: modes.page(),
        map: visible_map([17., -24., 19., -22.]),
        selected: None,
    }));

    let status = wait_for(&service, |status| status.problem.is_some()).await;

    assert_eq!(status.problem, Some(LayerProblem::NoCoverage));
    assert_err!(requests.try_recv());
}
