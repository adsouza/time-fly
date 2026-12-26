//! The plant tiers and the per-class draw ranges (plan Global Constraints; moved out of the
//! plant tiles, M4 Task 10, and into the scene, review 3 F5): how far each size class draws in
//! each tier, its cap, its full-mesh range, and the dithered range each of its LODs draws over.
//! The terrain's canopy floor, the boulders and the scatter pools read them too.

use bevy::camera::visibility::VisibilityRange;
use timefly_core::vegetation::kinds::SizeClass;

/// A plant's level of detail: the full mesh near the fly, the low one (cards) further out,
/// and for trees the middle one between them: the full tree thinned (a third of its leaf
/// cards, larger; square bark), so its outline holds where the cards would change it.
/// (`Mid` is last so `Full` and `Low` keep their indices, which the boulders' meshes use.)
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlantLod {
    Full,
    Low,
    Mid,
}

/// How far from the camera a pool's slots draw: their [`VisibilityRange`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum ScatterRange {
    /// From the camera out to this distance (m), cut off there: no dithered pipeline.
    Abrupt(f32),
    /// From `start_m` to `end_m` (m), fading in and out by Bevy's dither over `margin_m`
    /// centred on each, so two LODs whose end and start meet share one crossfade band. A start
    /// of 0 draws from the camera, with no fade in. A dithered range compiles the pipeline with
    /// `VISIBILITY_RANGE_DITHER`, which the material's shader must apply (`plants.wesl`,
    /// `scatter.wesl`).
    Dithered {
        start_m: f32,
        end_m: f32,
        margin_m: f32,
    },
}

impl ScatterRange {
    /// Bevy's range: for `Dithered`, margins `start_m ± margin_m / 2` and `end_m ± margin_m /
    /// 2`. A start band may not reach behind the camera (start 0, or at least half the margin:
    /// cut at 0 it would no longer be the band the nearer LOD's end shares) or into the end
    /// band.
    pub fn visibility_range(self) -> VisibilityRange {
        match self {
            ScatterRange::Abrupt(end_m) => VisibilityRange::abrupt(0.0, end_m),
            ScatterRange::Dithered {
                start_m,
                end_m,
                margin_m,
            } => {
                assert!(
                    margin_m > 0.0 && start_m < end_m,
                    "a dithered range needs a margin and a start before its end: {self:?}"
                );
                let half = 0.5 * margin_m;
                assert!(
                    start_m <= 0.0 || (start_m - half >= 0.0 && start_m + half <= end_m - half),
                    "a dithered range's start band must lie between the camera and its end band: \
                     {self:?}"
                );
                let start = if start_m <= 0.0 {
                    0.0..0.0
                } else {
                    start_m - half..start_m + half
                };
                let range = VisibilityRange {
                    start_margin: start,
                    end_margin: end_m - half..end_m + half,
                    use_aabb: false,
                };
                // An end so far out that the margin rounds away would make it abrupt, and the
                // pipeline would lose the dither its shader expects.
                assert!(!range.is_abrupt(), "{self:?} rounds to an abrupt range");
                range
            }
        }
    }
}

/// The plant tier, chosen at build time: the web draws fewer and nearer plants (design §8 A4).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlantTier {
    Native,
    Web,
}

impl PlantTier {
    /// This build's tier.
    pub const fn current() -> PlantTier {
        if cfg!(target_arch = "wasm32") {
            PlantTier::Web
        } else {
            PlantTier::Native
        }
    }

    /// How far from the camera a class draws (m; plan Global Constraints).
    pub fn range_m(self, class: SizeClass) -> f32 {
        let web = self == PlantTier::Web;
        match class {
            SizeClass::Tree if web => 700.0,
            SizeClass::Tree => 1_200.0,
            SizeClass::Shrub if web => 150.0,
            SizeClass::Shrub => 250.0,
            SizeClass::Ground if web => 20.0,
            SizeClass::Ground => 35.0,
            SizeClass::Boulder if web => 250.0,
            SizeClass::Boulder => 400.0,
        }
    }

    /// The most instances a class shows (plan Global Constraints).
    pub fn cap(self, class: SizeClass) -> usize {
        let web = self == PlantTier::Web;
        match class {
            SizeClass::Tree | SizeClass::Shrub if web => 6_000,
            SizeClass::Tree | SizeClass::Shrub => 12_000,
            SizeClass::Ground if web => 12_000,
            SizeClass::Ground => 30_000,
            SizeClass::Boulder if web => 3_000,
            SizeClass::Boulder => 6_000,
        }
    }

