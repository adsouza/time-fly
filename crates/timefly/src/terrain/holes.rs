//! Which terrain patches can have holes in them.
//!
//! The terrain's fragment shader cuts the ground away (`discard`) over rail cuttings
//! ([`TerrainRailCuts`]) and across a mine's mouth ([`TerrainLook::mouths`]). A shader that may
//! discard keeps a tile-based GPU (every Apple one) from skipping ground that lies hidden behind
//! buildings: over Midtown Manhattan that cost 10 ms a frame at 2560 x 1440 on an M4. So a patch
//! that no hole touches draws with a pipeline that has no `discard` in it.
//!
//! The patches share one material, so the mesh picks the pipeline: [`solid_mesh`] is the patch
//! mesh with a vertex attribute the shader never reads ([`ATTRIBUTE_SOLID`]), and
//! `TerrainExtension::specialize` defines `SOLID_GROUND` for a mesh that has it. Any other mesh
//! drawn with the terrain's material keeps its holes.
//!
//! [`TerrainLook::mouths`]: super::material::TerrainLook::mouths

use bevy::math::DVec2;
use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues, VertexFormat};
use bevy::prelude::*;
use timefly_core::terrain::Patch;

use super::grid_mesh;

/// Marks a mesh whose ground has no holes. Its values mean nothing and no shader reads them.
pub const ATTRIBUTE_SOLID: MeshVertexAttribute =
    MeshVertexAttribute::new("TimeflySolidGround", 0x7f1e_0a02, VertexFormat::Unorm8x4);

/// What the shader's own arithmetic may add to a hole's reach (m): it works in `f32`.
const SLACK_M: f64 = 1.0;

/// [`grid_mesh`] for the patches with no hole in them.
pub fn solid_mesh(quads: u32) -> Mesh {
    let mesh = grid_mesh(quads);
    let marks = vec![[0; 4]; mesh.count_vertices()];
    mesh.with_inserted_attribute(ATTRIBUTE_SOLID, VertexAttributeValues::Unorm8x4(marks))
}

/// The ground a hole may lie in: `[min, max]` corners in region metres (`x`, `z`).
pub type HoleArea = [DVec2; 2];

/// The areas across the mines' mouths
/// ([`TerrainLook::mouths`](super::material::TerrainLook::mouths): two rows each, zeros for none).
pub fn mouth_areas(mouths: &[Vec4]) -> Vec<HoleArea> {
    mouths
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|[a, _]| a.w > 0.0)
        .map(|&[a, b]| {
            let reach = f64::from(a.w);
            let [a, b] = [a, b].map(|p| DVec2::new(p.x.into(), p.z.into()));
            [a.min(b) - reach, a.max(b) + reach]
        })
        .collect()
}

/// Whether `patch` touches any of `areas`.
pub fn has_hole(patch: &Patch, areas: &[HoleArea]) -> bool {
    let min = DVec2::from(patch.origin_m) - SLACK_M;
    let max = min + patch.size_m + 2.0 * SLACK_M;
    areas
        .iter()
        .any(|[lo, hi]| lo.cmple(max).all() && hi.cmpge(min).all())
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::terrain::{LodSettings, select_patches};

    fn patch(x: f64, z: f64, size_m: f64) -> Patch {
        Patch {
            origin_m: [x, z],
            size_m,
            lod: 0,
            morph_range_m: [0.0; 2],
        }
    }

    #[test]
    fn a_patch_has_a_hole_where_it_meets_an_area() {
        let area = [DVec2::new(100.0, -50.0), DVec2::new(120.0, -40.0)];
        // Over it, inside it, and sharing only an edge.
        assert!(has_hole(&patch(0.0, -100.0, 200.0), &[area]));
        assert!(has_hole(&patch(105.0, -48.0, 2.0), &[area]));
        assert!(has_hole(&patch(120.0, -45.0, 73.0), &[area]));
        // Beside it on either axis.
        assert!(!has_hole(&patch(0.0, -100.0, 73.0), &[area]));
        assert!(!has_hole(&patch(100.0, 0.0, 73.0), &[area]));
        assert!(!has_hole(&patch(0.0, -100.0, 200.0), &[]));
    }

    #[test]
    fn a_mouth_reaches_its_half_width_past_both_ends() {
        assert!(mouth_areas(&[Vec4::ZERO; 4]).is_empty());
        let first = [
            Vec4::new(10.0, 300.0, 40.0, 3.0),
            Vec4::new(4.0, 290.0, 60.0, 5.0),
        ];
        let second = [
            Vec4::new(500.0, 10.0, 0.0, 2.0),
            Vec4::new(500.0, 10.0, 20.0, 5.0),
        ];
        let area = [DVec2::new(1.0, 37.0), DVec2::new(13.0, 63.0)];
        let other = [DVec2::new(498.0, -2.0), DVec2::new(502.0, 22.0)];
        assert_eq!(mouth_areas(&[first, [Vec4::ZERO; 2]].concat()), [area]);
        assert_eq!(mouth_areas(&[first, second].concat()), [area, other]);
    }

    /// Low over the ground, one hole leaves nearly every patch solid.
    #[test]
    fn a_hole_opens_only_the_patches_round_it() {
        let camera = bevy::math::DVec3::new(0.0, 80.0, 0.0);
        let patches = select_patches(camera, 0.0, &LodSettings::region());
        let area = [DVec2::splat(500.0), DVec2::splat(628.0)];
        let open = patches.iter().filter(|p| has_hole(p, &[area])).count();
        assert!((1..=9).contains(&open), "{open} of {}", patches.len());
    }

    #[test]
    fn the_solid_mesh_is_the_patch_mesh_with_a_mark() {
        let (plain, solid) = (grid_mesh(4), solid_mesh(4));
        assert!(!plain.contains_attribute(ATTRIBUTE_SOLID));
        assert!(solid.contains_attribute(ATTRIBUTE_SOLID));
        let positions = |m: &Mesh| {
            m.attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .map(<[_]>::to_vec)
        };
        assert_eq!(positions(&plain), positions(&solid));
        assert!(
            plain
                .indices()
                .unwrap()
                .iter()
                .eq(solid.indices().unwrap().iter())
        );
    }
}
