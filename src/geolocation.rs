use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Deserialize)]
struct IpWhoIsResponse {
    success: bool,
    latitude: f64,
    longitude: f64,
}

/// A machine's location essentially never changes minute to minute, so
/// once cached we skip the live lookup entirely for this long — running
/// on a 1-minute refresh timer shouldn't mean hammering a free
/// third-party API every minute forever.
const CACHE_FRESH_FOR: Duration = Duration::from_secs(60 * 60);

/// Returns the current approximate location, from a free IP-geolocation
/// service. Reuses the on-disk cache without a network call if it's
/// still fresh; otherwise does a live lookup, falling back to a stale
/// cache if the live request fails (offline, rate-limited, etc.).
pub fn fetch_location() -> Result<Location> {
    if let Some(loc) = load_fresh_cache() {
        return Ok(loc);
    }
    match fetch_from_api() {
        Ok(loc) => {
            if let Err(e) = save_cache(&loc) {
                eprintln!("warning: could not cache location: {e}");
            }
            Ok(loc)
        }
        Err(e) => {
            eprintln!("warning: live geolocation lookup failed ({e}); trying cached location");
            load_cache()
                .context("live geolocation lookup failed and no cached location is available")
        }
    }
}

fn fetch_from_api() -> Result<Location> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("cosmic-globe-bg")
        .build()?;
    let resp: IpWhoIsResponse = client
        .get("https://ipwho.is/")
        .send()?
        .error_for_status()?
        .json()?;
    if !resp.success {
        bail!("ipwho.is lookup was unsuccessful");
    }
    Ok(Location {
        latitude: resp.latitude,
        longitude: resp.longitude,
    })
}

fn cache_path() -> Result<std::path::PathBuf> {
    Ok(crate::paths::cache_dir()?.join("location.json"))
}

fn save_cache(loc: &Location) -> Result<()> {
    std::fs::write(cache_path()?, serde_json::to_string(loc)?)?;
    Ok(())
}

fn load_cache() -> Result<Location> {
    let data = std::fs::read_to_string(cache_path()?)?;
    Ok(serde_json::from_str(&data)?)
}

fn load_fresh_cache() -> Option<Location> {
    let path = cache_path().ok()?;
    let age = std::fs::metadata(&path)
        .ok()?
        .modified()
        .ok()?
        .elapsed()
        .ok()?;
    if age < CACHE_FRESH_FOR {
        load_cache().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipwhois_response() {
        let json = r#"{"ip":"1.2.3.4","success":true,"latitude":51.5074,"longitude":-0.1278,"city":"London"}"#;
        let resp: IpWhoIsResponse = serde_json::from_str(json).unwrap();
        assert!(resp.success);
        assert_eq!(resp.latitude, 51.5074);
        assert_eq!(resp.longitude, -0.1278);
    }

    #[test]
    fn location_round_trips_through_json() {
        let loc = Location {
            latitude: 35.6762,
            longitude: 139.6503,
        };
        let json = serde_json::to_string(&loc).unwrap();
        let parsed: Location = serde_json::from_str(&json).unwrap();
        assert_eq!(loc, parsed);
    }
}
