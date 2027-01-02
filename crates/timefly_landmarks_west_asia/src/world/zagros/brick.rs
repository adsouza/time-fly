//! Four places people built on purpose, and one of them's the oldest pile in this book.
use super::*;

/// Ganjali Khan's square, in Kerman. He was the governor, and he wanted somewhere to wash and somewhere to shop and somewhere to
/// park a camel, so he had all three round one pond.
pub(super) fn ganjali(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [172., 160.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c = tone(BRICK, 4);
    let (a, b) = (49.5, 27.);
    s.block(
        tone([214, 196, 166], 4),
        [0., 0., 2. * a, 2. * b],
        y - 1.,
        y + 0.58,
    );
    let y = y + 0.58;
    let q = [
        Vec2::new(-a, -b),
        Vec2::new(a, -b),
        Vec2::new(a, b),
        Vec2::new(-a, b),
    ];
    for (k, n) in [(0, 16), (1, 9), (2, 16), (3, 9)] {
        arcade(s, c, q[k], q[(k + 1) % 4], [y, 6.5], n);
    }
    // The bazaar down the long side. It's a street that's been told to stay in.
    s.block(tone(c, -4), [0., b + 8., 93., 9.], y - 1., y + 7.);
    for i in 0..15 {
        s.dome_on(
            tone(c, 9),
            [-43.4 + 6.2 * i as f32, b + 8.],
            y + 6.9,
            2.9,
            2.2,
        );
    }
    // The bath, behind it. They've got people made of wax in there now. They never get wrinkly.
    s.block(tone(c, -7), [-6., b + 24., 38., 20.], y - 1., y + 5.);
    for (x, z, r) in [
        (-16., 24., 5.6),
        (4., 24., 6.2),
        (-6., 29., 2.6),
        (-6., 19., 2.6),
        (-23., 30., 2.4),
        (11., 31., 2.2),
    ] {
        s.dome_on(tone(c, 7), [x, b + z], y + 4.9, r, 0.66 * r);
        if s.near() {
            s.post(
                [176, 206, 206],
                Vec2::new(x, b + z),
                &[(0.5, y + 4.9 + 0.6 * r), (0.4, y + 5.3 + 0.66 * r)],
                6,
            );
        }
    }
    // The inn for the camels and whoever'd brought them.
    s.placed(Vec2::new(a + 24., 0.), 0., |s| {
        s.block(tone(c, 12), [0., 0., 31.5, 23.], y - 1., y + 0.02);
        let q = [
            Vec2::new(-15.7, -11.5),
            Vec2::new(15.7, -11.5),
            Vec2::new(15.7, 11.5),
            Vec2::new(-15.7, 11.5),
        ];
        for k in 0..4 {
            arcade(s, tone(c, 3), q[k], q[(k + 1) % 4], [y, 8.], [6, 4][k % 2]);
            let d = (q[(k + 1) % 4] - q[k]).normalize();
            iwan(
                s,
                tone(c, 9),
                0.5 * (q[k] + q[(k + 1) % 4]) + 0.8 * Vec2::new(-d.y, d.x),
                d.y.atan2(d.x),
                [6.5, 10.],
                y,
                Some(SKY),
            );
        }
        s.block([176, 196, 192], [0., 0., 5., 5.], y, y + 0.7);
    });
    iwan(
        s,
        tone(c, 8),
        Vec2::new(a - 0.6, 0.),
        0.5 * PI,
        [13., 13.],
        y,
        Some(SKY),
    );
    let p = [a + 14., -b - 1.];
    s.block(tone(c, 4), [p[0], p[1], 8., 8.], y - 1., y + 8.5);
    s.dome_on(SKY, p, y + 8.4, 3.5, 3.6);
    // The mint, where the money was made. It's the only shop that sells you what you pay with.
    s.block(tone(c, 5), [9., -b - 10., 16., 14.], y - 1., y + 8.);
    s.dome_on(tone(c, 9), [9., -b - 10.], y + 7.9, 6., 5.);
    let pool = [0., 0., 34., 7.];
    s.block([196, 190, 176], pool, y - 0.2, y + 0.7);
    s.block([86, 156, 166], [0., 0., 32.6, 5.6], y, y + 0.74);
    for i in 0..s.steps(16, 14, 8) {
        let p = Vec2::new(-38. + 11. * (i % 8) as f32, if i < 8 { -11. } else { 11. });
        bush(s, p, y, if now { 5.5 } else { 3.5 } + odd(i), i);
    }
    for i in 0..64 {
        let a = TAU * i as f32 / 64.;
        let p = Vec2::from_angle(a) * (90. + 48. * odd(i));
        if p.x.abs() < 97. && p.y.abs() < 74. || !on(1.1 * p, half) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 10);
        s.block(c, [p.x, p.y, 13., 12.], y - 2., y + 3.6 + 2. * odd(i + 7));
    }
    // A wind tower. It's the tallest thing here, because that's where they keep the wind.
    let p = Vec2::new(-a - 12., -b - 8.);
    s.block(tone(c, 7), [p.x, p.y, 6., 6.], y - 1., y + 18.);
    for k in 0..4 {
        s.placed(p, 0.5 * PI * k as f32, |s| {
            for j in [-1.7, 0., 1.7] {
                s.patch(
                    SHADE,
                    Vec3::new(j, y + 11., 3.05),
                    Vec2::Y,
                    [-0.5, 0.5],
                    [0., 5.6],
                );
            }
        });
    }
    crowd(s, if now { 16 } else { 30 }, [0., 15., 80., 16.], y);
    if !now {
        for i in 0..6 {
            camel(
                s,
                Vec2::new(28. + 2.5 * i as f32, -14. + 5. * i as f32),
                0.4,
                y,
            );
        }
    }
}

