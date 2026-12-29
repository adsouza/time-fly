//! The two chapels' insides: the vaults and their ribs, the painted piers and arcades, the
//! apostles, the tribune that held the Crown of Thorns, and the light that falls through the glass.

use super::*;
use crate::parts::wire;

/// The vaults' blue, sown with gold stars above and gold lilies below.
pub(super) const HEAVEN: Colour = [34, 54, 128];
const GILT: Colour = [214, 170, 70];
const CRIMSON: Colour = [140, 34, 40];
const AZURE: Colour = [40, 66, 146];
const IVORY: Colour = [226, 214, 188];
const TILE_RED: Colour = [152, 96, 74];
/// How sharply the vaults are pointed.
const POINT: f32 = 0.6;

pub(super) fn furnish(s: &mut Site) {
    vaults(s);
    piers(s);
    dado(s);
    tribune(s);
    paving(s);
    lower(s);
    lamps(s);
}

/// A pointed arch over `-1..1` that rises from 0 to 1.
fn arch(t: f32) -> f32 {
    let t = t.abs().min(1.);
    let r = 1. + POINT;
    ((r * r - (t + POINT).powi(2)).max(0.) / (1. + 2. * POINT)).sqrt()
}

/// The underside of the upper vault, where `u` and `w` run from the middle of a bay to its sides:
/// two tunnels cross, and the higher one shows.
fn ceiling(u: f32, w: f32) -> f32 {
    SPRING + RISE * arch(u).max(arch(w))
}

/// One bay of a vault as a grid: the point over `(u, w)`, both -1 to 1 (`w` from 0 round the apse).
type Bay = Box<dyn Fn(f32, f32) -> Vec3>;

fn nave_bay(i: usize) -> Bay {
    Box::new(move |u, w| Vec3::new(u * HALF, ceiling(u, w), bay(i) + w * 0.5 * BAY))
}

/// One of the apse's seven, from its middle (`u` 0) out to its window (1).
fn apse_bay(k: usize) -> Bay {
    Box::new(move |u, w| {
        let edge = corner(k, HALF).lerp(corner(k + 1, HALF), 0.5 * (w + 1.));
        point(corner(k, 0.).lerp(edge, u), ceiling(u, w))
    })
}

fn vaults(s: &mut Site) {
    let n = s.steps(8, 4, 2);
    for i in 0..BAYS {
        let at = nave_bay(i);
        web(s, &at, -1., [n, n]);
        for (a, b) in [(-1., 1.), (1., 1.)] {
            rib(s, n, 0.1, |t| at(a * t, b * t));
        }
        rib(s, n, 0.17, |t| at(t, 1.));
        rib(s, n, 0.13, |t| at(1., t));
        rib(s, n, 0.13, |t| at(-1., t));
    }
    let first = nave_bay(0);
    rib(s, n, 0.17, |t| first(t, -1.));
    for k in 0..SIDES {
        let at = apse_bay(k);
        web(s, &at, 0., [n / 2, n]);
        rib(s, n, 0.1, |t| at(0.5 * (t + 1.), -1.));
        rib(s, n, 0.13, |t| at(1., t));
    }
}

