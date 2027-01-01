use crate::modes::Modes;
use serde_json::{Value, json};
use std::sync::Arc;
use tauri::{
    Manager,
    http::{Response, StatusCode},
};
use updraft_core::{GetWaypointSnapshot, WaypointCatalog, WaypointSource};
use updraft_waypoint::Waypoint;

pub async fn waypoint_resource_response<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
) -> Response<Vec<u8>> {
    let handle = app.state::<Arc<Modes>>().normal().clone();
    let snapshot = match handle.send(GetWaypointSnapshot).await {
        Ok(snapshot) => snapshot,
        Err(error) => {
            tracing::warn!(%error, "Could not serve waypoint GeoJSON because the driver stopped");
            return Response::builder()
                .status(StatusCode::SERVICE_UNAVAILABLE)
                .body(Vec::new())
                .unwrap();
        }
    };
    let body = waypoint_geojson(snapshot.generation, &snapshot.catalog);
    Response::builder()
        .header("content-type", "application/geo+json")
        .header("cache-control", "no-store")
        .body(serde_json::to_vec(&body).expect("GeoJSON values serialize"))
        .unwrap()
}

pub fn waypoint_geojson(generation: u64, catalog: &WaypointCatalog) -> Value {
    let mut features = Vec::new();
    for (source_index, (name, dataset)) in catalog.sources.iter().enumerate() {
        let WaypointSource::Active(dataset) = dataset else {
            continue;
        };
        for (index, point) in dataset.waypoints().iter().enumerate() {
            let feature = waypoint_feature(generation, source_index, name, index, point);
            features.push(feature);
        }
    }
    json!({"type":"FeatureCollection", "features":features})
}

