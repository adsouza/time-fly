//! Places with some water in, where everyone has to be polite to everyone else for as long as it takes to
//! have a drink.
use super::beasts::*;
use super::*;

const PINK: Colour = [236, 164, 168];

/// The outline of Central Island, off a satellite picture. `+x` is east and it's all in metres.
const ISLAND: [[f32; 2]; 20] = [
    [150., -1230.],
    [430., -1210.],
    [760., -1110.],
    [990., -1000.],
    [980., -760.],
    [1190., -500.],
    [1400., -240.],
    [1470., 40.],
    [1440., 520.],
    [1180., 800.],
    [790., 960.],
    [470., 520.],
    [460., 1010.],
    [230., 1120.],
    [60., 890.],
    [-250., 820.],
    [-660., 990.],
    [-940., 560.],
    [-1310., -390.],
    [-500., -930.],
];

/// How far inside the outline `p` is, in metres, or less than 0 outside.
fn inside(p: Vec2) -> f32 {
    let (mut near, mut odd) = (f32::MAX, false);
    for (i, &a) in ISLAND.iter().enumerate() {
        let (a, b) = (Vec2::from(a), Vec2::from(ISLAND[(i + 1) % ISLAND.len()]));
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
        near = near.min(p.distance(a.lerp(b, t)));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            odd = !odd;
        }
    }
    if odd { near } else { -near }
}

/// The lakes in the craters: where each is, how far it goes, and its colour.
const LAKES: [([f32; 2], [f32; 2], Colour); 4] = [
    ([-40., -500.], [280., 300.], [82, 122, 104]),
    ([-540., -80.], [190., 190.], [112, 146, 112]),
    ([-510., 290.], [200., 190.], [112, 146, 112]),
    ([-910., -110.], [130., 120.], [112, 146, 112]),
];

/// How far `p` is outside the nearest crater lake, by the lake's own size.
fn lake(p: Vec2) -> (f32, Colour) {
    LAKES
        .iter()
        .map(|&(at, half, c)| (((p - Vec2::from(at)) / Vec2::from(half)).length(), c))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((9., WATER))
}

/// Central Island: a volcano in a lake with three lakes in it.
pub(super) fn craters(s: &mut Site) {
    let phase = s.phase.unwrap_or("boats");
    let high = |p: Vec2| {
        let shore = inside(p);
        if shore < 0. {
            return -14. * ease(0., -60., shore) - 1.;
        }
        // Highest east of the north lake, where the sulphur comes out.
        let top = 150. * ease(700., 60., (p - Vec2::new(360., -420.)).length());
        let hill = 46. * ease(0., 260., shore) + top * ease(0., 200., shore);
        let gully = 9. * (0.021 * p.x + 0.7 * (0.013 * p.y).sin()).sin() * ease(60., 260., shore);
        2. + (hill + gully).max(0.) * ease(1., 1.75, lake(p).0)
    };
    let v = Vec2::new(1560., 1320.);
    s.land(v, [116, 98], high, |p, steep| {
        let (d, c) = lake(p);
        if inside(p) < -30. {
            None
        } else if d < 1. {
            Some(c)
        } else if (p - Vec2::new(420., -560.)).length() < 170. && (0.05 * p.x).sin() > 0.1 {
            Some(if phase == "smoke" {
                [226, 206, 92]
            } else {
                [216, 196, 162]
            })
        } else if steep > 0.6 {
            Some([134, 98, 82])
        } else {
            Some([164, 128, 104])
        }
    });
    crown(s, v, [116, 98], |_| [164, 128, 104], high);
    match phase {
        "smoke" => {
            let n = s.steps(22, 14, 8);
            for j in 0..n {
                let i = j * 21 / (n - 1);
                let p = Vec2::new(420. + 70. * odd(i), -560. + 90. * odd(i + 30));
                let y = high(p) + 6. + 9. * i as f32;
                s.boulder([232, 230, 224], p, y, 9. + 1.1 * i as f32);
            }
        }
        "boats" => {
            for (x, z, t) in [(500., 700., 1.5), (540., 760., 1.7)] {
                s.placed(Vec2::new(x, z), t, |s| {
                    s.taper([232, 228, 218], [0., 0., 7., 1.8], 0.2, 1.4, [8., 2.4]);
                });
            }
            let y = high(Vec2::new(470., 420.));
            folk(s, &[(470., 420.), (474., 424.), (466., 426.)], y);
        }
        _ => {}
    }
    // Pink, round the edge of the lake with no fish in it.
    for i in 0..s.steps(150, 60, 0) {
        let a = Vec2::from_angle(TAU * odd(i)) * (0.93 + 0.05 * odd(i + 200));
        let p = Vec2::from(LAKES[0].0) + a * Vec2::from(LAKES[0].1);
        bird(s, PINK, p, TAU * odd(i + 400), 2., 0.8);
    }
    for i in 0..s.steps(40, 20, 0) {
        let a = Vec2::from_angle(TAU * odd(i + 7)) * 1.03;
        let p = Vec2::from(LAKES[2].0) + a * Vec2::from(LAKES[2].1);
        croc(s, p, TAU * odd(i + 70), high(p) + 0.2);
    }
}

