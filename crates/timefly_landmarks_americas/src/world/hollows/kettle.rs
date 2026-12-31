//! The North Mound at Rabbitkettle: a hot spring that's been making its own hill for ten thousand years, at
//! the rate of you'd never notice.
use super::*;

const TUFA: Colour = [222, 206, 170];
const RUST: Colour = [200, 158, 108];
const POOL: Colour = [92, 168, 178];
const SPRUCE: Colour = [62, 92, 70];
const HIGH: f32 = 20.;

pub(super) fn mound(s: &mut Site) {
    let phase = s.phase.unwrap_or("barefoot");
    let young = phase == "young";
    let [high, half] = if young { [7., 22.] } else { [HIGH, 35.] };
    s.polygon(TURF, &shore([74., 66.], 3), 0., LOW);
    let n = if young {
        s.steps(8, 6, 4)
    } else {
        s.steps(22, 14, 7)
    };
    let lobes = s.steps(40, 26, 14);
    let ring = |k: f32, seed: usize| -> Vec<Vec2> {
        (0..lobes)
            .map(|i| {
                let a = TAU * (i as f32 + 0.37) / lobes as f32;
                // Every step has a frilly edge, like a pie.
                let frill = 1. + 0.05 * odd(i * 3 + seed) + 0.03 * (5. * a + seed as f32).sin();
                k * frill * Vec2::from_angle(a)
            })
            .collect()
    };
    for i in 0..n {
        let t = i as f32 / n as f32;
        let r = half * (1. - 0.72 * t.powf(0.8));
        let [lo, hi] = [t, t + 1. / n as f32].map(|t| LOW + (high - LOW) * t);
        let c = if i.is_multiple_of(3) {
            RUST
        } else {
            tone(TUFA, 6 * (i as i32 % 2))
        };
        s.polygon(c, &ring(r, 7 * i), lo - 0.4, hi);
        // Water standing on the step, a finger deep.
        if i % 4 == 1 && s.near() {
            for k in 0..5 {
                let a = 1.3 * k as f32 + i as f32;
                let q = (r - 0.4 * half / n as f32 - 0.3) * Vec2::from_angle(a);
                s.post(POOL, 0.985 * q, &[(0.8, hi - 0.1), (0.8, hi + 0.04)], 9);
            }
        }
    }
    let r = 0.2 * half;
    s.post(
        POOL,
        Vec2::ZERO,
        &[(r, high - 0.3), (r, high + 0.06)],
        s.steps(20, 14, 9),
    );
    {
        for i in if s.near() { 0..7 } else { 6..7 } {
            let t = i as f32 / 7.;
            s.boulder(
                [226, 232, 230],
                Vec2::new(0.8 * odd(i) - 0.4 + 3. * t, 1.6 * odd(i + 9) - 0.8),
                high + 0.5 + 6. * t,
                0.3 + 0.7 * t,
            );
        }
    }
    for i in 0..s.steps(70, 40, 14) {
        let v = Vec2::from_angle(TAU * odd(i + 100));
        let p = (44. + 24. * odd(i + 200)) * v;
        if p.x > 30. && p.y.abs() < 9. {
            continue;
        }
        let h = 7. + 7. * odd(i + 300);
        s.post(
            tone(SPRUCE, 9 * (i as i32 % 3) - 9),
            p,
            &[
                (0.14, 0.3),
                (0.14, 0.14 * h),
                (0.15 * h, 0.16 * h),
                (0.09 * h, 0.55 * h),
                (0., h),
            ],
            s.steps(7, 6, 4),
        );
    }
    match phase {
        "young" => folk(s, &[(28., 2.), (30., -1.)], LOW),
        "tobacco" => {
            folk(s, &[(38., 2.), (40., 0.), (42., 3.)], LOW);
            s.placed(Vec2::new(50., -6.), 0.4, |s| {
                s.post(
                    [190, 160, 122],
                    Vec2::ZERO,
                    &[(2.2, LOW - 0.1), (0.1, 4.2)],
                    8,
                );
            });
        }
        _ => {
            // Everybody's boots, in a row. The people are up there with bare feet.
            for i in 0..5 {
                for z in [0., 0.24] {
                    s.block(
                        [112, 78, 54],
                        [39., -2. + 0.8 * i as f32 + z, 0.36, 0.15],
                        LOW,
                        LOW + 0.36,
                    );
                }
            }
            s.strip(
                [172, 142, 106],
                [Vec2::new(68., 0.), Vec2::new(37., 0.)],
                [LOW - 0.1, LOW + 0.05],
                1.4,
            );
            folk(
                s,
                &[
                    (1.8 + r, 0.8),
                    (1.4 + r, -1.2),
                    (r + 0.9, 2.6),
                    (r + 0.8, -2.8),
                ],
                high - 0.8,
            );
        }
    }
}
