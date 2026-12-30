//! The extension of 2016 by Herzog & de Meuron: a leaning, folded tower of pierced brickwork over
//! the old oil tanks, 64.5 m high.
use super::*;
use crate::parts::prism_colliders_in_rows;

const LATTICE: Colour = [152, 108, 84];
const COURSE: Colour = [128, 88, 68];
const TOP: f32 = 64.5;

/// The outline at the street, and the corner of the roof that each of its corners leans to.
const FOOT: [[f32; 2]; 8] = [
    [-75.2, 0.],
    [-75.2, 2.9],
    [-82.3, 43.3],
    [-78.4, 43.3],
    [-43.3, 61.8],
    [-43.3, 56.4],
    [-22.9, 15.6],
    [-31.2, 15.7],
];
const ROOFLINE: [[f32; 2]; 4] = [[-75., 16.], [-75., 42.9], [-44.2, 42.7], [-44.3, 16.]];

/// The `k`-th corner of the outline at height `y`.
fn corner(k: usize, y: f32) -> Vec3 {
    let k = k % FOOT.len();
    let flat = Vec2::from(FOOT[k]).lerp(ROOFLINE[k / 2].into(), (y - STREET) / (TOP - STREET));
    point(flat, y)
}

pub(super) fn draw(s: &mut Site) {
    let mid = v(-58., 0., 30.);
    let bands = s.steps(26, 13, 0);
    for k in 0..FOOT.len() {
        let ring = |lo: f32, hi: f32| {
            [
                corner(k, lo),
                corner(k + 1, lo),
                corner(k + 1, hi),
                corner(k, hi),
            ]
        };
        let whole = ring(0.2, TOP);
        // Which way the side faces: two of its corners may lean to one point.
        let flat = (whole[1] - whole[0]).with_y(0.);
        let out = Vec3::new(flat.z, 0., -flat.x);
        let out = if out.dot(whole[0] - mid) < 0. {
            -out
        } else {
            out
        };
        for tri in [[0, 1, 2], [0, 2, 3]] {
            let tri = tri.map(|i: usize| whole[i]);
            if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length() > 0.1 {
                face(s.m.part(LATTICE), &tri, out);
            }
        }
        if flat.length() < 6. && k != 6 {
            continue;
        }
        // Long low windows cut through the brick, and its courses between them.
        let lean = out.normalize() * 0.07;
        let step = (TOP - 4.) / bands.max(1) as f32;
        for j in 0..bands {
            let lo = 3. + step * j as f32;
            let row = ring(lo, lo + 0.22 * step);
            face(s.m.part(COURSE), &row.map(|p| p + lean), out);
            if j % 4 == 2 {
                let [a, b, c, d] = ring(lo + 0.35 * step, lo + 0.95 * step);
                let from = 0.12 + 0.07 * ((j + 3 * k) % 5) as f32;
                let to = from + 0.42;
                let pane = [
                    a.lerp(b, from),
                    a.lerp(b, to),
                    d.lerp(c, to),
                    d.lerp(c, from),
                ];
                face(s.m.part(SLIT), &pane.map(|p| p + lean), out);
            }
        }
    }
    let lid: Vec<Vec3> = ROOFLINE.map(|p| point(p.into(), TOP)).to_vec();
    face(s.m.part(COURSE), &lid, Vec3::Y);
    let floors = 9;
    for j in 0..floors {
        let at = |j: usize| STREET + (TOP - STREET) * j as f32 / floors as f32;
        let ring: Vec<Vec2> = (0..FOOT.len())
            .map(|k| corner(k, (at(j) + at(j + 1)) / 2.).xz())
            .collect();
        prism_colliders_in_rows(&mut s.m, &ring, at(j), at(j + 1), 6);
    }
}
