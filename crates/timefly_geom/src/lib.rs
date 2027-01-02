//! Procedural primitives shared by landmarks, settlements, railways, ships, wildlife and plant
//! details, flat or smooth shaded.
use bevy_asset::RenderAssetUsages;
use bevy_color::prelude::*;
use bevy_color::{Luminance, Mix};
use bevy_math::prelude::*;
use bevy_mesh::{Mesh, PrimitiveTopology};

pub mod lettering;
mod pierce;
pub mod sculpt;
mod scutes;
mod textured;
pub use pierce::Hole;
pub use scutes::{Scute, scutes};
pub use textured::textured;

/// The `i`th of `n` directions spread evenly round a turn.
pub fn radial(i: usize, n: usize) -> Vec2 {
    Vec2::from_angle(std::f32::consts::TAU * i as f32 / n as f32)
}

/// Whether `p` lies inside `ring`.
pub fn within(ring: &[Vec2], p: Vec2) -> bool {
    let n = ring.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + n - 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            inside = !inside;
        }
    }
    inside
}

/// Sides of a regular prism.
const PRISM_SIDES: usize = 6;

/// Triangles in flat-shaded positions, built up part by part.
#[derive(Default, Clone)]
pub struct Builder {
    positions: Vec<Vec3>,
    triangles: Vec<[usize; 3]>,
}

impl Builder {
    /// Adds `points` and triangles indexing them (from 0).
    pub fn add(&mut self, points: &[Vec3], triangles: &[[usize; 3]]) {
        let base = self.positions.len();
        self.positions.extend_from_slice(points);
        self.triangles
            .extend(triangles.iter().map(|t| t.map(|i| base + i)));
    }

    /// Every triangle's corners.
    pub fn faces(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.triangles.iter().map(|t| t.map(|i| self.positions[i]))
    }

    /// A box of `size` centred at `centre`, turned by `rotation`.
    pub fn cuboid(&mut self, centre: Vec3, size: Vec3, rotation: Quat) {
        let h = size / 2.0;
        let corner =
            |x: f32, y: f32, z: f32| centre + rotation * Vec3::new(x * h.x, y * h.y, z * h.z);
        let p: Vec<Vec3> = [
            (-1., -1., -1.),
            (1., -1., -1.),
            (1., 1., -1.),
            (-1., 1., -1.),
            (-1., -1., 1.),
            (1., -1., 1.),
            (1., 1., 1.),
            (-1., 1., 1.),
        ]
        .iter()
        .map(|&(x, y, z)| corner(x, y, z))
        .collect();
        self.add(
            &p,
            &[
                [0, 2, 1],
                [0, 3, 2],
                [4, 5, 6],
                [4, 6, 7],
                [0, 1, 5],
                [0, 5, 4],
                [3, 7, 6],
                [3, 6, 2],
                [0, 4, 7],
                [0, 7, 3],
                [1, 2, 6],
                [1, 6, 5],
            ],
        );
    }

    /// A closed prism of `radius` from `a` to `b` ([`PRISM_SIDES`] sides).
    pub fn prism(&mut self, a: Vec3, b: Vec3, radius: f32) {
        let axis = (b - a).normalize_or(Vec3::Y);
        let side = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = axis.cross(side).normalize() * radius;
        let v = axis.cross(u).normalize() * radius;
        let mut p = Vec::new();
        for k in 0..PRISM_SIDES {
            let t = std::f32::consts::TAU * k as f32 / PRISM_SIDES as f32;
            let r = u * t.cos() + v * t.sin();
            p.push(a + r);
            p.push(b + r);
        }
        p.push(a);
        p.push(b);
        let (ca, cb) = (2 * PRISM_SIDES, 2 * PRISM_SIDES + 1);
        let mut tris = Vec::new();
        for k in 0..PRISM_SIDES {
            let (i, j) = (2 * k, 2 * ((k + 1) % PRISM_SIDES));
            tris.push([i, j, j + 1]);
            tris.push([i, j + 1, i + 1]);
            tris.push([ca, j, i]);
            tris.push([cb, i + 1, j + 1]);
        }
        self.add(&p, &tris);
    }

