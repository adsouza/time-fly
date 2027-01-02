//! A mountain, a lake and a wood. One's too hot inside, one's too dry, and one's got its feet in the sea.
use super::*;

/// The top of Damavand. It's a volcano, and it isn't out, it's only breathing. They say there's a bad king called Zahhak tied up
/// inside, and he's got snakes on his shoulders, and that's them you can smell.
pub(super) fn damavand(s: &mut Site) {
    let half = [250., 240.];
    let high = |p: Vec2| {
        let a = p.y.atan2(p.x);
        let r = p.length();
        let rim = 58.
            * (1. + 0.07 * (2. * a + 1.).sin() + 0.05 * (5. * a).sin() + 0.03 * (11. * a).sin());
        let ribs =
            (5. * (9. * a + 1.).sin() + 3. * (17. * a + 0.02 * r).sin() + 2. * (29. * a).sin())
                * ease(70., 110., r)
                * ease(230., 170., r);
        let cone = 112. * ((214. - r) / 156.).clamp(0., 1.) + ribs;
        let bowl = 20. * ease(1., 0.42, r / rim)
            - 7. * (2. * a + 2.).sin() * ease(0.75, 1., r / rim) * ease(1.6, 1.05, r / rim);
        LOW + (cone.min(112. + 0.12 * ribs) - bowl).max(0.)
    };
    ground(s, half, [188, 180], high, |p, y, steep| {
        let a = p.y.atan2(p.x);
        let r = p.length();
        let rock = mix([126, 106, 96], [162, 138, 118], 0.5 + 0.9 * slow(p, 0.05));
        // The snow stays in the dips, where it's out of the wind and can have a sit-down.
        let dip = -(9. * a + 1.).sin() - 0.6 * (17. * a + 0.02 * r).sin();
        let snow = ease(-0.5, 0.2, dip) * ease(LOW + 14., LOW + 50., y);
        let top = ease(64., 52., r);
        let c = mix(
            rock,
            [240, 244, 248],
            snow.max(0.85 * top * ease(-0.2, 0.3, slow(p, 0.06))),
        );
        let yellow = ease(26., 12., (p - Vec2::new(34., 42.)).length()).max(ease(
            20.,
            8.,
            (p - Vec2::new(-46., 30.)).length(),
        ));
        let c = mix(c, [222, 202, 96], yellow);
        mix(c, [116, 96, 88], 0.6 * ease(1.1, 2., steep))
    });
    for (x, z) in [(34., 42.), (28., 50.), (-46., 30.), (40., 34.)] {
        let p = Vec2::new(x, z);
        let y = high(p);
        for k in 0..6 {
            let r = 1.2 + 0.9 * k as f32;
            s.boulder(
                tone([236, 232, 216], -3 * k),
                p + Vec2::new(1.6 * k as f32, -0.9 * k as f32),
                y + 2.6 * k as f32 - 0.5 * r,
                r,
            );
        }
    }
    for i in 0..26 {
        let p = Vec2::new(24. + 24. * odd(i), 32. + 24. * odd(i + 30));
        s.boulder(
            [[226, 206, 92], [206, 176, 72]][i % 2],
            p,
            high(p),
            0.6 + 1.1 * odd(i + 60),
        );
    }
    // A waterfall that froze halfway and has been embarrassed ever since.
    let at = |k: f32| {
        let p = Vec2::new(112. + 16. * k, 34. + 4. * k);
        point(p, high(p) + 1.6)
    };
    for k in 0..4 {
        let (a, b) = (at(k as f32), at(k as f32 + 1.));
        s.girder([176, 212, 228], 7. - k as f32, a, b, [a.y - 6., b.y - 6.]);
    }
    for i in 0..9 {
        let p = Vec2::new(8. + 6. * i as f32, 142. - 8.5 * i as f32);
        crowd(s, 1, [p.x, p.y, 0.6, 0.6], high(p));
    }
    let p = Vec2::new(-8., 62.);
    let y = high(p);
    s.post(OAK, p, &[(0.2, y - 1.), (0.14, y + 24.)], 6);
    s.block([52, 146, 92], [p.x + 2., p.y, 3.6, 0.1], y + 21., y + 23.4);
}

