//! Mud, but tall.
use super::*;

/// A ring of houses round the thing you came to see, so it's got somebody to show off to.
fn ring(s: &mut Site, c: Colour, n: usize, half: Vec2, y: f32, skip: impl Fn(Vec2) -> bool) {
    for i in 0..n {
        let a = TAU * (i as f32 + 0.5) / n as f32;
        let p = Vec2::from_angle(a) * half;
        if skip(p) {
            continue;
        }
        tall(
            s,
            tone(c, (i as i32 * 7) % 21 - 10),
            p,
            a + 0.5 * PI,
            [10., 9.],
            [y, 2. + (2.6 * odd(i)).floor()],
        );
    }
}

/// Tarim. The minaret's as high as fifty metres, and it's mud. They say there's a mosque here for every day of the year. I
/// don't know what they do in leap years.
pub(super) fn tarim(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 78.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c: Colour = [236, 220, 190];
    s.block(c, [-8., 4., 44., 30.], y - 1., y + 7.);
    s.merlons(
        c,
        [Vec2::new(-30., 18.6), Vec2::new(14., 18.6)],
        y + 7.,
        1.6,
        [0.9, 1., 0.5],
    );
    for i in 0..8 {
        let x = -27. + 5.4 * i as f32;
        s.light(SHADE, Vec3::new(x, y, 19.05), Vec2::Y, [2.8, 4.8], true);
        s.light(
            SHADE,
            Vec3::new(x, y + 1., -11.05),
            -Vec2::Y,
            [1.6, 3.4],
            true,
        );
    }
    for (x, z) in [(-20., -2.), (-8., -2.), (4., -2.)] {
        s.dome_on(tone(c, 8), [x, z], y + 6.9, 3., 2.6);
    }
    // And there it goes. Each bit's a bit smaller than the bit it's standing on.
    let t = Vec2::new(22., 12.);
    let mut lo = y - 1.;
    for (k, h) in [11., 10., 9., 7.5, 6., 4.].into_iter().enumerate() {
        let w = 8.4 - 1.05 * k as f32;
        s.taper(
            tone(c, 6),
            [t.x, t.y, w, w],
            lo,
            lo + h,
            [0.93 * w, 0.93 * w],
        );
        s.block(
            tone(c, 14),
            [t.x, t.y, w + 0.3, w + 0.3],
            lo + h - 0.5,
            lo + h,
        );
        for a in 0..4 {
            s.placed(t, 0.5 * PI * a as f32, |s| {
                for x in [-0.22 * w, 0.22 * w] {
                    s.light(
                        SHADE,
                        Vec3::new(x, lo + 0.3 * h, 0.5 * w + 0.03),
                        Vec2::Y,
                        [0.13 * w, 0.44 * h],
                        true,
                    );
                }
            });
        }
        lo += h;
    }
    s.dome_on(LIME, [t.x, t.y], lo - 0.1, 1.4, 2.6);
    ring(
        s,
        MUD,
        if now { 21 } else { 17 },
        Vec2::new(62., 57.),
        y,
        |p| p.y > 48. && p.x.abs() < 14.,
    );
    for i in 0..18 {
        palm(
            s,
            Vec2::new(-52. + 104. * odd(i), -24. - 16. * odd(i + 20)),
            y,
            6. + 4. * odd(i),
        );
    }
    crowd(s, if now { 26 } else { 18 }, [-6., 30., 50., 12.], y);
    for i in 0..4 {
        camel(s, Vec2::new(-34. + 8. * i as f32, 42.), 0.1, y);
    }
}