/// Loburu, on Lake Bogoria, where the ground's boiling and nobody's turned it off. `-x` is the land and
/// `+x` is the lake.
pub(super) fn geysers(s: &mut Site) {
    let phase = s.phase.unwrap_or("high");
    let up = if phase == "high" { -26. } else { 0. };
    let edge = |z: f32| 14. + up + 5. * (0.05 * z).sin() + 3. * (0.13 * z).cos();
    let vents = [(-6., -34.), (4., -8.), (-2., 18.), (6., 42.), (-14., 4.)];
    ground(
        s,
        [140., 120.],
        [84, 72],
        |p| {
            let back = edge(p.y) - p.x;
            0.06 * back.clamp(0., 60.) + 9. * ease(60., 110., back)
        },
        |p, y, _| {
            let hot = vents.iter().any(|&(x, z)| p.distance(Vec2::new(x, z)) < 9.);
            if p.x > edge(p.y) {
                [104, 134, 112]
            } else if hot {
                LIME
            } else if y < 1.4 {
                [212, 202, 178]
            } else {
                [156, 128, 92]
            }
        },
    );
    for (i, (x, z)) in vents.into_iter().enumerate() {
        let wet = x > edge(z);
        let y = if wet { LOW } else { LOW + 0.06 * (edge(z) - x) };
        let h = [4.6, 3., 5., 2.4, 3.6][i];
        if !wet {
            s.boulder(tone(LIME, -14), Vec2::new(x, z), y - 0.2, 1.5);
        }
        let c = [236, 240, 240];
        s.post(
            c,
            Vec2::new(x, z),
            &[
                (0.4, y),
                (0.22, y + 0.6 * h),
                (0.6, y + h),
                (0., y + h + 0.3),
            ],
            7,
        );
        for k in 0..s.steps(6, 4, 2) {
            let a = Vec2::from_angle(TAU * odd(k + 7 * i));
            s.rod(
                c,
                Vec3::new(x, y + 0.7 * h, z),
                Vec3::new(x + 1.4 * a.x, y + 0.24 * h, z + 1.4 * a.y),
                0.07,
            );
        }
        // Steam.
        for k in 0..s.steps(5, 3, 2) {
            let r = 1. + 0.5 * k as f32;
            let p = Vec2::new(x + 1.3 * k as f32, z - 0.8 * k as f32);
            s.boulder([226, 230, 230], p, y + h + 1.6 * k as f32, r);
        }
    }
    // Everybody pink stands in soup, eating the soup.
    for i in 0..s.steps(420, 180, 0) {
        let z = -88. + 176. * odd(i);
        let p = Vec2::new(edge(z) + 5. + 34. * odd(i + 500).powi(2), z);
        if vents.iter().all(|&(x, z)| p.distance(Vec2::new(x, z)) > 4.) {
            bird(s, PINK, p, TAU * odd(i + 1000), LOW, 0.8);
        }
    }
    for i in 0..s.steps(26, 14, 6) {
        let z = -88. + 176. * odd(i + 60);
        let x = -46. - 50. * odd(i + 90);
        let p = Vec2::new(x, z);
        if (p / Vec2::new(116., 100.)).length() < 0.86 {
            acacia(s, p, LOW + 0.06 * (edge(z) - x).min(60.), 4. + 2. * odd(i));
        }
    }
    match phase {
        "bishop" => {
            let y = LOW + 0.06 * 34.;
            folk(
                s,
                &[
                    (-22., 28.),
                    (-24., 26.),
                    (-25., 30.),
                    (-28., 27.),
                    (-30., 31.),
                ],
                y,
            );
            for i in 0..4 {
                s.block(OAK, [-27. + 1.6 * i as f32, 33., 1., 0.6], y - 0.1, y + 0.5);
            }
        }
        "high" => {
            // It came up in a year or two. The trees weren't told.
            for i in 0..s.steps(16, 10, 5) {
                let z = -70. + 140. * odd(i + 33);
                let p = Vec2::new(edge(z) + 3. + 20. * odd(i + 66), z);
                let h = 3. + 2. * odd(i);
                s.block([142, 132, 122], [p.x, p.y, 0.3, 0.3], 0.3, LOW + h);
                for k in 0..3 {
                    let a = Vec2::from_angle(TAU * odd(i + 9 * k));
                    s.rod(
                        [142, 132, 122],
                        Vec3::new(p.x, LOW + 0.7 * h, p.y),
                        Vec3::new(p.x + 1.2 * a.x, LOW + 1.1 * h, p.y + 1.2 * a.y),
                        0.07,
                    );
                }
            }
            folk(s, &[(-40., 30.), (-42., 33.), (-41., 22.)], LOW + 1.6);
        }
        _ => {}
    }
}