/// The Agha Bozorg Mosque, in Kashan. The middle's been taken out and put a floor down, with a garden in it. You can lean over and
/// see who's late for school.
pub(super) fn bozorg(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 150.];
    let hole = [17., 21.];
    let y = LOW + 8.;
    let deep = y - 5.;
    let high = |p: Vec2| {
        if p.x.abs() < 33. && (p.y - 8.).abs() < 52. {
            LOW + 1.
        } else {
            y
        }
    };
    ground(s, half, [120, 120], high, |p, _, _| dust(p));
    let c = tone(BRICK, 6);
    // The floor with a hole in it, then the other floor.
    for (r, k) in [([0., -35., 70., 28.], 0), ([0., 51., 70., 22.], 1)] {
        s.block(tone(c, 10 + 2 * k), r, LOW, y + 0.58);
    }
    for k in [-1., 1.] {
        s.block(
            tone(c, 10),
            [26. * k, 9.5, 18., 2. * hole[1] + 20.],
            LOW,
            y + 0.58,
        );
    }
    let mid = Vec2::new(0., 9.);
    let y = y + 0.58;
    s.block(
        tone([206, 186, 150], 4),
        [mid.x, mid.y, 2. * hole[0], 2. * hole[1] + 19.],
        LOW,
        deep,
    );
    let q = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(a, b)| mid + Vec2::new(a * hole[0], b * (hole[1] + 9.)));
    for k in 0..4 {
        let (p, r) = (q[k], q[(k + 1) % 4]);
        let d = (r - p).normalize();
        let n = ((r - p).length() / 5.) as usize;
        for i in 0..if s.near() { n } else { 0 } {
            let m = p.lerp(r, (i as f32 + 0.5) / n as f32);
            let out = Vec2::new(-d.y, d.x);
            s.light(
                tone(c, -56),
                point(m + 0.06 * out, deep),
                out,
                [3.3, 4.3],
                true,
            );
        }
    }
    s.block(
        [196, 190, 176],
        [mid.x, mid.y, 9., 13.],
        deep - 0.2,
        deep + 0.6,
    );
    s.block([86, 156, 166], [mid.x, mid.y, 7.6, 11.6], deep, deep + 0.64);
    for i in 0..8 {
        let p = mid
            + Vec2::new(
                if i % 2 == 0 { -10.5 } else { 10.5 },
                -18. + 12. * (i / 2) as f32,
            );
        bush(s, p, deep, if now { 7. } else { 4. } + odd(i), i);
    }
    // The dome with the big arch in front, and two minarets standing on the arch's shoulders.
    let z = -34.;
    s.block(c, [0., z - 2., 46., 26.], y - 1., y + 8.);
    s.block(tone(c, 4), [0., z - 2., 24., 24.], y + 7.9, y + 12.);
    let p = Vec2::new(0., z - 3.);
    s.post(
        tone(c, 5),
        p,
        &[(10.4, y + 11.9), (10.2, y + 14.5)],
        s.steps(24, 16, 8),
    );
    s.dome_on(tone(c, 12), [p.x, p.y], y + 14.4, 10., 9.6);
    for i in 0..if s.near() { 8 } else { 0 } {
        let a = TAU * (i as f32 + 0.5) / 8.;
        s.light(
            tone(c, -50),
            point(p + 10.36 * Vec2::from_angle(a), y + 12.2),
            Vec2::from_angle(a),
            [3., 2.],
            true,
        );
    }
    iwan(
        s,
        tone(c, 9),
        Vec2::new(0., z + 12.5),
        0.,
        [17., 15.],
        y,
        Some(SKY),
    );
    for k in [-1., 1.] {
        for i in 0..3 {
            let x = k * (11. + 4.6 * i as f32);
            s.light(
                tone(c, -54),
                Vec3::new(x, y, z + 11.06),
                Vec2::Y,
                [3.4, 5.8],
                true,
            );
        }
        let p = Vec2::new(7.2 * k, z + 11.);
        let n = s.steps(12, 9, 6);
        s.post(SKY, p, &[(1.4, y + 14.9), (1.2, y + 23.)], n);
        s.post(
            tone(c, 9),
            p,
            &[
                (1.8, y + 23.),
                (1.8, y + 24.),
                (1.1, y + 24.1),
                (1., y + 26.5),
                (0., y + 28.5),
            ],
            n,
        );
    }
    iwan(
        s,
        tone(c, 7),
        Vec2::new(0., 61.),
        0.,
        [14., 11.],
        y,
        Some(SKY),
    );
    s.block(tone(c, 1), [0., 57., 62., 8.], y - 1., y + 6.);
    for k in [-1., 1.] {
        // Two wind towers for the cellar. It's so you can be clever without going red.
        let p = Vec2::new(30. * k, 38.);
        s.block(tone(c, 6), [p.x, p.y, 4.6, 4.6], y - 1., y + 13.);
        for t in 0..4 {
            s.placed(p, 0.5 * PI * t as f32, |s| {
                for j in [-1., 1.] {
                    s.patch(
                        SHADE,
                        Vec3::new(j, y + 8., 2.35),
                        Vec2::Y,
                        [-0.5, 0.5],
                        [0., 4.],
                    );
                }
            });
        }
    }
    houses(s, 40, [80., 122.], half, y - 0.58);
    crowd(s, if now { 14 } else { 20 }, [0., 12., 26., 40.], deep);
    crowd(s, 8, [0., 73., 24., 8.], y - 0.58);
}

