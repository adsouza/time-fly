//! Two places in the rock. One's got a child asleep in it, and the other's got circles.
use super::*;
use crate::sculpt::{carve, melt};

const PALE: Colour = [186, 180, 164];
const SHADE: Colour = [142, 134, 118];
const DEEP: Colour = [104, 96, 84];
const FLOORING: f32 = 1.1;
const CAVE: Vec2 = Vec2::new(44., 36.);
const HILL: Vec2 = Vec2::new(36., 30.);

fn bumps(p: Vec3) -> f32 {
    0.5 * (0.45 * p.x + 0.3 * p.y).sin()
        + 0.4 * (0.7 * p.z - 0.5 * p.x).sin()
        + 0.3 * (0.9 * p.y + p.z).cos()
}

/// Panga ya Saidi: a lump of limestone with a hall in it, and no roof on the middle of the hall. The way in
/// is from `+z`.
fn limestone(p: Vec3) -> f32 {
    let b = bumps(p);
    let out = (p.xz() / (CAVE - 1.)).length();
    let lump = ((p - Vec3::new(0., 4., -4.)) / Vec3::new(35., 18.6, 25.)).length() - 1.;
    let rock = 15. * lump + 1.3 * b;
    // The path's worn down where you go in.
    let step = 0.9 * ease(0.5, 0.66, out.min(((p.x - 2.).abs() - 1.) / 9.));
    let soil = p.y - (FLOORING + step) * (1. - out.powi(12));
    let oval = |c: Vec2, r: Vec2| (((p.xz() - c) / r).length() - 1.) * r.min_element() + 0.7 * b;
    // It's open at the top, and trees look in.
    let hall = oval(Vec2::new(-1., -4.), Vec2::new(13., 9.5));
    let side = oval(Vec2::new(-19., -5.), Vec2::new(9., 6.)).max(p.y - 7.5 - 0.5 * b);
    let back = oval(Vec2::new(16., -9.), Vec2::new(8., 5.)).max(p.y - 6. - 0.5 * b);
    let door = ((p.x - 2.).abs() - 4.2 + 0.5 * b)
        .max(p.y - 8. - 0.4 * b)
        .max(-4. - p.z);
    let hollow = hall
        .min(side)
        .min(back)
        .min(door)
        .max(FLOORING - 0.06 - p.y);
    let d = melt(carve(rock, hollow, 0.6), soil, 0.4);
    -melt(-d, (1. - out) * 16., 1.)
}

/// How high you'd land, coming straight down.
fn top_of(rock: fn(Vec3) -> f32, p: Vec2, from: f32) -> f32 {
    let mut y = from;
    while rock(Vec3::new(p.x, y, p.y)) > 0. && y > 0. {
        y -= 0.25;
    }
    y
}

pub(super) fn panga(s: &mut Site) {
    let phase = s.phase.unwrap_or("dig");
    let cell = [1.1, 1.8, 3.4][s.steps(0, 1, 2)];
    s.rock_skin(
        limestone,
        [
            Vec3::new(-CAVE.x, -2., -CAVE.y),
            Vec3::new(CAVE.x, 25., CAVE.y),
        ],
        cell,
        [DEEP, SHADE, PALE],
        Some((1.3, [112, 124, 74])),
    );
    s.solid_rock(CAVE, 24., 2., limestone);
    for i in 0..s.steps(54, 36, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * CAVE * (0.36 + 0.56 * odd(i + 3));
        let inside = ((p - Vec2::new(-1., -4.)) / Vec2::new(16., 13.)).length() < 1.;
        if inside || p.y > 4. && (p.x - 2.).abs() < 8. {
            continue;
        }
        let y = top_of(limestone, p, 24.);
        s.tree(p, y - 0.4, if y > 6. { 3.5 } else { 7. + 5. * odd(i + 40) });
    }
    // Roots come down to see what's for dinner.
    for i in 0..s.steps(14, 8, 0) {
        let v = Vec2::from_angle(TAU * i as f32 / 14. + 0.2);
        let p = Vec2::new(-1., -4.) + v * Vec2::new(11.8, 8.4);
        let y = top_of(
            limestone,
            Vec2::new(-1., -4.) + v * Vec2::new(16., 12.5),
            24.,
        );
        if v.y < 0.7 {
            s.rod(
                [126, 108, 82],
                Vec3::new(p.x, FLOORING, p.y),
                Vec3::new(p.x + 2.4 * v.x, y, p.y + 2.4 * v.y),
                0.12,
            );
        }
    }
    let y = FLOORING;
    match phase {
        "kaya" => {
            // They've left something nice, and they've gone out backwards.
            for (i, (x, z)) in [(-6., -8.), (-5., -8.6), (-4., -8.3), (-6.8, -7.)]
                .into_iter()
                .enumerate()
            {
                let c = [[146, 86, 58], [226, 220, 204]][i % 2];
                s.post(
                    c,
                    Vec2::new(x, z),
                    &[(0.2, y), (0.42, y + 0.36), (0.22, y + 0.6), (0., y + 0.62)],
                    8,
                );
            }
            for (i, x) in [-8.2, -3., 1.].into_iter().enumerate() {
                s.rod(
                    OAK,
                    Vec3::new(x, y, -9.4),
                    Vec3::new(x, y + 2.6, -9.4),
                    0.05,
                );
                s.block(
                    [[52, 54, 92], [238, 236, 228], [172, 52, 46]][i],
                    [x + 0.5, -9.4, 1., 0.04],
                    y + 1.4,
                    y + 2.5,
                );
            }
            folk(s, &[(1., 2.), (3., 3.)], y);
        }
        "dig" => dig(s, y),
        _ => {
            // Somebody small's been tucked in here, on the right side, with the knees up.
            s.boulder([142, 112, 84], Vec2::new(-4., -6.), y - 0.2, 0.7);
            folk(s, &[(-2.8, -5.), (-3., -7.), (-5.4, -5.)], y);
            smoke(s, Vec2::new(4., -5.), y);
        }
    }
}

