//! Places that are mostly rock, with people stuck on.
use super::*;

/// Maaloula. The rock opened up to let somebody through. Everybody says so. They still talk the way people talked when it
/// happened, so they'd know.
pub(super) fn maaloula(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [140., 130.];
    let crack = |y: f32| 34. + 9. * (0.06 * y).sin();
    let front = |x: f32| -34. + 9. * (0.03 * x).sin() + 4. * (0.09 * x).sin();
    let high = move |p: Vec2| {
        let side = ease(136., 112., p.x.abs()) * ease(-126., -100., p.y) * ease(126., 100., p.y);
        let back = front(p.x) - p.y;
        let slope = 26. * ease(58., -30., p.y);
        let wall = 46. * ease(0., 5., back) + 6. * slow(p, 0.05) * ease(4., 20., back);
        let split = ease(4.2, 7., (p.x - crack(p.y)).abs() + 0.02 * back);
        LOW + side * (4. + slope + wall * split)
    };
    ground(s, half, [140, 130], high, |p, _, steep| {
        if steep > 0.9 {
            let band = slow(Vec2::new(0.3 * p.x, p.y), 0.16);
            return mix([222, 192, 150], [176, 142, 108], 0.5 + 0.9 * band);
        }
        if (p.x - crack(p.y)).abs() < 4. && p.y < 0. {
            return [226, 206, 172];
        }
        mix(
            [206, 178, 138],
            [166, 156, 106],
            ease(20., 60., p.y) * (0.6 + 0.6 * slow(p, 0.05)),
        )
    });
    // The houses, going up like an upstairs with no downstairs.
    let paint: [Colour; 5] = [
        [226, 206, 166],
        [232, 222, 200],
        [122, 166, 202],
        [226, 186, 112],
        [216, 196, 160],
    ];
    for i in 0..96 {
        let (col, row) = ((i % 16) as f32, (i / 16) as f32);
        let p = Vec2::new(
            -98. + 12.4 * col + 4. * odd(i),
            40. - 12.4 * row + 3. * odd(i + 200),
        );
        if (p.x - crack(p.y)).abs() < 11. || p.y < front(p.x) + 7. || (p.x > 42. && p.y < 4.) {
            continue;
        }
        let g = high(p);
        let h = if now {
            5. + 3. * odd(i + 9)
        } else {
            3.4 + odd(i + 9)
        };
        let c = if now {
            paint[i % 5]
        } else {
            tone([212, 184, 142], (i as i32 * 7) % 17 - 8)
        };
        s.block(c, [p.x, p.y, 10.4, 9.6], g - 5., g + h);
        s.block(
            tone([196, 170, 130], (i as i32 * 5) % 11 - 5),
            [p.x, p.y, 9.6, 8.8],
            g + h - 0.1,
            g + h + 0.1,
        );
        for k in [-2.6, 2.6] {
            s.light(
                SHADE,
                Vec3::new(p.x + k, g + h - 2.4, p.y + 4.84),
                Vec2::Y,
                [1.1, 1.5],
                true,
            );
        }
    }
    // Saint Thecla's. She's in the cave at the back, and there's a tree growing out sideways, and it's fine.
    let p = Vec2::new(66., -14.);
    let g = high(p);
    let c: Colour = [226, 206, 166];
    for (f, l, w) in [(0., 44., 24.), (1., 40., 19.), (2., 34., 14.)] {
        if !now && f > 0. {
            continue;
        }
        let y = g + 5. * f;
        s.block(
            tone(c, 3 * f as i32),
            [p.x, p.y - 2.5 * f, l, w],
            y - 9.,
            y + 5.,
        );
        for i in 0..9 {
            let x = p.x - 0.44 * l + 0.11 * l * i as f32;
            s.light(
                SHADE,
                Vec3::new(x, y + 1.2, p.y - 2.5 * f + 0.5 * w + 0.04),
                Vec2::Y,
                [1.6, 2.8],
                true,
            );
        }
    }
    let top = g + if now { 15. } else { 5. };
    let q = Vec2::new(p.x, p.y - if now { 5. } else { 2. });
    s.post(tone(c, 7), q, &[(3.6, top - 0.5), (3.6, top + 2.2)], 10);
    s.dome_on(
        if now { [122, 166, 196] } else { tone(c, 9) },
        q.to_array(),
        top + 2.1,
        3.5,
        3.1,
    );
    s.block([232, 226, 206], [q.x, q.y, 0.2, 0.2], top + 5., top + 7.);
    s.block([232, 226, 206], [q.x, q.y, 1.1, 0.2], top + 6., top + 6.25);
    crowd(
        s,
        if now { 8 } else { 6 },
        [crack(20.), 24., 5., 30.],
        high(Vec2::new(crack(20.), 24.)),
    );
    for i in 0..4 {
        let z = 30. - 9. * i as f32;
        let p = Vec2::new(crack(z) - 2., z);
        beast(s, DONKEY, p, 1.5, high(p));
    }
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::new(-100. + 200. * odd(i + 20), 56. + 40. * odd(i + 120));
        bush(s, p, high(p), 4. + 2. * odd(i), i);
    }
    let p = Vec2::new(-40., -84.);
    bush(s, p, high(p), 14., 1);
}

