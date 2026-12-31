//! A rock with nobody on it, and a beach with everybody's things on it.
use super::*;

/// Ball's Pyramid: it's higher than anything has any business being, straight out of the sea.
pub(super) fn pyramid(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let high = |p: Vec2| {
        // Long one way and thin the other, with a crooked back.
        let bend = 14. * (0.011 * p.x).sin();
        let z = p.y - bend;
        let wide = 150. * (1. - (p.x / 560.).powi(2)).max(0.).sqrt();
        let across = z.abs() / wide.max(1.);
        let spine = [
            (-560., -30.),
            (-420., 90.),
            (-300., 150.),
            (-220., 290.),
            (-90., 450.),
            (0., 572.),
            (50., 520.),
            (150., 340.),
            (260., 250.),
            (380., 110.),
            (560., -30.),
        ];
        let top = spine
            .windows(2)
            .find(|w| p.x >= w[0].0 && p.x <= w[1].0)
            .map_or(-60., |w| {
                w[0].1 + (w[1].1 - w[0].1) * (p.x - w[0].0) / (w[1].0 - w[0].0)
            });
        let crag = (0.05 * p.x + 0.03 * z).sin() + 0.6 * (0.11 * p.x - 0.07 * z).sin();
        let side = 1. - across.powf(0.72);
        let ribs = 16. * crag * (4. * across * (1. - across)).clamp(0., 1.);
        if across < 1. {
            -34. + (top + 34.) * side + ribs * (side * 4.).min(1.)
        } else {
            -34. - 10. * (across - 1.)
        }
    };
    let tint = |p: Vec2, y: f32, steep: f32| {
        if y < 5. {
            return [196, 212, 210];
        }
        let band = (0.045 * y + 0.8 * (0.02 * p.x).sin()).sin();
        let rock = mix([102, 88, 80], [134, 118, 104], 0.5 + 0.5 * band);
        // It's a bit green where a seed could get its elbow in.
        mix(rock, [116, 126, 74], 0.7 - 0.34 * steep)
    };
    isle(s, [590., 200.], [186, 64], high, tint);
    s.post(
        [112, 98, 88],
        Vec2::ZERO,
        &[(22., 500.), (9., 545.), (0.6, 572.)],
        7,
    );
    for (x, z, r, h) in [
        (-640., 30., 26., 60.),
        (-600., -60., 18., 34.),
        (620., 40., 24., 46.),
    ] {
        s.post(
            [104, 92, 84],
            Vec2::new(x, z),
            &[(r, -34.), (0.8 * r, 0.3 * h), (0.3 * r, h)],
            9,
        );
    }
    for i in 0..s.steps(46, 24, 0) {
        let a = TAU * odd(i + 3);
        let at = Vec3::new(
            430. * odd(i + 103) * a.cos(),
            60. + 420. * odd(i + 203),
            60. * a.sin().signum() + 150. * a.sin(),
        );
        glider(s, [246, 246, 244], at, TAU * odd(i + 303), 3.);
    }
    let on = |x: f32, z: f32| Vec3::new(x, high(Vec2::new(x, z)), z);
    if phase == "climb" {
        // Four of them, on one bit of string. They're having a sit down before the hard part.
        let way = [(210., 30.), (150., 18.), (92., 14.), (34., 8.)];
        for (i, w) in way.windows(2).enumerate() {
            let [a, b] = [on(w[0].0, w[0].1), on(w[1].0, w[1].1)];
            for k in 0..8 {
                let q = |t: f32| {
                    let v = a.lerp(b, t);
                    on(v.x, v.z) + 0.9 * Vec3::Y
                };
                s.rod(
                    [226, 172, 62],
                    q(k as f32 / 8.),
                    q((k + 1) as f32 / 8.),
                    0.12,
                );
            }
            let p = Vec2::new(w[1].0, w[1].1);
            folk(s, &[(p.x, p.y)], a.y.max(b.y).min(high(p)) + 0.1 * i as f32);
        }
        launch(s, OAK, Vec2::new(250., 170.), 0.5, 0.5, &[(0., 0.)]);
    }
    if phase == "twig" {
        // There's one bush. They were under it. There were twenty-four.
        let at = on(-196., 40.);
        let p = Vec2::new(at.x, at.z);
        for i in 0..7 {
            let q = p + 1.6 * Vec2::from_angle(i as f32) * (i % 3) as f32 * 0.6;
            s.boulder([92, 122, 66], q, high(q) + 0.6, 1.1);
        }
        if s.full() {
            for i in 0..9 {
                let q = p + 2.6 * Vec2::from_angle(0.7 * i as f32);
                let y = high(q) + 0.5;
                let v = 0.3 * Vec2::from_angle(3. * i as f32);
                s.rod(SOOT, point(q - v, y), point(q + v, y), 0.06);
            }
        }
        folk(s, &[(p.x + 4., p.y + 1.)], high(p + Vec2::new(4., 1.)));
        launch(s, LIME, Vec2::new(-230., 190.), 0.2, 0.5, &[(0., 0.)]);
    }
}