/// Omar Khayyam's tomb, at Nishapur. He did sums and stars and poems, so they've made him a tent that's all three. He said he'd like
/// blossom to fall on him, and it does.
pub(super) fn khayyam(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., |p| {
        let path = (p.x.abs() - 4.).min(p.length() - 17.);
        mix(
            dust(p),
            mix([112, 146, 78], [136, 162, 92], 0.5 + slow(p, 0.06)),
            ease(0., 2.5, path),
        )
    });
    let y = LOW + 3.;
    let white: Colour = [238, 236, 228];
    s.post(
        [206, 196, 178],
        Vec2::ZERO,
        &[(14., y - 1.), (14., y + 0.6)],
        s.steps(40, 24, 10),
    );
    let y = y + 0.6;
    s.post(
        SKY,
        Vec2::ZERO,
        &[(11.5, y - 0.1), (11.5, y + 0.05)],
        s.steps(40, 24, 10),
    );
    // Ten feet, and each one leans over to somebody else's head. They all meet at the top, and it makes a star.
    let n = 10;
    let steps = s.steps(8, 6, 3);
    let at = |a: f32, f: f32, k: f32| {
        let r = 9.5 * (1. - f).powf(0.62) + 2.1;
        point(r * Vec2::from_angle(a + k * 1.05 * f), y + 20.6 * f)
    };
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        for k in [-1., 1.] {
            for j in 0..steps {
                let (f, g) = (j as f32 / steps as f32, (j + 1) as f32 / steps as f32);
                s.beam(
                    tone(white, if k > 0. { 0 } else { -12 }),
                    at(a, f, k),
                    at(a, g, k),
                    1.25 - 0.55 * f,
                );
            }
        }
        // Blue writing in the gaps. It's poems. You have to look up to read them, and then you're looking at the sky, and that's the trick.
        if s.near() {
            let b = a + 0.5 * TAU / n as f32;
            for f in [0.42, 0.62] {
                let (p, q) = (at(b, f, 0.), at(b, f + 0.13, 0.));
                s.beam(
                    SKY,
                    0.97 * p + Vec3::Y * 0.03 * p.y,
                    0.97 * q + Vec3::Y * 0.03 * q.y,
                    0.9,
                );
            }
        }
    }
    s.post(
        white,
        Vec2::ZERO,
        &[(2.6, y + 20.2), (2.7, y + 21.2), (1., y + 21.4)],
        10,
    );
    s.block([156, 146, 136], [0., 0., 2., 1.1], y, y + 0.9);
    // Seven little pointy pools, like stars that fell over.
    for i in 0..7 {
        let a = TAU * (i as f32 + 0.5) / 14. - 0.5 * PI - 0.5 * PI;
        let p = 26. * Vec2::from_angle(a);
        if p.y > 2. {
            continue;
        }
        s.post([196, 196, 190], p, &[(3.4, y - 1.), (3.4, y + 0.3)], 5);
        s.post(SKY, p, &[(2.7, y), (2.7, y + 0.34)], 5);
        s.post(tone(white, -6), p, &[(0.9, y), (0., y + 3.)], 5);
    }
    for i in 0..s.steps(64, 44, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * (34. + 48. * odd(i));
        if p.x.abs() < 8. || !on(1.1 * p, half) {
            continue;
        }
        let h = if now {
            7. + 4. * odd(i)
        } else {
            3. + 2. * odd(i)
        };
        if i % 4 == 0 {
            // The blossom ones.
            s.post([116, 92, 72], p, &[(0.3, y - 1.), (0.2, y + 0.5 * h)], 5);
            s.boulder([242, 206, 214], p, y + 0.35 * h, 0.3 * h);
        } else {
            bush(s, p, y - 0.6, h, i);
        }
    }
    crowd(s, if now { 18 } else { 26 }, [0., 30., 7., 54.], y - 0.6);
    crowd(s, 6, [0., 9., 12., 5.], y);
}