    /// A quad strip grid of `rows × cols` cells over `at(s, t)` for `s, t` in `[0, 1]`.
    pub fn sheet(&mut self, rows: usize, cols: usize, at: impl Fn(f32, f32) -> Vec3) {
        let mut p = Vec::new();
        for r in 0..=rows {
            for c in 0..=cols {
                p.push(at(c as f32 / cols as f32, r as f32 / rows as f32));
            }
        }
        let idx = |r: usize, c: usize| r * (cols + 1) + c;
        let mut tris = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                tris.push([idx(r, c), idx(r, c + 1), idx(r + 1, c + 1)]);
                tris.push([idx(r, c), idx(r + 1, c + 1), idx(r + 1, c)]);
            }
        }
        self.add(&p, &tris);
    }

    /// Appends `other` moved by `offset`.
    pub fn append_shifted(&mut self, other: &Builder, offset: Vec3) {
        let moved: Vec<Vec3> = other.positions.iter().map(|p| *p + offset).collect();
        self.add(&moved, &other.triangles);
    }

    /// Appends `other` with every point moved by `f` (a turn about a joint, say).
    pub fn append_with(&mut self, other: &Builder, f: impl Fn(Vec3) -> Vec3) {
        let moved: Vec<Vec3> = other.positions.iter().map(|p| f(*p)).collect();
        self.add(&moved, &other.triangles);
    }

    /// The triangles whose normal's cosine with `way` (a unit vector) is `least` or more: a
    /// relief's front, without the back that lies in its slab.
    pub fn facing(&self, way: Vec3, least: f32) -> Builder {
        let mut front = Builder::default();
        for t in &self.triangles {
            let p = t.map(|i| self.positions[i]);
            let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            if normal != Vec3::ZERO && normal.dot(way) >= least {
                front.add(&p, &[[0, 1, 2]]);
            }
        }
        front
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn positions(&self) -> &[Vec3] {
        &self.positions
    }

    pub fn triangles(&self) -> &[[usize; 3]] {
        &self.triangles
    }

    pub fn mesh(&self) -> Mesh {
        flat_mesh(&self.positions, &self.triangles)
    }

    /// The same triangles smooth shaded: each corner's normal averages, by area, the faces
    /// meeting at its position that turn less than [`SMOOTH_CREASE_DEG`] from its own, so a
    /// faceted body shades round while a cap or a box edge stays crisp. The model-space
    /// position rides in the UVs (UV_0 = x, y; UV_1 = z, 0) for patterns painted in the shader.
    pub fn smooth_mesh(&self) -> Mesh {
        let (p, n) = smooth_corners(&self.positions, &self.triangles, SMOOTH_CREASE_DEG);
        let uv: Vec<[f32; 2]> = p.iter().map(|q| [q[0], q[1]]).collect();
        let uv_b: Vec<[f32; 2]> = p.iter().map(|q| [q[2], 0.0]).collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv_b)
    }
}

impl Builder {
    /// [`Self::smooth_mesh`] with a vertex-colour gradient for a hull: darker toward the keel
    /// at `low` (m), full colour from `high` up, and a little lighter where a face looks up.
    pub fn graded_mesh(&self, low: f32, high: f32) -> Mesh {
        let mesh = self.smooth_mesh();
        let p = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .unwrap_or_default();
        let n = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3())
            .unwrap_or_default();
        let colours: Vec<[f32; 4]> = p
            .iter()
            .zip(n)
            .map(|(p, n)| {
                let t = ((p[1] - low) / (high - low).max(1e-3)).clamp(0., 1.);
                let shade = (0.6 + 0.4 * t * t * (3. - 2. * t)) * (1. + 0.08 * n[1].max(0.));
                [shade, shade, shade, 1.]
            })
            .collect();
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    }
}

/// Faces meeting at a sharper angle than this keep a hard edge in [`Builder::smooth_mesh`]: wide
/// enough to round the six-sided prisms and the eight-sided tapers, narrow enough to keep their
/// square end caps and boxes crisp.
pub const SMOOTH_CREASE_DEG: f32 = 70.0;

