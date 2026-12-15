//! Synthetic regions and plant fields for the placement tests here and in the worldgen crate.

use super::*;
use crate::geo::RenderDir;
use crate::region::grid::RegionSpec;
use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
use crate::vegetation::lattice::TileRect;

/// A synthetic region at `centre` and `age`: every texel `biome` on `continent`, heights
/// `h(x, z)`, the ecology bytes `[0, continent, roughness, 255]` (no water, no riparian), no
/// ice. Inner 257 texels (1.17 km), apron 129 (18.75 km: its blend band, four apron texels
/// inside the inner field's edge, starts at 75 km).
pub fn grid_with(
    centre: RenderDir,
    age: YearsBp,
    biome: BiomeClass,
    continent: Continent,
    roughness: u8,
    h: impl Fn(f64, f64) -> f32,
) -> RegionGrid {
    let era = vegetation_era(age);
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut elevation = Vec::with_capacity(n);
        for row in 0..res {
            for col in 0..res {
                let step = size_m / f64::from(res - 1);
                let (x, z) = (
                    -size_m / 2.0 + f64::from(col) * step,
                    -size_m / 2.0 + f64::from(row) * step,
                );
                elevation.push(h(x, z));
            }
        }
        let mut f = Field::dry(
            res,
            size_m,
            elevation,
            vec![[biome as u8, era as u8, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, continent as u8, roughness, 255];
        }
        f
    };
    RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(centre, age, 1)
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    }
}

pub fn field_of(grid: &RegionGrid) -> PlantField<'_> {
    PlantField::new(grid, LodSettings::region())
}

pub fn tile(x: f64, z: f64, class: SizeClass) -> TileRect {
    TileRect {
        min_m: [x, z],
        size_m: class_tile_m(class),
    }
}

/// Whether the point is in drawn water, as placement's rule reads it.
pub fn in_drawn_water(grid: &RegionGrid, x: f64, z: f64) -> bool {
    blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + DRAWN_WATER_M
}
