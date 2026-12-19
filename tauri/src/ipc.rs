use crate::airspace_storage::AirspaceStorage;
use crate::driver::DriverHandle;
use crate::file_picker::PickedFileBytes;
use crate::page::Pages;
use crate::topic_router::{TopicMessage, TopicRouter};
use serde::Serialize;
use std::sync::Arc;
use tauri::ipc::Channel;
use tauri_plugin_updraft::{BondedBluetoothDevices, UpdraftMobileExt};
use tokio::sync::Mutex;
use updraft_core::{
    AddExternalDevice, AirspaceCatalog, ChangeSetting, ConnectionSpec, DeleteExternalDevice,
    EditExternalDevice, ExternalDeviceId, GetAirspaceSnapshot, InvalidExternalDeviceOrder,
    ReorderExternalDevices, ReplaceAirspaceCatalog, SetExternalDeviceEnabled,
    UnknownExternalDevice,
};

pub struct AirspaceCommandState {
    storage: AirspaceStorage,
    mutation: Arc<Mutex<()>>,
}

impl AirspaceCommandState {
    pub fn new(storage: AirspaceStorage) -> Self {
        Self {
            storage,
            mutation: Arc::new(Mutex::new(())),
        }
    }

    pub async fn import_selected(
        &self,
        selected: PickedFileBytes,
        handle: &DriverHandle,
    ) -> Result<(), AirspaceCommandError> {
        let _guard = self
            .mutation
            .try_lock()
            .map_err(|_| AirspaceCommandError::Busy)?;
        let storage = self.storage.clone();
        let source_name = selected
            .display_name
            .filter(|name| !name.is_empty())
            .ok_or(AirspaceCommandError::MissingName)?;
        let snapshot = handle.send(GetAirspaceSnapshot).await.map_err(|_| {
            AirspaceCommandError::DriverStopped {
                source_name: Some(source_name.clone()),
            }
        })?;
        let name = source_name.clone();
        let dataset =
            tokio::task::spawn_blocking(move || storage.import_airspace(&selected.bytes, &name))
                .await
                .map_err(|error| {
                    tracing::warn!(%error, "Airspace import worker failed");
                    AirspaceCommandError::WorkerFailed
                })?
                .map_err(|error| {
                    tracing::warn!(%error, "Could not store airspace source");
                    AirspaceCommandError::StorageFailed {
                        source_name: Some(source_name.clone()),
                    }
                })?;
        let mut catalog = (*snapshot.catalog).clone();
        catalog.sources.insert(source_name.clone(), dataset.into());
        activate_airspace_catalog(handle, catalog, source_name).await
    }
}

#[derive(Debug, Serialize, thiserror::Error)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AirspaceCommandError {
    #[error("airspace source does not exist")]
    NotFound { source_name: String },
    #[error("could not persist airspace source")]
    StorageFailed {
        #[serde(skip_serializing_if = "Option::is_none")]
        source_name: Option<String>,
    },
    #[error("driver stopped")]
    DriverStopped {
        #[serde(skip_serializing_if = "Option::is_none")]
        source_name: Option<String>,
    },
    #[error("selected airspace file has no display name")]
    MissingName,
    #[error("airspace worker failed")]
    WorkerFailed,
    #[error("another airspace mutation is active")]
    Busy,
}

#[tauri::command]
pub async fn remove_airspace(
    source_name: String,
    state: tauri::State<'_, AirspaceCommandState>,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), AirspaceCommandError> {
    let _mutation = state
        .mutation
        .try_lock()
        .map_err(|_| AirspaceCommandError::Busy)?;
    let snapshot = handle.send(GetAirspaceSnapshot).await.map_err(|_| {
        AirspaceCommandError::DriverStopped {
            source_name: Some(source_name.clone()),
        }
    })?;
    let mut catalog = (*snapshot.catalog).clone();
    if catalog.sources.remove(&source_name).is_none() {
        return Ok(());
    }
    let storage = state.storage.clone();
    let name = source_name.clone();
    tokio::task::spawn_blocking(move || storage.remove(&name))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Airspace removal worker failed");
            AirspaceCommandError::WorkerFailed
        })?
        .map_err(|error| {
            tracing::warn!(%error, "Could not remove stored airspace source");
            AirspaceCommandError::StorageFailed {
                source_name: Some(source_name.clone()),
            }
        })?;
    activate_airspace_catalog(&handle, catalog, source_name).await
}

