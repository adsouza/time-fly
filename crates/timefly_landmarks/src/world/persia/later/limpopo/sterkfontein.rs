//! Sterkfontein: a cave under a hill of dolomite, where lime miners and then scientists found the
//! bones of people's oldest relations. Mrs Ples lay near the top, and Little Foot deep in the rock.
//!
//! The mouth opens toward `+z`. A fly can go in, past the dig, and out by the shaft at the back.
use super::*;

const DOLOMITE: Colour = [150, 144, 108];
const SHADE: Colour = [100, 94, 90];
const DEEP: Colour = [70, 62, 58];
const BRECCIA: Colour = [170, 102, 74];
const DRY_GRASS: Colour = [168, 156, 98];
const BONE: Colour = [232, 220, 192];
const WATER: Colour = [62, 104, 112];
const RAIL: Colour = [172, 176, 178];
const HALF: Vec2 = Vec2::new(48., 42.);
const FLOOR: f32 = 1.;

/// The hill, with one long chamber through it: high in the middle, and open to the sky at the back.
fn rock(p: Vec3) -> f32 {
    let q = p.xz();
    let rough = 0.6 * (0.7 * p.x + 0.4 * p.y).sin() + 0.45 * (0.8 * p.z - 0.6 * p.y).sin();
    let out = (q / (HALF - 1.)).length();
    let top = 15.4 * (1. - out.powi(2)).max(0.).powf(1.4) + 0.7 * bump(q * 2.) + 0.2;
    let mut d = 0.75 * (p.y - top);
    d = d.min(0.9 * (p.y - FLOOR * (1. - out.powi(8))));
    d = -melt(-d, (1. - out) * 20., 1.);
    let hall = Vec3::new(p.x - 1.5 * (0.11 * p.z).sin(), p.y - 3.6, p.z + 1.);
    let hall = ((hall / Vec3::new(11., 7.6, 17.)).length() - 1.) * 7. + 0.8 * rough;
    let way = Vec2::new(p.x, p.y - 2.6);
    let mouth = ((way / Vec2::new(4.2, 3.4)).length() - 1.) * 3.4 + 0.5 * rough;
    let mouth = mouth.max(-p.z);
    let shaft = (Vec2::new(p.x + 3., p.z + 12.).length() - 3.3 + 0.4 * rough).max(3. - p.y);
    let hollow = hall.min(mouth).min(shaft).max(FLOOR + 0.05 - p.y);
    carve(d, hollow, 0.8)
}

pub(super) fn cave(s: &mut Site) {
    let cell = [1.1, 1.8, 3.6][s.steps(0, 1, 2)];
    s.rock_skin(
        rock,
        [point(-HALF, -2.), point(HALF, 21.)],
        cell,
        [DEEP, SHADE, DOLOMITE],
        Some((1.4, DRY_GRASS)),
    );
    s.solid_rock(HALF, 20., 2., rock);
    pool(s);
    let stage = s.phase.unwrap_or("now");
    if stage == "mine" {
        mine(s);
    } else {
        bones(s);
        dig(s);
    }
    if stage == "now" {
        path(s);
    }
    for i in 0..s.steps(26, 14, 5) {
        let p = Vec2::from_angle(2.4 * i as f32 + 1.) * HALF * (0.4 + 0.5 * spread(i * 7));
        if (p.x.abs() > 7. || p.y < 0.) && p.distance(Vec2::new(-3., -12.)) > 6. {
            let size = 0.6 + 1.1 * spread(i * 3);
            s.boulder([128, 126, 124], p, surface_at(p) - 0.3, size);
        }
    }
    for i in 0..12 {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * HALF * (0.55 + 0.35 * spread(i));
        if p.x.abs() < 9. && p.y > 0. || p.distance(Vec2::new(-3., -12.)) < 8. {
            continue;
        }
        s.tree(p, surface_at(p) - 0.3, 3.5 + 3. * spread(i * 3));
    }
}

/// The hill's height at `p`.
fn surface_at(p: Vec2) -> f32 {
    let mut y = 19.;
    while rock(point(p, y)) > 0. && y > 0. {
        y -= 0.25;
    }
    y
}

/// A still pool against the hall's side wall.
fn pool(s: &mut Site) {
    let n = s.steps(18, 11, 6);
    let line = [(3.6, FLOOR), (3.6, FLOOR + 0.22), (0., FLOOR + 0.23)];
    s.post(WATER, Vec2::new(6.2, -8.), &line, n);
}

