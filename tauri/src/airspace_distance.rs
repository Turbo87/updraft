use crate::modes::Modes;
use serde::Serialize;
use std::sync::Arc;
use updraft_airspace::AirspaceId;
use updraft_core::{AirspaceSource, GetAirspaceSnapshot};
use updraft_geo::LatLon;

/// The horizontal distance from a position to the boundary of one airspace.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AirspaceDistance {
    /// Whether the airspace contains the position.
    inside: bool,
    /// The distance to the closest boundary point in meters.
    distance_meters: f64,
}

/// Measures the horizontal distance from a position to the boundary of an airspace.
///
/// `id` is the GeoJSON ID of the airspace in the `airspace.geojson` resource.
/// Returns `None` if `id` does not identify an airspace of the current catalog
/// generation. Returns an error for coordinates outside the valid latitude and
/// longitude ranges, or when the driver stopped.
#[tauri::command]
pub async fn airspace_distance(
    id: String,
    latitude_degrees: f64,
    longitude_degrees: f64,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<Option<AirspaceDistance>, &'static str> {
    if !(-90. ..=90.).contains(&latitude_degrees) || !(-180. ..=180.).contains(&longitude_degrees) {
        return Err("Invalid position");
    }
    let position = LatLon::from_degrees(latitude_degrees, longitude_degrees);
    let snapshot = modes
        .normal()
        .send(GetAirspaceSnapshot)
        .await
        .map_err(|_| "Could not measure the airspace distance")?;
    let Some((source_index, airspace_id)) = parse_current_id(&id, snapshot.generation) else {
        return Ok(None);
    };
    let Some(AirspaceSource::Active(dataset)) = snapshot.catalog.sources.values().nth(source_index)
    else {
        return Ok(None);
    };
    Ok(dataset
        .boundary_distance(airspace_id, position)
        .map(|result| AirspaceDistance {
            inside: result.inside,
            distance_meters: result.closest.distance.as_meters(),
        }))
}

/// Splits a GeoJSON ID `generation:source-index:record-id` into the source
/// index and the airspace ID.
///
/// Returns `None` if the ID has another form or another generation.
fn parse_current_id(id: &str, generation: u64) -> Option<(usize, AirspaceId)> {
    let mut parts = id.split(':');
    let (Some(id_generation), Some(source_index), Some(record_id), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    (id_generation.parse::<u64>().ok()? == generation).then_some((
        source_index.parse().ok()?,
        AirspaceId(record_id.parse().ok()?),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{invoke, spawn_driver};
    use claims::{assert_err, assert_ok};
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use updraft_airspace::AirspaceDataset;
    use updraft_core::{AirspaceCatalog, AirspaceState, SettingsSnapshot};

    const POLYGON: &[u8] = include_bytes!("../../testdata/airspace/polygon.txt");

    fn dataset() -> AirspaceDataset {
        assert_ok!(AirspaceDataset::from_openair(POLYGON))
    }

    /// Builds an app with a disabled source before the active source, so the
    /// active source has the source index 1.
    fn app() -> tauri::App<tauri::test::MockRuntime> {
        let state = AirspaceState::at_startup(AirspaceCatalog {
            sources: BTreeMap::from([
                ("a.txt".into(), AirspaceSource::Disabled),
                ("b.txt".into(), AirspaceSource::Active(Arc::new(dataset()))),
            ]),
        });
        let driver = spawn_driver(SettingsSnapshot::default(), state);
        tauri::test::mock_builder()
            .manage(crate::test_support::modes(driver))
            .invoke_handler(tauri::generate_handler![airspace_distance])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build")
    }

    fn measure(
        app: &tauri::App<tauri::test::MockRuntime>,
        id: &str,
        latitude: f64,
        longitude: f64,
    ) -> Result<Value, Value> {
        let body = json!({ "id": id, "latitudeDegrees": latitude, "longitudeDegrees": longitude });
        invoke(app, "airspace_distance", body)
    }

    fn expected(latitude: f64, longitude: f64) -> Value {
        let position = LatLon::from_degrees(latitude, longitude);
        let dataset = dataset();
        let result = dataset.boundary_distance(AirspaceId(0), position);
        let result = result.expect("the fixture should have the airspace");
        json!({ "inside": result.inside, "distanceMeters": result.closest.distance.as_meters() })
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn measures_the_distance_to_an_airspace_outside() {
        let app = app();
        let response = assert_ok!(measure(&app, "0:1:0", 50.1, 10.));
        assert_eq!(response, expected(50.1, 10.));
        assert_eq!(response["inside"], false);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn measures_the_distance_to_an_airspace_that_contains_the_position() {
        let app = app();
        let response = assert_ok!(measure(&app, "0:1:0", 50.01, 10.01));
        assert_eq!(response, expected(50.01, 10.01));
        assert_eq!(response["inside"], true);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn returns_null_for_an_id_that_does_not_identify_a_current_airspace() {
        let app = app();
        for id in ["1:1:0", "0:0:0", "0:2:0", "0:1:1", "0:1", "0:1:x", ""] {
            assert_eq!(
                assert_ok!(measure(&app, id, 50.01, 10.01)),
                Value::Null,
                "{id}"
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn rejects_invalid_coordinates() {
        let app = app();
        assert_err!(measure(&app, "0:1:0", 91., 0.));
        assert_err!(measure(&app, "0:1:0", 0., -181.));
    }
}