/// The palace at Seiyun. It's seven floors and it's got a tower on every corner. First it was mud-coloured, and then in
/// 1938 they iced it.
pub(super) fn seiyun(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [112., 104.];
    let high = |p: Vec2| {
        let side = ease(108., 92., p.x.abs()) * ease(100., 84., p.y.abs());
        LOW + side * (3. + 11. * ease(56., 38., p.x.abs().max(p.y.abs())))
    };
    ground(s, half, [80, 76], high, |p, _, steep| {
        mix(dust(p), [176, 142, 108], ease(0.3, 0.9, steep))
    });
    let y = LOW + 14.;
    let c: Colour = if now {
        [246, 242, 232]
    } else {
        [212, 172, 126]
    };
    let (l, w) = (46., 38.);
    // The wall round the bottom, with a gate to be let in at.
    for side in 0..4 {
        let (a, d) = if side % 2 == 0 {
            (36., 35.)
        } else {
            (35., 36.)
        };
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            s.block(tone(c, -7), [0., d, 2. * a, 1.4], y - 6., y + 4.);
            s.merlons(
                tone(c, -7),
                [Vec2::new(-a, d), Vec2::new(a, d)],
                y + 4.,
                1.8,
                [1., 1., 0.6],
            );
            if side < 2 {
                s.block(tone(c, 4), [0., d + 0.6, 8., 4.], y - 6., y + 7.);
                s.light(OAK, Vec3::new(0., y, d + 2.64), Vec2::Y, [3.4, 5.], true);
            }
        });
    }
    s.taper(c, [0., 0., l, w], y - 2., y + 24., [0.95 * l, 0.95 * w]);
    s.block(tone(c, 5), [0., 0., 0.62 * l, 0.6 * w], y + 23.9, y + 28.);
    for side in 0..4 {
        let (half, deep) = if side % 2 == 0 {
            (0.5 * l, 0.5 * w)
        } else {
            (0.5 * w, 0.5 * l)
        };
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            for f in 0..6 {
                let (b, k) = (y + 1.4 + 3.7 * f as f32, 1. - 0.008 * f as f32);
                let n = if side % 2 == 0 { 9 } else { 7 };
                for i in 0..n {
                    let x = 1.56 * half * (i as f32 / (n - 1) as f32 - 0.5);
                    let at = Vec3::new(x, b, k * deep + 0.07);
                    s.light(
                        if now { [112, 146, 162] } else { OAK },
                        at,
                        Vec2::Y,
                        [1.5, 2.5],
                        f % 2 == 0,
                    );
                }
            }
            s.merlons(
                c,
                [
                    Vec2::new(-0.9 * half, 0.94 * deep),
                    Vec2::new(0.9 * half, 0.94 * deep),
                ],
                y + 24.,
                2.,
                [1.1, 1.3, 0.6],
            );
        });
    }
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let p = Vec2::new(0.5 * l * x, 0.5 * w * z);
        s.post(
            tone(c, 4),
            p,
            &[
                (5., y - 2.),
                (3.9, y + 27.),
                (4.3, y + 27.1),
                (4.2, y + 28.),
            ],
            14,
        );
        s.dome_on(tone(c, 9), [p.x, p.y], y + 27.9, 3.4, 2.7);
    }
    let low = LOW + 3.;
    for i in 0..20 {
        let a = TAU * (i as f32 + 0.5) / 20.;
        let p = Vec2::from_angle(a) * Vec2::new(78., 72.);
        if p.y > 50. || p.length() > 88. {
            continue;
        }
        tall(
            s,
            tone(MUD, (i as i32 * 7) % 21 - 10),
            p,
            a + 0.5 * PI,
            [9., 8.4],
            [high(p), 2. + (2. * odd(i)).floor()],
        );
    }
    crowd(s, if now { 30 } else { 24 }, [0., 68., 80., 10.], low);
    for i in 0..14 {
        let p = Vec2::new(-66. + 132. * odd(i), 56. + 6. * odd(i + 20));
        if p.x.abs() > 9. {
            palm(s, p, low, 6. + 3. * odd(i));
        }
    }
}

