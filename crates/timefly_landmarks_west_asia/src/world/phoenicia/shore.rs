//! The edge. There's the land, and then there's a wall, and then there's all that water wanting to come in.
use super::*;

/// Batroun. There's a wall in the sea, and it's still keeping the sea out, and nobody's told it the sea's both sides.
pub(super) fn batroun(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [90., 140.];
    let edge = |y: f32| 6. * (0.03 * y).sin() + 2. * (0.11 * y).sin();
    let high = move |p: Vec2| {
        let d = p.x - edge(p.y);
        let end = ease(136., 112., p.y.abs()) * ease(88., 70., p.x);
        let shelf = 1.5 * ease(-22., -17., d) + 1.4 * ease(3., 9., d) + 1.8 * ease(16., 40., d);
        let pool =
            1.3 * ease(-1., -3., d) * ease(-11., -8., d) * ease(0.1, 0.5, (0.19 * p.y).sin());
        LOW + end * (shelf + 0.25 * slow(p, 0.2) * ease(-16., -12., d) - pool).max(0.)
    };
    ground(s, half, [90, 120], high, |p, y, _| {
        let d = p.x - edge(p.y);
        if y < LOW + 0.5 {
            return if d > -12. {
                [104, 176, 178]
            } else {
                sea(-16. - d)
            };
        }
        let rock = mix([206, 182, 138], [172, 148, 112], 0.5 + 0.8 * slow(p, 0.13));
        mix(rock, [176, 170, 112], ease(14., 26., d))
    });
    // The wall. They didn't build it. They took away everything that wasn't it.
    let c: Colour = [196, 170, 124];
    let n = s.steps(56, 44, 20);
    for i in 0..n {
        let z = |i: usize| -110. + 220. * i as f32 / n as f32;
        let (a, b) = (z(i), z(i + 1));
        let bit = odd(i);
        let gone = now && (bit < 0.1 || (0.44..0.5).contains(&bit));
        let h = if gone {
            1.
        } else if now {
            2.6 + 2.2 * bit
        } else {
            4.4 + 0.5 * bit
        };
        let (p, q) = (Vec2::new(edge(a) - 15., a), Vec2::new(edge(b) - 15., b));
        span(
            s,
            tone(c, (16. * odd(i + 7)) as i32 - 9),
            1.3 + 0.7 * odd(i + 3),
            [p, q],
            [LOW - 1., LOW + 1. + h],
        );
    }
    // The houses, as far as they'll go without getting wet.
    for i in 0..14 {
        let z = -98. + 15. * i as f32;
        let p = Vec2::new(40. + 9. * odd(i) + edge(z), z);
        let y = high(p);
        let h = if now {
            6. + 3. * odd(i + 5)
        } else {
            3.6 + odd(i)
        };
        s.block(
            tone([216, 190, 146], (i as i32 * 5) % 15 - 7),
            [p.x, p.y, 12., 13.],
            y - 2.,
            y + h,
        );
        for k in 0..if now { 2 } else { 1 } {
            let y = y + 3.2 * k as f32;
            let at = |u: f32| Vec3::new(p.x - 6.04, y + 0.1, p.y + u);
            s.light(SHADE, at(-3.2), -Vec2::X, [1.5, 2.5], true);
            s.light(SHADE, at(0.), -Vec2::X, [1.5, 2.5], true);
            s.light(SHADE, at(3.2), -Vec2::X, [1.5, 2.5], true);
        }
        if now {
            s.taper(
                [196, 102, 72],
                [p.x, p.y, 13., 14.],
                y + h - 0.05,
                y + h + 3.,
                [0.4, 3.],
            );
        }
    }
    if now {
        // The church of Our Lady of the Sea. She's got a chair on the terrace.
        let p = Vec2::new(24. + edge(18.), 18.);
        let y = high(p);
        s.placed(p, 0.5 * PI, |s| {
            columns::hall(
                s,
                [226, 204, 162],
                [9., 15.],
                [y - 0.4, 6.4],
                [196, 102, 72],
            )
        });
        s.block(
            [226, 204, 162],
            [p.x - 8., p.y - 5.4, 2.6, 2.6],
            y - 1.,
            y + 10.,
        );
        folk(
            s,
            &[
                (-9., -40.),
                (-8., -38.),
                (-7., 30.),
                (-9., 33.),
                (10., 2.),
                (12., 50.),
            ],
            LOW + 1.5,
        );
        for (i, c) in [[226, 88, 72], [72, 132, 186], [236, 196, 82]]
            .into_iter()
            .enumerate()
        {
            boat(
                s,
                c,
                Vec2::new(-46. - 8. * i as f32, -50. + 46. * i as f32),
                0.7 * i as f32,
                LOW,
            );
        }
    } else {
        folk(
            s,
            &[
                (-10., -60.),
                (-8., -58.),
                (-9., 10.),
                (-7., 12.),
                (12., 40.),
                (14., 42.),
            ],
            LOW + 1.5,
        );
        for z in [-60., 24.] {
            ship(s, Vec2::new(-52., z), 0.5 * PI + 0.2);
        }
    }
    bush(s, Vec2::new(68., -70.), high(Vec2::new(68., -70.)), 15., 1);
}