/// A small fire, and what comes off it.
fn smoke(s: &mut Site, p: Vec2, lo: f32) {
    for k in 0..4 {
        let v = Vec2::from_angle(0.8 * k as f32) * 0.5;
        s.rod(
            OAK,
            Vec3::new(p.x - v.x, lo + 0.06, p.y - v.y),
            Vec3::new(p.x + v.x, lo + 0.3, p.y + v.y),
            0.08,
        );
    }
    s.post([232, 142, 52], p, &[(0.26, lo + 0.1), (0., lo + 0.8)], 5);
}

/// A square hole with very straight sides, and string.
fn dig(s: &mut Site, y: f32) {
    let [x, z] = [-4., -6.];
    s.block([122, 92, 68], [x, z, 3.4, 3.4], y - 0.5, y + 0.1);
    s.block([74, 56, 44], [x, z, 2.8, 2.8], y, y + 0.14);
    for k in 0..4 {
        let v = Vec2::from_angle(0.5 * PI * k as f32);
        let w = Vec2::from_angle(0.5 * PI * (k as f32 + 1.));
        let [a, b] = [v + w, w - v].map(|q| Vec2::new(x, z) + 1.9 * q);
        s.rod(
            LIME,
            Vec3::new(a.x, y - 0.2, a.y),
            Vec3::new(a.x, y + 0.9, a.y),
            0.05,
        );
        s.rod(
            LIME,
            Vec3::new(a.x, y + 0.8, a.y),
            Vec3::new(b.x, y + 0.8, b.y),
            0.025,
        );
    }
    s.block([206, 200, 186], [3.6, -7., 2., 1.], y + 0.8, y + 0.9);
    for (dx, dz) in [(-0.9, -0.4), (0.9, -0.4), (0.9, 0.4), (-0.9, 0.4)] {
        s.rod(
            OAK,
            Vec3::new(3.6 + dx, y, -7. + dz),
            Vec3::new(3.6 + dx, y + 0.8, -7. + dz),
            0.04,
        );
    }
    for (i, (bx, bz)) in [(-7.4, -4.), (-7.2, -5.2), (-1.2, -8.)]
        .into_iter()
        .enumerate()
    {
        s.post(
            [[72, 112, 152], [196, 72, 56], [72, 112, 152]][i],
            Vec2::new(bx, bz),
            &[(0.2, y), (0.28, y + 0.4)],
            8,
        );
    }
    folk(s, &[(-6.6, -6.), (-4., -3.4), (-1.6, -6.4), (3.6, -5.8)], y);
}