/// Lake Hamoun. People lived out on it, in reed boats, with cows that could swim. Then the water stopped coming, and nobody told
/// the boats.
pub(super) fn hamoun(s: &mut Site) {
    let dry = s.phase == Some("dry");
    let half = [220., 200.];
    let isle = |p: Vec2| {
        let a = (p - Vec2::new(-20., 12.)) / Vec2::new(1.5, 1.);
        let b = (p - Vec2::new(104., -44.)) / Vec2::new(1.3, 1.);
        let w = 1. + 0.2 * (0.07 * p.x).sin() + 0.1 * (0.15 * p.y).sin();
        (30. * w - a.length()).max(20. * w - b.length())
    };
    let high = |p: Vec2| {
        let side = ease(0.97, 0.86, (p / Vec2::from(half)).length());
        LOW + side
            * (1.9 * ease(0., 8., isle(p))
                + if dry {
                    0.4 + 2.2 * ease(0.1, 0.9, slow(p, 0.06)) * ease(-4., -30., isle(p))
                } else {
                    0.
                })
    };
    ground(s, half, [132, 120], high, |p, _, _| {
        let e = isle(p);
        if dry {
            let salt = mix([222, 210, 190], [198, 176, 146], 0.5 + 0.9 * slow(p, 0.045));
            return mix(salt, [186, 162, 126], ease(0., 8., e));
        }
        let water = mix(
            [116, 166, 156],
            [62, 116, 132],
            ease(0., -40., e) * (0.6 + 0.4 * slow(p, 0.03)),
        );
        mix(water, [156, 158, 96], ease(-1., 2., e))
    });
    let reed: Colour = if dry { [186, 166, 122] } else { [136, 156, 82] };
    for i in 0..s.steps(420, 200, 40) {
        let p = Vec2::new(
            -150. + 300. * (0.618 * i as f32).fract(),
            -136. + 272. * (i as f32 + 0.5) / s.steps(420, 200, 40) as f32,
        );
        let clump = slow(p + Vec2::splat(40.), 0.05);
        if clump < 0.15 || isle(p) > -6. || !on(p, half) || dry && i % 3 > 0 {
            continue;
        }
        let y = high(p);
        let h = if dry { 1.2 } else { 2.6 + 1.6 * odd(i) };
        s.post(
            tone(reed, (i as i32 * 7) % 21 - 10),
            p,
            &[(1.3, y - 0.3), (1.7, y + 0.7 * h), (0.4, y + h)],
            5,
        );
    }
    // Houses made of the same stuff as the boats. If you got it wrong you could just set off.
    for i in 0..9 {
        let p = Vec2::new(-20., 12.)
            + Vec2::new(-28. + 14. * (i % 5) as f32, -9. + 17. * (i / 5) as f32);
        let y = high(p);
        if dry && i % 2 == 0 {
            s.boulder([206, 184, 150], p, y - 1.6, 3.6);
            continue;
        }
        s.placed(p, 0.3 * odd(i), |s| {
            let n = s.steps(9, 7, 4);
            for k in 0..n {
                let at = |k: usize| {
                    let a = PI * k as f32 / n as f32;
                    (3. * a.cos(), y + 3.6 * a.sin() + 0.1)
                };
                let ((a, u), (b, v)) = (at(k), at(k + 1));
                s.beam(
                    tone([206, 180, 122], (k as i32 * 9) % 14 - 7),
                    Vec3::new(-3.6, 0.5 * (u + v), 0.5 * (a + b)),
                    Vec3::new(3.6, 0.5 * (u + v), 0.5 * (a + b)),
                    1.6,
                );
            }
            s.light(SHADE, Vec3::new(4.45, y, 0.), Vec2::X, [1.5, 2.4], true);
            s.block(
                tone([206, 180, 122], -12),
                [3.6, 0., 1.6, 4.6],
                y - 0.2,
                y + 2.9,
            );
        });
    }
    for i in 0..9 {
        let a = 0.7 * i as f32 + 0.3;
        let p = Vec2::new(-10., 24.)
            + Vec2::from_angle(a) * Vec2::new(64. + 30. * odd(i), 44. + 24. * odd(i + 9));
        if isle(p) > -5. {
            continue;
        }
        let y = high(p);
        s.placed(p, 5. * odd(i + 3), |s| {
            let c: Colour = [196, 170, 112];
            s.taper(c, [0., 0., 5., 1.3], y - 0.2, y + 0.9, [6., 1.7]);
            for k in [-1., 1.] {
                s.beam(
                    c,
                    Vec3::new(2.8 * k, y + 0.6, 0.),
                    Vec3::new(4.3 * k, y + 1.7, 0.),
                    0.7,
                );
            }
            if !dry {
                s.beam(
                    OAK,
                    Vec3::new(1.2, y + 0.4, 0.5),
                    Vec3::new(2.4, y + 4.4, 0.8),
                    0.14,
                );
            }
        });
        if !dry {
            crowd(s, 1, [p.x, p.y, 0.3, 0.3], y + 0.8);
        }
    }
    if dry {
        for i in 0..5 {
            let p = Vec2::new(40. + 9. * i as f32, 40. - 5. * i as f32);
            crowd(s, 1, [p.x, p.y, 0.5, 0.5], high(p));
        }
    } else {
        for i in 0..9 {
            let p = Vec2::new(104., -44.) + Vec2::new(-16. + 32. * odd(i), -9. + 18. * odd(i + 20));
            cow(s, p, 6. * odd(i), high(p), i);
        }
        for i in 0..90 {
            let p = Vec2::new(-130. + 260. * odd(i), -110. + 220. * odd(i + 90));
            if isle(p) < -8. && on(p, half) {
                bird(
                    s,
                    [[246, 246, 242], [86, 82, 78], [246, 182, 176]][i % 3],
                    p,
                    6. * odd(i),
                    LOW - 0.1,
                    if i % 3 == 2 { 1. } else { 0.1 },
                );
            }
        }
        for i in 0..4 {
            let p = Vec2::new(44. + 12. * i as f32, 66. + 8. * odd(i));
            canoe(s, p, 0.6, LOW);
        }
        crowd(s, 18, [-20., 12., 50., 12.], high(Vec2::new(-20., 12.)));
    }
    let p = Vec2::new(-22., 2.);
    let y = high(p);
    s.post(OAK, p, &[(0.4, y - 0.5), (0.24, y + 8.)], 6);
    if !dry {
        for k in 0..5 {
            let a = TAU * k as f32 / 5.;
            let q = p + 2. * Vec2::from_angle(a);
            s.boulder([122, 142, 76], q, y + 5.6, 1.1);
        }
    }
}

