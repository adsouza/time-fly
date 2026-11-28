//! Distance thinning (ruling R9-1): how the plant caps and ranges agree.
//!
//! A dense forest holds far more trees within the tree range (1.2 km natively) than the cap
//! (12,000): 300 per hectare is 135,000. So beyond a class's thinning start `s`, an instance is
//! drawn only while its own fraction `u` (a hash of its seed, independent of placement's keep,
//! kind and height draws) is below `(s / d)²`, `d` its horizontal distance from the camera: each
//! instance has its own threshold distance `t = s / √u`, and fades out by a screen-space dither
//! over `t × (1 ± THIN_BAND)` ([`plant_fade`], `plant_fade` in `plants.wesl`). A ring of width
//! `dd` at `d` then holds `2πρ s² dd / d` instances, so the count drawn out to `R` is
//! `πρ s'²(1 + 2 ln(R / s'))` with `s' = s (1 + THIN_BAND)` ([`expected_drawn`]): it grows
//! only with the logarithm of the range. Placement is untouched: thinning is draw-time only, so
//! plants stay a pure function of their cell.
//!
//! - **The start** ([`thin_start_m`]): the class's full-mesh range, or less where the class's
//!   densest table (the densest biome, with the dry-bank riparian gain) would otherwise draw more
//!   than [`THIN_CAP_SHARE`] of the cap at its range: trees start at about 111 m natively (the
//!   full-mesh range is 150 m; 400 per hectare would draw 17,500), 81 m on the web; shrubs at
//!   their 60 m natively, 57 m on the web; ground plants (35 m) not at all.
//! - **The cap** stays as a safety net, per instance and by distance: where the drawn instances
//!   still outnumber it, the shell sets a cap distance `D` (the cap-plus-first nearest drawn
//!   instance's distance) and the instances fade out over `D × (1 − CAP_BAND_SHARE) .. D`, a
//!   circle, never a tile ([`plant_fade`]'s second factor).
//! - **Far colour** ([`far_look`]): beyond the full-mesh range the plants' albedo and normal blend
//!   toward the flat, unjittered canopy colour of the palette (the terrain's painted canopy), all
//!   the way at the class's range, so thinning forest melts into the paint without a colour step.

use bevy::math::Vec4;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::vegetation::params::{RIPARIAN_GAIN, shrub_per_ha, tree_per_ha};
use timefly_core::worldgen::biome::{BiomeClass, dryness};

use crate::plants::material::pcg;
use crate::plants::meshes::PlantLod;
use crate::plants::tiles::{PlantTier, full_mesh_range_m, plant_range};
use crate::scatter::ScatterRange;

/// Mixed into an instance's seed before the thinning's hash, so `u` is not the colour's, the
/// sway's or the shape's bits. A `plants.wesl` constant.
pub const THIN_SALT: u32 = 0x7A1C_3E95;
/// An instance fades out over its threshold distance `× (1 ± THIN_BAND)`.
pub const THIN_BAND: f32 = 0.12;
/// The cap's fade band, a share of the cap distance (inside it).
pub const CAP_BAND_SHARE: f32 = 0.1;
/// The cap distance when the cap does not bind (m).
pub const NO_CAP_M: f32 = 1.0e9;
/// The thinning start is sized so the class's densest table draws at most this share of the
/// cap at its range.
pub const THIN_CAP_SHARE: f64 = 0.9;

/// `smoothstep(e0, e1, x)` as WGSL computes it.
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// An instance's thinning fraction `u` in (0, 1), from its 24-bit seed (`plants.wesl`'s
/// `thin_unit`).
pub fn thin_unit(seed: u32) -> f32 {
    ((pcg((seed & 0xFF_FFFF) ^ THIN_SALT) >> 8) as f32 + 0.5) / 16_777_216.0
}

/// How far from the camera an instance of `seed` is drawn whole, `start / √u` (m).
pub fn thin_distance_m(seed: u32, start_m: f32) -> f32 {
    start_m / thin_unit(seed).sqrt()
}

