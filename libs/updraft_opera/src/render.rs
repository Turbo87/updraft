use crate::block::{Block, COLUMNS, ROWS};
use crate::projection::GridPoint;
use crate::{BLOCK_SIZE, GRID_SIZE};
use anyhow::{Context, Result};
use flate2::Compression;
use flate2::read::{ZlibDecoder, ZlibEncoder};
use png::{BitDepth, ColorType, Encoder};
use std::f64::consts::PI;
use std::io::Read;
use std::ops::RangeInclusive;
use updraft_geo::LatLon;

/// The zoom levels of the map tiles.
///
/// A pixel is about 780 m wide in Central Europe at level 6, and 390 m at level 7. A lower level would
/// skip cells, and a higher one shows no more details.
const ZOOMS: RangeInclusive<u32> = 6..=7;
/// The width and the height of a map tile in pixels.
const TILE_SIZE: u32 = 512;
/// The number of cells of a block.
const CELLS: usize = (BLOCK_SIZE * BLOCK_SIZE) as usize;
/// The number of bytes of a cell: the reflectivity and its quality, each as a 32-bit float.
const CELL_BYTES: usize = 8;
/// Cells without radar coverage have the reflectivity -9 999 000. The weakest echoes are above
/// -40 dBZ.
const NO_COVERAGE_LIMIT: f32 = -1_000.;

const CLEAR: u8 = 0;
const NO_COVERAGE: u8 = 1;
/// The index of the first rain colour in the palette.
const FIRST_RAIN: u8 = 2;
/// The rain colours with the reflectivity in dBZ at which each one starts.
///
/// Weaker echoes are often not rain, and stay clear.
const RAIN: [(f32, [u8; 3]); 7] = [
    (10., [150, 215, 255]),
    (20., [60, 150, 245]),
    (30., [20, 75, 200]),
    (40., [255, 215, 0]),
    (45., [255, 130, 0]),
    (50., [225, 20, 30]),
    (55., [170, 0, 170]),
];
const RAIN_ALPHA: u8 = 217;
const NO_COVERAGE_COLOR: [u8; 3] = [170, 170, 170];
const NO_COVERAGE_ALPHA: u8 = 166;
/// The distance between the lines that mark areas without coverage, and their width, in pixels of the
/// highest zoom level.
const HATCHING: [u32; 2] = [24, 4];

/// The distance in pixels between the points that are projected exactly.
///
/// The error of the interpolation between them is less than 5 m.
const PROJECTION_STEP: u32 = 16;

/// A Web Mercator map tile with 512 × 512 pixels.
#[derive(Clone, Copy, Debug)]
pub struct MapTile {
    zoom: u32,
    x: u32,
    y: u32,
}

impl MapTile {
    /// Returns `None` for a zoom level other than 6 and 7, and for a tile outside the world.
    pub fn new(zoom: u32, x: u32, y: u32) -> Option<Self> {
        let exists = ZOOMS.contains(&zoom) && x.max(y) < 1 << zoom;
        exists.then_some(Self { zoom, x, y })
    }

    /// Returns the position of a point in pixels from the north-west corner of the tile.
    fn position(self, x: f64, y: f64) -> LatLon {
        let world = f64::from(1 << self.zoom);
        let [x, y] = [(self.x, x), (self.y, y)]
            .map(|(tile, pixel)| (f64::from(tile) + pixel / f64::from(TILE_SIZE)) / world);
        let latitude = (PI * (1. - 2. * y)).sinh().atan();
        LatLon::from_degrees(latitude.to_degrees(), x * 360. - 180.)
    }
}

