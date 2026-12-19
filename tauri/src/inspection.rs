use crate::{modes::CommandMode, terrain::Terrain};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use updraft_core::{GetGlideSnapshot, PositionGlide};
use updraft_geo::LatLon;
use updraft_units::Length;

/// Terrain and glide values at a selected map position.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionInspection {
    /// The terrain elevation in meters MSL, or `None` without active terrain at the position.
    terrain_elevation_meters: Option<f64>,
    /// The glide values, or `None` without a terrain elevation, a GPS position, or a fused altitude.
    glide: Option<PositionGlide>,
}

/// Samples the terrain at a position and calculates the glide from the current ownship state.
///
/// A terrain read failure gives no terrain elevation. Returns an error for
/// coordinates outside the valid latitude and longitude ranges, or when the
/// driver stopped.
#[tauri::command]
pub async fn inspect_position(
    latitude_degrees: f64,
    longitude_degrees: f64,
    mode: CommandMode,
    terrain: tauri::State<'_, Arc<Mutex<Terrain>>>,
) -> Result<PositionInspection, &'static str> {
    if !(-90. ..=90.).contains(&latitude_degrees) || !(-180. ..=180.).contains(&longitude_degrees) {
        return Err("Invalid position");
    }
    let position = LatLon::from_degrees(latitude_degrees, longitude_degrees);
    let terrain = terrain.inner().clone();
    let elevation = tauri::async_runtime::spawn_blocking(move || {
        terrain
            .lock()
            .expect("terrain access should not panic")
            .elevation(position)
    })
    .await
    .unwrap_or_else(|error| Err(error.into()));
    let terrain_elevation_meters = elevation.unwrap_or_else(|error| {
        tracing::warn!(%error, "Could not sample the terrain at the inspected position");
        None
    });
    let snapshot = mode
        .driver
        .send(GetGlideSnapshot)
        .await
        .map_err(|_| "Could not inspect the position")?;
    let glide = terrain_elevation_meters
        .and_then(|meters| snapshot.glide_at_position(position, Length::from_meters(meters)));
    Ok(PositionInspection {
        terrain_elevation_meters,
        glide,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::DriverHandle;
    use crate::terrain::tests::{elevation_webp, write_terrain};
    use crate::test_support::{invoke, spawn_driver};
    use claims::{assert_err, assert_ok, assert_some};
    use serde_json::json;
    use updraft_core::{AirspaceState, Fix, InternalGps, SettingsSnapshot};
    use updraft_units::EllipsoidAltitude;

    fn app(terrain: Terrain) -> (tauri::App<tauri::test::MockRuntime>, DriverHandle) {
        let driver = spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        );
        let app = tauri::test::mock_builder()
            .manage(crate::test_support::modes(driver.clone()))
            .manage(Arc::new(Mutex::new(terrain)))
            .invoke_handler(tauri::generate_handler![inspect_position])
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .expect("the IPC test app should build");
        (app, driver)
    }

    async fn send_fix(driver: &DriverHandle) {
        let fix = Fix {
            position: updraft_geo::LatLon::from_degrees(40., 6.),
            altitude_ellipsoid: Some(EllipsoidAltitude::new(Length::from_meters(1000.))),
            track: None,
            ground_speed: None,
            fix_time: None,
        };
        assert_ok!(driver.send(InternalGps::new(fix)).await);
    }

    const POSITION: (f64, f64) = (40., 6.1);

    fn inspect(app: &tauri::App<tauri::test::MockRuntime>) -> serde_json::Value {
        let (latitude, longitude) = POSITION;
        let body = json!({ "latitudeDegrees": latitude, "longitudeDegrees": longitude });
        assert_ok!(invoke(app, "inspect_position", body))
    }

    /// Rounds the floats to 6 decimals, because the trigonometry of the
    /// distance can differ in the last digit between platforms.
    fn rounded(value: serde_json::Value) -> serde_json::Value {
        use serde_json::Value;
        match value {
            Value::Number(number) if number.is_f64() => {
                let number = assert_some!(number.as_f64());
                json!((number * 1e6).round() / 1e6)
            }
            Value::Array(values) => values.into_iter().map(rounded).collect(),
            Value::Object(entries) => entries
                .into_iter()
                .map(|(key, value)| (key, rounded(value)))
                .collect(),
            value => value,
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn returns_the_terrain_elevation_and_the_glide_values() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = directory.path().join("enroute/Europe/a.terrain");
        assert_ok!(std::fs::create_dir_all(assert_some!(path.parent())));
        write_terrain(&path, &[(0, 0, 0, &elevation_webp(100))]);
        let (app, driver) = app(assert_ok!(Terrain::load(directory.path())));

        let expected = json!({ "terrainElevationMeters": 100., "glide": null });
        assert_eq!(inspect(&app), expected);

        send_fix(&driver).await;
        insta::assert_json_snapshot!(rounded(inspect(&app)));
    }

    #[tokio::test(flavor = "multi_thread")]
    #[tracing_test::traced_test]
    async fn has_no_values_after_a_terrain_read_failure() {
        let directory = assert_ok!(tempfile::tempdir());
        let path = directory.path().join("enroute/Europe/a.terrain");
        assert_ok!(std::fs::create_dir_all(assert_some!(path.parent())));
        write_terrain(&path, &[(0, 0, 0, &elevation_webp(100))]);
        let (app, driver) = app(assert_ok!(Terrain::load(directory.path())));
        let connection = assert_ok!(rusqlite::Connection::open(&path));
        let broken = b"broken".as_slice();
        assert_ok!(connection.execute("UPDATE tiles SET tile_data = ?1", [broken]));
        send_fix(&driver).await;
        let expected = json!({ "terrainElevationMeters": null, "glide": null });
        assert_eq!(inspect(&app), expected);
        let logs = tracing_test::internal::global_buf().lock().unwrap().clone();
        let logs = String::from_utf8_lossy(&logs);
        assert!(logs.contains("Could not sample the terrain at the inspected position"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn has_no_values_without_terrain() {
        let (app, driver) = app(Terrain::default());
        send_fix(&driver).await;
        let expected = json!({ "terrainElevationMeters": null, "glide": null });
        assert_eq!(inspect(&app), expected);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn rejects_invalid_coordinates() {
        let (app, _driver) = app(Terrain::default());
        for (latitude, longitude) in [
            (json!(91), json!(0)),
            (json!(0), json!(-181)),
            (json!("0"), json!(0)),
        ] {
            let body = json!({ "latitudeDegrees": latitude, "longitudeDegrees": longitude });
            assert_err!(invoke(&app, "inspect_position", body));
        }
    }
}
