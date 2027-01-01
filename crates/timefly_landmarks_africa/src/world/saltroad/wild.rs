//! Salt, and some giraffes who nearly weren't, and two places so empty that the people in them know all the gazelles by name.
use super::*;

const ADDAX: Beast = Beast {
    coat: [236, 226, 206],
    size: [1.5, 1.1, 0.48],
    horns: 0.9,
};
const DAMA: Beast = Beast {
    coat: [206, 122, 76],
    size: [1.4, 1.1, 0.4],
    horns: 0.4,
};

/// Kalala, at Bilma. Every family's got a hole, and it's the same hole their gran had.
pub(super) fn kalala(s: &mut Site) {
    let now = s.phase == Some("now");
    // How deep in a pit you are. They're in rows, more or less, and there's a wall of old salt between.
    let pit = |p: Vec2| {
        let q = p + Vec2::new(2. * (0.11 * p.y).sin(), 2. * (0.1 * p.x).sin());
        let cell = Vec2::new((q.x / 15.).round(), (q.y / 13.).round());
        let seed = ((cell.x + 40.) * 17. + (cell.y + 40.) * 5.) as usize;
        let r = ((q - cell * Vec2::new(15., 13.)) / Vec2::new(5.6, 4.6)).length();
        let open = cell.x.abs() <= 4. && (-4. ..=2.).contains(&cell.y) && !seed.is_multiple_of(9);
        (if open { ease(1.22, 0.78, r) } else { 0. }, seed)
    };
    let high = |p: Vec2| {
        let (deep, _) = pit(p);
        let heap = 1.6 + 1.1 * slow(p, 0.16);
        let works = ease(0.98, 0.8, (p / Vec2::new(78., 68.)).length());
        LOW + 2.8 * (1. - deep) + heap * works * (1. - deep)
    };
    ground(s, [106., 94.], [150, 132], high, |p, _, _| {
        let (deep, seed) = pit(p);
        if deep > 0.9 {
            // They're all different colours. That one's got something living in it.
            return [
                [156, 92, 82],
                [112, 146, 146],
                [206, 196, 186],
                [142, 122, 92],
            ][seed % 4];
        }
        let works = ease(1., 0.8, (p / Vec2::new(78., 68.)).length());
        let sand = mix([236, 196, 140], [222, 172, 116], 0.5 + 0.8 * slow(p, 0.05));
        let dirt = mix([122, 98, 82], [172, 136, 104], 0.5 + 0.8 * slow(p, 0.13));
        mix(sand, mix(dirt, [226, 216, 202], 0.7 * deep), works)
    });
    for i in 0..s.steps(40, 24, 0) {
        let cell = Vec2::new((i % 9) as f32 - 4., (i / 9) as f32 - 3.);
        let p = cell * Vec2::new(15., 13.);
        let p = p - Vec2::new(2. * (0.11 * p.y).sin(), 2. * (0.1 * p.x).sin());
        if pit(p).0 > 0.9 {
            folk(
                s,
                &[(p.x + 1.4, p.y), (p.x - 1.6, p.y + 0.9)],
                high(p) - 0.2,
            );
        }
    }
    let y = LOW + 2.8;
    let n = if now { 26 } else { 80 };
    for i in 0..s.steps(n, n, n / 2) {
        // You press it in a bit of palm tree and it comes out like a sandcastle.
        let p = Vec2::new(-38. + 3.1 * (i % 20) as f32, 62. + 2.8 * (i / 20) as f32);
        s.post(
            [226, 206, 186],
            p,
            &[(0.62, y - 0.4), (0.4, y + 1.1), (0.3, y + 1.2)],
            7,
        );
    }
    for (x, z, h) in [
        (-58., 52., 10.),
        (-64., 46., 8.4),
        (62., 50., 9.),
        (-70., 54., 7.6),
    ] {
        let p = Vec2::new(x, z);
        palm(s, p, high(p), h);
    }
    if now {
        for (x, z) in [(44., 62.), (52., 58.)] {
            let v = high(Vec2::new(x, z));
            mudhouse(s, [206, 166, 122], [x, z, 8., 6.4], v, 2.9);
        }
        for i in 0..5 {
            let p = Vec2::new(-20. + 7. * i as f32, 74.);
            camel(s, p, 0.1, high(p));
        }
        folk(s, &[(-24., 74.), (30., 66.), (34., 64.)], y);
        return;
    }
    for i in 0..s.steps(64, 40, 0) {
        // There's twenty thousand. This is only the front.
        let p = Vec2::new(-46. + 6. * (i % 16) as f32, 71. + 3.4 * (i / 16) as f32);
        if inside(p, [106., 94.], 0.94) {
            camel(s, p, 0.1 * odd(i), high(p));
            if s.near() && i % 2 == 0 {
                s.block(
                    [172, 122, 82],
                    [p.x, p.y, 0.9, 1.3],
                    high(p) + 1.5,
                    high(p) + 2.1,
                );
            }
        }
    }
    for i in 0..18 {
        let p = Vec2::new(-44. + 90. * odd(i), 68. + 6. * odd(i + 40));
        folk(s, &[(p.x, p.y)], high(p));
    }
}

