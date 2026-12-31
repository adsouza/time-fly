//! The Big Tree at Victoria Falls. It isn't very tall. It's just very, very wide.
use super::*;

const BARK: Colour = [150, 128, 112];

pub(super) fn tree(s: &mut Site) {
    let phase = s.phase.unwrap_or("fence");
    let k = match phase {
        "young" => 0.42,
        "grown" => 0.86,
        _ => 1.,
    };
    s.block([164, 146, 96], [0., 0., 56., 56.], 0., LOW);
    trunk(s, k);
    match phase {
        "young" => {
            for (x, z) in [(-14., 6.), (12., -10.), (16., 13.)] {
                bush(s, Vec2::new(x, z), 1.6);
            }
        }
        "grown" => {
            elephant(s, Vec2::new(-9.5, 5.), 0.5, 1.);
            elephant(s, Vec2::new(-17., 10.), 0.2, 0.9);
            elephant(s, Vec2::new(-20., 5.), 0.3, 0.55);
        }
        "camp" => {
            wagon(s, Vec2::new(-14., -10.), 0.4);
            for (x, z) in [(-16., 6.), (-10., 14.)] {
                s.ridged(LIME, [x, z, 5., 3.6], LOW, 2.6);
            }
            s.post(
                [226, 120, 54],
                Vec2::new(-13., 0.5),
                &[(0.6, LOW), (0., 1.9)],
                5,
            );
            folk(
                s,
                &[(-11., 1.5), (-15., 2.), (-14., -1.5), (-4.6, 1.), (9., 12.)],
                LOW,
            );
        }
        _ => {
            let n = 22;
            for i in 0..n {
                let on = |i: usize| 13. * Vec2::from_angle(TAU * i as f32 / n as f32);
                let [a, b] = [on(i), on(i + 1)];
                s.rod(OAK, point(a, 0.3), point(a, 2.1), 0.11);
                for y in [1., 1.4, 1.8] {
                    s.rod([172, 172, 168], point(a, y), point(b, y), 0.03);
                }
            }
            s.block([128, 92, 62], [-15., 2., 0.3, 2.2], 1.3, 2.4);
            for z in [1.2, 2.8] {
                s.block(OAK, [-15., z, 0.2, 0.2], 0.3, 1.4);
            }
            folk(s, &[(-17., 1.), (-17.4, 3.), (-18., -2.), (4., 17.)], LOW);
        }
    }
    for (i, (x, z)) in [(-25., -22.), (24., -20.), (22., 24.), (-22., 25.)]
        .into_iter()
        .enumerate()
    {
        bush(s, Vec2::new(x, z), 1.8 + 0.4 * (i % 3) as f32);
    }
}

fn bush(s: &mut Site, p: Vec2, r: f32) {
    s.boulder([122, 134, 78], p, LOW + 0.3 * r, r);
}

/// Several fat stems that grew into each other, and then arms, like roots that went the wrong way.
fn trunk(s: &mut Site, k: f32) {
    let n = s.steps(12, 9, 6);
    for i in 0..5 {
        let v = Vec2::from_angle(TAU * i as f32 / 5. + 0.3);
        let r = k * (2.1 + 0.5 * odd(i));
        s.post(
            tone(BARK, 8 * (i as i32 % 3) - 8),
            1.9 * k * v,
            &[
                (1.24 * r, 0.),
                (r, 1.6 * k),
                (0.92 * r, 6. * k),
                (0.66 * r, 9.6 * k),
                (0.3 * r, 11.4 * k),
            ],
            n,
        );
    }
    let arms = 9;
    for i in 0..arms {
        let v = Vec2::from_angle(TAU * i as f32 / arms as f32 + 0.5 * odd(i + 20));
        let far = k * (6.4 + 3.4 * odd(i + 3));
        let high = k * (15.6 + 4.2 * odd(i + 9));
        let [a, b, c] = [
            point(1.7 * k * v, 8.6 * k),
            point(0.62 * far * v, 12.6 * k),
            point(far * v, high),
        ];
        s.beam(BARK, a, b, 0.72 * k);
        s.beam(BARK, b, c, 0.42 * k);
        for q in [-0.7, 0.7] {
            let w = Vec2::from_angle(v.to_angle() + q);
            let tip = b + point(0.4 * far * w, 0.45 * (high - b.y));
            s.rod(BARK, b, tip, 0.2 * k);
            s.boulder(
                tone(LEAF, 10 * (i as i32 % 3)),
                Vec2::new(tip.x, tip.z),
                tip.y,
                1.5 * k,
            );
        }
        s.boulder(tone(LEAF, 14), far * v, high, 2. * k);
    }
    // One goes straight up, so that somebody can say how tall it is.
    s.beam(
        BARK,
        point(Vec2::ZERO, 9. * k),
        point(Vec2::ZERO, 21. * k),
        0.6 * k,
    );
    s.boulder(LEAF, Vec2::ZERO, 21.7 * k, 2.7 * k);
}

/// An elephant with an itch.
fn elephant(s: &mut Site, p: Vec2, turn: f32, k: f32) {
    let c = [128, 122, 118];
    s.placed(p, turn, |s| {
        for (x, z) in [(-1.3, -0.6), (1.2, -0.6), (1.2, 0.6), (-1.3, 0.6)] {
            s.post(
                c,
                k * Vec2::new(x, z),
                &[(0.36 * k, LOW - 0.1), (0.34 * k, LOW + 1.7 * k)],
                6,
            );
        }
        s.beam(
            c,
            Vec3::new(-1.2 * k, LOW + 2.2 * k, 0.),
            Vec3::new(1.2 * k, LOW + 2.4 * k, 0.),
            1. * k,
        );
        s.boulder(c, Vec2::new(2.2 * k, 0.), LOW + 2.4 * k, 0.8 * k);
        s.rod(
            c,
            Vec3::new(2.9 * k, LOW + 2.4 * k, 0.),
            Vec3::new(3.3 * k, LOW + 0.4 * k, 0.),
            0.2 * k,
        );
        for z in [-0.9, 0.9] {
            s.block(
                tone(c, -14),
                [1.9 * k, z * k, 0.8 * k, 0.16 * k],
                LOW + 1.8 * k,
                LOW + 3.1 * k,
            );
        }
    });
}

/// A wagon that came a very long way at the speed of a cow.
fn wagon(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        s.block(OAK, [0., 0., 5., 1.7], 1.3, 2.);
        s.taper(LIME, [0., 0., 4.6, 1.8], 1.9, 3.7, [4.6, 0.8]);
        for (x, r) in [(-1.6, 0.8), (1.6, 0.6)] {
            for z in [-1., 1.] {
                s.medal(OAK, Vec3::new(x, LOW + r, z), Vec2::Y * z, r);
                s.medal(OAK, Vec3::new(x, LOW + r, z), Vec2::NEG_Y * z, r);
            }
        }
        s.rod(OAK, Vec3::new(2.5, 1.4, 0.), Vec3::new(5.4, 0.9, 0.), 0.07);
    });
}
