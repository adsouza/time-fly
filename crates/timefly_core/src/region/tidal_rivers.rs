//! Tidal rivers known by name: arms of the sea between river banks. The survey cuts them into the
//! relief, which has no bed for them ([`channel_depth_m`] gives the depth of their channel), and
//! the animals of river and sea meet in them ([`holds`]).

use bevy_math::DVec2;

use crate::deep_time::YearsBp;
use crate::region::frame::EARTH_RADIUS_M;

/// A river the tide fills: its middle `line` (latitude and longitude, degrees).
struct TidalRiver {
    line: &'static [[f64; 2]],
    /// The depth (m) of its channel, within the first of `reach_m` of the line; there is no more
    /// of it past the second.
    channel_m: f64,
    reach_m: [f64; 2],
}

/// The Hudson from the Battery to Hastings: 12 to 18 m deep off Manhattan (NOAA chart 12335),
/// brackish, with whales and dolphins that follow the fish up from the harbour.
const RIVERS: [TidalRiver; 1] = [TidalRiver {
    line: &[
        [40.7000, -74.0280],
        [40.7400, -74.0170],
        [40.7650, -74.0085],
        [40.8020, -73.9830],
        [40.8500, -73.9540],
        [40.8800, -73.9350],
        [40.9300, -73.9150],
        [40.9900, -73.8950],
    ],
    channel_m: 14.0,
    reach_m: [600.0, 1_500.0],
}];
/// The sea has stood in these rivers' valleys for about this long (years).
const FILLED_Y: f64 = 6_000.0;

impl TidalRiver {
    /// How far (m) `lat`, `lon` lies from its line.
    fn away_m(&self, lat: f64, lon: f64) -> f64 {
        let to_m = EARTH_RADIUS_M.to_radians();
        let at =
            |[la, lo]: [f64; 2]| DVec2::new((lo - lon) * lat.to_radians().cos(), la - lat) * to_m;
        self.line
            .windows(2)
            .map(|ends| {
                let (a, b) = (at(ends[0]), at(ends[1]));
                let along = b - a;
                let t = (-a.dot(along) / along.length_squared()).clamp(0.0, 1.0);
                (a + along * t).length()
            })
            .fold(f64::INFINITY, f64::min)
    }
}

/// How deep (m) the channel is at `lat`, `lon`, easing to nothing at the river's ends; `None`
/// away from a named river.
pub fn channel_depth_m(lat: f64, lon: f64) -> Option<f64> {
    RIVERS.iter().find_map(|river| {
        let [full, none] = river.reach_m;
        let share = ((none - river.away_m(lat, lon)) / (none - full)).clamp(0.0, 1.0);
        (share > 0.0).then_some(river.channel_m * share)
    })
}

/// Whether a named tidal river or its banks lie at `lat`, `lon` at an age.
pub fn holds(YearsBp(age): YearsBp, lat: f64, lon: f64) -> bool {
    age <= FILLED_Y && channel_depth_m(lat, lon).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hudson_is_deep_off_manhattan_and_ends_at_its_banks() {
        for (lat, lon) in [
            (40.7250, -74.0210),
            (40.8020, -73.9840),
            (40.8505, -73.9535),
        ] {
            assert_eq!(channel_depth_m(lat, lon), Some(14.0), "{lat} {lon}");
            assert!(holds(YearsBp(0.0), lat, lon) && holds(YearsBp(417.0), lat, lon));
            assert!(!holds(YearsBp(20_000.0), lat, lon));
        }
        // Riverside Park's bank is the river's; Central Park, the East River and the ocean not.
        assert!(holds(YearsBp(0.0), 40.8020, -73.9735));
        for (lat, lon) in [
            (40.7850, -73.9620),
            (40.7600, -73.9580),
            (40.5500, -73.9500),
        ] {
            assert!(!holds(YearsBp(0.0), lat, lon), "{lat} {lon}");
        }
        // It shoals toward its ends without a step.
        let mut last = 14.0;
        for k in 0..200 {
            let lat = 40.9900 + f64::from(k) * 0.0001;
            let depth = channel_depth_m(lat, -73.8950).unwrap_or(0.0);
            assert!(depth <= last && last - depth < 0.3, "{lat}: {depth}");
            last = depth;
        }
        assert_eq!(last, 0.0);
    }
}
