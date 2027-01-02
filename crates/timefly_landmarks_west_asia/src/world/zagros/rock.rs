//! Four places where somebody looked at a hill and thought, that'd do.
use super::*;

/// Where the cliff's brink is at Naqsh-e Rostam, so that everybody agrees.
fn brow(x: f32) -> f32 {
    -34. + 3. * (0.021 * x + 0.5).sin()
        + 1.8 * (0.05 * x).sin()
        + 1. * (0.11 * x + 2.).sin()
        + 0.5 * (0.23 * x).sin()
        - 50. * ease(95., 190., x.abs())
}

/// Naqsh-e Rostam. Four kings of Persia are in the cliff, and their front doors are shaped like a big plus. I don't know what it's
/// plus. It doesn't say.
pub(super) fn rostam(s: &mut Site) {
    let phase = s.phase;
    let (cubed, carved) = (phase == Some("kings"), phase != Some("kings"));
    let half = [190., 160.];
    let high = |p: Vec2| {
        let d = brow(p.x) - p.y;
        let top = 52. + 5. * (0.03 * p.x).sin() + 3. * (0.07 * p.x + 1.).sin()
            - 16. * ease(90., 170., p.x.abs());
        LOW + 3. + top * ease(-2., 3., d) - 0.22 * (d - 3.).max(0.)
            + 3. * ease(14., 2., -d) * ease(-2., 0., -d)
    };
    ground(s, half, [150, 128], high, |p, y, steep| {
        let d = brow(p.x) - p.y;
        let band = (0.55 * y + 1.5 * (0.05 * p.x).sin()).sin();
        let rock = mix([206, 176, 138], [172, 138, 106], 0.5 + 0.4 * band);
        let c = mix(
            mix(dust(p), [176, 166, 112], ease(40., 80., p.y)),
            [190, 162, 126],
            ease(-6., 0., d),
        );
        mix(c, rock, ease(0.5, 1.4, steep).max(0.6 * ease(0., 6., d)))
    });
    let y = LOW + 3.;
    let pale: Colour = [224, 198, 160];
    for (i, (x, deep)) in [(-66., 1.), (-26., 0.), (10., 0.), (48., 1.)]
        .into_iter()
        .enumerate()
    {
        let c = tone(pale, [0, 6, 2, -6][i]);
        // The cliff's been shaved flat for each king. Some of the kings hadn't.
        let z = (-5..=5)
            .map(|k| brow(x + 2.3 * k as f32))
            .fold(-99., f32::max)
            + 2.6
            + 0.4 * deep;
        s.placed(Vec2::new(x, z), 0., |s| {
            s.block(c, [0., -4., 10.9, 8.], y + 14., y + 37.);
            s.block(c, [0., -4., 18.5, 8.], y + 21.6, y + 29.2);
            s.light(
                SHADE,
                Vec3::new(0., y + 21.8, 0.08),
                Vec2::Y,
                [1.7, 5.2],
                false,
            );
            for u in [-7.2, -3.6, 3.6, 7.2] {
                s.block(tone(c, 12), [u, 0.1, 1., 0.9], y + 21.6, y + 27.4);
                s.block(tone(c, 4), [u, 0.1, 1.9, 1.], y + 27.4, y + 28.2);
            }
            s.block(tone(c, 14), [0., 0.1, 18.5, 1.1], y + 28.2, y + 29.2);
            // Thirty little people holding up the king's floor. He isn't heavy. It's the principle.
            for row in 0..2 {
                let lo = y + 30.2 + 2.3 * row as f32;
                s.block(tone(c, 9), [0., 0.1, 8.6, 0.5], lo + 1.8, lo + 2.2);
                for k in 0..if s.near() { 14 } else { 0 } {
                    s.block(
                        tone(c, -30),
                        [-3.9 + 0.6 * k as f32, 0.1, 0.3, 0.3],
                        lo,
                        lo + 1.7,
                    );
                }
            }
            s.block(tone(c, -34), [-1.8, 0.1, 0.7, 0.4], y + 34.8, y + 36.5);
            s.block(tone(c, -34), [1.9, 0.1, 0.9, 0.4], y + 34.8, y + 35.8);
        });
        if carved {
            // Later kings wanted to be on it as well, so they're underneath, on horses, winning.
            s.placed(Vec2::new(x, z + 1.3), 0., |s| {
                s.block(tone(c, -7), [0., -4., 12.5, 8.], y - 1., y + 7.6);
                for (u, k) in [(-3., 1.), (3.1, -1.)] {
                    let c = tone(c, 13);
                    s.taper(c, [u, 0.1, 3.8, 0.7], y + 2.6, y + 4.4, [3.6, 0.7]);
                    for v in [-1.5, 1.4] {
                        s.block(c, [u + v, 0.1, 0.5, 0.6], y + 0.7, y + 2.7);
                    }
                    s.beam(
                        c,
                        Vec3::new(u + 1.5 * k, y + 4., 0.3),
                        Vec3::new(u + 2.4 * k, y + 5.2, 0.3),
                        0.8,
                    );
                    s.block(c, [u, 0.1, 1., 0.7], y + 4.3, y + 6.1);
                    s.boulder(c, Vec2::new(u, 0.2), y + 6., 0.6);
                }
            });
        }
    }
    // The cube. It's a stone box with a door upstairs and nobody knows what was in it. My guess is a smaller box.
    let p = Vec2::new(-52., 12.);
    let c: Colour = [226, 212, 184];
    let lo = y - if cubed { 1. } else { 2. };
    s.placed(p, 0., |s| {
        for k in 0..3 {
            let w = 10.6 - 1.1 * k as f32;
            s.block(
                tone(c, -6),
                [0., 0., w, w],
                lo - 1. + 0.5 * k as f32,
                lo + 1. + 0.5 * k as f32,
            );
        }
        s.block(c, [0., 0., 7.3, 7.3], lo + 1., lo + 13.6);
        s.block(tone(c, 9), [0., 0., 7.8, 7.8], lo + 13.5, lo + 14.1);
        s.taper(
            tone(c, 3),
            [0., 0., 7.6, 7.6],
            lo + 14.,
            lo + 14.8,
            [3., 3.],
        );
        for k in 0..4 {
            s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
                for (u, v) in [
                    (-1.7, 3.4),
                    (1.7, 3.4),
                    (-1.7, 6.6),
                    (1.7, 6.6),
                    (-1.7, 10.),
                    (1.7, 10.),
                ] {
                    s.patch(
                        [92, 86, 82],
                        Vec3::new(u, lo + v, 3.7),
                        Vec2::Y,
                        [-0.5, 0.5],
                        [0., 1.3],
                    );
                }
            });
        }
        s.patch(
            SHADE,
            Vec3::new(0., lo + 6., 3.72),
            Vec2::Y,
            [-0.8, 0.8],
            [0., 1.9],
        );
        for i in 0..12 {
            s.block(
                tone(c, 6),
                [0., 9. - 0.45 * i as f32, 2.4, 0.5],
                lo,
                lo + 1. + 0.42 * i as f32,
            );
        }
    });
    if phase == Some("now") {
        crowd(s, 18, [0., 24., 120., 20.], y);
    } else {
        for i in 0..if cubed { 9 } else { 14 } {
            beast(
                s,
                Beast {
                    coat: [[126, 86, 62], [206, 196, 182], [86, 66, 56]][i % 3],
                    size: [1.9, 1.5, 0.6],
                    horns: 0.,
                },
                Vec2::new(-20. + 8. * (i % 8) as f32, 34. + 9. * (i / 8) as f32),
                0.4 * odd(i),
                y,
            );
        }
        crowd(s, 26, [10., 22., 110., 14.], y);
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(
            -150. + 300. * (0.618 * i as f32).fract(),
            58. + 70. * odd(i),
        );
        if on(1.06 * p, half) {
            bush(s, p, y, 1.5 + 2.5 * odd(i), i);
        }
    }
}

