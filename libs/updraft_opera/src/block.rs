use crate::projection::GridPoint;
use crate::{BLOCK_SIZE, GRID_SIZE};
use std::ops::RangeInclusive;
use updraft_geo::{BoundingBox, LatLon};

pub(crate) const COLUMNS: u32 = GRID_SIZE[0].div_ceil(BLOCK_SIZE);
pub(crate) const ROWS: u32 = GRID_SIZE[1].div_ceil(BLOCK_SIZE);
/// The distance from the ownship to each edge of the area around it, in cells of 1 km.
const OWNSHIP_MARGIN: f64 = 300.;
/// The number of sections along each edge of an area for which its points are projected.
const SECTIONS: u32 = 32;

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

    /// Returns the block that contains a cell of the composite.
    pub(crate) fn containing(column: u32, row: u32) -> Self {
        Self {
            column: column / BLOCK_SIZE,
            row: row / BLOCK_SIZE,
        }
    }

    /// Returns the position in the order of the rows, which starts at 0.
    pub(crate) fn index(self) -> usize {
        (self.row * COLUMNS + self.column) as usize
    }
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
    use claims::{assert_none, assert_some};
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
    fn has_only_the_blocks_of_the_composite() {
        assert_some!(Block::new(7, 8));
        assert_none!(Block::new(8, 0));
        assert_none!(Block::new(0, 9));
    }
}