/// A ship with a horse's head on the front. It's so it knows which way is giddy up.
fn ship(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let y = LOW;
        s.taper(
            [132, 86, 58],
            [0., 0., 12., 3.4],
            y - 0.2,
            y + 1.9,
            [15., 4.8],
        );
        s.block([186, 142, 96], [0., 0., 12.8, 3.6], y + 1.88, y + 2.);
        for k in [-1., 1.] {
            s.beam(
                [132, 86, 58],
                Vec3::new(7. * k, y + 1.6, 0.),
                Vec3::new(8.6 * k, y + 5., 0.),
                0.6,
            );
        }
        s.block([132, 86, 58], [9.1, 0., 1.5, 0.5], y + 4.6, y + 5.4);
        s.rod(
            OAK,
            Vec3::new(0., y + 1.8, 0.),
            Vec3::new(0., y + 11., 0.),
            0.18,
        );
        s.rod(
            OAK,
            Vec3::new(0., y + 10., -4.4),
            Vec3::new(0., y + 10., 4.4),
            0.12,
        );
        for i in 0..5 {
            let z = -3.4 + 1.7 * i as f32;
            let c = if i % 2 == 0 {
                [142, 52, 92]
            } else {
                [232, 222, 202]
            };
            s.block(c, [0.3, z, 0.14, 1.7], y + 3.6, y + 9.9);
        }
    });
}

