//! Talampaya. Two red walls a hundred and forty metres high with a dry river between them, and a very good
//! echo. `+x` is up the canyon.
use super::*;

const RED: Colour = [186, 92, 64];
const SAND: Colour = [214, 168, 128];
const HALF: f32 = 210.;

pub(super) fn canyon(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    s.block(SAND, [0., 0., 2. * HALF, 126.], 0., LOW);
    wall(s, -1.);
    wall(s, 1.);
    // The Monk, who stands by himself where the canyon opens.
    let p = Vec2::new(-168., 4.);
    s.post(
        RED,
        p,
        &[
            (9., -1.),
            (6.4, 12.),
            (7., 26.),
            (4.8, 38.),
            (3., 43.),
            (3.8, 47.),
            (2.4, 52.),
            (0., 53.),
        ],
        s.steps(10, 8, 6),
    );
    for i in 0..s.steps(26, 14, 6) {
        let p = Vec2::new(-150. + 340. * odd(i + 7), -26. + 52. * odd(i + 70));
        if p.y.abs() < 9. {
            continue;
        }
        s.boulder([128, 136, 84], p, LOW + 0.5, 1.4 + 1.6 * odd(i + 90));
    }
    match phase {
        "carvers" => {
            for i in 0..5 {
                let q = Vec2::new(-116. + 7. * i as f32, 22. + 3. * odd(i));
                s.boulder(tone(RED, -20), q, 1.4, 2.6);
            }
            folk(
                s,
                &[(-116., 17.), (-108., 18.), (-101., 17.6), (-96., 14.)],
                LOW,
            );
        }
        "guanacos" => herd(s, 7),
        _ => {
            herd(s, 4);
            for (i, x) in [-60., -52., -44., 14.].into_iter().enumerate() {
                bicycle(s, Vec2::new(x, -3. + 1.6 * odd(i)));
            }
            folk(s, &[(60., 24.), (62., 25.), (64., 24.4)], LOW);
        }
    }
    // Condors. They don't flap, they just know.
    {
        for i in 0..3 {
            let a = 2.1 * i as f32;
            let c = Vec3::new(-20. + 34. * a.cos(), 172. + 9. * i as f32, 30. * a.sin());
            let along = Vec3::new(-a.sin(), 0.12, a.cos());
            let part = s.m.part(DARK);
            let w = 1.6 * along;
            let v = 0.5 * Vec3::new(a.cos(), 0.1, a.sin());
            face(
                part,
                &[c - w - 0.2 * v, c - v, c + w - 0.2 * v, c + v],
                Vec3::Y,
            );
            face(
                part,
                &[c - w - 0.2 * v, c + v, c + w - 0.2 * v, c - v],
                Vec3::NEG_Y,
            );
        }
    }
}

/// One side: a row of buttresses, with the grooves the water made, in layers.
fn wall(s: &mut Site, side: f32) {
    let n = s.steps(26, 18, 10);
    let step = 2. * HALF / n as f32;
    let front = |i: usize| {
        let x = -HALF + step * i as f32;
        side * (40. + 7. * (0.021 * x + side).sin() + 9. * odd(i + if side > 0. { 200 } else { 0 }))
    };
    for i in 0..n {
        let x = -HALF + step * (i as f32 + 0.5);
        let z = front(i);
        let h = 128. + 15. * odd(i + 60);
        let deep = 62. - z.abs() + 14.;
        let mid = z + side * 0.5 * deep;
        let c = 9 * (i as i32 % 3) - 9;
        for (lo, hi, by, back) in [
            (0., 0.3, -12, 0.),
            (0.3, 0.62, 4, 0.8),
            (0.62, 0.86, -4, 0.2),
            (0.86, 1., 12, 1.6),
        ] {
            s.block(
                tone(RED, c + by),
                [x, mid + side * 0.5 * back, step + 0.4, deep - back],
                lo * h,
                hi * h + if hi < 1. { 0.2 } else { 0. },
            );
        }
        // The rounded front of it, like an organ.
        let r = 0.3 * step;
        for k in [-0.5, 0.5] {
            s.post(
                tone(RED, c + 8),
                Vec2::new(x + 0.5 * k * step, z),
                &[
                    (r + 0.8, -1.),
                    (r, 0.3 * h),
                    (0.92 * r, 0.8 * h),
                    (0.5 * r, 0.93 * h),
                    (0., 0.95 * h),
                ],
                s.steps(8, 6, 5),
            );
        }
    }
}

fn herd(s: &mut Site, n: usize) {
    for i in 0..n {
        let p = Vec2::new(70. + 44. * odd(i + 3), -18. + 26. * odd(i + 33));
        s.placed(p, 6. * odd(i + 63), |s| {
            let c = [188, 140, 92];
            for (x, z) in [(-0.5, -0.18), (0.5, -0.18), (0.5, 0.18), (-0.5, 0.18)] {
                s.block(c, [x, z, 0.12, 0.12], LOW - 0.1, LOW + 0.9);
            }
            let y = LOW + 1.1;
            s.beam(c, Vec3::new(-0.6, y, 0.), Vec3::new(0.6, y, 0.), 0.28);
            s.rod(
                c,
                Vec3::new(0.55, y, 0.),
                Vec3::new(0.85, y + 0.75, 0.),
                0.1,
            );
            s.beam(
                [120, 108, 98],
                Vec3::new(0.8, y + 0.78, 0.),
                Vec3::new(1.15, y + 0.72, 0.),
                0.1,
            );
        });
    }
}

fn bicycle(s: &mut Site, p: Vec2) {
    s.placed(p, 0., |s| {
        for x in [-0.55, 0.55] {
            s.beam(
                DARK,
                Vec3::new(x, LOW + 0.35, -0.03),
                Vec3::new(x, LOW + 0.35, 0.03),
                0.35,
            );
        }
        let c = [62, 122, 168];
        s.rod(
            c,
            Vec3::new(-0.55, LOW + 0.4, 0.),
            Vec3::new(0.4, LOW + 0.95, 0.),
            0.04,
        );
        s.rod(
            c,
            Vec3::new(0.55, LOW + 0.4, 0.),
            Vec3::new(0.4, LOW + 1.05, 0.),
            0.04,
        );
        folk(s, &[(-0.2, 0.)], LOW + 0.35);
    });
}
