use approx::assert_abs_diff_eq;
use claims::{assert_none, assert_some, assert_some_eq};
use updraft_geo::LatLon;
use updraft_obs_zone::LineZone;
use updraft_units::{Angle, Length};

const fn line((latitude, longitude): (f64, f64), direction: f64, half_length: f64) -> LineZone {
    LineZone {
        center: LatLon::from_degrees(latitude, longitude),
        direction: Angle::from_degrees(direction),
        half_length: Length::from_meters(half_length),
    }
}

const GERMANY: LineZone = line((51., 7.), 37.5, 10_000.);

/// The latitude and longitude of the first and of the second position.
type Track = ((f64, f64), (f64, f64));

/// Asserts that a track crosses `line` at the expected fraction, within 0.1 m along the track, and that
/// it is a forward crossing only.
#[track_caller]
fn assert_crossing(line: LineZone, track: Track, expected: f64) {
    let [from, to] = [track.0, track.1].map(|(lat, lon)| LatLon::from_degrees(lat, lon));
    let epsilon = 0.1 / from.distance(to).as_meters();
    let crossing = assert_some!(line.crossing(from, to));
    assert_abs_diff_eq!(crossing, expected, epsilon = epsilon);
    assert_none!(line.crossing(to, from));

    let direction = line.direction + Angle::from_degrees(180.);
    let opposite = LineZone { direction, ..line };
    let crossing = assert_some!(opposite.crossing(to, from));
    assert_abs_diff_eq!(crossing, 1. - expected, epsilon = epsilon);
    assert_none!(opposite.crossing(from, to));
}

#[test]
fn a_forward_crossing_matches_geographiclib() {
    // The expected fractions come from a search along the geodesic between the two positions, with the
    // JavaScript version of `GeographicLib`.
    let track = ((51.0404, 6.88887), (51.06538, 6.91289));
    assert_crossing(GERMANY, track, 0.363570794);
    let track = ((50.95374, 7.08721), (50.96175, 7.10478));
    assert_crossing(GERMANY, track, 0.239525022);
    let australia = line((-33., 149.), 213.25, 10_000.);
    let track = ((-33.03154, 149.06489), (-33.04903, 149.04886));
    assert_crossing(australia, track, 0.1624702);
    let track = ((-32.99962, 149.00029), (-33.00023, 148.99983));
    assert_crossing(australia, track, 0.625152016);
}

#[test]
fn a_crossing_works_across_the_antimeridian() {
    let line = line((0., 179.99), 90., 5000.);
    let track = ((0.02703, 179.98765), (0.03117, 179.99546));
    assert_crossing(line, track, 0.300896294);
}

#[test]
fn a_long_line_follows_the_ellipsoid() {
    // 49 km east of the center, the line is about 0.5 km south of the parallel through the center.
    let line = line((70., 20.), 0., 50_000.);
    let track = ((69.98754, 21.2954), (69.99921, 21.28317));
    assert_crossing(line, track, 0.66908479);
}

/// Returns the position at `along` meters to the right of the center of [`GERMANY`] and `across`
/// meters in front of it.
fn offset(along: f64, across: f64) -> LatLon {
    let bearing = GERMANY.direction + Angle::from_radians(along.atan2(across));
    let distance = Length::from_meters(along.hypot(across));
    GERMANY.center.destination(bearing, distance)
}

#[test]
fn a_track_beside_the_line_has_no_crossing() {
    for along in [-9999., 9999.] {
        assert_some!(GERMANY.crossing(offset(along, -50.), offset(along, 50.)));
    }
    for along in [-10_001., 10_001.] {
        assert_none!(GERMANY.crossing(offset(along, -50.), offset(along, 50.)));
    }
    // Only the place of the crossing counts.
    let crossing = assert_some!(GERMANY.crossing(offset(9000., -300.), offset(10_200., 100.)));
    assert_abs_diff_eq!(crossing, 0.75, epsilon = 1e-5);
}

#[test]
fn a_track_that_stays_on_one_side_has_no_crossing() {
    assert_none!(GERMANY.crossing(offset(-100., -50.), offset(100., -1.)));
    assert_none!(GERMANY.crossing(offset(-100., 1.), offset(100., 50.)));
}

#[test]
fn a_position_on_the_line_is_in_front_of_it() {
    let center = GERMANY.center;
    assert_some_eq!(GERMANY.crossing(offset(0., -50.), center), 1.);
    assert_none!(GERMANY.crossing(center, offset(0., 50.)));
}
