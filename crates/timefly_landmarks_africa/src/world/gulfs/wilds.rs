//! A crack, a road, and a beach with a great many people's dinners on it.
use super::*;

/// Ras Mohammed: a salt creek with trees standing in it, and a crack in the ground with sea at the bottom.
pub(super) fn ras(s: &mut Site) {
    let crack = s.phase == Some("crack");
    let bank = |p: Vec2| (p.y - 16. - 5. * (0.045 * p.x).sin()).abs();
    let slit = |p: Vec2| {
        let off = (p.y + 30. - 3. * (0.13 * p.x).sin() - 0.1 * p.x).abs();
        off + 0.5 * (p.x.abs() - 22.).max(0.)
    };
    let high = |p: Vec2| {
        let land = 1.3 * ease(8., 14., bank(p)) + 1.4 * ease(-8., -40., p.y) + 0.2 * slow(p, 0.1);
        LOW + 0.1 + land
    };
    ground(s, [104., 84.], [104, 84], high, |p, _, _| {
        if crack && slit(p) < 1.3 {
            return [84, 68, 56];
        }
        if bank(p) < 9.5 {
            return mix(WATER, [122, 162, 142], 0.5 + 0.5 * slow(p, 0.16));
        }
        mix([222, 192, 148], [196, 162, 120], 0.5 + 0.6 * slow(p, 0.07))
    });
    for i in 0..s.steps(64, 40, 16) {
        let x = -72. + 144. * odd(i);
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(
            x,
            16. + 5. * (0.045 * x).sin() + side * (3.5 + 4.6 * odd(i + 90)),
        );
        mangrove(s, p, LOW + 0.1, 2.6 + 1.9 * odd(i + 190));
    }
    if crack {
        gash(s, &high);
        // It's only a fox. It's come to see if there's fish in it.
        let b = Beast {
            coat: [206, 162, 112],
            size: [0.7, 0.4, 0.2],
            horns: 0.2,
        };
        let p = Vec2::new(6., -24.);
        beast(s, b, p, 1.4, high(p));
        folk(
            s,
            &[(-8., -24.), (-9.6, -23.6), (14., -23.)],
            high(Vec2::new(-8., -24.)),
        );
    }
    for i in 0..5 {
        let p = Vec2::new(-30. + 15. * i as f32, 13. + 4. * odd(i));
        bird(s, [236, 234, 226], p, 1. + i as f32, LOW + 0.1, 0.7);
    }
    for i in 0..s.steps(26, 16, 7) {
        let p =
            Vec2::from_angle(TAU * odd(i + 40)) * Vec2::new(78., 62.) * (0.4 + 0.5 * odd(i + 60));
        if bank(p) > 15. && slit(p) > 6. {
            s.boulder([202, 176, 138], p, high(p) - 0.2, 0.5 + 0.9 * odd(i));
        }
    }
}

/// The crack, with straight sides, and sea a long way down where there oughtn't to be any.
fn gash(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    let n = 14;
    for i in 0..n {
        let x = -20. + 40. * (i as f32 + 0.5) / n as f32;
        let z = -30. + 3. * (0.13 * x).sin() + 0.1 * x;
        let y = high(Vec2::new(x, z));
        let w = 0.5 + 0.8 * (1. - (x / 21.).abs());
        s.block([46, 86, 102], [x, z, 2.95, 2. * w], y - 0.3, y + 0.1);
        for d in [-1., 1.] {
            let c = tone([196, 162, 122], (18. * odd(i + 9)) as i32 - 12);
            s.block(
                c,
                [x, z + d * (w + 0.5), 2.95, 1.],
                y - 0.5,
                y + 0.16 + 0.12 * odd(i),
            );
        }
    }
}

/// It stands in the sea and drinks it, and then it sweats the salt out through its leaves.
fn mangrove(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(OAK, p, &[(0.16, lo - 0.3), (0.1, lo + 0.6 * h)], 5);
    s.post(
        [92, 126, 82],
        p,
        &[
            (0.25 * h, lo + 0.36 * h),
            (0.52 * h, lo + 0.62 * h),
            (0.36 * h, lo + 0.88 * h),
            (0., lo + h),
        ],
        7,
    );
    if s.near() {
        for i in 0..6 {
            // Its roots come up for air.
            let v = p + Vec2::from_angle(1.05 * i as f32) * (0.5 + 0.9 * odd(i + 3));
            s.block(OAK, [v.x, v.y, 0.06, 0.06], lo - 0.1, lo + 0.32);
        }
    }
}

