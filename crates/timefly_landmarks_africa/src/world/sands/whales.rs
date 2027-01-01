//! Wadi Al-Hitan, the Valley of the Whales. It's in the Sahara. They got here first.
use super::*;

const SAND: Colour = [228, 198, 140];
const LEE: Colour = [206, 170, 112];
const ROCK: Colour = [216, 178, 112];
const BONE: Colour = [206, 192, 168];
const DOME: Colour = [196, 156, 108];

pub(super) fn valley(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    sand(s, [150., 118.], [60, 52], [SAND, LEE], |p| {
        let edge = ease(52., 100., (p * Vec2::new(0.8, 1.)).length());
        edge * (2.6 + 2.2 * (0.07 * p.x + 1.3 * (0.05 * p.y).sin()).sin())
    });
    // Rocks that the wind's been at from underneath, so that they all look as if they're about to leave.
    for (i, (x, z, r, h)) in [
        (-92., -46., 15., 19.),
        (-64., -72., 11., 14.),
        (-108., 8., 10., 11.),
        (58., -78., 17., 22.),
        (96., -36., 11., 13.),
        (-52., 78., 9., 9.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::new(x, z), 0., |s| {
            s.crag(
                &[tone(ROCK, -16), ROCK, tone(ROCK, 10), ROCK],
                &[
                    (ring([1.25 * r, 1.1 * r], 30 * i), -0.4),
                    (ring([0.72 * r, 0.62 * r], 30 * i + 7), 0.4 * h),
                    (ring([r, 0.86 * r], 30 * i + 14), 0.7 * h),
                    (ring([0.62 * r, 0.5 * r], 30 * i + 21), h),
                ],
                4.,
                0.05,
            );
        });
    }
    let bare = phase != "quiet";
    s.placed(Vec2::new(-14., 10.), 0.24, |s| whale(s, 18., bare));
    s.placed(Vec2::new(-50., 34.), -0.9, |s| whale(s, 5., bare));
    match phase {
        "found" => {
            for i in 0..4 {
                let p = Vec2::new(16. + 5. * i as f32, 33. + (i as f32).sin());
                camel(s, p, 0.2, LOW, Some(LIME));
            }
            folk(s, &[(-10., 18.), (-6., 17.4), (2., 19.), (12., 30.)], LOW);
            tent(s, LIME, Vec2::new(34., 20.), LOW, 3.);
        }
        "museum" => {
            museum(s);
            // Two rows of stones say where you can walk.
            for i in 0..s.steps(40, 22, 0) {
                let t = i as f32 / 40.;
                let x = 48. - 118. * t;
                for d in [-1.5, 1.5] {
                    let z = 26. + 5. * (5. * t).sin() + d;
                    s.boulder(tone(ROCK, -14), Vec2::new(x, z), LOW - 0.1, 0.3);
                }
            }
            folk(
                s,
                &[(-22., 27.), (-19., 26.), (-4., 28.), (20., 26.), (36., 23.)],
                LOW,
            );
            // Shade, on four sticks.
            for (x, z) in [(-40., 23.), (-34., 23.), (-34., 28.), (-40., 28.)] {
                s.block(OAK, [x, z - 7., 0.3, 0.3], 0.3, 3.4);
            }
            s.block([188, 160, 112], [-37., 18.5, 8., 7.], 3.3, 3.6);
        }
        _ => {}
    }
}

/// A whale with its insides showing, `l` long, nose to `+x`. If it isn't `bare` yet, only the top bits are.
fn whale(s: &mut Site, l: f32, bare: bool) {
    let sunk = if bare { 0. } else { -0.03 * l.min(12.) };
    let y = LOW + 0.012 * l + sunk;
    let bones = s.steps(38, 20, 9);
    let line = |t: f32| Vec2::new(l * (0.5 - t), 0.045 * l * (7. * t).sin());
    for i in 0..bones {
        let t = 0.17 + 0.83 * (i as f32 + 0.5) / bones as f32;
        let p = line(t);
        let r = l * (0.017 - 0.011 * (t - 0.5).abs());
        s.block(
            tone(BONE, 7 * (i as i32 % 3) - 7),
            [p.x, p.y, 0.62 * l / bones as f32, 2. * r],
            y - r - 0.2,
            y + r,
        );
    }
    // The head's a metre and a half, with teeth like somebody drew them on in a bad mood.
    let nose = line(0.);
    let neck = line(0.15);
    for z in [-1., 1.] {
        s.beam(
            BONE,
            point(neck + Vec2::Y * z * 0.026 * l, y),
            point(nose + Vec2::Y * z * 0.006 * l, y),
            0.011 * l,
        );
    }
    s.block(
        tone(BONE, 6),
        [neck.x, neck.y, 0.06 * l, 0.06 * l],
        y - 0.02 * l,
        y + 0.024 * l,
    );
    for i in 0..s.steps(12, 7, 0) {
        let t = 0.19 + 0.17 * i as f32 / 12.;
        let p = line(t);
        for z in [-1., 1.] {
            let q = p + Vec2::new(-0.02 * l, z * 0.07 * l * (1. - 1.6 * (t - 0.25).abs()));
            s.rod(BONE, point(p, y), point(q, y - 0.004 * l), 0.0045 * l);
        }
    }
    // Two back legs, about as long as an arm. It didn't walk. It just hadn't thrown them away.
    if s.near() && bare {
        let p = line(0.74);
        for z in [-1., 1.] {
            let knee = p + Vec2::new(-0.012 * l, z * 0.026 * l);
            s.rod(BONE, point(p, y), point(knee, y), 0.004 * l);
            s.rod(
                BONE,
                point(knee, y),
                point(knee + Vec2::X * 0.02 * l, y),
                0.003 * l,
            );
        }
    }
}

/// The museum: two round mud-coloured domes that look as if they'd been here all along.
fn museum(s: &mut Site) {
    for (x, z, r, h) in [(62., 20., 13., 7.4), (88., -2., 7., 5.)] {
        s.post(
            DOME,
            Vec2::new(x, z),
            &[
                (r, 0.1),
                (0.98 * r, 0.42 * h),
                (0.82 * r, 0.72 * h),
                (0.5 * r, 0.93 * h),
                (0., h),
            ],
            s.steps(26, 16, 9),
        );
        s.post(
            tone(DOME, -26),
            Vec2::new(x, z),
            &[(0.24 * r, 0.9 * h), (0.22 * r, h + 0.7), (0., h + 0.9)],
            s.steps(12, 8, 6),
        );
        s.block(
            tone(DOME, -14),
            [x - 0.92 * r, z + 0.1 * r, 3., 3.6],
            0.2,
            3.7,
        );
        s.block(
            [62, 48, 42],
            [x - 0.92 * r - 1.52, z + 0.1 * r, 0.1, 1.8],
            0.7,
            3.,
        );
    }
}
