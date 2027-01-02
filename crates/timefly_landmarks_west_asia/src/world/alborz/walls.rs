//! Two castles, a very old mosque, and the Red Snake.
use super::*;

/// The Great Wall of Gorgan. It's two hundred kilometres long and it's made of two hundred million bricks. So that's a thousand bricks
/// for every step, if you've got quite long legs.
pub(super) fn gorgan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 200.];
    let edge = |p: Vec2| (p / Vec2::from(half)).length();
    let high = |p: Vec2| {
        let side = ease(0.98, 0.84, edge(p));
        let wall = if now {
            1.6 * ease(9., 2., p.y.abs())
        } else {
            0.
        };
        let fort = if now {
            1.4 * ease(6., 0., (p.x.abs() - 62.).max((p.y - 66.).abs() - 58.))
        } else {
            0.
        };
        let ditch = ease(3.5, 1.5, (p.y + 15.).abs());
        LOW + side * (4. + wall + fort - if now { 1.2 } else { 3.2 } * ditch)
    };
    ground(s, half, [166, 150], high, |p, _, _| {
        let strip = ((p.x + 12. * (0.01 * p.y).sin()) / 34.).floor();
        let field = mix(
            [146, 162, 86],
            [206, 186, 116],
            0.5 + 0.5 * (strip * 2.4 + if p.y > 0. { 1. } else { 0. }).sin(),
        );
        let wet = ease(3., 1.6, (p.y + 15.).abs());
        if now {
            let bare = ease(12., 5., p.y.abs())
                .max(0.6 * ease(5., -3., (p.x.abs() - 62.).max((p.y - 66.).abs() - 58.)));
            mix(mix(field, [192, 150, 112], bare), [112, 132, 76], 0.7 * wet)
        } else {
            let steppe = mix([156, 162, 92], [192, 172, 112], 0.5 + 0.9 * slow(p, 0.04));
            mix(
                mix(
                    steppe,
                    [202, 172, 130],
                    ease(8., -2., (p.x.abs() - 66.).max((p.y - 66.).abs() - 62.)),
                ),
                [86, 136, 146],
                wet,
            )
        }
    });
    let y = LOW + 4.;
    let red: Colour = [184, 92, 66];
    if now {
        // Somebody's dug a bit out to check. It's still there. It's still red.
        for (x, l) in [(-26., 44.), (64., 26.)] {
            s.block(tone(red, -6), [x, 0., l, 2.2], y - 1., y + 2.6);
            s.broken(tone(red, 4), [x, 0., l, 2.1], y + 2.5, 0.8);
        }
        for i in 0..30 {
            let p = Vec2::new(-180. + 360. * odd(i), -6. + 12. * odd(i + 30));
            s.block(
                tone(red, (i as i32 * 7) % 21 - 12),
                [p.x, p.y, 1.1, 0.8],
                high(p) - 0.4,
                high(p) + 0.35,
            );
        }
        for i in 0..36 {
            let p = Vec2::new(
                -150. + 15. * (i % 12) as f32 + 9. * odd(i),
                40. + 34. * (i / 12) as f32 + 9. * odd(i + 9),
            );
            beast(
                s,
                Beast {
                    coat: [[226, 216, 200], [126, 98, 78]][i % 2],
                    size: [0.9, 0.65, 0.35],
                    horns: 0.,
                },
                p,
                6. * odd(i),
                high(p),
            );
        }
        crowd(s, 5, [-26., 6., 30., 4.], y + 1.4);
    } else {
        for i in 0..24 {
            let x = -184. + 16. * i as f32;
            s.block(
                tone(red, (i * 5) % 11 - 5),
                [x, 0., 16.02, 2.4],
                y - 1.,
                y + 6.5,
            );
            s.block(tone(red, 8), [x, 1.5, 16.02, 2.], y - 1., y + 4.8);
            s.merlons(
                tone(red, 3),
                [Vec2::new(x - 7.9, -0.8), Vec2::new(x + 7.9, -0.8)],
                y + 6.5,
                2.,
                [1., 0.9, 0.5],
            );
        }
        // A fort, with the soldiers in long houses. There's thirty thousand soldiers, and somebody has to know all the names.
        let m = Vec2::new(0., 66.);
        for (r, c) in [
            ([-60., 66., 3., 118.], 0),
            ([60., 66., 3., 118.], 4),
            ([-33., 124., 54., 3.], 2),
            ([33., 124., 54., 3.], -3),
        ] {
            s.block(tone(red, c), r, y - 1., y + 5.6);
        }
        for i in 0..20 {
            let (x, z) = match i {
                0..5 => (-60., 8. + 29. * i as f32),
                5..10 => (60., 8. + 29. * (i - 5) as f32),
                10..15 => (
                    -60. + 26. * (i - 10) as f32 + if i > 12 { 16. } else { 0. },
                    124.,
                ),
                _ => (-48. + 24. * (i - 15) as f32, -1.5),
            };
            s.block(tone(red, 9), [x, z, 6., 6.], y - 1., y + 8.4);
            s.merlons(
                tone(red, 3),
                [Vec2::new(x - 2.8, z + 2.7), Vec2::new(x + 2.8, z + 2.7)],
                y + 8.4,
                1.5,
                [0.8, 0.9, 0.5],
            );
        }
        for i in 0..3 {
            for k in [-1., 1.] {
                let r = [m.x + 31. * k, 26. + 32. * i as f32, 44., 11.];
                s.block(MUD, r, y - 1., y + 4.);
                s.ridged([166, 106, 78], [r[0], r[1], 45.4, 12.4], y + 3.9, 2.6);
                panes(
                    s,
                    SHADE,
                    [r[0] - 20., r[0] + 20.],
                    [y, r[1] + 5.5],
                    [1.2, 2.2],
                    9,
                );
            }
        }
        for i in 0..4 {
            for j in 0..s.steps(18, 10, 3) {
                crowd(
                    s,
                    1,
                    [-7. + 4.6 * i as f32, 24. + 4. * j as f32, 0.4, 0.4],
                    y,
                );
            }
        }
        for i in 0..10 {
            let p = Vec2::new(-90. - 8. * (i % 5) as f32, 50. + 12. * (i / 5) as f32);
            beast(
                s,
                Beast {
                    coat: [[126, 86, 62], [86, 66, 56]][i % 2],
                    size: [1.9, 1.5, 0.6],
                    horns: 0.,
                },
                p,
                0.4 * odd(i),
                y,
            );
        }
        for i in 0..5 {
            // A kiln, for the bricks. There was one every few steps, and there were thousands.
            let p = Vec2::new(-170. + 26. * i as f32, 26.);
            s.post(
                tone(red, -20),
                p,
                &[(2.6, y - 1.), (2.2, y + 2.), (1., y + 2.6)],
                8,
            );
        }
    }
    bush(s, Vec2::new(150., 60.), y, 16., 1);
}

