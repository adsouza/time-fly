//! Places on top of something.
use super::*;

/// Al-Qarrah. It's a mountain with a white hat, and the sultan's in the hat. You can't get up, except that they did.
pub(super) fn qarrah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 210.];
    let edge = |p: Vec2| {
        let a = p.y.atan2(p.x);
        (p / Vec2::new(104., 64.)).length()
            + 0.06 * (2. * a).sin()
            + 0.04 * (5. * a + 1.).sin()
            + 0.02 * (13. * a).sin()
    };
    let high = |p: Vec2| {
        let e = edge(p);
        let side = ease(246., 200., p.x.abs()) * ease(206., 166., p.y.abs());
        LOW + side * (4. + 74. * ease(2.9, 1.1, e).powf(1.5) + 42. * ease(1.12, 1., e))
    };
    ground(s, half, [170, 144], high, |p, y, _| {
        let low = mix([126, 108, 92], [152, 134, 108], 0.5 + 0.9 * slow(p, 0.04));
        mix(low, [236, 230, 216], ease(LOW + 58., LOW + 88., y))
    });
    let top = LOW + 120.;
    let c: Colour = [240, 234, 220];
    for i in 0..44 {
        let p = Vec2::from_angle(2.4 * i as f32)
            * ((i as f32 + 0.8) / 44.).sqrt()
            * Vec2::new(90., 53.);
        if p.length() < 17. || edge(p) > 0.93 {
            continue;
        }
        let c = tone(c, (i as i32 * 7) % 19 - 14);
        if now && i % 3 == 1 {
            rooms(s, c, [p.x, p.y, 11., 10.], top, 2.4);
            continue;
        }
        tall(
            s,
            c,
            p,
            0.3 * odd(i),
            [11., 10.],
            [
                top,
                if i < 12 { 5. } else { 2. } + (1.9 * odd(i + 5)).floor(),
            ],
        );
    }
    for i in 0..30 {
        let a = TAU * (i as f32 + 0.5) / 30.;
        let p = Vec2::from_angle(a) * Vec2::new(99., 60.) * 0.97
            / (1. + 0.06 * (2. * a).sin() + 0.04 * (5. * a + 1.).sin());
        let worn = if now { 2.6 * odd(i) } else { 0. };
        s.placed(p, a + 0.5 * PI, |s| {
            s.block(tone(c, -12), [0., 0., 21., 2.], top - 8., top + 3.6 - worn)
        });
    }
    // A bath for the whole sky to have. It's the only water there is.
    s.block([92, 152, 142], [-6., 4., 15., 9.], top - 1., top + 0.58);
    for k in [-1., 1.] {
        s.block(
            tone(c, -18),
            [-6., 4. + 5. * k, 17., 1.],
            top - 1.,
            top + 1.,
        );
        s.block(tone(c, -18), [-6. + 8. * k, 4., 1., 9.], top - 1., top + 1.);
    }
    crowd(s, if now { 6 } else { 24 }, [7., -2., 12., 18.], top);
    let n = s.steps(44, 30, 14);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = 0.5 + 2.3 * t;
        let p = (1.28 - 0.24 * t) * Vec2::from_angle(a) * Vec2::new(104., 64.);
        let y = high(1.3 * Vec2::from_angle(a) * Vec2::new(104., 64.)).max(LOW + 60.) * (1. - t)
            + (top - 1.) * t;
        s.placed(p, a + 0.5 * PI, |s| {
            s.block(tone(c, -26), [0., 0., 310. / n as f32, 5.], y - 9., y)
        });
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(
            -170. + 340. * odd(i),
            if i % 2 == 0 { 122. } else { -122. } + 20. * odd(i + 20),
        );
        if on(p, half) {
            bush(s, p, high(p), 2.6 + 2. * odd(i), i);
        }
    }
    s.post(
        c,
        Vec2::new(30., 6.),
        &[(2., top), (1.6, top + 26.), (0., top + 29.)],
        8,
    );
}

