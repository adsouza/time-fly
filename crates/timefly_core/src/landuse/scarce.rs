//! The few people HYDE's grids leave out, before the modern age.
//!
//! The grids round fewer than about 3 people in 100 km² to nobody: three quarters of the world's
//! land at 10,000 BCE, and nearly the whole Arctic until 1500 CE. So from the day people reach a
//! place (the [arrival table](super::arrival)) until [`UNTIL_CE`] it holds at least a few
//! foragers or herders, most by water:
//!
//! - **North of the polar circle** [`FAR_NORTH_PER_KM2`], at every age. The Ice Age needs the
//!   same number, since the sites of its coldest part are few (Pitulko and Pavlova 2023,
//!   Quaternary 6, 56).
//! - **Elsewhere** [`PER_KM2`], once HYDE starts. Before that, foragers have their own stand-in
//!   ([`crate::settlement::params::FALLBACK_FORAGING_DENSITY`]).
//!
//! A farming region may hold such land too (all North America farms from 1800 BCE here, the
//! taiga included): without fields it gets camps, never villages
//! ([`crate::settlement::sites::density_per_km2`]).

use super::LandUseSample;
use crate::deep_time::YearCe;

/// The polar circle, where the arrival table's Arctic landmasses begin.
pub const POLAR_CIRCLE_DEG: f64 = 66.5;
/// One band to 2,500 km².
pub const FAR_NORTH_PER_KM2: f32 = 0.01;
/// One band to 1,250 km². Like the far north's, it stays under the least HYDE's grids can hold.
/// It brings the world of 10,000 BCE from 4.5 to about 6.7 million people, within the 1 to 10
/// million of the estimates (US Census Bureau, Historical Estimates of World Population).
pub const PER_KM2: f32 = 0.02;
/// From this year HYDE stands alone, so today's wilderness is empty.
pub const UNTIL_CE: YearCe = YearCe(1900.0);

/// Gives a place at latitude `lat` in `date` at least its few people, if `sample` says that
/// people had reached it.
pub fn apply(sample: &mut LandUseSample, lat: f64, date: YearCe) {
    if date >= UNTIL_CE || sample.inhabited != Some(true) {
        return;
    }
    if lat >= POLAR_CIRCLE_DEG {
        let known = sample.density_per_km2.unwrap_or(0.0);
        sample.density_per_km2 = Some(known.max(FAR_NORTH_PER_KM2));
    } else {
        sample.density_per_km2 = sample.density_per_km2.map(|d| d.max(PER_KM2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::geo::latlon_to_geo;
    use crate::landuse::{Arrival, LandUseSteps, sample};
    use crate::settlement::params::{FALLBACK_FARMING_DENSITY, FALLBACK_FORAGING_DENSITY};
    use crate::settlement::sites::density_per_km2;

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
            let few = (Some(true), Some(FAR_NORTH_PER_KM2));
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
        assert_eq!(at(Some(0.0), 70.0, -8000.0), Some(FAR_NORTH_PER_KM2));
        assert_eq!(at(Some(0.3), 70.0, -8000.0), Some(0.3));
        assert_eq!(at(Some(0.0), 66.0, -8000.0), Some(PER_KM2));
        assert_eq!(at(Some(0.0), 70.0, 1857.0), Some(FAR_NORTH_PER_KM2));
        assert_eq!(at(Some(0.0), 70.0, 1929.0), Some(0.0));
        assert_eq!(at(None, 70.0, 1929.0), None);
    }

    #[test]
    fn empty_land_south_of_the_circle_keeps_a_few_camps() {
        let at = |density, crop, year, farming| {
            let mut s = LandUseSample {
                density_per_km2: density,
                cropland: Some(crop),
                inhabited: Some(true),
                ..Default::default()
            };
            apply(&mut s, 62.0, YearCe(year));
            density_per_km2(&s, farming)
        };
        assert_eq!(at(Some(0.0), 0.0, -9000.0, false), PER_KM2);
        assert_eq!(at(Some(0.3), 0.0, -9000.0, false), 0.3);
        assert_eq!(at(None, 0.0, -19_000.0, false), FALLBACK_FORAGING_DENSITY);
        assert_eq!(at(Some(0.0), 0.0, 100.0, true), PER_KM2);
        assert_eq!(at(Some(0.0), 0.2, 100.0, true), FALLBACK_FARMING_DENSITY);
        assert_eq!(at(Some(0.0), 0.0, 1857.0, false), PER_KM2);
        assert_eq!(at(Some(0.0), 0.0, 1929.0, false), 0.0);
    }

    #[test]
    fn land_that_nobody_has_reached_stays_empty() {
        let mut s = LandUseSample {
            density_per_km2: Some(0.0),
            inhabited: Some(false),
            ..Default::default()
        };
        apply(&mut s, -43.5, YearCe(-2000.0));
        assert_eq!(density_per_km2(&s, false), 0.0);
    }
}