#[tauri::command]
pub async fn set_airspace_enabled(
    source_name: String,
    enabled: bool,
    state: tauri::State<'_, AirspaceCommandState>,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), AirspaceCommandError> {
    let _mutation = state
        .mutation
        .try_lock()
        .map_err(|_| AirspaceCommandError::Busy)?;
    let snapshot = handle.send(GetAirspaceSnapshot).await.map_err(|_| {
        AirspaceCommandError::DriverStopped {
            source_name: Some(source_name.clone()),
        }
    })?;
    let mut catalog = (*snapshot.catalog).clone();
    let Some(source) = catalog.sources.get_mut(&source_name) else {
        return Err(AirspaceCommandError::NotFound { source_name });
    };
    let storage = state.storage.clone();
    let name = source_name.clone();
    *source = tokio::task::spawn_blocking(move || storage.set_enabled(&name, enabled))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Airspace activation worker failed");
            AirspaceCommandError::WorkerFailed
        })?
        .map_err(|error| {
            tracing::warn!(%error, "Could not persist airspace activation");
            AirspaceCommandError::StorageFailed {
                source_name: Some(source_name.clone()),
            }
        })?;
    activate_airspace_catalog(&handle, catalog, source_name).await
}

async fn activate_airspace_catalog(
    handle: &DriverHandle,
    catalog: AirspaceCatalog,
    source_name: String,
) -> Result<(), AirspaceCommandError> {
    handle
        .send(ReplaceAirspaceCatalog(Arc::new(catalog)))
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Could not activate airspace catalog");
            AirspaceCommandError::DriverStopped {
                source_name: Some(source_name),
            }
        })
}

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
        .map_err(|_| BondedBluetoothDevicesCommandError::QueryFailed)
}

/// Ends the app at the pilot's request.
///
/// See [`crate::quit::end_app()`].
#[tauri::command]
pub async fn quit<R: tauri::Runtime>(app: tauri::AppHandle<R>) {
    tracing::info!("Quitting at the pilot's request");
    crate::quit::end_app(&app).await;
}