/// The thinning and cap uniform of a class (`PlantLook::thin`): `x` the thinning start (m; 0
/// for none), `y` [`THIN_BAND`], `z` the cap distance (m; [`NO_CAP_M`] for none), `w`
/// [`CAP_BAND_SHARE`].
pub fn thin_look(start_m: f32, cap_m: f32) -> Vec4 {
    Vec4::new(start_m, THIN_BAND, cap_m, CAP_BAND_SHARE)
}

/// How much of an instance of `seed` shows at horizontal distance `distance_m` from the camera,
/// under `thin` ([`thin_look`]): its thinning fade times the cap's. Mirrored by `plant_fade` in
/// `plants.wesl`, which dithers the instance out by it.
pub fn plant_fade(seed: u32, distance_m: f32, thin: Vec4) -> f32 {
    let mut f = 1.0;
    if thin.x > 0.0 {
        let t = thin.x / thin_unit(seed).sqrt();
        f = 1.0 - smoothstep(t * (1.0 - thin.y), t * (1.0 + thin.y), distance_m);
    }
    f * (1.0 - smoothstep(thin.z * (1.0 - thin.w), thin.z, distance_m))
}

/// The farthest an instance of `seed` shows at all under thinning from `start_m` (m; infinite
/// with none).
pub fn drawn_reach_m(seed: u32, start_m: f32) -> f32 {
    if start_m > 0.0 {
        thin_distance_m(seed, start_m) * (1.0 + THIN_BAND)
    } else {
        f32::INFINITY
    }
}

/// The instances drawn at all (fade above 0) out to `end_m` at `per_m2` instances per square
/// metre, thinned from `start_m` (0: none): `πρ s'²(1 + 2 ln(end / s'))`, `s' = start × (1 +
/// THIN_BAND)`, or the whole disc where `s' ≥ end`.
pub fn expected_drawn(per_m2: f64, start_m: f64, end_m: f64) -> f64 {
    let whole = std::f64::consts::PI * per_m2 * end_m * end_m;
    if start_m <= 0.0 {
        return whole;
    }
    let s = start_m * (1.0 + f64::from(THIN_BAND));
    if s >= end_m {
        return whole;
    }
    std::f64::consts::PI * per_m2 * s * s * (1.0 + 2.0 * (end_m / s).ln())
}

/// The densest table of a class, per hectare: the densest biome, with the riparian gain where it
/// applies (dry biomes' banks), at the full era share.
pub fn densest_per_ha(class: SizeClass) -> f32 {
    let per_ha: fn(BiomeClass) -> f32 = match class {
        SizeClass::Tree => tree_per_ha,
        SizeClass::Shrub => shrub_per_ha,
        _ => return 0.0,
    };
    BiomeClass::ALL
        .iter()
        .map(|&b| {
            let gain = if dryness(b) > 0.0 {
                1.0 + RIPARIAN_GAIN
            } else {
                1.0
            };
            per_ha(b) * gain
        })
        .fold(0.0, f32::max)
}

/// The farthest a class draws in `tier` (m): its range plus half its end band.
pub fn class_end_m(tier: PlantTier, class: SizeClass) -> f32 {
    let lod = match full_mesh_range_m(class) {
        Some(_) => PlantLod::Low,
        None => PlantLod::Full,
    };
    match plant_range(tier, class, lod) {
        ScatterRange::Dithered {
            end_m, margin_m, ..
        } => end_m + 0.5 * margin_m,
        ScatterRange::Abrupt(end_m) => end_m,
    }
}

