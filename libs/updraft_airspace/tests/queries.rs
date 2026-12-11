use approx::assert_abs_diff_eq;
use claims::{assert_none, assert_ok, assert_some};
use updraft_airspace::{Airspace, AirspaceClass, AirspaceDataset, AirspaceId};
use updraft_geo::{CheapRuler, LatLon};
use updraft_units::Length;

const AIRSPACES: &str = "\
AC D
AN Outer
AL GND
AH 5000 FT
DP 50:00:00 N 010:00:00 E
DP 50:00:00 N 010:10:00 E
DP 50:10:00 N 010:10:00 E
DP 50:10:00 N 010:00:00 E
AC C
AN Inner
AL GND
AH 5000 FT
DP 50:02:00 N 010:02:00 E
DP 50:02:00 N 010:04:00 E
DP 50:04:00 N 010:04:00 E
DP 50:04:00 N 010:02:00 E
AC E
AN Triangle
AL GND
AH 5000 FT
DP 49:00:00 N 010:00:00 E
DP 49:00:00 N 010:10:00 E
DP 49:10:00 N 010:00:00 E
AC E
AN Antimeridian
AL GND
AH 5000 FT
DP 10:00:00 N 179:55:00 E
DP 10:00:00 N 179:55:00 W
DP 10:10:00 N 179:55:00 W
DP 10:10:00 N 179:55:00 E
";

fn dataset() -> AirspaceDataset {
    assert_ok!(AirspaceDataset::from_openair(AIRSPACES.as_bytes()))
}

fn names<'a>(airspaces: impl Iterator<Item = &'a Airspace>) -> Vec<&'a str> {
    airspaces
        .map(|airspace| airspace.name.as_deref().unwrap())
        .collect()
}

fn any(_: &Airspace) -> bool {
    true
}

#[test]
fn containing_lists_the_airspaces_that_contain_the_position() {
    let dataset = dataset();
    let inside_both = LatLon::from_degrees(50.05, 10.05);
    assert_eq!(
        names(dataset.containing(inside_both, any)),
        ["Outer", "Inner"]
    );
    let inside_outer = LatLon::from_degrees(50.15, 10.15);
    assert_eq!(names(dataset.containing(inside_outer, any)), ["Outer"]);
    let outside = LatLon::from_degrees(51., 10.1);
    assert_eq!(names(dataset.containing(outside, any)), Vec::<&str>::new());
}

#[test]
fn containing_checks_the_polygon_inside_the_bounding_box() {
    let dataset = dataset();
    let inside = LatLon::from_degrees(49.03, 10.03);
    assert_eq!(names(dataset.containing(inside, any)), ["Triangle"]);
    let outside = LatLon::from_degrees(49.15, 10.15);
    assert_eq!(names(dataset.containing(outside, any)), Vec::<&str>::new());
}

#[test]
fn containing_supports_airspaces_across_the_antimeridian() {
    let dataset = dataset();
    for longitude in [179.97, 180., -179.97] {
        let position = LatLon::from_degrees(10.08, longitude);
        assert_eq!(names(dataset.containing(position, any)), ["Antimeridian"]);
    }
}

#[test]
fn containing_skips_the_airspaces_that_the_filter_rejects() {
    let dataset = dataset();
    let position = LatLon::from_degrees(50.05, 10.05);
    let not_class_c = |airspace: &Airspace| airspace.class != AirspaceClass::C;
    assert_eq!(names(dataset.containing(position, not_class_c)), ["Outer"]);
}

#[test]
fn within_lists_the_airspaces_whose_boundary_is_within_the_radius() {
    let dataset = dataset();
    // The position is about 950 m east of the boundary of "Outer".
    let position = LatLon::from_degrees(50.05, 10.18);
    let within = |meters| names(dataset.within(position, Length::from_meters(meters), any));
    assert_eq!(within(1000.), ["Outer"]);
    assert_eq!(within(900.), Vec::<&str>::new());
}