/// Sidon's castle. It's got its feet in the sea, and it's got columns stuck through the walls sideways, like cocktail
/// sticks.
pub(super) fn sidon(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 120.];
    let islet =
        |p: Vec2| ((p - Vec2::new(0., -28.)) / Vec2::new(48., 27.)).length() + 0.1 * slow(p, 0.09);
    let high = move |p: Vec2| {
        let rock = 1.8 * ease(1.06, 0.92, islet(p));
        let land = 2.2
            * ease(84., 92., p.y + 3. * slow(p, 0.1))
            * ease(118., 112., p.y)
            * ease(97., 90., p.x.abs());
        LOW + rock.max(land)
    };
    ground(s, half, [80, 90], high, |p, y, _| {
        if y < LOW + 0.3 {
            return sea(70. * (islet(p) - 1.).min((84. - p.y) / 60.).max(0.));
        }
        mix([196, 170, 128], [166, 144, 110], 0.5 + 0.8 * slow(p, 0.12))
    });
    let y = LOW + 1.8;
    let c: Colour = [206, 176, 128];
    let studs = |s: &mut Site, [x, z, w]: [f32; 3], rows: usize| {
        for k in 0..rows {
            for i in 0..(w / 2.6) as usize {
                let u = x - 0.5 * w + 1.6 + 2.6 * i as f32 + 0.7 * (k % 2) as f32;
                let round: Vec<_> = (0..7)
                    .map(|i| 0.42 * Vec2::from_angle(TAU * i as f32 / 7.))
                    .collect();
                if s.near() && u < x + 0.5 * w - 0.6 {
                    s.relief(
                        [172, 162, 152],
                        Vec3::new(u, y + 1.6 + 2.2 * k as f32, z + 0.02),
                        Vec2::Y,
                        &round,
                        0.16,
                    );
                }
            }
        }
    };
    // The square tower, the long wall, and the other tower that's had a worse time.
    s.block(c, [-27., -28., 21., 27.], y - 2.5, y + 15.);
    studs(s, [-27., -14.5, 21.], 3);
    s.merlons(
        tone(c, 7),
        [Vec2::new(-37., -14.9), Vec2::new(-17., -14.9)],
        y + 15.,
        2.6,
        [1.5, 1.3, 0.8],
    );
    for x in [-32., -22.] {
        s.light(
            SHADE,
            Vec3::new(x, y + 9.4, -14.44),
            Vec2::Y,
            [1.2, 2.4],
            true,
        );
    }
    if now {
        // A tiny mosque on the roof. It's the best seat.
        s.block([222, 204, 166], [-29., -32., 7., 7.], y + 14.9, y + 18.);
        s.dome_on([222, 204, 166], [-29., -32.], y + 17.9, 3., 2.7);
    }
    let wall = if now { 7. } else { 10. };
    for (x, z, l, w) in [(-1., -16., 32., 2.4), (-1., -42., 32., 2.4)] {
        if now {
            s.broken(tone(c, -6), [x, z, l, w], y - 2., wall);
        } else {
            s.block(tone(c, -6), [x, z, l, w], y - 2., y + wall);
        }
    }
    s.block(tone(c, 5), [11., -14.6, 9., 4.6], y - 2., y + 10.);
    s.light(
        SHADE,
        Vec3::new(11., y + 0.3, -12.26),
        Vec2::Y,
        [3.2, 4.8],
        true,
    );
    studs(s, [3., -14.78, 7.], 2);
    if now {
        s.broken(c, [27., -20., 19., 3.], y - 2., 9.);
        s.broken(c, [35., -30., 3., 18.], y - 2., 7.);
        s.broken(c, [19., -32., 3., 20.], y - 2., 5.);
    } else {
        s.block(c, [27., -29., 20., 25.], y - 2.5, y + 15.);
        studs(s, [27., -16.5, 20.], 3);
        s.merlons(
            tone(c, 7),
            [Vec2::new(17.6, -16.9), Vec2::new(36.4, -16.9)],
            y + 15.,
            2.6,
            [1.5, 1.3, 0.8],
        );
        s.rod(
            OAK,
            Vec3::new(27., y + 15., -28.),
            Vec3::new(27., y + 23., -28.),
            0.16,
        );
        s.block([232, 228, 216], [28.6, -28., 3., 0.12], y + 20.6, y + 22.6);
        s.block([196, 52, 52], [28.6, -28., 0.5, 0.2], y + 20.6, y + 22.6);
    }
    // The way in. It's eighty metres, and it's got a hole in it for the fish to go through.
    for i in 0..9 {
        let z = -8. + 11. * i as f32;
        if !now && i == 2 {
            s.block(OAK, [11., z, 3.6, 11.], y + 0.3, y + 0.62);
            continue;
        }
        for k in [-1., 1.] {
            s.block(tone(c, -9), [11., z + 4. * k, 5., 3.2], LOW - 1.5, y + 0.1);
        }
        s.block(tone(c, (i % 2) * 6), [11., z, 5., 11.02], y - 0.1, y + 0.8);
        for k in [-1., 1.] {
            s.block(tone(c, 9), [11. + 2.3 * k, z, 0.4, 11.02], y + 0.7, y + 1.6);
        }
    }
    bits(s, c, if now { 30 } else { 0 }, [0., -29., 30., 20.], y);
    crowd(s, if now { 9 } else { 14 }, [11., 40., 3., 70.], y + 0.8);
    crowd(s, 6, [0., -28., 20., 16.], y);
    for i in 0..5 {
        let p = Vec2::new(-70. + 12. * i as f32, 46. + 22. * odd(i));
        let c = [[72, 132, 186], [226, 88, 72], [236, 226, 206]][i % 3];
        boat(s, c, p, 2. * odd(i + 4), LOW);
    }
    let p = Vec2::new(70., 102.);
    bush(s, p, high(p), 22.6, 1);
}

