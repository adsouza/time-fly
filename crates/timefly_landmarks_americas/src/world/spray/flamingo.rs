//! The top of Auyán-tepui, which is flat and full of holes, and an aeroplane that thought it was a field.
use super::*;

const ROCK: Colour = [104, 98, 96];
const TIN: Colour = [206, 212, 218];

pub(super) fn tepui(s: &mut Site) {
    let phase = s.phase.unwrap_or("after");
    s.block([126, 128, 84], [0., 0., 92., 72.], 0., LOW);
    // Black rock with puddles in. It's rained on every day, so it's got rather a lot of edges.
    for i in 0..s.steps(46, 34, 20) {
        let p = Vec2::new(-43. + 86. * odd(i), -33. + 66. * odd(i + 80));
        if (p / Vec2::new(26., 13.)).length() < 1. {
            continue;
        }
        let r = 1.2 + 2.6 * odd(i + 30);
        mushroom(s, p, r, i);
    }
    for (i, (x, z, r)) in [
        (-18., 19., 5.),
        (22., -20., 6.),
        (-34., -12., 4.),
        (34., 14., 4.6),
    ]
    .into_iter()
    .enumerate()
    {
        let pool: Vec<Vec2> = shore([r, 0.7 * r], 9 * i)
            .iter()
            .map(|p| *p + Vec2::new(x, z))
            .collect();
        s.polygon([92, 66, 48], &pool, 0.4, LOW + 0.09);
    }
    // Plants with a jug for a mouth. They like flies. I'm not stopping.
    for i in 0..s.steps(40, 16, 0) {
        let p = Vec2::new(-30. + 60. * odd(i + 200), -20. + 40. * odd(i + 300));
        if (p / Vec2::new(12., 9.)).length() < 1. {
            continue;
        }
        let c = [[196, 70, 62], [150, 168, 70]][i % 2];
        s.post(
            c,
            p,
            &[(0.07, LOW - 0.05), (0.2, LOW + 0.6), (0.26, LOW + 0.8)],
            5,
        );
    }
    match phase {
        "stuck" => {
            plane(s);
            folk(s, &[(-9., 6.), (-10., 7.6), (-8., 8.), (-11., 5.4)], LOW);
        }
        "alone" => {
            plane(s);
            for (x, z) in [(3., 3.), (-2., -2.6), (6., -3.)] {
                s.boulder([110, 124, 70], Vec2::new(x, z), LOW, 0.8);
            }
        }
        "before" => {}
        _ => {
            // Where the wheels were. It's still a bit soft.
            for z in [-1.6, 1.6] {
                s.block([84, 70, 54], [-3., z, 13., 0.6], 0.4, LOW + 0.07);
            }
            s.block([84, 70, 54], [4.6, 0., 2.6, 2.2], 0.4, LOW + 0.08);
        }
    }
}

/// Rock that's been rained on underneath, so it's wider at the top.
fn mushroom(s: &mut Site, p: Vec2, r: f32, i: usize) {
    let h = 0.7 * r + 1.6 * odd(i + 60);
    s.post(
        tone(ROCK, 12 * (i as i32 % 3) - 12),
        p,
        &[
            (0.9 * r, 0.),
            (0.6 * r, LOW + 0.4 * h),
            (r, LOW + 0.7 * h),
            (0.8 * r, LOW + h),
        ],
        s.steps(9, 7, 5),
    );
}

/// The Flamingo, with its nose in the mud. The nose is `+x`.
fn plane(s: &mut Site) {
    let nose = Vec3::new(5., 1.1, 0.);
    let tail = Vec3::new(-6., 3.4, 0.);
    let on = |t: f32, up: f32| tail.lerp(nose, t) + Vec3::Y * up;
    s.beam(TIN, on(0.42, 0.), on(0.94, 0.), 0.82);
    s.beam(TIN, on(0.2, 0.), on(0.45, 0.), 0.62);
    s.beam(TIN, on(0., 0.1), on(0.24, 0.02), 0.36);
    s.beam([74, 74, 78], on(0.93, 0.), on(1.03, 0.), 0.6);
    // The propeller stopped before anything else did.
    let hub = on(1.05, 0.);
    s.rod(
        OAK,
        hub - Vec3::new(0., 0.4, 1.3),
        hub + Vec3::new(0., 1.3, 1.),
        0.09,
    );
    let up = on(0.7, 1.);
    let wing = |z: f32, x: f32| up + Vec3::new(x, -0.19 * x, z);
    for side in [-1., 1.] {
        let ring = [
            wing(0., 1.2),
            wing(7.6 * side, 0.9),
            wing(7.6 * side, -0.9),
            wing(0., -1.2),
        ];
        slab(s, TIN, &ring, 0.24);
        s.rod(TIN, wing(3.8 * side, 0.), on(0.72, -0.6), 0.06);
        let (t, l) = (on(0.03, 0.2), 2.4 * side);
        slab(
            s,
            TIN,
            &[
                t + Vec3::X * 0.7,
                t + Vec3::new(0.3, 0., l),
                t + Vec3::new(-0.5, 0., l),
                t - Vec3::X * 0.6,
            ],
            0.12,
        );
        s.post(
            [52, 50, 50],
            Vec2::new(2.2, 1.5 * side),
            &[(0.5, LOW - 0.1), (0.5, LOW + 0.3)],
            8,
        );
        s.rod(
            TIN,
            on(0.72, -0.5),
            Vec3::new(2.2, LOW + 0.3, 1.5 * side),
            0.06,
        );
        for t in [0.52, 0.62, 0.72] {
            pane(
                s,
                PANE,
                on(t, 0.05) + Vec3::Z * 0.83 * side,
                Vec2::Y * side,
                [0.7, 0.5],
            );
        }
    }
    let fin = on(0.02, 0.2);
    s.placed(Vec2::new(fin.x, 0.), 0., |s| {
        s.taper(TIN, [0., 0., 1.5, 0.14], fin.y, fin.y + 1.7, [0.7, 0.1]);
    });
    // `ALL OK`, and an arrow, on the wing. There wasn't room for the rest.
    if s.near() {
        slab(
            s,
            [178, 62, 50],
            &[
                wing(2.6, 0.5) + Vec3::Y * 0.16,
                wing(6., 0.4) + Vec3::Y * 0.16,
                wing(6., -0.2) + Vec3::Y * 0.16,
                wing(2.6, -0.2) + Vec3::Y * 0.16,
            ],
            0.05,
        );
    }
}

/// A flat thing with four corners and two sides.
fn slab(s: &mut Site, c: Colour, ring: &[Vec3; 4], thick: f32) {
    let up = 0.5 * thick * Vec3::Y;
    let mid = ring.iter().sum::<Vec3>() / 4.;
    let part = s.m.part(c);
    face(part, &ring.map(|p| p + up), Vec3::Y);
    face(part, &ring.map(|p| p - up), Vec3::NEG_Y);
    for i in 0..4 {
        let [a, b] = [ring[i], ring[(i + 1) % 4]];
        face(part, &[a - up, b - up, b + up, a + up], 0.5 * (a + b) - mid);
    }
    let lo = ring.iter().fold(Vec3::MAX, |m, p| m.min(*p));
    let hi = ring.iter().fold(Vec3::MIN, |m, p| m.max(*p));
    s.m.collide(0.5 * (lo + hi), hi - lo + 2. * up);
}
