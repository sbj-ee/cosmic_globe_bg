use anyhow::{Context, Result, bail};
use std::process::Command;

/// Detects the current resolution of the enabled COSMIC output via
/// `cosmic-randr list --kdl`, e.g. `mode 2560 1440 59951 current=#true`.
///
/// Rendering the map at this exact resolution (rather than a fixed
/// aspect ratio) means cosmic-bg's "Zoom" scaling has nothing to crop,
/// so a left-anchored overlay never ends up outside the visible area.
pub fn detect_resolution() -> Result<(u32, u32)> {
    let output = Command::new("cosmic-randr")
        .args(["list", "--kdl"])
        .output()
        .context("failed to run cosmic-randr")?;
    if !output.status.success() {
        bail!("cosmic-randr exited with {}", output.status);
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_current_mode(&stdout).context("no current mode found in cosmic-randr output")
}

fn parse_current_mode(kdl: &str) -> Option<(u32, u32)> {
    for line in kdl.lines() {
        let line = line.trim();
        if !line.starts_with("mode ") || !line.contains("current=#true") {
            continue;
        }
        let mut fields = line.split_whitespace();
        fields.next(); // "mode"
        let width: u32 = fields.next()?.parse().ok()?;
        let height: u32 = fields.next()?.parse().ok()?;
        return Some((width, height));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_KDL: &str = r#"
output "DP-1" enabled=#true {
  modes {
    mode 2560 1440 59951 current=#true preferred=#true
    mode 2560 1080 60000
  }
}
"#;

    #[test]
    fn parses_current_mode() {
        assert_eq!(parse_current_mode(SAMPLE_KDL), Some((2560, 1440)));
    }

    #[test]
    fn missing_current_mode_returns_none() {
        let kdl = "mode 1920 1080 60000\nmode 1280 720 60000\n";
        assert_eq!(parse_current_mode(kdl), None);
    }
}
