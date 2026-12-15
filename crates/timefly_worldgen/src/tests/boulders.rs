//! The boulder test whose region takes its ecology bytes from the real ecology pass (moved from
//! core's `vegetation::place::boulders`).

use timefly_core::deep_time::YearsBp;
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::grid::RegionGrid;
use timefly_core::testkit::dir;
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::vegetation::place::fixtures::{field_of, grid_with, tile};
use timefly_core::vegetation::place::{Plant, PlantField, class_tile_m, place_tile};

use crate::generate::ecology::ecology_pass;

const B: SizeClass = SizeClass::Boulder;

/// The boulders of the `n × n` boulder tiles from local `(x0, z0)`.
fn boulders_in(field: &PlantField, x0: f64, z0: f64, n: usize) -> Vec<Plant> {
    let s = class_tile_m(B);
    let mut out = Vec::new();
    for i in 0..n {
        for j in 0..n {
            out.extend(place_tile(
                field,
                B,
                tile(x0 + s * i as f64, z0 + s * j as f64, B),
            ));
        }
    }
    out
}

/// Boulders per hectare over `n × n` tiles.
fn per_ha(field: &PlantField, x0: f64, z0: f64, n: usize) -> f64 {
    let s = class_tile_m(B);
    boulders_in(field, x0, z0, n).len() as f64 / ((n as f64 * s).powi(2) / 1e4)
}

/// An Alpine region whose ground is flat 2,000 m for `x < 0` (a meadow) and climbs at 0.7 from
/// `x = 0` to 6 km (scree), its ecology bytes from the real ecology pass (Task 3: roughness from
/// the biome's rock exposure and the texel slope).
fn alpine_slope_grid(biome: BiomeClass) -> RegionGrid {
    let h = |x: f64, _z: f64| (2_000.0 + 0.7 * x.clamp(0.0, 6_000.0)) as f32;
    let mut g = grid_with(
        dir(46.5, 8.0),
        YearsBp(0.0),
        biome,
        Continent::Eurasia,
        0,
        h,
    );
    for f in [&mut g.inner, &mut g.apron] {
        ecology_pass(f);
    }
    g
}

/// The brief's rule, `40 × roughness²`: a scree slope (Alpine, slope 0.7, roughness about 0.61)
/// holds about 15 boulders per hectare; a flat Alpine meadow (roughness 0.21, its biome's rock
/// alone) a few, and a flat temperate meadow (no exposed rock) none.
#[test]
fn scree_slopes_get_boulders_and_meadows_do_not() {
    let alpine = alpine_slope_grid(BiomeClass::Alpine);
    let f = field_of(&alpine);
    let scree = per_ha(&f, 2_000.0, -512.0, 6);
    let meadow = per_ha(&f, -4_000.0, -512.0, 6);
    let temperate = alpine_slope_grid(BiomeClass::TemperateBroadleaf);
    let tf = field_of(&temperate);
    let lowland = per_ha(&tf, -4_000.0, -512.0, 6);
    let temperate_scree = per_ha(&tf, 2_000.0, -512.0, 6);
    println!(
        "boulders per ha: alpine scree {scree:.1}, alpine meadow {meadow:.1}, temperate meadow \
         {lowland:.1}, temperate scree {temperate_scree:.1}"
    );
    assert!((11.0..19.0).contains(&scree), "{scree}");
    assert!(meadow < 0.15 * scree, "{meadow} vs {scree}");
    assert_eq!(lowland, 0.0);
    // A steep forest slope sheds boulders too (roughness 0.4 from the slope alone: 6.4/ha).
    assert!((4.0..9.0).contains(&temperate_scree), "{temperate_scree}");
}
