//! Where this computer is, as far as Windows tells.
use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator};
use windows::Foundation::TimeSpan;

/// Latitude and longitude, rounded to about a kilometre. It may take a while, and is `None` when the
/// user does not let programs know.
pub fn look() -> Option<(f64, f64)> {
    if Geolocator::RequestAccessAsync().ok()?.join().ok()? != GeolocationAccessStatus::Allowed {
        return None;
    }
    let s = |n: i64| TimeSpan { Duration: n * 10_000_000 };
    let p = Geolocator::new().ok()?.GetGeopositionAsyncWithAgeAndTimeout(s(3600), s(15)).ok()?.join().ok()?.Coordinate().ok()?.Point().ok()?.Position().ok()?;
    let near = |v: f64| (v * 100.0).round() / 100.0;
    Some((near(p.Latitude), near(p.Longitude)))
}