/// Reduces a block of a file to the colours of its cells, which [`render()`] needs.
///
/// `compressed` contains the bytes of the block from the file. It is empty for a block that the file
/// omits, because the block has no radar coverage. The result is much smaller than the block.
///
/// # Errors
///
/// Returns an error if `compressed` is not a complete block.
pub fn reduce(compressed: &[u8]) -> Result<Vec<u8>> {
    let classes = read_classes(compressed)?;
    let mut reduced = Vec::new();
    ZlibEncoder::new(&classes[..], Compression::default()).read_to_end(&mut reduced)?;
    Ok(reduced)
}

/// Renders a map tile as a PNG image.
///
/// `reduced` returns a block from [`reduce()`], or `None` for a block that is not available. Colours show
/// rain, and grey lines show areas without radar coverage. The image is transparent where there is no
/// rain, outside the composite, and in blocks that are not available.
///
/// Returns `None` if the tile contains no available block.
///
/// # Errors
///
/// Returns an error if a block is damaged.
pub fn render(
    tile: MapTile,
    reduced: impl Fn(Block) -> Option<Vec<u8>>,
) -> Result<Option<Vec<u8>>> {
    let projection = Projection::new(tile);
    let mut composite = Composite::new(reduced);
    let scale = 1 << (ZOOMS.end() - tile.zoom);
    let [distance, line] = HATCHING.map(|pixels| pixels / scale);
    // The lines continue in the next tile.
    let first_line = (tile.x + tile.y) * TILE_SIZE;

    let mut pixels = Vec::with_capacity((TILE_SIZE * TILE_SIZE) as usize);
    for (y, x) in (0..TILE_SIZE).flat_map(|y| (0..TILE_SIZE).map(move |x| (y, x))) {
        let class = composite.class(projection.at(x, y))?;
        let between_lines = (first_line + x + y) % distance >= line;
        let hidden = class == NO_COVERAGE && between_lines;
        pixels.push(if hidden { CLEAR } else { class });
    }
    let available = composite.blocks.iter().flatten().any(Option::is_some);
    available.then(|| encode(&pixels)).transpose()
}

/// Reads the necessary blocks of a composite, each one only once.
struct Composite<F> {
    reduced: F,
    /// The classes of each block in the order of the rows. The outer `None` is a block that was not
    /// necessary yet, and the inner one is a block that is not available.
    blocks: Vec<Option<Option<Vec<u8>>>>,
}

impl<F: Fn(Block) -> Option<Vec<u8>>> Composite<F> {
    fn new(reduced: F) -> Self {
        let blocks = vec![None; (COLUMNS * ROWS) as usize];
        Self { reduced, blocks }
    }

    /// Returns the class of the cell at a point.
    fn class(&mut self, GridPoint { column, row }: GridPoint) -> Result<u8> {
        let inside = |cell: f64, size: u32| (0. ..f64::from(size)).contains(&cell);
        if !inside(column, GRID_SIZE[0]) || !inside(row, GRID_SIZE[1]) {
            return Ok(CLEAR);
        }
        let [column, row] = [column as u32, row as u32];
        let block = Block::containing(column, row);
        let classes = match &mut self.blocks[block.index()] {
            Some(classes) => classes,
            unread => {
                let reduced = (self.reduced)(block);
                let classes = reduced.map(|reduced| decompress(&reduced, CELLS));
                unread.insert(classes.transpose()?)
            }
        };
        let cell = row % BLOCK_SIZE * BLOCK_SIZE + column % BLOCK_SIZE;
        Ok(classes
            .as_ref()
            .map_or(CLEAR, |classes| classes[cell as usize]))
    }
}

/// Returns the index in the palette for each cell of a block from a file.
fn read_classes(compressed: &[u8]) -> Result<Vec<u8>> {
    if compressed.is_empty() {
        return Ok(vec![NO_COVERAGE; CELLS]);
    }
    let bytes = decompress(compressed, CELLS * CELL_BYTES)?;
    let (cells, _) = bytes.as_chunks::<CELL_BYTES>();
    let classes = cells.iter().map(|[a, b, c, d, ..]| {
        let reflectivity = f32::from_le_bytes([*a, *b, *c, *d]);
        class(reflectivity)
    });
    Ok(classes.collect())
}

