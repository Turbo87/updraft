use super::*;
use crate::driver::DriverHandle;
use crate::modes::{Modes, Overlay};
use crate::replay::profile::ReplayProfile;
use crate::terrain::tests::terrain_at_100_meters;
use crate::test_support;
use crate::{
    airspace_commands::AirspaceCommandState,
    airspace_storage::AirspaceStorage,
    data_import::{self, DataImportState},
    file_picker::{FileBytesPicker, FileBytesPickerFuture, FileBytesPickerState, PickedFileBytes},
};
use claims::{assert_err, assert_ok, assert_some};
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{Manager, test::MockRuntime};
use updraft_core::{
    AirspaceState, GetWaypointSnapshot, SettingsSnapshot, WaypointCatalog, WaypointSnapshot,
    WaypointSource,
};

const CUP: &[u8] = b"name,code,country,lat,lon,elev,style\nField,,,5000.000N,00600.000E,100m,2\n";

struct Picker(Mutex<Option<PickedFileBytes>>);
impl FileBytesPicker for Picker {
    fn pick_file_bytes(&self, _: crate::file_picker::OnRead) -> FileBytesPickerFuture {
        let selected = self.0.lock().unwrap().take();
        Box::pin(async move { Ok(selected) })
    }
}

fn driver() -> DriverHandle {
    test_support::spawn_driver(
        SettingsSnapshot::default(),
        AirspaceState::none_at_startup(),
    )
}

fn app(
    storage: WaypointStorage,
    selected: Option<&[u8]>,
    handle: DriverHandle,
) -> tauri::App<MockRuntime> {
    app_with_terrain(storage, selected, handle, &mut Terrain::default())
}