    /// Every class's cap, by `SizeClass as usize`.
    pub fn caps(self) -> [usize; 4] {
        SizeClass::ALL.map(|c| self.cap(c))
    }
}

/// How far a class's full meshes draw (m) before its low LOD takes over; `None` for the ground
/// plants' single LOD.
pub fn full_mesh_range_m(class: SizeClass) -> Option<f32> {
    match class {
        SizeClass::Tree => Some(150.0),
        SizeClass::Shrub => Some(60.0),
        SizeClass::Ground => None,
        SizeClass::Boulder => Some(80.0),
    }
}

/// How far a class's middle meshes draw (m) before its low LOD takes over in `tier`; `None`
/// for a class without one (only trees have it). About three times the full range: the band
/// where the low cards' different outline showed most of a forest's trees.
pub fn mid_mesh_range_m(tier: PlantTier, class: SizeClass) -> Option<f32> {
    match class {
        SizeClass::Tree if tier == PlantTier::Web => Some(320.0),
        SizeClass::Tree => Some(450.0),
        _ => None,
    }
}

/// How far a class's full meshes draw (m) before its low LOD takes over, scaled by `lod_scale`.
pub fn full_mesh_range_scaled_m(class: SizeClass, lod_scale: f32) -> Option<f32> {
    let s = lod_scale.clamp(super::MODEL_LOD_MIN, 1.0);
    full_mesh_range_m(class).map(|m| m * s)
}

/// How far a class's middle meshes draw (m) before its low LOD takes over in `tier`, scaled by
/// `lod_scale`.
pub fn mid_mesh_range_scaled_m(tier: PlantTier, class: SizeClass, lod_scale: f32) -> Option<f32> {
    let s = lod_scale.clamp(super::MODEL_LOD_MIN, 1.0);
    mid_mesh_range_m(tier, class).map(|m| m * s)
}

/// A pool's crossfade margins are this share of the class's full-mesh range (its range for a
/// one-LOD class), at both ends of a LOD's range, so adjacent LODs share one band.
pub const PLANT_FADE_SHARE: f32 = 0.2;

/// The dithered range a class's `lod` draws over in `tier`, with transition distances scaled by
/// `lod_scale` (clamped to `[MODEL_LOD_MIN, 1.0]`). The outer draw range stays fixed so distant
/// plants keep drawing as low-poly meshes.
pub fn plant_range_scaled(
    tier: PlantTier,
    class: SizeClass,
    lod: PlantLod,
    lod_scale: f32,
) -> ScatterRange {
    let end = tier.range_m(class);
    match (full_mesh_range_scaled_m(class, lod_scale), lod) {
        (None, _) => ScatterRange::Dithered {
            start_m: 0.0,
            end_m: end,
            margin_m: PLANT_FADE_SHARE * end,
        },
        (Some(full), PlantLod::Full) => ScatterRange::Dithered {
            start_m: 0.0,
            end_m: full,
            margin_m: PLANT_FADE_SHARE * full,
        },
        (Some(full), PlantLod::Mid) => ScatterRange::Dithered {
            start_m: full,
            end_m: mid_mesh_range_scaled_m(tier, class, lod_scale).unwrap_or(full),
            margin_m: PLANT_FADE_SHARE * full,
        },
        (Some(full), PlantLod::Low) => ScatterRange::Dithered {
            start_m: mid_mesh_range_scaled_m(tier, class, lod_scale).unwrap_or(full),
            end_m: end,
            margin_m: PLANT_FADE_SHARE * full,
        },
    }
}

/// The dithered range a class's `lod` draws over in `tier`: the full mesh from the camera to the
/// full-mesh range, a tree's middle mesh from there to its middle range, the low LOD from
/// there to the class's range, each pair sharing one crossfade band; a one-LOD class from the
/// camera to its range.
pub fn plant_range(tier: PlantTier, class: SizeClass, lod: PlantLod) -> ScatterRange {
    plant_range_scaled(tier, class, lod, 1.0)
}

/// How far from the camera the terrain's canopy floor darkens, and the band it fades out over
/// (m): the shrubs' low LOD's end and crossfade band in `tier` (ruling R5-6), so the shade under
/// the trees ends where the understorey does.
pub fn canopy_floor_range(tier: PlantTier) -> (f32, f32) {
    match plant_range(tier, SizeClass::Shrub, PlantLod::Low) {
        ScatterRange::Dithered {
            end_m, margin_m, ..
        } => (end_m, margin_m),
        ScatterRange::Abrupt(end_m) => (end_m, 0.0),
    }
}
