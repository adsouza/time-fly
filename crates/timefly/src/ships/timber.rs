//! Wood on the boats: a part's shape with, for each triangle, where it lies on its timber, so that
//! planks follow the rail from stern to prow and the grain of a spar runs along it. The woods
//! themselves are [`timefly_texgen::wood`]'s.

use bevy::prelude::*;
use timefly_landmarks::geometry::{Builder, textured};
use timefly_texgen::wood::Wood;

/// The wood of a part and the width (m) of its boards.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Timber {
    pub wood: Wood,
    pub board_m: f32,
}

/// Masts, yards, oars and rails.
pub const SPAR: Timber = Timber {
    wood: Wood::Grain,
    board_m: 0.1,
};

/// A triangle's corners on its timber (m): along the grain and across it.
type Laid = [Vec2; 3];

/// Triangles, each laid on its timber. The laying is of no account on a part without one.
#[derive(Default, Clone)]
pub struct Part {
    shape: Builder,
    laid: Vec<Laid>,
}

impl Part {
    pub fn shape(&self) -> &Builder {
        &self.shape
    }

    /// Adds `points` and triangles indexing them, laid as `laid`.
    pub fn add(&mut self, points: &[Vec3], triangles: &[[usize; 3]], laid: &[Laid]) {
        debug_assert_eq!(triangles.len(), laid.len());
        self.shape.add(points, triangles);
        self.laid.extend_from_slice(laid);
    }

    /// Lays what `build` adds.
    fn build(&mut self, build: impl FnOnce(&mut Builder), lay: impl Fn([Vec3; 3]) -> Laid) {
        build(&mut self.shape);
        let new = self.shape.faces().skip(self.laid.len());
        self.laid.extend(new.map(lay));
    }

    /// Triangles boarded along the hull.
    pub fn boarded(&mut self, points: &[Vec3], triangles: &[[usize; 3]]) {
        self.build(|b| b.add(points, triangles), boards);
    }

    /// An upright box, its boards level.
    pub fn block(&mut self, centre: Vec3, size: Vec3) {
        self.build(|b| b.cuboid(centre, size, Quat::IDENTITY), boards);
    }

    /// A turned box, its grain along `axis`.
    pub fn beam(&mut self, centre: Vec3, size: Vec3, turn: Quat, axis: Vec3) {
        self.build(|b| b.cuboid(centre, size, turn), |t| round(centre, axis, t));
    }

    /// A round spar from `a` to `b`.
    pub fn spar(&mut self, a: Vec3, b: Vec3, radius: f32) {
        let axis = (b - a).normalize_or(Vec3::Y);
        self.build(|p| p.prism(a, b, radius), |t| round(a, axis, t));
    }

    /// Takes in `other`, moved by `offset`.
    pub fn append(&mut self, other: &Part, offset: Vec3) {
        self.shape.append_shifted(&other.shape, offset);
        self.laid.extend_from_slice(&other.laid);
    }

    /// `mesh`, made of this part's shape with three corners a triangle, with its place on `timber`
    /// in the UVs and the tangents that carry the wood's relief.
    pub fn on_timber(&self, mesh: Mesh, timber: Timber) -> Mesh {
        let [along, across] = timber.wood.span_boards().map(|n| n * timber.board_m);
        let uv: Vec<Vec2> = self
            .laid
            .iter()
            .flatten()
            .map(|at| *at / Vec2::new(along, across))
            .collect();
        textured(mesh, &uv)
    }
}

/// Boards over a face by the way it looks: along the hull on a deck, a roof or a side, and across
/// it on an end.
fn boards(t: [Vec3; 3]) -> Laid {
    let n = (t[1] - t[0]).cross(t[2] - t[0]).abs();
    t.map(|p| {
        if n.y >= n.x.max(n.z) {
            Vec2::new(p.x, p.z)
        } else if n.z >= n.x {
            Vec2::new(p.x, -p.y)
        } else {
            Vec2::new(p.z, -p.y)
        }
    })
}