/// Mare Bali, in Pendjari. `+z` is the side with the hide.
pub(super) fn waterhole(s: &mut Site) {
    let phase = s.phase.unwrap_or("hide");
    let wet = |p: Vec2| {
        let a = p.to_angle();
        p.length() / (38. + 6. * (2. * a).sin() + 3. * (5. * a).cos())
    };
    ground(
        s,
        [130., 110.],
        [76, 64],
        |p| -0.05 * ease(1.3, 1., wet(p)),
        |p, _, _| match wet(p) {
            d if d < 1. => [126, 134, 112],
            d if d < 1.5 => [186, 152, 118],
            _ => grass(p),
        },
    );
    for i in 0..s.steps(60, 32, 12) {
        let a = Vec2::from_angle(TAU * odd(i + 4)) * Vec2::new(104., 88.);
        let p = a * (0.55 + 0.45 * odd(i + 64));
        if p.y < 40. || p.x.abs() > 22. {
            s.tree(p, LOW, 4. + 5. * odd(i + 124));
        }
    }
    let y = LOW - 0.1;
    for i in 0..7 {
        let p = Vec2::from_angle(3.6 + 0.24 * i as f32) * (47. + 5. * odd(i));
        elephant(s, p, 0.5 + 0.24 * i as f32, y, 0.45 + 0.55 * odd(i + 7));
    }
    for i in 0..5 {
        let p = Vec2::from_angle(1.2 * i as f32) * 20. * (0.5 + 0.5 * odd(i + 3));
        hippo(s, p, TAU * odd(i), y - 0.1);
    }
    for i in 0..5 {
        croc(
            s,
            Vec2::from_angle(0.2 + 0.2 * i as f32) * 44.,
            2.6 + 0.3 * odd(i),
            y,
        );
    }
    for i in 0..s.steps(18, 10, 0) {
        let p = Vec2::from_angle(2.2 + 1.1 * odd(i)) * (48. + 14. * odd(i + 20));
        beast(s, KOB, p, TAU * odd(i + 40), y);
    }
    if phase == "hide" {
        // A hut on legs, for people who've come to be ignored.
        for (x, z) in [(-3., 57.), (3., 57.), (3., 63.), (-3., 63.)] {
            s.block(OAK, [x, z, 0.4, 0.4], 0.3, 6.);
        }
        s.block(OAK, [0., 60., 7.4, 7.4], 5., 5.3);
        for (x, z, l, w) in [
            (0., 56.5, 7.4, 0.2),
            (0., 63.5, 7.4, 0.2),
            (-3.6, 60., 0.2, 7.),
            (3.6, 60., 0.2, 7.),
        ] {
            s.block(THATCH, [x, z, l, w], 5.2, 6.4);
        }
        for (x, z) in [(-3.4, 56.6), (3.4, 56.6), (3.4, 63.4), (-3.4, 63.4)] {
            s.block(OAK, [x, z, 0.24, 0.24], 5.2, 8.);
        }
        s.hipped(THATCH, [0., 60., 9.6, 9.6], [7.8, 11.]);
        for x in [-0.5, 0.5] {
            s.rod(
                OAK,
                Vec3::new(5.4 + x, 0.4, 66.),
                Vec3::new(3. + x, 5.3, 63.8),
                0.08,
            );
        }
        folk(s, &[(-1.6, 57.6), (0.6, 57.6), (2., 58.)], 5.3);
    }
}