/// The Harra forest. It's a wood that goes under twice a day. The trees hold their breath. They've got little straws sticking up
/// out of the mud, and that's not a joke, that's how they do it.
pub(super) fn harra(s: &mut Site) {
    let half = [230., 210.];
    let creek = |p: Vec2| {
        let main = (p.x - 44. * (0.018 * p.y).sin() - 12. * (0.05 * p.y).sin()).abs()
            - 17.
            - 5. * (0.03 * p.y).sin();
        let a = (p.y - 40. - 22. * (0.028 * p.x).sin()).abs() - 5. + 60. * ease(12., -30., p.x);
        let b =
            (p.y + 54. - 26. * (0.024 * p.x + 2.).sin()).abs() - 6. + 60. * ease(-12., 30., p.x);
        let c = (p.x + 104. + 16. * (0.04 * p.y).sin()).abs() - 4. + 60. * ease(-20., -60., p.y);
        main.min(a).min(b).min(c)
    };
    let high = |p: Vec2| {
        let side = ease(0.97, 0.86, (p / Vec2::from(half)).length());
        LOW + 0.9 * side * ease(0., 4., creek(p))
    };
    ground(s, half, [168, 154], high, |p, _, _| {
        let w = creek(p).min(40. * (0.95 - (p / Vec2::from(half)).length()));
        if w < 0.6 {
            return mix([96, 156, 146], [46, 112, 126], ease(0., -14., w));
        }
        mix([142, 128, 106], [112, 116, 82], ease(2., 12., w))
    });
    let n = s.steps(620, 380, 90);
    for i in 0..n {
        let p = Vec2::new(
            -172. + 344. * (0.618 * i as f32).fract(),
            -158. + 316. * (i as f32 + 0.5) / n as f32,
        );
        let w = creek(p);
        if w < 2. || !on(p, half) || slow(p + Vec2::splat(9.), 0.05) < -0.55 {
            continue;
        }
        let h = (2.4 + 2.2 * odd(i)) * ease(0., 14., w + 4.);
        let c = tone([92, 128, 76], (26. * odd(i + 4)) as i32 - 13);
        let y = high(p);
        let k = s.steps(6, 5, 4);
        s.post(
            c,
            p,
            &[
                (0.8 * h, y + 0.28 * h),
                (1.05 * h, y + 0.6 * h),
                (0.5 * h, y + 0.95 * h),
                (0., y + h),
            ],
            k,
        );
    }
    for i in 0..5 {
        let z = -96. + 46. * i as f32;
        let p = Vec2::new(44. * (0.018 * z).sin() + 12. * (0.05 * z).sin() + 5., z);
        s.placed(p, 1.5 + 0.4 * odd(i), |s| {
            let c = [[72, 126, 166], [226, 222, 210], [186, 92, 72]][i % 3];
            s.taper(c, [0., 0., 7., 1.7], LOW - 0.2, LOW + 1.1, [9., 2.4]);
            s.block([236, 226, 196], [-0.6, 0., 3.6, 2.2], LOW + 2.9, LOW + 3.05);
            for (a, b) in [(-2.1, -0.9), (-2.1, 0.9), (0.9, -0.9), (0.9, 0.9)] {
                s.block(OAK, [a, b, 0.1, 0.1], LOW + 0.9, LOW + 2.95);
            }
        });
        crowd(s, 3, [p.x, p.y, 1., 3.], LOW + 0.9);
    }
    for i in 0..110 {
        let p = Vec2::new(-150. + 300. * odd(i), -130. + 260. * odd(i + 120));
        let w = creek(p);
        if w > -7. && w < 1.5 && on(p, half) {
            bird(
                s,
                [[246, 246, 242], [246, 176, 172], [122, 132, 142]][i % 3],
                p,
                6. * odd(i),
                high(p) - 0.1,
                0.9,
            );
        }
    }
    let p = Vec2::new(-62., 30.);
    bush(s, p, high(p), 8.5, 1);
}
