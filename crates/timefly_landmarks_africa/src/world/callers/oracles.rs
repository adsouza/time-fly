//! Things you went and asked: a cave, another cave, some stones, and a hill.
use super::*;

/// The Long Juju at Arochukwu. The stream comes out at `+z`.
pub(super) fn juju(s: &mut Site) {
    let asked = s.phase == Some("ask");
    let bend = |z: f32| 4. * (0.06 * z).sin();
    let off = |p: Vec2| (p.x - bend(p.y)).abs();
    let high = |p: Vec2| {
        let side = ease(9., 30. + 4. * (0.15 * p.y).sin(), off(p));
        let back = ease(-14., -22., p.y);
        let bed = 0.9 * ease(3.2, 5.4, off(p));
        LOW + 0.3 + bed + 15. * side.max(back) + 0.5 * slow(p, 0.1)
    };
    ground(s, [110., 100.], [104, 94], high, |p, _, steep| {
        if off(p) < 3.8 && p.y > -12. {
            return if asked && p.y < 34. {
                mix([126, 62, 52], [106, 52, 46], 0.5 + 0.6 * slow(p, 0.2))
            } else {
                mix([116, 132, 112], [96, 112, 92], 0.5 + 0.6 * slow(p, 0.2))
            };
        }
        let green = mix([82, 112, 62], [112, 122, 72], 0.5 + 0.8 * slow(p, 0.08));
        mix(green, [136, 96, 70], 1.2 * steep - 0.2)
    });
    let y = LOW + 1.2;
    let rock: Colour = [142, 116, 96];
    // That's the way in. There's a way out as well, but they don't tell you about it.
    for d in [-1., 1.] {
        s.taper(
            tone(rock, -8),
            [8. * d, -15., 7., 9.],
            y - 1.4,
            y + 6.,
            [5.4, 8.],
        );
    }
    s.block(
        DARK,
        [0., -18., 14., 2.],
        y - 1.2,
        y + if asked { 6.4 } else { 4. },
    );
    if asked {
        s.taper(rock, [0., -15.4, 23., 10.], y + 5.4, y + 12.6, [15., 8.]);
        s.block([166, 136, 110], [6.6, -6., 2.6, 1.6], y - 0.6, y + 1.1);
        s.boulder([222, 210, 186], Vec2::new(6.6, -6.), y + 1., 0.4);
        for i in 0..9 {
            folk(s, &[(-5.8 - 0.2 * odd(i), 2. + 3.2 * i as f32)], y + 0.1);
        }
        folk(s, &[(6.4, -3.6), (7.4, -4.2)], y);
    } else {
        for i in 0..s.steps(16, 16, 9) {
            let p = Vec2::new(-11. + 22. * odd(i), -14. + 11. * odd(i + 20));
            s.boulder(
                tone(rock, (30. * odd(i)) as i32 - 15),
                p,
                high(p) - 0.5,
                1. + 1.5 * odd(i + 40),
            );
        }
        s.taper(rock, [7., -15.4, 9., 10.], y + 5.4, y + 9.6, [5., 8.]);
        // This one's Kamalu. They put him back afterwards, and he's holding on to his stick.
        s.taper(
            [196, 176, 146],
            [7., -5., 1.5, 1.2],
            y - 0.4,
            y + 2.2,
            [0.9, 0.8],
        );
        s.boulder([196, 176, 146], Vec2::new(7., -5.), y + 2.1, 0.42);
        folk(s, &[(-6., 12.), (-7., 13.4)], y + 0.1);
    }
    // You left your clothes here, because you weren't going to want them.
    for i in 0..s.steps(26, 26, 8) {
        let p = Vec2::new(-22. + 9. * odd(i + 3), 2. + 12. * odd(i + 33));
        let c = [
            [196, 92, 72],
            [212, 186, 122],
            [92, 112, 146],
            [222, 216, 202],
        ][i % 4];
        let c = if asked {
            c
        } else {
            mix(c, [112, 102, 76], 0.6)
        };
        s.block(c, [p.x, p.y, 1.2, 0.8], high(p) - 0.2, high(p) + 0.24);
    }
    wood(s, [106., 96.], 230, 15., high, |p| {
        off(p) < 11.
            || p.y < -6. && p.y > -24. && off(p) < 20.
            || (p - Vec2::new(-17., 8.)).length() < 9.
    });
}

