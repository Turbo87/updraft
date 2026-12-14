//! Builds the `updraft-sdf` `MapLibre` spritesheet from the SVG sources in
//! `sprites/`. The generated `.png`/`.json` files are committed under
//! `frontend/static/sprites/` and served to `MapLibre` as an SDF sprite so
//! icons can be recolored and haloed at render time.

use anyhow::Context;
use spreet::resvg::tiny_skia::Pixmap;
use spreet::{Sprite, Spritesheet, get_svg_input_paths, load_svg, sprite_name};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Base name of the generated spritesheet.
pub const SPRITE_NAME: &str = "updraft-sdf";

/// Pixel ratio at which the distance fields are calculated.
///
/// `spreet` rounds distances outside the icon to almost whole pixels. A distance
/// field calculated at the pixel ratio of the spritesheet gives the icon halo
/// visible steps.
const SDF_PIXEL_RATIO: u8 = 16;

/// Directory holding the SVG sources for the spritesheet.
pub fn svg_source_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")
}

/// Directory where the committed spritesheet is served from by the frontend.
pub fn committed_output_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontend/static/sprites")
}

/// Generates the regular and retina SDF spritesheets from `svg_dir` into
/// `output_dir`.
pub fn generate(svg_dir: &Path, output_dir: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(output_dir).context("Failed to create output directory")?;

    generate_spritesheet(svg_dir, &output_dir.join(SPRITE_NAME), 1)
        .context("Failed to generate regular spritesheet")?;
    generate_spritesheet(svg_dir, &output_dir.join(format!("{SPRITE_NAME}@2x")), 2)
        .context("Failed to generate retina spritesheet")?;

    Ok(())
}

fn generate_spritesheet(svg_dir: &Path, output: &Path, pixel_ratio: u8) -> anyhow::Result<()> {
    let input_paths =
        get_svg_input_paths(svg_dir, false).context("Failed to read SVG input folder")?;

    let sprites = input_paths
        .iter()
        .map(|svg_path| {
            let tree = load_svg(svg_path).context("Failed to load SVG file")?;
            let sprite =
                Sprite::new_sdf(tree, pixel_ratio).context("Failed to create sprite from SVG")?;
            let name = sprite_name(svg_path, svg_dir)?;
            Ok((name, sprite))
        })
        .collect::<anyhow::Result<BTreeMap<String, Sprite>>>()?;

    let spritesheet = Spritesheet::build()
        .sprites(sprites)
        .make_sdf()
        .generate()
        .context("Failed to pack sprites into a spritesheet")?;

    let mut sheet = Pixmap::decode_png(&spritesheet.encode_png()?)
        .context("Failed to decode packed spritesheet")?;
    for svg_path in &input_paths {
        let tree = load_svg(svg_path).context("Failed to load SVG file")?;
        let sprite =
            Sprite::new_sdf(tree, SDF_PIXEL_RATIO).context("Failed to create sprite from SVG")?;
        let slot = &spritesheet.get_index()[&sprite_name(svg_path, svg_dir)?];
        let scale = u32::from(SDF_PIXEL_RATIO / pixel_ratio);
        copy_downsampled(sprite.pixmap(), scale, &mut sheet, slot.x, slot.y);
    }

    let image = oxipng::optimize_from_memory(&sheet.encode_png()?, &oxipng::Options::default())?;
    std::fs::write(output.with_extension("png"), image)?;

    let index_path = output
        .to_str()
        .context("Failed to convert output path to string")?;
    spritesheet.save_index(index_path, true)?;

    Ok(())
}

/// Copies `source` to `target` at `(x, y)`, reduced by the even factor `scale`.
///
/// Each target pixel gets a value from the center of its source block. An
/// average of the full block would round the corners of the distance field.
fn copy_downsampled(source: &Pixmap, scale: u32, target: &mut Pixmap, x: u32, y: u32) {
    let target_width = target.width();
    for row in 0..source.height() / scale {
        for column in 0..source.width() / scale {
            let pixel = source
                .pixel(column * scale + scale / 2, row * scale + scale / 2)
                .expect("source pixel is in bounds");
            target.pixels_mut()[((y + row) * target_width + x + column) as usize] = pixel;
        }
    }
}
