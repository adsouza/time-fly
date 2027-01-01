//! Salt and sand, and water when there is any.
use super::*;

/// Chott el Djerid. It's a lake, and it's very nearly always a floor.
pub(super) fn chott(s: &mut Site) {
    let phase = s.phase.unwrap_or("road");
    let pool = |p: Vec2| {
        let bank = (p.y - 17.).abs();
        phase == "road" && bank > 4.2 && bank < 8. && (0.05 * p.x).sin() > -0.5
    };
    let high = |p: Vec2| {
        let lump = if s_ridge(p) { 0.16 } else { 0. };
        let road = if phase == "road" {
            1.3 * ease(4.6, 3., (p.y - 17.).abs())
        } else {
            0.
        };
        LOW + 0.7 + lump + road - if pool(p) { 0.4 } else { 0. }
    };
    ground(s, [116., 104.], [116, 104], high, |p, _, _| {
        if phase == "lake" {
            return mix([146, 186, 192], [112, 162, 176], 0.5 + 0.6 * slow(p, 0.05));
        }
        if pool(p) {
            return if p.y > 17. {
                [206, 122, 146]
            } else {
                [112, 176, 162]
            };
        }
        if phase == "road" && (p.y - 17.).abs() < 3.4 {
            return [196, 172, 132];
        }
        let c = mix([242, 238, 230], [226, 212, 190], 0.5 + 0.8 * slow(p, 0.05));
        if s_ridge(p) { tone(c, -14) } else { c }
    });
    let y = LOW + 0.9;
    match phase {
        "lake" => {
            s.placed(Vec2::new(-4., 6.), 0.4, |s| {
                let side = [
                    (-9., 0.),
                    (-6., 1.8),
                    (6., 2.),
                    (9.6, 0.),
                    (6., -2.),
                    (-6., -1.8),
                ];
                s.polygon(OAK, &side.map(Vec2::from), y - 0.7, y + 1.7);
                s.rod(
                    [126, 82, 56],
                    Vec3::new(9., y + 1.2, 0.),
                    Vec3::new(10.6, y + 4., 0.),
                    0.24,
                );
                s.rod(
                    OAK,
                    Vec3::new(0., y + 1.6, 0.),
                    Vec3::new(0., y + 9., 0.),
                    0.16,
                );
                s.block([226, 206, 166], [0.3, 0., 0.14, 7.], y + 4.4, y + 8.6);
                folk(s, &[(-4., 0.3), (-1., -0.5), (3., 0.4), (5., 0.)], y + 1.7);
            });
            for i in 0..30 {
                let p = Vec2::new(-60. + 120. * odd(i), 30. + 34. * odd(i + 40));
                bird(s, [242, 166, 166], p, i as f32, LOW + 0.7, 1.);
            }
            s.block([212, 176, 126], [78., -70., 50., 44.], LOW, LOW + 1.5);
            for i in 0..6 {
                palm(
                    s,
                    Vec2::new(62. + 7. * i as f32, -62. - 4. * odd(i)),
                    LOW + 1.5,
                    9.,
                );
            }
        }
        "plan" => {
            tent(s, WHITE, Vec2::new(-12., 2.), y);
            tent(s, WHITE, Vec2::new(-19., 5.), y);
            for (x, z) in [(6., 12.), (20., 14.), (34., 16.)] {
                for a in [0.3, 2.4, 4.5] {
                    let v = Vec2::from_angle(a) * 0.7;
                    s.rod(
                        OAK,
                        Vec3::new(x + v.x, y - 0.2, z + v.y),
                        Vec3::new(x, y + 1.5, z),
                        0.05,
                    );
                }
                s.block([206, 166, 72], [x, z, 0.6, 0.24], y + 1.45, y + 1.75);
                folk(s, &[(x - 0.9, z + 0.2)], y);
            }
            for i in 0..8 {
                camel(
                    s,
                    Vec2::new(-34. + 5. * i as f32, 24. + 2. * odd(i)),
                    0.2,
                    y,
                );
            }
            for i in 0..9 {
                let x = 48. + 6. * i as f32;
                s.rod(
                    [222, 62, 52],
                    Vec3::new(x, y - 0.3, 17.),
                    Vec3::new(x, y + 2., 17.),
                    0.06,
                );
            }
        }
        _ => {
            for i in 0..3 {
                let x = -20. + 26. * i as f32;
                s.block([206, 176, 126], [x, 24.8, 4.4, 3.], y - 0.2, y + 2.4);
                s.block([146, 112, 76], [x, 24.8, 5.4, 4.], y + 2.3, y + 2.6);
                door(s, [x, 26.3], y + 0.8, [2.8, 1.2]);
            }
            for i in 0..5 {
                let p = Vec2::new(-6. + 4. * i as f32, 30. + 2. * odd(i));
                s.post(
                    [246, 242, 236],
                    p,
                    &[(1.4, y - 0.2), (0.7, y + 0.8), (0., y + 1.3)],
                    9,
                );
            }
            // A boat. Somebody had a boat, and then it was Tuesday.
            s.placed(Vec2::new(12., 1.), 0.7, |s| {
                let side = [(-3.4, 0.9), (2., 1.1), (3.9, 0.), (2., -1.1), (-3.4, -0.9)];
                s.polygon([92, 132, 162], &side.map(Vec2::from), y - 0.3, y + 1.1);
            });
            folk(s, &[(8., 3.), (-16., 28.), (-14., 29.)], y);
        }
    }
}

