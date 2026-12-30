use crate::driver::{Callbacks, Driver, DriverHandle, StoredState};
use crate::modes::{ModeId, Modes};
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};
use updraft_core::{AircraftProfiles, AirspaceState, SettingsSnapshot};

pub fn request(command: &str, body: Value) -> tauri::webview::InvokeRequest {
    tauri::webview::InvokeRequest {
        cmd: command.to_owned(),
        callback: tauri::ipc::CallbackFn(0),
        error: tauri::ipc::CallbackFn(1),
        url: "tauri://localhost".parse().expect("valid test URL"),
        body: tauri::ipc::InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: tauri::test::INVOKE_KEY.to_owned(),
    }
}

/// Runs a command through the IPC. Without a `mode` in `body`, the command is for normal mode.
pub fn invoke(
    app: &tauri::App<tauri::test::MockRuntime>,
    command: &str,
    mut body: Value,
) -> Result<Value, Value> {
    use tauri::Manager;
    if let Some(arguments) = body.as_object_mut() {
        arguments
            .entry("mode")
            .or_insert(serde_json::json!(ModeId::NORMAL));
    }
    let window = app.get_webview_window("main").unwrap_or_else(|| {
        tauri::WebviewWindowBuilder::new(app, "main", Default::default())
            .build()
            .expect("the test webview should build")
    });
    tauri::test::get_ipc_response(&window, request(command, body)).map(|response| {
        response
            .deserialize()
            .expect("the IPC response should deserialize")
    })
}

/// Waits at most 5 s until a condition is true.
#[track_caller]
pub fn wait_until(condition: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !condition() {
        assert!(
            Instant::now() < deadline,
            "the condition should become true"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn capture_channels(
    receive: impl Fn(Value) + Send + Sync + 'static,
) -> tauri::Builder<tauri::test::MockRuntime> {
    tauri::test::mock_builder().channel_interceptor(move |_, _, _, body| {
        receive(
            body.clone()
                .deserialize()
                .expect("the channel message should deserialize"),
        );
        true
    })
}

pub fn example_aircraft() -> AircraftProfiles {
    let (id, configuration_id) = crate::aircraft::new_ids();
    AircraftProfiles::example(id, configuration_id)
}

pub fn spawn_driver(snapshot: SettingsSnapshot, airspace: AirspaceState) -> DriverHandle {
    Driver::spawn(
        StoredState {
            settings: snapshot,
            airspace,
            ..StoredState::default()
        },
        Callbacks::default(),
        Duration::from_millis(100),
    )
}

pub fn modes(normal: DriverHandle) -> Arc<Modes> {
    Arc::new(Modes::start(normal).expect("the topic router should start"))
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
