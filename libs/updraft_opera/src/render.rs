use crate::block::{Block, PixelArea, latitude, longitude};
use crate::projection::GridPoint;
use crate::{BLOCK_SIZE, GRID_SIZE};
use anyhow::{Context, Result};
use flate2::read::ZlibDecoder;
use png::{BitDepth, ColorType, Compression, Encoder};
use std::io::Read;
use updraft_geo::LatLon;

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
/// The distance between the lines that mark areas without coverage, and their width, in pixels.
const HATCHING: [u32; 2] = [24, 4];

/// The distance in pixels between the points that are projected exactly.
///
/// The error of the interpolation between them is less than 10 m.
const PROJECTION_STEP: u32 = 16;

/// Renders a block as a PNG image in the Web Mercator projection.
///
/// `compressed` contains the bytes of the block from the file. It is empty for a block that the file
/// omits, because the block has no radar coverage. The image covers
/// [`Block::bounds()`]. Colours show rain, and grey lines show areas without radar coverage. The
/// image is transparent where there is no rain, and outside the block.
///
/// # Errors
///
/// Returns an error if `compressed` is not a complete block.
pub fn render(block: Block, compressed: &[u8]) -> Result<Vec<u8>> {
    let classes = read_classes(compressed)?;
    let PixelArea {
        west,
        north,
        width,
        height,
    } = block.pixel_area();
    let projection = Projection::new(&block.pixel_area());
    let [left, top] = [block.column(), block.row()].map(|index| index * BLOCK_SIZE);

    let mut pixels = Vec::with_capacity((width * height) as usize);
    for (y, x) in (0..height).flat_map(|y| (0..width).map(move |x| (y, x))) {
        let GridPoint { column, row } = projection.at(x, y);
        let [column, row] = [column, row].map(|cell| cell.floor() as i64);
        let in_grid = column < i64::from(GRID_SIZE[0]) && row < i64::from(GRID_SIZE[1]);
        let [column, row] = [column - i64::from(left), row - i64::from(top)];
        let in_block = [column, row].map(|cell| (0..i64::from(BLOCK_SIZE)).contains(&cell));
        let class = match in_grid && in_block == [true, true] {
            true => classes[row as usize * BLOCK_SIZE as usize + column as usize],
            false => CLEAR,
        };
        let [distance, line] = HATCHING;
        let between_lines = (west + x + north + y) % distance >= line;
        let hidden = class == NO_COVERAGE && between_lines;
        pixels.push(if hidden { CLEAR } else { class });
    }
    encode(width, height, &pixels)
}

