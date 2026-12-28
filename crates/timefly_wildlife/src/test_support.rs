//! A flat region on a river bank for the tests to stand animals on (here and in the shell's
//! wildlife tests, through the `test-support` feature).

use crate::Land;
use bevy_math::Vec3;
use bevy_mesh::Mesh;
use std::sync::Arc;
use timefly_core::{
    deep_time::YearsBp,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{Field, RegionGrid, RegionSpec},
    region::{APRON_SIZE_M, REGION_SIZE_M, grid::encode_river},
    terrain::LodSettings,
    vegetation::kinds::PlantKind,
};

/// The lowest and highest corner of `mesh`'s box.
pub fn bounds(mesh: &Mesh) -> (Vec3, Vec3) {
    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let points = points.as_float3().unwrap();
    points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &p| {
        (lo.min(p.into()), hi.max(p.into()))
    })
}

/// A region grid and its LOD lattice, owned: [`Bank::land`] borrows them as a [`Land`].
pub struct Bank {
    pub grid: Arc<RegionGrid>,
    pub settings: LodSettings,
}

impl Bank {
    /// The bank as animals see it, with no leaf cards on its trees (the shell's tests give the
    /// plant meshes' own).
    pub fn land(&self) -> Land<'_> {
        Land {
            grid: &self.grid,
            settings: &self.settings,
            leaves: no_leaves,
        }
    }
}

/// No leaf cards on any tree.
pub fn no_leaves(_: PlantKind, _: usize) -> &'static [Vec3] {
    &[]
}

/// Level ground at `level` falling `slope` toward +x, its water at `level`, with a river
/// along x = 10 when `river`.
pub fn bank(level: f32, slope: f32, river: bool) -> Bank {
    let field = |size: f64| {
        let mut f = Field::dry(257, size, vec![level; 257 * 257], vec![[0; 4]; 257 * 257]);
        for col in 0..257 {
            let x = f.local_of(0, col).0 as f32;
            for row in 0..257 {
                let i = (row * 257 + col) as usize;
                f.elevation_m_mut()[i] = level - x * slope;
                f.water_level_m_mut()[i] = level;
                if river {
                    f.river_mut()[i] = encode_river(10. - (x - 10.).abs(), 0., 1., x - 10.);
                }
            }
        }
        f
    };
    let spec = RegionSpec {
        inner_res: 257,
        apron_res: 257,
        ..RegionSpec::new(geo_to_render(latlon_to_geo(-19., 25.)), YearsBp(0.), 1)
    };
    Bank {
        grid: Arc::new(RegionGrid {
            spec,
            inner: field(REGION_SIZE_M),
            apron: field(APRON_SIZE_M),
            boulders: Vec::new(),
        }),
        settings: LodSettings::region(),
    }
}
