use super::*;
use crate::data_import::{self, DataImportState};
use crate::driver::DriverHandle;
use crate::file_picker::{
    FileBytesPicker, FileBytesPickerError, FileBytesPickerFuture, FileBytesPickerState,
};
use crate::test_support::{invoke, spawn_driver};
use crate::waypoints::{commands::WaypointCommandState, storage::WaypointStorage};
use serde_json::{Value, json};
use tempfile::tempdir;
use updraft_core::{AirspaceSource, AirspaceState, SettingsSnapshot};

const POLYGON: &[u8] = include_bytes!("../../../testdata/airspace/polygon.txt");
const PARSER_ERROR: &[u8] = include_bytes!("../../../testdata/airspace/parser_error.txt");
const GEOMETRY_ERROR: &[u8] = b"AC D\nAL GND\nAH FL100\nDP 50:00:00 N 010:00:00 E\nDP 50:00:00 N 010:01:00 E\nDP 50:00:00 N 010:00:00 E\n";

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
    fn pick_file_bytes(&self, _: crate::file_picker::OnRead) -> FileBytesPickerFuture {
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
    let waypoints = WaypointCommandState::new(
        WaypointStorage::new(directory.path().into()),
        crate::terrain::Terrain::default().waypoint_elevations(),
    );
    tauri::test::mock_builder()
        .manage(state)
        .manage(DataImportState::default())
        .manage(waypoints)
        .manage(directory)
        .manage(crate::test_support::modes(handle))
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

    let response =
        invoke_airspace(&app, "import_data_file").expect("a valid OpenAir source should import");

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
    let AirspaceSource::Active(dataset) = &snapshot.catalog.sources["Local airspace.txt"] else {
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
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    let logs = String::from_utf8_lossy(&logs);
    assert!(logs.contains("Rejected an airspace import because another change is active"));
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

    let response =
        invoke_airspace(&app, "remove_airspace").expect("the stored airspace should be removed");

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
    let circle = include_bytes!("../../../testdata/airspace/circle.txt");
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

    let circle = include_bytes!("../../../testdata/airspace/circle.txt");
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
            updraft_core::TrafficRecords::default(),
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
