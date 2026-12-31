//! The Donkey's Ears, on top of Kinabalu. There were two until the earthquake of 2015.
use super::*;

const GRANITE: Colour = [142, 144, 146];
const PALE: Colour = [178, 178, 174];

pub(super) fn peak(s: &mut Site) {
    let phase = s.phase.unwrap_or("broken");
    s.crag(
        &[tone(GRANITE, -12), GRANITE, PALE, tone(PALE, -8)],
        &[
            (ring([118., 96.], 3), -6.),
            (ring([98., 76.], 8), 9.),
            (ring([72., 50.], 13), 22.),
            (ring([46., 27.], 18), 34.),
        ],
        11.,
        0.05,
    );
    // Bare rock in long smooth slabs, since ice sat on this for ages and wouldn't budge.
    for i in 0..s.steps(16, 10, 6) {
        let a = TAU * (i as f32 + 0.3) / 16.;
        let v = Vec2::from_angle(a);
        let p = v * Vec2::new(76., 54.);
        s.placed(p, a, |s| {
            s.taper(
                tone(PALE, 8 * (i as i32 % 3) - 12),
                [0., 0., 34., 15.],
                2.,
                20. + 7. * odd(i),
                [6., 9.],
            );
        });
    }
    ear(s, Vec2::new(-15., 0.), 96., -0.16, 100);
    if phase == "broken" {
        stump(s);
    } else {
        ear(s, Vec2::new(17., 2.), 92., 0.2, 200);
    }
    // Smaller friends along the ridge.
    for (i, (x, z, h)) in [(-42., 5., 52.), (44., -4., 48.), (-60., -8., 38.)]
        .into_iter()
        .enumerate()
    {
        s.placed(Vec2::new(x, z), 0., |s| {
            s.crag(
                &[GRANITE, PALE, GRANITE],
                &[
                    (ring([13., 11.], 40 * i + 5), 10.),
                    (ring([8., 7.], 40 * i + 15), 0.7 * h),
                    (ring([2.4, 2.], 40 * i + 25), h),
                ],
                3.,
                0.06,
            );
        });
    }
    match phase {
        "low" => {
            folk(s, &[(6., 21.), (9., 22.), (3., 22.6)], 30.6);
        }
        "ropes" => {
            rope(s);
            for (i, (x, y)) in [(-22., 52.), (-20.4, 68.)].into_iter().enumerate() {
                s.figure(
                    [[214, 70, 54], [232, 178, 60]][i],
                    Vec2::new(x, 9.4 - 2. * i as f32),
                    y,
                    1.6,
                );
            }
            folk(s, &[(-8., 22.), (12., 21.), (16., 20.)], 30.6);
        }
        "broken" => {
            rope(s);
            folk(s, &[(-8., 22.), (-5., 21.), (0., 22.4), (3., 21.)], 30.6);
        }
        _ => {}
    }
}

/// One ear, `top` high, that leans by `lean`: round at the back, and flat where the other one is.
fn ear(s: &mut Site, p: Vec2, top: f32, lean: f32, seed: usize) {
    s.placed(p, 0., |s| {
        let at = |k: f32, half: [f32; 2], i: usize| -> Vec<Vec2> {
            ring(half, seed + i)
                .iter()
                .map(|q| *q + Vec2::X * lean * k)
                .collect()
        };
        s.crag(
            &[GRANITE, PALE, tone(GRANITE, 8), PALE, GRANITE],
            &[
                (at(0., [14., 13.], 0), 22.),
                (at(18., [12.4, 11.], 30), 46.),
                (at(38., [10.4, 9.], 60), 66.),
                (at(54., [6.6, 6.], 90), 0.88 * top),
                (at(64., [2., 2.], 120), top),
            ],
            3.4,
            0.05,
        );
    });
}

/// What's left of the other one, and the pieces below it.
fn stump(s: &mut Site) {
    s.placed(Vec2::new(17., 2.), 0., |s| {
        s.crag(
            &[GRANITE, [198, 192, 182], [214, 208, 198]],
            &[
                (ring([14., 13.], 200), 22.),
                (ring([12.6, 11.4], 230), 45.),
                (ring([8., 5.], 260), 58.),
            ],
            3.4,
            0.08,
        );
    });
    for i in 0..s.steps(30, 18, 8) {
        let t = odd(i + 300);
        let p = Vec2::new(26. + 54. * t, 14. + 44. * odd(i + 330));
        s.boulder(
            [206, 200, 190],
            p,
            32. * (1. - t).max(0.2),
            1.4 + 3. * odd(i + 360),
        );
    }
}

/// The white rope that shows the way in the dark. Everybody goes up in the dark, to be in time for the sun.
fn rope(s: &mut Site) {
    let way = [
        Vec3::new(-6., 13.4, 84.),
        Vec3::new(2., 21., 62.),
        Vec3::new(-2., 26.6, 44.),
        Vec3::new(4., 32.2, 26.),
    ];
    for w in way.windows(2) {
        s.rod([236, 234, 228], w[0], w[1], 0.14);
    }
}
