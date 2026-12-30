//! How thinly people lived north of the polar circle before the modern age.
//!
//! HYDE can't say. It starts at 10,000 BCE, and its grids round fewer than about 3 people in
//! 100 km² to nobody, which is nearly the whole Arctic until 1500 CE. So from the day people
//! reach a place there (the [arrival table](super::arrival)) until [`UNTIL_CE`], it holds at
//! least [`DENSITY_PER_KM2`]: a few camps in a region, most by water. The Ice Age needs the same
//! number, since the sites of its coldest part are few (Pitulko and Pavlova 2023, Quaternary 6,
//! 56).

use super::LandUseSample;
use crate::deep_time::YearCe;

/// The polar circle, where the arrival table's Arctic landmasses begin.
pub const POLAR_CIRCLE_DEG: f64 = 66.5;
/// A fifth of what foragers elsewhere are given
/// ([`crate::settlement::params::FALLBACK_FORAGING_DENSITY`]): one band to 2,500 km². It stays
/// under the least HYDE's grids can hold.
pub const DENSITY_PER_KM2: f32 = 0.01;
/// From this year HYDE stands alone, so today's wilderness is empty.
pub const UNTIL_CE: f64 = 1900.0;

/// Gives a place at latitude `lat` in `date` at least the far north's people, if `sample` says
/// that people had reached it.
pub fn apply(sample: &mut LandUseSample, lat: f64, date: YearCe) {
    if lat >= POLAR_CIRCLE_DEG && date < UNTIL_CE && sample.inhabited == Some(true) {
        let known = sample.density_per_km2.unwrap_or(0.0);
        sample.density_per_km2 = Some(known.max(DENSITY_PER_KM2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::geo::latlon_to_geo;
    use crate::landuse::{Arrival, LandUseSteps, sample};

    fn density(lat: f64, lon: f64, age: f64) -> (Option<bool>, Option<f32>) {
        let none = LandUseSteps::default();
        let geo = latlon_to_geo(lat, lon);
        let s = sample(&none, Arrival::shipped(), geo, YearsBp(age));
        (s.inhabited, s.density_per_km2)
    }

    #[test]
    fn nobody_lives_in_the_arctic_before_people_reach_it() {
        for (what, lat, lon, empty, peopled) in [
            ("the Yana", 70.7, 135.4, 100_000.0, 50_000.0),
            ("the Pechora", 67.5, 60.5, 300_000.0, 21_000.0),
            ("the Brooks Range", 68.4, -155.8, 21_000.0, 12_025.0),
            ("Baffin Island", 70.5, -75.0, 9_025.0, 4_025.0),
            ("Disko Bay", 69.2, -51.1, 9_025.0, 4_025.0),
        ] {
            assert_eq!(density(lat, lon, empty), (Some(false), None), "{what}");
            let few = (Some(true), Some(DENSITY_PER_KM2));
            assert_eq!(density(lat, lon, peopled), few, "{what}");
        }
    }

    #[test]
    fn the_lands_south_of_the_circle_keep_their_people() {
        for age in [300_000.0, 21_000.0] {
            assert_eq!(density(62.0, 129.7, age), (Some(true), None));
        }
        assert_eq!(density(64.8, -147.7, 21_000.0), (Some(true), None));
    }

    #[test]
    fn the_floor_lifts_only_what_is_under_it_and_ends() {
        let at = |density, lat, year| {
            let mut s = LandUseSample {
                density_per_km2: density,
                inhabited: Some(true),
                ..Default::default()
            };
            apply(&mut s, lat, YearCe(year));
            s.density_per_km2
        };
        assert_eq!(at(Some(0.0), 70.0, -8000.0), Some(DENSITY_PER_KM2));
        assert_eq!(at(Some(0.3), 70.0, -8000.0), Some(0.3));
        assert_eq!(at(Some(0.0), 66.0, -8000.0), Some(0.0));
        assert_eq!(at(Some(0.0), 70.0, 1857.0), Some(DENSITY_PER_KM2));
        assert_eq!(at(Some(0.0), 70.0, 1929.0), Some(0.0));
        assert_eq!(at(None, 70.0, 1929.0), None);
    }
}