#[tauri::command]
pub async fn change_setting(
    change: ChangeSetting,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(change)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_bugs(
    bugs: updraft_core::Bugs,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetBugs { bugs })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_water(
    total: updraft_core::WaterAmount,
    start: updraft_core::Water,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetWater { total, start })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_tank_water(
    tank: String,
    amount: updraft_core::WaterAmount,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetTankWater { tank, amount })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_water_dump(
    running: bool,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetWaterDump { running })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_qnh(
    qnh: updraft_core::Qnh,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetQnh { qnh })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn change_load(
    change: updraft_core::LoadChange,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::ChangeLoad { change })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_mac_cready(
    mac_cready: updraft_core::MacCready,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetMacCready { mac_cready })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

/// Starts a new flight. It also answers an open flight boundary question.
#[tauri::command]
pub async fn start_new_flight(
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::StartNewFlight)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

/// Answers the flight boundary question with Continue flight.
#[tauri::command]
pub async fn continue_flight(
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::ContinueFlight)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_energy_compensation(
    enabled: bool,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetEnergyCompensation { enabled })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn set_flarm_position_correction(
    enabled: bool,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), DriverCommandError> {
    handle
        .send(updraft_core::SetFlarmPositionCorrection { enabled })
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn add_external_device(
    spec: ConnectionSpec,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<ExternalDeviceId, DriverCommandError> {
    let input = AddExternalDevice::new(spec);
    handle
        .send(input)
        .await
        .map_err(|_| DriverCommandError::DriverStopped)
}

#[tauri::command]
pub async fn delete_external_device(
    device_id: ExternalDeviceId,
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), ExistingExternalDeviceCommandError> {
    let input = DeleteExternalDevice::new(device_id);
    handle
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
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), ReorderExternalDevicesCommandError> {
    let input = ReorderExternalDevices::new(order);
    handle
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
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), ExistingExternalDeviceCommandError> {
    let input = EditExternalDevice::new(device_id, spec);
    handle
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
    handle: tauri::State<'_, DriverHandle>,
) -> Result<(), ExistingExternalDeviceCommandError> {
    let input = if enabled {
        SetExternalDeviceEnabled::enabled(device_id)
    } else {
        SetExternalDeviceEnabled::disabled(device_id)
    };
    handle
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
pub fn subscribe(
    channel: Channel<TopicMessage>,
    handle: tauri::State<'_, DriverHandle>,
    pages: tauri::State<'_, Pages>,
    router: tauri::State<'_, TopicRouter>,
) {
    router.subscribe(&handle, pages.start(), channel);
}

#[tauri::command]
pub async fn set_navigation_target(
    target: Option<updraft_core::NavigationTarget>,
    handle: tauri::State<'_, DriverHandle>,
    file: tauri::State<'_, crate::navigation::NavigationFile>,
) -> Result<bool, String> {
    file.select(&handle, target).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::airspace_storage::AirspaceStorage;
    use crate::data_import::{self, DataImportState};
    use crate::file_picker::{
        FileBytesPicker, FileBytesPickerError, FileBytesPickerFuture, FileBytesPickerState,
        PickedFileBytes,
    };
    use crate::test_support::{invoke, spawn_driver};
    use crate::waypoints::{commands::WaypointCommandState, storage::WaypointStorage};
    use serde_json::{Value, json};
    use std::time::Duration;
    use tauri::Manager;
    use tempfile::tempdir;
    use updraft_core::{
        AirspaceSource, AirspaceState, GetAirspaceSnapshot, SettingsSnapshot, Topic,
    };

    const POLYGON: &[u8] = include_bytes!("../../testdata/airspace/polygon.txt");
    const PARSER_ERROR: &[u8] = include_bytes!("../../testdata/airspace/parser_error.txt");
    const GEOMETRY_ERROR: &[u8] = b"AC D\nAL GND\nAH FL100\nDP 50:00:00 N 010:00:00 E\nDP 50:00:00 N 010:01:00 E\nDP 50:00:00 N 010:00:00 E\n";

    fn app() -> tauri::App<tauri::test::MockRuntime> {
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );

        let directory = tempdir().unwrap();
        let navigation_file = crate::navigation::NavigationFile::new(directory.path().to_owned());
        tauri::test::mock_builder()
            .manage(navigation_file)
            .manage(Pages::default())
            .manage(claims::assert_ok!(TopicRouter::start()))
            .manage(directory)
            .manage(handle)
            .plugin(tauri_plugin_updraft::init())
            .invoke_handler(tauri::generate_handler![
                bonded_bluetooth_devices,
                change_setting,
                set_navigation_target,
                set_mac_cready,
                set_bugs,
                set_water,
                set_tank_water,
                set_water_dump,
                set_qnh,
                change_load,
                set_energy_compensation,
                set_flarm_position_correction,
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
        claims::assert_ok!(invoke_airspace_args(
            &app,
            "set_navigation_target",
            json!({"target": {
                "type": "waypoint", "name": "Home", "latitudeDegrees": 50., "longitudeDegrees": 6., "elevationMeters": 100.
            }})
        ));
        claims::assert_err!(invoke_airspace_args(
            &app,
            "set_navigation_target",
            json!({"target": {
                "type": "waypoint", "name": "Home", "latitudeDegrees": 95., "longitudeDegrees": 6., "elevationMeters": 100.
            }})
        ));
        claims::assert_ok!(invoke_airspace_args(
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
            claims::assert_ok!(invoke_airspace_args(
                &app,
                "set_navigation_target",
                json!({"target": {
                    "type": "waypoint", "name": name, "latitudeDegrees": 50., "longitudeDegrees": 6., "elevationMeters": 100.
                }})
            ));
            let target = claims::assert_some!(claims::assert_ok!(file.load()));
            std::assert_matches!(target, updraft_core::NavigationTarget::Waypoint { name: saved, .. } if saved == name);
        }
        claims::assert_ok!(invoke_airspace_args(
            &app,
            "set_navigation_target",
            json!({"target": null})
        ));
        claims::assert_none!(claims::assert_ok!(file.load()));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn navigation_persists_only_the_traffic_id() {
        let app = app();
        assert_eq!(
            claims::assert_ok!(invoke_airspace_args(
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
            claims::assert_ok!(file.load()),
            Some(updraft_core::NavigationTarget::Traffic { .. })
        );
        claims::assert_err!(invoke_airspace_args(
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
            claims::assert_ok!(invoke_airspace_args(
                &app,
                "set_navigation_target",
                json!({"target": {
                    "type": "waypoint", "name": "Home", "latitudeDegrees": 50., "longitudeDegrees": 6., "elevationMeters": 100.
                }})
            )),
            json!(false)
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        app.state::<DriverHandle>()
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

    fn driver(airspace: AirspaceState) -> DriverHandle {
        spawn_driver(SettingsSnapshot::default(), airspace)
    }

    struct TestFileBytesPicker {
        result: std::sync::Mutex<Option<Result<Option<PickedFileBytes>, FileBytesPickerError>>>,
    }

    impl TestFileBytesPicker {
        fn new(result: Result<Option<PickedFileBytes>, FileBytesPickerError>) -> Self {
            Self {
                result: std::sync::Mutex::new(Some(result)),
            }
        }
    }

    impl FileBytesPicker for TestFileBytesPicker {
        fn pick_file_bytes(&self) -> FileBytesPickerFuture {
            let result = self
                .result
                .lock()
                .expect("the test file picker lock should be available")
                .take()
                .expect("the test file picker should only run once");
            Box::pin(async move { result })
        }
    }

    fn command_state(storage: AirspaceStorage) -> AirspaceCommandState {
        AirspaceCommandState::new(storage)
    }

    fn airspace_app(
        state: AirspaceCommandState,
        handle: DriverHandle,
        picker_result: Result<Option<PickedFileBytes>, FileBytesPickerError>,
    ) -> tauri::App<tauri::test::MockRuntime> {
        let picker: FileBytesPickerState = Box::new(TestFileBytesPicker::new(picker_result));
        let directory = tempdir().unwrap();
        let waypoints = WaypointCommandState::new(WaypointStorage::new(directory.path().into()));
        tauri::test::mock_builder()
            .manage(state)
            .manage(DataImportState::default())
            .manage(waypoints)
            .manage(directory)
            .manage(handle)
            .manage(picker)
            .invoke_handler(tauri::generate_handler![
                data_import::select_data_file,
                data_import::import_data_file,
                remove_airspace,
                set_airspace_enabled
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the airspace IPC test app should build")
    }

    fn invoke_airspace(
        app: &tauri::App<tauri::test::MockRuntime>,
        command: &str,
    ) -> Result<Value, Value> {
        invoke_airspace_args(app, command, json!({"sourceName": "Local airspace.txt"}))
    }

    fn invoke_airspace_args(
        app: &tauri::App<tauri::test::MockRuntime>,
        command: &str,
        args: Value,
    ) -> Result<Value, Value> {
        let args = if command == "import_data_file" {
            let selected = invoke_airspace_args(app, "select_data_file", json!({}))?;
            json!({"selectionId": selected["selectionId"]})
        } else {
            args
        };
        invoke(app, command, args)
    }

    fn selected_file(display_name: &str, bytes: &[u8]) -> Option<PickedFileBytes> {
        Some(PickedFileBytes {
            display_name: Some(display_name.to_owned()),
            bytes: bytes.to_vec(),
        })
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn bonded_bluetooth_devices_reports_unsupported_on_desktop() {
        let app = app();

        let response = invoke(&app, "bonded_bluetooth_devices", json!({}))
            .expect("the bonded-device query should succeed");

        assert_eq!(response, json!({ "status": "unsupported" }));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn flight_boundary_question_and_answers_use_ipc() {
        let (sender, messages) = std::sync::mpsc::channel::<Value>();
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let app = crate::test_support::capture_channels(move |body| sender.send(body).unwrap())
            .manage(handle.clone())
            .manage(Pages::default())
            .manage(claims::assert_ok!(TopicRouter::start()))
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
            .manage(handle.clone())
            .manage(Pages::default())
            .manage(claims::assert_ok!(TopicRouter::start()))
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

        // This waits for the other current topics and for a topic of the fix.
        let current_topics = updraft_core::Core::new(SettingsSnapshot::default()).topics();
        let channel_ids: Vec<_> = channel_ids.take(current_topics.len()).collect();
        assert_eq!(channel_ids, vec![2; current_topics.len()]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn energy_compensation_command_accepts_only_booleans() {
        let app = app();
        let command = "set_energy_compensation";
        for enabled in [true, false] {
            let result = invoke(&app, command, json!({ "enabled": enabled }));
            claims::assert_ok!(result);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            let result = invoke(&app, command, json!({ "enabled": enabled }));
            claims::assert_err!(result);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn flarm_position_correction_command_accepts_only_booleans() {
        let app = app();
        let command = "set_flarm_position_correction";
        for enabled in [true, false] {
            let result = invoke(&app, command, json!({ "enabled": enabled }));
            claims::assert_ok!(result);
        }
        for enabled in [json!(null), json!(1), json!("true")] {
            let result = invoke(&app, command, json!({ "enabled": enabled }));
            claims::assert_err!(result);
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

    #[tokio::test(flavor = "multi_thread")]
    async fn airspace_activation_persists_and_refreshes_map_resources() {
        use claims::assert_ok;
        use updraft_core::AirspaceSourceStatus;

        let directory = assert_ok!(tempdir());
        let storage = AirspaceStorage::new(directory.path());
        let name = "Local airspace.txt";
        assert_ok!(assert_ok!(storage.import_airspace(POLYGON, name)));
        assert_ok!(assert_ok!(storage.import_airspace(POLYGON, "Other.txt")));
        let handle = driver(AirspaceState::at_startup(assert_ok!(storage.load())));
        for (generation, enabled) in [(1, false), (2, true)] {
            let app = airspace_app(command_state(storage.clone()), handle.clone(), Ok(None));
            let args = json!({"sourceName": name, "enabled": enabled});
            assert_eq!(
                assert_ok!(invoke_airspace_args(&app, "set_airspace_enabled", args)),
                Value::Null
            );
            let snapshot = assert_ok!(handle.send(GetAirspaceSnapshot).await);
            assert_eq!(snapshot.generation, generation);
            let status = if enabled {
                AirspaceSourceStatus::Active {
                    source_name: name.into(),
                    airspace_count: 1,
                }
            } else {
                AirspaceSourceStatus::Disabled {
                    source_name: name.into(),
                }
            };
            assert_eq!(snapshot.catalog.source_statuses()[0], status);
            assert_eq!(
                *snapshot.catalog,
                assert_ok!(AirspaceStorage::new(directory.path()).load())
            );
            std::assert_matches!(
                &snapshot.catalog.sources["Other.txt"],
                AirspaceSource::Active(_)
            );
            let response =
                crate::airspace_resource::airspace_resource_response(app.handle().clone()).await;
            let geojson: Value = assert_ok!(serde_json::from_slice(response.body()));
            let names: Vec<_> = geojson["features"]
                .as_array()
                .unwrap()
                .iter()
                .map(|feature| feature["properties"]["sourceName"].as_str().unwrap())
                .collect();
            assert_eq!(
                names,
                if enabled {
                    vec![name, "Other.txt"]
                } else {
                    vec!["Other.txt"]
                }
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn airspace_activation_rejects_unknown_sources() {
        use claims::{assert_err, assert_ok};

        let directory = assert_ok!(tempdir());
        let storage = AirspaceStorage::new(directory.path());
        let handle = driver(AirspaceState::none_at_startup());
        let app = airspace_app(command_state(storage.clone()), handle.clone(), Ok(None));
        let args = json!({"sourceName": "missing.txt", "enabled": false});
        let error = assert_err!(invoke_airspace_args(&app, "set_airspace_enabled", args));
        assert_eq!(
            error,
            json!({"kind": "notFound", "sourceName": "missing.txt"})
        );
        assert_eq!(
            assert_ok!(handle.send(GetAirspaceSnapshot).await).generation,
            0
        );
        assert_eq!(assert_ok!(storage.load()), AirspaceCatalog::default());
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn failed_airspace_activation_save_keeps_confirmed_state() {
        use claims::{assert_err, assert_ok};
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;

        let directory = assert_ok!(tempdir());
        let storage = AirspaceStorage::new(directory.path());
        let name = "Local airspace.txt";
        assert_ok!(assert_ok!(storage.import_airspace(POLYGON, name)));
        for enabled in [false, true] {
            assert_ok!(storage.set_enabled(name, !enabled));
            let original = assert_ok!(storage.load());
            let handle = driver(AirspaceState::at_startup(original.clone()));
            let app = airspace_app(command_state(storage.clone()), handle.clone(), Ok(None));
            let path = directory.path().join("airspaces");
            assert_ok!(set_permissions(&path, Permissions::from_mode(0o500)));
            let args = json!({"sourceName": name, "enabled": enabled});
            let result = invoke_airspace_args(&app, "set_airspace_enabled", args);
            assert_ok!(set_permissions(&path, Permissions::from_mode(0o700)));
            assert_eq!(
                assert_err!(result),
                json!({"kind": "storageFailed", "sourceName": name})
            );
            let snapshot = assert_ok!(handle.send(GetAirspaceSnapshot).await);
            assert_eq!(snapshot.generation, 0);
            assert_eq!(*snapshot.catalog, original);
            assert_eq!(assert_ok!(storage.load()), original);
        }
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not persist airspace activation"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn cancelled_selection_does_not_create_airspace() {
        let directory = tempdir().expect("a temporary airspace directory");
        let state = command_state(AirspaceStorage::new(directory.path()));
        let app = airspace_app(state, driver(AirspaceState::none_at_startup()), Ok(None));

        let response = invoke_airspace(&app, "select_data_file")
            .expect("picker cancellation should be a successful command");

        assert_eq!(response, Value::Null);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn import_activates_the_selected_airspace() {
        let directory = tempdir().expect("a temporary airspace directory");
        let state = command_state(AirspaceStorage::new(directory.path()));
        let handle = driver(AirspaceState::none_at_startup());
        let app = airspace_app(
            state,
            handle.clone(),
            Ok(selected_file("Local airspace.txt", POLYGON)),
        );

        let response = invoke_airspace(&app, "import_data_file")
            .expect("a valid OpenAir source should import");

        insta::assert_json_snapshot!(response, @r#"
        {
          "dataType": "airspace",
          "selectionId": "0",
          "sourceName": "Local airspace.txt"
        }
        "#);
        let snapshot = handle
            .send(GetAirspaceSnapshot)
            .await
            .expect("active driver");
        let AirspaceSource::Active(dataset) = &snapshot.catalog.sources["Local airspace.txt"]
        else {
            panic!("an active source")
        };
        assert_eq!(dataset.airspaces().len(), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn import_serializes_safe_structured_errors() {
        let picker_directory = tempdir().expect("a temporary picker directory");
        let picker_error = (
            command_state(AirspaceStorage::new(picker_directory.path())),
            Err(FileBytesPickerError::Picker {
                source: anyhow::anyhow!("native dialog failed at /private/secret/picker"),
            }),
        );

        let read_directory = tempdir().expect("a temporary read directory");
        let read_error = (
            command_state(AirspaceStorage::new(read_directory.path())),
            Err(FileBytesPickerError::Read {
                display_name: None,
                source: anyhow::anyhow!(
                    "permission denied for content://provider/private/document/airspace-secret"
                ),
            }),
        );

        let storage_directory = tempdir().expect("a temporary storage directory");
        let invalid_directory = storage_directory.path().join("not-a-directory");
        std::fs::write(&invalid_directory, b"not a directory")
            .expect("the storage blocker should be written");
        let storage_error = (
            command_state(AirspaceStorage::new(invalid_directory)),
            Ok(selected_file("Replacement source.txt", POLYGON)),
        );

        let errors = [
            ("picker", picker_error),
            ("read", read_error),
            ("storage", storage_error),
        ]
        .into_iter()
        .map(|(name, (state, picker_result))| {
            let app = airspace_app(
                state,
                driver(AirspaceState::none_at_startup()),
                picker_result,
            );
            json!({
                "case": name,
                "error": invoke_airspace(&app, "import_data_file")
                    .expect_err("the import should fail")
            })
        })
        .collect::<Vec<_>>();

        insta::assert_json_snapshot!(errors, @r#"
        [
          {
            "case": "picker",
            "error": {
              "kind": "readFailed"
            }
          },
          {
            "case": "read",
            "error": {
              "kind": "readFailed"
            }
          },
          {
            "case": "storage",
            "error": {
              "error": {
                "kind": "storageFailed",
                "sourceName": "Replacement source.txt"
              },
              "kind": "airspace"
            }
          }
        ]
        "#);
        let serialized = serde_json::to_string(&errors).expect("serializable command errors");
        assert!(!serialized.contains("/private/"));
        assert!(!serialized.contains("content://"));
        assert!(!serialized.contains("permission denied"));
        assert!(!serialized.contains("SourceParser"));
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        let logs = String::from_utf8_lossy(&logs);
        assert!(logs.contains("Could not select data file"));
        assert!(logs.contains("Could not store airspace source"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn stopped_driver_does_not_change_storage() {
        let directory = tempdir().expect("a temporary airspace directory");
        let state = command_state(AirspaceStorage::new(directory.path()));
        let app = airspace_app(
            state,
            DriverHandle::stopped(),
            Ok(selected_file("Local airspace.txt", POLYGON)),
        );

        let error = invoke_airspace(&app, "import_data_file")
            .expect_err("the stopped driver should reject activation");

        insta::assert_json_snapshot!(error, @r#"
        {
          "error": {
            "kind": "driverStopped",
            "sourceName": "Local airspace.txt"
          },
          "kind": "airspace"
        }
        "#);
        assert_eq!(
            AirspaceStorage::new(directory.path())
                .load()
                .unwrap()
                .sources
                .len(),
            0
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn concurrent_airspace_mutation_returns_busy() {
        for command in [
            "import_data_file",
            "remove_airspace",
            "set_airspace_enabled",
        ] {
            let directory = tempdir().expect("a temporary airspace directory");
            let state = command_state(AirspaceStorage::new(directory.path()));
            let mutation = state.mutation.clone();
            let _guard = mutation
                .try_lock()
                .expect("the test should own the mutation lock");
            let app = airspace_app(
                state,
                driver(AirspaceState::none_at_startup()),
                Ok(selected_file("Local airspace.txt", POLYGON)),
            );
            let args = json!({"sourceName": "Local airspace.txt", "enabled": false});
            let error = invoke_airspace_args(&app, command, args)
                .expect_err("a concurrent mutation should be rejected");
            let expected = json!({"kind":"busy"});
            let expected = if command == "import_data_file" {
                json!({"kind":"airspace", "error":expected})
            } else {
                expected
            };
            assert_eq!(error, expected);
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn remove_airspace_deletes_the_source_before_clearing_the_driver() {
        let directory = tempdir().expect("a temporary airspace directory");
        let storage = AirspaceStorage::new(directory.path());
        storage
            .import_airspace(POLYGON, "Local airspace.txt")
            .expect("the test source should be stored")
            .expect("the test source should parse");
        let initial_airspace = AirspaceState::at_startup(storage.load().unwrap());
        let state = command_state(storage);
        let handle = driver(initial_airspace);
        let app = airspace_app(state, handle.clone(), Ok(None));

        let response = invoke_airspace(&app, "remove_airspace")
            .expect("the stored airspace should be removed");

        assert_eq!(response, Value::Null);
        assert_eq!(
            handle
                .send(GetAirspaceSnapshot)
                .await
                .expect("active driver")
                .catalog
                .sources
                .len(),
            0
        );
        assert!(!directory.path().join("airspace.txt").exists());
        assert_eq!(
            AirspaceStorage::new(directory.path())
                .load()
                .unwrap()
                .sources
                .len(),
            0
        );
    }
    #[tokio::test(flavor = "multi_thread")]
    async fn airspace_import_replacement_and_removal_keep_other_sources() {
        use claims::assert_ok;
        let directory = assert_ok!(tempdir());
        let storage = AirspaceStorage::new(directory.path());
        let handle = driver(AirspaceState::default());
        let circle = include_bytes!("../../testdata/airspace/circle.txt");
        for (name, bytes) in [
            ("Local airspace.txt", POLYGON),
            ("Other.txt", POLYGON),
            ("Local airspace.txt", circle.as_slice()),
        ] {
            let app = airspace_app(
                command_state(storage.clone()),
                handle.clone(),
                Ok(selected_file(name, bytes)),
            );
            assert_ok!(invoke_airspace(&app, "import_data_file"));
        }
        let before = assert_ok!(handle.send(GetAirspaceSnapshot).await);
        assert_eq!(before.generation, 3);
        assert_eq!(before.catalog.sources.len(), 2);
        assert_eq!(assert_ok!(storage.load()), *before.catalog);
        assert_ne!(
            before.catalog.sources["Local airspace.txt"],
            before.catalog.sources["Other.txt"]
        );
        let app = airspace_app(command_state(storage.clone()), handle.clone(), Ok(None));
        assert_ok!(invoke_airspace(&app, "remove_airspace"));
        let after = assert_ok!(handle.send(GetAirspaceSnapshot).await);
        assert_eq!(after.generation, 4);
        assert_eq!(
            after.catalog.sources.keys().collect::<Vec<_>>(),
            vec!["Other.txt"]
        );
        assert_eq!(assert_ok!(storage.load()), *after.catalog);
        assert_eq!(before.catalog.sources.len(), 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn invalid_airspace_replacement_publishes_an_unavailable_source() {
        use claims::assert_ok;
        use updraft_core::AirspaceLoadError;
        let name = "Local airspace.txt";
        for (bytes, error) in [
            (PARSER_ERROR, AirspaceLoadError::ParseFailed),
            (GEOMETRY_ERROR, AirspaceLoadError::GeometryFailed),
        ] {
            let directory = assert_ok!(tempdir());
            let storage = AirspaceStorage::new(directory.path());
            assert_ok!(assert_ok!(storage.import_airspace(POLYGON, name)));
            assert_ok!(assert_ok!(storage.import_airspace(POLYGON, "Other.txt")));
            let original = assert_ok!(storage.load());
            let handle = driver(AirspaceState::at_startup(original.clone()));
            let app = airspace_app(
                command_state(storage.clone()),
                handle.clone(),
                Ok(selected_file(name, bytes)),
            );
            assert_eq!(
                assert_ok!(invoke_airspace(&app, "import_data_file")),
                json!({"selectionId":"0", "sourceName":name, "dataType":"airspace"})
            );
            let snapshot = assert_ok!(handle.send(GetAirspaceSnapshot).await);
            assert_eq!(snapshot.generation, 1);
            assert_eq!(
                snapshot.catalog.sources[name],
                AirspaceSource::Unavailable(error)
            );
            assert_eq!(
                snapshot.catalog.sources["Other.txt"],
                original.sources["Other.txt"]
            );
            assert_eq!(assert_ok!(storage.load()), *snapshot.catalog);
        }
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not parse stored airspace source"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn airspace_import_requires_a_display_filename() {
        use claims::{assert_err, assert_ok};
        let directory = assert_ok!(tempdir());
        let storage = AirspaceStorage::new(directory.path());
        for display_name in [None, Some(String::new())] {
            let app = airspace_app(
                command_state(storage.clone()),
                driver(AirspaceState::default()),
                Ok(Some(PickedFileBytes {
                    display_name,
                    bytes: POLYGON.to_vec(),
                })),
            );
            assert_eq!(
                assert_err!(invoke_airspace(&app, "import_data_file")),
                json!({"kind":"missingName"})
            );
        }
        assert_eq!(assert_ok!(storage.load()).sources.len(), 0);
    }
    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn failed_airspace_publication_keeps_stored_changes() {
        use crate::driver::tests::stop_after_next_input;
        use claims::{assert_err, assert_ok};
        use updraft_core::Core;

        let circle = include_bytes!("../../testdata/airspace/circle.txt");
        let name = "Local airspace.txt";
        for (command, installed) in [
            ("import_data_file", false),
            ("import_data_file", true),
            ("remove_airspace", true),
            ("set_airspace_enabled", true),
        ] {
            let directory = assert_ok!(tempdir());
            let storage = AirspaceStorage::new(directory.path());
            assert_ok!(assert_ok!(storage.import_airspace(POLYGON, "other.txt")));
            if installed {
                assert_ok!(assert_ok!(storage.import_airspace(POLYGON, name)));
            }
            let mut expected = assert_ok!(storage.load());
            let airspace = AirspaceState::at_startup(expected.clone());
            let core = Core::with_stored_state(
                SettingsSnapshot::default(),
                crate::test_support::example_aircraft(),
                updraft_core::Pilots::new_installation(updraft_core::PilotId(uuid::Uuid::nil())),
                airspace,
            );
            let app = airspace_app(
                command_state(storage.clone()),
                stop_after_next_input(core),
                Ok(selected_file(name, circle)),
            );
            let args = json!({"sourceName": name, "enabled": false});
            let error = assert_err!(invoke_airspace_args(&app, command, args));
            let expected_error = json!({"kind": "driverStopped", "sourceName": name});
            let expected_error = if command == "import_data_file" {
                json!({"kind":"airspace", "error":expected_error})
            } else {
                expected_error
            };
            assert_eq!(error, expected_error);
            if command == "remove_airspace" {
                expected.sources.remove(name);
            } else if command == "set_airspace_enabled" {
                expected
                    .sources
                    .insert(name.into(), AirspaceSource::Disabled);
            } else {
                let dataset = assert_ok!(updraft_airspace::AirspaceDataset::from_openair(circle));
                expected
                    .sources
                    .insert(name.into(), AirspaceSource::Active(Arc::new(dataset)));
            }
            assert_eq!(assert_ok!(storage.load()), expected);
        }
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        assert!(String::from_utf8_lossy(&logs).contains("Could not activate airspace catalog"));
    }
}
