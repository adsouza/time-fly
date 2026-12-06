//! Flat-shaded procedural primitives shared by ships, wildlife and plant details.
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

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
    pub(crate) fn add(&mut self, points: &[Vec3], triangles: &[[usize; 3]]) {
        let base = self.positions.len();
        self.positions.extend_from_slice(points);
        self.triangles
            .extend(triangles.iter().map(|t| t.map(|i| base + i)));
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
    pub(crate) fn sheet(&mut self, rows: usize, cols: usize, at: impl Fn(f32, f32) -> Vec3) {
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

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn positions(&self) -> &[Vec3] {
        &self.positions
    }

    pub fn mesh(&self) -> Mesh {
        flat_mesh(&self.positions, &self.triangles)
    }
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

// Sweep elliptical sections along +X. Each section gives x, height,
// vertical radius and half-width.
pub(crate) fn profile(b: &mut Builder, sections: &[[f32; 4]], z: f32) {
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

/// A faceted ellipsoid.
pub(crate) fn oval(b: &mut Builder, centre: Vec3, radii: Vec3) {
    let rings = std::array::from_fn::<_, 7, _>(|i| {
        let (s, c) = ((i as f32 - 3.) * 0.5).sin_cos();
        [centre.x + s * radii.x, centre.y, c * radii.y, c * radii.z]
    });
    profile(b, &rings, centre.z);
}

/// A closed taper with a radius at each endpoint.
pub(crate) fn taper(b: &mut Builder, a: Vec3, end: Vec3, r: f32, tip: f32) {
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

/// Bake small multi-colour details into one draw using vertex colours.
pub(crate) fn coloured_mesh<const N: usize>(parts: [(Builder, [u8; 3]); N]) -> Mesh {
    let mut layers = parts.into_iter().map(|(b, [r, g, blue])| {
        let mut m = b.mesh();
        let value = Color::srgb_u8(r, g, blue).to_linear().to_f32_array();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![value; m.count_vertices()]);
        m
    });
    let mut mesh = layers.next().unwrap();
    for layer in layers {
        mesh.merge(&layer).unwrap();
    }
    mesh
}