/// Karaftu. It's a cave with four floors and a stairs, and over one door it says in Greek that Hercules lives here and nothing bad can
/// come in. I came in. So that's nice to know.
pub(super) fn karaftu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let brink = |x: f32| {
        -24. + 3. * (0.03 * x).sin()
            + 1.5 * (0.07 * x + 1.).sin()
            + 0.8 * (0.15 * x).sin()
            + 0.4 * (0.31 * x).sin()
            - 40. * ease(80., 160., x.abs())
    };
    let high = |p: Vec2| {
        let d = brink(p.x) - p.y;
        let slope = 18. * ease(110., 0., -d);
        LOW + 2.
            + if d > 0. { 18. } else { slope }
            + (38. - 14. * ease(60., 150., p.x.abs())) * ease(-1.5, 3., d)
            + 0.06 * d.max(0.)
    };
    ground(s, half, [136, 120], high, |p, y, steep| {
        let grass = mix([156, 156, 96], [186, 166, 116], 0.5 + 0.9 * slow(p, 0.05));
        let rock = mix(
            [222, 210, 190],
            [176, 160, 140],
            0.5 + 0.45 * (0.4 * y + 2. * (0.04 * p.x).sin()).sin(),
        );
        mix(grass, rock, ease(0.5, 1.3, steep))
    });
    let c: Colour = [214, 200, 178];
    let foot = LOW + 20.;
    let z = (-9..=9).map(|k| brink(3. * k as f32)).fold(-99., f32::max) + 2.2;
    let bulge = |x: f32| 0.9 * (0.9 * (x / 6.).round()).sin();
    for k in -5i32..=5 {
        let x = 6. * k as f32;
        s.block(
            tone(c, (k * 5).rem_euclid(13) - 7),
            [x, z - 5. + bulge(x), 6., 10.],
            foot - 6.,
            foot + 26.5 + 4. * odd((k + 9) as usize),
        );
    }
    for k in [-1., 1.] {
        s.taper(
            tone(c, -8),
            [37. * k, z - 7., 9., 10.],
            foot - 6.,
            foot + 19.,
            [6., 6.],
        );
    }
    // Windows wherever somebody wanted to look out. It wasn't a meeting.
    for (x, h, w, t) in [
        (-21., 7., 2., 2.4),
        (-15., 7.4, 1.5, 1.8),
        (-8., 7., 2.2, 2.6),
        (13., 7.2, 1.8, 2.),
        (20., 7.5, 2.4, 2.4),
        (-18., 13., 2.6, 2.2),
        (-10., 13.4, 1.6, 1.8),
        (-3., 13., 2., 2.6),
        (5., 13.2, 2.2, 2.2),
        (16., 13.6, 1.6, 1.8),
        (22., 13., 1.4, 1.8),
        (-12., 19.2, 2.2, 2.4),
        (-4., 19., 3.4, 3.),
        (4., 19.4, 1.6, 1.8),
        (11., 19., 2.2, 2.4),
    ] {
        s.light(
            SHADE,
            Vec3::new(x, foot + h, z + bulge(x - 0.3) + 0.06),
            Vec2::Y,
            [w, t],
            true,
        );
    }
    s.light(
        SHADE,
        Vec3::new(0., foot + 0.2, z + 0.1),
        Vec2::Y,
        [5.6, 10.5],
        true,
    );
    // This one's Hercules's. It's got his name on the lintel. He's out.
    s.block(
        tone(c, 15),
        [-4., z + 0.3 + bulge(-4.), 3.8, 0.8],
        foot + 22.1,
        foot + 23.,
    );
    for (k, (a, b, lo, hi)) in [
        (-26., -5., 0., 7.),
        (-5., -24., 7., 13.),
        (-24., -6., 13., 19.),
    ]
    .into_iter()
    .enumerate()
    {
        let n = s.steps(12, 9, 4);
        let wood: Colour = if now { [122, 126, 132] } else { [146, 112, 78] };
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32;
            let h = foot + lo + (hi - lo) * f;
            s.block(
                wood,
                [
                    a + (b - a) * f,
                    z + 1.2 + 0.1 * k as f32,
                    21. / n as f32,
                    1.6,
                ],
                h - 0.3,
                h,
            );
        }
        s.block(
            tone(wood, -12),
            [b, z + 1.2, 4., 2.4],
            foot + hi - 0.35,
            foot + hi,
        );
        for u in [-1.6, 1.6] {
            s.block(
                tone(wood, -20),
                [b + u, z + 2.2, 0.25, 0.25],
                foot - 1.,
                foot + hi,
            );
        }
    }
    for i in 0..9 {
        let p =
            Vec2::new(-60. + 15. * i as f32, 0.) + Vec2::new(5. * odd(i), 2. + 30. * odd(i + 9));
        s.boulder(tone(c, -12), p, high(p) - 0.5, 1. + 2. * odd(i + 3));
    }
    for i in 0..s.steps(50, 30, 9) {
        let p = Vec2::new(
            -130. + 260. * (0.618 * i as f32).fract(),
            10. + 100. * odd(i),
        );
        if on(1.06 * p, half) {
            bush(s, p, high(p), 1.5 + 2.5 * odd(i), i);
        }
    }
    for i in 0..if now { 6 } else { 12 } {
        let p = Vec2::new(-20. + 7. * (i % 6) as f32, 6. + 9. * (i / 6) as f32);
        crowd(s, 1, [p.x, p.y, 1., 1.], high(p));
        let q = p + Vec2::new(28., 24.);
        if !now {
            beast(
                s,
                Beast {
                    coat: [[226, 216, 200], [92, 76, 66]][i % 2],
                    size: [0.9, 0.65, 0.35],
                    horns: 0.3,
                },
                q,
                5. * odd(i),
                high(q),
            );
        }
    }
}