#[test]
fn within_includes_the_airspaces_that_contain_the_position() {
    let dataset = dataset();
    let position = LatLon::from_degrees(50.05, 10.05);
    let within = dataset.within(position, Length::ZERO, any);
    assert_eq!(names(within), ["Outer", "Inner"]);
}

#[test]
fn within_supports_airspaces_across_the_antimeridian() {
    let dataset = dataset();
    // Each position is about 1.8 km from the boundary of "Antimeridian".
    for longitude in [179.9, -179.9] {
        let position = LatLon::from_degrees(10.08, longitude);
        let within = |meters| names(dataset.within(position, Length::from_meters(meters), any));
        assert_eq!(within(2000.), ["Antimeridian"]);
        assert_eq!(within(1700.), Vec::<&str>::new());
    }
}

#[test]
fn within_skips_the_airspaces_that_the_filter_rejects() {
    let dataset = dataset();
    let position = LatLon::from_degrees(50.05, 10.05);
    let not_class_c = |airspace: &Airspace| airspace.class != AirspaceClass::C;
    let within = dataset.within(position, Length::ZERO, not_class_c);
    assert_eq!(names(within), ["Outer"]);
}

/// Returns the name, inside flag, and closest boundary point of each result.
fn boundary_distances(
    dataset: &AirspaceDataset,
    position: LatLon,
    radius: Length,
) -> Vec<(&str, bool, LatLon)> {
    let ruler = CheapRuler::new(position.latitude());
    dataset
        .boundary_distances(position, radius, any)
        .map(|result| {
            assert_eq!(
                result.closest.distance,
                ruler.distance(position, result.closest.point)
            );
            let name = result.airspace.name.as_deref().unwrap();
            (name, result.inside, result.closest.point)
        })
        .collect()
}

fn assert_position(actual: LatLon, latitude: f64, longitude: f64) {
    assert_abs_diff_eq!(actual.latitude().as_degrees(), latitude, epsilon = 1e-9);
    assert_abs_diff_eq!(actual.longitude().as_degrees(), longitude, epsilon = 1e-9);
}

#[test]
fn boundary_distances_measure_the_airspaces_within_the_radius() {
    let dataset = dataset();
    // The position is about 950 m east of the boundary of "Outer".
    let position = LatLon::from_degrees(50.05, 10.18);
    let results = boundary_distances(&dataset, position, Length::from_meters(1000.));
    let [(name, inside, closest)] = results[..] else {
        panic!("expected one result: {results:?}");
    };
    assert_eq!((name, inside), ("Outer", false));
    assert_position(closest, 50.05, 10. + 10. / 60.);

    let results = boundary_distances(&dataset, position, Length::from_meters(900.));
    assert_eq!(results, []);
}

#[test]
fn boundary_distances_measure_the_airspaces_that_contain_the_position() {
    let dataset = dataset();
    // The boundaries of both airspaces are more than 400 m away.
    let position = LatLon::from_degrees(50.05, 10.04);
    let results = boundary_distances(&dataset, position, Length::ZERO);
    let [("Outer", true, outer), ("Inner", true, inner)] = results[..] else {
        panic!("expected two inside results: {results:?}");
    };
    assert_position(outer, 50.05, 10.);
    assert_position(inner, 50.05, 10. + 2. / 60.);
}

#[test]
fn boundary_distances_skip_the_airspaces_that_the_filter_rejects() {
    let dataset = dataset();
    let position = LatLon::from_degrees(50.05, 10.04);
    let not_class_c = |airspace: &Airspace| airspace.class != AirspaceClass::C;
    let results = dataset.boundary_distances(position, Length::ZERO, not_class_c);
    let names = names(results.map(|result| result.airspace));
    assert_eq!(names, ["Outer"]);
}