/// Izadkhast. It's a town on a rock, and the houses go right up to the edge and then lean out to see. There's one bridge in and it's the
/// kind you can take home with you.
pub(super) fn izadkhast(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 170.];
    let rock = |p: Vec2| {
        let q = (p - Vec2::new(0., -6.)) / Vec2::new(3.6, 1.);
        let a = q.y.atan2(q.x);
        q.length()
            - 20.
                * (1. + 0.06 * (2. * a).sin() + 0.05 * (5. * a + 1.).sin() + 0.03 * (11. * a).sin())
    };
    let river =
        |p: Vec2| (p.y - 68. - 12. * (0.02 * p.x).sin() - 4. * (0.05 * p.x).sin()).abs() - 4.;
    let high = |p: Vec2| {
        let bank = 20. * ease(-36., -58., p.y + 6. * slow(p, 0.03));
        LOW + 2. + 24. * ease(1.2, -0.6, rock(p)) + bank + 3. * ease(20., 3., rock(p))
            - 1.9 * ease(2., 0., river(p))
            + 1.5 * slow(p, 0.05) * ease(4., 20., river(p))
    };
    ground(s, half, [166, 142], high, |p, y, steep| {
        let green = mix([96, 132, 72], [146, 162, 86], 0.5 + 0.9 * slow(p, 0.05));
        let c = mix(
            mix(dust(p), green, ease(40., 26., (p.y - 68.).abs())),
            [86, 136, 142],
            ease(1.5, 0., river(p)),
        );
        let layer = mix(
            [206, 180, 142],
            [172, 142, 108],
            0.5 + 0.45 * (0.8 * y + (0.05 * p.x).sin()).sin(),
        );
        mix(c, layer, ease(0.5, 1.2, steep))
    });
    let y = LOW + 26.;
    // Houses on houses. The top ones have got the view and the bottom ones have got the stairs.
    for i in 0..60 {
        let f = (i % 20) as f32 / 19.;
        let row = i / 20;
        let p = Vec2::new(
            -63. + 126. * f,
            -6. + [-12., 0., 12.][row] * (1. - 0.45 * (2. * f - 1.).abs().powi(3)),
        );
        let c = tone(MUD, (i as i32 * 7) % 23 - 11);
        let h = if now {
            1.5 + 9. * odd(i) * odd(i + 3)
        } else {
            7. + 6. * odd(i)
        };
        s.block(c, [p.x, p.y, 7.2, 11.4], y - 5., y + h);
        if now && h > 4. {
            s.broken(tone(c, 6), [p.x, p.y, 7., 11.2], y + h - 0.4, 1.4);
        }
        for k in [-1., 1.] {
            if row == 1 || k != [-1., 0., 1.][row] || !s.near() {
                continue;
            }
            for t in 0..(h / 3.) as usize {
                let x = p.x - 1.6 + 3.2 * odd(i + t);
                s.patch(
                    SHADE,
                    Vec3::new(x, y + 0.4 + 3. * t as f32, p.y + 5.76 * k),
                    Vec2::Y * k,
                    [-0.5, 0.5],
                    [0., 1.5],
                );
            }
            if h > 7. && i % 3 == 0 {
                // A balcony over nothing. You wouldn't drop your toast.
                s.block(
                    [142, 108, 76],
                    [p.x, p.y + 6.5 * k, 4., 1.6],
                    y + 5.6,
                    y + 5.9,
                );
            }
        }
    }
    // The bridge, at the neck.
    let at = Vec2::new(-82., -8.);
    let wood: Colour = [136, 100, 70];
    s.block(
        tone(MUD, 8),
        [-69., -8., 6., 12.],
        y - 8.,
        y + if now { 7. } else { 12. },
    );
    s.light(SHADE, Vec3::new(-72.06, y, -8.), -Vec2::X, [3., 4.2], true);
    s.block(tone(MUD, 2), [-97., -8., 12., 9.], LOW, y);
    s.block(wood, [at.x, at.y, 20., 3.], y - 0.5, y);
    let n = s.steps(14, 10, 4);
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        s.block(
            tone(MUD, 4),
            [-103. - 34. * f, -8., 34. / n as f32 + 0.05, 7.],
            LOW,
            y - 20.5 * f,
        );
    }
    // The inn on the other side of the river, and an old stone bridge.
    let (x, z) = (96., 108.);
    let lo = LOW + 3.4;
    let h = if now { 5. } else { 6. };
    s.block(tone(BRICK, 12), [x, z, 46., 42.], LOW, lo);
    for k in 0..4 {
        let (a, b) = (23., 21.);
        let q = [
            Vec2::new(-a, -b),
            Vec2::new(a, -b),
            Vec2::new(a, b),
            Vec2::new(-a, b),
        ]
        .map(|q| q + Vec2::new(x, z));
        arcade(
            s,
            tone(BRICK, 3 * k as i32 - 4),
            q[k],
            q[(k + 1) % 4],
            [lo, h],
            8,
        );
    }
    s.block(BRICK, [x, z - 22., 12., 6.], LOW, lo + 9.);
    s.light(
        SHADE,
        Vec3::new(x, lo, z - 25.05),
        -Vec2::Y,
        [5., 6.5],
        true,
    );
    let bx = 52.;
    let bz = 68. + 12. * (0.02f32 * bx).sin() + 4. * (0.05 * bx).sin();
    s.block([196, 176, 146], [bx, bz, 6., 24.], LOW + 4., LOW + 5.);
    for k in [-9., -3., 3., 9.] {
        s.block([186, 164, 134], [bx, bz + k, 6., 2.4], LOW, LOW + 4.05);
    }
    for i in 0..s.steps(90, 56, 16) {
        let x = -170. + 340. * (0.618 * i as f32).fract();
        let c = 68. + 12. * (0.02 * x).sin() + 4. * (0.05 * x).sin();
        let p = Vec2::new(
            x,
            c + if i % 2 == 0 { -1. } else { 1. } * (7. + 18. * odd(i)),
        );
        if on(1.06 * p, half) && (p.x - 96.).abs() > 28. {
            bush(s, p, high(p), 4. + 4. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-20., 30.), high(Vec2::new(-20., 30.)), 7., 2);
    s.block(MUD, [20., -6., 6., 6.], y, y + 13.8);
    if now {
        crowd(s, 5, [60., 96., 10., 20.], lo - 0.4);
    } else {
        crowd(s, 22, [-120., -4., 30., 14.], high(Vec2::new(-140., 20.)));
        for i in 0..7 {
            let p = Vec2::new(60. - 9. * i as f32, 100. + 5. * odd(i));
            camel(s, p, 0.1, high(p));
        }
    }
}

