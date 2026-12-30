//! The two towers of flats that stand on the museum: Cesar Pelli's of 1984, and since 2019 Jean
//! Nouvel's at 53 West 53rd Street, which has the museum's rooms in its lowest floors.
use super::*;

/// Pelli's eleven shades of glass, in fewer.
const TINTS: [Colour; 4] = [
    [92, 104, 116],
    [78, 92, 108],
    [104, 112, 118],
    [84, 98, 104],
];
const TOP: f32 = 179.5;
/// Nouvel's glass and the concrete struts on it.
const SHARD: Colour = [62, 74, 86];
const STRUTS: Colour = [132, 134, 134];

pub(super) fn draw(s: &mut Site, age: Age) {
    museum_tower(s);
    if age == Age::Now {
        nouvel(s);
    }
}

fn museum_tower(s: &mut Site) {
    let [x0, x1, z0, z1] = TOWER;
    s.block([44, 46, 50], rect(TOWER), 0., 6.);
    // Bands of a few floors each, and the top drawn in.
    let n = s.steps(12, 6, 3);
    let (lo, hi) = (6., TOP - 11.);
    for k in 0..n {
        let y = [k, k + 1].map(|k| lo + (hi - lo) * k as f32 / n as f32);
        let at = [x0, x1, z0, z1];
        s.with_finish(Finish::Glass, |s| {
            s.block(TINTS[k % 4], rect(at), y[0], y[1])
        });
    }
    let top = [x0 + 2.2, x1 - 2.2, z0 + 2.6, z1 - 2.6];
    s.with_finish(Finish::Glass, |s| s.block(TINTS[1], rect(top), hi, TOP));
    s.roofing(rect(TOWER), hi);
    s.roofing(rect(top), TOP);
    bars(
        s,
        [104, 112, 120],
        &Wall::sides(rect(TOWER), s.lod),
        [lo, hi],
        [3.8, 3.3],
    );
    bars(
        s,
        [104, 112, 120],
        &Wall::sides(rect(top), s.lod),
        [hi, TOP],
        [3.8, 3.3],
    );
}

/// A tower like three splinters that lean together, their walls crossed by struts.
fn nouvel(s: &mut Site) {
    s.block([54, 58, 62], rect([-78.4, -46.5, NORTH + 1., -0.6]), 0., 9.);
    s.block([54, 58, 62], rect([-78.4, -58.8, -0.6, 29.]), 0., 9.);
    // Each from its foot to its head, `[x0, x1, z0, z1]`.
    for (foot, head, top, rows) in [
        (
            [-78.4, -58.8, NORTH + 1., 29.],
            [-69.4, -64.6, -13., -5.],
            320.,
            11,
        ),
        (
            [-66., -46.5, NORTH + 1., -0.6],
            [-64.8, -59.6, -15., -9.],
            268.,
            9,
        ),
        ([-77.4, -59.8, 2., 29.6], [-71., -66., -2., 4.], 232., 8),
    ] {
        splinter(s, foot, head, [9., top], rows);
    }
}

fn splinter(s: &mut Site, foot: [f32; 4], head: [f32; 4], [lo, hi]: [f32; 2], rows: usize) {
    let corner = |k: usize, t: f32| {
        let [x0, x1, z0, z1] = std::array::from_fn(|i| foot[i] + (head[i] - foot[i]) * t);
        let [x, z] = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]][k % 4];
        v(x, lo + (hi - lo) * t, z)
    };
    let outs = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X];
    s.with_finish(Finish::Glass, |s| {
        let b = s.m.part(SHARD);
        for (k, out) in outs.into_iter().enumerate() {
            face(
                b,
                &[
                    corner(k, 0.),
                    corner(k + 1, 0.),
                    corner(k + 1, 1.),
                    corner(k, 1.),
                ],
                out,
            );
        }
        face(b, &[0, 1, 2, 3].map(|k| corner(k, 1.)), Vec3::Y);
    });
    for k in 0..12 {
        let t = |k: usize| k as f32 / 12.;
        let (p, q) = (corner(0, t(k)), corner(2, t(k + 1)));
        let r = corner(2, t(k));
        let (lo, hi) = (p.min(q), r.max(q));
        s.m.collide((lo + hi) / 2., hi - lo);
    }
    if !s.near() {
        return;
    }
    let full = s.full();
    for (k, out) in outs.into_iter().enumerate() {
        let at = |side: usize, t: f32| corner(k + side, t.min(1.)) + out * 0.1;
        let part = s.m.part(STRUTS);
        // A strut from edge to edge and back, and the seams of the floors between.
        for j in 0..rows {
            let t = |j: f32| j / rows as f32;
            let (a, b) = (j % 2, (j + 1) % 2);
            let (p, q) = (at(a, t(j as f32)), at(b, t(j as f32 + 1.)));
            stripe(part, p, q, out, 0.8);
            if full {
                let (p, q) = (at(b, t(j as f32 + 0.3)), at(a, t(j as f32 + 1.)));
                stripe(part, p, q, out, 0.45);
            }
        }
        for side in [0, 1] {
            stripe(part, at(side, 0.), at(side, 1.), out, 0.5);
        }
        let floors = s.steps(((hi - lo) / 7.) as usize, ((hi - lo) / 24.) as usize, 0);
        let seams = s.m.part([84, 94, 104]);
        for j in 1..floors {
            let t = j as f32 / floors as f32;
            stripe(
                seams,
                at(0, t) - out * 0.05,
                at(1, t) - out * 0.05,
                out,
                0.3,
            );
        }
    }
}

/// A flat band `wide` across from `p` to `q`, facing `out`.
fn stripe(b: &mut crate::geometry::Builder, p: Vec3, q: Vec3, out: Vec3, wide: f32) {
    let side = (q - p).cross(out).normalize() * wide / 2.;
    face(b, &[p - side, q - side, q + side, p + side], out);
}
