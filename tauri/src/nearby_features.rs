use crate::airspace_resource::airspace_feature;
use crate::modes::Modes;
use crate::waypoints::resource::waypoint_feature;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;
use updraft_core::{
    AirspaceSnapshot, AirspaceSource, GetAirspaceSnapshot, GetWaypointSnapshot, WaypointSnapshot,
    WaypointSource,
};
use updraft_geo::{CheapRuler, LatLon};
use updraft_units::Length;

/// The airspaces and waypoints at a selected map position.
///
/// The features have the same IDs and properties as in the `airspace.geojson` and
/// `waypoints.geojson` resources.
#[derive(Debug, Serialize)]
pub struct NearbyFeatures {
    /// The airspaces that contain the position, in catalog order.
    airspaces: Vec<Value>,
    /// The waypoints within the search radius, closest first.
    waypoints: Vec<Value>,
}

/// Finds the airspaces that contain a position and the waypoints within a radius of it.
///
/// The radius does not apply to the airspaces. The query is horizontal only and ignores the
/// altitude limits. Returns an error for coordinates outside the valid latitude and longitude
/// ranges, or when the driver stopped.
#[tauri::command]
pub async fn nearby_features(
    latitude_degrees: f64,
    longitude_degrees: f64,
    waypoint_radius_meters: f64,
    modes: tauri::State<'_, Arc<Modes>>,
) -> Result<NearbyFeatures, &'static str> {
    if !(-90. ..=90.).contains(&latitude_degrees) || !(-180. ..=180.).contains(&longitude_degrees) {
        return Err("Invalid position");
    }
    let position = LatLon::from_degrees(latitude_degrees, longitude_degrees);
    let radius = Length::from_meters(waypoint_radius_meters);
    let driver = modes.normal();
    let airspace = driver.send(GetAirspaceSnapshot).await;
    let waypoints = driver.send(GetWaypointSnapshot).await;
    let (Ok(airspace), Ok(waypoints)) = (airspace, waypoints) else {
        return Err("Could not find the nearby features");
    };
    Ok(NearbyFeatures {
        airspaces: airspaces_at(&airspace, position),
        waypoints: waypoints_within(&waypoints, position, radius),
    })
}

fn airspaces_at(snapshot: &AirspaceSnapshot, position: LatLon) -> Vec<Value> {
    let mut features = Vec::new();
    for (source_index, (name, source)) in snapshot.catalog.sources.iter().enumerate() {
        let AirspaceSource::Active(dataset) = source else {
            continue;
        };
        for airspace in dataset.containing(position, |_| true) {
            let feature = airspace_feature(snapshot.generation, source_index, name, airspace);
            features.push(feature);
        }
    }
    features
}

fn waypoints_within(snapshot: &WaypointSnapshot, position: LatLon, radius: Length) -> Vec<Value> {
    let ruler = CheapRuler::new(position.latitude());
    let mut matches = Vec::new();
    for (source_index, (name, source)) in snapshot.catalog.sources.iter().enumerate() {
        let WaypointSource::Active(dataset) = source else {
            continue;
        };
        for (index, waypoint) in dataset.waypoints().iter().enumerate() {
            let distance = ruler.distance(position, waypoint.position);
            if distance <= radius {
                let generation = snapshot.generation;
                let feature = waypoint_feature(generation, source_index, name, index, waypoint);
                matches.push((distance.as_meters(), feature));
            }
        }
    }
    matches.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    matches.into_iter().map(|(_, feature)| feature).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{invoke, spawn_driver};
    use claims::{assert_err, assert_ok};
    use serde_json::json;
    use std::collections::BTreeMap;
    use updraft_airspace::AirspaceDataset;
    use updraft_core::{
        AirspaceCatalog, AirspaceState, ReplaceWaypointCatalog, SettingsSnapshot, WaypointCatalog,
    };
    use updraft_waypoint::WaypointDataset;

    /// A square from 50° N, 10° E to 50° 1' N, 10° 1' E.
    const POLYGON: &[u8] = include_bytes!("../../testdata/airspace/polygon.txt");

    /// Builds an app with a disabled source before the active sources, so the active sources
    /// have the source indexes 1 and 2.
    async fn app() -> tauri::App<tauri::test::MockRuntime> {
        let dataset = Arc::new(assert_ok!(AirspaceDataset::from_openair(POLYGON)));
        let state = AirspaceState::at_startup(AirspaceCatalog {
            sources: BTreeMap::from([
                ("a.txt".into(), AirspaceSource::Disabled),
                ("b.txt".into(), AirspaceSource::Active(dataset.clone())),
                ("c.txt".into(), AirspaceSource::Active(dataset)),
            ]),
        });
        let driver = spawn_driver(SettingsSnapshot::default(), state);

        // One minute of latitude is 1.85 km.
        let header = "name,code,country,lat,lon,elev,style\n";
        let b = format!(
            "{header}Far,,,5002.000N,01000.000E,0m,2\nMiddle,,,5000.500N,01000.000E,0m,2\n"
        );
        let c = format!("{header}Close,,,5000.100N,01000.000E,0m,2\n");
        let source = |cup: String| {
            WaypointSource::Active(Arc::new(assert_ok!(WaypointDataset::from_cup(
                cup.as_bytes()
            ))))
        };
        let catalog = WaypointCatalog {
            sources: BTreeMap::from([
                ("a.cup".into(), WaypointSource::Disabled),
                ("b.cup".into(), source(b)),
                ("c.cup".into(), source(c)),
            ]),
        };
        assert_ok!(driver.send(ReplaceWaypointCatalog(Arc::new(catalog))).await);

        tauri::test::mock_builder()
            .manage(crate::test_support::modes(driver))
            .invoke_handler(tauri::generate_handler![nearby_features])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build")
    }

    fn find(
        app: &tauri::App<tauri::test::MockRuntime>,
        latitude: f64,
        longitude: f64,
    ) -> Result<Value, Value> {
        let body = json!({
            "latitudeDegrees": latitude,
            "longitudeDegrees": longitude,
            "waypointRadiusMeters": 1000.,
        });
        invoke(app, "nearby_features", body)
    }

    fn ids(features: &Value) -> Vec<&str> {
        let features = features.as_array().expect("the features should be a list");
        let ids = features.iter().map(|feature| feature["id"].as_str());
        ids.map(|id| id.expect("the feature should have an ID"))
            .collect()
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn finds_airspaces_at_the_position_and_the_closest_waypoints_first() {
        let app = app().await;
        let response = assert_ok!(find(&app, 50.0001, 10.0001));
        assert_eq!(ids(&response["airspaces"]), ["0:1:0", "0:2:0"]);
        assert_eq!(ids(&response["waypoints"]), ["1:2:0", "1:1:1"]);
        assert_eq!(
            response["airspaces"][0]["properties"]["sourceName"],
            "b.txt"
        );
        assert_eq!(
            response["waypoints"][0]["properties"]["sourceName"],
            "c.cup"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn ignores_an_airspace_with_only_its_boundary_inside_the_radius() {
        let app = app().await;
        let response = assert_ok!(find(&app, 50.0001, 9.9999));
        assert_eq!(response["airspaces"], json!([]));
        assert_eq!(ids(&response["waypoints"]), ["1:2:0", "1:1:1"]);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn rejects_invalid_coordinates() {
        let app = app().await;
        for (latitude, longitude) in [(91., 0.), (0., -181.)] {
            assert_err!(find(&app, latitude, longitude));
        }
    }
}
