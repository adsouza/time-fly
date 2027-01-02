//! The tall ones.
use super::*;

const GREY: Colour = [176, 156, 134];
const DUSK: Colour = [122, 104, 92];
const MUD: Colour = [206, 164, 118];

/// Thula. There's a town, and a rock over the town, and a castle on the rock, and there's stairs. I asked a man how many
/// stairs and he said, all of them.
pub(super) fn thula(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [180., 170.];
    let brink = |x: f32| {
        -46. + 9. * (0.022 * x).sin()
            + 4. * (0.07 * x).sin()
            + 3. * (0.15 * x + 1.).sin()
            + 2. * (0.33 * x).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(176., 146., p.x.abs()) * ease(-166., -136., p.y) * ease(166., 140., p.y);
        let back = brink(p.x) - p.y;
        LOW + side
            * (5.
                + 16. * ease(90., 0., -back)
                + 78. * ease(-1., 7., back)
                + 3. * slow(p, 0.05) * ease(10., 30., back))
    };
    ground(s, half, [150, 130], high, |p, y, steep| {
        if steep > 1. {
            return mix(
                [196, 168, 138],
                [156, 128, 104],
                ease(LOW + 20., LOW + 96., y),
            );
        }
        mix(
            [186, 166, 132],
            [152, 152, 98],
            ease(70., 130., p.y) * (0.6 + 0.6 * slow(p, 0.05)),
        )
    });
    for i in 0..66 {
        let (col, row) = ((i % 13) as f32, (i / 13) as f32);
        let p = Vec2::new(
            -112. + 17.6 * col + 5. * odd(i),
            -22. + 21. * row + 5. * odd(i + 90),
        );
        if (p - Vec2::new(18., 42.)).length() < 25. || (p.x - 18.).abs() < 8. && p.y > 40. {
            continue;
        }
        let floors = (if now { 3. } else { 2. }) + (2.9 * odd(i + 7)).floor();
        tall(
            s,
            tone(GREY, (i as i32 * 7) % 21 - 10),
            p,
            0.5 * PI * (i % 4) as f32 + 0.16 * odd(i),
            [9.4, 8.6],
            [high(p), floors],
        );
    }
    // The pool. It's got steps all the way down, for when the water's short, and by now it's very good at being a mirror.
    let p = Vec2::new(18., 42.);
    let y = high(p) + 1.;
    for i in 0..5 {
        let r = 17. - 2. * i as f32;
        s.ring_steps(p, r, y - 0.62 * i as f32);
    }
    s.block([86, 146, 142], [p.x, p.y, 16., 16.], y - 6., y - 2.7);
    // The wall round the bottom, with a gate.
    for i in 0..22 {
        let x = -126. + 12. * i as f32;
        let z = 92. - 0.0012 * x * x + 9. * (0.03 * x).sin();
        if (x - 18.).abs() < 7. {
            continue;
        }
        let y = high(Vec2::new(x, z));
        let worn = if now { 3. * odd(i) } else { 0. };
        s.block(tone(GREY, -14), [x, z, 12.2, 3.], y - 4., y + 6. - worn);
        if i % 4 == 1 {
            s.post(
                tone(GREY, -6),
                Vec2::new(x, z + 1.),
                &[(4., y - 4.), (3.5, y + 9. - worn)],
                10,
            );
        }
    }
    // The stairs, going up sideways.
    for i in 0..s.steps(46, 30, 12) {
        let t = i as f32 / s.steps(46, 30, 12) as f32;
        let x = -60. + 88. * t;
        let p = Vec2::new(x, brink(x) + 5. - 7. * t);
        let y = LOW + 21. + 78. * t;
        s.block(tone(GREY, 16), [p.x, p.y, 4., 7.], y - 9., y);
    }
    let y = LOW + 99.;
    for (i, (x, l)) in [(-36., 30.), (8., 24.), (54., 34.)].into_iter().enumerate() {
        let z = brink(x) - 20. - 3. * i as f32;
        if now {
            s.broken(tone(GREY, -8), [x, z, l, 2.], y - 3., 5.);
            rooms(s, tone(GREY, -8), [x, z - 14., 0.8 * l, 14.], y, 2.2);
        } else {
            s.block(tone(GREY, -8), [x, z, l, 2.], y - 3., y + 5.);
            tall(
                s,
                tone(GREY, -4),
                Vec2::new(x, z - 12.),
                0.,
                [12., 10.],
                [y, 3.],
            );
        }
    }
    let p = Vec2::new(30., -74.);
    s.post(tone(GREY, 4), p, &[(4.4, y - 3.), (3.7, y + 13.)], 12);
    crowd(
        s,
        if now { 16 } else { 22 },
        [18., 62., 12., 18.],
        high(Vec2::new(18., 70.)),
    );
    for i in 0..6 {
        let p = Vec2::new(14. + 9. * odd(i), 112. + 7. * i as f32);
        beast(s, DONKEY, p, 1.5, high(p));
    }
    for i in 0..s.steps(24, 16, 5) {
        let p = Vec2::new(-110. + 220. * odd(i), 112. + 16. * odd(i + 40));
        if !on(p, half) {
            continue;
        }
        bush(s, p, high(p), 4. + 2. * odd(i), i);
    }
    bush(s, Vec2::new(-96., -110.), LOW + 99., 17., 1);
}