/// Arwad. It's an island and it's full. There isn't a gap. If you want to sit down somebody's got to stand up.
pub(super) fn arwad(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [360., 370.];
    let isle = |p: Vec2| {
        let a = p.y.atan2(p.x);
        (p / Vec2::new(255., 285.)).length() + 0.05 * (3. * a + 0.6).sin() + 0.03 * (7. * a).sin()
    };
    // The bit where the boats go. There's two of it.
    let port = |p: Vec2| {
        let a = ((p - Vec2::new(75., -232.)) / Vec2::new(112., 96.)).length();
        let b = ((p - Vec2::new(222., -70.)) / Vec2::new(92., 86.)).length();
        a.min(b)
    };
    let high = move |p: Vec2| {
        let land = ease(1.03, 0.97, isle(p)) * ease(0.95, 1.05, port(p));
        LOW + land * (2. + 6. * ease(0.9, 0.2, ((p + Vec2::new(60., -10.)) / 220.).length()))
    };
    ground(s, half, [120, 124], high, |p, y, _| {
        if y < LOW + 0.4 {
            return if port(p) < 1. {
                [86, 146, 166]
            } else {
                mix([86, 160, 176], [42, 98, 138], ease(1., 1.3, isle(p)))
            };
        }
        mix([214, 194, 156], [186, 162, 126], 0.5 + 0.9 * slow(p, 0.04))
    });
    let c: Colour = [216, 196, 156];
    let fort = Vec2::new(-118., 0.);
    let n = s.steps(360, 230, 70);
    for i in 0..n {
        let p = Vec2::from_angle(2.4 * i as f32)
            * ((i as f32 + 0.5) / n as f32).sqrt()
            * Vec2::new(238., 268.);
        if isle(p) > 0.94 || port(p) < 1.13 || (p - fort).length() < 46. {
            continue;
        }
        let g = high(p);
        let bit = odd(i + 11);
        let h = if now { 5. + 8. * bit } else { 3.6 + 2.6 * bit };
        let w = if s.near() { 1. } else { 1.8 };
        let c = tone(c, (i as i32 * 7) % 23 - 11);
        s.placed(p, 0.4 + 0.4 * slow(p, 0.01), |s| {
            s.block(c, [0., 0., w * (10. + 3. * odd(i)), w * 9.6], g - 2., g + h);
            if s.full() {
                for f in 0..(h / 3.3) as usize {
                    for k in [-1., 1.] {
                        s.light(
                            SHADE,
                            Vec3::new(2.4 * k, g + 0.9 + 3.2 * f as f32, 4.84),
                            Vec2::Y,
                            [1.2, 1.7],
                            false,
                        );
                    }
                }
            }
        });
    }
    // The fort. Some knights stayed in here for eleven years after everybody else had gone home.
    s.placed(fort, 0.6, |s| {
        let g = LOW + 8.;
        let c = tone(c, -16);
        for k in [-1., 1.] {
            s.block(c, [0., 23. * k, 56., 5.], g - 3., g + 11.);
            s.block(c, [26. * k, 0., 5., 44.], g - 3., g + 11.);
            s.merlons(
                c,
                [Vec2::new(-27., 24.6 * k), Vec2::new(27., 24.6 * k)],
                g + 11.,
                2.8,
                [1.6, 1.3, 0.8],
            );
            for j in [-1., 1.] {
                s.post(
                    tone(c, 7),
                    Vec2::new(27. * k, 24. * j),
                    &[(6.6, g - 3.), (6., g + 14.)],
                    10,
                );
            }
        }
        s.light(SHADE, Vec3::new(0., g, 25.54), Vec2::Y, [3.6, 5.6], true);
    });
    // The old wall, by the sea. Somebody piled it up with blocks as big as a shed, and it's still telling the waves off.
    for i in 0..s.steps(46, 34, 16) {
        let a = 1.1 + 3.3 * i as f32 / s.steps(46, 34, 16) as f32;
        let p = Vec2::from_angle(a) * Vec2::new(246., 274.);
        let bit = odd(i + 5);
        if now && bit < 0.45 {
            continue;
        }
        s.placed(p, a - 0.5 * PI, |s| {
            let h = if now { 3. + 6. * bit } else { 9. };
            s.block(
                tone(c, -22 + (12. * bit) as i32),
                [0., 0., 730. / s.steps(46, 34, 16) as f32, 5.],
                LOW - 1.,
                LOW + 1. + h,
            );
        });
    }
    let boats = if now { 30 } else { 12 };
    for i in 0..boats {
        let t = i as f32 / boats as f32;
        let p = if i % 2 == 0 {
            Vec2::new(20. + 120. * t, -206. + 36. * odd(i))
        } else {
            Vec2::new(170. + 44. * odd(i), -116. + 100. * t)
        };
        if port(p) > 0.86 {
            continue;
        }
        let c = [
            [236, 232, 222],
            [72, 132, 186],
            [206, 82, 62],
            [86, 146, 112],
        ][i % 4];
        s.placed(p, 0.7 + 2. * odd(i + 3), |s| {
            s.taper(c, [0., 0., 7., 2.2], LOW - 0.2, LOW + 1.3, [9.4, 3.2]);
            s.rod(
                OAK,
                Vec3::new(0.6, LOW + 1., 0.),
                Vec3::new(0.6, LOW + 8., 0.),
                0.14,
            );
            if !now {
                s.taper(
                    [232, 222, 200],
                    [0.9, 0., 0.14, 3.4],
                    LOW + 2.,
                    LOW + 7.6,
                    [0.1, 0.6],
                );
            }
        });
    }
    crowd(
        s,
        if now { 24 } else { 16 },
        [60., -122., 60., 8.],
        high(Vec2::new(60., -122.)) + 0.1,
    );
    let p = Vec2::new(-62., 100.);
    bush(s, p, high(p), 20., 1);
}

