mod base_map;
mod cosmic_bg;
mod geolocation;
mod overlay;
mod paths;
mod render;
mod screen;
mod solar;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use std::time::Duration;

const FALLBACK_GEOMETRY: (u32, u32) = (3840, 1920);

/// Renders a live day/night Earth map centered on your longitude and
/// publishes it as the COSMIC desktop background.
#[derive(Parser)]
struct Cli {
    /// Render once and write straight to this path instead of publishing to
    /// the live cosmic-bg config (for manual inspection during development).
    #[arg(long, value_name = "PATH")]
    dry_run: Option<PathBuf>,

    /// Output image geometry, WIDTHxHEIGHT. Defaults to the current COSMIC
    /// output's resolution (via `cosmic-randr`), so cosmic-bg's Zoom
    /// scaling has nothing to crop and a left-anchored overlay always
    /// stays fully on screen.
    #[arg(long, value_name = "WIDTHxHEIGHT")]
    geometry: Option<String>,

    /// Pixels of empty space to leave at the top of the image before
    /// drawing the date/time block, to clear panels/bars (COSMIC top
    /// panel + a layer-shell stock ticker, by default) that sit over the
    /// wallpaper.
    #[arg(long, default_value_t = 100)]
    top_offset: i32,

    /// How often (in seconds) to actually re-render the Earth map with
    /// xplanet. Runs in between reuse the cached render and only
    /// re-composite the date/time text, so on a fast refresh timer the
    /// published image only visibly changes where the clock does,
    /// instead of the whole wallpaper hard-cutting every run (cosmic-bg
    /// has no crossfade/transition support to smooth that over).
    #[arg(long, default_value_t = 900)]
    map_refresh_secs: u64,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let location = geolocation::fetch_location()?;
    eprintln!(
        "location: lat={:.4} lon={:.4}",
        location.latitude, location.longitude
    );

    let geometry = cli
        .geometry
        .unwrap_or_else(|| match screen::detect_resolution() {
            Ok((w, h)) => format!("{w}x{h}"),
            Err(e) => {
                eprintln!("warning: could not detect screen resolution ({e}); using fallback");
                format!("{}x{}", FALLBACK_GEOMETRY.0, FALLBACK_GEOMETRY.1)
            }
        });

    let cache_dir = paths::cache_dir()?;
    let xplanet_config = render::write_config(&cache_dir)?;

    let base_map = base_map::ensure(
        &cache_dir,
        &xplanet_config,
        location.longitude,
        &geometry,
        Duration::from_secs(cli.map_refresh_secs),
    )?;

    let output_path = match &cli.dry_run {
        Some(path) => path.clone(),
        None => cosmic_bg::next_output_path()?,
    };

    std::fs::copy(&base_map, &output_path)
        .with_context(|| format!("could not copy base map to {}", output_path.display()))?;

    overlay::overlay_datetime(&output_path, cli.top_offset, location)?;

    match &cli.dry_run {
        Some(path) => eprintln!("dry run complete: {}", path.display()),
        None => {
            cosmic_bg::publish(&output_path)?;
            eprintln!("published {}", output_path.display());
        }
    }

    Ok(())
}
