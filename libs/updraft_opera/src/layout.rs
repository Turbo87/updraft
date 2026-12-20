//! The index at the start of an OPERA GeoTIFF.

use crate::block::{Block, COLUMNS, ROWS};
use crate::{BLOCK_SIZE, GRID_SIZE};
use anyhow::{Context, Result, ensure};
use std::ops::Range;

/// The number of bytes at the start of a file that contain the index of the blocks.
///
/// The index of the recorded files ends after about 5.5 kB. The distance covers a longer list of
/// radars in the metadata.
pub const HEADER_BYTES: u64 = 8192;

const TAG_WIDTH: u16 = 256;
const TAG_HEIGHT: u16 = 257;
const TAG_BITS_PER_SAMPLE: u16 = 258;
const TAG_COMPRESSION: u16 = 259;
const TAG_SAMPLES_PER_PIXEL: u16 = 277;
const TAG_PLANAR_CONFIGURATION: u16 = 284;
const TAG_PREDICTOR: u16 = 317;
const TAG_TILE_WIDTH: u16 = 322;
const TAG_TILE_HEIGHT: u16 = 323;
const TAG_TILE_OFFSETS: u16 = 324;
const TAG_TILE_BYTE_COUNTS: u16 = 325;
const TAG_SAMPLE_FORMAT: u16 = 339;

const DEFLATE: u32 = 8;
const FLOAT: u32 = 3;

/// The positions of the 1 km blocks in one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The byte ranges in the order of the rows.
    blocks: Vec<Range<u64>>,
}

impl Layout {
    /// Reads the layout from the first [`HEADER_BYTES`] of a file.
    ///
    /// # Errors
    ///
    /// Returns an error if the header is incomplete, or if the file does not have the format and
    /// the size of the OPERA composite.
    pub fn parse(header: &[u8]) -> Result<Self> {
        let little_endian_tiff = header.starts_with(b"II*\0");
        ensure!(little_endian_tiff, "OPERA file is not a little-endian TIFF");
        let directory = Directory {
            header,
            start: u32_at(header, 4)? as usize,
        };
        let [width, height] = GRID_SIZE;
        for (tag, expected) in [
            (TAG_WIDTH, &[width][..]),
            (TAG_HEIGHT, &[height]),
            (TAG_BITS_PER_SAMPLE, &[32, 32]),
            (TAG_SAMPLE_FORMAT, &[FLOAT, FLOAT]),
            (TAG_COMPRESSION, &[DEFLATE]),
            (TAG_SAMPLES_PER_PIXEL, &[2]),
            (TAG_PLANAR_CONFIGURATION, &[1]),
            (TAG_PREDICTOR, &[1]),
            (TAG_TILE_WIDTH, &[BLOCK_SIZE]),
            (TAG_TILE_HEIGHT, &[BLOCK_SIZE]),
        ] {
            let values = directory.values(tag)?;
            let supported = values == expected;
            ensure!(supported, "Unsupported OPERA value {values:?} of tag {tag}");
        }
        let offsets = directory.values(TAG_TILE_OFFSETS)?;
        let lengths = directory.values(TAG_TILE_BYTE_COUNTS)?;
        let count = (COLUMNS * ROWS) as usize;
        let complete = offsets.len() == count && lengths.len() == count;
        ensure!(complete, "OPERA file does not have {count} blocks");
        let blocks = offsets.into_iter().zip(lengths).map(|(offset, length)| {
            let offset = u64::from(offset);
            offset..offset + u64::from(length)
        });
        Ok(Self {
            blocks: blocks.collect(),
        })
    }

    /// Returns the position of a block in the file in bytes.
    ///
    /// The range is empty for a block that the file omits, because it has no radar coverage.
    pub fn byte_range(&self, block: Block) -> Range<u64> {
        self.blocks[(block.row() * COLUMNS + block.column()) as usize].clone()
    }
}

/// A TIFF directory with 12-byte entries for its tags.
struct Directory<'a> {
    header: &'a [u8],
    start: usize,
}

impl Directory<'_> {
    /// Returns all values of a tag with 16-bit or 32-bit integers.
    fn values(&self, tag: u16) -> Result<Vec<u32>> {
        let entries = usize::from(u16_at(self.header, self.start)?);
        for index in 0..entries {
            let entry = self.start + 2 + index * 12;
            if u16_at(self.header, entry)? != tag {
                continue;
            }
            let size = match u16_at(self.header, entry + 2)? {
                3 => 2,
                4 => 4,
                other => anyhow::bail!("Unsupported type {other} of TIFF tag {tag}"),
            };
            let count = u32_at(self.header, entry + 4)? as usize;
            // The entry contains short values itself.
            let start = match count <= 4 / size {
                true => entry + 8,
                false => u32_at(self.header, entry + 8)? as usize,
            };
            let values = (0..count).map(|index| {
                let offset = start + index * size;
                match size {
                    2 => u16_at(self.header, offset).map(u32::from),
                    _ => u32_at(self.header, offset),
                }
            });
            return values.collect();
        }
        anyhow::bail!("OPERA file has no TIFF tag {tag}")
    }
}

fn u16_at(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(array_at(bytes, offset)?))
}

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(array_at(bytes, offset)?))
}

fn array_at<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N]> {
    let array = bytes.get(offset..).and_then(|bytes| bytes.first_chunk());
    array.copied().context("OPERA header is incomplete")
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::{assert_err, assert_ok, assert_some};

    const HEADER: &[u8] = include_bytes!("../../../testdata/opera/header.bin");

    #[test]
    fn reads_the_positions_of_the_blocks() {
        let layout = assert_ok!(Layout::parse(HEADER));
        assert_eq!(layout.blocks.len(), 72);
        let block = assert_some!(Block::new(3, 7));
        assert_eq!(layout.byte_range(block), 3_948_428..3_969_649);
    }

    #[test]
    fn rejects_incomplete_headers() {
        // The last values of the index end at byte 5469.
        for length in 0..5469 {
            assert_err!(Layout::parse(&HEADER[..length]), "{length}");
        }
        assert_ok!(Layout::parse(&HEADER[..5469]));
    }

    #[test]
    fn rejects_another_format() {
        let mut header = HEADER.to_vec();
        // The first entry of the directory is the width.
        let width = u32_at(HEADER, 4).unwrap() as usize + 2 + 8;
        header[width] += 1;
        let error = assert_err!(Layout::parse(&header)).to_string();
        insta::assert_snapshot!(error, @"Unsupported OPERA value [3801] of tag 256");
    }

    #[test]
    fn never_panics_on_damaged_headers() {
        for index in 0..HEADER.len() {
            let mut header = HEADER.to_vec();
            for byte in [0, 0x7F, 0xFF] {
                header[index] = byte;
                let _ = Layout::parse(&header);
            }
        }
    }
}