/// Widan el-Faras, the Horse's Ears: two black lumps of hill, and the first road anybody ever made.
pub(super) fn widan(s: &mut Site) {
    let work = s.phase == Some("work");
    let ear = |p: Vec2, x: f32| ((p - Vec2::new(x, -44.)) / Vec2::new(25., 21.)).length();
    let ears = |p: Vec2| ear(p, -30.).min(ear(p, 24.));
    let high = |p: Vec2| {
        let bench = 12. * ease(-8., -32., p.y) * ease(82., 54., p.x.abs());
        let up = 17. * ease(1., 0.46, ears(p));
        LOW + 0.2 + bench + up + 0.4 * slow(p, 0.09)
    };
    ground(s, [124., 104.], [100, 84], high, |p, _, steep| {
        let dark = ease(1.1, 0.9, ears(p) + 0.1 * slow(p, 0.3));
        let low = mix(sandy(p), [192, 146, 106], 1.5 * steep);
        mix(
            low,
            mix([74, 70, 70], [98, 88, 82], 0.5 + slow(p, 0.3)),
            dark,
        )
    });
    for i in 0..s.steps(60, 36, 14) {
        let p = Vec2::new(-62. + 120. * odd(i), -30. + 22. * odd(i + 80));
        s.boulder(
            tone([82, 78, 78], (20. * odd(i)) as i32 - 8),
            p,
            high(p) - 0.2,
            0.5 + 1.1 * odd(i + 160),
        );
    }
    // Slabs, and where they ran out of slabs, trees that had turned to stone. It was all just lying about.
    let n = s.steps(46, 30, 15);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let p = Vec2::new(-4. + 46. * t * t, -20. + 96. * t);
        let long = 102. / n as f32;
        let log = i % 4 == 2;
        let c: Colour = if log {
            [146, 102, 82]
        } else {
            tone([212, 192, 156], (24. * odd(i)) as i32 - 12)
        };
        let y = high(p);
        if !work && odd(i + 400) < 0.25 {
            continue;
        }
        s.placed(p, -(0.9 * t).atan(), |s| {
            s.block(
                c,
                [0., 0., 2.4, 0.94 * long],
                y - 0.6,
                y + 0.3 + 0.06 * odd(i + 2),
            );
        });
    }
    if work {
        // It's for the king's floor. It's a hundred kilometres away and he wants it black.
        let p = Vec2::new(5., 23.);
        let y = high(p) + 0.34;
        s.block(OAK, [p.x, p.y, 1.5, 3.2], y, y + 0.3);
        s.block([78, 74, 76], [p.x, p.y, 1.3, 2.2], y + 0.3, y + 1.4);
        let all = (0..10)
            .map(|i| {
                (
                    6.6 + 0.16 * i as f32 + 1.2 * (i % 2) as f32,
                    27. + 0.9 * i as f32,
                )
            })
            .collect::<Vec<_>>();
        folk(s, &all, y - 0.3);
        for (x, z) in [
            (-46., 10.),
            (-38., 16.),
            (-50., 20.),
            (-40., 26.),
            (-54., 30.),
        ] {
            let at = Vec2::new(x, z);
            let y = high(at);
            s.post([196, 176, 142], at, &[(2.4, y - 0.2), (2.4, y + 1.2)], 10);
            s.post([176, 156, 108], at, &[(2.6, y + 1.2), (0., y + 2.6)], 10);
        }
        folk(
            s,
            &[(-16., -22.), (-14., -20.), (8., -24.)],
            high(Vec2::new(-15., -21.)),
        );
    } else {
        let y = high(Vec2::new(-6., 30.));
        folk(s, &[(-6., 30.), (-7.4, 31.)], y);
    }
}