/// Kouré. They've got no fence, and they never did. They only walk about in people's beans.
pub(super) fn koure(s: &mut Site) {
    let now = s.phase == Some("now");
    let high = |p: Vec2| {
        LOW + 1. + 3. * ease(10., -30., p.y + 8. * (0.04 * p.x).sin()) + 0.3 * slow(p, 0.06)
    };
    ground(s, [110., 98.], [84, 74], high, |p, _, _| {
        // It goes stripy: some bushes, and then no bushes, and then some bushes.
        let stripe = (0.16 * p.y + 1.4 * (0.05 * p.x).sin()).sin();
        let dry = mix([216, 152, 98], [196, 126, 80], 0.5 + 0.8 * slow(p, 0.05));
        if p.y < 10. {
            mix(dry, [162, 142, 82], 0.7 * ease(-0.1, 0.6, stripe))
        } else {
            dry
        }
    });
    for i in 0..s.steps(150, 110, 56) {
        let p = Vec2::new(-100. + 200. * odd(i), 8. - 94. * odd(i + 200));
        let stripe = (0.16 * p.y + 1.4 * (0.05 * p.x).sin()).sin();
        if stripe > 0.2 && inside(p, [110., 98.], 0.9) {
            bush(s, p, high(p), 2.6 + 1.6 * odd(i + 3), i);
        }
    }
    for (x, z, h) in [
        (-40., 22., 9.5),
        (20., 16., 8.4),
        (62., 30., 9.),
        (-72., 2., 8.6),
        (4., -34., 8.8),
        (52., -18., 8.2),
    ] {
        let p = Vec2::new(x, z);
        thorn(s, p, high(p), h);
    }
    let n = if now { 21 } else { 5 };
    for i in 0..n {
        let p = if i < 5 {
            Vec2::from(
                [
                    [-33., 24.],
                    [-46., 27.],
                    [26., 19.],
                    [14., 20.],
                    [-37., 16.],
                ][i],
            )
        } else {
            Vec2::new(-78. + 156. * odd(i + 2), -56. + 84. * odd(i + 31))
        };
        giraffe(s, p, TAU * odd(i + 11), high(p));
    }
    for i in 0..18 {
        let p = Vec2::new(-40. + 16. * (i % 6) as f32, 44. + 9. * (i / 6) as f32);
        if inside(p, [110., 98.], 0.86) {
            let v = high(p);
            s.block(
                if now { [122, 152, 72] } else { [196, 166, 92] },
                [p.x, p.y, 13., 1.2],
                v - 0.5,
                v + 0.6,
            );
            s.block(
                [142, 156, 76],
                [p.x, p.y + 3.4, 13., 1.2],
                v - 0.5,
                v + 0.58,
            );
        }
    }
    for i in 0..7 {
        let p = Vec2::new(58. + 7. * (i % 3) as f32, 42. + 8. * (i / 3) as f32);
        hut(s, p, high(p) - 0.1, 2.5);
    }
    if now {
        folk(
            s,
            &[
                (-28., 34.),
                (-26., 35.),
                (-24., 34.),
                (-22., 35.5),
                (4., 40.),
            ],
            high(Vec2::new(-25., 34.)),
        );
    } else {
        // He's cutting it down to sell in the town. It was the giraffes' dinner.
        for i in 0..9 {
            let p = Vec2::new(-6. + 1.8 * (i % 5) as f32, 32. + 2. * (i / 5) as f32);
            let v = high(p);
            s.rod(
                OAK,
                Vec3::new(p.x, v + 0.3, p.y - 1.4),
                Vec3::new(p.x, v + 0.4, p.y + 1.4),
                0.3,
            );
        }
        folk(s, &[(-9., 32.), (6., 31.)], high(Vec2::new(0., 32.)));
    }
}