/// Returns the index in the palette for each cell of a block.
fn read_classes(compressed: &[u8]) -> Result<Vec<u8>> {
    let cells = (BLOCK_SIZE * BLOCK_SIZE) as usize;
    if compressed.is_empty() {
        return Ok(vec![NO_COVERAGE; cells]);
    }
    let mut bytes = vec![0; cells * CELL_BYTES];
    let mut decoder = ZlibDecoder::new(compressed);
    let result = decoder.read_exact(&mut bytes);
    result.context("Could not decompress OPERA block")?;
    let (cells, _) = bytes.as_chunks::<CELL_BYTES>();
    let classes = cells.iter().map(|[a, b, c, d, ..]| {
        let reflectivity = f32::from_le_bytes([*a, *b, *c, *d]);
        class(reflectivity)
    });
    Ok(classes.collect())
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

/// The cells at the pixels of an area.
struct Projection {
    /// The projected points at each [`PROJECTION_STEP`], in the order of the rows.
    points: Vec<GridPoint>,
    columns: u32,
}

impl Projection {
    fn new(area: &PixelArea) -> Self {
        let [columns, rows] = [area.width, area.height].map(|size| size / PROJECTION_STEP + 2);
        let mut points = Vec::with_capacity((columns * rows) as usize);
        for row in 0..rows {
            let latitude = latitude(area.north + row * PROJECTION_STEP);
            for column in 0..columns {
                let longitude = longitude(area.west + column * PROJECTION_STEP);
                let position = LatLon::from_degrees(latitude, longitude);
                points.push(GridPoint::from_position(position));
            }
        }
        Self { points, columns }
    }

    /// Returns the cell at the center of a pixel.
    fn at(&self, x: u32, y: u32) -> GridPoint {
        let first = (y / PROJECTION_STEP * self.columns + x / PROJECTION_STEP) as usize;
        let [x, y] = [x, y]
            .map(|pixel| (f64::from(pixel % PROJECTION_STEP) + 0.5) / f64::from(PROJECTION_STEP));
        let between = |start: GridPoint, end: GridPoint, share: f64| GridPoint {
            column: start.column + (end.column - start.column) * share,
            row: start.row + (end.row - start.row) * share,
        };
        let next_row = first + self.columns as usize;
        let top = between(self.points[first], self.points[first + 1], x);
        let bottom = between(self.points[next_row], self.points[next_row + 1], x);
        between(top, bottom, y)
    }
}

fn encode(width: u32, height: u32, pixels: &[u8]) -> Result<Vec<u8>> {
    let colors = [[0; 3], NO_COVERAGE_COLOR].into_iter();
    let colors = colors.chain(RAIN.map(|(_, color)| color));
    let mut alpha = vec![0, NO_COVERAGE_ALPHA];
    alpha.extend([RAIN_ALPHA; RAIN.len()]);

    let mut image = Vec::new();
    let mut encoder = Encoder::new(&mut image, width, height);
    encoder.set_color(ColorType::Indexed);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(Compression::Balanced);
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
    use crate::block::WORLD_PIXELS;
    use claims::{assert_err, assert_ok, assert_some};
    use std::collections::BTreeMap;
    use std::f64::consts::PI;

    const BLOCK: &[u8] = include_bytes!("../../../testdata/opera/block_3_7.bin");

    struct Image {
        west: u32,
        north: u32,
        width: u32,
        pixels: Vec<u8>,
    }

    fn rendered() -> Image {
        let block = assert_some!(Block::new(3, 7));
        let png = assert_ok!(render(block, BLOCK));
        let mut reader = assert_ok!(png::Decoder::new(std::io::Cursor::new(png)).read_info());
        let mut pixels = vec![0; assert_some!(reader.output_buffer_size())];
        assert_ok!(reader.next_frame(&mut pixels));
        let PixelArea { west, north, .. } = block.pixel_area();
        let width = reader.info().width;
        Image {
            west,
            north,
            width,
            pixels,
        }
    }

    /// The positions are the centers of cells from `gdaltransform`. All cells around them have the
    /// same colour.
    #[test]
    fn places_the_cells_on_the_map() {
        let image = rendered();
        for (longitude, latitude, expected) in [
            (5.127_513_805, 41.461_036_272, CLEAR),
            (9.196_009_246, 41.572_293_044, CLEAR),
            (11.003_472_775, 41.389_111_998, 2),
            (8.731_355_071, 41.576_346_550, 3),
            (8.778_996_267, 41.576_963_670, 4),
            (8.934_311_988, 41.551_618_252, 5),
            (9.100_728_950, 41.571_448_649, 8),
        ] {
            let x = (longitude / 360. + 0.5) * WORLD_PIXELS;
            let projected = f64::to_radians(latitude).tan().asinh();
            let y = (1. - projected / PI) / 2. * WORLD_PIXELS;
            let [x, y] = [x as u32 - image.west, y as u32 - image.north];
            let class = image.pixels[(y * image.width + x) as usize];
            assert_eq!(class, expected, "{latitude} {longitude}");
        }
    }

    #[test]
    fn renders_a_recorded_block() {
        let image = rendered();
        let mut counts = BTreeMap::new();
        for pixel in &image.pixels {
            *counts.entry(*pixel).or_insert(0) += 1;
        }
        let height = image.pixels.len() / image.width as usize;
        insta::assert_debug_snapshot!((image.width, height, counts));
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
        assert!(
            assert_ok!(read_classes(&[]))
                .iter()
                .all(|class| *class == NO_COVERAGE)
        );
    }

    #[test]
    fn rejects_damaged_blocks_without_a_panic() {
        let block = assert_some!(Block::new(3, 7));
        for length in [1, 100, BLOCK.len() / 2] {
            assert_err!(render(block, &BLOCK[..length]), "{length}");
        }
        for index in (0..BLOCK.len()).step_by(2_000) {
            let mut damaged = BLOCK.to_vec();
            damaged[index] ^= 0xFF;
            let _ = render(block, &damaged);
        }
    }
}