/// Narin Castle, in Meybod. It's all mud, and it's been mud for longer than nearly anything's been anything. When a bit falls off, you put a
/// bit on.
pub(super) fn narin(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [160., 150.];
    let m = Vec2::new(0., -6.);
    let r = |p: Vec2| {
        let q = p - m;
        let a = q.y.atan2(q.x);
        q.length() / (1. + 0.07 * (2. * a + 1.).sin() + 0.04 * (5. * a).sin())
    };
    let high = |p: Vec2| {
        LOW + 3. + 7. * ease(66., 44., r(p))
            - if now { 1. } else { 2.5 } * ease(4., 1., (r(p) - 78.).abs())
    };
    ground(s, half, [110, 104], high, |p, _, steep| {
        mix(dust(p), [172, 138, 102], ease(0.3, 1., steep))
    });
    let c = tone(MUD, -4);
    let n = 26;
    let lo = LOW + 2.;
    for (ring, (rad, h)) in [(64., 10.), (46., 20.), (29., 30.)].into_iter().enumerate() {
        let n = n - 6 * ring;
        for i in 0..n {
            let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
            let at = |a: f32| {
                let d = Vec2::from_angle(a);
                m + rad * (1. + 0.07 * (2. * a + 1.).sin() + 0.04 * (5. * a).sin()) * d
            };
            let (p, q) = (at(a), at(b));
            let d = q - p;
            if ring == 0
                && (i as f32 + 0.5) / n as f32 > 0.22
                && (i as f32 + 0.5) / (n as f32) < 0.28
            {
                continue;
            }
            let worn = if now {
                1. - 0.45 * odd(i + 7 * ring)
            } else {
                1.
            };
            let top = lo + 3. + (h - 3.) * worn;
            s.placed(0.5 * (p + q), d.y.atan2(d.x), |s| {
                let t = tone(c, (i as i32 * 5) % 11 - 5 + 5 * ring as i32);
                s.taper(
                    t,
                    [0., 0., d.length() + 1.6, 5.],
                    lo,
                    top,
                    [d.length() + 0.4, 2.6],
                );
                // Ten little arches pressed in with a thumb. A big thumb.
                if s.near() && worn > 0.7 {
                    for k in 0..3 {
                        let u = d.length() * (k as f32 - 1.) / 3.2;
                        s.light(
                            tone(c, -40),
                            Vec3::new(u, top - 2.6, 1.95),
                            Vec2::Y,
                            [1.3, 1.7],
                            true,
                        );
                    }
                }
            });
            if i % 3 == 0 {
                let t = top + if now { -0.5 } else { 2.5 };
                s.post(tone(c, 8), p, &[(4.2, lo), (3., t)], s.steps(12, 9, 6));
            }
        }
    }
    for i in 0..24 {
        let a = 2.4 * i as f32;
        let p = m + 21. * odd(i).sqrt() * Vec2::from_angle(a);
        let h = if now {
            17. + 8. * odd(i + 4)
        } else {
            23. + 7. * odd(i + 4)
        };
        s.block(
            tone(c, (i as i32 * 7) % 19 - 7),
            [p.x, p.y, 8.5, 7.5],
            lo,
            lo + h,
        );
    }
    s.block(tone(c, 12), [m.x, m.y, 11., 10.], lo, lo + 37.);
    s.light(
        SHADE,
        Vec3::new(m.x, lo + 32., m.y + 5.06),
        Vec2::Y,
        [4., 3.2],
        true,
    );
    // Houses with a scoop on the roof, for the wind. It's like an ear, but for cool.
    for i in 0..44 {
        let a = TAU * i as f32 / 44.;
        let p = m + (94. + 34. * odd(i)) * Vec2::from_angle(a);
        if !on(1.1 * p, half) || p.x.abs() < 9. && p.y > 0. {
            continue;
        }
        let y = LOW + 3.;
        let c = tone(MUD, (i as i32 * 7) % 21 - 8);
        s.block(c, [p.x, p.y, 11., 10.], y - 1., y + 4.);
        s.dome_on(tone(c, 8), [p.x - 2., p.y], y + 3.9, 3., 2.);
        if i % 2 == 0 {
            s.block(tone(c, 9), [p.x + 3.6, p.y, 2.4, 2.4], y + 3.9, y + 7.);
            s.patch(
                SHADE,
                Vec3::new(p.x + 3.6, y + 5., p.y - 1.25),
                -Vec2::Y,
                [-0.8, 0.8],
                [0., 1.5],
            );
        }
    }
    crowd(s, if now { 8 } else { 24 }, [0., 96., 14., 30.], LOW + 3.);
    for i in 0..if now { 0 } else { 6 } {
        camel(
            s,
            Vec2::new(-3. + 2. * odd(i), 84. + 8. * i as f32),
            1.5,
            LOW + 3.,
        );
    }
}