/// Zaranik: a strip of sand with the sea on one side (`-z`) and a flat lake on the other.
pub(super) fn zaranik(s: &mut Site) {
    let phase = s.phase.unwrap_or("hide");
    let shore = |x: f32| 8. + 5. * (0.05 * x).sin();
    let high = |p: Vec2| {
        LOW + 0.05
            + 1.7 * ease(shore(p.x), shore(p.x) - 20., p.y)
            + 0.5 * ease(-20., -40., p.y) * (1. + slow(p, 0.1))
    };
    ground(s, [124., 92.], [90, 66], high, |p, _, _| {
        let off = p.y - shore(p.x);
        if off > 0. {
            return mix([142, 176, 162], WATER, off / 26.);
        }
        mix(
            [196, 186, 156],
            mix(SAND, [232, 214, 176], 0.5 + 0.6 * slow(p, 0.09)),
            -off / 7.,
        )
    });
    for i in 0..s.steps(70, 44, 18) {
        let p = Vec2::new(-82. + 164. * odd(i), 20. + 40. * odd(i + 120));
        let c = [[242, 172, 168], [248, 206, 200]][i % 2];
        if (p / Vec2::new(124., 92.)).length() < 0.74 {
            bird(s, c, p, TAU * odd(i + 240), LOW, 1.);
        }
    }
    let n = if phase == "birds" { 46 } else { 12 };
    for i in 0..s.steps(n, n / 2, n / 5) {
        // They've flown all the way across the sea with little fat wings. They've just sat down.
        let p = Vec2::new(-60. + 120. * odd(i + 31), -34. + 26. * odd(i + 331));
        let y = high(p);
        s.post(
            [156, 122, 84],
            p,
            &[(0.12, y), (0.3, y + 0.16), (0.2, y + 0.34), (0., y + 0.42)],
            6,
        );
    }
    for i in 0..s.steps(40, 24, 10) {
        let p = Vec2::new(-80. + 160. * odd(i + 71), -46. + 34. * odd(i + 171));
        s.post(
            [122, 138, 92],
            p,
            &[
                (0.5, high(p) - 0.1),
                (0.7, high(p) + 0.4),
                (0., high(p) + 0.8),
            ],
            6,
        );
    }
    match phase {
        "king" => {
            for (i, (x, z)) in [(-14., -18.), (-4., -24.), (8., -19.), (18., -25.)]
                .into_iter()
                .enumerate()
            {
                let p = Vec2::new(x, z);
                let c = [[226, 218, 196], [176, 62, 56]][i % 2];
                s.post(
                    c,
                    p,
                    &[
                        (2.9, high(p) - 0.1),
                        (2.7, high(p) + 2.),
                        (0., high(p) + 4.4),
                    ],
                    8,
                );
            }
            let p = Vec2::new(0., -9.);
            s.block(OAK, [p.x, p.y, 5., 1.3], high(p) + 0.7, high(p) + 0.85);
            for i in 0..4 {
                let x = -1.8 + 1.2 * i as f32;
                s.block(
                    [172, 182, 186],
                    [x, p.y, 0.8, 0.3],
                    high(p) + 0.84,
                    high(p) + 1.,
                );
            }
            folk(
                s,
                &[
                    (-1.6, -10.6),
                    (0., -10.7),
                    (1.6, -10.6),
                    (4., -9.),
                    (-4., -9.),
                ],
                high(p),
            );
        }
        "hide" => {
            let p = Vec2::new(4., -4.);
            let y = high(p);
            s.block(OAK, [p.x, p.y, 7., 3.4], y + 0.8, y + 3.3);
            s.block([126, 102, 76], [p.x, p.y, 7.8, 4.2], y + 3.3, y + 3.6);
            s.block(DARK, [p.x, p.y + 1.72, 5.8, 0.1], y + 2.1, y + 2.5);
            for (x, z) in [(1., -5.4), (7., -5.4), (1., -2.6), (7., -2.6)] {
                s.block(OAK, [x, z, 0.3, 0.3], y - 0.6, y + 0.9);
            }
            for i in 0..4 {
                let p = Vec2::new(44. + 9. * i as f32, -14. - 3. * (i % 2) as f32);
                s.post(
                    [244, 244, 242],
                    p,
                    &[(3.6, high(p) - 0.3), (0., high(p) + 2.8)],
                    10,
                );
            }
            folk(
                s,
                &[(4., -8.), (5.4, -8.2), (40., -12.)],
                high(Vec2::new(4., -8.)),
            );
        }
        _ => {}
    }
}