/// Tartus. It's a church with shoulders. They built it strong because people kept coming round.
pub(super) fn tartus(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [80., 76.], 3., |p| {
        let yard = mix([216, 202, 174], [196, 180, 150], 0.5 + 0.9 * slow(p, 0.06));
        mix(
            yard,
            [136, 152, 86],
            ease(40., 52., p.x.abs().max(1.1 * p.y.abs())),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [222, 198, 154];
    // +x is east, where the round ends are.
    s.block(c, [0., 0., 38., 32.], y - 1., y + 11.);
    s.block(tone(c, 5), [-0.4, 0., 39., 12.6], y + 10., y + 17.);
    s.taper(
        tone(c, -7),
        [-0.4, 0., 40., 13.4],
        y + 17.,
        y + 19.4,
        [38.6, 2.],
    );
    for k in [-1., 1.] {
        s.taper(
            tone(c, -7),
            [0., 11.2 * k, 38.6, 10.6],
            y + 10.95,
            y + 12.6,
            [38., 6.],
        );
        s.block(tone(c, 7), [16.6, 15.6 * k, 9., 7.6], y - 1., y + 14.);
        for i in 0..4 {
            let x = -14. + 8. * i as f32;
            s.block(tone(c, 9), [x - 4., 16.4 * k, 1.7, 1.8], y - 1., y + 9.4);
            let at = Vec3::new(x, y + 4.4, 16.04 * k);
            s.light(SHADE, at, Vec2::new(0., k), [1.2, 4.2], true);
        }
        s.post(
            tone(c, 4),
            Vec2::new(19., 10.6 * k),
            &[(3.4, y - 1.), (3.4, y + 9.)],
            10,
        );
    }
    s.post(
        tone(c, 4),
        Vec2::new(19.4, 0.),
        &[(4.9, y - 1.), (4.9, y + 13.)],
        12,
    );
    // The front. Five windows, and the top one's the best, and there's nobody in it.
    let west = -Vec2::X;
    let at = |z: f32, h: f32, x: f32| Vec3::new(x, y + h, z);
    s.light(SHADE, at(0., 0., -19.94), west, [4., 6.4], true);
    for z in [-10.6, 10.6] {
        s.light(SHADE, at(z, 3.6, -19.04), west, [1.6, 5.], true);
    }
    for (z, h) in [(-2.1, 8.2), (2.1, 8.2), (0., 12.4)] {
        s.light(SHADE, at(z, h, -19.94), west, [1.7, 3.3], true);
    }
    if now {
        // It's a museum. There's a coffin in the garden with a face on. I said good morning. You never know.
        for i in 0..6 {
            let p = Vec2::new(-34. + 9. * i as f32, 30.);
            s.taper(
                [206, 200, 190],
                [p.x, p.y, 2., 4.4],
                y - 0.2,
                y + 1.1,
                [1.5, 4.],
            );
            s.boulder([216, 210, 200], p + Vec2::new(0., -1.3), y + 0.8, 0.5);
        }
        for i in 0..5 {
            palm(s, Vec2::new(-44. + 18. * i as f32, 42.), y, 7.5);
        }
        crowd(s, 9, [-34., 0., 16., 30.], y);
    } else {
        for i in 0..11 {
            let a = TAU * i as f32 / 11. + 0.3;
            let p = Vec2::from_angle(a) * Vec2::new(56., 50.);
            if p.x < -40. && p.y.abs() < 18. {
                continue;
            }
            s.placed(p, a, |s| {
                s.block(
                    tone(c, (i as i32 * 5) % 15 - 9),
                    [0., 0., 12., 15.],
                    y - 3.,
                    y + 6. + 2. * odd(i),
                );
                s.light(SHADE, Vec3::new(-6.04, y, 0.), -Vec2::X, [2., 3.2], true);
            });
        }
        crowd(s, 26, [-34., 0., 18., 30.], y);
        beast(
            s,
            Beast {
                coat: [226, 220, 210],
                size: [1.9, 1.3, 0.6],
                horns: 0.,
            },
            Vec2::new(-36., 18.),
            0.4,
            y,
        );
    }
    bush(s, Vec2::new(46., 54.), LOW + 2.2, 23., 1);
}