/// The Ogbunike Caves. The steps come down from `+x`, and the river's at `+z`.
pub(super) fn ogbunike(s: &mut Site) {
    let shoes = s.phase == Some("shoes");
    let river = |p: Vec2| (p.y - 42. - 4. * (0.05 * p.x).sin()).abs();
    let high = |p: Vec2| {
        let back = ease(-9., -19. + 2. * (0.17 * p.x).sin(), p.y);
        let side = ease(20., 66., p.x);
        let bed = 1.4 * ease(5., 8.5, river(p));
        LOW + 0.3 + bed + 21. * back.max(side) + 0.4 * slow(p, 0.09)
    };
    ground(s, [124., 108.], [116, 102], high, |p, _, steep| {
        if river(p) < 6. {
            return mix([122, 136, 106], [96, 116, 96], 0.5 + 0.6 * slow(p, 0.15));
        }
        if p.y > -6. && p.x.abs() < 3. && p.y < 42. {
            return [132, 142, 120];
        }
        let green = mix([82, 116, 62], [122, 132, 76], 0.5 + 0.8 * slow(p, 0.07));
        mix(green, [176, 112, 76], 1.6 * steep - 0.3)
    });
    let y = LOW + 1.8;
    let rock: Colour = [186, 132, 96];
    // The mouth's very wide and not very high, like somebody who's been told to keep quiet.
    for (x, w) in [(-17., 8.), (17., 8.)] {
        s.taper(
            tone(rock, -6),
            [x, -13., w, 11.],
            y - 1.6,
            y + 5.4,
            [5., 10.],
        );
    }
    s.block(DARK, [0., -17.4, 32., 2.], y - 1.6, y + 5.6);
    s.taper(rock, [0., -13.4, 41., 11.], y + 5., y + 13., [32., 9.]);
    for (i, x) in [-8., -2.4, 4.6, 9.4].into_iter().enumerate() {
        s.taper(
            tone(rock, -14),
            [x, -10.6, 1.5, 1.3],
            y + 3.4 + 0.5 * (i % 2) as f32,
            y + 5.4,
            [2.6, 2.],
        );
    }
    for i in 0..s.steps(46, 24, 0) {
        // Bats. They're all going out, because it's time. Nobody's said it is.
        let t = odd(i + 60);
        let at = Vec3::new(
            -9. + 18. * odd(i) + 26. * t * (odd(i + 9) - 0.5),
            y + 2.4 + 13. * t,
            -11. + 34. * t,
        );
        for d in [-1., 1.] {
            s.beam(DARK, at, at + Vec3::new(0.5 * d, 0.16, 0.05), 0.12);
        }
    }
    if shoes {
        let n = s.steps(80, 40, 20);
        for i in 0..n {
            let x = 20. + 48. * i as f32 / n as f32;
            let v = high(Vec2::new(x, 4.));
            s.block(
                [206, 200, 190],
                [x, 4., 48. / n as f32 + 0.1, 2.6],
                v - 1.,
                v + 0.3,
            );
        }
        for z in [2.5, 5.5] {
            for i in 0..8 {
                let (a, b) = (20. + 6. * i as f32, 26. + 6. * i as f32);
                let on = |x: f32| Vec3::new(x, high(Vec2::new(x, 4.)) + 1.2, z);
                s.rod([92, 132, 166], on(a), on(b), 0.06);
                s.rod([92, 132, 166], on(a) - Vec3::Y * 1.3, on(a), 0.05);
            }
        }
        for i in 0..14 {
            let c = [[66, 58, 54], [196, 92, 72], [226, 220, 206], [82, 112, 166]][i / 2 % 4];
            s.block(
                c,
                [
                    10. + 0.9 * (i / 2) as f32 + 0.3 * (i % 2) as f32,
                    0.,
                    0.2,
                    0.5,
                ],
                y - 0.3,
                y + 0.16,
            );
        }
        folk(s, &[(6., -4.), (4.6, -5.), (-3., -2.), (12., 3.)], y);
        folk(s, &[(34., 4.)], high(Vec2::new(34., 4.)) + 0.3);
    }
    wood(s, [120., 104.], 190, 13., high, |p| {
        river(p) < 8.
            || p.y > -24. && p.y < 20. && p.x.abs() < 27.
            || (p.y - 4.).abs() < 6. && p.x > 15.
    });
}

/// One of the stones at Alok: as tall as you are, with a face, and its back to you if you're outside.
fn akwanshi(s: &mut Site, p: Vec2, turn: f32, lo: f32, h: f32, painted: bool, i: usize) {
    let stone = tone([96, 92, 90], (22. * odd(i)) as i32 - 11);
    s.placed(p, turn, |s| {
        let r = 0.24 * h;
        s.post(
            stone,
            Vec2::ZERO,
            &[
                (0.8 * r, lo - 0.3),
                (r, lo + 0.3 * h),
                (0.94 * r, lo + 0.62 * h),
                (0.82 * r, lo + 0.86 * h),
                (0., lo + h),
            ],
            10,
        );
        if !s.near() {
            return;
        }
        let bands: [Colour; 3] = if painted {
            [[226, 122, 52], [72, 112, 186], [240, 236, 226]]
        } else {
            [tone(stone, 24); 3]
        };
        for (k, v) in [0.16, 0.3, 0.46].into_iter().enumerate() {
            if painted || k == 1 {
                s.post(
                    bands[k],
                    Vec2::ZERO,
                    &[(1.06 * r, lo + v * h), (1.06 * r, lo + (v + 0.06) * h)],
                    10,
                );
            }
        }
        for d in [-1., 1.] {
            s.boulder(
                bands[2],
                Vec2::new(0.84 * r, 0.36 * d * r),
                lo + 0.7 * h,
                0.16 * r,
            );
        }
        s.boulder(DARK, Vec2::new(0.86 * r, 0.), lo + 0.57 * h, 0.2 * r);
    });
}

