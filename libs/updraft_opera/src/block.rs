use crate::projection::GridPoint;
use crate::{BLOCK_SIZE, GRID_SIZE};
use std::f64::consts::PI;
use std::ops::RangeInclusive;
use std::sync::LazyLock;
use updraft_geo::{BoundingBox, LatLon};

pub(crate) const COLUMNS: u32 = GRID_SIZE[0].div_ceil(BLOCK_SIZE);
pub(crate) const ROWS: u32 = GRID_SIZE[1].div_ceil(BLOCK_SIZE);
/// The distance from the ownship to each edge of the area around it, in cells of 1 km.
const OWNSHIP_MARGIN: f64 = 300.;
/// The number of sections along each edge of an area for which its points are projected.
const SECTIONS: u32 = 32;
/// The number of pixels around the world in the images of the blocks.
///
/// A pixel is about 400 m wide in Central Europe. All images use the same pixel grid, so that
/// they have no gaps and no overlap between them.
pub(crate) const WORLD_PIXELS: f64 = 65_536.;

/// One of the 512 km wide squares of the composite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Block {
    column: u32,
    row: u32,
}

impl Block {
    /// Returns `None` for a block outside the composite.
    pub fn new(column: u32, row: u32) -> Option<Self> {
        (column < COLUMNS && row < ROWS).then_some(Self { column, row })
    }

    /// The position from west to east, which starts at 0.
    pub fn column(self) -> u32 {
        self.column
    }

    /// The position from north to south, which starts at 0.
    pub fn row(self) -> u32 {
        self.row
    }

    /// Returns the west, south, east, and north edge of the image of this block in degrees.
    ///
    /// The image is larger than the block, because the edges of the block are not parallel to the
    /// edges of a Web Mercator map.
    pub fn bounds(self) -> [f64; 4] {
        let PixelArea {
            west,
            north,
            width,
            height,
        } = self.pixel_area();
        let [west, east] = [west, west + width].map(longitude);
        let [north, south] = [north, north + height].map(latitude);
        [west, south, east, north]
    }

    /// Returns the pixels that the block touches.
    pub(crate) fn pixel_area(self) -> PixelArea {
        PIXEL_AREAS[(self.row * COLUMNS + self.column) as usize]
    }

    fn project_pixel_area(self) -> PixelArea {
        let [left, top] = [self.column, self.row].map(|index| f64::from(index * BLOCK_SIZE));
        let [right, bottom] = [(self.column, GRID_SIZE[0]), (self.row, GRID_SIZE[1])]
            .map(|(index, size)| f64::from(((index + 1) * BLOCK_SIZE).min(size)));
        let edges = (0..=SECTIONS).flat_map(|index| {
            let fraction = f64::from(index) / f64::from(SECTIONS);
            let column = left + fraction * (right - left);
            let row = top + fraction * (bottom - top);
            [(column, top), (column, bottom), (left, row), (right, row)]
        });
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for (column, row) in edges {
            let pixel = pixel(GridPoint { column, row }.position());
            for axis in 0..2 {
                min[axis] = min[axis].min(pixel[axis]);
                max[axis] = max[axis].max(pixel[axis]);
            }
        }
        let [west, north] = min.map(|edge| edge.floor() as u32);
        let [east, south] = max.map(|edge| edge.ceil() as u32);
        PixelArea {
            west,
            north,
            width: east - west,
            height: south - north,
        }
    }
}

/// The pixel areas of all blocks in the order of the rows.
static PIXEL_AREAS: LazyLock<Vec<PixelArea>> =
    LazyLock::new(|| all_blocks().map(Block::project_pixel_area).collect());

/// An area of the map in pixels from the north-west corner of the world.
#[derive(Clone, Copy)]
pub(crate) struct PixelArea {
    pub west: u32,
    pub north: u32,
    pub width: u32,
    pub height: u32,
}

/// Returns the position of a point on the map in pixels.
fn pixel(position: LatLon) -> [f64; 2] {
    let x = position.longitude().as_degrees() / 360. + 0.5;
    let projected = position.latitude().as_radians().tan().asinh();
    [x, (1. - projected / PI) / 2.].map(|share| share * WORLD_PIXELS)
}

pub(crate) fn longitude(x: u32) -> f64 {
    f64::from(x) / WORLD_PIXELS * 360. - 180.
}

pub(crate) fn latitude(y: u32) -> f64 {
    let projected = PI * (1. - 2. * f64::from(y) / WORLD_PIXELS);
    projected.sinh().atan().to_degrees()
}

/// Returns the blocks that cover 300 km in each direction, from the ownship outward.
///
/// The order starts at the block of the ownship and not at its position. Requests in this order
/// therefore do not show the exact position. The list is empty far outside the composite.
pub fn blocks_around(ownship: LatLon) -> Vec<Block> {
    let GridPoint { column, row } = GridPoint::from_position(ownship);
    let range = |center| index(center - OWNSHIP_MARGIN)..=index(center + OWNSHIP_MARGIN);
    let mut blocks = blocks(range(column), range(row));
    sort_outward(&mut blocks, [column, row]);
    blocks
}