/// Istakhr. It was the king's town after Persepolis got burnt. They took the best columns with them, because you don't leave a bull's
/// head just lying about.
pub(super) fn istakhr(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 200.];
    let rim = |p: Vec2| {
        let q = p / Vec2::new(1.25, 1.);
        let a = q.y.atan2(q.x);
        q.length() / (1. + 0.05 * (2. * a + 1.).sin() + 0.03 * (5. * a).sin())
    };
    let high = |p: Vec2| {
        let r = rim(p);
        let lumps = if now {
            1.2 * slow(p, 0.09) + 0.7 * slow(p, 0.17)
        } else {
            0.
        };
        LOW + 3. + (5. + lumps) * ease(136., 124., r)
    };
    ground(s, half, [130, 114], high, |p, _, steep| {
        let field = mix(
            [126, 150, 82],
            [196, 172, 118],
            ease(-0.2, 0.3, slow(p, 0.03)),
        );
        let town = mix([192, 150, 112], [170, 128, 94], 0.5 + 0.9 * slow(p, 0.07));
        mix(
            mix(town, field, ease(134., 144., rim(p))),
            [152, 118, 90],
            ease(0.3, 1., steep),
        )
    });
    let stone: Colour = [196, 188, 172];
    let c = tone(MUD, 4);
    let y = LOW + 8.;
    let n = 40;
    let wall = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        let d = Vec2::from_angle(a) * Vec2::new(1.25, 1.);
        let d = d / rim(d);
        126. * d
    };
    for i in 0..n {
        let (p, q) = (wall(i), wall((i + 1) % n));
        let (m, d) = (0.5 * (p + q), q - p);
        let hole = i == 9 || i == 10;
        if !hole {
            let h = if now { -0.5 + 2.5 * odd(i) } else { 7. };
            s.placed(m, d.y.atan2(d.x), |s| {
                s.block(
                    tone(c, (i as i32 * 5) % 11 - 5),
                    [0., 0., d.length() + 1.5, 4.],
                    LOW + 2.,
                    y + h,
                )
            });
        }
        if i % 2 == 0 {
            let h = if now { 1.2 + 2. * odd(i + 5) } else { 9.5 };
            s.post(
                tone(c, 6),
                p,
                &[(4.2, LOW + 2.), (3.7, y + h)],
                s.steps(12, 9, 6),
            );
        }
    }
    // The mosque. Somebody had a lot of old columns with bulls on, and it seemed a waste.
    let m = Vec2::new(-14., -20.);
    let column = |s: &mut Site, p: Vec2, lo: f32, bull: bool| {
        let n = s.steps(12, 9, 6);
        s.post(
            tone(stone, -6),
            p,
            &[
                (1.1, lo - 0.5),
                (1., lo + 0.8),
                (0.62, lo + 0.9),
                (0.54, lo + 7.6),
            ],
            n,
        );
        if bull {
            s.block(tone(stone, 6), [p.x, p.y, 2.8, 0.9], lo + 7.6, lo + 8.7);
            for k in [-1., 1.] {
                s.beam(
                    tone(stone, 6),
                    Vec3::new(p.x + 1.1 * k, lo + 8.5, p.y),
                    Vec3::new(p.x + 1.9 * k, lo + 9.1, p.y),
                    0.7,
                );
            }
        }
    };
    if now {
        let p = m + Vec2::new(-10., 6.);
        column(s, p, high(p), true);
        for i in 0..26 {
            let p = m + Vec2::new(-26. + 52. * odd(i), -22. + 44. * odd(i + 30));
            let g = high(p);
            if i % 4 == 0 {
                s.beam(
                    tone(stone, -5),
                    point(p, g + 0.5),
                    point(p + 4. * Vec2::from_angle(6. * odd(i)), g + 0.5),
                    1.,
                );
            } else {
                s.block(
                    tone(stone, (i as i32 * 7) % 15 - 9),
                    [p.x, p.y, 1.6, 1.1],
                    g - 0.4,
                    g + 0.7,
                );
            }
        }
        for i in 0..90 {
            let p = Vec2::from_angle(2.4 * i as f32) * 112. * odd(i).sqrt() * Vec2::new(1.2, 0.95);
            s.boulder(tone(c, -14), p, high(p) - 0.5, 0.5 + 0.8 * odd(i + 3));
        }
        for (x, z) in [(58., 24.), (-76., 30.), (40., -66.)] {
            rooms(
                s,
                tone(c, -6),
                [x, z, 22., 17.],
                high(Vec2::new(x, z)) - 1.,
                2.,
            );
        }
        crowd(s, 5, [-10., 20., 20., 10.], y);
        for i in 0..14 {
            let p = Vec2::new(40. + 24. * odd(i), 60. + 20. * odd(i + 9));
            beast(
                s,
                Beast {
                    coat: [[226, 216, 200], [92, 76, 66]][i % 2],
                    size: [0.9, 0.65, 0.35],
                    horns: 0.3,
                },
                p,
                5. * odd(i),
                high(p),
            );
        }
    } else {
        s.block(tone(stone, 4), [m.x, m.y, 60., 52.], y - 1., y + 0.6);
        let lo = y + 0.6;
        for (r, h) in [
            ([m.x, m.y - 25., 60., 2.], 9.),
            ([m.x - 29., m.y, 2., 52.], 7.),
            ([m.x + 29., m.y, 2., 52.], 7.),
        ] {
            s.block(tone(c, 10), r, lo - 1., lo + h);
        }
        for i in 0..9 {
            for k in 0..3 {
                column(
                    s,
                    m + Vec2::new(-24. + 6. * i as f32, -19. + 6. * k as f32),
                    lo,
                    k == 2 || s.near(),
                );
            }
        }
        s.block(
            [142, 106, 78],
            [m.x, m.y - 13.5, 57., 20.],
            lo + 9.1,
            lo + 10.2,
        );
        for k in [-1., 1.] {
            for i in 0..5 {
                column(s, m + Vec2::new(24. * k, 2. + 5.5 * i as f32), lo, true);
            }
            s.block(
                [142, 106, 78],
                [m.x + 25.5 * k, m.y + 12.5, 7., 27.],
                lo + 9.1,
                lo + 10.,
            );
        }
        let mut k = 0;
        for i in 0..130 {
            let p = Vec2::new(
                -130. + 20. * (i % 14) as f32 + 3. * odd(i),
                -100. + 20. * (i / 14) as f32 + 3. * odd(i + 40),
            );
            if rim(p) > 112. || (p - m).abs().max_element() < 42. || p.x.abs() < 8. && p.y > 0. {
                continue;
            }
            k += 1;
            let c = tone(MUD, (k * 7) % 21 - 8);
            s.block(c, [p.x, p.y, 12., 11.], y - 1., y + 3.4 + 1.6 * odd(i + 5));
        }
        for i in 0..8 {
            camel(
                s,
                Vec2::new(-4. + 2. * odd(i), 142. + 5. * i as f32),
                1.5,
                LOW + 3.,
            );
        }
        crowd(s, 30, [0., 56., 9., 84.], y);
        crowd(s, 16, [m.x, m.y + 14., 36., 20.], lo);
    }
    bush(s, Vec2::new(118., 98.), LOW + 3., 20., 1);
}

