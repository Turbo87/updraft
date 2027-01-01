use claims::{assert_err, assert_none, assert_ok, assert_some, assert_some_eq};
use std::sync::Arc;
use updraft_geo::LatLon;
use updraft_units::{Length, MslAltitude};
use updraft_waypoint::{WaypointDataset, WaypointKind, terrain_replacement};

const HEADER: &str = "name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc\n";
const FIELD: &str = "Field,EDXX,DE,5000.000N,00600.000E,100m,2,90,800m,123.500,Notes\n";

#[test]
fn imports_valid_rows_and_retains_skipped_row_diagnostics() {
    let source = format!("{HEADER}{FIELD}Bad,,,invalid,00600.000E,0m,1\n{FIELD}");
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    assert_eq!(dataset.waypoints().len(), 2);
    assert_some_eq!(dataset.warnings()[0].line, 3);
    let point = &dataset.waypoints()[0];
    assert_eq!(point.name, "Field");
    assert_eq!(point.kind, WaypointKind::GrassAirfield);
    assert_eq!(point.position, LatLon::from_degrees(50.0, 6.0));
}

#[test]
fn rejects_invalid_headers_and_empty_results() {
    assert_err!(WaypointDataset::from_cup(b"wrong,header\n"));
    assert_err!(WaypointDataset::from_cup(HEADER.as_bytes()));
    let source = format!("{HEADER}Bad,,,invalid,00600.000E,0m,1\n");
    assert_err!(WaypointDataset::from_cup(source.as_bytes()));
}

#[test]
fn propagates_cup_parser_errors() {
    let source =
        format!("{HEADER}{FIELD}-----Related Tasks-----\nTask,Field\nOptions,NearDis=invalid\n");
    assert_err!(WaypointDataset::from_cup(source.as_bytes()));
}

#[test]
fn retains_waypoints_with_invalid_optional_fields() {
    let source = format!("{HEADER}{}", FIELD.replace(",90,", ",invalid,"));
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    assert_eq!(dataset.waypoints().len(), 1);
    assert_eq!(dataset.warnings().len(), 1);
}

#[test]
fn maps_elevation_to_mean_sea_level_meters() {
    let source = format!("{HEADER}{}", FIELD.replace("100m", "1000ft"));
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    let elevation = assert_some!(dataset.waypoints()[0].elevation).into_inner();
    assert_eq!(elevation.as_meters(), 304.8);
}

#[test]
fn retains_waypoints_without_a_valid_elevation() {
    for (elevation, warnings) in [("", 0), ("invalid", 1)] {
        let source = format!("{HEADER}{}", FIELD.replace("100m", elevation));
        let mut dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(source.as_bytes())));
        assert_eq!(dataset.warnings().len(), warnings);
        assert_none!(dataset.waypoints()[0].elevation);
        assert_none!(dataset.waypoints()[0].effective_elevation());

        let terrain = MslAltitude::new(Length::from_meters(5.));
        assert!(dataset.update_terrain(|_| Some(terrain)));
        assert_some_eq!(dataset.waypoints()[0].effective_elevation(), terrain);
    }
}

#[test]
fn maps_runway_dimensions_and_direction() {
    let source = format!("{HEADER}{FIELD}");
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    let point = &dataset.waypoints()[0];
    assert_some_eq!(point.runway_direction, 90);
    assert_some_eq!(point.runway_length, Length::from_meters(800.0));
    assert_none!(point.runway_width);
}

#[test]
fn maps_north_runway_directions() {
    let runway_direction = |direction_and_length: &str| {
        let source = format!("{HEADER}{}", FIELD.replace("90,800m", direction_and_length));
        let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
        assert_eq!(dataset.warnings(), []);
        dataset.waypoints()[0].runway_direction
    };

    assert_none!(runway_direction("0,0.0m"));
    assert_none!(runway_direction("0,"));
    assert_some_eq!(runway_direction("0,800m"), 0);
    assert_some_eq!(runway_direction("360,800m"), 360);
    assert_some_eq!(runway_direction("360,"), 360);
}

#[test]
fn retains_radio_frequency_text() {
    let source = format!("{HEADER}{FIELD}");
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    assert_eq!(dataset.waypoints()[0].frequency, "123.500");
}

#[test]
fn retains_multiline_notes() {
    let source = format!("{HEADER}{}", FIELD.replace("Notes", "\"First\nLast\""));
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    assert_eq!(dataset.waypoints()[0].notes, "First\nLast");
}

#[test]
fn skips_waypoints_with_overflowing_longitude_degrees() {
    let source = format!("{HEADER}{FIELD}Bad,,,5000.000N,99900.000E,0m,1\n");
    let dataset = assert_ok!(WaypointDataset::from_cup(source.as_bytes()));
    assert_eq!(dataset.waypoints().len(), 1);
    assert_eq!(dataset.waypoints()[0].name, "Field");
    assert_eq!(dataset.warnings().len(), 1);
    assert_some_eq!(dataset.warnings()[0].line, 3);
}

#[test]
fn terrain_replaces_a_missing_elevation_and_zero_below_high_terrain() {
    let replacement = |elevation: Option<f64>, terrain| {
        let elevation = elevation.map(|it| MslAltitude::new(Length::from_meters(it)));
        let terrain = MslAltitude::new(Length::from_meters(terrain));
        let replacement = terrain_replacement(elevation, terrain);
        replacement.map(|it| it.into_inner().as_meters())
    };
    assert_some_eq!(replacement(Some(0.), 1649.), 1649.);
    assert_some_eq!(replacement(Some(0.), 20.1), 20.1);
    assert_none!(replacement(Some(0.), 20.));
    assert_none!(replacement(Some(0.), -400.));
    assert_none!(replacement(Some(8.), 526.));
    assert_none!(replacement(Some(-4.), 30.));
    assert_some_eq!(replacement(None, 1649.), 1649.);
    assert_some_eq!(replacement(None, 5.), 5.);
    assert_some_eq!(replacement(None, -400.), -400.);
}

#[test]
fn terrain_update_changes_only_waypoints_with_an_unknown_elevation() {
    let unknown = FIELD.replace("100m", "0.0m");
    let source = format!("{HEADER}{FIELD}{unknown}");
    let mut dataset = Arc::new(assert_ok!(WaypointDataset::from_cup(source.as_bytes())));
    let imported = dataset.clone();
    let meters = |dataset: &WaypointDataset| {
        let waypoints = dataset.waypoints().iter();
        let elevations = waypoints.map(|it| {
            assert_some!(it.effective_elevation())
                .into_inner()
                .as_meters()
        });
        elevations.collect::<Vec<_>>()
    };
    let terrain = |meters| move |_| Some(MslAltitude::new(Length::from_meters(meters)));

    assert!(!dataset.update_terrain(|_| None));
    assert!(!dataset.update_terrain(terrain(20.)));
    assert!(Arc::ptr_eq(&dataset, &imported));
    assert_eq!(meters(&dataset), [100., 0.]);

    assert!(dataset.update_terrain(terrain(1649.)));
    assert_eq!(meters(&dataset), [100., 1649.]);
    assert_eq!(meters(&imported), [100., 0.]);
    assert_some_eq!(dataset.waypoints()[1].elevation, MslAltitude::ZERO);
    assert!(!dataset.update_terrain(terrain(1649.)));

    assert!(dataset.update_terrain(|_| None));
    assert_eq!(dataset, imported);
}