/// Returns the blocks in the visible map, from its center outward.
///
/// The list is empty for a map outside the composite.
pub fn visible_blocks(viewport: BoundingBox) -> Vec<Block> {
    let [south, west] = [viewport.south(), viewport.west()].map(|edge| edge.as_degrees());
    let height = viewport.latitude_span().as_degrees();
    let width = viewport.longitude_span().as_degrees();
    let project = |x: f64, y: f64| {
        let position = LatLon::from_degrees(south + y * height, west + x * width);
        GridPoint::from_position(position)
    };
    let share = |index| f64::from(index) / f64::from(SECTIONS);
    let mut visible = Vec::new();
    for (x, y) in (0..=SECTIONS).flat_map(|x| (0..=SECTIONS).map(move |y| (x, y))) {
        let GridPoint { column, row } = project(share(x), share(y));
        for block in blocks(index(column)..=index(column), index(row)..=index(row)) {
            if !visible.contains(&block) {
                visible.push(block);
            }
        }
    }
    let center = project(0.5, 0.5);
    sort_outward(&mut visible, [center.column, center.row]);
    visible
}

/// Returns the column or the row of the block that contains a cell. It can be outside the
/// composite.
fn index(cell: f64) -> i32 {
    (cell / f64::from(BLOCK_SIZE)).floor() as i32
}

/// Returns the blocks of these columns and rows without those outside the composite.
fn blocks(columns: RangeInclusive<i32>, rows: RangeInclusive<i32>) -> Vec<Block> {
    let blocks = all_blocks().filter(|block| {
        columns.contains(&(block.column as i32)) && rows.contains(&(block.row as i32))
    });
    blocks.collect()
}

/// Returns all blocks in the order of the rows.
fn all_blocks() -> impl Iterator<Item = Block> {
    (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| Block { column, row }))
}

/// Sorts the blocks in square rings around the block that contains the cell `center`.
fn sort_outward(blocks: &mut [Block], center: [f64; 2]) {
    let [center_column, center_row] = center.map(index);
    blocks.sort_by_key(|block| {
        let columns = center_column.abs_diff(block.column as i32);
        columns.max(center_row.abs_diff(block.row as i32))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_lt, assert_some};
    use updraft_units::Angle;

    fn around(latitude: f64, longitude: f64) -> Vec<[u32; 2]> {
        coordinates(blocks_around(LatLon::from_degrees(latitude, longitude)))
    }

    fn visible([west, south, east, north]: [f64; 4]) -> Vec<[u32; 2]> {
        let [south, north, west, east] = [south, north, west, east].map(Angle::from_degrees);
        coordinates(visible_blocks(BoundingBox::new(south, north, west, east)))
    }

    fn coordinates(blocks: Vec<Block>) -> Vec<[u32; 2]> {
        let blocks = blocks.into_iter();
        blocks.map(|block| [block.column(), block.row()]).collect()
    }

    #[test]
    fn covers_the_area_around_the_ownship_outward() {
        // The ownship is in the cell 1914/2600.
        assert_eq!(around(50.5, 9.5), [[3, 5], [3, 4], [4, 4], [4, 5]]);
        assert_eq!(around(-23., 18.), [] as [[u32; 2]; 0]);
        assert_eq!(around(-55., -170.), [] as [[u32; 2]; 0]);
    }

    /// The requests must not show where in this area the ownship is.
    #[test]
    fn nearby_positions_cause_the_same_requests() {
        assert_eq!(around(50.5, 9.5), around(50.6, 9.7));
    }

    #[test]
    fn covers_the_visible_map() {
        assert_eq!(visible([9., 50., 9.5, 50.5]), [[3, 5]]);
        assert_eq!(visible([17., -24., 19., -22.]), [] as [[u32; 2]; 0]);
        assert_eq!(visible([179., 1., -179., 2.]), [] as [[u32; 2]; 0]);
        assert_eq!(visible([-60., 25., 80., 75.]).len(), 72);
    }

    #[test]
    fn the_image_covers_the_block() {
        for (column, row) in [(0, 0), (3, 5), (7, 8)] {
            let block = assert_some!(Block::new(column, row));
            let [west, south, east, north] = block.bounds();
            let cells = [0., 0.5, 1.].map(|share| share * f64::from(BLOCK_SIZE - 1));
            for (x, y) in cells.iter().flat_map(|x| cells.map(|y| (*x, y))) {
                let column = f64::from(column * BLOCK_SIZE) + x;
                let row = f64::from(row * BLOCK_SIZE) + y;
                if column > f64::from(GRID_SIZE[0]) || row > f64::from(GRID_SIZE[1]) {
                    continue;
                }
                let position = GridPoint { column, row }.position();
                let [latitude, longitude] =
                    [position.latitude(), position.longitude()].map(|angle| angle.as_degrees());
                assert!((west..=east).contains(&longitude), "{longitude}");
                assert!((south..=north).contains(&latitude), "{latitude}");
            }
            assert_lt!(
                block.pixel_area().width.max(block.pixel_area().height),
                4096
            );
        }
        claims::assert_none!(Block::new(8, 0));
        claims::assert_none!(Block::new(0, 9));
    }
}
