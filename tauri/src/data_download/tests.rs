use super::*;
use crate::test_support::invoke;
use claims::{assert_err, assert_ok, assert_some};
use serde_json::{Value, json};
use std::fs::{self, FileTimes, OpenOptions};

#[test]
#[tracing_test::traced_test]
fn available_updates_use_cached_catalog_and_report_read_failures_through_ipc() {
    for (extension, command, kind) in [
        ("mbtiles", "get_enroute_basemap_updates", "basemap"),
        ("terrain", "get_enroute_terrain_updates", "terrain"),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("catalog.json");
        let relative = format!("Europe/Germany.{extension}");
        let catalog = json!({"maps":[{"path":relative,"size":10,"time":"20260908"}]});
        assert_ok!(fs::write(&path, serde_json::to_vec(&catalog).unwrap()));
        let installed = directory.path().join("enroute").join(&relative);
        assert_ok!(fs::create_dir_all(installed.parent().unwrap()));
        assert_ok!(fs::write(&installed, b"disabled"));
        assert_ok!(fs::write(
            installed.with_extension(format!("{extension}.disabled")),
            b""
        ));
        let file = assert_ok!(OpenOptions::new().write(true).open(&installed));
        assert_ok!(file.set_times(FileTimes::new().set_modified(std::time::UNIX_EPOCH)));
        let basemaps = assert_ok!(Basemaps::load(directory.path()));
        let terrain = assert_ok!(Terrain::load(directory.path()));
        let service = Arc::new(CatalogService::load(path));
        let app = tauri::test::mock_builder()
            .manage(service.clone())
            .manage(Arc::new(Mutex::new(basemaps)))
            .manage(Arc::new(Mutex::new(terrain)))
            .invoke_handler(tauri::generate_handler![
                get_enroute_basemap_updates,
                get_enroute_terrain_updates
            ])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let invoke = || invoke(&app, command, json!({}));
        let updates = assert_ok!(invoke());
        assert_eq!(updates, json!([relative]));
        service.set_error();
        assert_eq!(assert_ok!(invoke()), updates);
        assert_ok!(fs::remove_file(installed));
        let error = format!("Could not check {kind} updates");
        assert_eq!(assert_err!(invoke()), json!(error));
        // Tauri dispatches IPC commands outside the test span.
        assert!(tracing_test::internal::logs_with_scope_contain(
            module_path!().trim_end_matches("::tests"),
            &error
        ));
    }
}

#[test]
fn available_updates_need_a_catalog() {
    let directory = tempfile::tempdir().unwrap();
    let service = CatalogService::load(directory.path().join("catalog.json"));
    let app = tauri::test::mock_builder()
        .manage(Arc::new(service))
        .manage(Arc::new(Mutex::new(Basemaps::default())))
        .manage(Arc::new(Mutex::new(Terrain::default())))
        .invoke_handler(tauri::generate_handler![
            get_enroute_basemap_updates,
            get_enroute_terrain_updates
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .unwrap();
    for (command, error) in [
        (
            "get_enroute_basemap_updates",
            "Basemap catalog is unavailable",
        ),
        (
            "get_enroute_terrain_updates",
            "Terrain catalog is unavailable",
        ),
    ] {
        assert_eq!(assert_err!(invoke(&app, command, json!({}))), json!(error));
    }
}

#[tokio::test]
async fn download_command_adds_each_catalog_file_once() {
    let directory = tempfile::tempdir().unwrap();
    let cache = directory.path().join("catalog.json");
    let catalog = br#"{"maps":[{"path":"Europe/Germany.mbtiles","size":10,"time":"20260908"},{"path":"Europe/France.mbtiles","size":20,"time":"20260908"}]}"#;
    assert_ok!(fs::write(&cache, catalog));
    let downloads = DownloadCommands::default();
    let queue = downloads.queue.clone();
    let app = tauri::test::mock_builder()
        .manage(downloads)
        .manage(Arc::new(CatalogService::load(cache)))
        .invoke_handler(tauri::generate_handler![download_enroute_files])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .unwrap();
    let invoke = |command: &str, body| invoke(&app, command, body);
    // An active download keeps the command from starting a transfer.
    let attempt = {
        let mut queue = queue.lock().unwrap();
        queue.enqueue(assert_ok!(crate::enroute::parse_catalog(catalog)).remove(1));
        assert_some!(queue.start_next())
    };
    assert_eq!(attempt.path, "Europe/Germany.mbtiles");
    let body = json!({"paths":["Europe/France.mbtiles", "../unknown.mbtiles"]});
    assert_eq!(
        invoke("download_enroute_files", body),
        Err(json!("File is not in the Enroute catalog"))
    );
    assert_eq!(queue.lock().unwrap().subscribe().borrow().len(), 1);
    for _ in 0..2 {
        let body =
            json!({"paths":[attempt.path, "Europe/France.mbtiles", "Europe/France.mbtiles"]});
        assert_eq!(
            assert_ok!(invoke("download_enroute_files", body)),
            Value::Null
        );
    }
    let status = queue.lock().unwrap().subscribe();
    assert_eq!(status.borrow().len(), 2);
    assert_eq!(status.borrow()[1].path, "Europe/France.mbtiles");
}