/// The edges of the salt plates, where they've pushed each other up.
fn s_ridge(p: Vec2) -> bool {
    let q = p + 3. * Vec2::new((0.17 * p.y).sin(), (0.19 * p.x).sin());
    (q.x / 13.).fract().abs() < 0.08 || (q.y / 11.).fract().abs() < 0.1
}

/// Where each ghout is, and how big.
const HOLES: [(f32, f32, f32); 5] = [
    (0., 10., 26.),
    (-62., -22., 22.),
    (58., -18., 23.),
    (-58., 48., 20.),
    (62., 46., 21.),
];

/// The sunk gardens of the Souf. They didn't bring the water up to the trees. They took the trees down.
pub(super) fn ghouts(s: &mut Site) {
    let phase = s.phase.unwrap_or("gardens");
    let holes = if phase == "dig" { 1 } else { 5 };
    let hole = |p: Vec2| -> f32 {
        HOLES[..holes]
            .iter()
            .map(|&(x, z, r)| ease(r, 0.55 * r, (p - Vec2::new(x, z)).length()))
            .sum()
    };
    let rim = |p: Vec2| -> f32 {
        HOLES[..holes]
            .iter()
            .map(|&(x, z, r)| {
                let d = (p - Vec2::new(x, z)).length();
                ease(0.86 * r, 1.04 * r, d) * ease(1.5 * r, 1.1 * r, d)
            })
            .fold(0., f32::max)
    };
    let deep = if phase == "dig" { 7. } else { 10.5 };
    let high = |p: Vec2| {
        let dune = 1.6 * (0.09 * p.x + 1.4 * (0.05 * p.y).sin()).sin();
        LOW + 11.4 + (dune + 1.7 * rim(p)) * (1. - hole(p).min(1.)) - deep * hole(p)
    };
    ground(s, [112., 98.], [112, 98], high, |p, _, _| {
        let c = mix([236, 206, 156], [222, 186, 132], 0.5 + 0.8 * slow(p, 0.07));
        let floor = ease(0.86, 1., hole(p));
        match phase {
            "gardens" => mix(c, [142, 156, 92], 0.7 * floor),
            "drowned" => mix(
                c,
                if p.x.abs() < 30. {
                    [92, 122, 116]
                } else {
                    [176, 152, 116]
                },
                floor,
            ),
            _ => mix(c, [206, 166, 116], floor),
        }
    });
    for (k, &(x, z, r)) in HOLES[..holes].iter().enumerate() {
        let n = if phase == "dig" { 5 } else { 17 };
        for i in 0..n {
            let p = Vec2::new(x, z)
                + Vec2::from_angle(2.4 * i as f32) * 0.5 * r * ((i as f32 + 0.5) / n as f32).sqrt();
            let v = high(p);
            if phase != "drowned" || (i + k) % 3 == 0 && k > 0 {
                palm(
                    s,
                    p,
                    v,
                    if phase == "dig" {
                        2.4
                    } else {
                        8. + 2.4 * odd(i + k)
                    },
                );
            } else {
                s.post(
                    [126, 106, 86],
                    p,
                    &[(0.34, v - 0.3), (0.26, v + 3. + 4. * odd(i))],
                    6,
                );
            }
        }
    }
    let top = |x: f32, z: f32| high(Vec2::new(x, z));
    if phase == "dig" {
        for i in 0..14 {
            // Everyone's got a basket. It's all got to go up there, and the wind would like to put it back.
            let t = i as f32 / 14.;
            let p = Vec2::new(4. + 40. * t, 12. + 16. * t);
            let v = high(p);
            folk(s, &[(p.x, p.y)], v);
            s.boulder([232, 200, 150], p, v + 1.66, 0.36);
        }
        folk(s, &[(-4., 6.), (-2., 14.), (6., 2.)], top(-4., 6.));
    } else {
        for (i, (x, z)) in [(-26., 62.), (-12., 70.), (6., 66.), (21., 72.)]
            .into_iter()
            .enumerate()
        {
            let v = top(x, z);
            s.block(WHITE, [x, z, 10., 8.], v - 1.2, v + 3.4);
            for d in [-2.5, 2.5] {
                s.post(
                    WHITE,
                    Vec2::new(x + d, z),
                    &[(2.4, v + 3.3), (1.9, v + 4.5), (0., v + 5.4)],
                    10,
                );
            }
            door(s, [x + 1., z + 4.], v, [1.1, 2.]);
            if i == 1 {
                folk(s, &[(x - 3., z + 6.)], v);
            }
        }
        folk(s, &[(30., 20.), (32., 22.)], top(31., 21.));
    }
}