/// The north beach of Henderson Island. The sea's at `-z`, and there isn't anything in it for a thousand miles.
pub(super) fn henderson(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let half = [190., 160.];
    let edge = |p: Vec2| p.y + 34. + 6. * (0.04 * p.x).sin();
    let foot = |p: Vec2| p.y - 26. - 7. * (0.055 * p.x + 1.).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let hump = 1.2 * (0.2 * p.x).sin() * (0.17 * p.y).sin() * ease(6., 20., foot(p));
        2.2 * ease(0., 16., d) + 14. * ease(-3., 5., foot(p)) + hump
    };
    ground(s, half, [124, 104], high, |p, _, steep| {
        let d = edge(p);
        if d < 0. {
            // It's a reef, with a white line where the big sea stops.
            let line = 1. - ((d + 40.).abs() / 7.).min(1.);
            mix(mix([112, 192, 188], [62, 122, 152], -0.024 * d), LIME, line)
        } else if steep > 0.7 {
            tone([168, 160, 144], (12. * (0.4 * p.x).sin()) as i32)
        } else if foot(p) < 0. {
            [236, 220, 206]
        } else {
            [96, 112, 66]
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let village = phase == "village";
    let clear = |p: Vec2| village && (p - Vec2::new(-10., 14.)).length() < 26.;
    let inside = |p: Vec2| (p / Vec2::from(half)).length() < 0.76;
    for i in 0..s.steps(360, 260, 130) {
        let p = Vec2::new(-150. + 300. * odd(i + 3), 32. + 92. * odd(i + 503));
        if foot(p) > 6. && inside(p) {
            tree(
                s,
                tone(LEAF, (30. * odd(i)) as i32 - 15),
                p,
                hi(p),
                4. + 4. * odd(i + 703),
            );
        }
    }
    for i in 0..s.steps(64, 50, 24) {
        let p = Vec2::new(-130. + 260. * odd(i + 23), -8. + 30. * odd(i + 523));
        if foot(p) < -5. && edge(p) > 16. && inside(p) && !clear(p) {
            palm(s, p, hi(p) - 0.2, 7. + 5. * odd(i + 623));
        }
    }
    let g = hi(Vec2::new(-10., 8.));
    match phase {
        "village" => {
            reef_village(s, g, &hi);
        }
        "castaways" => {
            reef_castaways(s, g, &hi);
        }
        "plastic" => {
            // It's come from everywhere. None of it was dropped here.
            let paints = [
                [236, 236, 232],
                [72, 122, 186],
                [226, 92, 62],
                [92, 172, 122],
                [236, 202, 82],
                [52, 58, 66],
            ];
            for i in 0..s.steps(800, 500, 120) {
                let p = Vec2::new(-140. + 280. * odd(i + 31), -36. + 40. * odd(i + 1631));
                let d = edge(p);
                if !(4. ..34.).contains(&d) || foot(p) > -5. || !inside(p) {
                    continue;
                }
                let y = hi(p);
                let c = paints[i % 6];
                match i % 9 {
                    0 => s.boulder(c, p, y + 0.2, 0.36),
                    1 => barrel(s, c, p, y - 0.2),
                    2 => {
                        let v = Vec2::from_angle(odd(i) * TAU);
                        s.rod(c, point(p - v, y + 0.1), point(p + v, y + 0.16), 0.08);
                    }
                    _ => {
                        let k = 0.24 + 0.5 * odd(i + 77);
                        s.block(c, [p.x, p.y, k, 0.6 * k], y - 0.1, y + 0.6 * k);
                    }
                }
            }
            folk(s, &[(-6., -4.), (-3., -6.), (9., -2.)], g);
            for i in 0..5 {
                // A bag that's full, and isn't any help.
                let p = Vec2::new(-2. + 1.3 * i as f32, 1.);
                s.boulder([242, 242, 236], p, g + 0.4, 0.7);
            }
        }
        _ => {
            for i in 0..18 {
                let p = Vec2::new(-90. + 180. * odd(i + 41), -26. + 14. * odd(i + 141));
                bird(s, [244, 244, 240], p, TAU * odd(i + 241), hi(p), 0.7);
            }
        }
    }
}

fn reef_village(s: &mut Site, g: f32, hi: &dyn Fn(Vec2) -> f32) {
    for (i, (x, z)) in [(-28., 12.), (-16., 17.), (-2., 18.), (10., 13.)]
        .into_iter()
        .enumerate()
    {
        let l = 7. + (i % 2) as f32 * 2.;
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            s.block(
                OAK,
                [x + 0.44 * a * l, z + 2. * b, 0.24, 0.24],
                g - 0.3,
                g + 2.,
            );
        }
        s.ridged([186, 166, 112], [x, z, l, 5.4], g + 1.8, 2.6);
    }
    for (x, t) in [(-24., 1.4), (4., 1.7)] {
        s.placed(Vec2::new(x, -13.), t, |s| {
            super::super::moana::canoe(s, 8., hi(Vec2::new(x, -13.)), false);
        });
    }
    folk(
        s,
        &[(-20., 6.), (-9., 4.), (-7., 5.), (3., 7.), (-23., -8.)],
        g,
    );
    s.boulder([232, 132, 62], Vec2::new(-10., 8.), g + 0.2, 0.5);
}

fn reef_castaways(s: &mut Site, g: f32, hi: &dyn Fn(Vec2) -> f32) {
    // Three little boats, and twenty men, and a drip.
    for (i, x) in [-14., -4., 7.].into_iter().enumerate() {
        let p = Vec2::new(x, -12. + i as f32);
        s.placed(p, 1.5 + 0.1 * i as f32, |s| {
            let y = hi(p);
            s.taper(
                [222, 214, 196],
                [0., 0., 5.4, 1.2],
                y - 0.1,
                y + 0.8,
                [7.6, 1.8],
            );
            s.block([92, 76, 62], [0., 0., 6., 1.2], y + 0.76, y + 0.84);
        });
    }
    let all: Vec<_> = (0..20)
        .map(|i| (-24. + 44. * odd(i + 9), -2. + 12. * odd(i + 99)))
        .collect();
    folk(s, &all, g);
    for x in [-20., 12.] {
        s.ridged([222, 214, 196], [x, 13., 4., 3.4], g, 2.2);
    }
}
