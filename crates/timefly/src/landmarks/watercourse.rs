//! Short, site-specific reaches connecting the end pools to the landscape.
//! Sections run outwards from a pool lip, in local metres along, across,
//! half-width and elevation. Only the inlet runs against the flow.
use super::{
    models::Model,
    parts::{face, lathe},
};
use bevy::prelude::*;
use std::ops::Range;

type Section = [f32; 4];

pub(super) fn vent(deep: [u8; 3]) -> [u8; 3] {
    deep.map(|c| c / 2)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    Outlet,
    Karst,
    Forest,
    Spring,
    Lake,
}

impl End {
    fn recessed(self) -> bool {
        matches!(self, Self::Karst | Self::Forest | Self::Spring)
    }
}

pub(super) struct Reach {
    end: End,
    // None opens the whole lip onto a lake.
    cell: Option<usize>,
    sections: &'static [Section],
}

impl Reach {
    pub(super) const fn new(end: End, cell: Option<usize>, sections: &'static [Section]) -> Self {
        Self {
            end,
            cell,
            sections,
        }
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
    pub(super) fn collider_count(&self) -> usize {
        self.sections.len() + usize::from(self.end.recessed())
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
        let sx = self.sections.last().unwrap()[0];
        let side = (self.sections[0][0] - previous[0]).signum();
        for (k, &[x, z, half, h]) in self.sections.iter().enumerate() {
            let [px, pz, phalf, py] = previous;
            let slope = (h - py).abs() / (x - px).abs();
            let end = k + 1 == self.sections.len();
            let spring = self.end == End::Spring && x - sx < 19.;
            let lake = self.end == End::Lake;
            let mut next = Vec::with_capacity(n + 1);
            for j in 0..=n {
                let t = 2. * j as f32 / n as f32 - 1.;
                let arc = if end {
                    half.min(7.)
                } else if lake {
                    3.
                } else {
                    0.6
                };
                let bow = side * arc * (1. - t * t);
                let wave = 0.31 * (4. * t + k as f32 * 2.4).sin();
                let ripple = if lake { 1.45 } else { 0.46 };
                let edge = ripple * (x * 0.63 + t * 3.7).sin() * t * t;
                next.push(Vec3::new(x + bow + wave, h, z + half * t + edge));
            }
            if self.end == End::Karst && slope > 0.38 {
                cascade(m, &row, &next, water);
            } else {
                for j in 0..n {
                    let r = ((2 * j + 1) as f32 / n as f32 - 1.).abs();
                    let tint = if spring {
                        // A deep eye in the basin, surrounded by shallow mineral shelves.
                        let t = (2 * j + 1) as f32 / n as f32 - 1.;
                        let radius =
                            ((x.midpoint(px) - sx - 7.) / 8.).hypot(t + 0.18 * (sx * 0.7).sin());
                        if radius < 0.37_f32.max(1. / n as f32 + 0.12) {
                            vent(water[0])
                        } else {
                            water[((radius - 0.34) * 8.).clamp(0., 6.) as usize]
                        }
                    } else if end && self.end.recessed() {
                        water[0]
                    } else {
                        water[(1. + r * r * 5. + 0.7 * (x * 0.7 + r).cos()) as usize]
                    };
                    face(
                        m.part(tint),
                        &[row[j], row[j + 1], next[j + 1], next[j]],
                        Vec3::Y,
                    );
                }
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
                if self.end != End::Outlet && (self.end != End::Spring || spring) {
                    fringe(m, self.end, bank, b, out);
                }
                if end && !self.end.recessed() {
                    let (l, r) = (crest(b, out), crest(b, cap));
                    face(m.part(bank), &[b, l, r], Vec3::Y);
                    face(m.part(bank), &[l, r, foot(b, cap), foot(b, out)], out + cap);
                }
            }
            if end && self.end.recessed() {
                spring_head(m, self.end, bank, [x, z, half, h], &next);
            } else if end {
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

// Split a steep drop into broken tongues of water. Match the four
// boundaries exactly so the ripples cannot open gaps against the banks.
pub(super) const SPRAY: [[u8; 3]; 2] = [[150, 220, 207], [220, 248, 241]];

fn cascade(m: &mut Model, low: &[Vec3], high: &[Vec3], water: &[[u8; 3]; 7]) {
    let n = low.len() - 1;
    let phase = low[0].x;
    let point = |j: usize, k: usize| {
        if k == 0 {
            return low[j];
        }
        if k == 8 {
            return high[j];
        }
        let t = k as f32 / 8.;
        let mut p = low[j].lerp(high[j], t);
        if j > 0 && j < n {
            let crest = (t * std::f32::consts::PI).sin();
            p.y += crest * (0.32 + 0.19 * (p.z * 2.8 + phase + t * 9.).sin());
            p.x += crest * 0.34 * (j as f32 * 1.6 + phase).cos();
        }
        p
    };
    for j in 0..n {
        let streak = (j as f32 * 2.1 + phase).sin();
        for k in 0..8 {
            let t = k as f32 / 8.;
            let froth = 0.56 * streak + 0.34 * (phase + j as f32 + t * 13.).sin() + (1. - t) * 0.65;
            let colour = if froth > 0.68 {
                SPRAY[1]
            } else if froth > 0.14 {
                SPRAY[0]
            } else if froth > -0.15 {
                water[4]
            } else {
                water[2]
            };
            face(
                m.part(colour),
                &[
                    point(j, k),
                    point(j + 1, k),
                    point(j + 1, k + 1),
                    point(j, k + 1),
                ],
                Vec3::Y,
            );
        }
    }
}

// The submerged back wall meets every point on the last water section.
// Extend the roof downstream past the opening. Its shaded underside and
// the two projecting shoulders leave a genuinely recessed waterline.
fn spring_head(m: &mut Model, end: End, bank: [u8; 3], [x, z, half, h]: Section, lip: &[Vec3]) {
    let (rise, rock, turf) = match end {
        End::Karst => (6.2, [131, 116, 88], [88, 86, 56]),
        End::Forest => (4.5, [103, 110, 80], [44, 83, 39]),
        End::Spring => (3.4, bank.map(|c| c.midpoint(104)), [109, 105, 72]),
        _ => unreachable!(),
    };
    let dark = [22, 31, 27];
    let shade = rock.map(|c| c / 2);
    let section = |p: Vec3| {
        let t = ((p.z - z) / half).clamp(-1., 1.);
        let fracture = 0.21 * (p.z * 3.2).sin() + 0.12 * (p.z * 1.7).cos();
        let vault = rise * (0.87 - 0.52 * t * t) + fracture;
        let point = |dx, dy| Vec3::new(x + dx, h + dy, p.z);
        [
            p,
            p + Vec3::Y * vault,
            point(1.3 + fracture, vault + 0.23),
            point(2. + 2. * fracture, rise + 0.48 + fracture),
            point(-0.7 + fracture, 1.35 * rise + fracture),
            point(-6. + fracture, 1.62 * rise - t + fracture),
            point(-13., rise),
            point(-18., -h - 1.),
        ]
    };
    let surfaces = [
        (dark, Vec3::X),
        (shade, Vec3::NEG_Y),
        (rock, Vec3::X),
        (bank, Vec3::Y),
        (rock, Vec3::Y),
        (turf, Vec3::Y),
        (turf, Vec3::NEG_X),
    ];
    for pair in lip.windows(2) {
        let (a, b) = (section(pair[0]), section(pair[1]));
        for (j, (colour, out)) in surfaces.iter().copied().enumerate() {
            face(m.part(colour), &[a[j], b[j], b[j + 1], a[j + 1]], out);
        }
    }
    for (i, sign) in [(0, -1.), (lip.len() - 1, 1.)] {
        let p = lip[i];
        let out = Vec3::Z * sign;
        let a = section(p);
        // Taper each flanking spur into the ground. The first strip closes
        // the side of the recess against the stream's existing bank.
        let mut b = a;
        b[0] = crest(p, out);
        b[1] = b[0] + Vec3::Y * rise * 0.57;
        for (j, v) in b.iter_mut().enumerate().skip(2) {
            let scale = if sign < 0. { 1.15 } else { 0.84 };
            let spread = [0., 0., 3.2, 5., 7.4, 9.5, 11., 10.][j] * scale;
            *v += spread * out;
            v.x += if j < 5 { 3. * scale } else { 1. };
            if j != 7 {
                v.y = h + (v.y - h) * 0.67;
            }
        }
        for j in 0..7 {
            let tint = match j {
                0 | 1 => shade,
                2 | 3 => rock,
                4 => bank,
                _ => turf,
            };
            let normal = if j < 2 {
                -out
            } else if j == 2 {
                Vec3::X
            } else {
                Vec3::Y
            };
            face(m.part(tint), &[a[j], b[j], b[j + 1], a[j + 1]], normal);
            let toe = |v: Vec3| (v + 5. * out + Vec3::X * 1.5).with_y(-1.);
            face(
                m.part(if j < 4 { rock } else { turf }),
                &[b[j], toe(b[j]), toe(b[j + 1]), b[j + 1]],
                out,
            );
        }
        face(m.part(rock), &[p, b[0], foot(p, out)], Vec3::X);
        if end == End::Spring {
            // Broken mineral shelves at either side of the vent interrupt
            // the joint between the sinter and the rising slope.
            for (j, (dx, dz, r)) in [
                (3., 3.5, 2.4),
                (0., 6.5, 3.2),
                (-4., 9., 3.8),
                (-6., 4., 3.1),
                (6., 7.5, 1.8),
            ]
            .into_iter()
            .enumerate()
            {
                let phase = x + sign * j as f32 * 1.7;
                let c = Vec2::new(x + dx + phase.cos(), p.z + sign * (dz + phase.sin()));
                let top = h + 0.9 * r + 1.2 * phase.sin();
                lathe(
                    m.part(if j % 2 == 0 { rock } else { bank }),
                    c,
                    &[(r * 1.6, h - 4.), (r, top - 0.7), (r * 0.65, top)],
                    7,
                    phase,
                );
            }
        }
    }
    // Flight clearance includes the roof, even when the water beneath it
    // is visible. The box is independent of the sampled lip resolution.
    let height = h + 1.62 * rise + 1.;
    m.collide(
        Vec3::new(x - 5., height * 0.5, z),
        Vec3::new(16., height, 2. * (half + 6.)),
    );
}

// Interrupted limestone, moss and small shrubs break up the edge of the
// water. Use the bank position as a seed so the same ledges survive LOD changes.
fn fringe(m: &mut Model, end: End, bank: [u8; 3], p: Vec3, out: Vec3) {
    let seed = p.x * 1.79 + out.z * 17.;
    let (rock, leaves, size) = match end {
        End::Karst => ([160, 144, 108], [98, 104, 53], 1.6),
        End::Forest => ([62, 88, 48], [32, 102, 51], 2.2),
        End::Lake => ([103, 116, 80], [35, 74, 40], 3.1),
        End::Spring => (bank, [105, 113, 63], 1.2),
        _ => return,
    };
    let r = size * (0.87 + 0.38 * seed.sin());
    let centre = (p + out * (0.5 + r)).xz();
    let top = p.y + r * 0.74;
    lathe(
        m.part(if seed.cos() > 0. { bank } else { rock }),
        centre,
        &[(r * 1.4, -0.6), (r, p.y + 0.13), (r * 0.51, top)],
        6,
        seed,
    );
    if seed.cos() < 0. && matches!(end, End::Karst | End::Spring) || seed.sin() > 0.86 {
        return;
    }
    for j in 0..3 {
        let angle = seed + j as f32 * 2.31;
        let c = centre + Vec2::from_angle(angle) * (0.5 * r);
        let w = r * (0.53 + angle.cos() * 0.26);
        let height = if end == End::Forest { w * 2. } else { w };
        lathe(
            m.part(if j == 0 {
                leaves
            } else {
                leaves.map(|v| v + 12)
            }),
            c,
            &[(w * 0.6, p.y), (w, top + 0.18), (0.38 * w, top + height)],
            5,
            angle,
        );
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
    // Check the generated geometry, including the low-detail mesh seen
    // from high above. A lake must remain open over the approach.
    fn assert_source(&self, parts: &[([u8; 3], Mesh)], water: &[[u8; 3]; 7]) {
        use bevy::mesh::VertexAttributeValues;
        let [x, z, half, h] = *self.sections.last().unwrap();
        let mut overhang = false;
        let mut depth = false;
        let mut width = 0.0_f32;
        for (tint, mesh) in parts {
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing vertices")
            };
            for &[a, y, b] in vertices {
                if (b - z).abs() < 0.7 * half && a > x && a < x + 3. && y > h + 0.5 {
                    overhang = true;
                }
                if water.contains(tint) && y == h {
                    width = width.max((b - z).abs());
                }
                if *tint == vent(water[0]) && y == h {
                    depth = true;
                }
            }
        }
        if self.end == End::Lake {
            assert!(width > 35. && !overhang);
        } else {
            assert!(overhang);
            if self.end == End::Spring {
                assert!(depth);
            }
        }
    }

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
        if upstream {
            self.assert_source(parts, water);
        }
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
