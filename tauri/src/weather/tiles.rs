//! The tile grid of the satellite images.

use std::f64::consts::PI;
use updraft_core::LatLon;
use updraft_geo::BoundingBox;
use updraft_units::Length;

/// The zoom level of all satellite tiles. A tile is about 200 km wide in Central Europe.
const ZOOM: u32 = 7;
/// The number of tiles around the world at this zoom level.
const COLUMNS: i32 = 1 << ZOOM;
/// The distance from the ownship to each edge of the area around it.
const OWNSHIP_MARGIN: Length = Length::from_kilometers(300.);
const KILOMETERS_PER_DEGREE: f64 = 111.2;
/// Half of the width of the world in meters in the EPSG:3857 projection.
const HALF_WORLD_METERS: f64 = 20_037_508.342_789_244;
/// Protects the server from a very large or tilted map.
const MAX_VISIBLE_TILES: usize = 64;

/// The position of a tile in the grid of its layer.
///
/// For satellite images, this is a map tile at [`ZOOM`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    pub x: u32,
    pub y: u32,
}

impl Tile {
    /// Returns the west, south, east, and north edge in meters in the EPSG:3857 projection.
    pub fn projected_edges(self) -> [f64; 4] {
        let size = 2. * HALF_WORLD_METERS / f64::from(COLUMNS);
        let west = f64::from(self.x) * size - HALF_WORLD_METERS;
        let north = HALF_WORLD_METERS - f64::from(self.y) * size;
        [west, north - size, west + size, north]
    }

    /// Returns the west, south, east, and north edge in degrees.
    pub fn bounds(self) -> [f64; 4] {
        let longitude = |x| f64::from(x) / f64::from(COLUMNS) * 360. - 180.;
        let latitude = |y| {
            let projected = PI * (1. - 2. * f64::from(y) / f64::from(COLUMNS));
            projected.sinh().atan().to_degrees()
        };
        let Self { x, y } = self;
        [longitude(x), latitude(y + 1), longitude(x + 1), latitude(y)]
    }
}

/// Returns the tiles that cover about 300 km in each direction, from the ownship outward.
///
/// The order starts at the tile of the ownship and not at its position. The requests therefore
/// do not show the exact position.
pub fn tiles_around(ownship: LatLon) -> Vec<Tile> {
    let LatLon {
        latitude_degrees,
        longitude_degrees,
    } = ownship;
    let margin = OWNSHIP_MARGIN.as_kilometers() / KILOMETERS_PER_DEGREE;
    // At the poles, the quotient is infinite or very large.
    let cosine = latitude_degrees.to_radians().cos().abs();
    let longitude_margin = (margin / cosine).min(180.);
    cover(
        [latitude_degrees - margin, latitude_degrees + margin],
        [
            longitude_degrees - longitude_margin,
            longitude_degrees + longitude_margin,
        ],
        [latitude_degrees, longitude_degrees],
    )
}

/// Returns the tiles that cover the visible map, from its center outward.
pub fn visible_tiles(viewport: BoundingBox) -> Vec<Tile> {
    let [south, north] = [viewport.south(), viewport.north()].map(|edge| edge.as_degrees());
    let west = viewport.west().as_degrees();
    let east = west + viewport.longitude_span().as_degrees();
    let center = [(south + north) / 2., (west + east) / 2.];
    let mut tiles = cover([south, north], [west, east], center);
    tiles.truncate(MAX_VISIBLE_TILES);
    tiles
}

/// Returns the tiles in an area in degrees, in square rings around the tile of `center`.
///
/// `center` contains a latitude and a longitude. Longitudes can exceed 180 degrees.
fn cover([south, north]: [f64; 2], [west, east]: [f64; 2], center: [f64; 2]) -> Vec<Tile> {
    let first_column = column(west);
    let last_column = column(east).min(first_column + COLUMNS - 1);
    let [center_row, center_column] = [row(center[0]), column(center[1])];
    let mut tiles = Vec::new();
    for y in row(north)..=row(south) {
        for x in first_column..=last_column {
            let ring = (x - center_column).abs().max((y - center_row).abs());
            tiles.push((ring, y, x));
        }
    }
    tiles.sort_unstable();
    let tiles = tiles.into_iter().map(|(_, y, x)| Tile {
        x: x.rem_euclid(COLUMNS) as u32,
        y: y as u32,
    });
    tiles.collect()
}

fn column(longitude: f64) -> i32 {
    ((longitude + 180.) / 360. * f64::from(COLUMNS)).floor() as i32
}

/// Returns the first or the last row for a latitude outside the Web Mercator projection.
fn row(latitude: f64) -> i32 {
    let projected = latitude.clamp(-89., 89.).to_radians().tan().asinh();
    let row = (1. - projected / PI) / 2. * f64::from(COLUMNS);
    (row.floor() as i32).clamp(0, COLUMNS - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::viewport;
    use approx::assert_relative_eq;
    use claims::{assert_le, assert_ok};

    fn around(latitude_degrees: f64, longitude_degrees: f64) -> Vec<Tile> {
        tiles_around(LatLon {
            latitude_degrees,
            longitude_degrees,
        })
    }

    fn visible(bounds: [f64; 4]) -> Vec<[u32; 2]> {
        let tiles = visible_tiles(assert_ok!(viewport(bounds)));
        tiles.into_iter().map(|Tile { x, y }| [x, y]).collect()
    }

    #[test]
    fn loads_the_tiles_around_the_ownship_outward() {
        let tiles = around(50.5, 9.5);
        assert_eq!(tiles[0], Tile { x: 67, y: 43 });
        let rings: Vec<_> = tiles
            .iter()
            .map(|tile| tile.x.abs_diff(67).max(tile.y.abs_diff(43)))
            .collect();
        assert!(rings.is_sorted());
        assert_le!(tiles.len(), 16);
    }

    /// The requests must not show where in this area the ownship is.
    #[test]
    fn nearby_positions_cause_the_same_requests() {
        assert_eq!(around(50.5, 9.5), around(50.6, 9.7));
    }

    #[test]
    fn covers_the_visible_map_across_the_antimeridian() {
        assert_eq!(visible([9., 50., 9.5, 50.5]), [[67, 43]]);
        assert_eq!(visible([179., 1., 181., 2.]), [[0, 63], [127, 63]]);
    }

    #[test]
    fn limits_the_tiles_of_large_areas() {
        assert_eq!(visible([-180., -85., 180., 85.]).len(), MAX_VISIBLE_TILES);
        assert_le!(around(90., 0.).len(), 1_000);
    }

    #[test]
    fn returns_the_bounds_of_a_tile() {
        let bounds = Tile { x: 66, y: 43 }.bounds();
        let expected = [5.625, 48.922_499_264, 8.4375, 50.736_455_137];
        for (edge, expected) in bounds.into_iter().zip(expected) {
            assert_relative_eq!(edge, expected, epsilon = 1e-6);
        }
    }

    #[test]
    fn projects_the_edges_of_a_tile() {
        let edges = Tile { x: 64, y: 63 }.projected_edges();
        let size = 313_086.067_856_081_94;
        for (edge, expected) in edges.into_iter().zip([0., 0., size, size]) {
            assert_relative_eq!(edge, expected, epsilon = 1e-6);
        }
    }
}
