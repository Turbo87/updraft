use claims::{assert_err, assert_ok};
use image_webp::{ColorType, WebPEncoder};
use updraft_terrain::TerrainTile;

fn webp(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let encoder = WebPEncoder::new(&mut bytes);
    assert_ok!(encoder.encode(pixels, width, height, ColorType::Rgb8));
    bytes
}

#[test]
fn decodes_terrarium_without_rounding() {
    let bytes = webp(2, 2, &[127, 255, 128, 128, 0, 0, 128, 1, 0, 128, 2, 0]);
    let tile = assert_ok!(TerrainTile::decode(&bytes));
    assert_eq!(tile.elevation(0, 0), -0.5);
    assert_eq!(tile.elevation(1, 1), 2.0);
}

#[test]
fn rejects_corrupt_and_non_square_tiles() {
    assert_err!(TerrainTile::decode(b"invalid webp"));
    assert_err!(TerrainTile::decode(&webp(2, 1, &[128; 6])));
}

#[test]
fn half_size_averages_each_block_of_four_pixels() {
    let meters = |meters: i32| {
        let [_, _, high, low] = (meters + 32768).to_be_bytes();
        [high, low, 0]
    };
    let rows = [
        [0, 1, 100, 100],
        [2, 3, 100, 100],
        [-100, -100, 0, 0],
        [-100, -100, 0, 1],
    ];
    let pixels: Vec<u8> = rows
        .as_flattened()
        .iter()
        .flat_map(|&m| meters(m))
        .collect();
    let tile = assert_ok!(TerrainTile::decode(&webp(4, 4, &pixels)));
    let half = assert_ok!(TerrainTile::decode(&assert_ok!(tile.half_size_webp())));
    assert_eq!(half.size, 2);
    let elevations = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(x, y)| half.elevation(x, y));
    assert_eq!(elevations, [1.5, 100.0, -100.0, 0.25]);
}

#[test]
fn half_size_rejects_an_odd_tile_size() {
    let tile = assert_ok!(TerrainTile::decode(&webp(1, 1, &[128, 0, 0])));
    assert_err!(tile.half_size_webp());
}
