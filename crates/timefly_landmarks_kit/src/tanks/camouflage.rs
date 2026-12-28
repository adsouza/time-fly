//! Camouflage painted over a mesh: patches or bands whose edges run smoothly across its faces.
use crate::castles::Colour;
use crate::prelude::*;
use bevy_mesh::VertexAttributeValues;
use timefly_core::transport::tanks::Pattern;

/// The longest side (m) of a face once it is cut up for the patches' edges.
const CELL_M: f32 = 0.6;

#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    normal: Vec3,
}

impl Corner {
    fn toward(self, other: Corner, t: f32) -> Corner {
        Corner {
            at: self.at.lerp(other.at, t),
            normal: self.normal.lerp(other.normal, t),
        }
    }
}

/// `mesh` (a model's [`painted`](crate::models::Model::painted)) with its faces of the first of
/// `paints` camouflaged in the others.
pub fn camouflaged(mesh: Mesh, paints: &[Colour], pattern: Pattern) -> Mesh {
    if pattern == Pattern::Plain || paints.len() < 2 {
        return mesh;
    }
    let linear = |[r, g, b]: Colour| Color::srgb_u8(r, g, b).to_linear().to_f32_array();
    let skin = linear(paints[0]);
    let read = |a| match mesh.attribute(a) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => panic!("a painted mesh has positions and normals"),
    };
    let (at, normal) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
    let Some(VertexAttributeValues::Float32x4(colour)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("a painted mesh has colours")
    };
    let mut out = Out::default();
    for i in (0..at.len()).step_by(3) {
        let face = [i, i + 1, i + 2].map(|i| Corner {
            at: at[i].into(),
            normal: normal[i].into(),
        });
        if colour[i] == skin {
            cut(face, &mut |cell| {
                paint(&cell, paints, pattern, &mut out, linear)
            });
        } else {
            out.add(&face, colour[i]);
        }
    }
    let n = out.at.len();
    let mut mesh = mesh;
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, out.at);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, out.normal);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, out.colour);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0f32; 2]; n]);
    mesh
}

#[derive(Default)]
struct Out {
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
}

impl Out {
    fn add(&mut self, ring: &[Corner], colour: [f32; 4]) {
        for i in 1..ring.len().saturating_sub(1) {
            for c in [ring[0], ring[i], ring[i + 1]] {
                self.at.push(c.at.into());
                self.normal.push(c.normal.normalize_or(Vec3::Y).into());
                self.colour.push(colour);
            }
        }
    }
}

/// Halves a face across its longest side until it is a cell.
fn cut(face: [Corner; 3], done: &mut impl FnMut([Corner; 3])) {
    let side = |i: usize| face[i].at.distance(face[(i + 1) % 3].at);
    let i = (0..3)
        .max_by(|a, b| side(*a).total_cmp(&side(*b)))
        .unwrap_or(0);
    if side(i) <= CELL_M {
        return done(face);
    }
    let (a, b, c) = (face[i], face[(i + 1) % 3], face[(i + 2) % 3]);
    let middle = a.toward(b, 0.5);
    cut([a, middle, c], done);
    cut([middle, b, c], done);
}

/// Splits a cell along the edges of each paint's patches.
fn paint(
    cell: &[Corner],
    paints: &[Colour],
    pattern: Pattern,
    out: &mut Out,
    linear: impl Fn(Colour) -> [f32; 4],
) {
    let mut left = cell.to_vec();
    for (k, &colour) in paints.iter().enumerate().skip(1) {
        let depth: Vec<f32> = left.iter().map(|c| field(c.at, k, pattern)).collect();
        let part = |sign: f32| {
            let mut ring = Vec::new();
            for i in 0..left.len() {
                let j = (i + 1) % left.len();
                let (a, b) = (depth[i] * sign, depth[j] * sign);
                if a >= 0. {
                    ring.push(left[i]);
                }
                if (a >= 0.) != (b >= 0.) {
                    ring.push(left[i].toward(left[j], a / (a - b)));
                }
            }
            ring
        };
        out.add(&part(1.), linear(colour));
        left = part(-1.);
        if left.len() < 3 {
            return;
        }
    }
    out.add(&left, linear(paints[0]));
}

/// Above zero where paint `k` of the pattern lies.
fn field(p: Vec3, k: usize, pattern: Pattern) -> f32 {
    let waves = |p: Vec3, seed: f32| {
        let one = |q: Vec3, s: f32| {
            (1.9 * q.x + 1.3 * q.z + s).sin() * (1.7 * q.z - 0.8 * q.x + 1.1 * q.y + 2. * s).cos()
        };
        one(p, seed) + 0.45 * one(Vec3::new(2.3 * p.z, 1.9 * p.y, 2.1 * p.x), 1.7 * seed)
    };
    match pattern {
        Pattern::Plain => -1.,
        Pattern::Patches => waves(p, 2.6 * k as f32) - 0.28,
        Pattern::Bands => {
            let across = 1.9 * p.x + 1.5 * p.y + 0.8 * p.z.abs();
            (across + 0.7 * waves(p, 1.)).sin() - 0.42
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tanks::{body, parked};
    use timefly_core::transport::tanks::Tank;

    const PAINTS: [Colour; 3] = [[80, 92, 60], [92, 68, 50], [36, 38, 36]];

    fn areas(mesh: &Mesh) -> Vec<([u32; 4], f32)> {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!()
        };
        let Some(VertexAttributeValues::Float32x4(colour)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!()
        };
        let mut out: Vec<([u32; 4], f32)> = Vec::new();
        for (p, c) in at.chunks(3).zip(colour.chunks(3)) {
            let [a, b, d] = [p[0], p[1], p[2]].map(Vec3::from);
            let area = (b - a).cross(d - a).length() / 2.;
            let key = c[0].map(f32::to_bits);
            match out.iter_mut().find(|(k, _)| *k == key) {
                Some((_, sum)) => *sum += area,
                None => out.push((key, area)),
            }
        }
        out
    }

    #[test]
    fn camouflage_covers_the_same_faces_in_all_its_paints() {
        for pattern in [Pattern::Patches, Pattern::Bands] {
            let plain = parked(Tank::Leopard2, PAINTS[0]).painted();
            let total = |m: &Mesh| areas(m).iter().map(|(_, a)| a).sum::<f32>();
            let paints = if pattern == Pattern::Bands {
                &PAINTS[..2]
            } else {
                &PAINTS[..]
            };
            let done = camouflaged(plain.clone(), paints, pattern);
            assert!((total(&done) / total(&plain) - 1.).abs() < 1e-3);
            assert!(done.count_vertices() < 60_000, "{}", done.count_vertices());
            let before = areas(&plain)[0].1;
            let after = areas(&done);
            for paint in paints {
                let c = Color::srgb_u8(paint[0], paint[1], paint[2])
                    .to_linear()
                    .to_f32_array();
                let (_, area) = after
                    .iter()
                    .find(|(k, _)| *k == c.map(f32::to_bits))
                    .unwrap();
                assert!(
                    (0.1..0.8).contains(&(area / before)),
                    "{paint:?} {}",
                    area / before
                );
            }
        }
    }

    #[test]
    fn a_plain_tank_keeps_its_mesh() {
        let mesh = body(Tank::T54, PAINTS[0]).painted();
        let count = mesh.count_vertices();
        assert_eq!(
            camouflaged(mesh, &PAINTS[..1], Pattern::Plain).count_vertices(),
            count
        );
    }
}