/// Positions and smoothed normals, three corners per triangle (see [`Builder::smooth_mesh`]).
fn smooth_corners(
    positions: &[Vec3],
    triangles: &[[usize; 3]],
    crease_deg: f32,
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    use std::collections::HashMap;
    // Weld by position: builders add each part's corners afresh, so shared seams repeat them.
    let key = |v: Vec3| (v * 1.0e4).round().as_ivec3();
    let faces: Vec<Vec3> = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| positions[i]);
            (b - a).cross(c - a)
        })
        .collect();
    let mut at: HashMap<IVec3, Vec<usize>> = HashMap::new();
    for (f, t) in triangles.iter().enumerate() {
        for &i in t {
            let list = at.entry(key(positions[i])).or_default();
            if !list.contains(&f) {
                list.push(f);
            }
        }
    }
    let cos_crease = crease_deg.to_radians().cos();
    let mut p = Vec::with_capacity(triangles.len() * 3);
    let mut n = Vec::with_capacity(triangles.len() * 3);
    for (f, t) in triangles.iter().enumerate() {
        let own = faces[f].normalize_or_zero();
        for &i in t {
            let v = positions[i];
            let sum: Vec3 = at[&key(v)]
                .iter()
                .map(|&g| faces[g])
                .filter(|g| g.normalize_or_zero().dot(own) >= cos_crease)
                .sum();
            p.push(v.to_array());
            n.push(sum.try_normalize().unwrap_or(own).to_array());
        }
    }
    (p, n)
}

