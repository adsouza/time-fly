//! Things people built so nobody would come in, and a few they hoped you would.
use super::*;

/// Four walls with a round tower on every corner and half a one in the middle of each side. The door's on `+x`.
pub(super) fn minya(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [75., 75.], 3., |p| {
        mix([126, 146, 82], [186, 166, 116], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 3.;
    let c: Colour = [226, 212, 184];
    let (a, b) = (33., 36.);
    let h = if now { 4. } else { 12. };
    for k in [-1., 1.] {
        for (r, i) in [([a * k, 0., 2., 2. * b], 0), ([0., b * k, 2. * a, 2.], 1)] {
            if now {
                s.broken(c, r, y - 1., h);
                s.block(
                    BASALT,
                    [r[0], r[1], r[2] + 0.3, r[3] + 0.3],
                    y - 1.,
                    y + 1.1,
                );
            } else if i == 0 && k > 0. {
                for j in [-1., 1.] {
                    s.block(c, [a, j * 19.5, 2., 33.], y - 1., y + h);
                }
            } else {
                s.block(c, r, y - 1., y + h);
            }
        }
        for j in [-1., 1.] {
            tower(
                s,
                c,
                Vec2::new(a * k, b * j),
                3.4,
                [y, if now { h + 1. } else { h + 1.4 }],
            );
        }
        tower(
            s,
            c,
            Vec2::new(0., b * k),
            2.7,
            [y, if now { h - 1. } else { h + 1.4 }],
        );
    }
    tower(
        s,
        c,
        Vec2::new(-a, 0.),
        2.7,
        [y, if now { h - 1. } else { h + 1.4 }],
    );
    for k in [-1., 1.] {
        tower(
            s,
            tone(c, 6),
            Vec2::new(a + 1., 4.2 * k),
            3.,
            [y, if now { 3.2 } else { h + 2.6 }],
        );
    }
    if now {
        for (i, r) in [
            [-20., -24., 20., 20.],
            [3., -25., 20., 18.],
            [-22., 24., 18., 18.],
            [2., 25., 24., 18.],
            [22., -24., 15., 18.],
        ]
        .into_iter()
        .enumerate()
        {
            rooms(s, tone(c, -6 + 3 * i as i32), r, y, 1.5);
        }
        for i in 0..9 {
            let p = Vec2::from_angle(0.7 * i as f32) * Vec2::new(11., 11.);
            s.post(
                tone(c, 6),
                p,
                &[(0.5, y - 0.3), (0.46, y + 0.9 + 1.2 * odd(i))],
                8,
            );
        }
        bits(s, c, 30, [0., 0., 56., 60.], y);
        crowd(s, 4, [6., 2., 12., 10.], y);
    } else {
        s.dome_on([196, 168, 122], [a - 1., 0.], y + 9., 3.4, 3.6);
        s.block(c, [a - 1., 0., 5., 5.6], y + 5.6, y + 9.4);
        for (i, r) in [
            [-22.5, 0., 19., 70.],
            [22.5, -22., 19., 26.],
            [22.5, 22., 19., 26.],
            [0., -25., 26., 20.],
            [0., 25., 26., 20.],
        ]
        .into_iter()
        .enumerate()
        {
            s.block(tone([216, 196, 158], -5 + 3 * i as i32), r, y - 1., y + 8.);
        }
        for k in [-1., 1.] {
            columns::row(
                s,
                tone(c, 8),
                [Vec2::new(-11., 13. * k), Vec2::new(11., 13. * k)],
                7,
                [y, 5.],
                0.4,
                true,
            );
        }
        crowd(s, 14, [0., 0., 20., 18.], y);
        for i in 0..6 {
            beast(
                s,
                DONKEY,
                Vec2::new(46. + 4. * i as f32, -3. + 6. * odd(i)),
                PI,
                y,
            );
        }
    }
    for i in 0..s.steps(20, 14, 5) {
        let p = Vec2::from_angle(2.4 * i as f32) * (54. + 8. * odd(i));
        if p.x < 30. {
            palm(s, p, LOW + 2.6, 5. + 3. * odd(i));
        }
    }
    bush(s, Vec2::new(-52., 40.), LOW + 2.9, 17., 1);
}

fn tower(s: &mut Site, c: Colour, p: Vec2, r: f32, [y, h]: [f32; 2]) {
    s.post(
        tone(c, 5),
        p,
        &[(1.06 * r, y - 1.), (r, y + h)],
        s.steps(12, 10, 6),
    );
}

/// Ramla's tower. It had a whole mosque, and the mosque went, and the tower said, well, I'm stopping here.
pub(super) fn ramla(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [80., 75.], 3., |p| {
        let sand = mix([216, 198, 160], [186, 166, 122], 0.5 + 0.9 * slow(p, 0.05));
        mix(
            sand,
            [136, 152, 88],
            if now { ease(30., 52., p.length()) } else { 0. },
        )
    });
    let y = LOW + 3.;
    let c: Colour = [228, 216, 192];
    let t = Vec2::new(0., -38.);
    // Six floors. Each one's got its own idea about windows.
    s.block(tone(c, -8), [t.x, t.y, 10.6, 10.6], y - 1., y + 1.);
    for f in 0..6 {
        let (lo, r) = (y + 1. + 4.35 * f as f32, 4.9 - 0.12 * f as f32);
        s.block(
            tone(c, 3 * (f % 2)),
            [t.x, t.y, 2. * r, 2. * r],
            lo - 0.1,
            lo + 4.35,
        );
        s.block(
            tone(c, 10),
            [t.x, t.y, 2. * r + 0.3, 2. * r + 0.3],
            lo + 4.05,
            lo + 4.37,
        );
        for a in 0..4 {
            s.placed(t, 0.5 * PI * a as f32, |s| {
                let n = [1, 2, 3, 3, 2, 3][f as usize];
                for i in 0..n {
                    let x = 2.7 * (i as f32 - 0.5 * (n - 1) as f32);
                    s.light(
                        SHADE,
                        Vec3::new(x, lo + 1., r + 0.04),
                        Vec2::Y,
                        [1.3, 2.7],
                        true,
                    );
                }
                for k in [-1., 1.] {
                    s.block(tone(c, 7), [(r - 0.3) * k, r, 0.9, 0.7], lo - 0.1, lo + 4.1);
                }
            });
        }
    }
    let top = y + 27.1;
    if now {
        s.broken(tone(c, 5), [t.x, t.y, 6., 6.], top - 0.4, 1.2);
    } else {
        s.post(tone(c, 7), t, &[(2.6, top - 0.1), (2.6, top + 3.)], 8);
        s.dome_on(tone(c, 9), t.to_array(), top + 2.9, 2.6, 2.4);
    }
    // The wall round the yard, and the long room at the far end, that looks at Mecca.
    for (r, h) in [
        ([-46., 4., 1.4, 84.], 6.),
        ([46., 4., 1.4, 84.], 6.),
        ([-26., -38., 41., 1.4], 6.),
        ([26., -38., 41., 1.4], 6.),
        ([0., 46., 93., 1.6], 8.),
    ] {
        if now {
            s.broken(tone(c, -12), r, y - 1., 1.8);
        } else {
            s.block(tone(c, -12), r, y - 1., y + h);
        }
    }
    if now {
        for i in 0..13 {
            let x = -42. + 7. * i as f32;
            if i > 8 {
                s.block(c, [x, 34., 1.5, 1.5], y - 1., y + 5.);
                s.block(c, [x - 3.5, 34., 7.02, 1.3], y + 4.4, y + 6.);
            } else {
                s.block(c, [x, 34., 1.5, 1.5], y - 1., y + 0.8 + 1.6 * odd(i));
            }
        }
        for i in 0..4 {
            s.taper(
                [216, 206, 186],
                [-26. + 5. * i as f32, -8., 1.2, 2.6],
                y - 0.2,
                y + 0.9,
                [0.8, 2.],
            );
        }
        crowd(s, 6, [6., -24., 20., 14.], y);
        for i in 0..5 {
            palm(s, Vec2::new(-34. + 15. * i as f32, 58.), y, 7.5);
        }
    } else {
        for i in 0..13 {
            let x = -45. + 7.5 * i as f32;
            s.block(c, [x, 33.4, 1.5, 1.5], y - 1., y + 6.);
        }
        s.block(c, [0., 39.6, 92., 14.], y + 5.6, y + 8.2);
        for i in 0..12 {
            s.dome_on(tone(c, 9), [-41.2 + 7.5 * i as f32, 39.6], y + 8.1, 3., 1.8);
        }
        for k in [-1., 1.] {
            s.block(c, [42.4 * k, -2., 6.6, 70.], y + 5., y + 6.2);
            columns::row(
                s,
                tone(c, 8),
                [Vec2::new(39. * k, -34.), Vec2::new(39. * k, 30.)],
                11,
                [y, 5.],
                0.42,
                true,
            );
        }
        s.block(tone(c, 4), [0., 4., 9., 9.], y - 1., y + 4.);
        s.dome_on([126, 156, 142], [0., 4.], y + 3.9, 4., 3.4);
        crowd(s, 26, [0., 12., 60., 34.], y);
    }
    bush(s, Vec2::new(60., 50.), LOW + 2.9, 16., 1);
}

/// Mount Zion. The church is round, with a round hat, and four little turrets, in case the hat gets lonely.
pub(super) fn zion(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [65., 65.], 3., |p| {
        mix(
            [216, 202, 172],
            [176, 166, 116],
            ease(26., 46., p.length()) * (0.6 + 0.6 * slow(p, 0.06)),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [232, 220, 192];
    let lead: Colour = [122, 134, 142];
    let n = s.steps(20, 14, 8);
    if now {
        s.post(c, Vec2::ZERO, &[(15.4, y - 1.), (15.4, y + 15.)], n);
        s.post(
            tone(c, 10),
            Vec2::ZERO,
            &[(15.8, y + 14.4), (15.8, y + 15.2)],
            n,
        );
        s.post(lead, Vec2::ZERO, &[(15.6, y + 15.1), (10.6, y + 18.6)], n);
        s.post(c, Vec2::ZERO, &[(10.4, y + 17.6), (10.4, y + 22.)], n);
        s.post(
            lead,
            Vec2::ZERO,
            &[(11., y + 21.9), (8., y + 26.), (0., y + 35.)],
            n,
        );
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5) / n as f32;
            s.placed(Vec2::ZERO, a - 0.5 * PI, |s| {
                let w = (PI / n as f32).cos();
                s.light(
                    SHADE,
                    Vec3::new(0., y + 6., 15.4 * w + 0.06),
                    Vec2::Y,
                    [1.5, 5.],
                    true,
                );
                s.light(
                    SHADE,
                    Vec3::new(0., y + 18.9, 10.4 * w + 0.05),
                    Vec2::Y,
                    [1., 2.3],
                    true,
                );
            });
        }
        for i in 0..4 {
            let p = 15.4 * Vec2::from_angle(0.25 * PI + 0.5 * PI * i as f32);
            s.post(tone(c, 6), p, &[(2.5, y - 1.), (2.5, y + 20.)], 10);
            s.post(lead, p, &[(2.9, y + 19.9), (0., y + 25.)], 10);
        }
        // The bell tower. It's got a clock on that you can't see from David's. They checked.
        let t = Vec2::new(-22., 15.);
        s.block(tone(c, 3), [t.x, t.y, 7., 7.], y - 1., y + 33.);
        s.post(c, t, &[(3.3, y + 32.9), (3.3, y + 37.)], 8);
        s.post(
            lead,
            t,
            &[(3.8, y + 36.9), (2.6, y + 40.), (0.2, y + 43.4)],
            8,
        );
        for a in 0..4 {
            s.placed(t, 0.5 * PI * a as f32, |s| {
                for x in [-1.5, 1.5] {
                    s.light(SHADE, Vec3::new(x, y + 26., 3.55), Vec2::Y, [1.3, 4.], true);
                }
                s.light(
                    SHADE,
                    Vec3::new(0., y + 15., 3.55),
                    Vec2::Y,
                    [0.8, 2.4],
                    true,
                );
            });
        }
        // The monks' house.
        for r in [[-27., -8., 12., 34.], [-12., -25., 40., 11.]] {
            s.block(tone(c, -7), r, y - 1., y + 10.);
            s.taper(
                TILE,
                [r[0], r[1], r[2] + 1., r[3] + 1.],
                y + 9.95,
                y + 13.,
                [(r[2] - 9.).max(0.4), (r[3] - 9.).max(0.4)],
            );
        }
        s.block([122, 86, 62], [15.3, 0., 0.5, 3.], y, y + 4.6);
        crowd(s, 12, [26., 4., 14., 20.], y);
    } else {
        for i in 0..14 {
            let p = Vec2::new(-24. + 12. * (i % 5) as f32, -24. + 15. * (i / 5) as f32);
            if i % 4 == 3 {
                continue;
            }
            s.block(
                tone(c, (i as i32 * 5) % 15 - 12),
                [p.x, p.y, 10., 11.],
                y - 1.,
                y + 3.4 + 2. * odd(i),
            );
        }
        crowd(s, 8, [30., 0., 10., 30.], y);
        for i in 0..3 {
            beast(s, DONKEY, Vec2::new(32., -12. + 9. * i as f32), 1.3, y);
        }
        bush(s, Vec2::new(-46., 38.), y, 19., 1);
    }
    // The room upstairs, where everybody had supper, and David's downstairs. He's asleep.
    let d = Vec2::new(36., 30.);
    s.block(tone(c, -14), [d.x, d.y, 24., 15.], y - 1., y + 8.6);
    s.post(
        tone(c, -10),
        d + Vec2::new(-6., 0.),
        &[(2., y + 8.5), (2., y + 10.)],
        8,
    );
    s.dome_on(lead, [d.x - 6., d.y], y + 9.9, 2.2, 2.);
    s.post(
        tone(c, -6),
        d + Vec2::new(9., -5.),
        &[
            (1.3, y + 8.5),
            (1.2, y + 17.),
            (1.6, y + 17.1),
            (1.1, y + 18.),
        ],
        8,
    );
    for i in 0..5 {
        s.light(
            SHADE,
            Vec3::new(d.x - 9. + 4.4 * i as f32, y + 4.8, d.y - 7.54),
            -Vec2::Y,
            [1.4, 2.6],
            true,
        );
    }
    for i in 0..s.steps(16, 12, 4) {
        let a = 1.1 * i as f32;
        let p = Vec2::new(50. * a.cos(), 50. * a.sin());
        if (p - d).length() < 20. || p.x > 20. && p.y.abs() < 16. {
            continue;
        }
        s.post(
            [58, 92, 62],
            p,
            &[
                (0.2, LOW + 2.8),
                (1.3, LOW + 4.6),
                (0., LOW + 12. + 3. * odd(i)),
            ],
            6,
        );
    }
}

/// Belvoir. It's a castle in a castle. If you get in, you have to start again. The ditch is so deep my shadow fell in.
pub(super) fn belvoir(s: &mut Site) {
    let now = s.phase == Some("now");
    let (a, b) = (60., 50.);
    let high = move |p: Vec2| {
        let side = ease(112., 92., p.x.abs()) * ease(104., 84., p.y.abs());
        let out = (p.x.abs() - a).max(p.y.abs() - b);
        let ditch = ease(1., 3.4, out) * ease(23., 19., out) * ease(a + 6., a, p.x);
        let drop = 9. * ease(a + 8., a + 44., p.x);
        LOW + side * (15. - 11. * ditch - drop)
    };
    ground(s, [115., 106.], [150, 140], high, |p, y, steep| {
        let grass = mix([142, 156, 84], [196, 176, 120], 0.5 + 0.9 * slow(p, 0.05));
        let out = (p.x.abs() - a).max(p.y.abs() - b);
        if out < -1. {
            return [206, 190, 158];
        } else if out < 4. {
            return tone(BASALT, 22);
        }
        mix(
            grass,
            tone(BASALT, 22),
            (ease(13., 9., y) * ease(a + 10., a, p.x)).max(ease(0.9, 2., steep)),
        )
    });
    let y = LOW + 15.;
    let dark = tone(BASALT, 14);
    let pale: Colour = [226, 212, 182];
    let h = if now { 2. } else { 10. };
    for k in [-1., 1.] {
        for (r, along) in [
            ([(a - 1.5) * k, 0., 3., 2. * b], 1),
            ([0., (b - 1.5) * k, 2. * a, 3.], 0),
        ] {
            // The bottom half leans, so if you drop something on it, it comes out at the people.
            s.block(tone(dark, 4 * along), r, LOW + 3., y + 0.7);
            if now {
                s.broken(dark, r, y, h);
            } else {
                s.block(tone(dark, 4 * along), r, y, y + h);
            }
        }
        for j in [-1., 0., 1.] {
            let w = [11., 11.];
            for p in [Vec2::new(a * k, b * j), Vec2::new(0., b * k)] {
                s.taper(tone(dark, -5), [p.x, p.y, 15., 15.], LOW + 3., y + 0.7, w);
                if now {
                    s.broken(dark, [p.x, p.y, 10., 10.], y, 0.8 + h);
                } else {
                    s.block(tone(dark, 6), [p.x, p.y, 11., 11.], y, y + h + 3.);
                    s.merlons(
                        dark,
                        [
                            Vec2::new(p.x - 5.2, p.y + 5. * k),
                            Vec2::new(p.x + 5.2, p.y + 5. * k),
                        ],
                        y + h + 3.,
                        2.2,
                        [1.3, 1.2, 0.7],
                    );
                }
            }
        }
        if !now {
            s.merlons(
                dark,
                [Vec2::new(-a, (b - 0.5) * k), Vec2::new(a, (b - 0.5) * k)],
                y + h,
                2.4,
                [1.4, 1.2, 0.7],
            );
        }
    }
    // The one inside.
    let q = 21.;
    for k in [-1., 1.] {
        for r in [
            [(q - 4.) * k, 0., 8., 2. * q],
            [0., (q - 4.) * k, 2. * q - 16., 8.],
        ] {
            if now {
                rooms(s, pale, r, y, 3.);
            } else {
                s.block(tone(pale, -6), r, y - 1., y + 12.);
            }
        }
        for j in [-1., 1.] {
            let r = [q * k, q * j, 9., 9.];
            if now {
                s.broken(tone(pale, -5), r, y - 0.5, 3.4);
            } else {
                s.block(tone(pale, 4), r, y - 1., y + 16.);
                s.merlons(
                    pale,
                    [
                        Vec2::new(r[0] - 4.3, r[1] + 4. * j),
                        Vec2::new(r[0] + 4.3, r[1] + 4. * j),
                    ],
                    y + 16.,
                    2.,
                    [1.2, 1.1, 0.7],
                );
            }
        }
    }
    s.light(
        SHADE,
        Vec3::new(-q - 0.05, y, 0.),
        -Vec2::X,
        [3., if now { 2.2 } else { 4.4 }],
        true,
    );
    // The little bridge over the ditch.
    span(
        s,
        if now { OAK } else { [136, 104, 76] },
        3.6,
        [Vec2::new(-a - 24., 12.), Vec2::new(-a + 1., 12.)],
        [y - 0.3, y + 0.62],
    );
    if now {
        bits(s, dark, 60, [0., 0., 104., 84.], y);
        crowd(s, 8, [-36., 0., 20., 60.], y);
    } else {
        crowd(s, 20, [-38., 0., 18., 70.], y);
        for i in 0..6 {
            beast(
                s,
                DONKEY,
                Vec2::new(36. + 10. * odd(i), -30. + 11. * i as f32),
                1.3,
                y,
            );
        }
    }
    for i in 0..s.steps(16, 12, 4) {
        let p = Vec2::new(
            -100. + 200. * odd(i + 20),
            if i % 2 == 0 { -84. } else { 84. },
        );
        bush(s, p, high(p), 4. + 2. * odd(i), i);
    }
    let p = Vec2::new(-96., -70.);
    bush(s, p, high(p), 21., 1);
}

/// Caesarea. There wasn't a harbour so the king made one. You pour the stones in wet and the sea sets them. Then the
/// bottom went, and by now it's the fish who've got a harbour.
pub(super) fn caesarea(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [340., 360.];
    let shore = |z: f32| 92. + 16. * (0.014 * z).sin() + 7. * (0.041 * z).sin();
    let high = move |p: Vec2| {
        let side = ease(336., 306., p.x) * ease(356., 326., p.y.abs());
        LOW + side * (1.4 * ease(-2., 4., p.x - shore(p.y)) + 3.6 * ease(3., 30., p.x - shore(p.y)))
    };
    ground(s, half, [136, 144], high, |p, y, _| {
        if y < LOW + 0.5 {
            let near = ease(-200., 0., p.x - shore(p.y));
            return mix(
                [36, 98, 142],
                [86, 166, 176],
                near * (0.8 + 0.4 * slow(p, 0.02)),
            );
        }
        let sand = [226, 206, 162];
        let back = mix([136, 152, 88], [196, 180, 128], 0.5 + 0.9 * slow(p, 0.03));
        mix(
            sand,
            back,
            if now {
                ease(16., 60., p.x - shore(p.y))
            } else {
                0.15
            },
        )
    });
    let y = LOW + 5.;
    let c: Colour = [226, 210, 176];
    // The arms. One's long, and it goes round, and the other one's short, and they nearly shake hands.
    let arm = |k: usize| {
        // From the shore in the south, out and round to the north.
        let t = k as f32 / 18.;
        let a = 1.15 + 2.35 * t;
        Vec2::new(-38. + 196. * a.cos(), -12. + 168. * a.sin())
    };
    for k in 0..18 {
        let (p, q) = (arm(k), arm(k + 1));
        if now {
            for j in 0..3 {
                let r = p.lerp(q, (j as f32 + odd(k + j)) / 3.);
                if p.x < 60. && odd(3 * k + j) > 0.3 {
                    s.boulder([92, 142, 146], r, LOW - 1.3, 1.8 + 0.8 * odd(k + 3 * j));
                }
            }
            continue;
        }
        span(s, tone(c, -12), 34., [p, q], [LOW - 2., LOW + 2.2]);
        span(
            s,
            tone(c, -4),
            4.,
            [1.07 * p + Vec2::new(2., 1.), 1.07 * q + Vec2::new(2., 1.)],
            [LOW, LOW + 7.],
        );
        if k > 2 {
            s.placed(p.lerp(q, 0.5), 0., |s| {
                s.block(tone(c, 6), [0., 0., 17., 15.], LOW + 2., LOW + 7.5)
            });
            let r = p.lerp(q, 0.5);
            s.block(TILE, [r.x, r.y, 18., 16.], LOW + 7.4, LOW + 7.9);
        }
    }
    let (n0, n1) = (Vec2::new(98., -176.), Vec2::new(-150., -186.));
    if now {
        // What the knights left: a stubby one made out of other people's columns.
        span(
            s,
            tone(c, -12),
            15.,
            [Vec2::new(104., -60.), Vec2::new(-22., -84.)],
            [LOW - 2., LOW + 2.4],
        );
        s.block(tone(c, -4), [-4., -81., 26., 17.], LOW + 2., LOW + 8.);
        s.block(tone(c, 4), [8., -79., 11., 11.], LOW + 2., LOW + 13.);
        for i in 0..s.steps(30, 20, 8) {
            let p = Vec2::new(
                100. - 118. * odd(i),
                -68. - 24. * (1. - odd(i)) + if i % 2 == 0 { -9. } else { 12. },
            );
            s.boulder([176, 166, 146], p, LOW - 0.5, 1.4 + odd(i + 9));
        }
    } else {
        span(s, tone(c, -12), 26., [n0, n1], [LOW - 2., LOW + 2.2]);
        let tip = arm(18);
        for (p, h) in [(tip, 38.), (n1, 17.)] {
            s.block(tone(c, 7), [p.x, p.y, 15., 15.], LOW, LOW + 0.5 * h);
            s.block(
                tone(c, 10),
                [p.x, p.y, 10., 10.],
                LOW + 0.5 * h,
                LOW + 0.84 * h,
            );
            s.post(tone(c, 12), p, &[(3.4, LOW + 0.84 * h), (3.4, LOW + h)], 10);
            s.post(
                [246, 166, 62],
                p,
                &[(1.6, LOW + h - 0.1), (0., LOW + h + 3.)],
                6,
            );
        }
    }
    // The hill by the harbour. It had a temple on so you'd see it from the boat and stand up straight.
    let t = Vec2::new(176., -40.);
    s.block(
        tone(c, -9),
        [t.x, t.y, 104., 96.],
        y - 3.,
        y + if now { 4. } else { 11. },
    );
    if now {
        for i in 0..5 {
            rooms(
                s,
                c,
                [
                    t.x - 36. + 18. * i as f32,
                    t.y + 20. * (odd(i) - 0.5),
                    16.,
                    20.,
                ],
                y + 4.,
                1.8,
            );
        }
    } else {
        for i in 0..6 {
            s.block(
                c,
                [t.x - 53. - 1.6 * i as f32, t.y, 3.2, 40.],
                y - 3.,
                y + 9.4 - 1.8 * i as f32,
            );
        }
        s.placed(t, 0.5 * PI, |s| temple(s, [236, 226, 206], y + 11.));
    }
    circus(s, now, y);
    if now {
        // The knights' wall, and its ditch with no water in.
        for (p, q) in [
            (Vec2::new(122., -250.), Vec2::new(262., -250.)),
            (Vec2::new(262., -250.), Vec2::new(262., 74.)),
            (Vec2::new(262., 74.), Vec2::new(122., 74.)),
        ] {
            span(s, tone(c, -12), 5., [p, q], [y - 3., y + 6.]);
            for i in 0..5 {
                let r = p.lerp(q, (i as f32 + 0.5) / 5.);
                s.block(tone(c, -6), [r.x, r.y, 13., 13.], y - 3., y + 8.);
            }
        }
        for i in 0..s.steps(40, 26, 9) {
            palm(
                s,
                Vec2::new(140. + 180. * odd(i), -310. + 400. * odd(i + 60)),
                LOW + 4.9,
                6. + 3. * odd(i),
            );
        }
        bits(s, c, 60, [200., -130., 100., 90.], y);
        crowd(s, 26, [126., -64., 20., 100.], y - 1.);
    } else {
        town(s, c, y);
        for i in 0..9 {
            let p = Vec2::new(-100. + 42. * (i % 4) as f32, -110. + 46. * (i / 4) as f32);
            s.placed(p, 2.7 * odd(i), |s| {
                s.taper(
                    [136, 92, 62],
                    [0., 0., 20., 5.4],
                    LOW - 0.3,
                    LOW + 2.8,
                    [25., 7.4],
                );
                s.rod(
                    OAK,
                    Vec3::new(1., LOW + 2.4, 0.),
                    Vec3::new(1., LOW + 19., 0.),
                    0.3,
                );
                s.block([236, 222, 196], [1.5, 0., 0.3, 13.], LOW + 7., LOW + 17.);
            });
        }
        crowd(s, 40, [112., -40., 16., 160.], y - 1.4);
    }
    bush(s, Vec2::new(280., 290.), LOW + 4.8, 18., 1);
}

fn temple(s: &mut Site, c: Colour, y: f32) {
    s.block(tone(c, -5), [0., 0., 30., 48.], y - 0.5, y + 1.6);
    s.block(c, [0., -4., 18., 34.], y + 1.5, y + 13.);
    for k in [-1., 1.] {
        for i in 0..9 {
            columns::column(
                s,
                tone(c, 6),
                Vec2::new(13. * k, -21. + 5.3 * i as f32),
                [y + 1.6, 11.],
                0.9,
            );
        }
        for i in 0..4 {
            columns::column(
                s,
                tone(c, 6),
                Vec2::new(-7.8 + 5.2 * i as f32, 21.4 * k),
                [y + 1.6, 11.],
                0.9,
            );
        }
    }
    s.block(c, [0., 0., 29., 46.], y + 12.5, y + 14.4);
    s.placed(Vec2::ZERO, 0.5 * PI, |s| {
        s.ridged(TILE, [0., 0., 47., 30.], y + 14.35, 5.)
    });
}

/// The racecourse, by the sea. It's long. If your hat blows off at one end it lands at the other.
fn circus(s: &mut Site, now: bool, y: f32) {
    let c: Colour = [222, 204, 168];
    let x = 128.;
    s.block([226, 206, 166], [x, 205., 42., 210.], y - 3., y - 0.4);
    let n = if now { 6 } else { 10 };
    for i in 0..n {
        let f = i as f32;
        let w = if now { 150. } else { 210. };
        s.block(
            tone(c, 4 * (i % 2)),
            [x + 23. + 1.4 * f, 205., 1.42, w],
            y - 3.,
            y + 0.3 + 0.7 * f,
        );
        if !now {
            s.block(
                tone(c, 4 * (i % 2)),
                [x - 23. - 1.2 * f, 205., 1.22, 210.],
                y - 6.,
                y + 0.3 + 0.5 * f,
            );
        }
    }
    if now {
        return;
    }
    s.block(tone(c, 9), [x, 210., 3., 150.], y - 1., y + 1.);
    for k in [-1., 0., 1.] {
        s.taper(
            [196, 122, 106],
            [x, 210. + 66. * k, 1.7, 1.7],
            y,
            y + 11.,
            [0.9, 0.9],
        );
    }
    for i in 0..3 {
        let p = Vec2::new(x - 11. + 5. * odd(i), 160. + 32. * i as f32);
        for k in [-0.9, 0.9] {
            beast(
                s,
                Beast {
                    coat: [156 - 30 * i as u8, 106, 76],
                    size: [1.9, 1.3, 0.6],
                    horns: 0.,
                },
                p + Vec2::new(k, 0.),
                0.5 * PI,
                y - 0.4,
            );
        }
        s.block([206, 82, 62], [p.x, p.y - 3., 1.4, 1.2], y + 0.1, y + 1.3);
    }
    crowd(s, 40, [x + 30., 210., 6., 200.], y + 4.6);
}

fn town(s: &mut Site, c: Colour, y: f32) {
    for i in 0..56 {
        let p = Vec2::new(184. + 27. * (i % 5) as f32, -300. + 50. * (i / 5) as f32);
        if (p.y + 40.).abs() < 66. && p.x < 240. || p.x > 306. {
            continue;
        }
        let h = 5. + 3. * odd(i);
        s.block(
            tone(c, (i as i32 * 7) % 19 - 9),
            [p.x, p.y, 21., 38.],
            y - 3.,
            y + h,
        );
        s.block(
            tone(TILE, (i as i32 * 5) % 15 - 7),
            [p.x, p.y, 22., 39.],
            y + h - 0.1,
            y + h + 0.5,
        );
    }
}

/// Bet She'an. There's a theatre at this end and an old hill at that end, and a street with columns all the way between.
/// The ground shook once, and all the columns lay down the same way, like a comb.
pub(super) fn bet_shean(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 240.];
    let high = move |p: Vec2| {
        let side = ease(126., 104., p.x.abs()) * ease(236., 214., p.y.abs());
        let tell = (p - Vec2::new(10., -226.)).length();
        LOW + side * (3. + 42. * ease(118., 50., tell + 8. * slow(p, 0.04)))
    };
    ground(s, half, [90, 150], high, |p, y, _| {
        let grass = mix([152, 152, 90], [206, 176, 126], 0.5 + 0.9 * slow(p, 0.05));
        if y > LOW + 4. {
            return grass;
        }
        mix([216, 204, 178], grass, ease(56., 96., p.x.abs()))
    });
    let y = LOW + 3.;
    let c: Colour = [226, 216, 194];
    let dark = tone(BASALT, 16);
    columns::seats(s, c, Vec2::new(0., 168.), PI, [13., 34.], [y, 10.], !now);
    s.placed(Vec2::new(0., 168.), PI, |s| {
        let (n, top) = (s.steps(22, 16, 8), if now { 4. } else { 17. });
        for i in 0..n {
            let (a, b) = (
                PI + PI * i as f32 / n as f32,
                PI + PI * (i + 1) as f32 / n as f32,
            );
            if now && odd(i) > 0.7 {
                continue;
            }
            span(
                s,
                dark,
                5.,
                [40. * Vec2::from_angle(a), 40. * Vec2::from_angle(b)],
                [y - 1., y + top + 3. * odd(i)],
            );
        }
        let h = if now { 6. } else { 16. };
        s.block(tone(c, -6), [0., 15., 74., 4.], y - 1., y + h);
        for f in 0..if now { 1 } else { 2 } {
            columns::row(
                s,
                [196, 142, 122],
                [Vec2::new(-32., 10.), Vec2::new(32., 10.)],
                14,
                [y + 7.4 * f as f32, 6.4],
                0.45,
                true,
            );
            if !now {
                s.block(
                    c,
                    [0., 10., 66., 1.6],
                    y + 6.9 + 7.4 * f as f32,
                    y + 7.4 + 7.4 * f as f32,
                );
            }
        }
    });
    // The street.
    s.block([196, 188, 176], [0., 20., 9., 220.], y - 1., y + 0.58);
    for k in [-1., 1.] {
        for i in 0..34 {
            let p = Vec2::new(6.6 * k, 128. - 6.5 * i as f32);
            let bit = odd(i + if k > 0. { 60 } else { 0 });
            if now && bit > 0.56 {
                s.rod(
                    tone(c, 6),
                    point(p + Vec2::new(0.6 * k, 0.), y + 0.5),
                    point(p + Vec2::new(6.6 * k, 1.), y + 0.5),
                    0.45,
                );
            } else {
                columns::column(s, tone(c, 5), p, [y, 6.6], 0.45);
            }
        }
        if now {
            for (i, z) in [(0, 96.), (1, 40.), (2, -24.), (3, -66.)] {
                rooms(
                    s,
                    if (i + usize::from(k > 0.)) % 2 == 0 {
                        c
                    } else {
                        dark
                    },
                    [34. * k, z, 38., 36.],
                    y,
                    1.8,
                );
            }
        } else {
            s.block(c, [6.6 * k, 20., 1.3, 216.], y + 7., y + 8.);
            s.block(TILE, [11. * k, 20., 10.4, 216.], y + 7.9, y + 8.5);
            for (i, z) in [(0, 96.), (1, 40.), (2, -16.), (3, -62.)] {
                let c = if (i + usize::from(k > 0.)) % 2 == 0 {
                    c
                } else {
                    dark
                };
                s.block(
                    tone(c, 4),
                    [36. * k, z, 38., 44.],
                    y - 1.,
                    y + 9. + i as f32,
                );
                s.ridged(TILE, [36. * k, z, 39., 45.], y + 8.95 + i as f32, 4.);
            }
        }
    }
    if now {
        bits(s, c, 90, [0., 0., 150., 250.], y);
        crowd(s, 14, [0., 40., 8., 160.], y + 0.6);
        // One dead tree on the hill. They put it there for a film, and it liked it.
        let p = Vec2::new(0., -190.);
        s.rod([92, 78, 66], point(p, high(p)), point(p, high(p) + 4.), 0.3);
    } else {
        crowd(s, 60, [0., 20., 8., 210.], y + 0.6);
    }
    for i in 0..s.steps(16, 12, 4) {
        palm(
            s,
            Vec2::new(if i % 2 == 0 { -76. } else { 76. }, -60. + 15. * i as f32),
            y,
            6. + 2. * odd(i),
        );
    }
    let p = Vec2::new(40., -204.);
    bush(s, p, high(p), 14., 1);
}
