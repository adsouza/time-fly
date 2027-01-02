//! Three very old ones.
use super::*;

/// Kangavar. Some people say it's a temple for Anahita, who did the rivers, and some people say it's a palace, and they've been
/// arguing the whole time. It's got the best wall for having an argument on.
pub(super) fn kangavar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [205., 200.];
    let c: Colour = [214, 196, 168];
    let (a, b) = (92., 88.);
    let high = |p: Vec2| {
        let d = (p.x.abs() - a + 4.).max(p.y.abs() - b + 4.);
        let lump = 6. * slow(p, 0.05) + 3. * slow(p, 0.11);
        let inner = if now { 7. + lump } else { 15. } * ease(4., if now { -26. } else { -1. }, d);
        LOW + 3. + inner
    };
    ground(s, half, [110, 106], high, |p, _, steep| {
        let grass = mix([146, 152, 92], dust(p), ease(-0.1, 0.4, slow(p, 0.04)));
        let d = (p.x.abs() - a).max(p.y.abs() - b);
        let c = mix(mix(dust(p), [176, 142, 108], 0.5), grass, ease(0., 20., d));
        mix(c, [162, 134, 108], ease(0.3, 0.9, steep))
    });
    let y = LOW + 3.;
    let q = [
        Vec2::new(-a, b),
        Vec2::new(a, b),
        Vec2::new(a, -b),
        Vec2::new(-a, -b),
    ];
    let column = |s: &mut Site, p: Vec2, lo: f32, whole: bool| {
        // Short fat ones. They're nearly all tummy.
        let n = s.steps(14, 9, 6);
        s.block(tone(c, -8), [p.x, p.y, 3., 3.], lo - 0.2, lo + 0.6);
        s.post(
            tone(c, 6),
            p,
            &[(1.1, lo + 0.5), (1., lo + if whole { 4. } else { 2.1 })],
            n,
        );
        if whole {
            s.post(tone(c, 10), p, &[(1., lo + 4.), (1.6, lo + 4.6)], n);
            s.block(tone(c, 4), [p.x, p.y, 3.3, 3.3], lo + 4.6, lo + 5.3);
        }
    };
    for side in 0..4 {
        let (p, r) = (q[side], q[(side + 1) % 4]);
        let d = (r - p).normalize();
        let n = 24;
        for i in 0..n {
            let (f, g) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (u, v) = (p.lerp(r, f), p.lerp(r, g));
            // It's all still there at one corner, and then it gives up by degrees.
            let keep = !now || (side == 0 && i < 9) || (side == 3 && i > 15);
            let h = if keep {
                15.6
            } else {
                2.5 + 5. * odd(i + 30 * side)
            };
            s.placed(0.5 * (u + v), d.y.atan2(d.x), |s| {
                s.block(
                    tone(c, (i as i32 * 5) % 13 - 6),
                    [0., 0., (v - u).length(), 4.],
                    y - 1.,
                    y + h,
                );
            });
            if keep {
                column(
                    s,
                    u + 0.5 * (v - u) - 0.4 * Vec2::new(-d.y, d.x),
                    y + 15.6,
                    !now || i % 3 > 0,
                );
            }
        }
    }
    if !now {
        for side in 0..4 {
            let (p, r) = (0.965 * q[side], 0.965 * q[(side + 1) % 4]);
            for i in 0..24 {
                let u = p.lerp(r, (i as f32 + 0.5) / 24.);
                column(s, u, y + 15.2, true);
            }
        }
        // The roof over the walk, so you don't get a burnt neck while you think about rivers.
        for side in 0..4 {
            let (p, r) = (0.985 * q[side], 0.985 * q[(side + 1) % 4]);
            let d = r - p;
            s.placed(0.5 * (p + r), d.y.atan2(d.x), |s| {
                s.block([156, 112, 82], [0., 0., d.length(), 9.], y + 20.9, y + 22.)
            });
        }
        let t = y + 15.;
        s.block(tone(c, 7), [0., -14., 46., 34.], t - 1., t + 3.);
        s.block(tone(c, 12), [0., -16., 26., 20.], t + 2.9, t + 15.);
        s.ridged([156, 112, 82], [0., -16., 28., 22.], t + 14.9, 5.);
        for i in 0..8 {
            column(s, Vec2::new(-17.5 + 5. * i as f32, 0.), t + 3., true);
        }
        s.light(SHADE, Vec3::new(0., t + 3., -5.95), Vec2::Y, [5., 8.], true);
    }
    // Two stairs that start miles apart and meet at the top. It's so you've both had time to think what to say.
    for k in [-1., 1.] {
        let n = s.steps(30, 20, 8);
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32;
            let h = if now { 11. * f.powf(1.2) } else { 15.5 * f };
            s.block(
                tone(c, 9),
                [k * (62. - 54. * f), b + 5.4, 54. / n as f32 + 0.05, 7.],
                y - 1.,
                y + h + 0.6,
            );
        }
    }
    s.block(
        tone(c, 9),
        [0., b + 5.4, 17., 7.],
        y - 1.,
        y + if now { 11.4 } else { 15.6 },
    );
    if now {
        for i in 0..70 {
            let p = Vec2::new(
                -78. + 156. * (0.618 * i as f32).fract(),
                -74. + 140. * odd(i),
            );
            let g = high(p);
            if i % 4 == 0 {
                s.post(
                    tone(c, 4),
                    p,
                    &[(1., g - 0.4), (1., g + 1.3)],
                    s.steps(12, 9, 6),
                );
            } else {
                s.block(
                    tone(c, (i as i32 * 7) % 17 - 10),
                    [p.x, p.y, 2.4, 1.6],
                    g - 0.5,
                    g + 1.,
                );
            }
        }
    }
    crowd(s, if now { 8 } else { 40 }, [0., b + 24., 90., 18.], y);
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * (138. + 18. * odd(i));
        if on(p, half) && p.y < 96. {
            bush(s, p, y, 4. + 3. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-118., 60.), y, 36., 1);
}