fn decompress(compressed: &[u8], length: usize) -> Result<Vec<u8>> {
    let mut bytes = vec![0; length];
    let result = ZlibDecoder::new(compressed).read_exact(&mut bytes);
    result.context("Could not decompress OPERA block")?;
    Ok(bytes)
}

/// Returns the index in the palette. The reflectivity is not a number without an echo.
fn class(reflectivity: f32) -> u8 {
    if reflectivity < NO_COVERAGE_LIMIT {
        return NO_COVERAGE;
    }
    let reached = RAIN.iter().filter(|(limit, _)| reflectivity >= *limit);
    match reached.count() as u8 {
        0 => CLEAR,
        count => FIRST_RAIN + count - 1,
    }
}

/// The cells at the pixels of a map tile.
struct Projection {
    /// The projected points at each [`PROJECTION_STEP`], in the order of the rows.
    points: Vec<GridPoint>,
}

/// The number of projected points along each edge of a map tile.
const PROJECTED_POINTS: u32 = TILE_SIZE / PROJECTION_STEP + 1;

impl Projection {
    fn new(tile: MapTile) -> Self {
        let steps = || (0..PROJECTED_POINTS).map(|index| f64::from(index * PROJECTION_STEP));
        let pixels = steps().flat_map(|y| steps().map(move |x| (x, y)));
        let points = pixels.map(|(x, y)| GridPoint::from_position(tile.position(x, y)));
        Self {
            points: points.collect(),
        }
    }

    /// Returns the cell at the center of a pixel.
    fn at(&self, x: u32, y: u32) -> GridPoint {
        let first = (y / PROJECTION_STEP * PROJECTED_POINTS + x / PROJECTION_STEP) as usize;
        let [x, y] = [x, y]
            .map(|pixel| (f64::from(pixel % PROJECTION_STEP) + 0.5) / f64::from(PROJECTION_STEP));
        let between = |start: GridPoint, end: GridPoint, share: f64| GridPoint {
            column: start.column + (end.column - start.column) * share,
            row: start.row + (end.row - start.row) * share,
        };
        let next_row = first + PROJECTED_POINTS as usize;
        let top = between(self.points[first], self.points[first + 1], x);
        let bottom = between(self.points[next_row], self.points[next_row + 1], x);
        between(top, bottom, y)
    }
}