/// Grain along the unit vector `axis` through `at`, and round it.
fn round(at: Vec3, axis: Vec3, t: [Vec3; 3]) -> Laid {
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let flat = |p: Vec3| Vec2::new((p - at).dot(u), (p - at).dot(v));
    let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
    if n.dot(axis).abs() > 0.7 {
        // The end of the spar.
        return t.map(flat);
    }
    let middle = flat((t[0] + t[1] + t[2]) / 3.0);
    t.map(|p| {
        let q = flat(p);
        // From the face's middle, so that no face spans the turn from π to −π.
        let angle = middle.to_angle() + middle.angle_to(q);
        Vec2::new((p - at).dot(axis), angle * q.length())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn read<const N: usize>(
        mesh: &Mesh,
        attribute: bevy::mesh::MeshVertexAttribute,
    ) -> Vec<[f32; N]> {
        let values = mesh.attribute(attribute).unwrap();
        let bytes: &[f32] = match values {
            VertexAttributeValues::Float32x2(v) => v.as_flattened(),
            VertexAttributeValues::Float32x3(v) => v.as_flattened(),
            VertexAttributeValues::Float32x4(v) => v.as_flattened(),
            _ => panic!("not floats"),
        };
        bytes.as_chunks::<N>().0.to_vec()
    }

    fn laid(part: &Part, timber: Timber) -> Mesh {
        part.on_timber(part.shape().smooth_mesh(), timber)
    }

    /// The grain runs along a spar, whichever way it points, at its true scale.
    #[test]
    fn a_spar_s_grain_runs_along_it() {
        for end in [Vec3::Y * 9.0, Vec3::new(4.0, 1.0, -3.0), Vec3::Z * 6.0] {
            let mut part = Part::default();
            part.spar(Vec3::ONE, Vec3::ONE + end, 0.2);
            let mesh = laid(&part, SPAR);
            let normals = read::<3>(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let tangents = read::<4>(&mesh, Mesh::ATTRIBUTE_TANGENT);
            let axis = end.normalize();
            for (n, t) in normals.iter().zip(&tangents) {
                let (n, t) = (Vec3::from(*n), Vec3::from_slice(&t[..3]));
                assert!(n.dot(t).abs() < 1e-3 && (t.length() - 1.0).abs() < 1e-3);
                if n.dot(axis).abs() < 0.5 {
                    assert!(t.dot(axis).abs() > 0.99, "{end}: {t}");
                }
            }
            let along: Vec<f32> = read::<2>(&mesh, Mesh::ATTRIBUTE_UV_0)
                .iter()
                .map(|uv| uv[0] * 16.0 * SPAR.board_m)
                .collect();
            let reach = along.iter().copied().fold(f32::MIN, f32::max);
            assert!((reach - end.length()).abs() < 1e-3, "{reach}");
        }
    }

    /// A face's relief leans the way its texture says: `w` picks the side `v` grows to.
    #[test]
    fn tangent_frames_follow_the_texture() {
        let mut part = Part::default();
        part.block(Vec3::ZERO, Vec3::new(5.0, 2.0, 3.0));
        let timber = Timber {
            wood: Wood::Planks,
            board_m: 0.25,
        };
        let mesh = laid(&part, timber);
        let p = read::<3>(&mesh, Mesh::ATTRIBUTE_POSITION);
        let n = read::<3>(&mesh, Mesh::ATTRIBUTE_NORMAL);
        let t = read::<4>(&mesh, Mesh::ATTRIBUTE_TANGENT);
        let uv = read::<2>(&mesh, Mesh::ATTRIBUTE_UV_0);
        for k in (0..p.len()).step_by(3) {
            let along = Vec3::from_slice(&t[k][..3]);
            let across = Vec3::from(n[k]).cross(along) * t[k][3];
            for j in [k + 1, k + 2] {
                let step = Vec3::from(p[j]) - Vec3::from(p[k]);
                let [du, dv] = [uv[j][0] - uv[k][0], uv[j][1] - uv[k][1]];
                assert!((step.dot(along) - du * 16.0 * 0.25).abs() < 1e-3);
                assert!((step.dot(across) - dv * 8.0 * 0.25).abs() < 1e-3);
            }
        }
    }
}