/// Ladders, picks' spoil and a barrow run from the years when lime was burnt here.
fn mine(s: &mut Site) {
    for i in 0..s.steps(16, 10, 5) {
        let p = Vec2::new(-6., 4.) + Vec2::from_angle(2.4 * i as f32) * 2.6 * spread(i).sqrt();
        s.boulder(BONE, p, FLOOR, 0.4 + 0.5 * spread(i * 3));
    }
    let foot = Vec3::new(-3., FLOOR, -9.6);
    let head = Vec3::new(-3., 15., -12.);
    for x in [-0.35, 0.35] {
        s.rod(POLE, foot + Vec3::X * x, head + Vec3::X * x, 0.09);
    }
    for i in 0..s.steps(26, 13, 0) {
        let p = foot.lerp(head, (i as f32 + 0.5) / 26.);
        s.rod(POLE, p - Vec3::X * 0.35, p + Vec3::X * 0.35, 0.05);
    }
    for i in 0..s.steps(9, 6, 3) {
        let z = 14. + 2.6 * i as f32;
        s.block(POLE, [0., z, 0.5, 2.5], FLOOR, FLOOR + 0.14);
    }
}

/// A small skeleton lying in the red rock, its head to one side: Little Foot, as it was found.
fn bones(s: &mut Site) {
    let (x, z, y) = (-5.2, -2., FLOOR + 0.9);
    s.taper(BRECCIA, [x, z, 6.4, 4.4], FLOOR, y, [5., 3.2]);
    if !s.near() {
        return;
    }
    let at = |u: f32, v: f32| Vec3::new(x + u, y + 0.06, z + v);
    let skull = at(-1.5, 0.1);
    s.post(
        BONE,
        skull.xz(),
        &[(0.12, y), (0.2, y + 0.12), (0.14, y + 0.24), (0., y + 0.28)],
        s.steps(9, 6, 4),
    );
    s.rod(BONE, at(-1.3, 0.1), at(-0.35, 0.), 0.05);
    for i in 0..s.steps(6, 3, 0) {
        let u = -1.15 + 0.12 * i as f32;
        s.rod(BONE, at(u, -0.18), at(u + 0.04, 0.32), 0.025);
    }
    for [a, b, c] in [
        [[-1.15, -0.2], [-0.8, -0.65], [-1.25, -0.95]],
        [[-1.15, 0.35], [-0.75, 0.7], [-0.3, 0.6]],
        [[-0.35, -0.1], [0.25, -0.35], [0.8, -0.1]],
        [[-0.35, 0.12], [0.3, 0.3], [0.85, 0.45]],
    ] {
        s.rod(BONE, at(a[0], a[1]), at(b[0], b[1]), 0.045);
        s.rod(BONE, at(b[0], b[1]), at(c[0], c[1]), 0.04);
    }
}

/// The grid of strings over the open dig, on the hill beside the shaft.
fn dig(s: &mut Site) {
    let [x0, z0] = [-9.4, -20.];
    let y = 14.2;
    let n = s.steps(7, 4, 0);
    for i in 0..n {
        let u = 12. * i as f32 / (n - 1) as f32;
        s.rod(
            BONE,
            Vec3::new(x0 + u, y, z0),
            Vec3::new(x0 + u, y, z0 + 12.),
            0.03,
        );
        s.rod(
            BONE,
            Vec3::new(x0, y, z0 + u),
            Vec3::new(x0 + 12., y, z0 + u),
            0.03,
        );
    }
    for x in [0., 12.] {
        for z in [0., 12.] {
            let p = Vec2::new(x0 + x, z0 + z);
            s.rod(RAIL, point(p, 8.), point(p, y + 0.6), 0.08);
        }
    }
}

/// The visitors' walkway with its rails and lamps.
fn path(s: &mut Site) {
    let line = [[0., 38.], [0., 14.], [2., 2.], [1., -9.]];
    for w in line.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        segment(&mut s.m, RAIL, a, b, FLOOR, FLOOR + 0.2, 1.7);
        let side = (b - a).normalize().perp() * 0.85;
        for e in [-1., 1.] {
            let [p, q] = [a, b].map(|v| point(v + side * e, FLOOR + 1.2));
            s.rod(RAIL, p, q, 0.05);
            let n = s.steps((a.distance(b) / 2.5) as usize, 3, 0);
            for i in 0..n {
                let t = p.lerp(q, (i as f32 + 0.5) / n as f32);
                s.rod(RAIL, t - Vec3::Y * 1.1, t, 0.04);
            }
        }
    }
    for i in 0..s.steps(6, 4, 0) {
        let z = 16. - 5. * i as f32;
        s.block([252, 232, 176], [2.4, z, 0.3, 0.3], FLOOR, FLOOR + 0.5);
    }
}