fn encode(pixels: &[u8]) -> Result<Vec<u8>> {
    let colors = [[0; 3], NO_COVERAGE_COLOR].into_iter();
    let colors = colors.chain(RAIN.map(|(_, color)| color));
    let mut alpha = vec![0, NO_COVERAGE_ALPHA];
    alpha.extend([RAIN_ALPHA; RAIN.len()]);

    let mut image = Vec::new();
    let mut encoder = Encoder::new(&mut image, TILE_SIZE, TILE_SIZE);
    encoder.set_color(ColorType::Indexed);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(png::Compression::Balanced);
    encoder.set_palette(colors.flatten().collect::<Vec<_>>());
    encoder.set_trns(alpha);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    writer.finish()?;
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_none, assert_ok, assert_ok_eq, assert_some};
    use std::collections::BTreeMap;

    /// The block 3/7 of a file.
    const BLOCK: &[u8] = include_bytes!("../../../testdata/opera/block_3_7.bin");

    /// Returns the classes of the pixels of a tile when only the block 3/7 is available.
    fn rendered(zoom: u32, x: u32, y: u32) -> Vec<u8> {
        let recorded = assert_some!(Block::new(3, 7));
        let reduced = assert_ok!(reduce(BLOCK));
        let tile = assert_some!(MapTile::new(zoom, x, y));
        let png = render(tile, |block| (block == recorded).then(|| reduced.clone()));
        decode(&assert_some!(assert_ok!(png)))
    }

    fn decode(png: &[u8]) -> Vec<u8> {
        let mut reader = assert_ok!(png::Decoder::new(std::io::Cursor::new(png)).read_info());
        let mut pixels = vec![0; assert_some!(reader.output_buffer_size())];
        assert_ok!(reader.next_frame(&mut pixels));
        pixels
    }

    /// The positions are the centers of cells from `gdaltransform`. All cells around them have the
    /// same colour.
    #[test]
    fn places_the_cells_on_the_map() {
        for (longitude, latitude, expected) in [
            (5.127_513_805, 41.461_036_272, CLEAR),
            (9.196_009_246, 41.572_293_044, CLEAR),
            (11.003_472_775, 41.389_111_998, 2),
            (8.731_355_071, 41.576_346_550, 3),
            (8.778_996_267, 41.576_963_670, 4),
            (8.934_311_988, 41.551_618_252, 5),
            (9.100_728_950, 41.571_448_649, 8),
        ] {
            for zoom in ZOOMS {
                let world = f64::from(TILE_SIZE << zoom);
                let projected = f64::to_radians(latitude).tan().asinh();
                let [x, y] = [longitude / 360. + 0.5, (1. - projected / PI) / 2.]
                    .map(|share| (share * world) as u32);
                let pixels = rendered(zoom, x / TILE_SIZE, y / TILE_SIZE);
                let pixel = y % TILE_SIZE * TILE_SIZE + x % TILE_SIZE;
                assert_eq!(
                    pixels[pixel as usize], expected,
                    "{latitude} {longitude} {zoom}"
                );
            }
        }
    }

    #[test]
    fn renders_a_recorded_block() {
        let mut counts = BTreeMap::new();
        for pixel in rendered(6, 33, 23) {
            *counts.entry(pixel).or_insert(0) += 1;
        }
        insta::assert_debug_snapshot!(counts);
    }

    #[test]
    fn a_tile_without_an_available_block_has_no_image() {
        // The tile is in the composite.
        let tile = assert_some!(MapTile::new(7, 67, 47));
        assert_none!(assert_ok!(render(tile, |_| None)));
        // The tile is at the equator.
        let tile = assert_some!(MapTile::new(7, 67, 63));
        assert_none!(assert_ok!(render(tile, |_| panic!(
            "the tile has no block"
        ))));
    }

    #[test]
    fn supports_only_two_zoom_levels() {
        assert_none!(MapTile::new(5, 0, 0));
        assert_some!(MapTile::new(6, 63, 63));
        assert_none!(MapTile::new(6, 64, 0));
        assert_none!(MapTile::new(7, 0, 128));
        assert_none!(MapTile::new(8, 0, 0));
    }

    #[test]
    fn separates_weak_echoes_from_missing_coverage() {
        for (reflectivity, expected) in [
            (-9_999_000., NO_COVERAGE),
            (f32::NAN, CLEAR),
            (-40., CLEAR),
            (9.5, CLEAR),
            (10., 2),
            (19.5, 2),
            (55., 8),
            (95., 8),
        ] {
            assert_eq!(class(reflectivity), expected, "{reflectivity}");
        }
    }

    #[test]
    fn an_omitted_block_has_no_coverage() {
        assert_ok_eq!(read_classes(&[]), vec![NO_COVERAGE; CELLS]);
    }

    #[test]
    fn rejects_damaged_blocks_without_a_panic() {
        for length in [1, 100, BLOCK.len() / 2] {
            assert_err!(reduce(&BLOCK[..length]), "{length}");
        }
        for index in (0..BLOCK.len()).step_by(2_000) {
            let mut damaged = BLOCK.to_vec();
            damaged[index] ^= 0xFF;
            let _ = reduce(&damaged);
        }
        let tile = assert_some!(MapTile::new(7, 67, 47));
        assert_err!(render(tile, |_| Some(vec![1])));
    }
}