/// The painted cells of a bay whose `u` runs from `from` to 1, with the rubble over them, and a
/// star on each.
fn web(s: &mut Site, at: &Bay, from: f32, [across, along]: [usize; 2]) {
    let full = s.full();
    for i in 0..across {
        for j in 0..along {
            let [u0, u1] = [i, i + 1].map(|k| from + (1. - from) * k as f32 / across as f32);
            let [w0, w1] = [j, j + 1].map(|k| 2. * k as f32 / along as f32 - 1.);
            let q = [at(u0, w0), at(u1, w0), at(u1, w1), at(u0, w1)];
            // Split along the groin, so that its crease is sharp.
            let falls = (u0 + u1) * (w0 + w1) < 0.;
            let halves = if falls {
                [[0, 1, 3], [1, 2, 3]]
            } else {
                [[0, 1, 2], [0, 2, 3]]
            };
            for t in halves {
                let t = t.map(|k| q[k]);
                if (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-5 {
                    face(s.m.part(HEAVEN), &t, Vec3::NEG_Y);
                }
            }
            let mid = q.iter().sum::<Vec3>() / 4.;
            if full && from < 0. {
                star(s, mid, &q);
            }
            let lo = q.iter().copied().reduce(Vec3::min).expect("corners");
            let hi = q.iter().copied().reduce(Vec3::max).expect("corners");
            let size = Vec3::new(hi.x - lo.x, EAVES - mid.y, hi.z - lo.z);
            let centre = Vec3::new(
                0.5 * (lo.x + hi.x),
                0.5 * (mid.y + EAVES),
                0.5 * (lo.z + hi.z),
            );
            s.m.collide(centre, size);
        }
    }
}

/// A gold star just under a cell of the vault.
fn star(s: &mut Site, mid: Vec3, q: &[Vec3; 4]) {
    let (a, b) = (
        (q[1] - q[0]).normalize_or_zero(),
        (q[3] - q[0]).normalize_or_zero(),
    );
    let mut down = a.cross(b).normalize_or(Vec3::NEG_Y);
    if down.y > 0. {
        down = -down;
    }
    let panel = Panel {
        at: mid + down * 0.06,
        right: down.cross(a),
        up: a,
    };
    let out = panel.right.cross(panel.up);
    let panel = if out.dot(down) < 0. {
        Panel { up: -a, ..panel }
    } else {
        panel
    };
    panel.star(&mut s.m, GILT, 0., Vec2::ZERO, [0.05, 0.16], 5);
}

/// A gilded rib along `at(-1..1)`.
fn rib(s: &mut Site, n: usize, r: f32, at: impl Fn(f32) -> Vec3) {
    let part = s.m.part(GILT);
    let p = |k: usize| at(k as f32 / n as f32 - 1.) - Vec3::Y * 0.5 * r;
    for k in 0..2 * n {
        wire(part, p(k), p(k + 1), r);
    }
}

/// Where the shafts between the windows stand, against the wall, and the way out of it.
fn shafts() -> Vec<(Vec2, Vec2)> {
    let sides = (1..=BAYS).flat_map(|i| {
        let z = WEST[0] - BAY * i as f32;
        [-1.0f32, 1.].map(|s| (Vec2::new(s * (HALF - 0.2), z), Vec2::new(s, 0.)))
    });
    let apse = (1..SIDES).map(|k| {
        let out = (corner(k, 1.) - corner(k, 0.)).normalize();
        (corner(k, HALF - 0.2), out)
    });
    sides.chain(apse).collect()
}

/// Slim shafts up to the vault, red and blue by turns, and the twelve apostles against them.
fn piers(s: &mut Site) {
    let n = s.steps(8, 5, 3);
    for (i, (p, out)) in shafts().into_iter().enumerate() {
        let paint = [CRIMSON, AZURE][(i / 2 + i) % 2];
        let along = out.perp() * 0.42;
        for (q, r, c) in [
            (p, 0.24, paint),
            (p + along, 0.13, GILT),
            (p - along, 0.13, GILT),
        ] {
            let q = q + out * if r < 0.2 { 0.12 } else { 0. };
            crate::parts::lathe(s.m.part(c), q, &[(r, UP), (r, SPRING - 0.7)], n, 0.);
            let cap = [(r, SPRING - 0.7), (1.8 * r, SPRING)];
            crate::parts::lathe(s.m.part(GILT), q, &cap, n, 0.);
        }
        s.m.collide(
            point(p, 0.5 * (UP + SPRING)),
            Vec3::new(0.5, SPRING - UP, 0.5),
        );
        if s.full() {
            for ring in 0..7 {
                let y = UP + 4.6 + 1.1 * ring as f32;
                s.roundel(GILT, p.into(), &[(0.27, y), (0.27, y + 0.12)]);
            }
        }
        if i < 12 {
            let q = p - out * 0.45;
            s.post(GILT, q, &[(0.08, UP + 2.4), (0.3, UP + 3.)], 6);
            s.figure([IVORY, CRIMSON, AZURE][i % 3], q, UP + 3., 1.75);
        }
    }
}

/// The blind arcade under the windows: little pointed arches with a painted round over each.
fn dado(s: &mut Site) {
    for (p, out, apse) in windows(HALF) {
        let (wide, n) = if apse { (1.9, 2) } else { (4.6, 5) };
        let at = Panel::wall(point(p - out * 0.02, UP), point(-out, 0.));
        let m = &mut s.m;
        at.fill(
            m,
            IVORY,
            0.01,
            Vec2::new(-0.5 * wide, 0.),
            Vec2::new(0.5 * wide, 2.95),
        );
        for i in 0..n {
            let step = wide / n as f32;
            let x = step * (i as f32 + 0.5) - 0.5 * wide;
            let arch = crate::stained::pointed(Vec2::new(x, 0.45), [0.8 * step, 1.75], 3);
            at.paint(m, [CRIMSON, AZURE][i % 2], 0.03, &arch);
            at.star(m, GILT, 0.03, Vec2::new(x, 2.5), [0.2, 0.3], 4);
        }
        at.fill(
            m,
            GILT,
            0.05,
            Vec2::new(-0.5 * wide, 2.85),
            Vec2::new(0.5 * wide, 3.),
        );
    }
}

/// The tribune in the apse, where the shrine of the relics stood under a canopy, and the altar.
fn tribune(s: &mut Site) {
    let z = APSE - 1.6;
    s.block(GILT, [0., z, 3.4, 2.2], UP + 3., UP + 3.3);
    for x in [-1.5f32, 1.5] {
        for dz in [-0.9f32, 0.9] {
            let p = Vec2::new(x, z + dz);
            s.post(CRIMSON, p, &[(0.11, UP), (0.11, UP + 3.)], 6);
            s.post(GILT, p, &[(0.09, UP + 3.3), (0.09, UP + 6.4)], 6);
        }
    }
    s.block(GILT, [0., z, 3.3, 2.1], UP + 6.4, UP + 6.6);
    s.steep(GILT, Vec2::new(0., z), [0.9, UP + 6.6, UP + 10.4], 6);
    // The shrine, a gilded house on a table.
    s.block(IVORY, [0., z, 2., 0.9], UP + 3.3, UP + 3.8);
    s.block(GILT, [0., z, 1.8, 0.7], UP + 3.8, UP + 4.6);
    s.gable([232, 190, 88], [0., z, 1.9, 0.8], UP + 4.6, 0.5);
    s.block(IVORY, [0., APSE + 0.9, 2.2, 1.], UP, UP + 1.);
}

fn paving(s: &mut Site) {
    if !s.full() {
        return;
    }
    let at = Panel::floor(Vec3::new(0., UP, 0.5 * (WEST[0] + APSE)), Vec3::NEG_Z);
    let half = Vec2::new(HALF - 0.05, 0.5 * (WEST[0] - APSE));
    at.tiles(&mut s.m, [-half, half], 1.05, &|i, j, q| {
        use crate::ornament::Quarter::{Foot, Head};
        match ((i + j) % 2, q) {
            (0, Foot | Head) => TILE_RED,
            (0, _) => IVORY,
            (_, Foot | Head) => [98, 104, 116],
            _ => [186, 158, 116],
        }
    });
}

/// The lower chapel: two rows of painted columns under a low vault of lilies.
fn lower(s: &mut Site) {
    let top = UP - 0.8;
    let rows = 2 * BAYS;
    let place = |i: usize, side: f32| Vec2::new(side * 3.1, WEST[0] - 0.5 * BAY * (i as f32 + 0.5));
    for side in [-1.0f32, 1.] {
        for i in 0..rows {
            let p = place(i, side);
            let paint = [CRIMSON, AZURE][i % 2];
            let n = s.steps(10, 6, 4);
            s.post(
                paint,
                p,
                &[(0.24, FLOOR_Y), (0.2, FLOOR_Y + 0.3), (0.2, 4.4)],
                n,
            );
            s.post(GILT, p, &[(0.2, 4.4), (0.42, 5.)], n);
            let up = point(p, 5.);
            // Ribs spread from each capital: along the row, over the aisle and over the nave.
            let ends = [
                Vec3::new(0., top - 0.1, p.y),
                Vec3::new(side * HALF, 5.4, p.y),
                Vec3::new(p.x, top - 0.1, p.y - 0.25 * BAY),
                Vec3::new(p.x, top - 0.1, p.y + 0.25 * BAY),
            ];
            for end in ends {
                curve(s, up, end);
            }
        }
    }
    if s.full() {
        for i in 0..11 {
            for j in 0..26 {
                let z = WEST[0] - 0.5 - j as f32;
                let at = Panel::ceiling(Vec3::new(i as f32 - 5., top - 0.02, z), Vec3::Z);
                at.star(&mut s.m, GILT, 0., Vec2::ZERO, [0.05, 0.13], 4);
            }
        }
    }
    s.block(IVORY, [0., APSE - 1., 2., 0.9], FLOOR_Y, FLOOR_Y + 1.);
}

/// A rib that leaves `from` straight up and comes to `to` level.
fn curve(s: &mut Site, from: Vec3, to: Vec3) {
    let n = s.steps(5, 3, 1);
    let at = |k: usize| {
        let (sin, cos) = (0.5 * PI * k as f32 / n as f32).sin_cos();
        let d = to - from;
        from + Vec3::new(d.x * (1. - cos), d.y * sin, d.z * (1. - cos))
    };
    let part = s.m.part(GILT);
    for k in 0..n {
        wire(part, at(k), at(k + 1), 0.1);
    }
}

/// Daylight through so much blue and red: the air itself is violet. The lower chapel has candles.
fn lamps(s: &mut Site) {
    let m = &mut s.m;
    for door in m.doors.clone() {
        m.light_doorway(&door);
    }
    let upper = [
        Vec3::new(-HALF, UP - 0.1, APSE - HALF),
        Vec3::new(HALF, SPRING + RISE + 0.5, WEST[0]),
    ];
    const DAY: Vec3 = Vec3::new(0.3, 0.24, 0.27);
    const BLUE: Vec3 = Vec3::new(0.2, 0.28, 0.95);
    const RED: Vec3 = Vec3::new(0.95, 0.16, 0.24);
    for i in 0..BAYS {
        m.light_in(DAY, Vec3::new(0., UP + 11., bay(i)), 9., upper);
        for (x, c) in [(-3.6, [BLUE, RED][i % 2]), (3.6, [RED, BLUE][i % 2])] {
            m.light_in(c, Vec3::new(x, UP + 3.4, bay(i)), 3., upper);
        }
    }
    m.light_in(DAY, Vec3::new(0., UP + 9., APSE), 8., upper);
    let low = [
        Vec3::new(-HALF, 0., APSE - HALF),
        Vec3::new(HALF, UP - 0.75, WEST[0]),
    ];
    for z in [10., 3., -4., -11.] {
        m.light(Vec3::new(0., 5.2, z), 6., low);
    }
}