trait Ring {
    fn ring_steps(&mut self, p: Vec2, r: f32, y: f32);
}

impl Ring for Site<'_> {
    /// One square step round a pool.
    fn ring_steps(&mut self, p: Vec2, r: f32, y: f32) {
        for k in [-1., 1.] {
            self.block(
                tone(GREY, 22),
                [p.x + (r - 1.) * k, p.y, 2., 2. * r],
                y - 5.,
                y,
            );
            self.block(
                tone(GREY, 22),
                [p.x, p.y + (r - 1.) * k, 2. * r - 4., 2.],
                y - 5.,
                y,
            );
        }
    }
}

/// Al-Hajjarah. The houses are the wall. If you lean out of the window to see who it is, that's the castle.
pub(super) fn hajjarah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 160.];
    let crag = |p: Vec2| {
        let a = p.y.atan2(p.x);
        (p / Vec2::new(92., 46.)).length() + 0.06 * (3. * a).sin() + 0.04 * (7. * a + 1.).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(166., 126., p.x.abs()) * ease(156., 116., p.y.abs());
        // Steps for growing things on. Somebody made all of them, and then their grandchildren mended all of them.
        let slope = 38. * ease(130., 44., p.length());
        let (step, k) = (4., slope / 4.);
        let terrace = step * (k.floor() + ease(0.6, 1., k.fract()));
        LOW + side * (3. + terrace + 30. * ease(1.14, 1., crag(p)))
    };
    ground(s, half, [170, 160], high, |p, _, steep| {
        if crag(p) < 1.16 {
            return if steep > 0.9 {
                [112, 94, 84]
            } else {
                [176, 156, 130]
            };
        }
        if steep > 0.55 {
            [156, 136, 112]
        } else {
            mix([122, 152, 78], [176, 162, 104], 0.5 + 0.9 * slow(p, 0.05))
        }
    });
    for i in 0..34 {
        let a = TAU * i as f32 / 34.;
        let p = 0.87 * Vec2::from_angle(a) * Vec2::new(92., 46.)
            / (1. + 0.06 * (3. * a).sin() + 0.04 * (7. * a + 1.).sin());
        let out = (p / Vec2::new(92. * 92., 46. * 46.)).normalize();
        let floors = 4. + (3.2 * odd(i + 7)).floor() - if now { 0. } else { 1. };
        if i == 9 {
            continue;
        }
        tall(
            s,
            tone(DUSK, (i as i32 * 7) % 19 - 9),
            p,
            out.y.atan2(out.x) - 0.5 * PI,
            [10.5, 9.6],
            [LOW + 71., floors],
        );
    }
    for i in 0..22 {
        let p = Vec2::new(
            -52. + 15. * (i % 8) as f32 + 4. * odd(i),
            -14. + 14. * (i / 8) as f32,
        );
        if crag(p) > 0.66 {
            continue;
        }
        tall(
            s,
            tone(DUSK, (i as i32 * 5) % 19 - 5),
            p,
            0.5 * PI * (i % 4) as f32,
            [9., 8.4],
            [LOW + 71., 2. + (3. * odd(i + 3)).floor()],
        );
    }
    // One gate, and you have to walk up to it while everybody looks.
    for i in 0..14 {
        let t = i as f32 / 13.;
        let p = Vec2::new(-6. + 34. * t, 74. - 26. * t);
        s.block(
            [186, 166, 138],
            [p.x, p.y, 7., 6.],
            LOW + 36.,
            LOW + 42. + 29. * t,
        );
    }
    crowd(s, 9, [-14., 84., 20., 8.], high(Vec2::new(-14., 84.)) + 0.2);
    for i in 0..12 {
        let p = Vec2::new(-70. + 140. * odd(i), if i % 2 == 0 { 92. } else { -92. });
        beast(s, GOAT, p, 6. * odd(i), high(p));
    }
    for i in 0..s.steps(110, 60, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * (72. + 54. * odd(i));
        if crag(p) < 1.3 {
            continue;
        }
        bush(s, p, high(p), 1.8 + 1.4 * odd(i), i);
    }
    bush(s, Vec2::new(0., 1.), LOW + 71., 27., 1);
}

