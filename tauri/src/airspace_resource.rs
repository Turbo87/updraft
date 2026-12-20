use crate::modes::Modes;
use serde_json::{Value, json};
use std::sync::Arc;
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, Manager};
use updraft_airspace::Airspace;
use updraft_core::{AirspaceSnapshot, AirspaceSource, GetAirspaceSnapshot};

/// Builds a `GeoJSON` response from the active airspace dataset.
pub async fn airspace_resource_response<R: tauri::Runtime>(app: AppHandle<R>) -> Response<Vec<u8>> {
    let handle = app.state::<Arc<Modes>>().normal().clone();
    let snapshot = match handle.send(GetAirspaceSnapshot).await {
        Ok(dataset) => dataset,
        Err(error) => {
            tracing::warn!(%error, "Could not serve airspace GeoJSON because the driver stopped");
            return Response::builder()
                .status(StatusCode::SERVICE_UNAVAILABLE)
                .body(Vec::new())
                .expect("the fixed unavailable response should be valid");
        }
    };
    let body = serde_json::to_vec(&airspace_geojson(&snapshot))
        .expect("canonical airspace should serialize as GeoJSON");
    Response::builder()
        .header(header::CONTENT_TYPE, "application/geo+json")
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .expect("the fixed GeoJSON response should be valid")
}

fn airspace_geojson(snapshot: &AirspaceSnapshot) -> Value {
    let mut features = Vec::new();
    for (source_index, (name, dataset)) in snapshot.catalog.sources.iter().enumerate() {
        let AirspaceSource::Active(dataset) = dataset else {
            continue;
        };
        for airspace in dataset.airspaces() {
            let feature = airspace_feature(snapshot.generation, source_index, name, airspace);
            features.push(feature);
        }
    }
    json!({ "type": "FeatureCollection", "features": features })
}

/// Converts an airspace to a GeoJSON feature with the ID `generation:source-index:record-id`.
///
/// `source_index` is the position of the source in the catalog, counted from 0. It includes
/// disabled and unavailable sources.
pub fn airspace_feature(
    generation: u64,
    source_index: usize,
    source_name: &str,
    airspace: &Airspace,
) -> Value {
    let mut feature = airspace.to_geojson();
    feature["id"] = json!(format!("{generation}:{source_index}:{}", airspace.id.0));
    feature["properties"]["id"] = feature["id"].clone();
    feature["properties"]["sourceName"] = json!(source_name);
    feature
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::DriverHandle;
    use crate::test_support::spawn_driver;
    use claims::assert_some_eq;
    use std::sync::Arc;
    use tauri::http::{StatusCode, header};
    use tauri::test::mock_app;
    use tracing_test::traced_test;
    use updraft_airspace::AirspaceDataset;
    use updraft_core::{AirspaceState, SettingsSnapshot};

    const POLYGON: &[u8] = include_bytes!("../../testdata/airspace/polygon.txt");
    fn driver(airspace: AirspaceState) -> DriverHandle {
        spawn_driver(SettingsSnapshot::default(), airspace)
    }

    #[test]
    fn wraps_airspaces_in_a_feature_collection() {
        let dataset = AirspaceDataset::from_openair(POLYGON).expect("a valid OpenAir fixture");

        let state = AirspaceState::at_startup(updraft_core::AirspaceCatalog {
            sources: std::collections::BTreeMap::from([(
                "airspace.txt".into(),
                AirspaceSource::Active(Arc::new(dataset.clone())),
            )]),
        });
        let geojson = airspace_geojson(&state.snapshot());
        let mut feature = dataset.airspaces()[0].to_geojson();
        feature["id"] = json!("0:0:0");
        feature["properties"]["id"] = json!("0:0:0");
        feature["properties"]["sourceName"] = json!("airspace.txt");

        assert_eq!(
            geojson,
            json!({
                "type": "FeatureCollection",
                "features": [feature],
            })
        );
    }

    #[test]
    fn duplicate_records_have_distinct_ids_and_keep_source_identity() {
        use std::collections::BTreeMap;
        use updraft_core::{AirspaceCatalog, AirspaceLoadError};
        let dataset = Arc::new(AirspaceDataset::from_openair(POLYGON).unwrap());
        let mut snapshot = AirspaceSnapshot {
            generation: 7,
            catalog: Arc::new(AirspaceCatalog {
                sources: BTreeMap::from([
                    ("a.txt".into(), AirspaceSource::Active(dataset.clone())),
                    (
                        "b.txt".into(),
                        AirspaceSource::Unavailable(AirspaceLoadError::ReadFailed),
                    ),
                    ("c.txt".into(), AirspaceSource::Active(dataset)),
                ]),
            }),
        };
        let value = airspace_geojson(&snapshot);
        assert_eq!(value["features"].as_array().unwrap().len(), 2);
        assert_eq!(value["features"][0]["id"], "7:0:0");
        assert_eq!(value["features"][1]["id"], "7:2:0");
        assert_eq!(value["features"][1]["properties"]["sourceName"], "c.txt");
        snapshot.generation = 8;
        assert_eq!(airspace_geojson(&snapshot)["features"][0]["id"], "8:0:0");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn inactive_airspace_returns_an_empty_collection_without_caching() {
        let handle = driver(AirspaceState::none_at_startup());
        let app = mock_app();
        app.manage(crate::test_support::modes(handle));

        let response = airspace_resource_response(app.handle().clone()).await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "application/geo+json"
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let body: Value =
            serde_json::from_slice(response.body()).expect("a valid GeoJSON response");
        insta::assert_json_snapshot!(body, @r#"
        {
          "features": [],
          "type": "FeatureCollection"
        }
        "#);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn replacement_request_receives_the_latest_dataset_snapshot() {
        let initial = Arc::new(
            AirspaceDataset::from_openair(POLYGON).expect("a valid initial OpenAir fixture"),
        );
        let handle = driver(AirspaceState::at_startup(updraft_core::AirspaceCatalog {
            sources: std::collections::BTreeMap::from([(
                "airspace.txt".into(),
                AirspaceSource::Active(initial),
            )]),
        }));
        let app = mock_app();
        app.manage(crate::test_support::modes(handle.clone()));
        let initial_response = airspace_resource_response(app.handle().clone()).await;

        let replacement = Arc::new(AirspaceDataset::default());
        handle
            .send(updraft_core::ReplaceAirspaceCatalog(Arc::new(
                updraft_core::AirspaceCatalog {
                    sources: std::collections::BTreeMap::from([(
                        "airspace.txt".into(),
                        AirspaceSource::Active(replacement),
                    )]),
                },
            )))
            .await
            .expect("the active driver should accept the replacement");
        let replacement_response = airspace_resource_response(app.handle().clone()).await;

        let initial_body: Value = serde_json::from_slice(initial_response.body())
            .expect("valid initial airspace GeoJSON");
        let replacement_body: Value = serde_json::from_slice(replacement_response.body())
            .expect("valid replacement airspace GeoJSON");
        assert_some_eq!(initial_body["features"].as_array().map(Vec::len), 1);
        assert_eq!(replacement_body["features"], json!([]));
    }

    #[tokio::test]
    #[traced_test]
    async fn stopped_driver_returns_service_unavailable() {
        let app = mock_app();
        app.manage(crate::test_support::modes(DriverHandle::stopped()));
        let response = airspace_resource_response(app.handle().clone()).await;

        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(logs_contain(
            "Could not serve airspace GeoJSON because the driver stopped"
        ));
    }
}
