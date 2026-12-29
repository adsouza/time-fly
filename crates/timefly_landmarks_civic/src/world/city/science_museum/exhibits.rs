//! What the museum shows: steam engines, and rows of plinths with models on them. Which stand
//! where is a guess.
use super::*;
use crate::parts::{block, lathe_sides};

const RED: Colour = [176, 40, 34];
const BRASS: Colour = [201, 160, 84];
const STEEL: Colour = [150, 152, 155];
const PLINTH: Colour = [196, 192, 184];
const TIMBER: Colour = [112, 72, 44];

/// A spoked wheel in a plane of `x` and `y`, its rim `wide` along `z`.
fn wheel(s: &mut Site, c: Colour, at: Vec3, r: f32, wide: f32) {
    let n = s.steps(28, 14, 0);
    let b = s.m.part(c);
    let long = TAU * r / n as f32 * 1.04;
    for k in 0..n {
        let turn = Quat::from_rotation_z(TAU * k as f32 / n as f32);
        b.cuboid(at + turn * (Vec3::Y * r), v(long, 0.1 * r, wide), turn);
    }
    for k in 0..8 {
        let turn = Quat::from_rotation_z(TAU * k as f32 / 8.);
        b.cuboid(
            at + turn * (Vec3::Y * r / 2.),
            v(0.06 * r, r, 0.4 * wide),
            turn,
        );
    }
    b.cuboid(at, v(0.24 * r, 0.24 * r, 1.5 * wide), Quat::IDENTITY);
}

/// A red mill engine such as the one of 1903 from Burnley: a cylinder at each side of a great
/// flywheel, the whole about 15 m long on `x`.
pub(super) fn mill_engine(s: &mut Site, at: Vec3) {
    let foot = at + v(0., 0.4, 0.);
    solid_box(
        &mut s.m,
        PLINTH,
        at - v(7.6, 0., 2.9),
        foot + v(7.6, 0., 2.9),
    );
    let hub = foot + v(4.2, 2.1, 0.);
    wheel(s, RED, hub, 2.2, 0.9);
    let n = s.steps(16, 8, 0);
    let m = &mut s.m;
    m.collide(hub, v(4.6, 4.6, 1.1));
    m.part(STEEL)
        .prism(hub - Vec3::Z * 2.6, hub + Vec3::Z * 2.6, 0.14);
    for side in [-1., 1.] {
        let z = 2.1 * side;
        let low = foot + v(0., 0., z);
        // The bed, the cylinder with its brass bands, the rod and the crank.
        let b = m.part(RED);
        block(b, low + v(-6.8, 0., -0.45), low + v(6., 0.8, 0.45));
        let axis = low.y + 1.5;
        let (a, c) = (v(low.x - 6.4, axis, low.z), v(low.x - 3.8, axis, low.z));
        tube(m.part([64, 66, 70]), a, c, 0.62, n);
        for x in [-6.4, -5.1, -3.8] {
            let p = v(low.x + x, axis, low.z);
            tube(
                m.part(BRASS),
                p - Vec3::X * 0.06,
                p + Vec3::X * 0.06,
                0.68,
                n,
            );
        }
        let b = m.part(STEEL);
        b.prism(c, v(low.x + 0.2, axis, low.z), 0.09);
        b.prism(
            v(low.x + 0.2, axis, low.z),
            v(hub.x, hub.y - 0.7, low.z),
            0.12,
        );
        block(
            b,
            v(hub.x - 0.2, hub.y - 0.9, low.z - 0.12),
            v(hub.x + 0.2, hub.y + 0.3, low.z + 0.12),
        );
        m.collide(low + v(-2.2, 1.1, 0.), v(9.4, 2.2, 1.3));
    }
}

/// A round bar along `x` with flat ends.
fn tube(b: &mut crate::geometry::Builder, a: Vec3, c: Vec3, r: f32, n: usize) {
    let on = |p: Vec3, k: usize| {
        let (s, co) = (TAU * k as f32 / n as f32).sin_cos();
        p + v(0., r * co, r * s)
    };
    for k in 0..n {
        let quad = [on(a, k), on(a, k + 1), on(c, k + 1), on(c, k)];
        let out = (quad[0] + quad[1]) / 2. - a;
        face(b, &quad, out);
    }
    for (p, out) in [(a, a - c), (c, c - a)] {
        let ring: Vec<Vec3> = (0..n).map(|k| on(p, k)).collect();
        face(b, &ring, out);
    }
}

