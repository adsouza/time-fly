use super::*;
use crate::geo::RenderDir;
use crate::hydrology::CubeLattice;
use crate::region::biome::{BiomeClass, biome_from_koppen, zonal_biome};
use crate::region::coarse::{CoarseSample, LatticeKey};
use crate::testkit::river_hydro;

/// Land wherever x > -0.2 (era frame), sea elsewhere; the land north of the equator carries
/// Köppen Af (1) and the land south of it none, so the zonal rule decides there.
struct Field;

impl CoarseField for Field {
    fn sample(&self, era_dir: RenderDir) -> CoarseSample {
        let d = era_dir.0.normalize();
        let land = d.x > -0.2;
        CoarseSample {
            elevation_m: if land { 200.0 } else { -3000.0 },
            ice: 0.0,
            koppen: (land && d.y > 0.0).then_some(1),
            lattice: LatticeKey::Geographic(d),
        }
    }

    fn source_spacing_m(&self) -> f64 {
        100_000.0
    }
}

fn biomes(age_years: f64) -> GlobeBiomes {
    let hydro = river_hydro(CubeLattice { n: 16 }, &[], Vec::new());
    GlobeBiomes::build(32, &Field, &hydro, None, YearsBp(age_years), 0.0)
}

#[test]
fn each_texel_takes_the_biome_of_its_own_direction() {
    let n = 32;
    let b = biomes(0.0);
    assert_eq!(b.biomes.len(), 6 * n as usize * n as usize);
    assert_eq!(b.era, VegetationEra::Modern);
    for (i, &got) in b.biomes.iter().enumerate() {
        let face = CubeFace::ALL[i / (n * n) as usize];
        let row = (i / n as usize) as u32 % n;
        let col = i as u32 % n;
        let d = texel_center_dir(face, col, row, n).0.normalize();
        let want = if d.x <= -0.2 {
            NO_BIOME
        } else if d.y > 0.0 {
            biome_from_koppen(1).unwrap() as u8
        } else {
            // No Köppen code and no coast distances: the zonal rule, far inland.
            let lat = d.y.clamp(-1.0, 1.0).asin().to_degrees();
            zonal_biome(lat, 200.0, COAST_UNKNOWN_KM, 0.0) as u8
        };
        assert_eq!(got, want, "texel {i} at {d:?}");
    }
    assert!(b.biomes.contains(&(BiomeClass::TropicalRainforest as u8)));
    assert!(b.biomes.contains(&NO_BIOME));
}

#[test]
fn an_era_before_grasses_paints_its_own_biomes() {
    let modern = biomes(0.0);
    let early = biomes(380.0e6);
    assert_ne!(early.era, VegetationEra::Modern);
    for (&m, &e) in modern.biomes.iter().zip(&early.biomes) {
        let want = match BiomeClass::from_u8(m) {
            Some(b) => effective_biome(early.era, b) as u8,
            None => NO_BIOME,
        };
        assert_eq!(e, want);
    }
}

/// Each land texel is retaken by its own direction and biome; the sea is left alone.
#[test]
fn a_retake_sees_each_land_texel_once_in_its_place() {
    let (old, mut new) = (biomes(0.0), biomes(0.0));
    new.retake(|dir, biome| {
        if dir.0.y > 0.5 {
            assert_eq!(biome, biome_from_koppen(1).unwrap());
            BiomeClass::Tundra
        } else {
            biome
        }
    });
    let n = 32;
    for (i, (&o, &p)) in old.biomes.iter().zip(&new.biomes).enumerate() {
        let i = i as u32;
        let dir = texel_center_dir(CubeFace::ALL[(i / (n * n)) as usize], i % n, i / n % n, n);
        let taken = o != NO_BIOME && dir.0.y > 0.5;
        assert_eq!(p, if taken { BiomeClass::Tundra as u8 } else { o });
    }
}
