//! Rooftop cedar water tanks (iconic in New York and older northeastern / Great Lakes cities)
//! and freestanding municipal water towers from [`WATER_TOWERS_FROM_CE`] onward.
//!
//! - **Hosts:** a rooftop tank stands on masonry only, never on a glass tower (Tony's shot of
//!   lower Manhattan, 2026-12-27). Age decides, not height: New York asks for a tank on anything
//!   over six storeys, and prewar towers carry them too, but a glass tower hides its tanks in its
//!   plant floors and penthouse, or pumps from the basement. No survey dates today's buildings,
//!   so what they are faced with stands in for their age.

use crate::culture::Regions;
use crate::deep_time::YearCe;
use crate::geo::latlon_to_geo;
use crate::settlement::architecture::Design;
use crate::settlement::layout::{
    Building, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MATERIAL_REED, MATERIAL_STONE, MaterialId,
    OrientedRect,
};
use crate::settlement::model::seed_unit_at;

/// First calendar year CE elevated wooden rooftop tanks and steel municipal water towers appear.
pub const WATER_TOWERS_FROM_CE: YearCe = YearCe(1880.0);
/// Minimum host height (m) for a rooftop water tank (roughly 5–6 storeys).
pub const ROOF_MIN_HEIGHT_M: f32 = 17.0;
/// Maximum host height (m) for a rooftop wooden water tank.
pub const ROOF_MAX_HEIGHT_M: f32 = 110.0;
/// Minimum half-dimension (m) of a roof to carry a tank cleanly inside one corner.
pub const ROOF_MIN_HALF_M: f64 = 4.5;
/// How far in (m) from the roof's edges the tank's centre stands.
const ROOF_TANK_INSET_M: f64 = 3.2;

const STREAM_ROOF_TANK: u32 = 91;

/// Radial hotspot for rooftop water tanks: (lat, lon, radius_km, peak_chance).
const ROOF_HOTSPOTS: &[(f64, f64, f64, f64)] = &[
    // US Northeast
    (40.73, -73.96, 28.0, 0.42), // New York City / Northern NJ
    (42.36, -71.06, 18.0, 0.28), // Boston
    (39.95, -75.16, 18.0, 0.26), // Philadelphia
    (39.29, -76.61, 14.0, 0.20), // Baltimore
    (38.91, -77.04, 14.0, 0.20), // Washington, DC
    (40.74, -74.17, 14.0, 0.20), // Newark
    (42.65, -73.76, 10.0, 0.20), // Albany
    (41.76, -72.68, 10.0, 0.18), // Hartford
    (41.82, -71.41, 10.0, 0.18), // Providence
    (40.44, -79.99, 14.0, 0.20), // Pittsburgh
    // Secondary older North American cities
    (41.88, -87.63, 22.0, 0.28),  // Chicago
    (43.65, -79.38, 18.0, 0.22),  // Toronto
    (45.50, -73.57, 18.0, 0.24),  // Montreal
    (42.33, -83.05, 14.0, 0.16),  // Detroit
    (41.50, -81.69, 12.0, 0.16),  // Cleveland
    (42.89, -78.88, 12.0, 0.16),  // Buffalo
    (38.63, -90.20, 14.0, 0.16),  // St. Louis
    (39.10, -84.51, 12.0, 0.16),  // Cincinnati
    (37.77, -122.42, 12.0, 0.16), // San Francisco
];

/// Probability that a flat-roofed building of suitable height and footprint carries a wooden
/// rooftop water tank at `(lat, lon)` in calendar `year`.
pub fn rooftop_chance(lat: f64, lon: f64, year: YearCe) -> f64 {
    if year < WATER_TOWERS_FROM_CE {
        return 0.0;
    }
    let mut chance: f64 = 0.0;
    if (38.8..=43.5).contains(&lat) && (-78.0..=-70.0).contains(&lon) {
        chance = 0.14;
    }
    let east_km = 111.2 * lat.to_radians().cos();
    for &(y, x, radius_km, peak) in ROOF_HOTSPOTS {
        let d = ((lat - y) * 111.2).hypot((lon - x) * east_km);
        if d < radius_km {
            let taper = (2.5 * (1.0 - d / radius_km)).min(1.0);
            chance = chance.max(peak * taper);
        }
    }
    chance
}