/// A beam engine of James Watt's kind: a rocking beam on a timber frame between a cylinder and a
/// flywheel, along `x`.
pub(super) fn beam_engine(s: &mut Site, at: Vec3, c: Colour) {
    wheel(s, c, at + v(2.6, 2., 0.5), 1.7, 0.22);
    let n = s.steps(14, 8, 0);
    let m = &mut s.m;
    solid_box(m, PLINTH, at - v(3.6, 0., 1.3), at + v(4.4, 0.25, 1.3));
    for (x, z) in [(-0.5, -0.8), (0.5, -0.8), (-0.5, 0.8), (0.5, 0.8)] {
        let p = at + v(x, 0., z);
        deco_box(m, TIMBER, p - v(0.12, 0., 0.12), p + v(0.12, 3.8, 0.12));
    }
    deco_box(m, TIMBER, at + v(-0.7, 3.6, -1.), at + v(0.7, 3.85, 1.));
    let beam = Quat::from_rotation_z(0.12);
    let mid = at + Vec3::Y * 4.1;
    m.part(c).cuboid(mid, v(5.4, 0.42, 0.24), beam);
    let foot = v2(at.x - 2.5, at.z);
    let y = at.y;
    let profile = [
        (0.55, y + 0.25),
        (0.55, y + 2.),
        (0.62, y + 2.),
        (0.62, y + 2.15),
        (0., y + 2.15),
    ];
    lathe_sides(m.round_part(c), foot, &profile, n, 0.);
    let ends = [-2.5f32, 2.5].map(|x| mid + beam * v(x, 0., 0.));
    let b = m.part(BRASS);
    b.prism(point(foot, y + 2.1), ends[0], 0.05);
    b.prism(at + v(2.6, 2., 0.2), ends[1], 0.07);
    m.collide(at + v(0.3, 2.2, 0.), v(7.2, 4.4, 1.8));
}

/// A row of plinths along `x` at `z`, each with a model on it.
pub(super) fn cases(s: &mut Site, x: [f32; 2], z: f32, y: f32, seed: usize) {
    let n = 7;
    for k in 0..n {
        let x = x[0] + (x[1] - x[0]) * (k as f32 + 0.5) / n as f32;
        let at = v(x, y, z);
        solid_box(
            &mut s.m,
            PLINTH,
            at - v(0.9, 0., 0.45),
            at + v(0.9, 0.85, 0.45),
        );
        if s.full() {
            model(s, at + Vec3::Y * 0.85, seed + k);
        }
    }
}

/// A small model: a ship, a globe, a wheel or a machine.
pub(super) fn model(s: &mut Site, at: Vec3, kind: usize) {
    match kind % 4 {
        0 => {
            let b = s.m.part([44, 52, 70]);
            b.cuboid(at + v(0., 0.14, 0.), v(1.3, 0.16, 0.2), Quat::IDENTITY);
            let b = s.m.part(CREAM);
            block(b, at + v(-0.3, 0.22, -0.07), at + v(0.35, 0.34, 0.07));
            let b = s.m.part(RED);
            for x in [-0.12, 0.14] {
                b.prism(at + v(x, 0.34, 0.), at + v(x - 0.03, 0.56, 0.), 0.035);
            }
        }
        1 => {
            let ball: [(f32, f32); 7] = std::array::from_fn(|k| {
                let a = PI * k as f32 / 6.;
                (0.3 * a.sin(), at.y + 0.42 - 0.3 * a.cos())
            });
            lathe_sides(
                s.m.round_part([70, 110, 150]),
                v2(at.x, at.z),
                &ball,
                12,
                0.,
            );
            let foot = [(0.2, at.y), (0.04, at.y + 0.08), (0.04, at.y + 0.14)];
            lathe_sides(s.m.part(BRASS), v2(at.x, at.z), &foot, 8, 0.);
        }
        2 => {
            wheel(s, RED, at + v(0.2, 0.42, 0.), 0.36, 0.06);
            let b = s.m.part(STEEL);
            block(b, at + v(-0.6, 0., -0.12), at + v(0.6, 0.08, 0.12));
            block(b, at + v(-0.55, 0.08, -0.1), at + v(-0.25, 0.4, 0.1));
        }
        _ => {
            let b = s.m.part(BRASS);
            block(b, at + v(-0.4, 0., -0.2), at + v(0.4, 0.06, 0.2));
            for x in [-0.3, 0., 0.3] {
                b.prism(at + v(x, 0.06, 0.), at + v(x, 0.5, 0.), 0.05);
            }
            block(b, at + v(-0.38, 0.5, -0.05), at + v(0.38, 0.55, 0.05));
        }
    }
}
