//! The Bungle Bungles: beehives in stripes, orange and grey, and nobody home.
use super::*;

const ORANGE: Colour = [206, 122, 70];
const GREY: Colour = [104, 92, 86];
const SPINIFEX: Colour = [176, 164, 96];

pub(super) fn domes(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    s.block([204, 160, 112], [0., 0., 470., 380.], 0., LOW);
    let mut n = 0;
    for i in 0..7 {
        for k in 0..6 {
            let q = i * 6 + k;
            let p = Vec2::new(
                -205. + 68. * i as f32 + 24. * (odd(q) - 0.5) + 30. * (k % 2) as f32,
                -160. + 63. * k as f32 + 20. * (odd(q + 50) - 0.5),
            );
            // A sandy way up the middle, for walking along and saying oh.
            if (p.y - 0.12 * p.x - 14.).abs() < 38. {
                continue;
            }
            let near = 1. - (p.length() / 330.).min(1.);
            dome(
                s,
                p,
                22. + 11. * odd(q + 90),
                42. + 74. * near + 22. * odd(q + 130),
                q,
            );
            n += 1;
        }
    }
    debug_assert!(n > 20);
    for i in 0..s.steps(70, 34, 12) {
        let x = -225. + 450. * odd(i + 200);
        let p = Vec2::new(x, 0.12 * x + 14. + 30. * (odd(i + 260) - 0.5));
        s.boulder(SPINIFEX, p, LOW, 0.9 + 0.9 * odd(i + 300));
    }
    if phase == "park" {
        folk(
            s,
            &[(-120., 2.), (-118., 4.), (-60., 8.), (-58., 6.), (20., 17.)],
            LOW,
        );
        helicopter(s, Vec3::new(-150., 128., 40.));
    } else {
        folk(s, &[(-90., 4.), (-87., 5.), (-84., 3.)], LOW);
    }
}

fn dome(s: &mut Site, p: Vec2, r: f32, h: f32, seed: usize) {
    let bands = s.steps(13, 9, 5);
    let n = s.steps(14, 10, 7);
    let at = |t: f32| {
        // Straight at the bottom and round at the top, with each layer a bit fatter than the gap under it.
        let k = (1. - t.powf(2.6)).max(0.).sqrt();
        (r * (0.1 + 0.9 * k) * if t >= 1. { 0.6 } else { 1. }, h * t)
    };
    for b in 0..bands {
        let [a, c] = [b, b + 1].map(|i| i as f32 / bands as f32);
        let [(ra, ya), (rc, yc)] = [at(a), at(c)];
        let out = if (b + seed).is_multiple_of(2) {
            1.03
        } else {
            0.97
        };
        let end = if b + 1 == bands { 0. } else { out * rc };
        s.post(
            if (b + seed).is_multiple_of(2) {
                tone(ORANGE, 6 * (seed as i32 % 3) - 6)
            } else {
                GREY
            },
            p,
            &[
                (out * ra, ya),
                (out * 0.5 * (ra + rc) * 1.02, 0.5 * (ya + yc)),
                (end, yc),
            ],
            n,
        );
    }
}

/// A helicopter with its doors off, so that you can lean out and be sorry.
fn helicopter(s: &mut Site, at: Vec3) {
    let c = [206, 62, 52];
    s.beam(c, at - Vec3::X * 1.1, at + Vec3::X * 1.1, 1.);
    s.beam(c, at - Vec3::X * 6., at - Vec3::X * 1., 0.24);
    s.rod(
        c,
        at + Vec3::new(-6., -0.4, 0.),
        at + Vec3::new(-6.4, 1.3, 0.),
        0.2,
    );
    s.rod(DARK, at + Vec3::Y, at + Vec3::Y * 1.8, 0.12);
    for v in [Vec3::X, Vec3::Z] {
        s.rod(
            [92, 92, 94],
            at + Vec3::Y * 1.8 - 4.8 * v,
            at + Vec3::Y * 1.8 + 4.8 * v,
            0.09,
        );
    }
    for z in [-1.1, 1.1] {
        s.rod(
            DARK,
            at + Vec3::new(-1.6, -1.7, z),
            at + Vec3::new(1.9, -1.7, z),
            0.08,
        );
        s.rod(
            DARK,
            at + Vec3::new(0., -0.8, 0.6 * z),
            at + Vec3::new(0., -1.7, z),
            0.07,
        );
    }
}
