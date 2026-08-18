use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Bundled at compile time so the binary works from any install location
/// (in particular, from under a systemd unit) without needing the source
/// tree to be present at runtime.
const XPLANET_CONFIG: &str = include_str!("../xplanet/cosmic_globe.conf");

pub struct RenderOptions {
    pub longitude: f64,
    pub geometry: String,
    pub config_path: PathBuf,
}

/// Wraps a longitude to the [-180, 180] range xplanet expects.
pub fn normalize_longitude(lon: f64) -> f64 {
    let mut l = lon % 360.0;
    if l > 180.0 {
        l -= 360.0;
    } else if l < -180.0 {
        l += 360.0;
    }
    l
}

/// Writes the bundled xplanet config to `cache_dir` and returns its path.
pub fn write_config(cache_dir: &Path) -> Result<PathBuf> {
    let path = cache_dir.join("cosmic_globe.conf");
    std::fs::write(&path, XPLANET_CONFIG)
        .with_context(|| format!("could not write xplanet config to {}", path.display()))?;
    Ok(path)
}

/// Renders the day/night Earth map centered on `opts.longitude` to `output_path`.
pub fn render_map(opts: &RenderOptions, output_path: &Path) -> Result<()> {
    let lon = normalize_longitude(opts.longitude);
    let config_path = opts
        .config_path
        .to_str()
        .context("xplanet config path is not valid UTF-8")?;
    let output = output_path
        .to_str()
        .context("output path is not valid UTF-8")?;

    let status = Command::new("xplanet")
        .args([
            "-body",
            "earth",
            "-projection",
            "rectangular",
            "-config",
            config_path,
            "-geometry",
            &opts.geometry,
            "-longitude",
            &lon.to_string(),
            "-latitude",
            "0",
            "-num_times",
            "1",
            "-output",
            output,
        ])
        .status()
        .context(
            "failed to launch xplanet - is it installed? (sudo apt install xplanet xplanet-images)",
        )?;

    if !status.success() {
        bail!("xplanet exited with {status}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_within_range_is_unchanged() {
        assert_eq!(normalize_longitude(0.0), 0.0);
        assert_eq!(normalize_longitude(179.9), 179.9);
        assert_eq!(normalize_longitude(-179.9), -179.9);
    }

    #[test]
    fn normalize_wraps_positive_overflow() {
        assert_eq!(normalize_longitude(180.0), 180.0);
        assert_eq!(normalize_longitude(181.0), -179.0);
        assert_eq!(normalize_longitude(360.0), 0.0);
        assert_eq!(normalize_longitude(540.0), 180.0);
    }

    #[test]
    fn normalize_wraps_negative_overflow() {
        assert_eq!(normalize_longitude(-181.0), 179.0);
        assert_eq!(normalize_longitude(-360.0), 0.0);
        assert_eq!(normalize_longitude(-540.0), -180.0);
    }
}