/// Whether a building faced with `material` is of the masonry age that stands its water tank in
/// the open: brick, render or stone, not the kits' glass and concrete.
fn masonry(material: MaterialId) -> bool {
    matches!(
        material,
        MATERIAL_BAKED_BRICK | MATERIAL_MUD_BRICK | MATERIAL_STONE
    )
}

/// A rooftop wooden water tank seated on `host`'s roof (as a building part: its `height_m` is
/// the top above the ground, its base `host.height_m`), or `None` if `host` is unsuitable or not
/// selected by `(lat, lon, year, seed)`.
pub fn rooftop_on(
    host: &Building,
    lat: f64,
    lon: f64,
    year: YearCe,
    seed: u32,
) -> Option<Building> {
    let chance = rooftop_chance(lat, lon, year);
    if chance <= 0.0
        || !masonry(host.material)
        || !(ROOF_MIN_HEIGHT_M..=ROOF_MAX_HEIGHT_M).contains(&host.height_m)
        || host.footprint.half[0].min(host.footprint.half[1]) < ROOF_MIN_HALF_M
        || seed_unit_at(seed, STREAM_ROOF_TANK, 0) >= chance
    {
        return None;
    }
    let size_draw = seed_unit_at(seed, STREAM_ROOF_TANK, 1);
    let side_half = 2.0 + 0.3 * size_draw;
    let tank_h = 6.5 + 1.5 * seed_unit_at(seed, STREAM_ROOF_TANK, 2) as f32;

    let [hx, hz] = host.footprint.half;
    let corner_x = if seed_unit_at(seed, STREAM_ROOF_TANK, 3) < 0.5 {
        1.0
    } else {
        -1.0
    };
    // Clear of the roof's edge: its half side is at most 2.3 m, the roof's at least
    // [`ROOF_MIN_HALF_M`].
    let lx = corner_x * (hx - ROOF_TANK_INSET_M);
    let lz = ROOF_TANK_INSET_M - hz;
    let (s, c) = host.footprint.yaw.sin_cos();
    let centre = [
        host.footprint.centre[0] + lx * c + lz * s,
        host.footprint.centre[1] - lx * s + lz * c,
    ];
    Some(Building {
        footprint: OrientedRect {
            centre,
            half: [side_half, side_half],
            yaw: host.footprint.yaw,
        },
        height_m: host.height_m + tank_h,
        form: Design::RoofWaterTower.form(),
        material: MATERIAL_REED,
    })
}