/// Chahar Qapi. It means four doors. There was a fire in the middle that wasn't ever allowed to go out, and now it's the roof
/// that's gone out.
pub(super) fn qapi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., |p| {
        mix([172, 158, 104], dust(p), ease(62., 44., p.length()))
    });
    let y = LOW + 3.;
    let c: Colour = [186, 158, 126];
    let r = 12.5;
    for side in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            let h = if now { [12., 9.5, 11., 7.][side] } else { 14. };
            for k in [-1., 1.] {
                s.block(
                    tone(c, 3 * side as i32 - 4),
                    [8.4 * k, r - 2., 8.2, 4.2],
                    y - 1.,
                    y + h,
                );
            }
            // An arch you could ride an elephant through. Somebody did, I expect.
            let n = s.steps(12, 8, 5);
            for i in 0..if now && side == 3 { 0 } else { n } {
                let at = |i: usize| {
                    let t = 2. * i as f32 / n as f32 - 1.;
                    (4.4 * t, y + 5.2 + 4.4 * (1. - t * t).max(0.).sqrt())
                };
                let ((a, u), (b, v)) = (at(i), at(i + 1));
                let t = y + h.max(10.6);
                s.girder(
                    tone(c, 5),
                    4.2,
                    Vec3::new(a, t, r - 2.),
                    Vec3::new(b, t, r - 2.),
                    [u, v],
                );
            }
            if now {
                s.broken(tone(c, -5), [0., r - 2., 22., 3.6], y + h - 0.5, 1.2);
            }
        });
    }
    if now {
        for k in 0..30 {
            let p = Vec2::from_angle(2.4 * k as f32) * 15. * odd(k).sqrt();
            s.boulder(
                tone(c, (k as i32 * 7) % 21 - 14),
                p,
                y,
                0.5 + 0.7 * odd(k + 9),
            );
        }
        // The corners still remember how to hold a dome up.
        for i in 0..2 {
            let a = PI * (0.25 + i as f32);
            let p = 9.4 * Vec2::from_angle(a);
            s.block(tone(c, 4), [p.x, p.y, 5., 5.], y + 6., y + 14.6);
        }
    } else {
        let oct: Vec<Vec2> = (0..8)
            .map(|i| 12.4 * Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.))
            .collect();
        s.block(
            tone(c, 4),
            [0., 0., 2. * r + 0.6, 2. * r + 0.6],
            y + 13.9,
            y + 15.,
        );
        s.polygon(tone(c, 7), &oct, y + 14.9, y + 17.);
        s.dome_on(tone(c, 14), [0., 0.], y + 16.8, 11.4, 10.6);
        for k in 0..3 {
            s.boulder(
                [206, 202, 198],
                Vec2::new(1.5 * k as f32, 0.),
                y + 17. - k as f32,
                1.,
            );
        }
        for side in 0..4 {
            s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
                s.light(
                    [246, 166, 72],
                    Vec3::new(0., y, 2.),
                    Vec2::Y,
                    [1.2, 2.4],
                    true,
                );
            });
        }
        s.block(tone(c, 16), [0., 0., 3.8, 3.8], y - 1., y + 1.2);
    }
    // All the little rooms round it, for the people whose job was the firewood.
    for (x, z, l, w) in [
        (-32., 0., 22., 60.),
        (32., -4., 20., 52.),
        (0., -32., 38., 18.),
    ] {
        rooms(s, tone(c, -4), [x, z, l, w], y, if now { 1.5 } else { 5. });
        if !now {
            s.block(tone(c, 6), [x, z, l + 0.4, w + 0.4], y + 5., y + 6.4);
        }
    }
    for i in 0..s.steps(34, 22, 7) {
        let p = Vec2::from_angle(2.4 * i as f32) * (58. + 22. * odd(i));
        if on(p, half) {
            palm(s, p, y, 7. + 4. * odd(i));
        }
    }
    crowd(s, if now { 5 } else { 26 }, [0., 32., 26., 20.], y);
    bush(s, Vec2::new(-56., 36.), y, 29., 1);
}