/// Anfeh. It's called Nose, because it's a nose. They cut the nose off the face, twice, so nobody could walk up it.
pub(super) fn anfeh(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 110.];
    let nose = |p: Vec2| {
        let w = 20. + 34. * ease(-215., -20., p.x) + 46. * ease(110., 190., p.x);
        let tip = 60. * ease(-195., -222., p.x);
        p.y.abs() + 6. * slow(p, 0.05) + tip - w
    };
    let moat = |x: f32| ease(4.6, 3.6, (x - 92.).abs()).max(ease(4.6, 3.6, (x - 124.).abs()));
    let high = move |p: Vec2| {
        let end = ease(246., 226., p.x) * ease(106., 92., p.y.abs());
        let top = 6. + 5. * ease(-180., 60., p.x) + 0.5 * slow(p, 0.06);
        let up = top * (0.24 * ease(4., -2., nose(p)) + 0.76 * ease(-7., -13., nose(p)));
        LOW + end * up * (1. - moat(p.x))
    };
    ground(s, half, [166, 74], high, |p, y, steep| {
        if y < LOW + 0.3 {
            return if moat(p.x) > 0.5 && nose(p) < 0. {
                [96, 160, 166]
            } else {
                sea(nose(p))
            };
        }
        let rock = mix([214, 192, 148], [176, 154, 118], 0.5 + 0.8 * slow(p, 0.1));
        let grass = mix(
            rock,
            [150, 156, 92],
            ease(-16., -22., nose(p)) * (0.5 + slow(p, 0.06)).clamp(0., 1.),
        );
        mix(grass, rock, ease(0.3, 0.7, steep))
    });
    let c: Colour = [214, 190, 144];
    if now {
        // The salt. You put the sea in a box and go away, and when you come back it's only the sea's gone.
        for i in 0..26 {
            let col = (i % 13) as f32;
            let p = Vec2::new(-176. + 13. * col, if i < 13 { -7. } else { 7. });
            let y = high(p);
            s.block(tone(c, -7), [p.x, p.y, 12., 11.], y - 2., y + 0.7);
            let tint = [[232, 234, 232], [142, 186, 192], [196, 210, 210]][i % 3];
            s.block(tint, [p.x, p.y, 10.6, 9.6], y + 0.5, y + 0.78);
            if i % 3 == 0 {
                s.post(
                    [244, 244, 240],
                    p + Vec2::new(2., 1.),
                    &[(1.4, y + 0.7), (0., y + 1.9)],
                    8,
                );
            }
        }
        for (i, x) in [-150., -98., -46.].into_iter().enumerate() {
            // A windmill made out of bits of tin. It pumps the sea up. It squeaks, and the salt doesn't mind.
            let p = Vec2::new(x, 17.);
            let y = high(p);
            for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let foot = Vec3::new(p.x + u, y - 1., p.y + v);
                s.beam([122, 126, 130], foot, Vec3::new(p.x, y + 7., p.y), 0.16);
            }
            for k in 0..8 {
                let a = TAU * k as f32 / 8. + i as f32;
                let (u, v) = (a.cos(), a.sin());
                let out = Vec3::new(p.x + 2.6 * u, y + 7. + 2.6 * v, p.y + 0.5);
                s.beam(
                    [206, 208, 206],
                    Vec3::new(p.x + 0.5 * u, y + 7. + 0.5 * v, p.y + 0.5),
                    out,
                    0.7,
                );
            }
        }
        for (x, z) in [(20., -9.), (26., 3.), (30., -2.), (40., 8.)] {
            let p = Vec2::new(x, z);
            s.broken(tone(c, 5), [p.x, p.y, 12., 1.4], high(p) - 1., 2.4);
        }
        for i in 0..18 {
            let p = Vec2::new(146. + 15. * (i % 5) as f32, -48. + 24. * (i / 5) as f32);
            let y = high(p);
            let h = 4. + 4. * odd(i);
            s.block(
                tone([232, 226, 210], (i as i32 * 5) % 13 - 6),
                [p.x, p.y, 11., 12.],
                y - 3.,
                y + h,
            );
            s.block(
                [72, 126, 182],
                [p.x - 5.52, p.y - 2., 0.16, 1.5],
                y + 0.2,
                y + 2.4,
            );
            s.block(
                [72, 126, 182],
                [p.x - 5.52, p.y + 2., 0.16, 1.2],
                y + 1.,
                y + 2.2,
            );
        }
        let p = Vec2::new(-20., 12.);
        folk(
            s,
            &[(-120., 0.), (-60., 0.), (-20., 12.), (60., 0.)],
            high(p),
        );
    } else {
        // Twelve towers. A man came by with a notebook and counted them. He was German, so it was twelve.
        for i in 0..12 {
            let a = TAU * (i as f32 + 0.5) / 12.;
            let p = Vec2::new(24. + 58. * a.cos(), 25. * a.sin());
            let b = a + TAU / 12.;
            let q = Vec2::new(24. + 58. * b.cos(), 25. * b.sin());
            let y = high(p).min(high(q));
            span(
                s,
                tone(c, (i * 5) % 11 - 5),
                2.2,
                [p, q],
                [y - 3., LOW + 19.],
            );
            s.merlons(c, [p, q], LOW + 19., 2.6, [1.4, 1.2, 0.7]);
            s.placed(p, a, |s| {
                s.block(tone(c, 7), [0., 0., 7., 7.], y - 4., LOW + 24.);
                s.light(
                    SHADE,
                    Vec3::new(3.54, LOW + 17., 0.),
                    Vec2::X,
                    [0.7, 2.2],
                    true,
                );
            });
        }
        s.block(tone(c, 5), [20., 0., 30., 20.], LOW + 8., LOW + 22.);
        for x in [92., 124.] {
            s.block(OAK, [x, 0., 11., 4.], LOW + 10.3, LOW + 10.9);
        }
        for i in 0..8 {
            // Places for jumping on grapes.
            let p = Vec2::new(-170. + 15. * i as f32, if i % 2 == 0 { -5. } else { 6. });
            let y = high(p);
            s.block(tone(c, -7), [p.x, p.y, 6., 5.], y - 1., y + 0.7);
            s.block([122, 52, 82], [p.x, p.y, 5., 4.], y + 0.5, y + 0.78);
            if i % 2 == 0 {
                folk(s, &[(p.x, p.y), (p.x + 1.2, p.y + 0.6)], y + 0.7);
            }
        }
        for i in 0..8 {
            let p = Vec2::new(150. + 16. * (i % 4) as f32, -24. + 40. * (i / 4) as f32);
            let y = high(p);
            s.block(
                tone(c, (i * 5) % 13 - 6),
                [p.x, p.y, 10., 11.],
                y - 3.,
                y + 4.,
            );
        }
    }
    let p = Vec2::new(70., 0.);
    bush(s, p, high(p), 16., 1);
}