fn app_with_terrain(
    storage: WaypointStorage,
    selected: Option<&[u8]>,
    handle: DriverHandle,
    terrain: &mut Terrain,
) -> tauri::App<MockRuntime> {
    let picker: FileBytesPickerState =
        Box::new(Picker(Mutex::new(selected.map(|bytes| PickedFileBytes {
            display_name: Some("local.cup".into()),
            bytes: bytes.to_vec(),
        }))));
    let directory = tempfile::tempdir().unwrap();
    let airspace = AirspaceCommandState::new(AirspaceStorage::new(directory.path()));
    tauri::test::mock_builder()
        .manage(WaypointCommandState::new(
            storage,
            terrain.waypoint_elevations(),
        ))
        .manage(crate::test_support::modes(handle))
        .manage(DataImportState::default())
        .manage(airspace)
        .manage(directory)
        .manage(picker)
        .invoke_handler(tauri::generate_handler![
            data_import::select_data_file,
            data_import::import_data_file,
            remove_waypoints,
            set_waypoints_enabled
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .unwrap()
}

fn invoke(app: &tauri::App<MockRuntime>, command: &str, body: Value) -> Result<Value, Value> {
    let body = if command == "import_data_file" {
        let selected = invoke(app, "select_data_file", json!({}))?;
        json!({"selectionId":selected["selectionId"]})
    } else {
        body
    };
    test_support::invoke(app, command, body)
}

#[tokio::test(flavor = "multi_thread")]
async fn import_persists_and_activates_valid_rows_with_diagnostics() {
    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    let source = format!(
        "{}Bad,,,bad,00600.000E,0m,1\n",
        String::from_utf8_lossy(CUP)
    );
    let app = app(storage.clone(), Some(source.as_bytes()), driver());
    let response = assert_ok!(invoke(&app, "import_data_file", json!({})));
    assert_eq!(
        response,
        json!({"selectionId":"0", "sourceName":"local.cup", "dataType":"waypoints"})
    );
    let catalog = assert_ok!(
        app.state::<Arc<Modes>>()
            .normal()
            .send(GetWaypointCatalog)
            .await
    );
    let WaypointSource::Active(dataset) = &catalog.sources["local.cup"] else {
        panic!("an active source")
    };
    assert_eq!(dataset.warnings().len(), 1);
    assert_eq!(assert_ok!(storage.load()), *catalog);
}

#[tokio::test(flavor = "multi_thread")]
async fn cancellation_does_not_create_a_source() {
    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    let app = app(storage.clone(), None, driver());
    assert_eq!(
        assert_ok!(invoke(&app, "select_data_file", json!({}))),
        Value::Null
    );
    assert!(assert_ok!(storage.load()).sources.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
#[tracing_test::traced_test]
async fn invalid_replacement_publishes_an_unavailable_source() {
    use updraft_core::WaypointLoadError;

    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    assert_ok!(assert_ok!(storage.import("local.cup", CUP)));
    assert_ok!(assert_ok!(storage.import("other.cup", CUP)));
    let original = Arc::new(assert_ok!(storage.load()));
    let app = app(storage.clone(), Some(b"invalid"), driver());
    let handle = app.state::<Arc<Modes>>().normal().clone();
    assert_ok!(handle.send(ReplaceWaypointCatalog(original.clone())).await);
    assert_eq!(
        assert_ok!(invoke(&app, "import_data_file", json!({}))),
        json!({"selectionId":"0", "sourceName":"local.cup", "dataType":"waypoints"})
    );
    let catalog = assert_ok!(handle.send(GetWaypointCatalog).await);
    assert_eq!(
        catalog.sources["local.cup"],
        WaypointSource::Unavailable(WaypointLoadError::ParseFailed)
    );
    assert_eq!(catalog.sources["other.cup"], original.sources["other.cup"]);
    assert_eq!(assert_ok!(storage.load()), *catalog);
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    assert!(String::from_utf8_lossy(&logs).contains("Could not parse stored waypoint source"));
}

#[tokio::test(flavor = "multi_thread")]
async fn stopped_driver_does_not_change_storage() {
    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    let app = app(storage.clone(), Some(CUP), DriverHandle::stopped());
    assert_eq!(
        assert_err!(invoke(&app, "import_data_file", json!({}))),
        json!({"kind":"waypoints", "error":"driverStopped"})
    );
    assert!(assert_ok!(storage.load()).sources.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn removal_clears_only_the_selected_file() {
    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    assert_ok!(assert_ok!(storage.import("a.cup", CUP)));
    assert_ok!(assert_ok!(storage.import("b.cup", CUP)));
    let catalog = Arc::new(assert_ok!(storage.load()));
    let app = app(storage.clone(), None, driver());
    assert_ok!(
        app.state::<Arc<Modes>>()
            .normal()
            .send(ReplaceWaypointCatalog(catalog))
            .await
    );
    assert_ok!(invoke(
        &app,
        "remove_waypoints",
        json!({"sourceName":"a.cup"})
    ));
    let catalog = assert_ok!(
        app.state::<Arc<Modes>>()
            .normal()
            .send(GetWaypointCatalog)
            .await
    );
    assert_eq!(catalog.sources.keys().collect::<Vec<_>>(), ["b.cup"]);
    assert_eq!(assert_ok!(storage.load()), *catalog);
}

#[tokio::test(flavor = "multi_thread")]
#[tracing_test::traced_test]
async fn failed_removal_keeps_the_active_catalog() {
    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    assert_ok!(assert_ok!(storage.import("a.cup", CUP)));
    let catalog = Arc::new(assert_ok!(storage.load()));
    let app = app(storage.clone(), None, driver());
    assert_ok!(
        app.state::<Arc<Modes>>()
            .normal()
            .send(ReplaceWaypointCatalog(catalog.clone()))
            .await
    );
    assert_ok!(std::fs::remove_dir_all(dir.path().join("waypoints")));
    assert_eq!(
        assert_err!(invoke(
            &app,
            "remove_waypoints",
            json!({"sourceName":"a.cup"})
        )),
        json!("storageFailed")
    );
    assert_eq!(
        assert_ok!(
            app.state::<Arc<Modes>>()
                .normal()
                .send(GetWaypointCatalog)
                .await
        ),
        catalog
    );
    // Tauri runs IPC futures outside the test span.
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    assert!(String::from_utf8_lossy(&logs).contains("Could not remove waypoint source"));
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_waypoint_publication_keeps_stored_changes() {
    use crate::driver::tests::stop_after_next_input;
    use updraft_core::{Core, Timestamp};

    for (command, installed) in [
        ("import_data_file", false),
        ("import_data_file", true),
        ("remove_waypoints", true),
        ("set_waypoints_enabled", true),
    ] {
        let dir = assert_ok!(tempfile::tempdir());
        let storage = WaypointStorage::new(dir.path().to_owned());
        assert_ok!(assert_ok!(storage.import("other.cup", CUP)));
        if installed {
            assert_ok!(assert_ok!(storage.import("local.cup", CUP)));
        }
        let original = assert_ok!(storage.load());
        let mut core = Core::new(SettingsSnapshot::default());
        core.apply(
            ReplaceWaypointCatalog(Arc::new(original.clone())),
            Timestamp::from_millis(0),
        );
        let replacement = String::from_utf8_lossy(CUP).replace("Field", "Replacement");
        let app = app(
            storage.clone(),
            Some(replacement.as_bytes()),
            stop_after_next_input(core),
        );
        let args = json!({"sourceName": "local.cup", "enabled": false});
        let error = assert_err!(invoke(&app, command, args));
        let expected = if command == "import_data_file" {
            json!({"kind":"waypoints", "error":"driverStopped"})
        } else {
            json!("driverStopped")
        };
        assert_eq!(error, expected);
        let catalog = assert_ok!(storage.load());
        assert_eq!(catalog.sources["other.cup"], original.sources["other.cup"]);
        if command == "remove_waypoints" {
            assert_eq!(catalog.sources.keys().collect::<Vec<_>>(), ["other.cup"]);
        } else if command == "set_waypoints_enabled" {
            assert_eq!(catalog.sources["local.cup"], WaypointSource::Disabled);
        } else {
            assert_eq!(catalog.sources.len(), 2);
            let WaypointSource::Active(dataset) = &catalog.sources["local.cup"] else {
                panic!("an active source")
            };
            assert_eq!(dataset.waypoints()[0].name, "Replacement");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn activation_persists_and_refreshes_waypoint_resources() {
    use crate::waypoints::{arrival_resource::ArrivalResource, resource::waypoint_geojson};
    use updraft_core::{GetGlideSnapshot, WaypointSourceStatus};
    use updraft_geo::BoundingBox;
    use updraft_units::Angle;

    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    for name in ["local.cup", "other.cup"] {
        assert_ok!(assert_ok!(storage.import(name, CUP)));
    }
    let handle = driver();
    let catalog = Arc::new(assert_ok!(storage.load()));
    assert_ok!(handle.send(ReplaceWaypointCatalog(catalog)).await);
    let bounds = BoundingBox::new(
        Angle::from_degrees(49.),
        Angle::from_degrees(51.),
        Angle::from_degrees(5.),
        Angle::from_degrees(7.),
    );
    for (generation, enabled) in [(2, false), (3, true)] {
        let app = app(storage.clone(), None, handle.clone());
        let args = json!({"sourceName": "local.cup", "enabled": enabled});
        assert_eq!(
            assert_ok!(invoke(&app, "set_waypoints_enabled", args)),
            Value::Null
        );
        let snapshot = assert_ok!(handle.send(GetGlideSnapshot).await);
        assert_eq!(snapshot.waypoints.generation, generation);
        assert_eq!(
            *snapshot.waypoints.catalog,
            assert_ok!(WaypointStorage::new(dir.path().to_owned()).load())
        );
        let status = &snapshot.waypoints.catalog.status(generation).sources[0];
        if enabled {
            std::assert_matches!(status, WaypointSourceStatus::Active { .. });
        } else {
            assert_eq!(
                status,
                &WaypointSourceStatus::Disabled {
                    source_name: "local.cup".into()
                }
            );
        }
        let resource = assert_ok!(ArrivalResource::calculate(&snapshot, bounds));
        let arrivals: Value = assert_ok!(serde_json::from_slice(&resource.body));
        let waypoints = waypoint_geojson(generation, &snapshot.waypoints.catalog);
        let expected = if enabled {
            vec![format!("{generation}:0:0"), format!("{generation}:1:0")]
        } else {
            vec![format!("{generation}:1:0")]
        };
        for resource in [waypoints, arrivals] {
            let ids: Vec<_> = resource["features"]
                .as_array()
                .unwrap()
                .iter()
                .map(|feature| feature["id"].as_str().unwrap())
                .collect();
            assert_eq!(ids, expected);
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn activation_rejects_unknown_sources_and_concurrent_mutations() {
    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    let args = json!({"sourceName": "missing.cup", "enabled": false});
    let test_app = app(storage.clone(), None, driver());
    assert_eq!(
        assert_err!(invoke(&test_app, "set_waypoints_enabled", args.clone())),
        json!("notFound")
    );
    assert!(assert_ok!(storage.load()).sources.is_empty());
    for command in [
        "import_data_file",
        "remove_waypoints",
        "set_waypoints_enabled",
    ] {
        let test_app = app(storage.clone(), Some(CUP), driver());
        let state = test_app.state::<WaypointCommandState>();
        let _guard = assert_ok!(state.mutation.try_lock());
        let expected = if command == "import_data_file" {
            json!({"kind":"waypoints", "error":"busy"})
        } else {
            json!("busy")
        };
        assert_eq!(
            assert_err!(invoke(&test_app, command, args.clone())),
            expected
        );
    }
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    let logs = String::from_utf8_lossy(&logs);
    assert!(logs.contains("Rejected a waypoint import because another change is active"));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
#[tracing_test::traced_test]
async fn failed_activation_save_keeps_confirmed_state() {
    use std::fs::{Permissions, set_permissions};
    use std::os::unix::fs::PermissionsExt;
    use updraft_core::GetWaypointSnapshot;

    let dir = assert_ok!(tempfile::tempdir());
    let storage = WaypointStorage::new(dir.path().to_owned());
    assert_ok!(assert_ok!(storage.import("local.cup", CUP)));
    for enabled in [false, true] {
        assert_ok!(storage.set_enabled("local.cup", !enabled));
        let original = Arc::new(assert_ok!(storage.load()));
        let handle = driver();
        assert_ok!(handle.send(ReplaceWaypointCatalog(original.clone())).await);
        let app = app(storage.clone(), None, handle.clone());
        let path = dir.path().join("waypoints");
        assert_ok!(set_permissions(&path, Permissions::from_mode(0o500)));
        let args = json!({"sourceName": "local.cup", "enabled": enabled});
        let result = invoke(&app, "set_waypoints_enabled", args);
        assert_ok!(set_permissions(&path, Permissions::from_mode(0o700)));
        assert_eq!(assert_err!(result), json!("storageFailed"));
        let snapshot = assert_ok!(handle.send(GetWaypointSnapshot).await);
        assert_eq!(snapshot.generation, 1);
        assert_eq!(snapshot.catalog, original);
        assert_eq!(assert_ok!(storage.load()), *original);
    }
    let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
    assert!(String::from_utf8_lossy(&logs).contains("Could not persist waypoint activation"));
}

/// Returns the elevations of the waypoints for the arrival heights, in meters.
fn elevations(catalog: &WaypointCatalog) -> Vec<f64> {
    let mut elevations = Vec::new();
    for source in catalog.sources.values() {
        if let WaypointSource::Active(dataset) = source {
            let waypoints = dataset.waypoints().iter();
            elevations.extend(waypoints.map(|it| {
                assert_some!(it.effective_elevation())
                    .into_inner()
                    .as_meters()
            }));
        }
    }
    elevations
}

#[tokio::test(flavor = "multi_thread")]
async fn commands_replace_an_unknown_elevation_with_the_terrain() {
    let dir = assert_ok!(tempfile::tempdir());
    let mut terrain = terrain_at_100_meters(dir.path());
    let storage = WaypointStorage::new(dir.path().to_owned());
    let unknown = String::from_utf8_lossy(CUP).replace("100m", "0.0m");
    let app = app_with_terrain(storage, Some(unknown.as_bytes()), driver(), &mut terrain);
    let catalog = async || {
        let modes = app.state::<Arc<Modes>>().inner().clone();
        assert_ok!(modes.normal().send(GetWaypointCatalog).await)
    };

    assert_ok!(invoke(&app, "import_data_file", json!({})));
    assert_eq!(elevations(&*catalog().await), [100.]);

    for (enabled, expected) in [(false, vec![]), (true, vec![100.])] {
        let args = json!({"sourceName": "local.cup", "enabled": enabled});
        assert_ok!(invoke(&app, "set_waypoints_enabled", args));
        assert_eq!(elevations(&*catalog().await), expected);
    }
}

/// Waits until the only waypoint has this elevation in meters.
async fn snapshot_with_elevation(driver: &DriverHandle, meters: f64) -> WaypointSnapshot {
    let updated = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let snapshot = assert_ok!(driver.send(GetWaypointSnapshot).await);
            if elevations(&snapshot.catalog) == [meters] {
                break snapshot;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    });
    assert_ok!(updated.await)
}

#[tokio::test(flavor = "multi_thread")]
async fn waypoints_of_all_modes_follow_the_terrain_files() {
    let dir = assert_ok!(tempfile::tempdir());
    let terrain = Arc::new(Mutex::new(terrain_at_100_meters(dir.path())));
    let storage = WaypointStorage::new(dir.path().to_owned());
    let unknown = String::from_utf8_lossy(CUP).replace("100m", "0.0m");
    assert_ok!(assert_ok!(storage.import("a.cup", unknown.as_bytes())));
    let modes = crate::test_support::modes(driver());
    let app = tauri::test::mock_app();
    app.manage(terrain.clone());
    assert_ok!(tokio::task::block_in_place(|| {
        set_up(&app, dir.path(), modes.clone())
    }));
    let normal = modes.normal();
    let snapshot = snapshot_with_elevation(normal, 100.).await;

    let replay = driver();
    for _ in 0..snapshot.generation {
        let copy = ReplaceWaypointCatalog(snapshot.catalog.clone());
        assert_ok!(replay.send(copy).await);
    }
    modes.show(Overlay::new(replay.clone(), ReplayProfile::default()));
    for (enabled, expected) in [(false, 0.), (true, 100.)] {
        let name = "enroute/Europe/a.terrain";
        assert_ok!(terrain.lock().unwrap().set_enabled(name, enabled));
        let in_normal = snapshot_with_elevation(normal, expected).await;
        let in_replay = snapshot_with_elevation(&replay, expected).await;
        assert_eq!(in_normal.generation, in_replay.generation);
    }

    // The task must release the setup while it waits, or all changes of the setup would hang.
    let setup = tokio::time::timeout(Duration::from_secs(5), modes.lock_setup());
    assert!(setup.await.is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn terrain_change_without_an_effect_keeps_the_waypoint_ids() {
    let dir = assert_ok!(tempfile::tempdir());
    let mut terrain = terrain_at_100_meters(dir.path());
    let storage = WaypointStorage::new(dir.path().to_owned());
    assert_ok!(assert_ok!(storage.import("a.cup", CUP)));
    let modes = crate::test_support::modes(driver());
    let catalog = Arc::new(assert_ok!(storage.load()));
    let input = ReplaceWaypointCatalog(catalog);
    assert_ok!(modes.normal().send(input).await);

    let elevations = terrain.waypoint_elevations();
    let follow = tokio::spawn(follow_terrain(elevations, modes.clone()));
    assert_ok!(terrain.set_enabled("enroute/Europe/a.terrain", false));
    // The task handles the last change before it ends.
    drop(terrain);

    let ended = tokio::time::timeout(Duration::from_secs(5), follow).await;
    assert_ok!(assert_ok!(ended));
    let snapshot = assert_ok!(modes.normal().send(GetWaypointSnapshot).await);
    assert_eq!(snapshot.generation, 1);
}