/// Mukalla. It's a white palace with its feet nearly in the sea. The sultan could fish out of the bedroom. I don't know if he
/// did. I would.
pub(super) fn mukalla(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 110.];
    let high = |p: Vec2| {
        let side = ease(116., 94., p.x.abs()) * ease(-106., -84., p.y);
        LOW + side * 2.8 * ease(44., 38., p.y)
    };
    ground(s, half, [100, 92], high, |p, y, _| {
        if y < LOW + 0.4 && p.y > 36. {
            return mix([86, 162, 168], [36, 96, 132], ease(44., 90., p.y));
        }
        mix([226, 206, 172], [206, 182, 146], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 2.8;
    s.block([196, 182, 160], [0., 40., 130., 3.], LOW - 1., y + 0.7);
    let c: Colour = [248, 246, 240];
    let (l, w) = (54., 24.);
    s.block(c, [0., 12., l, w], y - 1., y + 15.);
    for k in [-1., 1.] {
        s.block(c, [22. * k, 14., 12., 28.], y - 1., y + 17.);
        s.ridged([186, 102, 76], [22. * k, 14., 13., 29.], y + 16.95, 2.2);
    }
    s.block(c, [0., 14., 12., 28.], y - 1., y + 19.);
    s.dome_on([96, 146, 156], [0., 14.], y + 18.9, 4.6, 4.);
    for (x, n, z) in [
        (0., 3, 28.),
        (22., 3, 28.),
        (-22., 3, 28.),
        (11., 3, 24.),
        (-11., 3, 24.),
    ] {
        for f in 0..3 {
            let b = y + 0.5 + 4.9 * f as f32;
            for i in 0..n {
                let at = Vec3::new(x + 3.2 * (i as f32 - 1.), b, z + 0.05);
                s.light(
                    if f == 0 { SHADE } else { [72, 122, 142] },
                    at,
                    Vec2::Y,
                    [1.9, 3.5],
                    true,
                );
            }
            if f > 0 {
                s.block([206, 226, 226], [x, z + 0.7, 9.8, 1.4], b - 0.5, b - 0.2);
                s.merlons(
                    [206, 226, 226],
                    [Vec2::new(x - 4.8, z + 1.3), Vec2::new(x + 4.8, z + 1.3)],
                    b - 0.2,
                    0.6,
                    [0.16, 1., 0.12],
                );
            }
        }
    }
    for i in 0..30 {
        let p = Vec2::new(
            -76. + 17. * (i % 10) as f32 + 4. * odd(i),
            -22. - 20. * (i / 10) as f32 - 4. * odd(i + 9),
        );
        if !on(p, half) {
            continue;
        }
        let c = if i % 4 == 0 {
            [206, 222, 222]
        } else {
            tone(LIME, (i as i32 * 5) % 17 - 9)
        };
        tall(
            s,
            c,
            p,
            0.1 * odd(i),
            [11., 10.],
            [y, 2. + (if now { 2.6 } else { 1.9 } * odd(i)).floor()],
        );
    }
    let p = Vec2::new(44., -8.);
    s.post(
        c,
        p,
        &[
            (2.2, y),
            (1.7, y + 17.),
            (2.5, y + 17.1),
            (2.4, y + 18.),
            (1.5, y + 18.1),
            (1.4, y + 22.),
            (0., y + 26.),
        ],
        10,
    );
    s.block(c, [p.x + 9., p.y, 15., 14.], y - 1., y + 5.);
    for i in 0..7 {
        let p = Vec2::new(-62. + 20. * i as f32, 58. + 14. * odd(i));
        s.placed(p, 0.4 * odd(i), |s| {
            s.taper(
                [[146, 106, 72], [72, 132, 166], [176, 92, 66]][i % 3],
                [0., 0., 8., 1.8],
                LOW - 0.2,
                LOW + 1.3,
                [11., 2.8],
            );
            if !now {
                s.beam(
                    OAK,
                    Vec3::new(0., LOW + 1., 0.),
                    Vec3::new(0.8, LOW + 9., 0.),
                    0.2,
                );
                s.beam(
                    LIME,
                    Vec3::new(-3., LOW + 4., 0.),
                    Vec3::new(3.6, LOW + 9.5, 0.),
                    0.45,
                );
            }
        });
    }
    crowd(s, if now { 26 } else { 20 }, [0., 35., 120., 5.], y);
    for i in 0..10 {
        let x = -58. + 13. * i as f32;
        palm(s, Vec2::new(x, 32.), y, 7. + 2. * odd(i));
    }
}

/// Habban. The houses go up and up, and right on the top there's one more little room. It's just for sitting in and being
/// pleased.
pub(super) fn habban(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 160.];
    let high = |p: Vec2| {
        let side = ease(166., 134., p.x.abs()) * ease(156., 126., p.y.abs());
        let r = ((p - Vec2::new(6., -46.)) / Vec2::new(1.5, 1.)).length();
        LOW + side * (4. + 44. * ease(46., 12., r + 5. * slow(p, 0.09)))
    };
    ground(s, half, [136, 128], high, |p, _, steep| {
        let field = mix([112, 142, 76], [156, 156, 92], 0.5 + 0.9 * slow(p, 0.09));
        mix(
            mix(dust(p), field, ease(86., 100., p.y)),
            [146, 112, 88],
            ease(0.5, 1.2, steep),
        )
    });
    for i in 0..78 {
        let p = Vec2::new(
            -112. + 17.6 * (i % 13) as f32 + 5. * odd(i),
            -104. + 34. * (i / 13) as f32 + 9. * odd(i + 60),
        );
        let h = high(p);
        if !on(p, half)
            || (h > LOW + 7. && h < LOW + 44.)
            || p.y > 84.
            || (p - Vec2::new(0., 44.)).length() < 17.
        {
            continue;
        }
        let floors = 3. + (if now { 4.4 } else { 3.6 } * odd(i + 7)).floor();
        let c = tone(MUD, (i as i32 * 7) % 25 - 12);
        tall(s, c, p, 0.2 * odd(i), [10., 9.], [h, floors]);
        let t = h + 3.3 * floors;
        s.block(
            if i % 3 == 0 { LIME } else { c },
            [p.x + 2., p.y - 1.6, 3.6, 3.4],
            t + 0.2,
            t + 2.8,
        );
    }
    // The sultan's house, so he can count everybody else's.
    let y = LOW + 48.;
    tall(
        s,
        tone(MUD, 9),
        Vec2::new(6., -46.),
        0.,
        [20., 13.],
        [y, 5.],
    );
    for x in [-5., 17.] {
        s.post(
            tone(MUD, 4),
            Vec2::new(x, -39.),
            &[(3., y - 6.), (2.4, y + 19.)],
            10,
        );
    }
    let y = LOW + 4.;
    let p = Vec2::new(0., 42.);
    s.block(LIME, [p.x, p.y, 16., 12.], y - 1., y + 5.);
    s.dome_on(LIME, [p.x, p.y], y + 4.9, 4., 3.6);
    s.post(
        LIME,
        p + Vec2::new(10., 4.),
        &[(1.6, y), (1.1, y + 15.), (0., y + 17.)],
        8,
    );
    crowd(s, 18, [0., 56., 40., 12.], y);
    for i in 0..9 {
        beast(
            s,
            GOAT,
            Vec2::new(-40. + 70. * odd(i), 92. + 9. * odd(i + 20)),
            6. * odd(i),
            y,
        );
    }
    for i in 0..s.steps(40, 28, 8) {
        let p = Vec2::new(-90. + 180. * odd(i), 88. + 32. * odd(i + 40));
        if on(p, half) {
            palm(s, p, high(p), 5. + 3. * odd(i));
        }
    }
}

/// Al-Hawtah. It's a market, and you're not allowed to fight in it. Two roads were arguing about the corner, so they built
/// a house with three sides and now nobody's got it.
pub(super) fn hawtah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 78.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c = tone(MUD, 6);
    let tri = |k: f32| {
        [
            Vec2::new(17., 0.),
            Vec2::new(-12., 11.),
            Vec2::new(-12., -11.),
        ]
        .map(|p| k * p)
    };
    for f in 0..5 {
        let k = 1. - 0.022 * f as f32;
        let b = y + 3.7 * f as f32;
        s.polygon(
            tone(c, if f % 2 == 0 { 0 } else { 5 }),
            &tri(k),
            if f == 0 { b - 1. } else { b },
            b + 3.7,
        );
        let q = tri(k);
        for a in 0..3 {
            let (u, v) = (q[a], q[(a + 1) % 3]);
            let out = Vec2::new((v - u).y, -(v - u).x).normalize();
            let out = if out.dot(0.5 * (u + v)) < 0. {
                -out
            } else {
                out
            };
            for i in 0..4 {
                let p = u.lerp(v, (i as f32 + 0.8) / 4.6) + 0.07 * out;
                s.light(
                    if f == 0 { SHADE } else { OAK },
                    Vec3::new(p.x, b + 0.9, p.y),
                    out,
                    [1.2, 2.],
                    true,
                );
            }
        }
    }
    s.polygon(LIME, &tri(0.93), y + 18.4, y + 19.2);
    for p in tri(0.9) {
        s.post(
            LIME,
            p,
            &[(0.7, y + 18.4), (0.5, y + 20.4), (0., y + 21.4)],
            6,
        );
    }
    ring(
        s,
        MUD,
        if now { 23 } else { 19 },
        Vec2::new(60., 55.),
        y,
        |p| p.y.abs() < 9. && p.x > 0.,
    );
    // Market day. It's onions, mostly.
    for i in 0..18 {
        let a = TAU * i as f32 / 18.;
        let p = Vec2::from_angle(a) * Vec2::new(36., 31.);
        let cloth: [Colour; 4] = [
            [206, 92, 72],
            [236, 206, 142],
            [82, 132, 156],
            [226, 226, 216],
        ];
        s.placed(p, -a, |s| {
            s.block(OAK, [0., 0., 3., 1.6], y + 0.1, y + 0.9);
            s.block(cloth[i % 4], [0., 0., 3.8, 3.], y + 2.4, y + 2.6);
            for (x, z) in [(-1.7, -1.3), (1.7, -1.3), (-1.7, 1.3), (1.7, 1.3)] {
                s.beam(OAK, Vec3::new(x, y, z), Vec3::new(x, y + 2.5, z), 0.12);
            }
        });
    }
    crowd(s, 34, [0., 24., 60., 10.], y);
    crowd(s, 20, [0., -24., 60., 10.], y);
    for i in 0..if now { 3 } else { 9 } {
        camel(s, Vec2::new(42., -24. + 5. * i as f32), 3., y);
    }
    for i in 0..8 {
        beast(
            s,
            GOAT,
            Vec2::new(-34. + 9. * odd(i), -6. + 12. * odd(i + 9)),
            6. * odd(i),
            y,
        );
    }
}