/// A mesh from positions and triangles, with flat normals per face (every triangle its own
/// vertices).
fn flat_mesh(positions: &[Vec3], triangles: &[[usize; 3]]) -> Mesh {
    let mut p = Vec::with_capacity(triangles.len() * 3);
    let mut n = Vec::with_capacity(triangles.len() * 3);
    for t in triangles {
        let [a, b, c] = t.map(|i| positions[i]);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for v in [a, b, c] {
            p.push(v.to_array());
            n.push(normal.to_array());
        }
    }
    let uv = vec![[0.0, 0.0]; p.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

/// Triangles by their corners, with their normals and vertex colours.
pub fn painted_mesh(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

// Sweep elliptical sections along +X. Each section gives x, height,
// vertical radius and half-width.
pub fn profile(b: &mut Builder, sections: &[[f32; 4]], z: f32) {
    let ring = |[x, y, h, w]: [f32; 4]| {
        std::array::from_fn::<_, 10, _>(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 10.).sin_cos();
            Vec3::new(x, y + h * c, z + w * s)
        })
    };
    for pair in sections.windows(2) {
        let (a, b2) = (ring(pair[0]), ring(pair[1]));
        for i in 0..10 {
            let j = (i + 1) % 10;
            b.add(&[a[i], a[j], b2[j], b2[i]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let start = ring(sections[0]);
    let end = ring(sections[sections.len() - 1]);
    for i in 1..9 {
        b.add(
            &[start[0], start[i + 1], start[i], end[0], end[i], end[i + 1]],
            &[[0, 1, 2], [3, 4, 5]],
        );
    }
}

/// A smooth body through `sections` (as [`profile`]'s), closed at both ends: a ring of `cols`
/// points about every `step` along it, its line and its girth curving through the sections without
/// overshooting them.
pub fn loft(b: &mut Builder, sections: &[[f32; 4]], step: f32, cols: usize) {
    let ends = [sections[0][0], sections[sections.len() - 1][0]];
    loft_between(b, sections, ends, step, cols);
}

/// The piece of a [`loft`] from one `x` to another, closed at both.
pub fn loft_between(
    b: &mut Builder,
    sections: &[[f32; 4]],
    [from, to]: [f32; 2],
    step: f32,
    cols: usize,
) {
    let long = to - from;
    let rows = (long / step).ceil().max(1.0) as usize;
    let ring = |along: f32| section_through(sections, from + long * along);
    b.sheet(rows, cols, |around, along| {
        let [x, y, h, w] = ring(along);
        let (s, c) = (std::f32::consts::TAU * around).sin_cos();
        Vec3::new(x, y + h * c, w * s)
    });
    for (along, turn) in [(0.0, -1.0), (1.0, 1.0)] {
        let [x, y, h, w] = ring(along);
        b.sheet(1, cols, |around, out| {
            let (s, c) = (std::f32::consts::TAU * turn * around).sin_cos();
            Vec3::new(x, y + h * c * (1.0 - out), w * s * (1.0 - out))
        });
    }
}

/// The section at `x` on the smooth curve through `sections`: a cubic between neighbours whose
/// slope at each is the harmonic mean of the slopes either side, and level at a peak (Fritsch and
/// Butland 1984).
pub fn section_through(sections: &[[f32; 4]], x: f32) -> [f32; 4] {
    let last = sections.len() - 1;
    let k = sections[1..last].partition_point(|s| s[0] < x);
    let (a, b) = (sections[k], sections[k + 1]);
    let long = b[0] - a[0];
    let t = ((x - a[0]) / long).clamp(0.0, 1.0);
    let rise = |i: usize, c: usize| {
        (sections[i + 1][c] - sections[i][c]) / (sections[i + 1][0] - sections[i][0])
    };
    let slope = |i: usize, c: usize| {
        if i == 0 || i == last {
            return rise(i.min(last - 1), c);
        }
        let (before, after) = (rise(i - 1, c), rise(i, c));
        if before * after <= 0.0 {
            0.0
        } else {
            2.0 * before * after / (before + after)
        }
    };
    std::array::from_fn(|c| {
        if c == 0 {
            return a[0] + long * t;
        }
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * a[c]
            + (t3 - 2.0 * t2 + t) * long * slope(k, c)
            + (3.0 * t2 - 2.0 * t3) * b[c]
            + (t3 - t2) * long * slope(k + 1, c)
    })
}

/// A faceted ellipsoid.
pub fn oval(b: &mut Builder, centre: Vec3, radii: Vec3) {
    let rings = std::array::from_fn::<_, 7, _>(|i| {
        let (s, c) = ((i as f32 - 3.) * 0.5).sin_cos();
        [centre.x + s * radii.x, centre.y, c * radii.y, c * radii.z]
    });
    profile(b, &rings, centre.z);
}

/// A closed taper with a radius at each endpoint.
pub fn taper(b: &mut Builder, a: Vec3, end: Vec3, r: f32, tip: f32) {
    let axis = (end - a).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let radial = |i: usize| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 8.).sin_cos();
        u * c + v * s
    };
    for i in 0..8 {
        let (d, e) = (radial(i), radial((i + 1) % 8));
        b.add(
            &[a + r * d, a + r * e, end + tip * e, end + tip * d, a, end],
            &[[0, 1, 2], [0, 2, 3], [4, 1, 0], [5, 3, 2]],
        );
    }
}

/// A round-ended tube through `points`, each with its radius, in one skin: `wide` as broad
/// sideways as it is deep.
pub fn tube(b: &mut Builder, points: &[(Vec3, f32)], wide: f32) {
    const SIDES: usize = 10;
    let last = points.len() - 1;
    let way = |i: usize| (points[(i + 1).min(last)].0 - points[i.saturating_sub(1)].0).normalize();
    let ring = |at: Vec3, way: Vec3, r: f32| -> [Vec3; SIDES] {
        let side = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = side.cross(way);
        std::array::from_fn(|i| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / SIDES as f32).sin_cos();
            at + r * (c * up + wide * s * side)
        })
    };
    // Each end is rounded off by two rings more.
    const ROUND: [(f32, f32); 2] = [(0.92, 0.38), (0.55, 0.84)];
    let end = |i: usize, sign: f32, (up, on): (f32, f32)| {
        let (at, r) = points[i];
        ring(at + sign * on * r * way(i), way(i), up * r)
    };
    let mut rings = vec![end(0, -1., ROUND[1]), end(0, -1., ROUND[0])];
    rings.extend((0..=last).map(|i| ring(points[i].0, way(i), points[i].1)));
    rings.extend(ROUND.map(|round| end(last, 1., round)));
    for pair in rings.windows(2) {
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            let quad = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            b.add(&quad, &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let (start, stop) = (rings[0], rings[rings.len() - 1]);
    for i in 1..SIDES - 1 {
        b.add(&[start[0], start[i + 1], start[i]], &[[0, 1, 2]]);
        b.add(&[stop[0], stop[i], stop[i + 1]], &[[0, 1, 2]]);
    }
}

/// Small animals in one draw: the layers smooth shaded, their colours in the vertices with soft
/// gradients baked in (darker toward the feet and along the back, a paler belly on any layer
/// that isn't near-black), over a model `height` tall standing on y = 0.
pub fn shaded_mesh(layers: &[(Builder, [u8; 3])]) -> Mesh {
    let height = layers
        .iter()
        .flat_map(|(b, _)| b.positions.iter().map(|p| p.y))
        .fold(0.0f32, f32::max);
    shaded_mesh_in(layers, height)
}

/// [`shaded_mesh`] for a piece of a model `height` tall (a tail drawn on its own), so its
/// gradients match the rest of the animal's.
pub fn shaded_mesh_in(layers: &[(Builder, [u8; 3])], height: f32) -> Mesh {
    let height = height.max(1e-3);
    let smooth = |e0: f32, e1: f32, x: f32| {
        let t = ((x - e0) / (e1 - e0)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let mut meshes = layers
        .iter()
        .filter(|(b, _)| !b.is_empty())
        .map(|(b, [r, g, bl])| {
            let base = Color::srgb_u8(*r, *g, *bl).to_linear();
            let pale = base.mix(&Color::srgb_u8(236, 226, 200).to_linear(), 0.4);
            let belly = if base.luminance() < 0.06 { 0. } else { 0.5 };
            let (p, n) = smooth_corners(&b.positions, &b.triangles, SMOOTH_CREASE_DEG);
            let colours: Vec<[f32; 4]> = p
                .iter()
                .zip(&n)
                .map(|(p, n)| {
                    let (y, up) = (p[1], n[1]);
                    let under = smooth(0.15, -0.65, up) * smooth(0.03 * height, 0.2 * height, y);
                    let back = smooth(0.35, 0.95, up) * smooth(0.45 * height, 0.8 * height, y);
                    let shade = (1. - 0.14 * back) * (0.72 + 0.28 * smooth(0., 0.3 * height, y));
                    let c = base.mix(&pale, under * belly) * shade;
                    [c.red, c.green, c.blue, 1.]
                })
                .collect();
            let uv = vec![[0.0f32, 0.0]; p.len()];
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        });
    let mut mesh = meshes.next().expect("an animal has at least one layer");
    for m in meshes {
        mesh.merge(&m).expect("layers share attributes");
    }
    mesh
}

/// An sRGB colour as a vertex colour: linear light, opaque.
pub fn vertex_colour([r, g, b]: [u8; 3]) -> [f32; 4] {
    Color::srgb_u8(r, g, b).to_linear().to_f32_array()
}

/// Bake small multi-colour details into one draw using vertex colours.
pub fn coloured_mesh<const N: usize>(parts: [(Builder, [u8; 3]); N]) -> Mesh {
    let mut layers = parts.into_iter().map(|(b, colour)| {
        let mut m = b.mesh();
        let value = vertex_colour(colour);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![value; m.count_vertices()]);
        m
    });
    let mut mesh = layers.next().unwrap();
    for layer in layers {
        mesh.merge(&layer).unwrap();
    }
    mesh
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_loft_runs_smoothly_through_its_sections_and_faces_out() {
        let sections = [
            [-1.0, 0.0, 0.1, 0.1],
            [0.0, 0.2, 0.4, 0.5],
            [0.5, 0.2, 0.4, 0.5],
            [1.0, 0.1, 0.2, 0.3],
        ];
        for s in sections {
            let through = super::section_through(&sections, s[0]);
            for (a, b) in s.into_iter().zip(through) {
                assert!((a - b).abs() < 1e-6, "{s:?} {through:?}");
            }
        }
        for k in 0..=40 {
            let [_, y, h, w] = super::section_through(&sections, -1.0 + 0.05 * k as f32);
            assert!((0.0..=0.2001).contains(&y) && h <= 0.4001 && w <= 0.5001);
        }
        let mut b = super::Builder::default();
        super::loft(&mut b, &sections, 0.05, 16);
        let middle = Vec3::new(0.25, 0.2, 0.0);
        for t in b.faces() {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let at = (t[0] + t[1] + t[2]) / 3.0;
            let axis = Vec3::new(at.x.clamp(-0.9, 0.9), 0.15, 0.0);
            assert!(n.length() < 1e-9 || n.dot(at - axis) > -1e-6, "{t:?}");
        }
        let long = b.positions().iter().map(|p| p.x);
        assert_eq!(long.fold(f32::MIN, f32::max), 1.0);
        assert!(b.positions().iter().any(|p| p.distance(middle) > 0.39));
    }

    use super::*;

    fn corners(mesh: &Mesh) -> (Vec<Vec3>, Vec<Vec3>, Vec<[f32; 2]>) {
        let get = |a| match mesh.attribute(a) {
            Some(bevy_mesh::VertexAttributeValues::Float32x3(v)) => {
                v.iter().map(|&p| Vec3::from(p)).collect()
            }
            _ => panic!("missing attribute"),
        };
        let uv_b = match mesh.attribute(Mesh::ATTRIBUTE_UV_1) {
            Some(bevy_mesh::VertexAttributeValues::Float32x2(v)) => v.clone(),
            _ => panic!("missing UV_1"),
        };
        (
            get(Mesh::ATTRIBUTE_POSITION),
            get(Mesh::ATTRIBUTE_NORMAL),
            uv_b,
        )
    }

    #[test]
    fn smooth_mesh_rounds_bodies_and_keeps_box_edges() {
        let mut b = Builder::default();
        let centre = Vec3::new(1., 2., 0.);
        oval(&mut b, centre, Vec3::new(1., 0.5, 0.4));
        let (p, n, uv_b) = corners(&b.smooth_mesh());
        for ((p, n), uv) in p.iter().zip(&n).zip(&uv_b) {
            assert!(n.dot(*p - centre) > 0.);
            assert_eq!(uv[0], p.z);
        }
        // Corners at one place on the curved side share one normal.
        for (i, a) in p.iter().enumerate() {
            for (j, b) in p.iter().enumerate() {
                if a.distance(*b) < 1e-5 && a.x.abs() < 0.9 {
                    assert!(n[i].dot(n[j]) > 0.999, "{a} {i} {j}");
                }
            }
        }
        let mut cube = Builder::default();
        cube.cuboid(Vec3::ZERO, Vec3::ONE, Quat::IDENTITY);
        let (_, n, _) = corners(&cube.smooth_mesh());
        assert!(n.iter().all(|n| n.abs().max_element() > 0.999));
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        fn unit_quat() -> impl Strategy<Value = Quat> {
            (
                (-1.0f32..1.0, -1.0f32..1.0, -1.0f32..1.0)
                    .prop_filter("non-zero axis", |&(x, y, z)| x * x + y * y + z * z > 1e-4),
                -std::f32::consts::PI..std::f32::consts::PI,
            )
                .prop_map(|((x, y, z), angle)| {
                    Quat::from_axis_angle(Vec3::new(x, y, z).normalize(), angle)
                })
        }

        fn attr_f3(mesh: &Mesh, attr: bevy_mesh::MeshVertexAttribute) -> Vec<Vec3> {
            match mesh.attribute(attr) {
                Some(bevy_mesh::VertexAttributeValues::Float32x3(v)) => {
                    v.iter().map(|&p| Vec3::from(p)).collect()
                }
                _ => panic!("missing float3 attribute"),
            }
        }

        proptest! {
            #[test]
            fn cuboid_mesh_is_finite_unit_normal_and_within_rotated_bounds(
                cx in -50.0f32..50.0,
                cy in -50.0f32..50.0,
                cz in -50.0f32..50.0,
                sx in 0.05f32..20.0,
                sy in 0.05f32..20.0,
                sz in 0.05f32..20.0,
                rot in unit_quat(),
            ) {
                let centre = Vec3::new(cx, cy, cz);
                let size = Vec3::new(sx, sy, sz);
                let half = size * 0.5;
                let mut b = Builder::default();
                b.cuboid(centre, size, rot);
                for mesh in [b.mesh(), b.smooth_mesh()] {
                    let pos = attr_f3(&mesh, Mesh::ATTRIBUTE_POSITION);
                    let norm = attr_f3(&mesh, Mesh::ATTRIBUTE_NORMAL);
                    prop_assert_eq!(pos.len(), 36);
                    prop_assert_eq!(norm.len(), 36);
                    for (p, n) in pos.iter().zip(&norm) {
                        prop_assert!(p.is_finite() && n.is_finite());
                        prop_assert!((n.length() - 1.0).abs() < 1e-4, "normal len {}", n.length());
                        let local = rot.inverse() * (*p - centre);
                        let tol = 1e-4 * (1.0 + size.max_element() + centre.abs().max_element());
                        prop_assert!(local.x.abs() <= half.x + tol);
                        prop_assert!(local.y.abs() <= half.y + tol);
                        prop_assert!(local.z.abs() <= half.z + tol);
                        let ln = rot.inverse() * *n;
                        prop_assert!(ln.abs().max_element() > 0.999, "creased edge lost: {ln}");
                    }
                }
            }

            #[test]
            fn prism_taper_oval_and_graded_meshes_keep_valid_geometry(
                a in (-10.0f32..10.0, -10.0f32..10.0, -10.0f32..10.0),
                delta in (-5.0f32..5.0, -5.0f32..5.0, -5.0f32..5.0)
                    .prop_filter("distinct endpoints", |&(x, y, z)| x * x + y * y + z * z >= 0.05 * 0.05),
                r in 0.05f32..3.0,
                tip in 0.01f32..3.0,
                rx in 0.05f32..3.0,
                ry in 0.05f32..3.0,
                rz in 0.05f32..3.0,
                low in -10.0f32..5.0,
                span in 0.1f32..15.0,
            ) {
                let a = Vec3::new(a.0, a.1, a.2);
                let b_end = a + Vec3::new(delta.0, delta.1, delta.2);
                let mut b = Builder::default();
                b.prism(a, b_end, r);
                taper(&mut b, a, b_end, r, tip);
                oval(&mut b, a, Vec3::new(rx, ry, rz));
                prop_assert!(!b.is_empty());

                let smooth = b.smooth_mesh();
                let sp = attr_f3(&smooth, Mesh::ATTRIBUTE_POSITION);
                let sn = attr_f3(&smooth, Mesh::ATTRIBUTE_NORMAL);
                prop_assert_eq!(sp.len(), sn.len());
                let uv0 = match smooth.attribute(Mesh::ATTRIBUTE_UV_0) {
                    Some(bevy_mesh::VertexAttributeValues::Float32x2(v)) => v.clone(),
                    _ => panic!("missing UV_0"),
                };
                let uv1 = match smooth.attribute(Mesh::ATTRIBUTE_UV_1) {
                    Some(bevy_mesh::VertexAttributeValues::Float32x2(v)) => v.clone(),
                    _ => panic!("missing UV_1"),
                };
                for (((p, n), u0), u1) in sp.iter().zip(&sn).zip(&uv0).zip(&uv1) {
                    prop_assert!(p.is_finite() && n.is_finite());
                    prop_assert!(n.length() < 1e-5 || (n.length() - 1.0).abs() < 1e-4);
                    prop_assert_eq!(*u0, [p.x, p.y]);
                    prop_assert_eq!(*u1, [p.z, 0.0]);
                }

                for mesh in [b.graded_mesh(low, low + span), shaded_mesh(&[(b.clone(), [160, 140, 120])])] {
                    let cols = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                        Some(bevy_mesh::VertexAttributeValues::Float32x4(v)) => v.clone(),
                        _ => panic!("missing colour"),
                    };
                    prop_assert_eq!(cols.len(), sp.len());
                    for c in cols {
                        prop_assert!(c.iter().all(|x| x.is_finite() && *x >= 0.0));
                        prop_assert_eq!(c[3], 1.0);
                    }
                }
            }

            #[test]
            fn append_shifted_translates_every_position(
                pts in prop::collection::vec((-100.0f32..100.0, -100.0f32..100.0, -100.0f32..100.0), 1..12),
                off in (-100.0f32..100.0, -100.0f32..100.0, -100.0f32..100.0),
            ) {
                let points: Vec<Vec3> = pts.into_iter().map(|(x, y, z)| Vec3::new(x, y, z)).collect();
                let offset = Vec3::new(off.0, off.1, off.2);
                let mut src = Builder::default();
                src.add(&points, &[]);
                let mut dst = Builder::default();
                dst.append_shifted(&src, offset);
                prop_assert_eq!(dst.positions().len(), points.len());
                for (got, want) in dst.positions().iter().zip(&points) {
                    prop_assert_eq!(*got, *want + offset);
                }
            }
        }
    }
}