#[test]
fn boundary_distance_measures_one_airspace_at_any_distance() {
    let dataset = dataset();
    // The position is about 100 km north of the boundary of "Outer".
    let position = LatLon::from_degrees(51.07, 10.05);
    let result = assert_some!(dataset.boundary_distance(AirspaceId(0), position));
    assert_eq!(result.airspace.name.as_deref(), Some("Outer"));
    assert!(!result.inside);
    assert_position(result.closest.point, 50. + 10. / 60., 10.05);
    let ruler = CheapRuler::new(position.latitude());
    assert_eq!(
        result.closest.distance,
        ruler.distance(position, result.closest.point)
    );
}

#[test]
fn boundary_distance_measures_an_airspace_that_contains_the_position() {
    let dataset = dataset();
    let position = LatLon::from_degrees(50.05, 10.04);
    let result = assert_some!(dataset.boundary_distance(AirspaceId(1), position));
    assert_eq!(result.airspace.name.as_deref(), Some("Inner"));
    assert!(result.inside);
    assert_position(result.closest.point, 50.05, 10. + 2. / 60.);
}

#[test]
fn boundary_distance_returns_none_for_an_unknown_id() {
    let dataset = dataset();
    let position = LatLon::from_degrees(50.05, 10.04);
    assert_none!(dataset.boundary_distance(AirspaceId(4), position));
}

/// Returns the name and the entry and exit distances in whole meters of
/// each crossing.
fn crossings<'a>(
    dataset: &'a AirspaceDataset,
    line: &[(f64, f64)],
) -> Vec<(&'a str, Option<i64>, Option<i64>)> {
    let line: Vec<_> = line
        .iter()
        .map(|&(latitude, longitude)| LatLon::from_degrees(latitude, longitude))
        .collect();
    let meters = |length: Length| length.as_meters().round() as i64;
    dataset
        .crossings(&line, any)
        .into_iter()
        .map(|crossing| {
            let name = crossing.airspace.name.as_deref().unwrap();
            (name, crossing.entry.map(meters), crossing.exit.map(meters))
        })
        .collect()
}

#[test]
fn crossings_list_each_part_inside_an_airspace_in_order_along_the_line() {
    let dataset = dataset();
    // The line passes "Outer" and "Inner" to the east, then passes "Outer"
    // again to the west.
    let line = [(50.05, 9.95), (50.05, 10.2), (50.12, 10.2), (50.12, 9.95)];
    assert_eq!(
        crossings(&dataset, &line),
        [
            ("Outer", Some(3581), Some(15518)),
            ("Inner", Some(5968), Some(8356)),
            ("Outer", Some(28079), Some(40016)),
        ]
    );
}

#[test]
fn crossings_have_no_entry_in_the_airspaces_that_contain_the_start() {
    let dataset = dataset();
    let line = [(50.05, 10.05), (50.05, 10.2)];
    assert_eq!(
        crossings(&dataset, &line),
        [("Outer", None, Some(8356)), ("Inner", None, Some(1194))]
    );
}

#[test]
fn crossings_support_airspaces_across_the_antimeridian() {
    let dataset = dataset();
    let line = [(10.08, 179.9), (10.08, -179.9)];
    assert_eq!(
        crossings(&dataset, &line),
        [("Antimeridian", Some(1827), Some(20096))]
    );
}

#[test]
fn crossings_of_an_empty_line_are_empty() {
    let dataset = dataset();
    assert_eq!(crossings(&dataset, &[]), []);
}

#[test]
fn crossings_skip_the_airspaces_that_the_filter_rejects() {
    let dataset = dataset();
    let line = [
        LatLon::from_degrees(50.05, 10.05),
        LatLon::from_degrees(50.05, 10.2),
    ];
    let not_class_c = |airspace: &Airspace| airspace.class != AirspaceClass::C;
    let crossings = dataset.crossings(&line, not_class_c);
    let names = names(crossings.iter().map(|crossing| crossing.airspace));
    assert_eq!(names, ["Outer"]);
}