/// Bayt Baws. There's a drop on three sides, so they only needed one door. Then everybody moved down to where the taps are,
/// and the goats have got the view.
pub(super) fn baws(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [180., 170.];
    let high = |p: Vec2| {
        let side = ease(176., 144., p.x.abs()) * ease(-166., -136., p.y) * ease(166., 144., p.y);
        let a = p.y.atan2(p.x);
        let e = (p / Vec2::new(98., 46.)).length()
            + 0.06 * (3. * a + 1.).sin()
            + 0.03 * (7. * a).sin()
            + 0.02 * (15. * a).sin();
        // The one dry way in, at the back of the town, where the rock joins on to all the other rock.
        let neck = ease(19., 11., (p.x + 24.).abs()) * ease(20., 40., p.y);
        let back = ease(
            84.,
            92.,
            p.y + 5. * (0.07 * p.x).sin() + 3. * (0.19 * p.x).sin(),
        );
        LOW + side * (4. + 9. * ease(2., 1.1, e) + 41. * ease(1.1, 1., e).max(back).max(neck))
    };
    ground(s, half, [156, 148], high, |p, y, steep| {
        let green = mix([92, 132, 66], [156, 152, 96], 0.5 + 0.9 * slow(p, 0.06));
        let floor = mix(green, [206, 182, 148], ease(LOW + 24., LOW + 50., y));
        mix(floor, [176, 146, 116], ease(0.7, 1.7, steep))
    });
    let top = LOW + 54.;
    let c: Colour = [186, 158, 126];
    for i in 0..40 {
        let p = Vec2::new(
            -72. + 16. * (i % 10) as f32 + 3. * odd(i),
            -28. + 17. * (i / 10) as f32 + 3. * odd(i + 50),
        );
        if (p / Vec2::new(84., 36.)).length() > 1. || (p.x + 24.).abs() < 6. {
            continue;
        }
        let c = tone(c, (i as i32 * 7) % 21 - 10);
        if now && i % 5 > 1 {
            rooms(s, c, [p.x, p.y, 11., 10.], top, 2. + 4. * odd(i));
        } else {
            tall(
                s,
                c,
                p,
                0.2 * odd(i),
                [10.6, 9.6],
                [top, 2. + (2.3 * odd(i)).floor()],
            );
        }
    }
    for k in [-1., 1.] {
        s.block(
            tone(c, -8),
            [-24. + 5.4 * k, 47., 5., 5.],
            top - 8.,
            top + 9.,
        );
    }
    s.block(tone(c, -8), [-24., 47., 6., 5.], top + 5., top + 9.);
    // A little pond that holds its breath till summer.
    s.block([92, 142, 122], [56., 6., 11., 9.], top - 1., top + 0.58);
    crowd(s, if now { 5 } else { 20 }, [-24., 72., 8., 26.], top);
    for i in 0..if now { 16 } else { 6 } {
        let p = Vec2::new(-50. + 100. * odd(i), 104. + 22. * odd(i + 30));
        beast(s, GOAT, p, 6. * odd(i), high(p));
    }
    for i in 0..s.steps(150, 90, 20) {
        let p = Vec2::new(
            -130. + 260. * (0.618 * i as f32).fract(),
            -126. + 200. * odd(i + 9),
        );
        let y = high(p);
        if on(p, half) && y < LOW + 12. {
            bush(s, p, y, 3.6 + 2.8 * odd(i), i);
        }
    }
    bush(s, Vec2::new(70., -4.), top, 19., 1);
}