/// The stones at Alok, in their ring.
pub(super) fn alok(s: &mut Site) {
    let painted = s.phase == Some("paint");
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.06);
    ground(s, [96., 84.], [56, 50], high, |p, _, _| {
        let bare = ease(20., 12., p.length());
        let green = mix([96, 126, 66], [142, 142, 82], 0.5 + 0.8 * slow(p, 0.07));
        mix(green, [182, 122, 82], bare)
    });
    for i in 0..13 {
        let a = TAU * i as f32 / 13.;
        let p = Vec2::from_angle(a) * (8.4 + 0.8 * odd(i));
        // They're all looking at the middle. There isn't anything in the middle.
        akwanshi(s, p, a + PI, high(p), 1.2 + 0.7 * odd(i + 5), painted, i);
    }
    let y = high(Vec2::ZERO);
    if painted {
        for i in 0..11 {
            let p = Vec2::new(-34. + 17. * (i % 5) as f32, if i < 5 { -30. } else { 32. });
            if i == 10 {
                break;
            }
            let wall = [[206, 166, 122], [226, 206, 166], [176, 132, 96]][i % 3];
            house(s, [wall, IRON], [p.x, p.y, 10., 7.], high(p), 3.);
        }
        for i in 0..7 {
            let p = Vec2::new(-3. + i as f32, -0.4 + 0.5 * odd(i));
            // Yams. Everybody's got to say hello to them before they're eaten.
            s.boulder([142, 106, 76], p, y - 0.1, 0.3);
        }
        for i in 0..s.steps(26, 16, 0) {
            let p = Vec2::from_angle(TAU * i as f32 / 26.) * (12.4 + 2.6 * odd(i + 80));
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        hut(s, Vec2::new(-26., -14.), high(Vec2::new(-26., -14.)), 2.6);
        hut(s, Vec2::new(-20., -24.), high(Vec2::new(-20., -24.)), 2.4);
        hut(s, Vec2::new(25., -19.), high(Vec2::new(25., -19.)), 2.5);
        s.block([126, 116, 108], [11.6, 3., 2.6, 0.9], y - 0.2, y + 0.6);
        folk(s, &[(11.6, 1.6), (13.6, 3.2), (4., 2.)], y);
    }
    wood(s, [92., 80.], 120, 13., high, |p| {
        p.length() < if painted { 46. } else { 30. }
    });
}

/// Oldonyo Murwak. It isn't a big hill, but it's listening.
pub(super) fn murwak(s: &mut Site) {
    let names = s.phase == Some("names");
    let hill = |p: Vec2| {
        34. * (-((p - Vec2::new(0., -38.)) / Vec2::new(40., 32.)).length_squared() * 1.5).exp()
    };
    let high = |p: Vec2| LOW + 0.3 + hill(p) + 0.5 * slow(p, 0.06);
    ground(s, [140., 124.], [92, 82], high, |p, y, _| {
        let plain = mix([196, 166, 106], [166, 152, 86], 0.5 + 0.8 * slow(p, 0.05));
        mix(plain, [136, 132, 76], (y - LOW - 4.) / 16.)
    });
    let mid = Vec2::new(0., 40.);
    if names {
        let n = s.steps(34, 34, 20);
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let p = mid + Vec2::from_angle(a) * Vec2::new(46., 34.);
            if (a - 0.75 * TAU).abs() < 0.16 {
                continue;
            }
            // You build it in an afternoon, out of sticks and what a cow's finished with.
            s.placed(p, a + 0.5 * PI, |s| {
                let v = high(p);
                s.taper(
                    [142, 112, 84],
                    [0., 0., 5.4, 3.],
                    v - 0.4,
                    v + 1.5,
                    [4.2, 1.7],
                );
                s.block(DARK, [1., 1.3, 0.8, 0.8], v - 0.2, v + 1.);
            });
        }
        for i in 0..s.steps(70, 45, 0) {
            let p = mid + Vec2::from_angle(TAU * odd(i)) * (4. + 15. * odd(i + 200));
            folk(s, &[(p.x, p.y)], high(p));
        }
        s.rod(
            OAK,
            Vec3::new(mid.x, high(mid) - 0.3, mid.y),
            Vec3::new(mid.x, high(mid) + 4.4, mid.y),
            0.12,
        );
    } else {
        for i in 0..6 {
            let p = Vec2::new(-24. + 9. * i as f32, 34. + 12. * odd(i));
            cow(s, p, 1.7 * i as f32, high(p), i);
        }
        folk(s, &[(30., 40.), (-32., 30.)], high(Vec2::new(30., 40.)));
    }
    for i in 0..s.steps(40, 26, 12) {
        let p = Vec2::from_angle(TAU * odd(i + 400)) * Vec2::new(118., 104.) * odd(i + 440).sqrt();
        if ((p - mid) / Vec2::new(56., 44.)).length() > 1. {
            thorn(s, p, high(p), 5. + 3. * odd(i + 480));
        }
    }
}