/// Converts a waypoint to a GeoJSON feature with the ID `generation:source-index:index`.
///
/// `source_index` is the position of the source in the catalog, counted from 0. It includes
/// disabled and unavailable sources. `index` is the position of the waypoint in its dataset,
/// counted from 0.
///
/// `elevationMeters` is the elevation from the file. It is absent when the file has no valid
/// elevation. `terrainElevationMeters` is only present when it replaces this elevation.
///
/// `imageCount` is the number of images, and is absent without images. The
/// [image resource](super::image_resource) serves them.
pub fn waypoint_feature(
    generation: u64,
    source_index: usize,
    source_name: &str,
    index: usize,
    point: &Waypoint,
) -> Value {
    let id = format!("{generation}:{source_index}:{index}");
    let mut properties = json!({
        "id": id, "sourceName": source_name, "name": point.name,
        "kind": point.kind as u8,
        "frequency": point.frequency, "notes": point.notes,
    });
    if let Some(elevation) = point.elevation {
        properties["elevationMeters"] = json!(elevation.into_inner().as_meters());
    }
    if let Some(elevation) = point.terrain_elevation {
        properties["terrainElevationMeters"] = json!(elevation.into_inner().as_meters());
    }
    if let Some(direction) = point.runway_direction {
        properties["runwayDirection"] = json!(direction);
    }
    if let Some(length) = point.runway_length {
        properties["runwayLengthMeters"] = json!(length.as_meters());
    }
    if let Some(width) = point.runway_width {
        properties["runwayWidthMeters"] = json!(width.as_meters());
    }
    if !point.images.is_empty() {
        properties["imageCount"] = json!(point.images.len());
    }
    json!({"type":"Feature", "id":id, "properties":properties,
        "geometry":{"type":"Point", "coordinates":point.position.to_geojson_coordinate()}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::DriverHandle;
    use claims::assert_ok;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use updraft_units::{Length, MslAltitude};
    use updraft_waypoint::WaypointDataset;

    #[test]
    fn projection_keeps_source_identity_and_waypoint_details() {
        let bytes = b"name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\nField,,,5000.000N,00600.000E,100m,2,90,800m,123.500,Notes\n";
        let dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(bytes)));
        let catalog = WaypointCatalog {
            sources: BTreeMap::from([
                ("a.cup".into(), WaypointSource::Active(dataset.clone())),
                ("b.cup".into(), WaypointSource::Active(dataset)),
            ]),
        };
        let value = waypoint_geojson(7, &catalog);
        assert_eq!(value["features"][0]["id"], "7:0:0");
        assert_eq!(value["features"][1]["id"], "7:1:0");
        insta::assert_json_snapshot!(value["features"][0]["properties"]);
        assert_eq!(waypoint_geojson(8, &catalog)["features"][0]["id"], "8:0:0");
    }

    #[test]
    fn feature_has_the_terrain_elevation_beside_the_one_from_the_file() {
        let bytes = b"name,code,country,lat,lon,elev,style\nField,,,5000.000N,00600.000E,0.0m,2\n";
        let mut dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(bytes)));
        let properties = |dataset: &WaypointDataset| {
            waypoint_feature(1, 0, "a.cup", 0, &dataset.waypoints()[0])["properties"].clone()
        };
        assert_eq!(properties(&dataset)["elevationMeters"], 0.);
        assert_eq!(properties(&dataset)["terrainElevationMeters"], Value::Null);

        let terrain = MslAltitude::new(Length::from_meters(1649.));
        assert!(dataset.update_terrain(|_| Some(terrain)));

        assert_eq!(properties(&dataset)["elevationMeters"], 0.);
        assert_eq!(properties(&dataset)["terrainElevationMeters"], 1649.);
    }

    #[test]
    fn feature_has_no_elevation_when_the_file_has_none() {
        let bytes = b"name,code,country,lat,lon,elev,style\nField,,,5000.000N,00600.000E,,2\n";
        let dataset = assert_ok!(WaypointDataset::from_cup(bytes));
        let feature = waypoint_feature(1, 0, "a.cup", 0, &dataset.waypoints()[0]);
        assert_eq!(feature["properties"].get("elevationMeters"), None);
    }

    #[test]
    fn feature_has_the_number_of_images_only_with_images() {
        let bytes = b"name,code,country,lat,lon,elev,style\nField,,,5000.000N,00600.000E,100m,2\n";
        let dataset = assert_ok!(WaypointDataset::from_cup(bytes));
        let mut point = dataset.waypoints()[0].clone();
        let properties =
            |point: &Waypoint| waypoint_feature(1, 0, "a.cupx", 0, point)["properties"].clone();
        assert_eq!(properties(&point).get("imageCount"), None);
        point.images = vec!["a.jpg".into(), "b.jpg".into()];
        assert_eq!(properties(&point)["imageCount"], 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn resource_uses_current_core_generation_and_disables_caching() {
        use crate::test_support::spawn_driver;
        use updraft_core::{AirspaceState, ReplaceWaypointCatalog, SettingsSnapshot};
        let handle = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let app = tauri::test::mock_app();
        app.manage(crate::test_support::modes(handle.clone()));
        let response = waypoint_resource_response(app.handle().clone()).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert_eq!(response.headers()["content-type"], "application/geo+json");
        assert_eq!(
            assert_ok!(serde_json::from_slice::<Value>(response.body()))["features"],
            json!([])
        );
        let bytes = b"name,code,country,lat,lon,elev,style\nField,,,5000.000N,00600.000E,100m,2\n";
        let dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(bytes)));
        let catalog = Arc::new(WaypointCatalog {
            sources: BTreeMap::from([("a.cup".into(), WaypointSource::Active(dataset))]),
        });
        assert_ok!(handle.send(ReplaceWaypointCatalog(catalog)).await);
        let response = waypoint_resource_response(app.handle().clone()).await;
        assert_eq!(
            assert_ok!(serde_json::from_slice::<Value>(response.body()))["features"][0]["id"],
            "1:0:0"
        );
    }

    #[tokio::test]
    #[tracing_test::traced_test]
    async fn stopped_driver_returns_a_resource_error() {
        let app = tauri::test::mock_app();
        app.manage(crate::test_support::modes(DriverHandle::stopped()));
        assert_eq!(
            waypoint_resource_response(app.handle().clone())
                .await
                .status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert!(logs_contain(
            "Could not serve waypoint GeoJSON because the driver stopped"
        ));
    }
}
