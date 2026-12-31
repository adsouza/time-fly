//! Cristo Obrero at Atlántida. The walls wobble, and that's why they stay up. `-x` is the front.
use super::*;

const WARM: Colour = [188, 108, 76];

/// How far out the long wall is, `y` of the way up. It's straight at the bottom and it wobbles at the top.
fn bend(x: f32, y: f32) -> f32 {
    8.2 + 1.5 * y * (TAU * x / 6.).sin()
}

pub(super) fn church(s: &mut Site) {
    s.block(PAVING, [-24., 2., 14., 26.], 0., 0.63);
    let n = s.steps(60, 30, 15);
    let high = 7.2;
    let at = |i: usize, y: f32, side: f32| {
        let x = -16. + 32. * i as f32 / n as f32;
        Vec3::new(x, high * y, side * bend(x, y))
    };
    for side in [-1., 1.] {
        let out = Vec3::new(0., 0.1, side);
        for i in 0..n {
            for k in 0..3 {
                let [lo, hi] = [k as f32 / 3., (k + 1) as f32 / 3.];
                let q = [
                    at(i, lo, side),
                    at(i + 1, lo, side),
                    at(i + 1, hi, side),
                    at(i, hi, side),
                ];
                face(s.m.part(WARM), &q, out);
                face(
                    s.m.part(tone(WARM, -12)),
                    &q.map(|p| p - 0.3 * side * Vec3::Z),
                    -out,
                );
            }
        }
        for i in 0..8 {
            let x = -14. + 4. * i as f32;
            s.m.collide(
                Vec3::new(x, 0.5 * high, 8.4 * side),
                Vec3::new(4., high, 1.4),
            );
            // Small windows, with coloured glass.
            let c = [[214, 160, 60], [70, 128, 164], [186, 70, 58]][i % 3];
            pane(
                s,
                c,
                Vec3::new(x, 4.4, side * (bend(x, 0.62) + 0.16)),
                Vec2::new(0., side),
                [0.5, 0.7],
            );
        }
    }
    roof(s, n, high);
    // Both ends are flat.
    s.block(WARM, [15.8, 0., 0.5, 16.4], 0., high + 0.8);
    let f = -15.8;
    s.block(WARM, [f, 0., 0.5, 16.4], 0., 3.4);
    s.block(tone(WARM, -14), [f, 0., 1., 16.6], 3.3, 3.7);
    for i in 0..9 {
        s.block(WARM, [f, -7.6 + 1.9 * i as f32, 0.7, 0.24], 3.6, high + 0.6);
    }
    s.block([222, 180, 112], [f + 0.2, 0., 0.12, 15.4], 3.6, high + 0.5);
    pane(
        s,
        DARK,
        Vec3::new(f - 0.27, 0.4, 0.),
        Vec2::NEG_X,
        [4., 2.6],
    );
    // The way down to the place under the ground where they do the babies.
    let p = Vec2::new(-24., -8.);
    s.polygon(
        WARM,
        &[
            p + Vec2::new(-2.4, -1.6),
            p + Vec2::new(-2.4, 1.6),
            p + Vec2::new(3., 0.),
        ],
        0.,
        2.8,
    );
    pane(
        s,
        DARK,
        Vec3::new(p.x - 2.43, 0.64, p.y),
        Vec2::NEG_X,
        [1.6, 1.9],
    );
    s.post(
        PAVING,
        p + Vec2::new(5., 4.),
        &[(1.4, 0.6), (1.4, 1.), (1.1, 1.), (0., 1.05)],
        12,
    );
    tower(s, Vec2::new(-9., 16.7));
    let tall = if s.phase == Some("now") { 12. } else { 5. };
    for (x, z) in [
        (-4., -16.),
        (8., -17.),
        (20., -12.),
        (22., 10.),
        (10., 18.),
        (-32., -14.),
    ] {
        s.tree(Vec2::new(x, z), 0., tall);
    }
    folk(
        s,
        &[(-22., 1.), (-23., 2.), (-26., 6.), (-20., -3.), (-28., 9.)],
        0.63,
    );
}

fn roof(s: &mut Site, n: usize, high: f32) {
    let m = s.steps(12, 8, 6);
    let at = |i: usize, k: usize| {
        let x = -16.4 + 32.8 * i as f32 / n as f32;
        let t = 2. * k as f32 / m as f32 - 1.;
        let rise = 0.5 + 0.45 * (TAU * x / 6.).sin();
        Vec3::new(x, high + 0.1 + rise * (1. - t * t), t * (bend(x, 1.) + 0.4))
    };
    for i in 0..n {
        for k in 0..m {
            let q = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            face(s.m.part(tone(WARM, 12)), &q, Vec3::Y);
            face(
                s.m.part(tone(WARM, -12)),
                &q.map(|p| p - 0.14 * Vec3::Y),
                Vec3::NEG_Y,
            );
        }
    }
    s.m.collide(Vec3::new(0., high + 0.4, 0.), Vec3::new(32., 1., 18.));
}

/// It's round and it's mostly gaps. The stairs stick out of the wall and don't hold on to anything else.
fn tower(s: &mut Site, p: Vec2) {
    let n = 16;
    let r = 1.55;
    for i in 0..n {
        let v = Vec2::from_angle(TAU * i as f32 / n as f32);
        s.block(WARM, [p.x + r * v.x, p.y + r * v.y, 0.26, 0.26], 0., 14.6);
    }
    for k in 0..s.steps(15, 8, 6) {
        let y = 14.6 * k as f32 / s.steps(15, 8, 6) as f32;
        s.post(WARM, p, &[(r + 0.17, y), (r + 0.17, y + 0.42)], n);
    }
    s.post(WARM, p, &[(r + 0.2, 14.2), (r + 0.2, 15.), (0., 15.02)], n);
    if s.near() {
        for k in 0..44 {
            let v = Vec2::from_angle(0.42 * k as f32);
            s.beam(
                tone(WARM, -20),
                point(p + 0.3 * v, 0.4 + 0.31 * k as f32),
                point(p + 1.4 * v, 0.4 + 0.31 * k as f32),
                0.09,
            );
        }
    }
    cross(s, p, 14.9, 1.6);
}
