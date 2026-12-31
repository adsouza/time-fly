//! Nuorilang, in Jiuzhaigou. A long shelf of stone that the water made itself, so it'd have something to
//! jump off. `+z` is where it lands, and where you stand.
use super::*;

const TUFA: Colour = [188, 172, 130];
const POOL: Colour = [66, 148, 150];
const HIGH: f32 = 24.5;
const HALF: f32 = 135.;

pub(super) fn curtain(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    s.block([112, 136, 92], [0., 44., 2. * HALF + 40., 60.], 0., LOW);
    s.block(TUFA, [0., -34., 2. * HALF + 40., 68.], -2., HIGH - 2.);
    s.block(
        POOL,
        [0., -38., 2. * HALF + 20., 56.],
        HIGH - 2.1,
        HIGH - 1.3,
    );
    let n = s.steps(27, 18, 9);
    let step = 2. * HALF / n as f32;
    for i in 0..n {
        let x = -HALF + step * (i as f32 + 0.5);
        let z = 2.4 * (0.05 * x).sin() + 3. * odd(i);
        let h = HIGH - 0.6 - 1.4 * odd(i + 40);
        // Lips and bulges, all furry with moss.
        s.taper(
            tone(TUFA, 8 * (i as i32 % 3) - 8),
            [x, z - 5., step + 1., 14.],
            -1.,
            h,
            [step + 0.6, 8.],
        );
        let island = i % 4 == 2;
        if island {
            for k in 0..3 {
                s.boulder(
                    tone(LEAF, 10 * k - 8),
                    Vec2::new(x - 2.6 + 2.6 * k as f32, z - 5.),
                    HIGH + 1.4 + odd(i + k as usize),
                    2.6 + 1.6 * odd(i + 9 * k as usize),
                );
            }
        } else {
            s.waterfall(crate::world::falls::Fall {
                lip: Vec3::new(x, h + 0.1, z + 1.6),
                out: Vec2::Y,
                wide: 0.86 * step,
                drop: h - 2.,
                throw: 3. + 2. * odd(i + 80),
            });
        }
    }
    s.block(POOL, [0., 15., 2. * HALF, 13.], 0.1, LOW + 0.03);
    for i in 0..s.steps(76, 40, 16) {
        let back = i % 3 != 0;
        let x = -148. + 296. * odd(i + 200);
        let z = if back {
            -66. + 12. * odd(i + 300)
        } else {
            52. + 20. * odd(i + 300)
        };
        let h = 10. + 9. * odd(i + 400);
        let y = if back { HIGH - 2.4 } else { 0.4 };
        let c = [[72, 100, 68], [84, 112, 70], [206, 150, 62], [190, 96, 58]][i % 4];
        s.post(
            c,
            Vec2::new(x, z),
            &[
                (0.2, y),
                (0.2, y + 0.2 * h),
                (0.2 * h, y + 0.26 * h),
                (0., y + h),
            ],
            s.steps(7, 6, 4),
        );
    }
    match phase {
        "mill" => {
            // Prayer wheels that the water turns, so it's praying all night when nobody's up.
            for x in [-52., -38., 44.] {
                s.placed(Vec2::new(x, 26.), 0., |s| {
                    s.block(PLANK, [0., 0., 6., 5.], 0.3, 4.);
                    s.gable(BARK, [0., 0., 8., 7.], 3.9, 1.8);
                    s.beam(RED, Vec3::new(0., 1., 2.8), Vec3::new(0., 3., 2.8), 0.6);
                });
            }
            for x in [-20., -14., -8., 6., 12.] {
                s.rod(BARK, Vec3::new(x, 0.3, 38.), Vec3::new(x, 8., 38.), 0.09);
                let c = [
                    [62, 104, 168],
                    [236, 232, 220],
                    [196, 62, 52],
                    [82, 142, 82],
                    [232, 190, 72],
                ][(x as i32 + 20) as usize % 5];
                s.block(c, [x + 0.5, 38., 0.9, 0.06], 2.4, 7.8);
            }
            folk(s, &[(-44., 32.), (-30., 36.), (-28., 35.)], LOW);
        }
        "mended" => {
            planks(
                s,
                &[
                    (-110., 1.6, 30.),
                    (-60., 1.6, 27.),
                    (0., 1.6, 29.),
                    (60., 1.6, 26.),
                    (112., 1.6, 31.),
                ]
                .map(|(x, y, z)| Vec3::new(x, y, z)),
                3.,
            );
            s.block(PLANK, [0., 34., 22., 10.], 0.4, 1.6);
            let all: Vec<(f32, f32)> = (0..13)
                .map(|i| (-9. + 1.5 * i as f32, 31. + 6. * odd(i)))
                .collect();
            folk(s, &all, 1.6);
            folk(s, &[(-60., 27.), (-32., 28.), (44., 27.)], 1.7);
        }
        _ => {}
    }
}