/// The Amiriya. It's a school, and it's got six domes, and inside it's painted like the underneath of a garden. It was
/// falling down, and then one lady came and mended it, and it took her more than twenty years. I can't even do socks.
pub(super) fn amiriya(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [70., 65.], 3., |p| {
        mix([206, 182, 144], [186, 158, 120], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 3.;
    let c: Colour = [244, 240, 230];
    let (l, w) = (40., 23.);
    s.block(tone(c, -12), [0., 0., l, w], y - 1., y + 5.4);
    for side in 0..4 {
        let (half, deep) = if side % 2 == 0 {
            (0.5 * l, 0.5 * w)
        } else {
            (0.5 * w, 0.5 * l)
        };
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            let n = (half / 2.6) as usize;
            for i in 0..n {
                let x = 2. * half * ((i as f32 + 0.5) / n as f32 - 0.5);
                s.light(
                    SHADE,
                    Vec3::new(x, y + 0.3, deep + 0.04),
                    Vec2::Y,
                    [2.4, 4.2],
                    true,
                );
                s.light(
                    tone(c, -52),
                    Vec3::new(x, y + 6.3, deep + 0.04),
                    Vec2::Y,
                    [2., 3.6],
                    true,
                );
            }
            s.merlons(
                c,
                [Vec2::new(-half, deep - 0.4), Vec2::new(half, deep - 0.4)],
                y + 11.,
                1.3,
                [0.8, 1.2, 0.5],
            );
        });
    }
    s.block(c, [0., 0., l, w], y + 5.3, y + 11.);
    for k in [-1., 1.] {
        for i in 0..3 {
            let p = [-9. + 6.1 * i as f32, 3.4 * k - 2.];
            s.post(c, Vec2::from(p), &[(2.9, y + 10.8), (2.9, y + 12.2)], 12);
            s.dome_on(tone(c, 6), p, y + 12.1, 2.8, 2.9);
        }
        for j in [-1., 1.] {
            s.dome_on(tone(c, 6), [17.6 * k, 9. * j], y + 10.9, 1.9, 2.1);
        }
        // Outside stairs, one each side, so you don't bump into the people coming down.
        for i in 0..11 {
            s.block(
                c,
                [(l * 0.5 + 1.4) * k, 9. - 1.5 * i as f32, 2.8, 1.52],
                y - 1.,
                y + 0.66 + 0.48 * i as f32,
            );
        }
    }
    for i in 0..18 {
        let a = TAU * (i as f32 + 0.5) / 18.;
        let p = Vec2::from_angle(a) * Vec2::new(53., 48.);
        if (4..6).contains(&i) {
            continue;
        }
        tall(
            s,
            tone(MUD, (i as i32 * 7) % 21 - 10),
            p,
            a + 0.5 * PI,
            [10., 9.],
            [y, if now { 3. } else { 2. } + (2. * odd(i)).floor()],
        );
    }
    crowd(s, if now { 14 } else { 26 }, [2., 26., 40., 14.], y);
    for i in 0..3 {
        camel(s, Vec2::new(-16. + 9. * i as f32, 33.), 0.1, y);
    }
    bush(s, Vec2::new(-34., 30.), y, 22., 1);
}

