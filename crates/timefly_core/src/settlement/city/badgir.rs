//! Rooftop Persian windcatchers (*badgirs*) across historic Yazd and neighbouring central
//! Iranian desert towns from [`BADGIRS_FROM_CE`] onward.

use crate::deep_time::YearCe;
use crate::settlement::architecture::Design;
use crate::settlement::layout::{Building, MATERIAL_MUD_BRICK, OrientedRect};
use crate::settlement::model::seed_unit_at;

/// First calendar year CE rooftop windcatchers appear across Iranian desert towns.
pub const BADGIRS_FROM_CE: YearCe = YearCe(1000.0);
/// Minimum host height (m) for a rooftop badgir (single-storey courtyard house).
pub const ROOF_MIN_HEIGHT_M: f32 = 3.0;
/// Maximum host height (m) for a rooftop badgir (traditional low-rise mud-brick fabric).
pub const ROOF_MAX_HEIGHT_M: f32 = 15.0;
/// Minimum half-dimension (m) of a roof able to support a windcatcher cleanly.
pub const ROOF_MIN_HALF_M: f64 = 3.0;

const STREAM_ROOF_BADGIR: u32 = 97;
/// Yazd UNESCO Historic City core anchor.
const YAZD_CORE: (f64, f64) = (31.9005, 54.3685);
/// Radius (km) around [`YAZD_CORE`] covering the UNESCO property and buffer zone (Fahadan,
/// Jameh Mosque, Bazaar, Amir Chakhmaq, Dowlat Abad Garden, and Shesh Badgir Ab Anbar) while
/// leaving outer modern Yazd and Atash Behram outside.
pub const YAZD_HISTORIC_CORE_KM: f64 = 1.65;

/// `(lat, lon, pre_1960_radius_km, modern_radius_km, pre_1960_peak, modern_peak, end_year)`.
const HOTSPOTS: &[(f64, f64, f64, f64, f64, f64, f64)] = &[
    // Yazd: dense historic badgir skyline across the UNESCO core even today.
    (
        YAZD_CORE.0,
        YAZD_CORE.1,
        3.2,
        YAZD_HISTORIC_CORE_KM,
        0.62,
        0.58,
        f64::INFINITY,
    ),
    // Neighbouring Yazd-province desert towns.
    (32.25, 54.02, 2.0, 1.3, 0.42, 0.34, f64::INFINITY), // Meybod
    (32.31, 54.02, 2.0, 1.2, 0.38, 0.30, f64::INFINITY), // Ardakan
    // Secondary Iranian plateau windcatcher cities.
    (30.283, 57.079, 2.2, 1.2, 0.32, 0.24, f64::INFINITY), // Kerman
    (33.983, 51.436, 2.2, 1.2, 0.30, 0.22, f64::INFINITY), // Kashan
    // Arg-e Bam prior to the December 2003 earthquake.
    (29.106, 58.357, 2.0, 2.0, 0.35, 0.35, 2004.0),
];

/// Probability that an eligible flat-roofed building carries a rooftop badgir at `(lat, lon)`
/// in calendar `year`.
pub fn rooftop_chance(lat: f64, lon: f64, year: YearCe) -> f64 {
    if year < BADGIRS_FROM_CE {
        return 0.0;
    }
    let modern = year >= YearCe(1960.0);
    let east_km = 111.2 * lat.to_radians().cos();
    let mut chance: f64 = 0.0;
    for &(hy, hx, r_hist, r_mod, p_hist, p_mod, end_year) in HOTSPOTS {
        if year >= YearCe(end_year) {
            continue;
        }
        let radius = if modern { r_mod } else { r_hist };
        let peak = if modern { p_mod } else { p_hist };
        let d = ((lat - hy) * 111.2).hypot((lon - hx) * east_km);
        if d < radius {
            let taper = (2.2 * (1.0 - d / radius)).min(1.0);
            chance = chance.max(peak * taper);
        }
    }
    chance
}

