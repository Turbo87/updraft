use std::fmt;
use updraft_core::LatLon;
use updraft_geo::BoundingBox;

const VIEWPORT_MARGIN_DEGREES: f64 = 5.;
/// About 30 km in latitude.
const POSITION_MARGIN_DEGREES: f64 = 0.27;
/// 360 degrees in tenths of a degree.
const FULL_CIRCLE: i32 = 3600;

/// A requested area with its edges in tenths of a degree.
///
/// The edges are rounded outward, so that the center of an area around the ownship does not
/// show the exact position. `west` is greater than `east` if the area crosses the
/// antimeridian.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequestArea {
    west: i32,
    south: i32,
    east: i32,
    north: i32,
}

/// Returns the areas that cover the visible map and the surroundings of the ownship.
///
/// The second area is omitted if the first one contains it. The result is empty without a
/// viewport and a position.
pub fn request_areas(viewport: Option<BoundingBox>, ownship: Option<LatLon>) -> Vec<RequestArea> {
    let viewport = viewport.map(RequestArea::around_viewport);
    let ownship = ownship.map(RequestArea::around_position);
    let covered = viewport
        .zip(ownship)
        .is_some_and(|(viewport, ownship)| viewport.contains(ownship));
    let ownship = ownship.filter(|_| !covered);
    viewport.into_iter().chain(ownship).collect()
}

impl RequestArea {
    /// Extends the viewport, so that traffic is already known when the pilot moves the map.
    fn around_viewport(viewport: BoundingBox) -> Self {
        let west = viewport.west().as_degrees();
        Self::new(
            viewport.south().as_degrees() - VIEWPORT_MARGIN_DEGREES,
            viewport.north().as_degrees() + VIEWPORT_MARGIN_DEGREES,
            west - VIEWPORT_MARGIN_DEGREES,
            west + viewport.longitude_span().as_degrees() + VIEWPORT_MARGIN_DEGREES,
        )
    }

    pub fn around_position(position: LatLon) -> Self {
        let LatLon {
            latitude_degrees,
            longitude_degrees,
        } = position;
        // At the poles, the quotient is infinite or very large.
        let cosine = latitude_degrees.to_radians().cos().abs();
        let longitude_margin = (POSITION_MARGIN_DEGREES / cosine).min(180.);
        Self::new(
            latitude_degrees - POSITION_MARGIN_DEGREES,
            latitude_degrees + POSITION_MARGIN_DEGREES,
            longitude_degrees - longitude_margin,
            longitude_degrees + longitude_margin,
        )
    }

    /// Creates an area from edges in degrees. `west` and `east` can exceed 180 degrees.
    fn new(south: f64, north: f64, west: f64, east: f64) -> Self {
        let outward_west = (west * 10.).floor() as i32;
        let outward_east = (east * 10.).ceil() as i32;
        let (west, east) = match outward_east - outward_west >= FULL_CIRCLE {
            true => (-FULL_CIRCLE / 2, FULL_CIRCLE / 2),
            false => (wrap(outward_west), wrap(outward_east)),
        };
        Self {
            west,
            south: ((south * 10.).floor() as i32).max(-900),
            east,
            north: ((north * 10.).ceil() as i32).min(900),
        }
    }

    fn width(self) -> i32 {
        match self.east - self.west {
            FULL_CIRCLE => FULL_CIRCLE,
            width => width.rem_euclid(FULL_CIRCLE),
        }
    }

    fn contains(self, other: Self) -> bool {
        let offset = (other.west - self.west).rem_euclid(FULL_CIRCLE);
        let longitude = self.width() == FULL_CIRCLE || offset + other.width() <= self.width();
        longitude && self.south <= other.south && other.north <= self.north
    }
}

/// Moves a longitude in tenths of a degree into the range from -1800 to 1799.
fn wrap(longitude: i32) -> i32 {
    (longitude + FULL_CIRCLE / 2).rem_euclid(FULL_CIRCLE) - FULL_CIRCLE / 2
}

impl fmt::Display for RequestArea {
    /// Formats the area as the `bbox` parameter of the API, with degrees.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let edges = [self.west, self.south, self.east, self.north];
        let [west, south, east, north] = edges.map(|edge| f64::from(edge) / 10.);
        write!(formatter, "{west:.1}|{south:.1}|{east:.1}|{north:.1}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::viewport;
    use claims::assert_ok;

    fn areas(bounds: Option<[f64; 4]>, ownship: Option<(f64, f64)>) -> Vec<String> {
        let viewport = bounds.map(|bounds| assert_ok!(viewport(bounds)));
        let ownship = ownship.map(|(latitude_degrees, longitude_degrees)| LatLon {
            latitude_degrees,
            longitude_degrees,
        });
        let areas = request_areas(viewport, ownship);
        areas.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn extends_the_viewport_and_rounds_outward() {
        let bounds = Some([6.01, 50.01, 7.09, 51.09]);
        assert_eq!(areas(bounds, None), ["1.0|45.0|12.1|56.1"]);
        assert_eq!(areas(None, None), [""; 0]);
    }

    #[test]
    fn covers_30_kilometers_around_the_ownship() {
        assert_eq!(areas(None, Some((0.05, 0.05))), ["-0.3|-0.3|0.4|0.4"]);
        assert_eq!(areas(None, Some((60.05, 10.05))), ["9.5|59.7|10.6|60.4"]);
        assert_eq!(areas(None, Some((90., 0.))), ["-180.0|89.7|180.0|90.0"]);
    }

    #[test]
    fn requests_the_ownship_area_only_when_the_viewport_area_does_not_contain_it() {
        let bounds = Some([6., 50., 7., 51.]);
        let viewport_area = "1.0|45.0|12.0|56.0";
        assert_eq!(areas(bounds, Some((50.5, 6.5))), [viewport_area]);
        for ownship in [(50.5, 11.9), (45.1, 6.5), (50.5, -170.)] {
            assert_eq!(areas(bounds, Some(ownship)).len(), 2, "{ownship:?}");
        }
    }

    #[test]
    fn handles_the_antimeridian_the_poles_and_the_whole_world() {
        let bounds = Some([174., -20., 178., -10.]);
        let area = "169.0|-25.0|-177.0|-5.0";
        assert_eq!(areas(bounds, Some((-15., -179.))), [area]);

        let bounds = Some([-30.05, 80.05, 30.05, 90.]);
        assert_eq!(areas(bounds, None), ["-35.1|75.0|35.1|90.0"]);

        for west in [-180., -176.] {
            let bounds = Some([west, -85., west + 352., 85.]);
            let world = "-180.0|-90.0|180.0|90.0";
            assert_eq!(areas(bounds, Some((0., 179.99))), [world]);
        }
    }
}
