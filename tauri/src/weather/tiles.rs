//! The tile grid of the satellite images.

use std::f64::consts::PI;
use updraft_core::LatLon;
use updraft_geo::BoundingBox;
use updraft_units::Length;

/// The lowest zoom level of the satellite tiles.
const MIN_ZOOM: u32 = 5;
/// The highest zoom level of the satellite tiles. The tiles around the ownship always have it.
///
/// A tile is about 200 km wide in Central Europe.
const MAX_ZOOM: u32 = 7;
/// The distance from the ownship to each edge of the area around it.
const OWNSHIP_MARGIN: Length = Length::from_kilometers(300.);
const KILOMETERS_PER_DEGREE: f64 = 111.2;
/// Half of the width of the world in meters in the EPSG:3857 projection.
const HALF_WORLD_METERS: f64 = 20_037_508.342_789_244;
/// Protects the server from a very large or tilted map.
const MAX_VISIBLE_TILES: usize = 64;

/// The position of a tile in the grid of its layer.
///
/// For satellite images, this is a Web Mercator map tile. For rain, it is a block of the OPERA file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    /// The zoom level of a map tile, and 0 for a block.
    pub zoom: u32,
    pub x: u32,
    pub y: u32,
}

impl Tile {
    /// Returns whether the areas of two tiles of the same layer overlap.
    pub fn overlaps(self, other: Self) -> bool {
        let zoom = self.zoom.min(other.zoom);
        let ancestor = |tile: Self| {
            let levels = tile.zoom - zoom;
            [tile.x >> levels, tile.y >> levels]
        };
        ancestor(self) == ancestor(other)
    }

    /// Returns the west, south, east, and north edge in meters in the EPSG:3857 projection.
    pub fn projected_edges(self) -> [f64; 4] {
        let size = 2. * HALF_WORLD_METERS / f64::from(columns(self.zoom));
        let west = f64::from(self.x) * size - HALF_WORLD_METERS;
        let north = HALF_WORLD_METERS - f64::from(self.y) * size;
        [west, north - size, west + size, north]
    }

    /// Returns the west, south, east, and north edge in degrees.
    pub fn bounds(self) -> [f64; 4] {
        let Self { zoom, x, y } = self;
        let columns = f64::from(columns(zoom));
        let longitude = |x| f64::from(x) / columns * 360. - 180.;
        let latitude = |y| {
            let projected = PI * (1. - 2. * f64::from(y) / columns);
            projected.sinh().atan().to_degrees()
        };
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
        MAX_ZOOM,
        [latitude_degrees - margin, latitude_degrees + margin],
        [
            longitude_degrees - longitude_margin,
            longitude_degrees + longitude_margin,
        ],
        [latitude_degrees, longitude_degrees],
    )
}

/// Returns the tiles that cover the visible map, from its center outward.
///
/// Their zoom level depends on `map_zoom`, so that a zoomed-out map does not need more tiles.
pub fn visible_tiles(viewport: BoundingBox, map_zoom: f64) -> Vec<Tile> {
    let zoom = (map_zoom.floor() + 1.).clamp(f64::from(MIN_ZOOM), f64::from(MAX_ZOOM)) as u32;
    let [south, north] = [viewport.south(), viewport.north()].map(|edge| edge.as_degrees());
    let west = viewport.west().as_degrees();
    let east = west + viewport.longitude_span().as_degrees();
    let center = [(south + north) / 2., (west + east) / 2.];
    let mut tiles = cover(zoom, [south, north], [west, east], center);
    tiles.truncate(MAX_VISIBLE_TILES);
    tiles
}

/// Returns the number of tiles around the world.
fn columns(zoom: u32) -> i32 {
    1 << zoom
}