/// Simenti, on a bend of the Gambia. `+z` is the river.
pub(super) fn simenti(s: &mut Site) {
    let phase = s.phase.unwrap_or("hotel");
    let river = |p: Vec2| (p.y - 58. - 0.0042 * p.x * p.x).abs() - 24.;
    let pool = |p: Vec2| ((p - Vec2::new(-20., -72.)) / Vec2::new(66., 17.)).length() - 1.;
    ground(
        s,
        [180., 130.],
        [100, 72],
        |p| 4.95 * ease(0., 11., river(p)) * ease(0., 0.7, pool(p)) - 0.05,
        |p, y, _| {
            if river(p) < 0. {
                [152, 146, 104]
            } else if pool(p) < 0. {
                [122, 142, 98]
            } else if y < 3.4 {
                [176, 142, 104]
            } else {
                tone(grass(p), -20)
            }
        },
    );
    let g = LOW + 4.9;
    let camp = |p: Vec2| (p / Vec2::new(52., 24.)).length() < 1.;
    for i in 0..s.steps(150, 76, 24) {
        let a = Vec2::from_angle(TAU * odd(i + 6)) * Vec2::new(140., 100.);
        let p = a * odd(i + 156).sqrt();
        if river(p) < 13. || pool(p) < 0.8 || camp(p) {
            continue;
        }
        if i.is_multiple_of(5) {
            // A palm with a bulge halfway, as if it's swallowed something.
            let h = if i < 24 { 15. } else { 10. + 5. * odd(i + 306) };
            s.post(
                [142, 132, 118],
                p,
                &[
                    (0.36, g - 0.4),
                    (0.3, g + 0.4 * h),
                    (0.5, g + 0.6 * h),
                    (0.28, g + h),
                ],
                6,
            );
            s.boulder([104, 132, 78], p, g + h + 0.6, 1.8);
        } else {
            s.tree(p, g, 6. + 5. * odd(i + 306));
        }
    }
    for i in 0..9 {
        let x = -30. + 9. * i as f32 + 5. * odd(i);
        hippo(
            s,
            Vec2::new(x, 50. + 0.0042 * x * x + 12. * odd(i + 9)),
            TAU * odd(i + 18),
            LOW - 0.1,
        );
    }
    for i in 0..s.steps(12, 8, 0) {
        beast(
            s,
            KOB,
            Vec2::new(-70. + 100. * odd(i), -49. + 4. * odd(i + 12)),
            4.4 + odd(i),
            LOW + 3.9,
        );
    }
    match phase {
        "hunt" => {
            for i in 0..4 {
                tent(
                    s,
                    LIME,
                    Vec2::new(-14. + 8. * i as f32, -4. + 3. * odd(i)),
                    g,
                );
            }
            folk(s, &[(-8., 5.), (-5., 6.), (4., 5.)], g);
            s.block(OAK, [0., 9., 2.4, 0.8], g - 0.1, g + 0.5);
        }
        "hotel" => {
            s.block(LIME, [0., 6., 34., 9.], g - 0.6, g + 3.);
            s.hipped([186, 82, 62], [0., 6., 38., 13.], [g + 2.8, g + 6.4]);
            for i in 0..8 {
                hut(
                    s,
                    Vec2::new(-36. + 10.2 * i as f32, -10. - 4. * odd(i)),
                    g,
                    2.6,
                );
            }
            folk(s, &[(-4., 14.), (0., 14.5), (6., 14.), (-20., -3.)], g);
            // The hide, by the pool with the good things in it.
            s.block(OAK, [-34., -47., 5., 3.], LOW + 3.2, LOW + 6.4);
            s.hipped(THATCH, [-34., -47., 7., 5.], [LOW + 6.2, LOW + 8.4]);
            for (x, z) in [(-12., 0.), (-10., 2.), (13., -2.)] {
                s.boulder([112, 98, 72], Vec2::new(x, z), g + 0.3, 0.42);
            }
        }
        _ => {}
    }
}

