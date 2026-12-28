//! The era's biomes over the whole globe (Plan B step 5, the handoff): near the dive the globe
//! blends its painterly palette toward the region's biome paint, so the land just above the
//! cloud reads as the land below it. Each texel of a cube map in the era frame takes the biome
//! a region's apron would give its direction ([`surface_biome`], the rule region texels use):
//! today's Köppen code from the overview where the field reads one, else the zonal rule with the
//! pass's distance to the coast; the era's climate where it has one; then the vegetation era's
//! [`effective_biome`]. Sea texels (at or below the era's sea level) hold [`NO_BIOME`].
//!
//! It lives beside the water pass because it needs the pass's coast distances and the same
//! inputs (the era's coarse field and climate grids); the shell turns the biomes into colours.

use super::EraHydrology;
use super::climate::RegionClimate;
use crate::cube::{CubeFace, texel_center_dir};
use crate::deep_time::YearsBp;
use crate::geo::RenderDir;
use crate::region::biome::{
    BiomeClass, VegetationEra, effective_biome, snowline_raise_m, surface_biome, vegetation_era,
};
use crate::region::coarse::CoarseField;
use crate::work::Checkpoint;

/// A sea texel, or one the field gives no land.
pub const NO_BIOME: u8 = 255;
/// The distance to the coast (km) where the pass has none: far inland, as a region's own
/// fallback reads it.
const COAST_UNKNOWN_KM: f64 = 1.0e6;
/// Texels between two of [`GlobeBiomes::build_sliced`]'s checkpoints: a deep era's sample takes
/// up to about 30 µs on a slow core, so half a millisecond or so.
const CHECK_TEXELS: u32 = 16;

/// The era's biome per cube texel.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobeBiomes {
    /// Texels per face side.
    pub n: u32,
    /// The vegetation era the biomes are painted in.
    pub era: VegetationEra,
    /// `[face][row][col]` (face-major, then row, then column): a `BiomeClass` byte, or
    /// [`NO_BIOME`].
    pub biomes: Vec<u8>,
}

impl GlobeBiomes {
    /// [`build_sliced`](Self::build_sliced) in one go.
    pub fn build(
        n: u32,
        field: &dyn CoarseField,
        hydro: &EraHydrology,
        climate: Option<&RegionClimate>,
        age: YearsBp,
        sea_level_anomaly_m: f64,
    ) -> GlobeBiomes {
        futures_lite::future::block_on(Self::build_sliced(
            n,
            field,
            hydro,
            climate,
            age,
            sea_level_anomaly_m,
            &mut (),
        ))
    }

    /// The biomes of the era at `age` on an `n`-per-face cube: the field's sparse sample at
    /// each texel's centre (era frame), the pass's distance to the coast, and the era's climate
    /// where regions of that age read one (`climate`: `Some` only for ages up to
    /// `CLIMATE_MAX_KA`, as the shell's region jobs pass it).
    pub async fn build_sliced(
        n: u32,
        field: &dyn CoarseField,
        hydro: &EraHydrology,
        climate: Option<&RegionClimate>,
        age: YearsBp,
        sea_level_anomaly_m: f64,
        checkpoint: &mut impl Checkpoint,
    ) -> GlobeBiomes {
        let era = vegetation_era(age);
        let coast = hydro.has_coast_distances();
        let mut biomes = Vec::with_capacity(6 * n as usize * n as usize);
        for face in CubeFace::ALL {
            for row in 0..n {
                for col in 0..n {
                    if col.is_multiple_of(CHECK_TEXELS) {
                        checkpoint.checkpoint().await;
                    }
                    let dir = texel_center_dir(face, col, row, n);
                    let s = field.sample_sparse(dir);
                    if s.elevation_m <= 0.0 {
                        biomes.push(NO_BIOME);
                        continue;
                    }
                    let coast_km = if coast {
                        f64::from(hydro.coast_km(dir))
                    } else {
                        COAST_UNKNOWN_KM
                    };
                    let biome = surface_biome(
                        s.koppen,
                        || field.paleolat(dir),
                        s.elevation_m,
                        coast_km,
                        sea_level_anomaly_m,
                        snowline_raise_m(s.koppen, coast_km),
                        climate.is_some(),
                        || climate.map(|c| c.climates(dir)).unwrap_or_default(),
                    );
                    biomes.push(effective_biome(era, biome) as u8);
                }
            }
        }
        GlobeBiomes { n, era, biomes }
    }

    /// Gives every land texel the biome `take` has for its direction and its own biome.
    pub fn retake(&mut self, take: impl Fn(RenderDir, BiomeClass) -> BiomeClass) {
        let n = self.n;
        let mut texels = self.biomes.iter_mut();
        for face in CubeFace::ALL {
            for row in 0..n {
                for (col, texel) in (0..n).zip(&mut texels) {
                    if let Some(biome) = BiomeClass::from_u8(*texel) {
                        *texel = take(texel_center_dir(face, col, row, n), biome) as u8;
                    }
                }
            }
        }
    }

    /// The bytes the biomes hold.
    pub fn bytes(&self) -> usize {
        self.biomes.len()
    }
}

#[cfg(test)]
mod tests;