/// Konar Sandal. Nobody knew it was here, and then there was a flood, and the river started handing people pots. Four thousand
/// years of saying nothing and then all that.
pub(super) fn sandal(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 190.];
    let t = Vec2::new(0., -22.);
    let high = |p: Vec2| {
        let d = (p - t) / Vec2::new(1.15, 1.);
        let a = d.y.atan2(d.x);
        let r = d.length()
            / (1. + 0.06 * (3. * a).sin() + 0.04 * (7. * a + 1.).sin() + 0.025 * (17. * a).sin());
        let side = LOW + 3.;
        if now {
            side + 7. * ease(86., 60., r)
                + 12. * ease(52., 24., r)
                + 1.5 * slow(p, 0.12) * ease(80., 50., r)
        } else {
            side + 5. * ease(84., 74., r)
        }
    };
    ground(s, half, [126, 120], high, |p, _, steep| {
        let field = mix([136, 156, 84], dust(p), ease(-0.1, 0.3, slow(p, 0.035)));
        let c = mix(
            mix([212, 186, 150], [190, 160, 124], 0.5 + 0.9 * slow(p, 0.09)),
            field,
            ease(92., 116., (p - t).length()),
        );
        mix(c, [162, 128, 98], ease(0.35, 1., steep))
    });
    let c: Colour = [196, 162, 120];
    let y = LOW + 8.;
    if now {
        // They cut it like a cake to see what flavour it was.
        for i in 0..5 {
            let p = t + Vec2::new(-26. + 13. * i as f32, 46.);
            rooms(
                s,
                tone(c, -6),
                [p.x, p.y, 11., 12.],
                high(p).max(LOW + 3.6),
                1.4,
            );
        }
        let p = t + Vec2::new(0., 6.);
        rooms(s, tone(c, 4), [p.x, p.y, 24., 18.], high(p) - 0.6, 2.4);
    } else {
        // A citadel, and the wall was so thick it had its own weather.
        for (k, (l, w, lo, h)) in [(94., 80., 0., 6.), (70., 58., 5., 6.5), (40., 34., 11., 7.)]
            .into_iter()
            .enumerate()
        {
            s.taper(
                tone(c, 5 * k as i32),
                [t.x, t.y, l, w],
                y + lo - 2.,
                y + lo + h,
                [l - 3., w - 3.],
            );
            for side in 0..4 {
                let (a, d) = if side % 2 == 0 { (l, w) } else { (w, l) };
                let n = (a / 7.) as usize;
                s.placed(t, 0.5 * PI * side as f32, |s| {
                    for i in 0..n {
                        let u = a * ((i as f32 + 0.5) / n as f32 - 0.5);
                        s.block(
                            tone(c, 9),
                            [0.95 * u, 0.5 * d - 1., 2.6, 2.4],
                            y + lo - 1.,
                            y + lo + h + 0.3,
                        );
                    }
                });
            }
        }
        let n = s.steps(26, 18, 7);
        for i in 0..n {
            let f = (i as f32 + 0.5) / n as f32;
            s.block(
                tone(c, 15),
                [0., t.y + 64. - 48. * f, 8., 48. / n as f32 + 0.05],
                y - 2.,
                y + 18. * f + 0.6,
            );
        }
        s.block(tone(c, 14), [t.x, t.y - 4., 18., 14.], y + 17.9, y + 23.);
        door(s, t + Vec2::new(0., 3.1), y + 18.);
    }
    let y = LOW + 3.;
    for i in 0..if now { 0 } else { 60 } {
        let a = TAU * (0.618 * i as f32).fract();
        let p = t + Vec2::from_angle(a) * (106. + 34. * odd(i));
        if !on(p, half) || p.x.abs() < 9. && p.y > 0. {
            continue;
        }
        let c = tone(c, (i as i32 * 7) % 21 - 8);
        s.block(c, [p.x, p.y, 10., 9.], y - 1., y + 3.2 + 1.2 * odd(i));
    }
    for i in 0..s.steps(70, 46, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * (112. + 34. * odd(i));
        if on(p, half) && (p - t).length() > 98. && p.x.abs() > 8. {
            palm(s, p, y, 8. + 5. * odd(i));
        }
    }
    // Green stone pots, all set out. They've got scorpion-men on, and they're lovely about it.
    for i in 0..if now { 4 } else { 14 } {
        let p = Vec2::new(-20. + 3. * i as f32, 84. + 2. * odd(i));
        s.post(
            [86, 126, 106],
            p,
            &[(0.6, y), (0.9, y + 0.8), (0.5, y + 1.6), (0.7, y + 1.9)],
            9,
        );
    }
    crowd(s, if now { 9 } else { 40 }, [0., 92., 60., 18.], y);
    let p = Vec2::new(-84., 58.);
    bush(s, p, high(p), if now { 26. } else { 31. }, 1);
}

fn door(s: &mut Site, p: Vec2, lo: f32) {
    s.light(SHADE, Vec3::new(p.x, lo, p.y), Vec2::Y, [3., 4.], false);
}