/// Taghit, under its dune.
pub(super) fn taghit(s: &mut Site) {
    let siege = s.phase == Some("siege");
    let high = |p: Vec2| {
        let crest = 34. + 5. * (0.06 * p.y).sin();
        let dune = ease(26., 84., p.x + 7. * (0.05 * p.y).sin());
        let hill = 6. * ease(34., 14., (p / Vec2::new(0.8, 1.)).length());
        LOW + 0.6 + crest * dune + hill + 0.3 * slow(p, 0.08)
    };
    ground(s, [112., 100.], [104, 92], high, |p, _, _| {
        let sand = ease(20., 34., p.x + 7. * (0.05 * p.y).sin());
        let c = mix([196, 156, 112], [176, 138, 98], 0.5 + 0.8 * slow(p, 0.08));
        let c = mix(
            c,
            [126, 142, 82],
            ease(-30., -42., p.x) * ease(-84., -74., p.x),
        );
        mix(
            c,
            mix([232, 172, 106], [222, 158, 92], 0.5 + 0.8 * slow(p, 0.05)),
            sand,
        )
    });
    for i in 0..56 {
        let (a, b) = ((i % 7) as f32 - 3., (i / 7) as f32 - 3.5);
        let p = Vec2::new(7.4 * a + 1.2 * odd(i), 7. * b + odd(i + 90));
        if (p / Vec2::new(25., 30.)).length() > 1. {
            continue;
        }
        let c = tone([192, 132, 92], (30. * odd(i + 180)) as i32 - 15);
        house(
            s,
            c,
            [p.x, p.y, 6.8, 6.4],
            high(p),
            [1.8, 3.6 + 4. * odd(i + 270)],
        );
    }
    s.taper(
        [206, 146, 102],
        [1., 1., 4., 4.],
        high(Vec2::ZERO) - 1.,
        high(Vec2::ZERO) + 11.,
        [3., 3.],
    );
    palms(s, [84., 92.], 190, high, |p| !(-80. ..-38.).contains(&p.x));
    if siege {
        for i in 0..s.steps(26, 18, 8) {
            let p = Vec2::new(-22. + 44. * odd(i), 48. + 40. * odd(i + 40));
            tent(
                s,
                tone([212, 192, 152], (24. * odd(i)) as i32 - 12),
                p,
                high(p),
            );
            folk(s, &[(p.x + 2.6, p.y - 1.)], high(p));
        }
        let p = Vec2::new(-2., -52.);
        let v = high(p);
        for (x, z, l, w) in [
            (0., -9., 20., 1.4),
            (0., 9., 20., 1.4),
            (-9.4, 0., 1.4, 18.),
            (9.4, 0., 1.4, 18.),
        ] {
            s.block([202, 172, 132], [p.x + x, p.y + z, l, w], v - 0.8, v + 4.4);
        }
        s.block(
            [202, 172, 132],
            [p.x - 6., p.y - 5., 6., 6.],
            v - 0.5,
            v + 7.,
        );
        s.rod(
            OAK,
            Vec3::new(p.x - 6., v + 6.9, p.y - 5.),
            Vec3::new(p.x - 6., v + 11.4, p.y - 5.),
            0.1,
        );
        folk(s, &[(p.x + 3., p.y + 3.), (p.x - 2., p.y + 4.)], v);
    } else {
        for i in 0..7 {
            let p = Vec2::new(36. + 6. * i as f32, 14. + 3. * (0.9 * i as f32).sin());
            folk(s, &[(p.x, p.y)], high(p));
        }
        folk(s, &[(-4., 40.), (-2., 41.)], high(Vec2::new(-3., 40.)));
    }
}

