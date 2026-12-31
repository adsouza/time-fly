//! What the swimmers' models are put together from: a body and the limbs that turn on it, and the
//! eyes, fins and paint they share.

use std::f32::consts::TAU;

use bevy_mesh::VertexAttributeValues;
use timefly_geom::Builder;

use crate::prelude::*;

/// The black of an eye's pupil, and of the darkest skins.
pub(super) const BLACK: Vec3 = Vec3::new(0.012, 0.013, 0.016);

/// A part that turns about its joint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limb {
    pub joint: Vec3,
    pub axis: Vec3,
    /// How far either way it turns (radians), about the turn it rests at.
    pub reach: f32,
    pub rest: f32,
    /// How far behind the first limb it beats (radians).
    pub lag: f32,
}

impl Limb {
    /// The limb's place on the body at `beat` (radians).
    pub fn at(&self, beat: f64) -> Transform {
        let turn = self.rest + self.reach * (beat as f32 - self.lag).sin();
        Transform::from_translation(self.joint)
            .with_rotation(Quat::from_axis_angle(self.axis, turn))
    }
}

/// The body and the limbs of an animal.
pub struct Model {
    pub body: Mesh,
    pub limbs: Vec<(Mesh, Limb)>,
}

/// `b` smoothly shaded, painted by each corner's place and the way it faces.
pub(super) fn painted(b: &Builder, paint: impl Fn(Vec3, Vec3) -> Vec3) -> Mesh {
    let mut mesh = b.smooth_mesh();
    let read = |a| match mesh.attribute(a) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => Vec::new(),
    };
    let (points, normals) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
    let colours: Vec<[f32; 4]> = points
        .iter()
        .zip(&normals)
        .map(|(p, n)| paint(Vec3::from(*p), Vec3::from(*n)).extend(1.0).to_array())
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_1);
    mesh
}

pub(super) fn add(whole: &mut Mesh, part: &Mesh) {
    whole.merge(part).expect("the parts share their attributes");
}

/// What the last three of each of `sections` are at `t`, on a smooth curve through them: a body's
/// middle's height and its half height and breadth. The first of each is where it stands, from the
/// snout (0) to the tail (1).
pub(super) fn along(sections: &[[f32; 4]], t: f32) -> [f32; 3] {
    let last = sections.len() - 1;
    let k = sections.windows(2).position(|w| t <= w[1][0]);
    let k = k.unwrap_or(last - 1);
    let (a, b) = (sections[k], sections[k + 1]);
    let (before, after) = (sections[k.saturating_sub(1)], sections[(k + 2).min(last)]);
    let wide = b[0] - a[0];
    let f = ((t - a[0]) / wide).clamp(0.0, 1.0);
    let (f2, f3) = (f * f, f * f * f);
    std::array::from_fn(|j| {
        let j = j + 1;
        let into = (b[j] - before[j]) / (b[0] - before[0]) * wide;
        let out = (after[j] - a[j]) / (after[0] - a[0]) * wide;
        (2.0 * f3 - 3.0 * f2 + 1.0) * a[j]
            + (f3 - 2.0 * f2 + f) * into
            + (3.0 * f2 - 2.0 * f3) * b[j]
            + (f3 - f2) * out
    })
}

/// 1 at 0, falling smoothly to 0 at ±1.
pub(super) fn bump(x: f32) -> f32 {
    let t = (1.0 - x * x).max(0.0);
    t * t
}

pub(super) fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Dark above, pale below, as nearly everything that swims is.
pub(super) fn shaded(back: Vec3, belly: Vec3, n: Vec3) -> Vec3 {
    let t = ((0.35 - n.y) / 0.9).clamp(0.0, 1.0);
    back.lerp(belly, t * t * (3.0 - 2.0 * t))
}

/// A thin fin over the outline `points` (its root first), a little thick at its root.
pub(super) fn fin(b: &mut Builder, points: &[Vec3], thick: Vec3) {
    let middle = points.iter().copied().sum::<Vec3>() / points.len() as f32;
    let n = points.len();
    let mut all = points.to_vec();
    all.extend([middle + thick, middle - thick]);
    let mut tris = Vec::new();
    for k in 0..n {
        let j = (k + 1) % n;
        tris.extend([[k, j, n], [j, k, n + 1]]);
    }
    b.add(&all, &tris);
}

/// An eye of radius `r` lying on the skin at `at`, which faces `out`: a low dome with a black pupil
/// in a ring of the colour `iris`, dark at its rim.
pub(super) fn eye(at: Vec3, out: Vec3, r: f32, iris: Vec3) -> Mesh {
    // How far out each ring is and how high it stands, in radii. The last goes under the skin.
    const RINGS: [[f32; 2]; 5] = [
        [0.60, 0.19],
        [0.68, 0.16],
        [0.88, 0.07],
        [1.0, 0.0],
        [1.0, -0.6],
    ];
    const SIDES: usize = 14;
    let u = out.any_orthonormal_vector();
    let v = out.cross(u);
    let corner = |[far, high]: [f32; 2], k: usize| {
        let (s, c) = (TAU * k as f32 / SIDES as f32).sin_cos();
        at + r * (far * (u * c + v * s) + high * out)
    };
    let mut dome = Builder::default();
    for k in 0..SIDES {
        let j = k + 1;
        dome.add(
            &[
                at + r * 0.3 * out,
                corner(RINGS[0], k),
                corner(RINGS[0], j % SIDES),
            ],
            &[[0, 1, 2]],
        );
        for pair in RINGS.windows(2) {
            dome.add(
                &[
                    corner(pair[0], k),
                    corner(pair[1], k),
                    corner(pair[1], j % SIDES),
                    corner(pair[0], j % SIDES),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
        }
    }
    painted(&dome, |p, _| {
        let far = (p - at).reject_from(out).length() / r;
        if far < 0.64 {
            BLACK
        } else if far < 0.94 {
            iris
        } else {
            iris * 0.15
        }
    })
}

/// A bubble: eight faces are enough for something so small.
pub(super) fn b_bubble(b: &mut Builder, at: Vec3, r: f32) {
    let p = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| [at + a * r, at - a * r]);
    let [[x, nx], [y, ny], [z, nz]] = p;
    b.add(
        &[x, nx, y, ny, z, nz],
        &[
            [2, 4, 0],
            [2, 1, 4],
            [2, 5, 1],
            [2, 0, 5],
            [3, 0, 4],
            [3, 4, 1],
            [3, 1, 5],
            [3, 5, 0],
        ],
    );
}