/// Termit. It's a black wall in the middle of a yellow nothing.
pub(super) fn termit(s: &mut Site) {
    let now = s.phase == Some("now");
    let edge = |p: Vec2| {
        let bay = 13. * (0.05 * p.x).sin() + 6. * (0.13 * p.x + 1.).sin();
        -p.y - 12. - bay
    };
    let high = |p: Vec2| {
        let t = edge(p);
        let rock = 21. * ease(0., 9., t) + 14. * ease(20., 28., t);
        let dune = 3.6 * (0.5 + 0.5 * (0.07 * p.y + 0.03 * p.x + (0.04 * p.x).sin()).sin());
        LOW + 1. + rock + dune * ease(-10., -24., t) + 1.2 * slow(p, 0.11) * ease(9., 14., t)
    };
    ground(s, [116., 104.], [128, 114], high, |p, _, steep| {
        let t = edge(p);
        let sand = mix([242, 196, 126], [226, 166, 98], 0.5 + 0.8 * slow(p, 0.05));
        let rock = mix([92, 78, 74], [62, 54, 54], ease(0.4, 1.4, steep));
        mix(sand, rock, ease(-2., 3., t))
    });
    for i in 0..s.steps(46, 30, 12) {
        let x = -84. + 168. * odd(i);
        let bay = 13. * (0.05 * x).sin() + 6. * (0.13 * x + 1.).sin();
        let p = Vec2::new(x, -8. - bay + 7. * odd(i + 60));
        s.boulder([78, 68, 66], p, high(p) - 0.5, 0.8 + 1.5 * odd(i + 9));
    }
    for (i, (x, t)) in [
        (-52., 12.),
        (-46., 14.),
        (-58., 13.),
        (30., 12.),
        (36., 14.),
    ]
    .into_iter()
    .enumerate()
    {
        // A Barbary sheep. It's got a beard all the way down its front, and it isn't scared of anything except us.
        let bay = 13. * (0.05_f32 * x).sin() + 6. * (0.13_f32 * x + 1.).sin();
        let p = Vec2::new(x, -12. - bay - t);
        let sheep = Beast {
            coat: [196, 146, 98],
            size: [1.4, 1., 0.46],
            horns: 0.5,
        };
        beast(s, sheep, p, 1.3 * i as f32, high(p));
    }
    for i in 0..if now { 6 } else { 24 } {
        let p = Vec2::new(-52. + 104. * odd(i + 5), 38. + 32. * odd(i + 33));
        beast(s, ADDAX, p, 0.3 + 0.7 * odd(i), high(p));
    }
    for i in 0..if now { 4 } else { 11 } {
        let p = Vec2::new(-74. + 46. * odd(i + 3), 16. + 20. * odd(i + 13));
        beast(s, DAMA, p, 3. + 0.6 * odd(i), high(p));
    }
    for (x, z) in [(58., 24.), (61., 26.)] {
        let p = Vec2::new(x, z);
        let cat = Beast {
            coat: [216, 176, 112],
            size: [1.2, 0.8, 0.28],
            horns: 0.,
        };
        beast(s, cat, p, 3., high(p));
    }
    for i in 0..9 {
        let p = Vec2::new(-80. + 20. * i as f32, 20. + 9. * odd(i));
        if inside(p, [116., 104.], 0.84) {
            thorn(s, p, high(p), 4. + 1.6 * odd(i + 2));
        }
    }
    if now {
        for (x, z) in [(8., 26.), (14., 28.), (20., 25.)] {
            let p = Vec2::new(x, z);
            tent(s, [122, 142, 96], p, high(p));
        }
        for i in 0..4 {
            let p = Vec2::new(4. + 6. * i as f32, 34.);
            camel(s, p, 0.3, high(p));
        }
        folk(
            s,
            &[(10., 31.), (12., 31.6), (17., 31.)],
            high(Vec2::new(13., 31.)),
        );
    }
}