/// Whether freestanding municipal water towers make sense at `(lat, lon)` in calendar `year`.
pub fn municipal_region(lat: f64, lon: f64, year: YearCe) -> bool {
    if year < WATER_TOWERS_FROM_CE {
        return false;
    }
    let regions = Regions::shipped();
    let geo = latlon_to_geo(lat, lon);
    let has = |ids: &[&str]| {
        ids.iter()
            .any(|id| regions.id(id).is_some_and(|r| regions.contains(r, geo)))
    };

    if (24.0..=58.0).contains(&lat) && (-130.0..=-52.0).contains(&lon) {
        return true;
    }
    if ((43.0..=62.0).contains(&lat) && (-10.5..=40.0).contains(&lon))
        || has(&[
            "england",
            "great-britain",
            "ireland",
            "france",
            "netherlands",
            "central-europe",
            "poland-lithuania",
            "hungary",
            "sweden",
            "denmark-norway",
            "rus",
        ])
    {
        return true;
    }
    if year >= YearCe(1950.0) && (6.0..=35.5).contains(&lat) && (66.0..=92.7).contains(&lon) {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::CalendarYear;
    use crate::settlement::city::skyline::{dated_building, mapped_building};
    use crate::settlement::layout::FORM_HOUSE;

    fn host(height_m: f32, half: [f64; 2]) -> Building {
        Building {
            footprint: OrientedRect {
                centre: [10.0, -5.0],
                half,
                yaw: 0.4,
            },
            height_m,
            form: FORM_HOUSE,
            material: MATERIAL_BAKED_BRICK,
        }
    }

    #[test]
    fn rooftop_water_towers_follow_geography_era_and_host_size() {
        assert!(rooftop_chance(40.73, -73.96, YearCe(2026.0)) > 0.35);
        assert!(rooftop_chance(40.73, -73.96, YearCe(1929.0)) > 0.35);
        assert_eq!(rooftop_chance(40.73, -73.96, YearCe(1857.0)), 0.0);
        assert!(rooftop_chance(42.36, -71.06, YearCe(1950.0)) > 0.20);
        assert!(rooftop_chance(41.88, -87.63, YearCe(1991.0)) > 0.20);
        assert_eq!(rooftop_chance(35.68, 139.77, YearCe(2026.0)), 0.0); // Tokyo
        assert_eq!(rooftop_chance(48.86, 2.35, YearCe(2026.0)), 0.0); // Paris
        assert_eq!(rooftop_chance(51.51, -0.12, YearCe(2026.0)), 0.0); // London

        let h = host(30.0, [14.0, 10.0]);
        let got: Vec<_> = (0..200)
            .filter_map(|s| rooftop_on(&h, 40.73, -73.96, YearCe(2026.0), s * 31 + 7))
            .collect();
        assert!(!got.is_empty());
        for t in got {
            assert_eq!(t.form, Design::RoofWaterTower.form());
            assert!(t.height_m >= 36.5 && t.height_m <= 38.0);
            for p in t.footprint.corners() {
                assert!(h.footprint.contains(p[0], p[1], 1e-6));
            }
        }
        // Too short or too narrow.
        assert!((0..200).all(|s| {
            rooftop_on(&host(10.0, [14.0, 10.0]), 40.73, -73.96, YearCe(2026.0), s).is_none()
        }));
        assert!((0..200).all(|s| {
            rooftop_on(&host(30.0, [3.5, 10.0]), 40.73, -73.96, YearCe(2026.0), s).is_none()
        }));
    }

    /// Today's glass towers carry no wooden tank (Tony's shot of lower Manhattan, 2026-12-27);
    /// a brick block and a prewar tower of stone as tall as they are do.
    #[test]
    fn roof_tanks_stand_on_masonry_not_on_glass_towers() {
        let tanks = |b: Building| {
            (0..200)
                .filter(|s| rooftop_on(&b, 40.703, -74.013, YearCe(2026.0), s * 31 + 7).is_some())
                .count()
        };
        let lot = host(30.0, [14.0, 10.0]).footprint;
        for height_m in [50.0, 80.0, 105.0] {
            assert_eq!(tanks(mapped_building(lot, height_m)), 0, "{height_m}");
            let prewar = dated_building(lot, height_m, CalendarYear(1928), MATERIAL_STONE);
            assert!(tanks(prewar) > 0, "{height_m}");
        }
        assert!(tanks(mapped_building(lot, 30.0)) > 0);
    }

    #[test]
    fn municipal_regions_follow_geography_and_era() {
        assert!(municipal_region(40.73, -73.96, YearCe(1929.0)));
        assert!(municipal_region(41.88, -87.63, YearCe(2026.0)));
        assert!(municipal_region(51.51, -0.12, YearCe(1950.0)));
        assert!(municipal_region(52.52, 13.40, YearCe(1991.0)));
        assert!(municipal_region(28.61, 77.21, YearCe(1991.0)));
        assert!(!municipal_region(28.61, 77.21, YearCe(1929.0)));
        assert!(!municipal_region(40.73, -73.96, YearCe(1857.0)));
        assert!(!municipal_region(35.68, 139.77, YearCe(2026.0)));
        assert!(!municipal_region(-13.52, -71.97, YearCe(2026.0)));
    }

    /// A tank stands on its roof's back edge (off the street the house fronts), at either end,
    /// as far in from the edges on the smallest roof as on a wide one.
    #[test]
    fn a_roof_tank_stands_in_a_back_corner() {
        for half in [[14.0, 10.0], [5.0, 4.6]] {
            let h = host(30.0, half);
            let mut ends = [0; 2];
            for seed in 0..200 {
                let Some(t) = rooftop_on(&h, 40.73, -73.96, YearCe(2026.0), seed * 31 + 7) else {
                    continue;
                };
                let [x, z] = h
                    .footprint
                    .to_local(t.footprint.centre[0], t.footprint.centre[1]);
                assert!((x.abs() - (half[0] - 3.2)).abs() < 1e-9, "{x}");
                assert!((z + half[1] - 3.2).abs() < 1e-9, "{z}");
                ends[usize::from(x > 0.0)] += 1;
            }
            assert!(ends[0] > 10 && ends[1] > 10, "{ends:?}");
        }
    }
}
