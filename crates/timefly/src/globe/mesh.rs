//! Globe geometry: cube-spheres for the ocean shell and the atmosphere, and the bridge
//! composite's full-screen triangle. The recent globe and the plates draw level-of-detail
//! patches (`patches`, `timefly_core::globe::lod` and `plate_lod`).
//!
//! Every corner is keyed by its integer position on the cube lattice, so a corner shared by
//! neighbouring cells or cube faces always gets the identical direction (bit for bit).

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::CompareFunction;
use timefly_core::cube::CubeFace;

/// The plates' depth test (reversed Z, as Bevy's opaque pass); set explicitly by
/// `PlateMaterial` so the draw-order rule below cannot drift from it.
pub const PIECE_DEPTH_COMPARE: CompareFunction = CompareFunction::GreaterEqual;

/// Whether a later-drawn primitive wins an exact depth tie under `compare`.
pub fn later_draw_wins_ties(compare: CompareFunction) -> bool {
    matches!(
        compare,
        CompareFunction::GreaterEqual | CompareFunction::LessEqual | CompareFunction::Always
    )
}

/// A corner on the cube lattice, in units of half a cell: each coordinate is in `-n..=n`.
type CornerKey = [i32; 3];

/// The lattice key of corner `(i, j)` (column, row; each `0..=n`) of `face`, matching
/// [`timefly_core::cube::texel_center_dir`]'s face table.
fn corner_key(face: CubeFace, i: u32, j: u32, n: u32) -> CornerKey {
    let s = 2 * i as i32 - n as i32;
    let t = 2 * j as i32 - n as i32;
    let n = n as i32;
    match face {
        CubeFace::PosX => [n, -t, -s],
        CubeFace::NegX => [-n, -t, s],
        CubeFace::PosY => [s, n, t],
        CubeFace::NegY => [s, -n, -t],
        CubeFace::PosZ => [s, -t, n],
        CubeFace::NegZ => [-s, -t, -n],
    }
}

fn key_dir_f64(key: CornerKey) -> bevy::math::DVec3 {
    bevy::math::DVec3::new(f64::from(key[0]), f64::from(key[1]), f64::from(key[2])).normalize()
}

/// The unit direction of a lattice corner, computed once from the key (f64, then rounded).
fn key_dir(key: CornerKey) -> [f32; 3] {
    key_dir_f64(key).as_vec3().to_array()
}

/// The four corners of a cell, counter-clockwise seen from outside the sphere.
fn cell_corners(face: CubeFace, col: u32, row: u32, n: u32) -> [CornerKey; 4] {
    let c = [
        corner_key(face, col, row, n),
        corner_key(face, col + 1, row, n),
        corner_key(face, col + 1, row + 1, n),
        corner_key(face, col, row + 1, n),
    ];
    let d: Vec<Vec3> = c.iter().map(|&k| Vec3::from(key_dir(k))).collect();
    if (d[1] - d[0]).cross(d[2] - d[0]).dot(d[0]) >= 0.0 {
        c
    } else {
        [c[0], c[3], c[2], c[1]]
    }
}

/// Unit-sphere geometry with shared, watertight vertices.
#[derive(Clone, Debug, PartialEq)]
pub struct SphereGeometry {
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

/// A cube-sphere with `n x n` quads per face: `6n² + 2` shared vertices, outward winding.
pub fn cube_sphere(n: u32) -> SphereGeometry {
    let mut vertices: HashMap<CornerKey, u32> = HashMap::new();
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for face in CubeFace::ALL {
        for row in 0..n {
            for col in 0..n {
                let ids = cell_corners(face, col, row, n).map(|k| {
                    *vertices.entry(k).or_insert_with(|| {
                        positions.push(key_dir(k));
                        positions.len() as u32 - 1
                    })
                });
                indices.extend_from_slice(&[ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
            }
        }
    }
    SphereGeometry { positions, indices }
}

impl SphereGeometry {
    pub fn to_mesh(&self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions.clone())
        .with_inserted_indices(Indices::U32(self.indices.clone()))
    }
}

/// A full-screen triangle in clip space, for the bridge composite.
pub fn fullscreen_triangle() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[-1.0f32, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]],
    )
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use timefly_core::cube::texel_center_dir;

    fn v(p: [f32; 3]) -> Vec3 {
        Vec3::from(p)
    }

    /// Every triangle winds counter-clockwise seen from outside.
    fn assert_outward(positions: &[[f32; 3]], indices: &[u32]) {
        for t in indices.chunks(3) {
            let (a, b, c) = (
                v(positions[t[0] as usize]),
                v(positions[t[1] as usize]),
                v(positions[t[2] as usize]),
            );
            assert!(
                (b - a).cross(c - a).dot(a + b + c) > 0.0,
                "inward triangle {t:?}"
            );
        }
    }

    fn assert_unit(positions: &[[f32; 3]]) {
        for p in positions {
            assert!((v(*p).length() - 1.0).abs() < 1e-6, "{p:?}");
        }
    }

    #[test]
    fn cube_sphere_is_watertight_with_outward_winding() {
        for n in [1, 3, 8] {
            let s = cube_sphere(n);
            assert_eq!(s.positions.len(), (6 * n * n + 2) as usize, "n = {n}");
            assert_unit(&s.positions);
            assert_outward(&s.positions, &s.indices);
            let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
            for t in s.indices.chunks(3) {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *edges.entry((a.min(b), a.max(b))).or_default() += 1;
                }
            }
            assert!(
                edges.values().all(|&c| c == 2),
                "every edge has two triangles"
            );
        }
    }

    #[test]
    fn cube_face_edges_share_identical_directions() {
        // Positions are unique: corners shared by faces were merged, not duplicated nearly.
        let s = cube_sphere(8);
        let unique: HashSet<[u32; 3]> = s.positions.iter().map(|p| p.map(f32::to_bits)).collect();
        assert_eq!(unique.len(), s.positions.len());
        // The +X face's right edge is the -Z face's left edge.
        for j in 0..=8 {
            assert_eq!(
                corner_key(CubeFace::PosX, 8, j, 8),
                corner_key(CubeFace::NegZ, 0, j, 8)
            );
        }
        // Cell corners bracket the texel centre the shared convention defines.
        let c = cell_corners(CubeFace::PosY, 2, 5, 8).map(key_dir);
        let mean = c.iter().fold(Vec3::ZERO, |acc, p| acc + v(*p)).normalize();
        let centre = texel_center_dir(CubeFace::PosY, 2, 5, 8).0.as_vec3();
        assert!(mean.angle_between(centre) < 0.01);
    }
}
