use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn cache_dir() -> Result<PathBuf> {
    let dir = dirs::cache_dir()
        .context("could not determine cache directory")?
        .join("cosmic_globe_bg");
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("could not create cache directory {}", dir.display()))?;
    Ok(dir)
}
