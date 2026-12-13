//! Short, site-specific reaches connecting the end pools to the landscape.
//! Sections run outwards from a pool lip, in local metres along, across,
//! half-width and elevation. Only the inlet runs against the flow.
use super::{models::Model, parts::face};
use bevy::prelude::*;
use std::ops::Range;

type Section = [f32; 4];

pub(super) struct Reach {
    // None opens the whole lip onto a lake.
    cell: Option<usize>,
    sections: &'static [Section],
}

impl Reach {
    pub(super) const fn new(cell: Option<usize>, sections: &'static [Section]) -> Self {
        Self { cell, sections }
    }

    pub(super) fn mouth(&self, cells: usize, width: usize) -> Range<usize> {
        if let Some(j) = self.cell {
            let margin = width / 4;
            j * width + margin..(j + 1) * width - margin
        } else {
            0..cells * width
        }
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.sections.len()
    }

    /// Use the exact open segment of the pool mesh for the first cross
    /// section. The collision strip starts at the nominal lip, independent
    /// of how finely the visible edge has been sampled.
    pub(super) fn connect(
        &self,
        m: &mut Model,
        lip: &[Vec3],
        mut previous: Section,
        water: &[[u8; 3]; 7],
        bank: [u8; 3],
        lip_foot: impl Fn(Vec3) -> Vec3,
    ) {
        let n = lip.len() - 1;
        let mut row = lip.to_vec();
        let side = (self.sections[0][0] - previous[0]).signum();
        for (k, &[x, z, half, h]) in self.sections.iter().enumerate() {
            let [px, pz, phalf, py] = previous;
            let slope = (h - py).abs() / (x - px).abs();
            let end = k + 1 == self.sections.len();
            let mut next = Vec::with_capacity(n + 1);
            for j in 0..=n {
                let t = 2. * j as f32 / n as f32 - 1.;
                let arc = if end { half.min(7.) } else { 0.6 };
                let bow = side * arc * (1. - t * t);
                let wave = 0.31 * (4. * t + k as f32 * 2.4).sin();
                next.push(Vec3::new(x + bow + wave, h, z + half * t));
            }
            for j in 0..n {
                let r = ((2 * j + 1) as f32 / n as f32 - 1.).abs();
                let tint = if slope > 0.38 && (j + 3 * k) % 5 != 1 {
                    [208, 239, 228]
                } else {
                    water[(1. + r * r * 5. + 0.7 * (x * 0.7 + r).cos()) as usize]
                };
                face(
                    m.part(tint),
                    &[row[j], row[j + 1], next[j + 1], next[j]],
                    Vec3::Y,
                );
            }
            for (j, out) in [(0, Vec3::NEG_Z), (n, Vec3::Z)] {
                let a = row[j];
                let b = next[j];
                let cap = side * Vec3::X;
                shore(m, bank, a, b, out);
                if k == 0 {
                    // Join the stream bank to the slope beside the opening.
                    let corner = lip_foot(a);
                    face(m.part(bank), &[a, crest(a, out), corner], cap - out);
                    face(
                        m.part(bank),
                        &[crest(a, out), foot(a, out), corner],
                        cap - out,
                    );
                }
                if end {
                    let (l, r) = (crest(b, out), crest(b, cap));
                    face(m.part(bank), &[b, l, r], Vec3::Y);
                    face(m.part(bank), &[l, r, foot(b, cap), foot(b, out)], out + cap);
                }
            }
            if end {
                for pair in next.windows(2) {
                    shore(m, bank, pair[0], pair[1], side * Vec3::X);
                }
            }
            let height = h.midpoint(py);
            m.collide(
                Vec3::new(px.midpoint(x), height * 0.5, pz.midpoint(z)),
                Vec3::new((px - x).abs(), height, phalf + half),
            );
            row = next;
            previous = [x, z, half, h];
        }
    }
}

fn crest(p: Vec3, out: Vec3) -> Vec3 {
    p + out * 1.2 + Vec3::Y * (0.37 + 0.26 * (p.x + p.z).cos())
}

fn foot(p: Vec3, out: Vec3) -> Vec3 {
    p.with_y(-1.) + out * (4. + p.y * 0.26)
}

fn shore(m: &mut Model, bank: [u8; 3], a: Vec3, b: Vec3, out: Vec3) {
    let (l, r) = (crest(a, out), crest(b, out));
    face(m.part(bank), &[a, b, r, l], Vec3::Y);
    face(m.part(bank), &[l, r, foot(b, out), foot(a, out)], out);
}

#[cfg(test)]
impl Reach {
    // A wet triangle in the first reach must share an entire edge with a
    // wet triangle in the terminal pool, down at the waterline. Checking
    // only the bounds would also accept a capped or detached channel.
    pub(super) fn assert_connected(
        &self,
        parts: &[([u8; 3], Mesh)],
        water: &[[u8; 3]; 7],
        level: f32,
        upstream: bool,
    ) {
        use bevy::mesh::VertexAttributeValues;
        let sign = if upstream { -1. } else { 1. };
        let mut height = level;
        for &[_, _, half, h] in self.sections {
            assert!(half > 0. && (height - h) * sign >= 0.);
            height = h;
        }
        let mut pool = std::collections::HashSet::new();
        let mut stream = Vec::new();
        for (tint, mesh) in parts {
            if !water.contains(tint) {
                continue;
            }
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing vertices");
            };
            for t in vertices.as_chunks::<3>().0 {
                for i in 0..3 {
                    let a = t[i];
                    let b = t[(i + 1) % 3];
                    let c = t[(i + 2) % 3];
                    if !(a[1] == level && (b[1] == level || b[1] == level + 0.12)
                        || (a[1] == level + 0.12 && b[1] == level))
                    {
                        continue;
                    }
                    let mut edge = [a.map(f32::to_bits), b.map(f32::to_bits)];
                    edge.sort_unstable();
                    if c[1] == self.sections[0][3] {
                        stream.push(edge);
                    } else if c[1] == level || c[1] == level + 0.12 {
                        pool.insert(edge);
                    }
                }
            }
        }
        assert!(
            stream.iter().any(|edge| pool.contains(edge)),
            "disconnected reach at {level}"
        );
    }
}
