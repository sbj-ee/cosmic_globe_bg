use crate::render::{self, RenderOptions};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Everything that would force a fresh xplanet render if it changed.
#[derive(Serialize, Deserialize, PartialEq)]
struct BaseMapParams {
    longitude_rounded: i64,
    geometry: String,
}

impl BaseMapParams {
    fn new(longitude: f64, geometry: &str) -> Self {
        Self {
            longitude_rounded: (longitude * 100.0).round() as i64,
            geometry: geometry.to_string(),
        }
    }
}

/// Returns a base Earth map (no date/time overlay), rendering a fresh one
/// with xplanet only if the cached one is older than `max_age` or was
/// rendered for a different longitude/geometry; otherwise reuses the
/// cached file untouched.
///
/// The returned path is reused across calls — callers must copy it
/// elsewhere before drawing an overlay on top, rather than modifying it
/// in place.
pub fn ensure(
    cache_dir: &Path,
    config_path: &Path,
    longitude: f64,
    geometry: &str,
    max_age: Duration,
) -> Result<PathBuf> {
    let image_path = cache_dir.join("base_map.png");
    let meta_path = cache_dir.join("base_map_params.json");
    let params = BaseMapParams::new(longitude, geometry);

    if is_fresh(&image_path, &meta_path, &params, max_age) {
        return Ok(image_path);
    }

    render::render_map(
        &RenderOptions {
            longitude,
            geometry: geometry.to_string(),
            config_path: config_path.to_path_buf(),
        },
        &image_path,
    )?;
    std::fs::write(&meta_path, serde_json::to_string(&params)?)
        .context("could not write base map cache metadata")?;
    Ok(image_path)
}

fn is_fresh(
    image_path: &Path,
    meta_path: &Path,
    params: &BaseMapParams,
    max_age: Duration,
) -> bool {
    (|| -> Option<bool> {
        let age = std::fs::metadata(image_path)
            .ok()?
            .modified()
            .ok()?
            .elapsed()
            .ok()?;
        if age >= max_age {
            return Some(false);
        }
        let cached: BaseMapParams =
            serde_json::from_str(&std::fs::read_to_string(meta_path).ok()?).ok()?;
        Some(&cached == params)
    })()
    .unwrap_or(false)
}