/// Kawkaban. There's two towns and they're the same town, only one of them's upstairs. It's a thousand and fifty steps. If
/// you forget the bread that's two thousand one hundred.
pub(super) fn kawkaban(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [210., 190.];
    let brink = |x: f32| {
        4. + 13. * (0.017 * x).sin()
            + 5. * (0.05 * x + 1.).sin()
            + 4. * (0.13 * x).sin()
            + 2.5 * (0.29 * x + 2.).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(206., 172., p.x.abs()) * ease(-186., -152., p.y) * ease(186., 160., p.y);
        let out = p.y - brink(p.x);
        LOW + side
            * (4. + 30. * ease(150., 8., out) + 60. * ease(8., 0., out) + 36. * ease(24., 15., out))
    };
    ground(s, half, [160, 150], high, |p, y, steep| {
        if steep > 1. {
            return mix(
                [176, 136, 108],
                [216, 186, 148],
                ease(LOW + 34., LOW + 128., y),
            );
        }
        mix(
            [196, 168, 130],
            [146, 152, 92],
            ease(40., 110., p.y) * (0.6 + 0.6 * slow(p, 0.05)),
        )
    });
    let top = LOW + 130.;
    for i in 0..60 {
        let (col, row) = ((i % 15) as f32, (i / 15) as f32);
        let x = -140. + 19.6 * col + 5. * odd(i);
        let p = Vec2::new(x, brink(x) - 9. - 22. * row - 5. * odd(i + 70));
        if (p - Vec2::new(40., -48.)).length() < 19. {
            continue;
        }
        let floors = 2. + (3. * odd(i + 7)).floor();
        let c = tone([206, 168, 132], (i as i32 * 7) % 23 - 12);
        if now && odd(i + 31) > 0.78 {
            rooms(s, c, [p.x, p.y, 10., 9.], top, 2.4);
            continue;
        }
        tall(s, c, p, 0.12 * odd(i), [9.6, 8.8], [top, floors]);
    }
    // A mosque, with a dome and a minaret that's not showing off.
    let p = Vec2::new(40., -48.);
    s.block(LIME, [p.x, p.y, 18., 14.], top - 2., top + 5.);
    s.dome_on(LIME, [p.x - 3., p.y], top + 4.9, 4.4, 4.);
    s.post(
        LIME,
        p + Vec2::new(7., 5.),
        &[
            (1.8, top),
            (1.5, top + 13.),
            (2., top + 13.1),
            (1.3, top + 16.),
        ],
        8,
    );
    // The way up. It goes back and forward, like somebody who isn't sure.
    let way = [
        (20., 120.),
        (-34., 92.),
        (26., 66.),
        (-22., 44.),
        (14., 30.),
    ]
    .map(Vec2::from);
    let at = |p: Vec2| point(p, high(p) + 0.7);
    for v in way.windows(2) {
        for k in 0..8 {
            let (a, b) = (
                at(v[0].lerp(v[1], k as f32 / 8.)),
                at(v[0].lerp(v[1], (k + 1) as f32 / 8.)),
            );
            s.girder([222, 204, 172], 3.6, a, b, [a.y - 2.6, b.y - 2.6]);
        }
    }
    let n = s.steps(40, 26, 10);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let x = 14. + 46. * t;
        let z = brink(x) + 17. - 13. * t;
        let y = high(way[4]) + 0.7 + (top - high(way[4]) - 0.7) * t;
        s.block(
            [222, 204, 172],
            [x, z, 46. / n as f32 + 0.5, 6.],
            y - 14.,
            y,
        );
    }
    let x = 64.;
    for k in [-1., 1.] {
        if now {
            // Somebody broke the gate, out of an aeroplane.
            s.broken(
                tone(GREY, 10),
                [x + 4.6 * k, brink(x) - 2., 4., 5.],
                top - 2.,
                2.5 + k,
            );
        } else {
            s.block(
                tone(GREY, 10),
                [x + 4.6 * k, brink(x) - 2., 4., 5.],
                top - 6.,
                top + 9.,
            );
        }
    }
    if !now {
        s.block(
            tone(GREY, 10),
            [x, brink(x) - 2., 6., 5.],
            top + 5.,
            top + 9.,
        );
    }
    // The downstairs one.
    for i in 0..26 {
        let p = Vec2::new(-116. + 19. * (i % 13) as f32, 102. + 19. * (i / 13) as f32);
        if (p.x - 20.).abs() < 11. || !on(p, half) {
            continue;
        }
        tall(
            s,
            tone(GREY, (i as i32 * 5) % 19 - 9),
            p,
            0.2 * odd(i),
            [9., 8.4],
            [high(p), 2. + (2. * odd(i)).floor()],
        );
    }
    crowd(
        s,
        12,
        [20., 126., 10., 12.],
        high(Vec2::new(20., 126.)) + 0.3,
    );
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(-150. + 300. * odd(i), 52. + 38. * odd(i + 40));
        if !on(p, half) {
            continue;
        }
        bush(s, p, high(p), 3. + 2. * odd(i), i);
    }
    bush(s, Vec2::new(-80., -110.), top, 19., 1);
}

