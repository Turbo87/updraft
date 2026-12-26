//! Reads rain radar images of EUMETNET OPERA and renders them for a Web Mercator map.
//!
//! OPERA publishes a composite of the European weather radars as a cloud-optimized GeoTIFF. The
//! file consists of [blocks](Block) that a client can request separately. [`Layout`] reads their
//! positions from the start of the file. [`reduce()`] keeps only the colours of a block, and
//! [`render()`] draws a [map tile](MapTile) from these blocks. This crate does not manage requests or
//! stored blocks.

mod block;
mod layout;
mod projection;
mod render;

pub use block::{Block, blocks_around, visible_blocks};
pub use layout::{HEADER_BYTES, Layout};
pub use render::{MapTile, reduce, render};

/// The number of columns and rows of the composite. A cell is 1 km wide.
const GRID_SIZE: [u32; 2] = [3800, 4400];
/// The number of cells along each side of a block.
const BLOCK_SIZE: u32 = 512;
