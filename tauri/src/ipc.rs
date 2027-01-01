use crate::modes::{CommandMode, Modes, NormalMode, SharedSetup};
use crate::topic_router::TopicMessage;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::ipc::Channel;
use tauri_plugin_updraft::{BondedBluetoothDevices, InternalGpsStatus, UpdraftMobileExt};
use updraft_core::{
    AddExternalDevice, ChangeSetting, ConnectionSpec, DeleteExternalDevice, EditExternalDevice,
    ExternalDeviceId, InvalidExternalDeviceOrder, ReorderExternalDevices, SetEngineRunRemoved,
    SetExternalDeviceEnabled, UnknownExternalDevice, UtcInstant,
};

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DriverCommandError {
    #[error("driver stopped")]
    DriverStopped,
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ExistingExternalDeviceCommandError {
    #[error("driver stopped")]
    DriverStopped,
    #[error("unknown external device: {device_id:?}")]
    UnknownExternalDevice { device_id: ExternalDeviceId },
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReorderExternalDevicesCommandError {
    #[error("driver stopped")]
    DriverStopped,
    #[error("invalid external device order")]
    InvalidExternalDeviceOrder,
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BondedBluetoothDevicesCommandError {
    #[error("bonded Bluetooth device query failed")]
    QueryFailed,
}

#[tauri::command]
pub fn bonded_bluetooth_devices<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<BondedBluetoothDevices, BondedBluetoothDevicesCommandError> {
    app.updraft_mobile()
        .bonded_bluetooth_devices()
        .map_err(|error| {
            tracing::warn!(%error, "Could not query the bonded Bluetooth devices");
            BondedBluetoothDevicesCommandError::QueryFailed
        })
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InternalGpsStatusCommandError {
    #[error("internal GPS query failed")]
    QueryFailed,
}

/// Returns the state of the internal GPS.
///
/// Returns `None` on desktop, and on Android until a session start ends.
///
/// # Errors
///
/// Fails if the platform plugin cannot answer.
#[tauri::command]
pub fn internal_gps_status<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Option<InternalGpsStatus>, InternalGpsStatusCommandError> {
    app.updraft_mobile().internal_gps_status().map_err(|error| {
        tracing::warn!(%error, "Could not query the internal GPS");
        InternalGpsStatusCommandError::QueryFailed
    })
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MicrophoneAccessCommandError {
    #[error("microphone access query failed")]
    QueryFailed,
}

/// Returns whether the app can use the microphone, or `None` on desktop.
///
/// # Errors
///
/// Fails if the platform plugin cannot answer.
#[tauri::command]
pub fn microphone_access<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Option<bool>, MicrophoneAccessCommandError> {
    app.updraft_mobile().microphone_access().map_err(|error| {
        tracing::warn!(%error, "Could not query the microphone access");
        MicrophoneAccessCommandError::QueryFailed
    })
}

/// Asks the pilot for access to the microphone if it is missing, and waits for the answer.
///
/// A refusal is not an error. [`microphone_access()`] shows the result.
#[tauri::command]
pub async fn request_microphone_access<R: tauri::Runtime>(app: tauri::AppHandle<R>) {
    let request =
        tauri::async_runtime::spawn_blocking(move || app.updraft_mobile().request_microphone());
    if let Ok(Err(error)) = request.await {
        tracing::info!(%error, "The app has no access to the microphone");
    }
}

/// Ends the app at the pilot's request.
///
/// See [`crate::quit::end_app()`].
#[tauri::command]
pub async fn quit<R: tauri::Runtime>(app: tauri::AppHandle<R>) {
    tracing::info!("Quitting at the pilot's request");
    crate::quit::end_app(&app).await;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FrontendErrorLevel {
    Error,
    Warn,
}

/// Logs an error or a warning of the webview.
///
/// Release builds on Android drop all console messages. There, this line is the only trace of a
/// problem that occurs only in the webview.
#[tauri::command]
pub fn log_frontend_error(level: FrontendErrorLevel, message: String) {
    // As a field, a message with a stack trace stays on one line of the log.
    match level {
        FrontendErrorLevel::Error => {
            tracing::error!(error = message, "The frontend reported a problem");
        }
        FrontendErrorLevel::Warn => {
            tracing::warn!(error = message, "The frontend reported a problem");
        }
    }
}

/// Tells normal mode which locale the webview uses when the settings have none.
///
/// Only normal mode writes IGC files, which need this locale.
#[tauri::command]
pub async fn set_automatic_locale(
    locale: updraft_core::Locale,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<(), DriverCommandError> {
    let input = updraft_core::SetAutomaticLocale(locale);
    let result = modes.normal().send(input).await;
    result.map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn change_setting(
    change: ChangeSetting,
    setup: SharedSetup,
) -> Result<(), DriverCommandError> {
    let modes = setup.lock().await;
    modes
        .send(change)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_bugs(
    bugs: updraft_core::Bugs,
    mode: CommandMode,
) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::SetBugs { bugs })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_water(
    total: updraft_core::WaterAmount,
    start: updraft_core::Water,
    mode: CommandMode,
) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::SetWater { total, start })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_tank_water(
    tank: String,
    amount: updraft_core::WaterAmount,
    mode: CommandMode,
) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::SetTankWater { tank, amount })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_water_dump(running: bool, mode: CommandMode) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::SetWaterDump { running })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_qnh(qnh: updraft_core::Qnh, mode: CommandMode) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::SetQnh { qnh })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn change_load(
    change: updraft_core::LoadChange,
    mode: CommandMode,
) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::ChangeLoad { change })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_mac_cready(
    mac_cready: updraft_core::MacCready,
    mode: CommandMode,
) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::SetMacCready { mac_cready })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

/// Turns the automatic mode of the MacCready value on. [`set_mac_cready()`] turns it off.
#[tauri::command]
pub async fn use_automatic_mac_cready(mode: CommandMode) -> Result<(), DriverCommandError> {
    let sent = mode.driver.send(updraft_core::UseAutomaticMacCready);
    sent.await.map_err(|_| DriverCommandError::DriverStopped)
}

/// Sets whether the pilot removed the engine run with this start.
#[tauri::command]
pub async fn set_engine_run_removed(
    start: UtcInstant,
    removed: bool,
    mode: CommandMode,
) -> Result<(), DriverCommandError> {
    let sent = mode.driver.send(SetEngineRunRemoved { start, removed });
    sent.await.map_err(|_| DriverCommandError::DriverStopped)
}

/// Starts a new flight. It also answers an open flight boundary question.
#[tauri::command]
pub async fn start_new_flight(mode: NormalMode) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::StartNewFlight)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

/// Answers the flight boundary question with Continue flight.
#[tauri::command]
pub async fn continue_flight(mode: NormalMode) -> Result<(), DriverCommandError> {
    mode.driver
        .send(updraft_core::ContinueFlight)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn add_external_device(
    spec: ConnectionSpec,
    mode: NormalMode,
) -> Result<ExternalDeviceId, DriverCommandError> {
    let input = AddExternalDevice::new(spec);
    mode.driver
        .send(input)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn delete_external_device(
    device_id: ExternalDeviceId,
    mode: NormalMode,
) -> Result<(), ExistingExternalDeviceCommandError> {
    let input = DeleteExternalDevice::new(device_id);
    mode.driver
        .send(input)
        .await
        .map_err(|_| ExistingExternalDeviceCommandError::DriverStopped)?
        .map_err(|UnknownExternalDevice { device_id }| {
            ExistingExternalDeviceCommandError::UnknownExternalDevice { device_id }
        })
}

#[tauri::command]
pub async fn reorder_external_devices(
    order: Vec<ExternalDeviceId>,
    mode: NormalMode,
) -> Result<(), ReorderExternalDevicesCommandError> {
    let input = ReorderExternalDevices::new(order);
    mode.driver
        .send(input)
        .await
        .map_err(|_| ReorderExternalDevicesCommandError::DriverStopped)?
        .map_err(|InvalidExternalDeviceOrder| {
            ReorderExternalDevicesCommandError::InvalidExternalDeviceOrder
        })
}

#[tauri::command]
pub async fn edit_external_device(
    device_id: ExternalDeviceId,
    spec: ConnectionSpec,
    mode: NormalMode,
) -> Result<(), ExistingExternalDeviceCommandError> {
    let input = EditExternalDevice::new(device_id, spec);
    mode.driver
        .send(input)
        .await
        .map_err(|_| ExistingExternalDeviceCommandError::DriverStopped)?
        .map_err(|UnknownExternalDevice { device_id }| {
            ExistingExternalDeviceCommandError::UnknownExternalDevice { device_id }
        })
}

#[tauri::command]
pub async fn set_external_device_enabled(
    device_id: ExternalDeviceId,
    enabled: bool,
    mode: NormalMode,
) -> Result<(), ExistingExternalDeviceCommandError> {
    let input = if enabled {
        SetExternalDeviceEnabled::enabled(device_id)
    } else {
        SetExternalDeviceEnabled::disabled(device_id)
    };
    mode.driver
        .send(input)
        .await
        .map_err(|_| ExistingExternalDeviceCommandError::DriverStopped)?
        .map_err(|UnknownExternalDevice { device_id }| {
            ExistingExternalDeviceCommandError::UnknownExternalDevice { device_id }
        })
}

/// Sends the current state and then each changed topic to a new page.
///
/// Each page calls this once. The call ends the subscription of the previous
/// page. See [`page`](crate::page) for the reason.
#[tauri::command]
pub fn subscribe(channel: Channel<TopicMessage>, modes: tauri::State<'_, Arc<Modes>>) {
    modes.subscribe(channel);
}

#[tauri::command]
pub async fn set_navigation_target(
    target: Option<updraft_core::NavigationTarget>,
    mode: CommandMode,
    file: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    file.select(&mode, target).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{invoke, spawn_driver};
    use serde_json::{Value, json};
    use std::time::Duration;
    use tauri::Manager;
    use tempfile::tempdir;
    use updraft_core::{AirspaceState, SettingsSnapshot, Topic};

    fn app() -> tauri::App<tauri::test::MockRuntime> {
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );

        let directory = tempdir().unwrap();
        let navigation_file = crate::navigation::NavigationFile::new(directory.path().to_owned());
        tauri::test::mock_builder()
            .manage(navigation_file)
            .manage(directory)
            .manage(crate::test_support::modes(handle))
            .plugin(tauri_plugin_updraft::init())
            .invoke_handler(tauri::generate_handler![
                bonded_bluetooth_devices,
                internal_gps_status,
                microphone_access,
                request_microphone_access,
                change_setting,
                set_automatic_locale,
                set_navigation_target,
                set_mac_cready,
                set_bugs,
                set_water,
                set_tank_water,
                set_water_dump,
                set_qnh,
                change_load,
                add_external_device,
                delete_external_device,
                reorder_external_devices,
                edit_external_device,
                set_external_device_enabled,
                subscribe,
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build")
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn navigation_target_uses_ipc_deserialization() {
        let app = app();
        claims::assert_ok!(invoke(
            &app,
            "set_navigation_target",
            json!({"target": {
                "type": "waypoint", "name": "Home", "latitudeDegrees": 50., "longitudeDegrees": 6., "elevationMeters": 100.
            }})
        ));
        claims::assert_err!(invoke(
            &app,
            "set_navigation_target",
            json!({"target": {
                "type": "waypoint", "name": "Home", "latitudeDegrees": 95., "longitudeDegrees": 6., "elevationMeters": 100.
            }})
        ));
        claims::assert_ok!(invoke(
            &app,
            "set_navigation_target",
            json!({"target": null})
        ));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn navigation_saves_replaces_and_clears_the_target() {
        let app = app();
        let file = app.state::<crate::navigation::NavigationFile>();
        for name in ["First", "Second"] {
            claims::assert_ok!(invoke(
                &app,
                "set_navigation_target",
                json!({"target": {
                    "type": "waypoint", "name": name, "latitudeDegrees": 50., "longitudeDegrees": 6., "elevationMeters": 100.
                }})
            ));
            let target = claims::assert_some!(file.load());
            std::assert_matches!(target, updraft_core::NavigationTarget::Waypoint { name: saved, .. } if saved == name);
        }
        claims::assert_ok!(invoke(
            &app,
            "set_navigation_target",
            json!({"target": null})
        ));
        claims::assert_none!(file.load());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn navigation_persists_only_the_traffic_id() {
        let app = app();
        assert_eq!(
            claims::assert_ok!(invoke(
                &app,
                "set_navigation_target",
                json!({"target": {"type":"traffic", "id":"ABC123"}})
            )),
            json!(true)
        );
        let directory = app.state::<tempfile::TempDir>();
        let saved = claims::assert_ok!(std::fs::read_to_string(
            directory.path().join("navigation.json")
        ));
        insta::assert_snapshot!(saved, @r#"{"type":"traffic","id":"ABC123"}"#);
        let file = app.state::<crate::navigation::NavigationFile>();
        std::assert_matches!(
            file.load(),
            Some(updraft_core::NavigationTarget::Traffic { .. })
        );
        claims::assert_err!(invoke(
            &app,
            "set_navigation_target",
            json!({"target": {"type":"traffic", "id":"invalid"}})
        ));
    }

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn navigation_reports_storage_failure_but_keeps_the_target() {
        let app = app();
        let directory = app.state::<tempfile::TempDir>();
        claims::assert_ok!(std::fs::create_dir(
            directory.path().join("navigation.json")
        ));
        assert_eq!(
            claims::assert_ok!(invoke(
                &app,
                "set_navigation_target",
                json!({"target": {
                    "type": "waypoint", "name": "Home", "latitudeDegrees": 50., "longitudeDegrees": 6., "elevationMeters": 100.
                }})
            )),
            json!(false)
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        app.state::<Arc<Modes>>()
            .normal()
            .subscribe(Box::new(move |topic: &Topic| {
                if let Topic::Navigation(value) = topic {
                    sender.send(value.clone()).unwrap();
                    return false;
                }
                true
            }));
        claims::assert_some!(claims::assert_ok!(
            receiver.recv_timeout(Duration::from_secs(2))
        ));
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not save navigation target"));
    }

    #[test]
    fn frontend_errors_are_logged_on_one_line_with_their_level() {
        let app = tauri::test::mock_builder()
            .invoke_handler(tauri::generate_handler![log_frontend_error])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");

        let target = module_path!().trim_end_matches("::tests");
        for (level, label, title) in [("error", "ERROR", "first"), ("warn", " WARN", "second")] {
            let args = json!({"level": level, "message": format!("{title}\n    at test.js:1:2")});
            claims::assert_ok!(invoke(&app, "log_frontend_error", args));

            let event = format!(r#"error="{title}\n    at test.js:1:2""#);
            assert!(tracing_test::internal::logs_with_scope_contain(
                target,
                &format!("{label} {target}: The frontend reported a problem {event}")
            ));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn bonded_bluetooth_devices_reports_unsupported_on_desktop() {
        let app = app();

        let response = invoke(&app, "bonded_bluetooth_devices", json!({}))
            .expect("the bonded-device query should succeed");

        assert_eq!(response, json!({ "status": "unsupported" }));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn internal_gps_status_is_empty_on_desktop() {
        let app = app();

        let response = invoke(&app, "internal_gps_status", json!({}))
            .expect("the internal GPS query should succeed");

        assert_eq!(response, Value::Null);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn desktop_has_no_microphone_access_to_request() {
        let app = app();

        claims::assert_ok!(invoke(&app, "request_microphone_access", json!({})));
        let access = claims::assert_ok!(invoke(&app, "microphone_access", json!({})));

        assert_eq!(access, Value::Null);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn flight_boundary_question_and_answers_use_ipc() {
        let (sender, messages) = std::sync::mpsc::channel::<Value>();
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let app = crate::test_support::capture_channels(move |body| sender.send(body).unwrap())
            .manage(crate::test_support::modes(handle.clone()))
            .invoke_handler(tauri::generate_handler![
                subscribe,
                start_new_flight,
                continue_flight
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");
        claims::assert_ok!(invoke(
            &app,
            "subscribe",
            json!({"channel": "__CHANNEL__:1"})
        ));
        // 2026-01-01T12:00:00Z
        let utc = 1_767_268_800_000;
        // Each fix has a different position, because the driver can ingest
        // two fixes in the same millisecond.
        let send_fix = async |utc: i64, latitude_degrees: f64| {
            let fix = updraft_core::Fix {
                position: updraft_geo::LatLon::from_degrees(latitude_degrees, 6.),
                altitude_ellipsoid: None,
                track: None,
                ground_speed: None,
                fix_time: Some(updraft_core::UtcInstant::from_unix_milliseconds(utc)),
            };
            let input = updraft_core::InternalGps::new(fix);
            claims::assert_ok!(handle.send(input).await);
        };
        for (offset, answer) in [(0, "continue_flight"), (2_000, "start_new_flight")] {
            send_fix(utc + offset, 50.).await;
            send_fix(utc + offset - 60_000, 50.0001).await;
            claims::assert_ok!(invoke(&app, answer, json!({})));
        }

        let questions: Vec<_> =
            std::iter::from_fn(|| messages.recv_timeout(Duration::from_secs(5)).ok())
                .flat_map(|message| match message["topics"].as_array() {
                    Some(topics) => topics.clone(),
                    None => vec![message],
                })
                .filter(|message| message["topic"] == "flightBoundaryQuestion")
                .map(|message| message["value"].clone())
                .take(5)
                .collect();
        insta::assert_json_snapshot!(questions);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn new_page_subscription_replaces_the_previous_one() {
        let (sender, receiver) = std::sync::mpsc::channel();
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let app = tauri::test::mock_builder()
            .channel_interceptor(move |_, channel_id, _, _| {
                sender.send(channel_id.0).unwrap();
                true
            })
            .manage(crate::test_support::modes(handle.clone()))
            .invoke_handler(tauri::generate_handler![subscribe])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");
        for channel in ["__CHANNEL__:1", "__CHANNEL__:2"] {
            let body = json!({ "channel": channel });
            claims::assert_ok!(invoke(&app, "subscribe", body));
        }

        // The router sends in order, so no message for the first channel can
        // follow a message for the second one.
        let mut channel_ids =
            std::iter::from_fn(|| receiver.recv_timeout(Duration::from_secs(5)).ok());
        claims::assert_some!(channel_ids.find(|id| *id == 2));

        let fix = updraft_core::Fix {
            position: updraft_geo::LatLon::from_degrees(50., 6.),
            altitude_ellipsoid: None,
            track: None,
            ground_speed: None,
            fix_time: None,
        };
        let input = updraft_core::InternalGps::new(fix);
        claims::assert_ok!(handle.send(input).await);

        // The fix changes the instruments, the trail, and the contest.
        let channel_ids: Vec<_> = channel_ids.take(3).collect();
        assert_eq!(channel_ids, [2; 3]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn energy_compensation_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        for enabled in [true, false] {
            let body = json!({ "change": { "type": "energyCompensation", "enabled": enabled } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            let body = json!({ "change": { "type": "energyCompensation", "enabled": enabled } });
            claims::assert_err!(invoke(&app, command, body));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn flarm_position_correction_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        for enabled in [true, false] {
            let body =
                json!({ "change": { "type": "flarmPositionCorrection", "enabled": enabled } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            let body =
                json!({ "change": { "type": "flarmPositionCorrection", "enabled": enabled } });
            claims::assert_err!(invoke(&app, command, body));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn climb_average_method_command_accepts_only_known_methods() {
        let app = app();
        let command = "change_setting";
        for method in ["normalizedEma", "average20s", "average30s", "smoothed20s"] {
            let body = json!({ "change": { "type": "climbAverageMethod", "method": method } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        let body = json!({ "change": { "type": "climbAverageMethod", "method": "unknown" } });
        claims::assert_err!(invoke(&app, command, body));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn traffic_trail_mode_command_accepts_only_known_modes() {
        let app = app();
        let command = "change_setting";
        for mode in ["off", "solid", "vario"] {
            let body = json!({ "change": { "type": "trafficTrailMode", "mode": mode } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        let body = json!({ "change": { "type": "trafficTrailMode", "mode": "altitude" } });
        claims::assert_err!(invoke(&app, command, body));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn hillshade_direction_command_accepts_only_known_directions() {
        let app = app();
        let command = "change_setting";
        for direction in ["fixed", "wind"] {
            let body =
                json!({ "change": { "type": "hillshadeDirection", "direction": direction } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        let body = json!({ "change": { "type": "hillshadeDirection", "direction": "unknown" } });
        claims::assert_err!(invoke(&app, command, body));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn trail_color_mode_command_accepts_only_known_modes() {
        let app = app();
        let command = "change_setting";
        for mode in [
            "fixed",
            "altitude",
            "agl",
            "vario",
            "netto",
            "relativeVario",
        ] {
            let body = json!({ "change": { "type": "trailColorMode", "mode": mode } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        let body = json!({ "change": { "type": "trailColorMode", "mode": "unknown" } });
        claims::assert_err!(invoke(&app, command, body));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn trail_length_command_accepts_whole_minutes_up_to_one_day() {
        let app = app();
        let command = "change_setting";
        for length in [0, 60, 1440] {
            let body = json!({ "change": { "type": "trailLength", "length": length } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        for length in [json!(1441), json!(-1), json!(1.5), json!(null), json!("60")] {
            let body = json!({ "change": { "type": "trailLength", "length": length } });
            claims::assert_err!(invoke(&app, command, body));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn relative_altitude_distance_command_accepts_up_to_1000_nautical_miles() {
        let app = app();
        let command = "change_setting";
        let body = |distance| json!({ "change": { "type": "relativeAltitudeDistance", "distance": distance } });
        for distance in [json!(0), json!(9260.5), json!(1_852_000)] {
            claims::assert_ok_eq!(invoke(&app, command, body(distance)), Value::Null);
        }
        for distance in [json!(1_852_001), json!(-1), json!(null), json!("10000")] {
            claims::assert_err!(invoke(&app, command, body(distance)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ownship_dead_reckoning_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body =
            |enabled| json!({ "change": { "type": "ownshipDeadReckoning", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn microphone_engine_noise_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body =
            |enabled| json!({ "change": { "type": "microphoneEngineNoise", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn distance_circles_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body = |enabled| json!({ "change": { "type": "distanceCircles", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn weather_background_loading_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body = |enabled| json!({ "change": { "type": "weatherBackgroundLoading", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn audio_vario_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body = |enabled| json!({ "change": { "type": "audioVario", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn trail_drift_compensation_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body =
            |enabled| json!({ "change": { "type": "trailDriftCompensation", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn developer_mode_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body = |enabled| json!({ "change": { "type": "developerMode", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn debug_panel_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body = |enabled| json!({ "change": { "type": "debugPanel", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn map_option_commands_accept_only_booleans() {
        let app = app();
        let command = "change_setting";
        for option in [
            "tileBoundaries",
            "hitAreas",
            "collisionBoxes",
            "mapPadding",
            "overdraw",
            "continuousRedraw",
        ] {
            let body = |enabled| json!({ "change": { "type": option, "enabled": enabled } });
            for enabled in [json!(true), json!(false)] {
                claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
            }
            for enabled in [json!(null), json!(1), json!("true")] {
                claims::assert_err!(invoke(&app, command, body(enabled)));
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn debug_recording_command_accepts_only_booleans() {
        let app = app();
        let command = "change_setting";
        let body = |enabled| json!({ "change": { "type": "debugRecording", "enabled": enabled } });
        for enabled in [json!(true), json!(false)] {
            claims::assert_ok_eq!(invoke(&app, command, body(enabled)), Value::Null);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            claims::assert_err!(invoke(&app, command, body(enabled)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn arrival_reserve_command_accepts_nonnegative_meters() {
        let app = app();
        let command = "change_setting";
        for reserve in [0.0, 200.0, 304.8] {
            let body = json!({ "change": { "type": "arrivalReserve", "reserve": reserve } });
            claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);
        }
        for reserve in [json!(-1), json!(null), json!("200")] {
            let body = json!({ "change": { "type": "arrivalReserve", "reserve": reserve } });
            claims::assert_err!(invoke(&app, command, body));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn time_reserve_command_accepts_up_to_30_whole_minutes() {
        let app = app();
        let command = "change_setting";
        let body = |reserve| json!({ "change": { "type": "timeReserve", "reserve": reserve } });
        for reserve in [json!(0), json!(8), json!(30)] {
            claims::assert_ok_eq!(invoke(&app, command, body(reserve)), Value::Null);
        }
        for reserve in [json!(31), json!(-1), json!(7.5), json!(null)] {
            claims::assert_err!(invoke(&app, command, body(reserve)));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn maccready_command_validates_meters_per_second() {
        let app = app();
        for mac_cready in [0.0, 1.5] {
            let result = invoke(&app, "set_mac_cready", json!({ "macCready": mac_cready }));
            claims::assert_ok!(result);
        }
        for mac_cready in [json!(-1), json!(null), json!("1.5")] {
            let result = invoke(&app, "set_mac_cready", json!({ "macCready": mac_cready }));
            claims::assert_err!(result);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn bugs_command_validates_performance_loss_percent() {
        let app = app();
        for bugs in [0.0, 10.5, 99.9] {
            let result = invoke(&app, "set_bugs", json!({ "bugs": bugs }));
            claims::assert_ok!(result);
        }
        for bugs in [json!(-1), json!(100), json!(null), json!("10")] {
            let result = invoke(&app, "set_bugs", json!({ "bugs": bugs }));
            claims::assert_err!(result);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn water_commands_validate_liters() {
        let app = app();
        for liters in [0.0, 100.5] {
            let args = json!({ "total": liters, "start": { "Wing": liters } });
            claims::assert_ok!(invoke(&app, "set_water", args));
            let args = json!({ "tank": "Wing", "amount": liters });
            claims::assert_ok!(invoke(&app, "set_tank_water", args));
        }
        for liters in [json!(-1), json!(null), json!("100")] {
            let args = json!({ "total": liters, "start": {} });
            claims::assert_err!(invoke(&app, "set_water", args));
            let args = json!({ "total": 100.5, "start": { "Wing": liters } });
            claims::assert_err!(invoke(&app, "set_water", args));
            let args = json!({ "tank": "Wing", "amount": liters });
            claims::assert_err!(invoke(&app, "set_tank_water", args));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn water_dump_command_accepts_only_booleans() {
        let app = app();
        for running in [true, false] {
            let result = invoke(&app, "set_water_dump", json!({ "running": running }));
            claims::assert_ok!(result);
        }
        for running in [json!(null), json!(1), json!("true")] {
            let result = invoke(&app, "set_water_dump", json!({ "running": running }));
            claims::assert_err!(result);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn load_command_validates_masses() {
        let app = app();
        let change = |change| invoke(&app, "change_load", json!({ "change": change }));
        for valid in [
            json!({ "type": "pilotSeat", "rear": true }),
            json!({ "type": "secondPersonOnBoard", "onBoard": true }),
            json!({ "type": "secondPersonMass", "mass": 70.5 }),
            json!({ "type": "baggage", "baggage": 0.0 }),
        ] {
            claims::assert_ok!(change(valid));
        }
        for invalid in [
            json!({ "type": "secondPersonMass", "mass": 0.0 }),
            json!({ "type": "baggage", "baggage": -1.0 }),
        ] {
            claims::assert_err!(change(invalid));
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn qnh_command_validates_hectopascals() {
        let app = app();
        for qnh in [1008.0, 1013.25] {
            let result = invoke(&app, "set_qnh", json!({ "qnh": qnh }));
            claims::assert_ok!(result);
        }
        for qnh in [json!(29.92), json!(null), json!("1013")] {
            let result = invoke(&app, "set_qnh", json!({ "qnh": qnh }));
            claims::assert_err!(result);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn change_setting_deserializes_typed_changes() {
        let app = app();
        let command = "change_setting";

        let body = json!({ "change": { "type": "locale", "locale": "de" } });
        claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);

        let body = json!({
            "change": {
                "type": "units",
                "units": {
                    "altitude": "ft",
                    "distance": "nm",
                    "speed": "kt",
                    "verticalSpeed": "ft/min"
                }
            }
        });
        claims::assert_ok_eq!(invoke(&app, command, body), Value::Null);

        let body = json!({ "change": { "type": "unknown" } });
        claims::assert_err!(invoke(&app, command, body));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn set_automatic_locale_accepts_only_known_locales() {
        let app = app();
        let command = "set_automatic_locale";
        let result = invoke(&app, command, json!({ "locale": "de" }));
        claims::assert_ok_eq!(result, Value::Null);
        claims::assert_err!(invoke(&app, command, json!({ "locale": "fr" })));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn add_external_device_returns_the_allocated_tcp_device_id() {
        let app = app();

        let body = json!({
            "spec": { "type": "tcp", "host": "127.0.0.1", "port": 4353 }
        });
        let response =
            invoke(&app, "add_external_device", body).expect("the external device should be added");

        assert_eq!(response, json!(1));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn delete_external_device_serializes_an_unknown_device_id() {
        let app = app();

        let body = json!({ "deviceId": 99 });
        let response = invoke(&app, "delete_external_device", body)
            .expect_err("an unknown device ID should be rejected");

        assert_eq!(
            response,
            json!({ "kind": "unknownExternalDevice", "deviceId": 99 })
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn reorder_external_devices_serializes_an_invalid_order() {
        let app = app();

        let body = json!({ "order": [99] });
        let response = invoke(&app, "reorder_external_devices", body)
            .expect_err("an invalid order should be rejected");

        assert_eq!(response, json!({ "kind": "invalidExternalDeviceOrder" }));
    }
}
