//! Where the player is in the real world, as their device tells it, and how high over it the fly
//! arrives (pure logic; the browser's location is read by the game's `geolocation`).
//!
//! A phone knows its place to a few metres, a desktop often only to kilometres. The fly stops
//! higher over a rougher place (owner, 2026-12-22), so that wherever the player really is lies
//! in the view below, instead of the game showing the wrong street close up.

use super::altitudes::REGION_EMERGE_TO_M;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};

/// The lowest arrival (m above the ground): over the rooftops and treetops, low enough to pick
/// out a neighbourhood.
pub const ARRIVAL_MIN_AGL_M: f64 = 200.0;
/// The highest arrival (m): where a dive comes out of the region's cloud.
pub const ARRIVAL_MAX_AGL_M: f64 = REGION_EMERGE_TO_M;
/// The arrival's height over the ground as a multiple of the place's uncertainty: from three
/// radii up, the whole circle the player may be in spans under 40° below the fly.
pub const ARRIVAL_AGL_PER_ACCURACY: f64 = 3.0;
/// A place known no better than this (m) is rough: the player is told why they are so high.
pub const ROUGH_ACCURACY_M: f64 = 1_000.0;

/// The player's place on today's globe. It has no `Debug`, so it cannot reach a log by accident.
#[derive(Copy, Clone, PartialEq)]
pub struct Fix {
    lat_deg: f64,
    lon_deg: f64,
    accuracy_m: f64,
}

impl Fix {
    /// The place a device reports: latitude and longitude (degrees) and the radius (m) it is
    /// sure of. `None` for coordinates that are no place on Earth. A radius that makes no sense
    /// counts as not knowing at all, never as an exact place.
    pub fn new(lat_deg: f64, lon_deg: f64, accuracy_m: f64) -> Option<Fix> {
        let on_earth = lat_deg.abs() <= 90.0 && lon_deg.abs() <= 180.0;
        on_earth.then_some(Fix {
            lat_deg,
            lon_deg,
            accuracy_m: if accuracy_m >= 0.0 {
                accuracy_m
            } else {
                f64::INFINITY
            },
        })
    }

    /// The direction of the place on today's globe.
    pub fn dir(&self) -> RenderDir {
        geo_to_render(latlon_to_geo(self.lat_deg, self.lon_deg))
    }

    /// The radius (m) the device is sure of.
    pub fn accuracy_m(&self) -> f64 {
        self.accuracy_m
    }

    /// Whether the place is only roughly known ([`ROUGH_ACCURACY_M`]).
    pub fn is_rough(&self) -> bool {
        self.accuracy_m >= ROUGH_ACCURACY_M
    }

    /// How high above the ground (m) the fly arrives over the place.
    pub fn arrival_agl_m(&self) -> f64 {
        (self.accuracy_m * ARRIVAL_AGL_PER_ACCURACY).clamp(ARRIVAL_MIN_AGL_M, ARRIVAL_MAX_AGL_M)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::globe::GlobeFlight;

    fn agl(accuracy_m: f64) -> f64 {
        Fix::new(51.5, -0.12, accuracy_m).unwrap().arrival_agl_m()
    }

    #[test]
    fn a_rougher_place_is_seen_from_higher_up() {
        // A phone outdoors, and a laptop placed by its Wi-Fi: right over the place.
        assert_eq!(agl(5.0), ARRIVAL_MIN_AGL_M);
        assert_eq!(agl(60.0), ARRIVAL_MIN_AGL_M);
        // A city district, then a city placed by its internet address.
        assert_eq!(agl(1_000.0), 3_000.0);
        assert_eq!(agl(25_000.0), 75_000.0);
        // No idea: as high as a dive arrives, never past the region's ceiling.
        assert_eq!(agl(500_000.0), ARRIVAL_MAX_AGL_M);
        let mut last = 0.0;
        for k in 0..60 {
            let here = agl(1.3_f64.powi(k));
            assert!(here >= last, "{k}");
            last = here;
        }
    }

    #[test]
    fn a_senseless_radius_is_no_exact_place() {
        for accuracy_m in [f64::NAN, f64::INFINITY, -1.0] {
            assert_eq!(agl(accuracy_m), ARRIVAL_MAX_AGL_M, "{accuracy_m}");
            assert!(Fix::new(0.0, 0.0, accuracy_m).unwrap().is_rough());
        }
        assert!(!Fix::new(0.0, 0.0, 999.0).unwrap().is_rough());
    }

    #[test]
    fn only_places_on_earth_are_places() {
        for (lat, lon) in [
            (f64::NAN, 0.0),
            (0.0, f64::NAN),
            (90.1, 0.0),
            (0.0, -180.1),
            (f64::INFINITY, 0.0),
        ] {
            assert!(Fix::new(lat, lon, 10.0).is_none(), "{lat} {lon}");
        }
        for (lat, lon) in [(90.0, 0.0), (-90.0, 180.0), (-33.87, 151.21)] {
            let fix = Fix::new(lat, lon, 10.0).unwrap();
            let globe = GlobeFlight::start(lat, lon);
            assert!((fix.dir().0 - globe.dir).length() < 1e-12, "{lat} {lon}");
        }
    }
}
