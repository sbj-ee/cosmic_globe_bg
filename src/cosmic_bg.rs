use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

const CONFIG_REL_DIR: &str = ".config/cosmic/com.system76.CosmicBackground/v1";

pub fn cosmic_bg_config_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("could not determine home directory")?;
    Ok(home.join(CONFIG_REL_DIR))
}

/// Parses the RON list in the `backgrounds` config file (e.g.
/// `[\n    "eDP-1",\n]`) into the output names it contains.
fn parse_backgrounds_list(contents: &str) -> Vec<String> {
    contents
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Resolves which config file(s) cosmic-bg actually reads its wallpaper from.
///
/// When `same-on-all` is true (or absent) that is the single `all` config.
/// When it is false, cosmic-bg ignores `all` entirely and uses a per-output
/// `output.<NAME>` config for each output listed in `backgrounds`.
pub fn active_config_paths() -> Result<Vec<PathBuf>> {
    let dir = cosmic_bg_config_dir()?;
    let all = dir.join("all");

    let same_on_all = std::fs::read_to_string(dir.join("same-on-all"))
        .map(|s| s.trim() != "false")
        .unwrap_or(true);
    if same_on_all {
        return Ok(vec![all]);
    }

    let listed = std::fs::read_to_string(dir.join("backgrounds"))
        .map(|s| parse_backgrounds_list(&s))
        .unwrap_or_default();
    let per_output: Vec<PathBuf> = listed
        .iter()
        .map(|name| dir.join(format!("output.{name}")))
        .filter(|p| p.exists())
        .collect();

    // Fall back to `all` rather than silently publishing nowhere.
    Ok(if per_output.is_empty() {
        vec![all]
    } else {
        per_output
    })
}

/// Picks whichever of bg_a.png / bg_b.png the current cosmic-bg config is
/// NOT already pointing at, so each publish targets a fresh file path
/// (rewriting the config's `source:` field is what reliably triggers
/// cosmic-bg to pick up the change).
pub fn next_output_path() -> Result<PathBuf> {
    let dir = crate::paths::cache_dir()?;
    let a = dir.join("bg_a.png");
    let b = dir.join("bg_b.png");

    for config_path in active_config_paths()? {
        let Ok(contents) = std::fs::read_to_string(&config_path) else {
            continue;
        };
        if contents.contains(a.to_string_lossy().as_ref()) {
            return Ok(b);
        }
    }
    Ok(a)
}

/// Rewrites the `source: Path("...")` line of `contents` to point at
/// `image_path`, leaving every other field untouched. Returns `None` if no
/// `source:` line was found.
fn replace_source_line(contents: &str, image_path: &Path) -> Option<String> {
    let mut found = false;
    let mut updated = String::with_capacity(contents.len() + 32);
    for line in contents.lines() {
        if line.trim_start().starts_with("source:") {
            found = true;
            let indent = &line[..line.len() - line.trim_start().len()];
            updated.push_str(indent);
            updated.push_str(&format!("source: Path(\"{}\"),\n", image_path.display()));
        } else {
            updated.push_str(line);
            updated.push('\n');
        }
    }
    found.then_some(updated)
}

/// Rewrites the `source:` field of every cosmic-bg config that is actually in
/// use to point at `image_path`, leaving every other field untouched.
pub fn publish(image_path: &Path) -> Result<()> {
    for config_path in active_config_paths()? {
        let contents = std::fs::read_to_string(&config_path).with_context(|| {
            format!(
                "could not read cosmic-bg config at {}",
                config_path.display()
            )
        })?;

        let updated = replace_source_line(&contents, image_path).with_context(|| {
            format!(
                "no 'source:' line found in {} - is cosmic-bg configured yet?",
                config_path.display()
            )
        })?;

        std::fs::write(&config_path, updated).with_context(|| {
            format!(
                "could not write cosmic-bg config at {}",
                config_path.display()
            )
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_CONFIG: &str = "(\n    output: \"all\",\n    source: Path(\"/usr/share/backgrounds/cosmic/orion.jpg\"),\n    filter_by_theme: true,\n    rotation_frequency: 300,\n)\n";

    #[test]
    fn replaces_source_line_and_preserves_the_rest() {
        let updated = replace_source_line(
            SAMPLE_CONFIG,
            Path::new("/home/u/.cache/cosmic_globe_bg/bg_a.png"),
        )
        .unwrap();
        assert!(updated.contains("source: Path(\"/home/u/.cache/cosmic_globe_bg/bg_a.png\"),"));
        assert!(updated.contains("output: \"all\","));
        assert!(updated.contains("rotation_frequency: 300,"));
        assert!(!updated.contains("orion.jpg"));
    }

    #[test]
    fn missing_source_line_is_reported() {
        assert!(
            replace_source_line("(\n    output: \"all\",\n)\n", Path::new("/x/bg_a.png")).is_none()
        );
    }

    #[test]
    fn parses_output_names_from_backgrounds_list() {
        assert_eq!(
            parse_backgrounds_list("[\n    \"eDP-1\",\n    \"DP-2\",\n]\n"),
            vec!["eDP-1".to_string(), "DP-2".to_string()]
        );
        assert!(parse_backgrounds_list("[\n]\n").is_empty());
    }
}