/// Shabwa. They kept all the nice smells in one town, and you had to come in by one door and give the god a tenth. It
/// doesn't say what he did with it.
pub(super) fn shabwa(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [240., 210.];
    let hill = |p: Vec2| {
        ease(
            150.,
            118.,
            (p.x / 1.25).abs() + 0.9 * (p.y + 6.).abs() + 6. * slow(p, 0.05),
        )
    };
    let high = |p: Vec2| {
        let side = ease(236., 196., p.x.abs()) * ease(206., 166., p.y.abs());
        let rise = 9. * ease(20., -84., p.y + 0.25 * p.x);
        LOW + side * (3. + 9. * hill(p) + rise * hill(p) + 1.5 * slow(p, 0.05) * (1. - hill(p)))
    };
    ground(s, half, [130, 116], high, |p, _, steep| {
        let sand = mix([226, 206, 176], [202, 178, 146], 0.5 + 0.9 * slow(p, 0.035));
        let wadi = ease(
            13.,
            6.,
            (p.y - 128. - 0.14 * p.x - 9. * (0.03 * p.x).sin()).abs(),
        );
        mix(
            mix(
                mix(sand, [236, 228, 212], wadi),
                [172, 146, 122],
                0.8 * hill(p),
            ),
            [136, 116, 102],
            ease(0.3, 0.8, steep),
        )
    });
    let c: Colour = [206, 186, 156];
    for i in 0..44 {
        let p = Vec2::new(
            -116. + 24. * (i % 11) as f32 + 4. * odd(i),
            -74. + 34. * (i / 11) as f32 + 6. * odd(i + 50),
        );
        if hill(p) < 0.96 || p.x.abs() < 11. || (p - Vec2::new(0., -68.)).length() < 38. {
            continue;
        }
        let y = high(p);
        let c = tone(c, (i as i32 * 7) % 21 - 12);
        if now {
            s.block(tone(c, -8), [p.x, p.y, 15., 13.], y - 3., y + 1.1);
            s.broken(c, [p.x, p.y, 13., 11.], y + 1., 1.5 * odd(i) + 0.4);
        } else {
            s.block(tone(c, -8), [p.x, p.y, 15., 13.], y - 3., y + 2.6);
            tall(
                s,
                tone(MUD, (i as i32 * 5) % 21 - 8),
                p,
                0.,
                [13.6, 11.6],
                [y + 2.6, 2. + (3. * odd(i)).floor()],
            );
        }
    }
    // The god's house, at the top of the street, with a lot of stairs so you've got time to think what to say.
    let t = Vec2::new(0., -76.);
    let y = high(t);
    for i in 0..8 {
        let z = t.y + 30. - 2.2 * i as f32;
        s.block(
            tone(c, 8),
            [0., z, 16., 2.3],
            y - 7.,
            y - 0.6 + 0.62 * i as f32,
        );
    }
    s.block(tone(c, 4), [0., t.y - 3., 34., 32.], y - 6., y + 4.);
    for i in 0..6 {
        for k in [-1., 1.] {
            let p = [5.4 * k, t.y + 9. - 5. * i as f32];
            let h = if now {
                1. + 5. * odd(i + 3) * odd(i + 9)
            } else {
                9.
            };
            s.block(tone(c, 14), [p[0], p[1], 1.2, 1.2], y + 3.9, y + 4. + h);
        }
    }
    if !now {
        s.block(tone(c, 9), [0., t.y - 3.5, 14., 29.], y + 12.9, y + 14.4);
        s.block(tone(c, -2), [0., t.y - 10., 24., 14.], y + 3.9, y + 12.);
        for x in [-11., 11.] {
            s.post(
                [196, 142, 72],
                Vec2::new(x, t.y + 8.),
                &[(1.3, y + 4.), (1., y + 6.6), (1.5, y + 7.6)],
                8,
            );
        }
    }
    for k in [-1., 1.] {
        let z = 96.;
        for i in 0..6 {
            let p = Vec2::new((16. + 21. * i as f32) * k, z - 17.5 * i as f32);
            let h = if now { 1.5 + 3. * odd(i + 9) } else { 8. };
            s.placed(p, -0.69 * k, |s| {
                s.block(tone(c, -6), [0., 0., 28., 3.], LOW, LOW + 9. + h)
            });
        }
        s.block(
            tone(c, 4),
            [8. * k, z, 7., 8.],
            LOW,
            LOW + if now { 15. } else { 24. },
        );
    }
    crowd(
        s,
        if now { 3 } else { 34 },
        [0., 20., 9., 110.],
        high(Vec2::new(0., 20.)) + 0.5,
    );
    for i in 0..if now { 3 } else { 14 } {
        let p = Vec2::new(-80. + 13. * i as f32, 110. + 4. * odd(i));
        camel(s, p, 0., high(p));
    }
    if now {
        let y = high(Vec2::new(-20., 10.));
        bits(s, c, 30, [-30., 10., 60., 30.], y + 0.3);
    }
    let p = Vec2::new(150., 70.);
    bush(s, p, high(p), 9., 1);
}

