use crate::geolocation::Location;
use chrono::{DateTime, Local, NaiveDate};
use sunrise::{Coordinates, SolarDay, SolarEvent};

/// Local sunrise/sunset for `location` on `date`. Either field is `None`
/// if the event doesn't occur that day (e.g. polar day/night).
pub struct SunTimes {
    pub sunrise: Option<DateTime<Local>>,
    pub sunset: Option<DateTime<Local>>,
}

pub fn compute(location: Location, date: NaiveDate) -> Option<SunTimes> {
    let coords = Coordinates::new(location.latitude, location.longitude)?;
    let solar_day = SolarDay::new(coords, date);
    Some(SunTimes {
        sunrise: solar_day
            .event_time(SolarEvent::Sunrise)
            .map(|t| t.with_timezone(&Local)),
        sunset: solar_day
            .event_time(SolarEvent::Sunset)
            .map(|t| t.with_timezone(&Local)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_sunrise_before_sunset_at_mid_latitude() {
        let location = Location {
            latitude: 43.0887,
            longitude: -89.5262,
        };
        let date = NaiveDate::from_ymd_opt(2026, 8, 18).unwrap();
        let times = compute(location, date).unwrap();
        assert!(times.sunrise.unwrap() < times.sunset.unwrap());
    }

    #[test]
    fn invalid_coordinates_return_none() {
        let location = Location {
            latitude: 999.0,
            longitude: 0.0,
        };
        let date = NaiveDate::from_ymd_opt(2026, 8, 18).unwrap();
        assert!(compute(location, date).is_none());
    }
}