/// Whether `(lat, lon)` lies inside Yazd's UNESCO Historic City core (`YAZD_HISTORIC_CORE_KM`).
pub fn in_yazd_historic_core(lat: f64, lon: f64) -> bool {
    let east_km = 111.2 * YAZD_CORE.0.to_radians().cos();
    ((lat - YAZD_CORE.0) * 111.2).hypot((lon - YAZD_CORE.1) * east_km) < YAZD_HISTORIC_CORE_KM
}

/// How close `(lat, lon)` sits to Yazd's dense historic core (`0.0` outside, `1.0` at centre).
fn yazd_core_weight(lat: f64, lon: f64) -> f32 {
    let east_km = 111.2 * YAZD_CORE.0.to_radians().cos();
    let d = ((lat - YAZD_CORE.0) * 111.2).hypot((lon - YAZD_CORE.1) * east_km);
    (1.0 - d / 2.2).clamp(0.0, 1.0) as f32
}

/// Places a rooftop badgir on `host` (with `height_m` equal to `host.height_m + tower_h`), or
/// `None` if `host` is unsuitable or not selected by `(lat, lon, year, seed)`.
///
/// When `is_courtyard` is true, the windcatcher is seated strictly over one outer roof wing so
/// it never overhangs the open central courtyard (safe for `SMALL_SHARE`, `COURTYARD_SHARE`, and
/// `LARGE_SHARE` annuli).
pub fn rooftop_on(
    host: &Building,
    is_courtyard: bool,
    lat: f64,
    lon: f64,
    year: YearCe,
    seed: u32,
) -> Option<Building> {
    let chance = rooftop_chance(lat, lon, year);
    if chance <= 0.0
        || !(ROOF_MIN_HEIGHT_M..=ROOF_MAX_HEIGHT_M).contains(&host.height_m)
        || host.footprint.half[0].min(host.footprint.half[1]) < ROOF_MIN_HALF_M
        || seed_unit_at(seed, STREAM_ROOF_BADGIR, 0) >= chance
    {
        return None;
    }

    let [hx, hz] = host.footprint.half;
    let u1 = seed_unit_at(seed, STREAM_ROOF_BADGIR, 1);
    let u2 = seed_unit_at(seed, STREAM_ROOF_BADGIR, 2);
    let u3 = seed_unit_at(seed, STREAM_ROOF_BADGIR, 3);
    let u4 = seed_unit_at(seed, STREAM_ROOF_BADGIR, 4);

    let core_w = yazd_core_weight(lat, lon);
    let tower_h = 4.8 + 4.4 * u2 as f32 + 2.0 * core_w * u3 as f32;

    let (lx, lz, half_x, half_z) = if is_courtyard {
        // Place centered on one of the four outer roof wings outside the 0.51 courtyard opening.
        let side = (u4 * 4.0).floor() as u32 % 4;
        let along_x = side < 2;
        let sign = if side.is_multiple_of(2) { 1.0 } else { -1.0 };
        if along_x {
            let hd = (0.85 + 0.70 * u1).min(hx * 0.20);
            let hw = (1.1 + 1.0 * u3).min(hz * 0.42);
            (sign * hx * 0.755, (u2 - 0.5) * hz * 0.25, hd, hw)
        } else {
            let hd = (0.85 + 0.70 * u1).min(hz * 0.20);
            let hw = (1.1 + 1.0 * u3).min(hx * 0.42);
            ((u2 - 0.5) * hx * 0.25, sign * hz * 0.755, hw, hd)
        }
    } else {
        // Solid roof: tuck near a flank/corner inside the parapet.
        let sign_x = if u4 < 0.5 { 1.0 } else { -1.0 };
        let sign_z = if (u4 * 2.0).fract() < 0.5 { 1.0 } else { -1.0 };
        let half_x = (1.1 + 1.0 * u1).min((hx - 0.6).max(0.8));
        let half_z = (0.85 + 0.70 * u3).min((hz - 0.6).max(0.8));
        let lx = sign_x * (hx - half_x - 0.35).max(0.0);
        let lz = sign_z * (hz - half_z - 0.35).max(0.0);
        (lx, lz, half_x, half_z)
    };

    let (s, c) = host.footprint.yaw.sin_cos();
    let centre = [
        host.footprint.centre[0] + lx * c + lz * s,
        host.footprint.centre[1] - lx * s + lz * c,
    ];
    Some(Building {
        footprint: OrientedRect {
            centre,
            half: [half_x, half_z],
            yaw: host.footprint.yaw,
        },
        height_m: host.height_m + tower_h,
        form: Design::RoofBadgir.form(),
        material: MATERIAL_MUD_BRICK,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::layout::FORM_COURTYARD_HOUSE;

    fn host(height_m: f32, half: [f64; 2]) -> Building {
        Building {
            footprint: OrientedRect {
                centre: [0.0, 0.0],
                half,
                yaw: 0.0,
            },
            height_m,
            form: FORM_COURTYARD_HOUSE,
            material: MATERIAL_MUD_BRICK,
        }
    }

    #[test]
    fn badgirs_follow_era_and_yazd_geography() {
        assert_eq!(rooftop_chance(31.9005, 54.3685, YearCe(800.0)), 0.0);
        assert!(rooftop_chance(31.9005, 54.3685, YearCe(1526.0)) > 0.55);
        assert!(rooftop_chance(31.9005, 54.3685, YearCe(2026.0)) > 0.50);
        // Outer modern Yazd suburb ~3 km from the UNESCO core has no badgirs in 2026,
        // while still inside the wider historical footprint in 1526.
        assert_eq!(
            rooftop_chance(31.9005, 54.3685 + 0.028, YearCe(2026.0)),
            0.0
        );
        assert!(rooftop_chance(31.9005, 54.3685 + 0.028, YearCe(1526.0)) > 0.0);
        // Bam drops after the 2003 earthquake.
        assert!(rooftop_chance(29.106, 58.357, YearCe(1991.0)) > 0.25);
        assert_eq!(rooftop_chance(29.106, 58.357, YearCe(2026.0)), 0.0);
        // Zero outside Iran.
        assert_eq!(rooftop_chance(40.73, -73.96, YearCe(2026.0)), 0.0);
        assert_eq!(rooftop_chance(51.51, -0.12, YearCe(1526.0)), 0.0);
    }

    #[test]
    fn courtyard_badgirs_stay_strictly_over_outer_wing() {
        let h = host(6.0, [9.0, 9.0]);
        let mut placed = 0;
        for seed in 0..200 {
            let Some(t) = rooftop_on(&h, true, 31.9005, 54.3685, YearCe(1526.0), seed) else {
                continue;
            };
            assert_eq!(t.form, Design::RoofBadgir.form());
            assert_eq!(t.material, MATERIAL_MUD_BRICK);
            assert!(t.height_m >= 10.8 && t.height_m <= 17.2, "{}", t.height_m);
            let [cx, cz] = t.footprint.centre;
            let [tx, tz] = t.footprint.half;
            // Must fit inside the host footprint.
            assert!(cx.abs() + tx <= 9.0 && cz.abs() + tz <= 9.0);
            // Must stay outside the largest central courtyard hole (0.51 * half = 4.59 m).
            let hole = 9.0 * 0.51;
            let clear_x = cx.abs() - tx >= hole;
            let clear_z = cz.abs() - tz >= hole;
            assert!(
                clear_x || clear_z,
                "overhangs courtyard: ({cx}, {cz}) ± ({tx}, {tz})"
            );
            placed += 1;
        }
        assert!(
            placed > 80,
            "expected frequent badgirs in Yazd, got {placed}"
        );
    }

    #[test]
    fn yazd_historic_core_encloses_old_city_monuments_only() {
        for (name, lat, lon) in [
            ("Jameh Mosque", 31.90139, 54.36861),
            ("Fahadan", 31.90510, 54.37050),
            ("Amir Chakhmaq", 31.89389, 54.36944),
            ("Dowlat Abad", 31.90181, 54.35377),
            ("Shesh Badgir", 31.88756, 54.36778),
        ] {
            assert!(in_yazd_historic_core(lat, lon), "{name} should be inside");
        }
        assert!(!in_yazd_historic_core(31.88114, 54.37331)); // Atash Behram (~2.2 km SE)
        assert!(!in_yazd_historic_core(31.9005, 54.3685 + 0.032)); // Outer modern Yazd (~3.0 km E)
    }
}
