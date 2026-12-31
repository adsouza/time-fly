//! The Stone Forest at Shilin. It's a forest with no leaves and it never needs watering.
use super::*;

const GREY: Colour = [142, 142, 138];
/// Where the ground's open, for dancing.
const YARD: Vec2 = Vec2::new(-18., 44.);

pub(super) fn forest(s: &mut Site) {
    let phase = s.phase.unwrap_or("pavilion");
    s.block([112, 134, 82], [0., 0., 190., 150.], 0., LOW);
    let [nx, nz] = [s.steps(20, 13, 8), s.steps(16, 11, 7)];
    let [dx, dz] = [176. / nx as f32, 138. / nz as f32];
    for i in 0..nx {
        for k in 0..nz {
            let q = 37 * i + k;
            let p = Vec2::new(
                -88. + dx * (i as f32 + 0.15 + 0.7 * odd(q)),
                -69. + dz * (k as f32 + 0.15 + 0.7 * odd(q + 700)),
            );
            let path = (p.y - 26. * (0.045 * p.x).sin()).abs() < 5.;
            if path || p.distance(YARD) < 24. || p.length() < 9. {
                continue;
            }
            blade(s, p, 0.44 * dx.min(dz), 13. + 19. * odd(q + 1400), q);
        }
    }
    for i in 0..s.steps(24, 14, 6) {
        let p = Vec2::new(-84. + 168. * odd(i + 60), -66. + 132. * odd(i + 160));
        if p.distance(YARD) > 24. && p.length() > 12. {
            s.tree(p, 0.3, 7. + 5. * odd(i + 260));
        }
    }
    match phase {
        "sani" => dance(s),
        "pavilion" => {
            dance(s);
            // A little roof on the tallest stone, for looking at the other stones.
            blade(s, Vec2::ZERO, 6.4, 34., 5);
            s.post(GREY, Vec2::ZERO, &[(7., 0.), (5., 30.), (4.6, 33.)], 9);
            for i in 0..6 {
                let v = 3.2 * Vec2::from_angle(TAU * i as f32 / 6.);
                s.post(RED, v, &[(0.2, 32.8), (0.2, 36.2)], 6);
            }
            s.swept_roof(
                [176, 132, 62],
                Vec2::ZERO,
                Vec2::splat(4.7),
                0.1,
                [36.1, 3.],
            );
            s.climb(
                tone(GREY, 14),
                Vec3::new(16., 0.5, 8.),
                Vec3::new(4., 33., 2.),
                1.6,
                0.,
            );
            folk(s, &[(1.4, 1.), (-1.2, 1.6), (0.4, -1.4)], 33.);
        }
        _ => {}
    }
}

/// One stone, with grooves the rain made, and a top it made as well.
fn blade(s: &mut Site, p: Vec2, r: f32, h: f32, q: usize) {
    let c = tone(GREY, 9 * (q as i32 % 4) - 15);
    let turn = 0.5 * odd(q + 20);
    s.placed(p, turn, |s| {
        let [a, b] = [r * (1.1 + 0.8 * odd(q + 5)), r * (0.8 + 0.6 * odd(q + 6))];
        s.taper(
            c,
            [0., 0., 2. * a, 2. * b],
            0.,
            0.66 * h,
            [1.5 * a, 1.5 * b],
        );
        s.taper(
            tone(c, 8),
            [-0.3 * a, 0., 0.9 * a, 1.2 * b],
            0.64 * h,
            h,
            [0.2 * a, 0.4 * b],
        );
        s.taper(
            c,
            [0.4 * a, 0.1 * b, 0.7 * a, b],
            0.64 * h,
            0.88 * h,
            [0.14 * a, 0.3 * b],
        );
    });
}

/// The torch festival. The Sani come and dance, and the stones stand round the edge like shy uncles.
fn dance(s: &mut Site) {
    let ring: Vec<(f32, f32)> = (0..16)
        .map(|i| {
            let v = YARD + 9. * Vec2::from_angle(TAU * i as f32 / 16.);
            (v.x, v.y)
        })
        .collect();
    folk(s, &ring, LOW);
    s.post([112, 82, 60], YARD, &[(1.8, LOW - 0.1), (0.4, 2.6)], 7);
    s.post([244, 150, 60], YARD, &[(1.2, 1.4), (1., 2.6), (0., 5.4)], 7);
    s.post([252, 206, 98], YARD, &[(0.7, 1.4), (0.6, 3.), (0., 4.6)], 6);
}