/// Mawanga, on Mfangano: a rock that leans over, above the lake. It looks along `+z`.
fn lean(p: Vec3) -> f32 {
    let b = bumps(p);
    let out = (p.xz() / (HILL - 1.)).length();
    let slope = 0.8 * (p.y - (2. + 5. * ease(8., -18., p.z)) * (1. - out.powi(4)) - 0.2 * b);
    let ball = |c: Vec3, r: Vec3| (((p - c) / r).length() - 1.) * 0.8 * r.min_element() + 0.5 * b;
    let big = ball(Vec3::new(0., 9.5, -7.), Vec3::new(19., 9.4, 11.5));
    let next = ball(Vec3::new(-19., 6., -5.), Vec3::new(8., 6.5, 8.));
    // Under the lean it's dry, and it's just high enough for a person who's thinking.
    let roof = p.y - (7.4 + 0.3 * (p.z + 3.)) - 0.15 * b;
    let hollow = (-3. + 0.15 * b - p.z)
        .max(roof)
        .max(p.x.abs() - 11.)
        .max(2.3 - p.y);
    let d = melt(carve(big.min(next), hollow, 0.35), slope, 0.5);
    -melt(-d, (1. - out) * 16., 1.)
}

pub(super) fn mawanga(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let cell = [0.9, 1.5, 2.8][s.steps(0, 1, 2)];
    s.rock_skin(
        lean,
        [
            Vec3::new(-HILL.x, -2., -HILL.y),
            Vec3::new(HILL.x, 20., HILL.y),
        ],
        cell,
        [DEEP, [166, 146, 122], [192, 172, 144]],
        Some((1.3, [134, 142, 84])),
    );
    s.solid_rock(HILL, 19., 1.8, lean);
    for i in 0..s.steps(24, 16, 8) {
        let p = Vec2::from_angle(2.4 * i as f32 + 0.4) * HILL * (0.5 + 0.4 * odd(i));
        if p.y < -2. || p.x.abs() > 13. {
            s.tree(p, top_of(lean, p, 19.) - 0.4, 3.2 + 2.6 * odd(i + 50));
        }
    }
    if s.near() && phase != "quiet" {
        circles(s);
    }
    let y = top_of(lean, Vec2::new(0., 3.), 4.8);
    match phase {
        "rain" => {
            folk(s, &[(-2., 2.), (0., 1.4), (2., 2.4)], y - 0.05);
            smoke(s, Vec2::new(5., 2.), y - 0.1);
        }
        "now" => {
            for x in [-9., 9.] {
                let lo = top_of(lean, Vec2::new(x, 8.), 6.);
                s.rod(
                    OAK,
                    Vec3::new(x, lo - 0.3, 8.),
                    Vec3::new(x, lo + 1.1, 8.),
                    0.07,
                );
            }
            s.block([72, 112, 92], [12.5, 9., 1.8, 0.1], y + 0.2, y + 1.4);
            folk(s, &[(-3., 5.), (-1., 6.), (0.5, 5.)], y - 0.3);
        }
        _ => {}
    }
}

/// Red circles and white circles, one inside the next, with rays on. Nobody's here to say which is the sun.
fn circles(s: &mut Site) {
    let wall = |x: f32, y: f32| {
        let mut z = 1.;
        while lean(Vec3::new(x, y, z)) > 0.02 && z > -7. {
            z -= 0.04;
        }
        Vec3::new(x, y, z + 0.04)
    };
    let white: Colour = [232, 226, 210];
    for (i, &(x, y, r)) in [
        (-7.4, 5.1, 0.7),
        (-5., 5.6, 0.95),
        (-2.3, 5.1, 0.6),
        (0.2, 5.6, 1.05),
        (2.8, 5.1, 0.7),
        (5.2, 5.5, 0.9),
        (7.6, 5., 0.55),
    ]
    .iter()
    .enumerate()
    {
        let n = 16;
        for k in 0..3 {
            let q = r * (1. - 0.32 * k as f32);
            let c = if (k + i) % 2 == 0 { RED } else { white };
            for j in 0..n {
                let [a, b] = [j, j + 1].map(|j| q * Vec2::from_angle(TAU * j as f32 / n as f32));
                s.rod(c, wall(x + a.x, y + a.y), wall(x + b.x, y + b.y), 0.05);
            }
        }
        if i % 3 == 0 {
            for j in 0..12 {
                let v = Vec2::from_angle(TAU * j as f32 / 12.);
                let [a, b] = [1.1 * r * v, 1.35 * r * v];
                s.rod(RED, wall(x + a.x, y + a.y), wall(x + b.x, y + b.y), 0.04);
            }
        }
    }
}