/// Gadabedji. It's where everybody was going to be safe, and then it took sixty years.
pub(super) fn gadabedji(s: &mut Site) {
    let phase = s.phase.unwrap_or("herds");
    let pond = |p: Vec2| ((p - Vec2::new(26., 18.)) / Vec2::new(30., 15.)).length();
    let high = |p: Vec2| {
        LOW + 1.5 * ease(0.9, 1.3, pond(p)) + (0.5 + 0.4 * slow(p, 0.05)) * ease(1., 1.6, pond(p))
    };
    ground(s, [112., 100.], [90, 80], high, |p, _, _| {
        if pond(p) < 0.98 {
            return [142, 132, 102];
        }
        let grass = mix([222, 186, 112], [202, 158, 88], 0.5 + 0.8 * slow(p, 0.05));
        mix([146, 152, 82], grass, ease(1., 1.7, pond(p)))
    });
    let free = |p: Vec2| pond(p) > 1.4 && !(p.y > 40. && p.x.abs() < 40.) && p.length() > 12.;
    thorns(s, [112., 100.], 64, &high, &free);
    let dry = Vec2::new(-22., 4.);
    thorn(s, dry, high(dry), 10.5);
    if phase != "empty" {
        for i in 0..8 {
            let p = if i < 3 {
                Vec2::from([[-16., 8.], [-29., 9.], [-25., -3.]][i])
            } else {
                Vec2::new(-34. + 11. * i as f32, 42. + 9. * odd(i))
            };
            giraffe(s, p, TAU * odd(i + 11), high(p));
        }
    }
    match phase {
        "herds" => {
            for i in 0..16 {
                let p = Vec2::new(-6. + 50. * odd(i + 5), 40. + 22. * odd(i + 33));
                // An oryx. If you look at him sideways he's only got one.
                let oryx = Beast {
                    coat: [238, 226, 206],
                    size: [1.7, 1.2, 0.5],
                    horns: 1.1,
                };
                beast(s, oryx, p, 0.3 + 0.7 * odd(i), high(p));
            }
            for i in 0..8 {
                let p = Vec2::new(-58. + 24. * odd(i + 3), 26. + 20. * odd(i + 13));
                beast(s, DAMA, p, 3. + 0.6 * odd(i), high(p));
            }
            for i in 0..5 {
                let p = Vec2::new(66. + 9. * odd(i), -8. + 7. * i as f32);
                let v = high(p);
                bird(s, [62, 56, 54], p, 2. * odd(i), v, 1.1);
            }
        }
        "empty" => {
            for i in 0..26 {
                let p = Vec2::new(-30. + 76. * odd(i), 36. + 24. * odd(i + 9));
                cow(s, p, TAU * odd(i + 4), high(p), i);
            }
            for i in 0..14 {
                let p = Vec2::new(-60. + 30. * odd(i), 24. + 26. * odd(i + 19));
                s.post(
                    [142, 112, 86],
                    p,
                    &[(0.34, high(p) - 0.3), (0.26, high(p) + 0.8)],
                    6,
                );
            }
        }
        _ => {
            // They came in a box with no lid. It was eight hundred kilometres, and they all looked out the whole way.
            for (k, x) in [-14., -4.].into_iter().enumerate() {
                let p = Vec2::new(x, 62.);
                let v = high(p);
                for i in 0..s.steps(6, 6, 2) {
                    let h = v + 0.5 + 0.75 * i as f32;
                    s.block(OAK, [x - 1.7, 62., 0.12, 5.], h, h + 0.3);
                    s.block(OAK, [x + 1.7, 62., 0.12, 5.], h, h + 0.3);
                    if k == 1 {
                        s.block(OAK, [x, 64.5, 3.4, 0.12], h, h + 0.3);
                    }
                }
                for (a, b) in [(-1.7, -2.5), (1.7, -2.5), (-1.7, 2.5), (1.7, 2.5)] {
                    s.block(OAK, [x + a, 62. + b, 0.24, 0.24], v - 0.3, v + 5.);
                }
            }
            folk(
                s,
                &[(-10., 66.), (-8.4, 66.4), (2., 63.), (6., 64.), (8., 62.)],
                high(Vec2::new(0., 65.)),
            );
        }
    }
    for i in 0..5 {
        let p = Vec2::new(-74. + 8. * (i % 3) as f32, -14. - 9. * (i / 3) as f32);
        hut(s, p, high(p) - 0.1, 2.3);
    }
}
