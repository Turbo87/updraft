use crate::airspace_resource::airspace_resource_response;
use crate::basemap::basemap_resource_response;
use crate::replay::profile::replay_profile_response;
use crate::terrain::terrain_resource_response;
use crate::trail_resource::trail_resource_response;
use crate::waypoints::image_resource::waypoint_image_response;
use crate::weather::{Layer, weather_resource_response};
use std::future::Future;
use tauri::http::{HeaderValue, Request, Response, StatusCode, header};
use tauri::{AppHandle, UriSchemeContext, UriSchemeResponder};

/// Routes resources that use the `updraft` URI scheme.
pub fn handle_updraft_uri<R: tauri::Runtime>(
    context: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = context.app_handle().clone();
    handle_request(app, request, |response| responder.respond(response));
}

/// Routes a request and passes the response to `send`.
///
/// This is a separate function, because tests cannot create the context and the responder of Tauri.
fn handle_request<R: tauri::Runtime>(
    app: AppHandle<R>,
    request: Request<Vec<u8>>,
    send: impl FnOnce(Response<Vec<u8>>) + Send + 'static,
) {
    let uri = request.uri().to_string();
    let respond = move |mut response: Response<Vec<u8>>| {
        // Other errors can be normal, such as the status 404 for a missing terrain tile.
        if response.status() == StatusCode::BAD_REQUEST {
            tracing::warn!(uri, "Rejected a malformed request for an updraft URL");
        }
        response.headers_mut().insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_static("*"),
        );
        send(response);
    };

    match request.uri().path() {
        path if path.starts_with("/arrivals/") && path.ends_with(".geojson") => {
            let id = path["/arrivals/".len()..path.len() - ".geojson".len()].to_owned();
            spawn_response(
                crate::waypoints::arrival_stream::arrival_resource_response(app, id),
                respond,
            );
        }
        "/waypoints.geojson" => spawn_response(
            crate::waypoints::resource::waypoint_resource_response(app),
            respond,
        ),
        path if path.starts_with("/waypoint-images/") => {
            let path = path["/waypoint-images/".len()..].to_owned();
            let query = request.uri().query().map(str::to_owned);
            let response = waypoint_image_response(app, path, query);
            spawn_response(response, respond);
        }
        "/airspace.geojson" => spawn_response(airspace_resource_response(app), respond),
        "/trail.json" => {
            let query = request.uri().query().map(str::to_owned);
            spawn_response(trail_resource_response(app, query), respond);
        }
        "/replay-profile.json" => respond(replay_profile_response(&app, request.uri().query())),
        path if path.starts_with("/basemap/") => {
            let path = path["/basemap/".len()..].to_owned();
            spawn_response(basemap_resource_response(app, path), respond);
        }
        path if path.starts_with("/satellite/") => {
            let path = path["/satellite/".len()..].to_owned();
            let response = weather_resource_response(app, Layer::Satellite, path);
            spawn_response(response, respond);
        }
        path if path.starts_with("/rain/") => {
            let path = path["/rain/".len()..].to_owned();
            spawn_response(weather_resource_response(app, Layer::Rain, path), respond);
        }
        path if path.starts_with("/terrain/") => {
            let path = path["/terrain/".len()..].to_owned();
            spawn_response(terrain_resource_response(app, path), respond);
        }
        _ => {
            let uri = request.uri().to_string();
            tracing::warn!(uri, "Rejected a request for an unknown updraft URL");
            respond(not_found_response());
        }
    }
}

fn spawn_response(
    future: impl Future<Output = Response<Vec<u8>>> + Send + 'static,
    respond: impl FnOnce(Response<Vec<u8>>) + Send + 'static,
) {
    tauri::async_runtime::spawn(async move {
        respond(future.await);
    });
}

fn not_found_response() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Vec::new())
        .expect("the fixed not-found response should be valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::waypoints::arrival_stream::ArrivalStreams;
    use claims::{assert_ok, assert_some};
    use tauri::Manager;

    /// Returns the status for `uri`, and the log line with the URI without its timestamp.
    ///
    /// All tests share the log, so each test needs its own URI.
    async fn request(uri: &str) -> (StatusCode, Option<String>) {
        let app = tauri::test::mock_app();
        app.manage(ArrivalStreams::default());
        let request = assert_ok!(Request::get(uri).body(Vec::new()));
        let (sender, receiver) = tokio::sync::oneshot::channel();
        handle_request(app.handle().clone(), request, |response| {
            assert_ok!(sender.send(response));
        });
        let response = assert_ok!(receiver.await);
        assert_eq!(response.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");

        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        let logs = assert_ok!(String::from_utf8(logs));
        let line = logs.lines().find(|line| line.contains(uri));
        let event = line.and_then(|line| line.split_once(' '));
        let event = event.map(|(_timestamp, event)| event.trim_start().to_owned());
        (response.status(), event)
    }

    #[tokio::test]
    async fn unknown_url_is_logged() {
        // The encoded slash prevents a match with `/terrain/`.
        let uri = "updraft://localhost/terrain%2F0/metadata.json";
        let (status, event) = request(uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        insta::assert_snapshot!(assert_some!(event), @r#"WARN updraft_tauri_lib::updraft_uri: Rejected a request for an unknown updraft URL uri="updraft://localhost/terrain%2F0/metadata.json""#);
    }

    #[tokio::test]
    async fn request_without_a_required_query_value_is_logged() {
        let uri = "updraft://localhost/trail.json?mode=0";
        let (status, event) = request(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        insta::assert_snapshot!(assert_some!(event), @r#"WARN updraft_tauri_lib::updraft_uri: Rejected a malformed request for an updraft URL uri="updraft://localhost/trail.json?mode=0""#);
    }

    #[tokio::test]
    async fn closed_arrival_stream_is_not_logged() {
        let uri = "updraft://localhost/arrivals/closed.geojson?v=1";
        assert_eq!(request(uri).await, (StatusCode::NOT_FOUND, None));
    }
}