/// The Tarikhaneh, in Damghan. It's so old it was made before anyone had decided what a mosque looked like. So it looks like a very fat
/// forest.
pub(super) fn tarikhaneh(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c: Colour = [196, 160, 118];
    s.block(tone(c, 16), [0., 2., 46., 52.], y - 1., y + 0.6);
    let y = y + 0.6;
    for (r, h) in [
        ([-22.5, 2., 1.6, 52.], 5.5),
        ([22.5, 2., 1.6, 52.], 5.5),
        ([0., -23.5, 46., 1.6], 6.5),
        ([-13.5, 27.5, 19., 1.6], 5.5),
        ([13.5, 27.5, 19., 1.6], 5.5),
    ] {
        s.block(tone(c, -4), r, y - 1., y + h);
    }
    // The pillars. I can't get my arms round one. I can't get my arms round most things.
    let pillar = |s: &mut Site, x: f32, z: f32| {
        let n = s.steps(14, 10, 6);
        s.post(
            tone(c, 6),
            Vec2::new(x, z),
            &[(0.95, y - 0.2), (0.9, y + 3.5)],
            n,
        );
        s.block(tone(c, 2), [x, z, 2.1, 2.1], y + 3.5, y + 3.9);
    };
    for k in 0..3 {
        for i in 0..6 {
            pillar(s, -14.5 + 5.8 * i as f32, -19. + 5.6 * k as f32);
        }
        s.block(
            tone(c, 4),
            [0., -19. + 5.6 * k as f32, 43., 1.2],
            y + 3.9,
            y + 6.,
        );
    }
    for i in 0..7 {
        let x = -17.4 + 5.8 * i as f32;
        for k in 0..3 {
            s.ridged(
                tone(c, 8),
                [x, -21. + 5.6 * k as f32, 5.7, 5.5],
                y + 5.8,
                0.4,
            );
            if i != 3 {
                s.dome_on(tone(c, 12), [x, -21. + 5.6 * k as f32], y + 5.9, 2.6, 1.9);
            }
        }
    }
    s.block(tone(c, 7), [0., -7., 8., 1.6], y + 5.9, y + 8.4);
    for k in [-1., 1.] {
        for i in 0..5 {
            pillar(s, 18.4 * k, -3. + 5.8 * i as f32);
        }
        s.block(tone(c, 9), [20.1 * k, 9., 4.6, 30.], y + 3.9, y + 6.2);
    }
    for i in 0..6 {
        pillar(s, -14.5 + 5.8 * i as f32, 23.6);
    }
    s.block(tone(c, 9), [0., 25., 41., 4.2], y + 3.9, y + 6.2);
    // The minaret came two hundred years after. It's got a jumper on with six different patterns.
    let p = Vec2::new(-32., -20.);
    let n = s.steps(20, 14, 8);
    let top = if now { 25. } else { 30. };
    s.post(c, p, &[(2.1, y - 1.), (1.5, y + top)], n);
    for k in 0..6 {
        let b = y + 3. + 3.7 * k as f32;
        let r = 2.1 - 0.021 * (b - y);
        s.post(
            [[224, 190, 144], [172, 132, 92]][k % 2],
            p,
            &[(r, b), (r + 0.06, b + 0.1), (r - 0.02, b + 2.4)],
            n,
        );
    }
    if !now {
        s.post(
            tone(c, 9),
            p,
            &[
                (1.5, y + 29.5),
                (2.2, y + 30.),
                (2.2, y + 30.8),
                (1., y + 30.9),
                (0.9, y + 33.),
                (0., y + 34.6),
            ],
            n,
        );
    }
    for i in 0..40 {
        let a = TAU * i as f32 / 40.;
        let p = Vec2::from_angle(a) * (62. + 26. * odd(i));
        if !on(1.08 * p, half) || p.x.abs() < 9. && p.y > 0. {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 8);
        s.block(c, [p.x, p.y, 10., 9.], y - 1.6, y + 3.4);
        for k in 0..2 {
            s.dome_on(
                tone(c, 7),
                [p.x - 2.4 + 4.8 * k as f32, p.y],
                y + 3.3,
                2.3,
                1.7,
            );
        }
    }
    crowd(s, if now { 9 } else { 20 }, [0., 8., 26., 22.], y);
    crowd(s, 6, [0., 44., 14., 18.], y - 0.6);
    bush(s, Vec2::new(36., 18.), y - 0.6, 8., 1);
}
