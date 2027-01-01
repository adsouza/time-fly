//! Three woods of North America: the tallest, the wettest, and one with a farm in the middle.
use super::*;

/// The Tall Trees Grove, on Redwood Creek. You have to lie down to look at one.
pub(super) fn redwoods(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let half = [260., 240.];
    let creek = [
        (-150., -240., 7.),
        (-112., -60., 8.),
        (-40., 74., 8.),
        (70., 96., 8.),
        (140., 20., 8.),
        (180., -200., 8.),
        (190., -240., 8.),
    ];
    let hill = |p: Vec2| ease(16., 150., along(p, &creek)) * ease(20., 130., p.y + 0.3 * p.x.abs());
    let high = |p: Vec2| {
        1.8 + 2.4 * ease(0., 12., along(p, &creek))
            + 62. * hill(p)
            + 1.2 * wobble(p, 0.06, 0.07) * ease(4., 20., along(p, &creek))
    };
    let bare = |p: Vec2| hill(p) > 0.03 && p.x > -70.;
    ground(s, half, [150, 138], high, |p, _, _| {
        let d = along(p, &creek);
        if d < 0. {
            return mix([122, 152, 142], [82, 122, 122], -d / 8.);
        }
        if d < 9. {
            return [186, 180, 168];
        }
        if phase == "found" && bare(p) {
            return mix(
                [166, 132, 98],
                [132, 106, 82],
                0.5 + 0.6 * wobble(p, 0.13, 0.12),
            );
        }
        mix(
            [86, 112, 56],
            [126, 92, 62],
            0.5 + 0.6 * wobble(p, 0.1, 0.09),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let tallest = Vec2::new(22., 26.);
    redwood(s, tallest, lo(tallest), 112., 0);
    for i in 0..s.steps(520, 380, 260) {
        let u = Vec2::new(2. * odd(i + 31) - 1., 2. * odd(i + 1331) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.76 || along(p, &creek) < 13. || p.distance(tallest) < 15. {
            continue;
        }
        let h = (62. + 34. * odd(i + 2331)).min(112. - lo(p));
        if bare(p) && phase == "found" {
            let r = 1.6 + 1.2 * odd(i + 3331);
            s.post(
                [182, 142, 106],
                p,
                &[(1.2 * r, lo(p) - 0.6), (r, lo(p) + 1.5)],
                s.steps(9, 7, 5),
            );
        } else if bare(p) && phase == "mended" {
            conifer(s, [76, 116, 68], p, lo(p), 0.36 * h);
        } else {
            redwood(s, p, lo(p), h, i);
        }
    }
    for i in 0..s.steps(160, 90, 0) {
        let p = Vec2::new(-40. + 130. * odd(i + 41), -40. + 110. * odd(i + 541));
        if along(p, &creek) > 14. && p.distance(tallest) > 4. {
            s.boulder([82, 132, 62], p, lo(p) + 0.2, 0.9);
        }
    }
    let y = lo(Vec2::new(14., 34.));
    for i in 0..3 {
        let p = Vec2::new(44. + 5. * i as f32, 40. + 3. * (i % 2) as f32);
        deer(s, p, 1.1 * i as f32, lo(p), i == 1);
    }
    match phase {
        "yurok" => {
            // They only have the ones that have fallen over. It makes a house, and a boat, and the boat's got a heart in.
            let p = Vec2::new(62., 62.);
            s.block(
                [152, 104, 76],
                [p.x, p.y, 8., 6.4],
                lo(p) - 0.4,
                lo(p) + 1.9,
            );
            s.ridged([132, 98, 76], [p.x, p.y, 9., 7.6], lo(p) + 1.8, 1.4);
            s.post(
                SOOT,
                Vec2::new(p.x, p.y + 3.2),
                &[(0.4, lo(p) + 0.5), (0.4, lo(p) + 0.6)],
                9,
            );
            canoe(
                s,
                [142, 88, 62],
                Vec2::new(24., 88.),
                0.2,
                lo(Vec2::new(24., 88.)),
                2,
            );
            folk(
                s,
                &[(56., 70.), (59., 71.), (66., 70.)],
                lo(Vec2::new(60., 70.)),
            );
        }
        "found" => {
            // A tape measure isn't long enough. They're doing it with triangles.
            for (i, (x, z)) in [(14., 35.), (5., 44.)].into_iter().enumerate() {
                for k in 0..3 {
                    let v = Vec2::from_angle(2.1 * k as f32);
                    s.rod(
                        [206, 172, 72],
                        Vec3::new(x + 0.6 * v.x, y, z + 0.6 * v.y),
                        Vec3::new(x, y + 1.4, z),
                        0.05,
                    );
                }
                s.block(SOOT, [x, z, 0.3, 0.3], y + 1.4, y + 1.7);
                folk(s, &[(x - 0.8, z + 0.5 + i as f32)], y);
            }
        }
        "mended" => folk(s, &[(14., 34.), (15.4, 35.), (10., 38.), (17., 36.)], y),
        _ => {}
    }
}

/// A redwood, `h` high. Most of it's just going up.
fn redwood(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let n = s.steps(9, 7, 5);
    s.post(
        tone([146, 92, 68], (i % 4) as i32 * 6 - 8),
        p,
        &[
            (0.034 * h, lo - 0.6),
            (0.024 * h, lo + 0.05 * h),
            (0.009 * h, lo + 0.9 * h),
        ],
        n,
    );
    s.post(
        mix([52, 86, 58], [82, 112, 66], odd(i + 71)),
        p,
        &[
            (0.02 * h, lo + 0.42 * h),
            (0.068 * h, lo + 0.52 * h),
            (0.05 * h, lo + 0.8 * h),
            (0., lo + h),
        ],
        s.steps(8, 6, 5),
    );
}

/// The Hall of Mosses, in the Hoh. It rains here more than it doesn't.
pub(super) fn hoh(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [190., 170.];
    let brook = [
        (-190., -20., 2.4),
        (-60., -44., 2.8),
        (30., -30., 2.8),
        (190., -62., 3.),
    ];
    let high = |p: Vec2| {
        1.8 + 1.4 * ease(0., 6., along(p, &brook))
            + 24. * ease(-70., -150., p.y)
            + 1.1 * wobble(p, 0.09, 0.08)
    };
    let glade = |p: Vec2| ((p - Vec2::new(0., 34.)) / Vec2::new(46., 27.)).length();
    ground(s, half, [126, 112], high, |p, _, _| {
        if along(p, &brook) < 0. {
            return [122, 162, 152];
        }
        mix(
            [92, 142, 52],
            [122, 158, 62],
            0.5 + 0.6 * wobble(p, 0.14, 0.12),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // The tallest one, so that nobody has to wonder.
    let spire = Vec2::new(-20., -108.);
    conifer(s, [52, 88, 58], spire, lo(spire), 62.);
    firs(s, half, 330, 42., lo, |p| {
        glade(p) > 1.5 && along(p, &brook) > 5. && p.y > -100.
    });
    for i in 0..15 {
        let a = TAU * i as f32 / 15.;
        let p = Vec2::new(0., 34.) + Vec2::new(47., 28.) * Vec2::from_angle(a + 0.1);
        maple(s, p, lo(p), 14. + 5. * odd(i + 61), i);
    }
    for i in 0..s.steps(260, 130, 0) {
        let u = Vec2::new(2. * odd(i + 51) - 1., 2. * odd(i + 551) - 1.);
        let p = Vec2::new(0., 34.) + u * Vec2::new(70., 46.);
        if glade(p) > 0.75 && along(p, &brook) > 2. {
            s.boulder([102, 156, 62], p, lo(p) + 0.1, 0.5 + 0.4 * odd(i + 951));
        }
    }
    // A tree that's fallen over, with a row of new ones along its back. They're having it for breakfast.
    let q = lo(Vec2::new(-20., 8.));
    s.beam(
        [96, 132, 62],
        Vec3::new(-38., q + 0.9, 12.),
        Vec3::new(-6., q + 0.8, 6.),
        1.4,
    );
    for i in 0..7 {
        let t = i as f32 / 6.;
        let p = Vec2::new(-36. + 28. * t, 11.6 - 5.2 * t);
        conifer(s, [92, 136, 72], p, q + 2., 3. + 2. * odd(i + 87));
    }
    for i in 0..6 {
        let p = Vec2::new(-14. + 7. * i as f32, 42. + 5. * (i % 2) as f32);
        deer(s, p, 0.9 * i as f32, lo(p), i % 3 == 0);
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "settler" => {
            cabin(s, [18., 24., 8., 5.4], y(18., 24.));
            folk(s, &[(4., 31.)], y(4., 31.));
            // That's a stove, on his back. It isn't even empty.
            let q = y(4., 31.);
            s.block(SOOT, [3.4, 31., 0.8, 0.9], q + 0.9, q + 1.9);
            s.post(
                SOOT,
                Vec2::new(3.4, 31.),
                &[(0.1, q + 1.8), (0.1, q + 2.7)],
                6,
            );
        }
        "park" => {
            for i in 0..12 {
                let t = i as f32;
                let p = Vec2::new(-44. + 8. * t, 30. + 6. * (0.6 * t).sin());
                s.block(
                    [172, 152, 122],
                    [p.x, p.y, 8.4, 1.8],
                    lo(p) - 0.3,
                    lo(p) + 0.08,
                );
            }
            folk(
                s,
                &[(-20., 31.), (-17., 32.), (2., 25.), (12., 26.), (15., 28.)],
                y(0., 28.),
            );
        }
        _ => {}
    }
}

/// A maple in a very old jumper.
fn maple(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let moss = tone([122, 148, 62], (i % 4) as i32 * 7 - 10);
    s.post(
        moss,
        p,
        &[(0.09 * h, lo - 0.4), (0.055 * h, lo + 0.4 * h)],
        s.steps(8, 6, 5),
    );
    for k in 0..5 {
        let v = Vec2::from_angle(1.257 * k as f32 + i as f32);
        let a = point(p, lo + 0.36 * h);
        let b = point(p + 0.4 * h * v, lo + (0.62 + 0.06 * (k % 3) as f32) * h);
        s.beam(moss, a, b, 0.024 * h);
        s.boulder(
            [152, 182, 72],
            p + 0.44 * h * v,
            lo + (0.74 + 0.06 * (k % 3) as f32) * h,
            0.17 * h,
        );
        if s.near() {
            for j in 1..5 {
                let m = a.lerp(b, 0.2 * j as f32);
                let long = h * (0.08 + 0.14 * odd(31 * i + 5 * k + j));
                s.beam(tone(moss, 14), m, m - Vec3::Y * long, 0.02 * h);
            }
        }
    }
}

/// Cades Cove, in the Smokies. The hills behind are blue. They really are, it's the trees breathing.
pub(super) fn cove(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [260., 240.];
    let brook = [
        (-260., 60., 1.8),
        (-90., 84., 2.2),
        (40., 66., 2.2),
        (260., 92., 2.6),
    ];
    let high = |p: Vec2| {
        let back = p.y + 14. * (0.022 * p.x).sin();
        1.8 + 1.2 * ease(0., 6., along(p, &brook))
            + 24. * ease(-50., -84., back)
            + 42. * ease(-92., -138., back) * (0.86 + 0.14 * (0.03 * p.x).sin())
            + 1.4 * wobble(p, 0.045, 0.05)
    };
    let farmed = phase != "quiet";
    let corn = |p: Vec2| (p.x - 48.).abs() < 30. && (p.y - 22.).abs() < 20.;
    ground(s, half, [140, 130], high, |p, y, _| {
        if (phase == "olivers") && corn(p) {
            return [146, 116, 82];
        }
        let c = mix(
            [132, 162, 72],
            [172, 166, 92],
            0.5 + 0.6 * wobble(p, 0.07, 0.06),
        );
        mix(c, [92, 122, 132], (y - 16.) / 24.)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    creek(s, [112, 146, 142], &brook, lo, |_| true);
    for i in 0..s.steps(1100, 820, 560) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 1311) - 1.);
        let p = u * Vec2::from(half);
        let back = p.y + 14. * (0.022 * p.x).sin();
        if u.length() < 0.8 && (back < -46. || (!farmed && back < 0. && i % 5 == 0) || p.y > 122.) {
            let c = mix([82, 122, 66], [96, 126, 142], (-back - 50.) / 90.);
            tree(
                s,
                tone(c, (i % 4) as i32 * 6 - 9),
                p,
                lo(p),
                10. + 4. * odd(i + 3311),
            );
        }
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    if farmed {
        cabin(s, [-8., -14., 8., 5.6], y(-8., -14.) + 0.3);
        for i in 0..22 {
            // A fence that won't go straight, so that it doesn't need any nails.
            let [a, b] =
                [i, i + 1].map(|k| Vec2::new(-60. + 7. * k as f32, 6. + 1.6 * (k % 2) as f32));
            for r in 0..3 {
                let h = 0.3 + 0.42 * r as f32;
                s.rod(
                    [152, 142, 130],
                    point(a, lo(a) + h),
                    point(b, lo(b) + h),
                    0.09,
                );
            }
        }
    }
    match phase {
        "quiet" => {
            let at = [Vec2::new(10., 34.), Vec2::new(60., 20.)];
            herd(
                s,
                [[96, 72, 56], [122, 92, 70]],
                at,
                18,
                0.4,
                lo,
                [2., 0.9, 1.1, 0.8],
            );
            folk(s, &[(-62., 56.), (-58., 58.), (-55., 56.)], y(-58., 57.));
        }
        "olivers" => {
            for i in 0..s.steps(260, 120, 0) {
                let p = Vec2::new(20. + 56. * odd(i + 5), 3. + 4. * (i % 10) as f32);
                s.post(
                    [132, 152, 66],
                    p,
                    &[(0.08, lo(p) - 0.2), (0.4, lo(p) + 1.4), (0., lo(p) + 2.3)],
                    4,
                );
            }
            folk(s, &[(-6., -6.), (-3., -5.), (-2., -7.)], y(-4., -6.));
            for i in 0..5 {
                let p = Vec2::new(-52. + 9. * i as f32, 34. + 5. * (i % 2) as f32);
                beast(s, [152, 96, 62], p, i as f32, lo(p), [1.7, 0.7, 0.8], 0.8);
            }
        }
        _ => {
            for i in 0..9 {
                let p = Vec2::new(-30. + 11. * i as f32, 30. + 7. * (i % 3) as f32);
                deer(s, p, 1.3 * i as f32, lo(p), i % 4 == 0);
            }
            // A bear, with two very small bears. It's all right. Just don't get in between.
            for (x, z, k) in [(-48., 28., 1.), (-44., 31., 0.45), (-51., 32., 0.4)] {
                let p = Vec2::new(x, z);
                beast(
                    s,
                    [46, 42, 42],
                    p,
                    0.6,
                    lo(p),
                    [1.7 * k, 0.9 * k, 0.9 * k],
                    0.5 * k,
                );
            }
            folk(
                s,
                &[(-10., -5.), (-7., -4.), (-3., -5.), (1., -3.)],
                y(-5., -4.),
            );
        }
    }
}