/// Kuh-e Khwaja. There's a big flat black hill in the middle of a lake, and it's the only hill there is. So everybody who ever wanted a
/// hill came to this one.
pub(super) fn khwaja(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 210.];
    let brink = |x: f32| {
        -60. + 10. * (0.02 * x + 1.).sin()
            + 5. * (0.045 * x).sin()
            + 3. * (0.1 * x + 2.).sin()
            + 1.5 * (0.21 * x).sin()
    };
    let high = |p: Vec2| {
        let d = brink(p.x) - p.y;
        let bench = 30. * ease(-130., 0., d) + 5. * slow(p, 0.03) * ease(-120., -40., d);
        LOW + 2. + bench + 34. * ease(-7., 9., d)
    };
    ground(s, half, [140, 128], high, |p, y, steep| {
        let d = brink(p.x) - p.y;
        let black = mix([92, 80, 72], [122, 102, 86], 0.5 + 0.9 * slow(p, 0.06));
        let sand = mix([206, 178, 138], [184, 152, 114], 0.5 + 0.9 * slow(p, 0.05));
        let c = mix(sand, black, ease(-34., -4., d));
        let c = if now {
            c
        } else {
            mix([96, 146, 152], c, ease(LOW + 2.2, LOW + 3.4, y))
        };
        mix(c, [74, 64, 60], 0.7 * ease(0.6, 1.6, steep))
    });
    let c: Colour = [206, 172, 130];
    let keep = |i: usize, h: f32| if now { h * (0.3 + 0.5 * odd(i)) } else { h };
    // A yard on a shelf, with rooms all round and a fire at the top end.
    let m = Vec2::new(0., 12.);
    let lo = high(m + Vec2::new(0., -30.)).max(high(m)) + 0.5;
    s.block(tone(c, -4), [m.x, m.y, 76., 72.], LOW, lo);
    let (a, b) = (36., 34.);
    for (i, (r, h)) in [
        ([-a, 0., 8., 2. * b], 8.),
        ([a, 0., 8., 2. * b], 8.),
        ([-22., b, 30., 7.], 8.),
        ([22., b, 30., 7.], 8.),
        ([0., -b, 76., 8.], 11.),
    ]
    .into_iter()
    .enumerate()
    {
        let r = [m.x + r[0], m.y + r[1], r[2], r[3]];
        s.block(tone(c, 2 * i as i32), r, lo - 1., lo + keep(i, h));
        if now {
            s.broken(tone(c, 5), r, lo + keep(i, h) - 0.3, 1.6);
        }
    }
    for k in [-1., 1.] {
        iwan(
            s,
            tone(c, 7),
            m + Vec2::new(31. * k, 0.),
            -0.5 * PI * k,
            [12., keep(7, 12.)],
            lo,
            None,
        );
        for i in 0..4 {
            let z = m.y - 24. + 7. * i as f32 + if i > 1 { 20. } else { 0. };
            s.light(
                tone(c, -56),
                Vec3::new(m.x + 31.9 * k, lo, z),
                -Vec2::X * k,
                [4., keep(3, 7.) * 0.7],
                true,
            );
        }
    }
    iwan(
        s,
        tone(c, 9),
        m + Vec2::new(0., b + 1.),
        0.,
        [12., keep(9, 14.)],
        lo,
        None,
    );
    let f = m + Vec2::new(0., -b - 13.);
    let top = lo + 5.;
    s.block(tone(c, 3), [f.x, f.y, 30., 22.], LOW, top);
    for k in 0..4 {
        s.placed(f, 0.5 * PI * k as f32, |s| {
            for u in [-1., 1.] {
                s.block(
                    tone(c, 6),
                    [5. * u, 6.2, 4., 2.6],
                    top - 1.,
                    top + keep(k + 3, 8.5),
                );
            }
            if !now {
                s.block(tone(c, 9), [0., 6.2, 15., 2.6], top + 6.5, top + 9.);
            }
        });
    }
    if now {
        bits(s, tone(c, -12), 20, [m.x, m.y, 56., 50.], lo);
    } else {
        s.dome_on(tone(c, 13), [f.x, f.y], top + 8.9, 7., 6.6);
        s.light(
            [246, 166, 72],
            Vec3::new(f.x, top, f.y + 2.),
            Vec2::Y,
            [1.2, 2.2],
            true,
        );
        s.block(tone(c, 15), [f.x, f.y, 3., 3.], top - 0.2, top + 0.8);
    }
    // The way up. It goes in by the gate like a polite road.
    let n = s.steps(30, 20, 8);
    for i in 0..n {
        let g = (i as f32 + 0.5) / n as f32;
        let p = m + Vec2::new(0., b + 62. - 58. * g);
        let base = high(m + Vec2::new(0., b + 62.));
        s.block(
            tone(c, 12),
            [p.x, p.y, 7., 58. / n as f32 + 0.05],
            LOW,
            base + (lo - base) * g + 0.3,
        );
    }
    // Two little white tombs on the top. One's the gentleman the hill's called after.
    for (x, r) in [(-70., 3.4), (84., 2.6)] {
        let p = Vec2::new(x, brink(x) - 26.);
        let g = high(p);
        s.block(
            [232, 222, 202],
            [p.x, p.y, 2.4 * r, 2.4 * r],
            g - 2.,
            g + 4.,
        );
        s.dome_on([240, 232, 216], [p.x, p.y], g + 3.9, r, r);
    }
    for i in 0..s.steps(70, 40, 12) {
        let x = -190. + 380. * (0.618 * i as f32).fract();
        let p = Vec2::new(x, brink(x) + 4. + 26. * odd(i));
        if on(1.1 * p, half) && (p.x.abs() > 46. || p.y < -60.) {
            s.boulder(
                [[86, 76, 70], [106, 90, 78]][i % 2],
                p,
                high(p) - 1.,
                1.5 + 2.5 * odd(i + 5),
            );
        }
    }
    crowd(s, if now { 7 } else { 24 }, [m.x, m.y, 46., 44.], lo);
    if !now {
        for i in 0..40 {
            let p = Vec2::from_angle(PI * (0.06 + 0.88 * odd(i))) * (158. + 26. * odd(i + 20));
            if on(1.06 * p, half) {
                s.post(
                    tone([136, 156, 82], (i as i32 * 7) % 21 - 10),
                    p,
                    &[(1.2, LOW - 0.2), (1.6, LOW + 1.8), (0.4, LOW + 3.2)],
                    5,
                );
            }
        }
    }
}