/// Where a class's thinning starts in `tier` (m; 0 for none): trees and shrubs at their
/// full-mesh range, or nearer where their densest table would draw more than
/// [`THIN_CAP_SHARE`] of the cap at their range (module docs). Ground plants and boulders
/// (Task 10's) are not thinned.
pub fn thin_start_m(tier: PlantTier, class: SizeClass) -> f32 {
    if !matches!(class, SizeClass::Tree | SizeClass::Shrub) {
        return 0.0;
    }
    let r0 = f64::from(full_mesh_range_m(class).unwrap_or(0.0));
    let per_m2 = f64::from(densest_per_ha(class)) / 1e4;
    let end = f64::from(class_end_m(tier, class));
    let budget = THIN_CAP_SHARE * tier.cap(class) as f64;
    if expected_drawn(per_m2, r0, end) <= budget {
        return r0 as f32;
    }
    // The count grows with the start: bisect for the start that fills the budget.
    let (mut lo, mut hi) = (0.0f64, r0);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if expected_drawn(per_m2, mid, end) <= budget {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo as f32
}

/// The far-colour uniform of a class (`PlantLook::far`): `x`, `y` the distances (m) over which
/// the albedo and normal blend toward the flat canopy colour (from the full-mesh range to the
/// class's end), `z` the blend at the far end (1, or 0 for a class with one LOD); `w` unused.
pub fn far_look(tier: PlantTier, class: SizeClass) -> Vec4 {
    match full_mesh_range_m(class) {
        Some(full) if class != SizeClass::Boulder => {
            Vec4::new(full, class_end_m(tier, class), 1.0, 0.0)
        }
        _ => Vec4::new(0.0, 1.0, 0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANTS_WESL: &str = include_str!("../../assets/shaders/plants.wesl");

    /// The thinning start keeps the densest table within the cap at the class's range, in both
    /// tiers, and is the full-mesh range where that already does.
    #[test]
    fn thinning_keeps_the_densest_tables_within_their_caps() {
        assert_eq!(densest_per_ha(SizeClass::Tree), 400.0);
        assert_eq!(densest_per_ha(SizeClass::Shrub), 1_500.0);
        for tier in [PlantTier::Native, PlantTier::Web] {
            for class in [SizeClass::Tree, SizeClass::Shrub] {
                let s = thin_start_m(tier, class);
                let full = full_mesh_range_m(class).unwrap();
                let per_m2 = f64::from(densest_per_ha(class)) / 1e4;
                let n = expected_drawn(per_m2, f64::from(s), f64::from(class_end_m(tier, class)));
                println!(
                    "{tier:?} {class:?}: start {s:.1} m, {n:.0} drawn of {}",
                    tier.cap(class)
                );
                assert!(s > 0.0 && s <= full, "{tier:?} {class:?}: {s}");
                assert!(n <= THIN_CAP_SHARE * tier.cap(class) as f64 + 1.0);
                // Not needlessly early: the full-mesh range itself, or the cap nearly full.
                assert!(s == full || n > 0.85 * tier.cap(class) as f64, "{n}");
            }
            assert_eq!(thin_start_m(tier, SizeClass::Ground), 0.0);
        }
        // The ruling's worked figure: boreal (300/ha), from 150 m to 1,200 m, about 10.9k.
        let n = std::f64::consts::PI * 0.03 * 150.0f64.powi(2) * (1.0 + 2.0 * 8.0f64.ln());
        assert!((n - 10_940.0).abs() < 20.0, "{n}");
        // And with the band, what the shell counts: the same formula at s (1 + band).
        let s = 150.0 * (1.0 + f64::from(THIN_BAND));
        let with_band = std::f64::consts::PI * 0.03 * s * s * (1.0 + 2.0 * (1_200.0 / s).ln());
        assert!((expected_drawn(0.03, 150.0, 1_200.0) - with_band).abs() < 1e-6);
    }

    /// The expected count matches a direct count: instances at the densest table's density,
    /// scattered uniformly out to the range, drawn where their fade is above 0.
    #[test]
    fn the_expected_count_is_what_is_drawn() {
        let tier = PlantTier::Native;
        let class = SizeClass::Tree;
        let (s, end) = (thin_start_m(tier, class), class_end_m(tier, class));
        let thin = thin_look(s, NO_CAP_M);
        let per_m2 = f64::from(densest_per_ha(class)) / 1e4;
        // A jittered grid at that density.
        let step = (1.0 / per_m2).sqrt();
        let n = (f64::from(end) / step).ceil() as i64;
        let mut drawn = 0usize;
        for i in -n..=n {
            for j in -n..=n {
                let seed =
                    (i as u32).wrapping_mul(73_856_093) ^ (j as u32).wrapping_mul(19_349_663);
                let d = (i as f64 * step).hypot(j as f64 * step) as f32;
                if d < end && plant_fade(seed, d, thin) > 0.0 {
                    drawn += 1;
                }
            }
        }
        let want = expected_drawn(per_m2, f64::from(s), f64::from(end));
        println!("{drawn} drawn, {want:.0} expected");
        assert!(
            (drawn as f64 / want - 1.0).abs() < 0.03,
            "{drawn} vs {want}"
        );
        assert!(drawn <= tier.cap(class));
    }

    /// The fade: whole within the thinning start, 0 past an instance's reach and the cap, never
    /// rising with distance, and continuous: 0.1 m changes it by at most the band's steepest
    /// slope.
    #[test]
    fn the_fade_is_continuous_and_falls_with_distance() {
        let s = thin_start_m(PlantTier::Native, SizeClass::Tree);
        let cap = 800.0;
        let thin = thin_look(s, cap);
        let steepest = 1.5 / (2.0 * THIN_BAND * s);
        for seed in (0..4_000u32).map(|k| k.wrapping_mul(2_654_435_761)) {
            assert_eq!(plant_fade(seed, s * (1.0 - THIN_BAND) - 0.01, thin), 1.0);
            let reach = drawn_reach_m(seed, s);
            assert_eq!(plant_fade(seed, reach * 1.0001, thin), 0.0);
            assert_eq!(plant_fade(seed, cap, thin), 0.0);
            let mut last = 1.0f32;
            for k in 0..1_300 {
                let d = k as f32;
                let f = plant_fade(seed, d, thin);
                assert!(f <= last + 1e-6, "{seed}: rises at {d}");
                let next = plant_fade(seed, d + 0.1, thin);
                assert!(
                    (f - next).abs() <= steepest * 0.1 * 1.01 + 1e-6,
                    "{seed} at {d}"
                );
                last = f;
            }
        }
        // `u` is uniform and independent of the shape's and placement's bits.
        let mean: f32 = (0..100_000u32).map(thin_unit).sum::<f32>() / 1e5;
        assert!((mean - 0.5).abs() < 0.005, "{mean}");
        assert!((0..100_000u32).all(|s| (0.0..1.0).contains(&thin_unit(s))));
        // No thinning, no cap: always whole.
        assert_eq!(plant_fade(7, 5_000.0, thin_look(0.0, NO_CAP_M)), 1.0);
    }

    /// `plants.wesl` mirrors the fade, its salt and the far colour's blend.
    #[test]
    fn the_shader_mirrors_the_fade() {
        for line in [
            format!("const THIN_SALT: u32 = {THIN_SALT:#x}u;"),
            "return (f32(pcg(seed ^ THIN_SALT) >> 8u) + 0.5) / 16777216.0;".to_string(),
            "let t = look.thin.x / sqrt(thin_unit(seed));".to_string(),
            "f = 1.0 - smoothstep(t * (1.0 - look.thin.y), t * (1.0 + look.thin.y), d);"
                .to_string(),
            "return f * (1.0 - smoothstep(look.thin.z * (1.0 - look.thin.w), look.thin.z, d));"
                .to_string(),
            "let far = smoothstep(look.far.x, look.far.y, in.distance) * look.far.z;".to_string(),
        ] {
            assert!(PLANTS_WESL.contains(&line), "plants.wesl lacks `{line}`");
        }
        // The far blend: trees and shrubs from their full-mesh range to their end, ground none.
        let far = far_look(PlantTier::Native, SizeClass::Tree);
        assert_eq!((far.x, far.z), (150.0, 1.0));
        assert_eq!(far.y, class_end_m(PlantTier::Native, SizeClass::Tree));
        assert_eq!(far_look(PlantTier::Native, SizeClass::Ground).z, 0.0);
    }
}