/// The oasis at Gabes, which has got three floors.
pub(super) fn gabes(s: &mut Site) {
    let wet = s.phase == Some("shares");
    let run = |p: Vec2| (p.y - 5. * (0.05 * p.x).sin()).abs();
    let bed = |p: Vec2| (p.x / 15. + 40.).fract() < 0.1 || (p.y / 13. + 40.).fract() < 0.1;
    let high = |p: Vec2| LOW + 1.4 - 0.7 * ease(3., 1.6, run(p)) + 0.2 * slow(p, 0.08);
    ground(s, [112., 96.], [112, 96], high, |p, _, _| {
        if run(p) < 2.2 || bed(p) && run(p) > 4. {
            return if wet { [96, 146, 156] } else { [172, 146, 112] };
        }
        let k = ((p.x / 15. + 40.).floor() + 3. * (p.y / 13. + 40.).floor()) as i32 % 3;
        let c: Colour = [[126, 152, 76], [146, 162, 86], [112, 142, 76]][k as usize];
        if wet { c } else { mix(c, [186, 162, 116], 0.7) }
    });
    let y = LOW + 1.4;
    let free = |p: Vec2| run(p) < 5. || p.x.abs() < 11. && p.y > 0. && p.y < 46.;
    palms(s, [100., 90.], if wet { 190 } else { 90 }, high, free);
    for i in 0..s.steps(if wet { 110 } else { 30 }, if wet { 70 } else { 20 }, 12) {
        let p = Vec2::new(-98. + 196. * odd(i + 500), -90. + 180. * odd(i + 560));
        if !free(p) {
            bush(s, p, high(p), 3.4, i);
            if wet && i % 2 == 0 {
                s.boulder([206, 62, 52], p + Vec2::new(0.8, 0.5), high(p) + 1.9, 0.24);
            }
        }
    }
    for i in 0..s.steps(70, 40, 0) {
        let p = Vec2::new(-10. + 20. * odd(i), 7. + 36. * odd(i + 100));
        if !bed(p) && wet {
            s.boulder([86, 136, 62], p, high(p) - 0.1, 0.42);
        }
    }
    if wet {
        // That man's got a pot with a hole in. When it's empty it's the next person's turn for the river.
        s.block([206, 186, 152], [-6., -5., 5., 2.4], y - 1., y + 0.8);
        s.post(
            [192, 112, 72],
            Vec2::new(-6., -5.),
            &[(0.3, y + 0.7), (0.6, y + 1.3), (0.4, y + 1.8)],
            8,
        );
        folk(
            s,
            &[(-8., -3.6), (-3., 7.), (2., 9.), (6., 20.), (-5., 30.)],
            y,
        );
    } else {
        s.block([196, 192, 186], [-6., -5., 4., 4.], y - 0.6, y + 2.8);
        s.rod(
            [142, 152, 162],
            Vec3::new(-4., y + 0.8, -5.),
            Vec3::new(14., y + 0.3, -3.),
            0.24,
        );
        folk(s, &[(2., 9.), (3.4, 9.6)], y);
    }
}
