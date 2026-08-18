use crate::geolocation::Location;
use crate::solar;
use ab_glyph::{FontRef, PxScale};
use anyhow::{Context, Result};
use image::Rgba;
use imageproc::drawing::draw_text_mut;
use std::path::Path;

const FONT_PATH: &str = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf";
const MARGIN: i32 = 20;
const LINE_HEIGHT: i32 = 26;
const FONT_SCALE: f32 = 22.0;
const TEXT_COLOR: Rgba<u8> = Rgba([0, 255, 60, 255]);
const SHADOW_COLOR: Rgba<u8> = Rgba([0, 0, 0, 200]);

/// Draws the current local date/time (plus UTC, sunrise, and sunset) in
/// the top-left corner of the image at `image_path`, overwriting it in
/// place, as bright green monospace text with a soft drop shadow for
/// legibility (no background box). `top_offset` pixels are left clear
/// above the text block, so it can be pushed down below panels/bars
/// (e.g. a COSMIC top panel + a layer-shell stock ticker) that sit over
/// the wallpaper.
pub fn overlay_datetime(image_path: &Path, top_offset: i32, location: Location) -> Result<()> {
    let mut img = image::open(image_path)
        .with_context(|| format!("failed to open rendered image {}", image_path.display()))?
        .to_rgba8();

    let font_data =
        std::fs::read(FONT_PATH).with_context(|| format!("could not read font at {FONT_PATH}"))?;
    let font = FontRef::try_from_slice(&font_data).context("invalid font data")?;

    let now_local = chrono::Local::now();
    let now_utc = chrono::Utc::now();
    let sun_times = solar::compute(location, now_local.date_naive());
    let fmt_sun_time = |t: Option<chrono::DateTime<chrono::Local>>| match t {
        Some(t) => t.format("%-I:%M %p").to_string(),
        None => "--:-- --".to_string(),
    };

    let lines = [
        now_local.format("%A, %B %-d, %Y").to_string(),
        now_local.format("%-I:%M %p %Z").to_string(),
        now_utc.format("%H:%M UTC").to_string(),
        format!(
            "Sunrise {}",
            fmt_sun_time(sun_times.as_ref().and_then(|s| s.sunrise))
        ),
        format!(
            "Sunset  {}",
            fmt_sun_time(sun_times.as_ref().and_then(|s| s.sunset))
        ),
    ];

    let scale = PxScale::from(FONT_SCALE);
    for (i, line) in lines.iter().enumerate() {
        let y = top_offset + MARGIN + i as i32 * LINE_HEIGHT;
        draw_text_mut(
            &mut img,
            SHADOW_COLOR,
            MARGIN + 1,
            y + 1,
            scale,
            &font,
            line,
        );
        draw_text_mut(&mut img, TEXT_COLOR, MARGIN, y, scale, &font, line);
    }

    img.save(image_path)
        .with_context(|| format!("failed to save overlaid image to {}", image_path.display()))?;
    Ok(())
}