/// Tepe Sialk, at Kashan. Somebody lived here, and then somebody lived on top of them, for three thousand years. Then somebody put a
/// million bricks on, to keep it all in.
pub(super) fn sialk(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 180.];
    let high = |p: Vec2| {
        let a = p.y.atan2(p.x);
        let r = p.length()
            / (1. + 0.08 * (2. * a + 1.).sin() + 0.04 * (5. * a).sin() + 0.025 * (13. * a).sin());
        let h = if now {
            9. * ease(104., 50., r) + 1.6 * slow(p, 0.1) * ease(104., 80., r)
        } else {
            7. * ease(104., 84., r)
        };
        LOW + 3. + h
    };
    ground(s, half, [120, 114], high, |p, _, steep| {
        let c = mix([208, 180, 140], [184, 152, 114], 0.5 + 0.9 * slow(p, 0.07));
        let c = mix(
            c,
            mix([142, 158, 92], dust(p), ease(0.1, 0.5, slow(p, 0.04))),
            ease(112., 132., p.length()),
        );
        mix(c, [156, 124, 94], ease(0.3, 1., steep))
    });
    let c: Colour = [196, 162, 122];
    let y = high(Vec2::ZERO);
    for (k, (w, h)) in [(62., 5.), (46., 5.), (30., 4.5)].into_iter().enumerate() {
        let lo = y - 3. + [0., 7.5, 12.3][k];
        let t = k as i32;
        if now {
            // The rain's had a go at it. It's three big steps that want to be one lump.
            s.taper(
                tone(c, 3 * t),
                [0., -4. + 1.5 * k as f32, w, 0.84 * w],
                lo - 1.,
                lo + h + [2.3, -0.4, -0.5][k],
                [0.9 * w, 0.74 * w],
            );
        } else {
            s.taper(
                tone(c, 4 * t),
                [0., -4., w, 0.84 * w],
                lo - 1.,
                lo + h + [2.5, -0.2, 0.][k],
                [0.96 * w, 0.8 * w],
            );
        }
    }
    let n = s.steps(26, 18, 7);
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let h = if now { 10. * f } else { 13.4 * f };
        s.block(
            tone(c, if now { 4 } else { 14 }),
            [
                0.,
                50. - 38. * f,
                if now { 5. } else { 7. },
                38. / n as f32 + 0.05,
            ],
            y - 3.,
            y + h + 0.6,
        );
    }
    let t = y + 13.8;
    if now {
        for i in 0..50 {
            let p = Vec2::from_angle(2.4 * i as f32) * (40. + 44. * odd(i));
            s.block(
                tone(c, (i as i32 * 7) % 21 - 12),
                [p.x, p.y, 1.6, 1.2],
                high(p) - 0.5,
                high(p) + 0.5,
            );
        }
        for (x, z) in [(-58., 34.), (56., 40.), (-64., -30.)] {
            let p = Vec2::new(x, z);
            rooms(s, tone(c, -8), [x, z, 18., 14.], high(p) - 0.5, 1.6);
        }
        bits(
            s,
            tone(c, -10),
            12,
            [0., 64., 60., 20.],
            high(Vec2::new(0., 64.)),
        );
        crowd(s, 7, [0., 128., 40., 14.], LOW + 3.);
    } else {
        s.block(tone(c, 18), [0., -6., 13., 9.], t - 1., t + 4.);
        s.light(SHADE, Vec3::new(0., t, -1.45), Vec2::Y, [2.6, 3.2], false);
        for i in 0..46 {
            let a = TAU * i as f32 / 46.;
            let p = Vec2::from_angle(a)
                * if i % 2 == 0 {
                    62. + 5. * odd(i)
                } else {
                    80. + 5. * odd(i)
                };
            if p.x.abs() < 9. && p.y > 0. {
                continue;
            }
            let c = tone(c, (i as i32 * 7) % 21 - 8);
            s.block(c, [p.x, p.y, 8., 7.], high(p) - 2., high(p) + 3.2);
            s.block(
                SHADE,
                [p.x + 1.5, p.y, 1.4, 1.4],
                high(p) + 3.1,
                high(p) + 3.3,
            );
        }
        crowd(s, 34, [0., 128., 90., 20.], LOW + 3.);
        crowd(s, 10, [0., 58., 40., 5.], high(Vec2::new(0., 58.)));
    }
    for i in 0..s.steps(44, 30, 9) {
        let p = Vec2::from_angle(2.4 * i as f32) * (134. + 22. * odd(i));
        if on(1.06 * p, half) {
            if i % 2 == 0 {
                palm(s, p, LOW + 3., 7. + 3. * odd(i))
            } else {
                bush(s, p, LOW + 3., 4. + 3. * odd(i), i)
            }
        }
    }
    bush(
        s,
        Vec2::new(-126., 50.),
        LOW + 3.,
        if now { 27. } else { 28. },
        1,
    );
}
