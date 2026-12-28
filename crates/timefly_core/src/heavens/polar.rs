//! Where it is night: beyond the polar circles, with a band of dusk just outside each.

/// The polar circles' latitude (degrees): 90 less the tilt of the Earth's axis. The tilt has
/// swung between about 22 and 24.5 degrees over the Ice Ages; the game keeps today's.
pub const POLAR_CIRCLE_DEG: f64 = 66.56;
/// The dusk outside the circle, in a region (degrees of latitude): 30 km of flight.
pub const DUSK_DEG: f64 = 0.27;
/// The dusk outside the circle over the globe, which the fly crosses far faster.
pub const GLOBE_DUSK_DEG: f64 = 3.0;

fn dusk(lat_deg: f64, width_deg: f64) -> f32 {
    let t = ((lat_deg.abs() - (POLAR_CIRCLE_DEG - width_deg)) / width_deg).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

/// How much of the night there is in a region at latitude `lat_deg` of the era's frame: 0 in
/// daylight, 1 from the polar circle on.
pub fn night_share(lat_deg: f64) -> f32 {
    dusk(lat_deg, DUSK_DEG)
}

/// The same over the globe, near the dive.
pub fn globe_night_share(lat_deg: f64) -> f32 {
    dusk(lat_deg, GLOBE_DUSK_DEG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_night_beyond_the_polar_circles_and_day_everywhere_else() {
        for lat in [66.56, 69.65, 78.2, 90.0] {
            assert_eq!(night_share(lat), 1.0, "{lat}");
            assert_eq!(night_share(-lat), 1.0, "-{lat}");
            assert_eq!(globe_night_share(-lat), 1.0, "-{lat}");
        }
        // Reykjavik lies outside, as do all the places nearer the equator.
        for lat in [0.0, 45.0, 60.0, 64.15, 66.2] {
            assert_eq!(night_share(lat), 0.0, "{lat}");
            assert_eq!(night_share(-lat), 0.0, "-{lat}");
        }
        assert_eq!(globe_night_share(63.0), 0.0);
        let mut last = 0.0;
        for k in 0..=20 {
            let share = night_share(POLAR_CIRCLE_DEG - DUSK_DEG * (1.0 - f64::from(k) / 20.0));
            assert!(share >= last, "the dusk only deepens toward the pole");
            last = share;
        }
    }
}