/// Timna. Everybody's got to sell their things in one square, and the rules are written on a stone in the middle. It's still
/// there, the stone. So you still can't sell things at night.
pub(super) fn kahlan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [250., 170.];
    let edge = |p: Vec2| {
        let a = p.y.atan2(p.x);
        (p / Vec2::new(172., 92.)).length() + 0.03 * (3. * a).sin() + 0.02 * (7. * a).sin()
    };
    let high = |p: Vec2| {
        let side = ease(246., 210., p.x.abs()) * ease(166., 138., p.y.abs());
        LOW + side * (3. + 13. * ease(1.16, 0.98, edge(p)))
    };
    ground(s, half, [130, 90], high, |p, _, steep| {
        let sand = mix([226, 204, 170], [206, 180, 144], 0.5 + 0.9 * slow(p, 0.04));
        mix(sand, [172, 142, 112], ease(0.15, 0.5, steep))
    });
    let y = LOW + 16.;
    let c: Colour = [202, 178, 146];
    for i in 0..46 {
        let a = TAU * (i as f32 + 0.5) / 46.;
        let p = 0.96 * Vec2::from_angle(a) * Vec2::new(172., 92.);
        if p.x < -160. {
            continue;
        }
        let out = p / Vec2::new(172. * 172., 92. * 92.);
        let h = if now {
            1. + 3. * odd(i) * odd(i + 7)
        } else {
            8. + if i % 2 == 0 { 1.6 } else { 0. }
        };
        let l = if p.y.abs() > 70. { 24. } else { 17. };
        s.placed(p, out.y.atan2(out.x) - 0.5 * PI, |s| {
            s.block(
                tone(c, (i as i32 * 7) % 17 - 12),
                [0., if i % 2 == 0 { 1.2 } else { 0. }, l, 4.],
                y - 12.,
                y + h,
            );
        });
    }
    // The gate. Big stones, and every one of them had to be somebody's idea.
    for k in [-1., 1.] {
        let h = if now { 5. - k } else { 14. };
        s.block(tone(c, 9), [-166., 10. * k, 15., 11.], y - 13., y + h);
        for i in 0..3 {
            s.patch(
                tone(c, -18),
                Vec3::new(-173.55, y - 6. + 3. * i as f32, 10. * k),
                -Vec2::X,
                [-5., 5.],
                [0., 0.22],
            );
        }
    }
    let m = Vec2::new(-46., 0.);
    s.taper(
        tone(c, 20),
        [m.x, m.y, 1.5, 1.2],
        y - 1.,
        y + 3.8,
        [1.1, 0.9],
    );
    s.block(tone(c, 6), [m.x, m.y, 4., 3.6], y - 1., y + 0.7);
    let t = Vec2::new(66., 0.);
    s.block(tone(c, 7), [t.x, t.y, 52., 38.], y - 1., y + 2.2);
    for i in 0..4 {
        s.block(
            tone(c, 14),
            [t.x - 27. - 1.1 * i as f32, 0., 1.2, 18.],
            y - 1.,
            y + 2. - 0.5 * i as f32,
        );
    }
    for i in 0..5 {
        for k in [-1., 1.] {
            let h = if now { 0.8 + 3. * odd(i + 3) } else { 8. };
            s.block(
                tone(c, 16),
                [t.x - 20. + 8. * i as f32, 9. * k, 1.3, 1.1],
                y + 2.1,
                y + 2.2 + h,
            );
        }
    }
    if now {
        rooms(s, tone(c, 4), [t.x, t.y, 48., 34.], y + 2.2, 1.4);
    } else {
        s.block(tone(c, 2), [t.x + 10., 0., 30., 34.], y + 2.1, y + 12.);
        s.block(tone(c, 11), [t.x - 12., 0., 20., 21.], y + 10.1, y + 11.4);
    }
    for i in 0..60 {
        let p = Vec2::new(
            -138. + 21. * (i % 15) as f32 + 4. * odd(i),
            -62. + 38. * (i / 15) as f32 + 6. * odd(i + 50),
        );
        if edge(p) > 0.84
            || (p - m).length() < 25.
            || ((p.x - t.x).abs() < 42. && p.y.abs() < 32.)
            || p.y.abs() < 6.
        {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 9);
        if now {
            if i % 3 > 0 {
                rooms(s, c, [p.x, p.y, 13., 11.], y, 1.3);
            }
        } else {
            tall(s, c, p, 0., [12., 11.], [y, 1. + (3. * odd(i)).floor()]);
        }
    }
    if now {
        bits(s, c, 60, [-20., 0., 240., 90.], y);
        for i in 0..10 {
            beast(
                s,
                GOAT,
                Vec2::new(-90. + 60. * odd(i), 10. * odd(i + 20)),
                6. * odd(i),
                y,
            );
        }
    } else {
        for i in 0..12 {
            camel(s, Vec2::new(-140. + 7. * i as f32, 3. * odd(i)), 0., y);
        }
    }
    crowd(s, if now { 3 } else { 40 }, [-46., 0., 34., 34.], y);
    bush(s, Vec2::new(120., 24.), y, 20., 1);
}