/// Haid al-Jazil. There's a rock as big as a football ground, standing in the middle of the valley, and somebody said, up
/// there. There's seventeen people. They must be very good at remembering milk.
pub(super) fn haid(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let edge = |p: Vec2| {
        let a = p.y.atan2(p.x);
        (p / Vec2::new(70., 40.)).length()
            + 0.07 * (2. * a + 0.7).sin()
            + 0.05 * (5. * a).sin()
            + 0.03 * (11. * a).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(186., 146., p.x.abs()) * ease(166., 126., p.y.abs());
        let e = edge(p);
        LOW + side
            * (3.
                + 34. * ease(2.5, 1.2, e).powi(2)
                + 34. * ease(1.2, 1.1, e)
                + 30. * ease(1.07, 1., e))
    };
    ground(s, half, [160, 146], high, |p, y, steep| {
        if y < LOW + 5. {
            let wadi = ease(8., 15., (p.y - 138. - 9. * (0.03 * p.x).sin()).abs());
            return mix([236, 222, 196], [112, 142, 72], wadi);
        }
        let band = ease(LOW + 30., LOW + 100., y);
        mix(
            [212, 168, 122],
            mix([186, 132, 92], [226, 182, 134], band),
            ease(0.6, 1.5, steep),
        )
    });
    let top = LOW + 101.;
    for i in 0..48 {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * ((i as f32 + 0.5) / 48.).sqrt() * Vec2::new(60., 32.);
        if edge(p) > 0.95 {
            continue;
        }
        let floors = 2. + (3.2 * odd(i + 7)).floor();
        let c = tone(MUD, (i as i32 * 7) % 17 - 8);
        if now && odd(i + 23) > 0.8 {
            s.broken(c, [p.x, p.y, 8., 7.], top - 1., 3.);
            continue;
        }
        tall(s, c, p, 0.25 * odd(i), [8.8, 7.8], [top, floors]);
        if i % 6 == 2 && s.near() {
            s.block(
                LIME,
                [p.x, p.y, 7.4, 6.4],
                top + 3.3 * floors,
                top + 3.3 * floors + 0.5,
            );
        }
    }
    // The path. It's the only one, and it's about as wide as a goat.
    let n = s.steps(60, 40, 16);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = 0.9 + 3.5 * t;
        let r = 1.34 - 0.26 * t;
        let p = r * Vec2::from_angle(a) * Vec2::new(70., 40.);
        let y = LOW + 32. + 69. * t;
        s.placed(p, a + 0.5 * PI, |s| {
            s.block([226, 196, 152], [0., 0., 340. / n as f32, 5.], y - 9., y)
        });
    }
    for i in 0..s.steps(64, 50, 16) {
        let p = Vec2::new(
            -110. + 220. * odd(i),
            if i % 2 == 0 {
                106. + 16. * odd(i + 50)
            } else {
                -100. - 20. * odd(i + 50)
            },
        );
        if !on(p, half) {
            continue;
        }
        timefly_landmarks_kit::world::outdoors::palm(s, p, high(p), 5. + 3. * odd(i));
    }
    crowd(s, if now { 4 } else { 14 }, [0., 0., 50., 16.], top);
    for i in 0..9 {
        let p = Vec2::new(-90. + 20. * i as f32, 104. + 5. * odd(i));
        beast(s, GOAT, p, 6. * odd(i), high(p));
    }
    bush(s, Vec2::new(6., 3.), top, 21., 1);
}