/// Returns the tiles in an area in degrees, in square rings around the tile of `center`.
///
/// `center` contains a latitude and a longitude. Longitudes can exceed 180 degrees.
fn cover(
    zoom: u32,
    [south, north]: [f64; 2],
    [west, east]: [f64; 2],
    center: [f64; 2],
) -> Vec<Tile> {
    let columns = columns(zoom);
    let column = |longitude: f64| ((longitude + 180.) / 360. * f64::from(columns)).floor() as i32;
    // A latitude outside the Web Mercator projection has the first or the last row.
    let row = |latitude: f64| {
        let projected = latitude.clamp(-89., 89.).to_radians().tan().asinh();
        let row = (1. - projected / PI) / 2. * f64::from(columns);
        (row.floor() as i32).clamp(0, columns - 1)
    };
    let first_column = column(west);
    let last_column = column(east).min(first_column + columns - 1);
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
        zoom,
        x: x.rem_euclid(columns) as u32,
        y: y as u32,
    });
    tiles.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::viewport;
    use approx::assert_relative_eq;
    use claims::{assert_le, assert_lt, assert_ok};

    fn around(latitude_degrees: f64, longitude_degrees: f64) -> Vec<Tile> {
        tiles_around(LatLon {
            latitude_degrees,
            longitude_degrees,
        })
    }

    fn visible(bounds: [f64; 4], map_zoom: f64) -> Vec<[u32; 3]> {
        let tiles = visible_tiles(assert_ok!(viewport(bounds)), map_zoom).into_iter();
        tiles.map(|Tile { zoom, x, y }| [zoom, x, y]).collect()
    }

    #[test]
    fn loads_the_tiles_around_the_ownship_outward() {
        let tiles = around(50.5, 9.5);
        let expected = Tile {
            zoom: 7,
            x: 67,
            y: 43,
        };
        assert_eq!(tiles[0], expected);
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
        assert_eq!(visible([9., 50., 9.5, 50.5], 6.), [[7, 67, 43]]);
        let across = visible([179., 1., 181., 2.], 6.);
        assert_eq!(across, [[7, 0, 63], [7, 127, 63]]);
    }

    #[test]
    fn zoomed_out_maps_have_coarser_tiles() {
        let bounds = [9., 50., 9.5, 50.5];
        for (map_zoom, expected) in [
            (3., [5, 16, 10]),
            (4., [5, 16, 10]),
            (4.99, [5, 16, 10]),
            (5., [6, 33, 21]),
            (5.99, [6, 33, 21]),
            (6., [7, 67, 43]),
            (12., [7, 67, 43]),
        ] {
            assert_eq!(visible(bounds, map_zoom), [expected], "{map_zoom}");
        }
    }

    #[test]
    fn covers_common_screens_at_each_zoom() {
        for map_zoom in [4., 5., 6.] {
            for (width, height) in [(915., 412.), (800., 1280.), (1920., 1080.)] {
                let world = 512. * f64::powf(2., map_zoom);
                let longitude = width / world * 180.;
                let center = f64::to_radians(50.8).tan().asinh();
                let [south, north] = [-1., 1.].map(|side| {
                    (center + side * height / world * PI)
                        .sinh()
                        .atan()
                        .to_degrees()
                });
                let bounds = [6.2 - longitude, south, 6.2 + longitude, north];
                assert_lt!(
                    visible(bounds, map_zoom).len(),
                    MAX_VISIBLE_TILES,
                    "{width} {map_zoom}"
                );
            }
        }
    }

    #[test]
    fn limits_the_tiles_of_large_areas() {
        assert_eq!(
            visible([-180., -85., 180., 85.], 6.).len(),
            MAX_VISIBLE_TILES
        );
        assert_le!(around(90., 0.).len(), 1_000);
    }

    #[test]
    fn tiles_of_different_zoom_levels_overlap() {
        let [fine, coarse, next] =
            [[7, 67, 43], [5, 16, 10], [5, 17, 10]].map(|[zoom, x, y]| Tile { zoom, x, y });
        assert!(fine.overlaps(fine));
        assert!(fine.overlaps(coarse));
        assert!(coarse.overlaps(fine));
        assert!(!fine.overlaps(next));
        assert!(!coarse.overlaps(next));
    }

    #[test]
    fn returns_the_bounds_of_a_tile() {
        for (zoom, x, y, expected) in [
            (7, 66, 43, [5.625, 48.922_499_264, 8.4375, 50.736_455_137]),
            (5, 16, 10, [0., 48.922_499_264, 11.25, 55.776_573_019]),
        ] {
            let bounds = Tile { zoom, x, y }.bounds();
            for (edge, expected) in bounds.into_iter().zip(expected) {
                assert_relative_eq!(edge, expected, epsilon = 1e-6);
            }
        }
    }

    #[test]
    fn projects_the_edges_of_a_tile() {
        let size = 313_086.067_856_081_94;
        for (zoom, x, y, size) in [(7, 64, 63, size), (5, 16, 15, 4. * size)] {
            let edges = Tile { zoom, x, y }.projected_edges();
            for (edge, expected) in edges.into_iter().zip([0., 0., size, size]) {
                assert_relative_eq!(edge, expected, epsilon = 1e-6);
            }
        }
    }
}