/// The nesting island at Djoudj, in its channel. `+x` is east.
pub(super) fn pelicans(s: &mut Site) {
    let phase = s.phase.unwrap_or("raised");
    let off = |p: Vec2| (p.y - 11. * (0.017 * p.x + 0.4).sin()).abs() - 46.;
    let isle = |p: Vec2| (p / Vec2::new(34., 20.)).length();
    let top = if phase == "raised" { 1.6 } else { 0.8 };
    ground(
        s,
        [170., 130.],
        [96, 74],
        |p| {
            let mud = 1. - ease(0.82, 1.06, isle(p));
            (top * mud).max(0.7 * ease(0., 8., off(p)))
        },
        |p, y, _| {
            if isle(p) < 1. && y > 0.2 {
                [214, 204, 184]
            } else if off(p) < 1. {
                [128, 132, 104]
            } else {
                [104, 138, 78]
            }
        },
    );
    if phase == "raised" {
        for i in 0..s.steps(44, 30, 14) {
            let a = Vec2::from_angle(TAU * i as f32 / 44.) * Vec2::new(33., 19.4);
            s.block(OAK, [a.x, a.y, 0.4, 0.4], 0.2, LOW + top + 0.2);
        }
    }
    for i in 0..s.steps(420, 200, 0) {
        let a = Vec2::from_angle(TAU * odd(i)) * odd(i + 500).sqrt() * 0.78;
        // The brown ones are the children. They're bigger than their mothers and they shout.
        let c = if i.is_multiple_of(4) {
            [92, 78, 70]
        } else {
            [240, 234, 224]
        };
        bird(
            s,
            c,
            a * Vec2::new(34., 20.),
            TAU * odd(i + 1000),
            LOW + top - 0.06,
            0.,
        );
    }
    for i in 0..s.steps(36, 20, 0) {
        let x = -120. + 240. * odd(i + 60);
        let p = Vec2::new(x, 11. * (0.017 * x + 0.4).sin() + 60. * odd(i + 90) - 30.);
        if isle(p) > 1.2 {
            bird(s, [240, 234, 224], p, 0.3 * odd(i), LOW - 0.04, 0.);
        }
    }
    // Reeds.
    for i in 0..s.steps(90, 46, 16) {
        let x = -130. + 260. * odd(i + 21);
        let side = if i.is_multiple_of(2) { 1. } else { -1. };
        let z = 11. * (0.017 * x + 0.4).sin() + side * (56. + 26. * odd(i + 121));
        let p = Vec2::new(x, z);
        if (p / Vec2::new(150., 114.)).length() < 0.84 {
            s.boulder([122, 152, 82], p, LOW + 0.9, 1.4 + odd(i + 221));
        }
    }
    let boats: &[(f32, f32)] = match phase {
        "quiet" => &[],
        "park" => &[(-52., 22.)],
        _ => &[(-52., 24.), (50., -20.)],
    };
    for &(x, z) in boats {
        s.placed(Vec2::new(x, z), 0.2, |s| {
            s.taper(
                [92, 142, 152],
                [0., 0., 10., 1.6],
                LOW - 0.2,
                LOW + 0.8,
                [12., 2.2],
            );
            folk(s, &[(-3., 0.), (-1., 0.), (1., 0.), (3., 0.)], LOW + 0.5);
        });
    }
}
