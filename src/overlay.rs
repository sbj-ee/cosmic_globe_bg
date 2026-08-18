use ab_glyph::{FontRef, PxScale};
use anyhow::{Context, Result};
use image::Rgba;
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut};
use imageproc::rect::Rect;
use std::path::Path;

const FONT_PATH: &str = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf";
const MARGIN: i32 = 28;
const LINE_HEIGHT: i32 = 40;
const BLOCK_WIDTH: u32 = 480;

/// Draws the current local date/time (plus UTC) in the top-left corner of
/// the image at `image_path`, overwriting it in place. `top_offset` pixels
/// are left clear above the text block, so it can be pushed down below
/// panels/bars (e.g. a COSMIC top panel + a layer-shell stock ticker) that
/// sit over the wallpaper.
pub fn overlay_datetime(image_path: &Path, top_offset: i32) -> Result<()> {
    let mut img = image::open(image_path)
        .with_context(|| format!("failed to open rendered image {}", image_path.display()))?
        .to_rgba8();

    let font_data =
        std::fs::read(FONT_PATH).with_context(|| format!("could not read font at {FONT_PATH}"))?;
    let font = FontRef::try_from_slice(&font_data).context("invalid font data")?;

    let now_local = chrono::Local::now();
    let now_utc = chrono::Utc::now();
    let lines = [
        now_local.format("%A, %B %-d, %Y").to_string(),
        now_local.format("%-I:%M %p %Z").to_string(),
        now_utc.format("%H:%M UTC").to_string(),
    ];

    let block_top = top_offset + MARGIN / 2;
    let block_height = (MARGIN * 2 + LINE_HEIGHT * lines.len() as i32) as u32;
    draw_filled_rect_mut(
        &mut img,
        Rect::at(MARGIN / 2, block_top).of_size(BLOCK_WIDTH, block_height),
        Rgba([0, 0, 0, 140]),
    );

    let scale = PxScale::from(34.0);
    for (i, line) in lines.iter().enumerate() {
        let y = top_offset + MARGIN + i as i32 * LINE_HEIGHT;
        draw_text_mut(
            &mut img,
            Rgba([255, 255, 255, 255]),
            MARGIN,
            y,
            scale,
            &font,
            line,
        );
    }

    img.save(image_path)
        .with_context(|| format!("failed to save overlaid image to {}", image_path.display()))?;
    Ok(())
}
