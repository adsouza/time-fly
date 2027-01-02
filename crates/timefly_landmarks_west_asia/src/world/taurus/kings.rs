//! A garden, a tower, a palace and a hotel for camels. Kings had too much money and nobody to tell them to go outside.
use super::*;

/// The garden at Fin. The water comes out of the ground all by itself, so they've made it walk about in blue ditches and do tricks.
pub(super) fn fin(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [145., 130.];
    flat(s, half, 3., |p| {
        let inside = ease(76., 75., p.x.abs()) * ease(74., 73., p.y.abs());
        mix(
            mix([216, 190, 148], [196, 166, 124], 0.5 + 0.8 * slow(p, 0.05)),
            mix([112, 148, 78], [136, 166, 88], 0.5 + 0.8 * slow(p, 0.09)),
            inside,
        )
    });
    let y = LOW + 3.;
    let c: Colour = [214, 180, 134];
    yard(s, c, [0., 0., 152., 148.], 2.2, [y - 1., y + 6.]);
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(75. * a, 73. * b);
        s.post(
            tone(c, 6),
            p,
            &[(4.6, y - 1.), (4., y + 9.)],
            s.steps(18, 12, 8),
        );
        s.dome_on(tone(c, 12), [p.x, p.y], y + 8.9, 3.9, 2.);
    }
    // The ditches. They're lined with blue tiles, so it's like the sky's been posted.
    let blue: Colour = [46, 172, 186];
    for (i, r) in [
        [0., 0., 146., 4.4],
        [-37., 0., 3., 140.],
        [37., 0., 3., 140.],
        [0., -44., 146., 2.6],
        [0., 44., 146., 2.6],
    ]
    .into_iter()
    .enumerate()
    {
        let up = 0.02 * i as f32;
        let (gl, gw) = if r[2] > r[3] { (0., 5.) } else { (5., 0.) };
        s.block(
            [226, 206, 170],
            [r[0], r[1], r[2] + gl, r[3] + gw],
            y - 0.5,
            y + 0.58 + up,
        );
        s.block(blue, r, y, y + 0.72 + up);
    }
    for i in 0..if s.near() { 46 } else { 0 } {
        let p = if i < 30 {
            Vec2::new(-72. + 5. * i as f32, 0.)
        } else {
            Vec2::new(
                if i % 2 == 0 { -37. } else { 37. },
                -64. + 16. * ((i - 30) / 2) as f32,
            )
        };
        if p.x.abs() > 13. {
            s.post(
                [236, 246, 248],
                p,
                &[(0.2, y + 0.7), (0.1, y + 1.7), (0.4, y + 1.8), (0., y + 2.)],
                5,
            );
        }
    }
    // The pavilion, in the middle. The water goes in one side and out the other, and doesn't even take its shoes off.
    s.block([232, 216, 184], [0., 0., 25., 21.], y - 0.5, y + 0.95);
    let lo = y + 0.95;
    s.block(tone(c, 10), [0., 0., 20., 17.], lo - 0.5, lo + 9.);
    s.block(tone(c, 16), [0., 0., 21., 18.], lo + 8.9, lo + 9.7);
    for (d, r, w) in [
        (Vec2::X, 10., 8.5),
        (-Vec2::X, 10., 8.5),
        (Vec2::Y, 8.5, 10.),
        (-Vec2::Y, 8.5, 10.),
    ] {
        let p = d * (r + 0.06);
        s.light([86, 62, 52], Vec3::new(p.x, lo, p.y), d, [5.6, 7.6], true);
        for k in [-1., 1.] {
            let q = p + d.perp() * k * (w - 2.3);
            s.light(
                tone(c, -44),
                Vec3::new(q.x, lo + 0.3, q.y),
                d,
                [2.4, 3.4],
                true,
            );
            s.light(
                tone(c, -44),
                Vec3::new(q.x, lo + 4.9, q.y),
                d,
                [2.4, 3.2],
                true,
            );
        }
    }
    s.post(
        tone(c, 8),
        Vec2::ZERO,
        &[(3.4, lo + 9.6), (3.4, lo + 11.6)],
        8,
    );
    s.dome_on(tone(c, 14), [0., 0.], lo + 11.5, 3.3, 1.9);
    s.block(blue, [0., 15., 20., 7.], y - 0.5, y + 0.8);
    s.block([226, 206, 170], [0., 15., 21.6, 8.6], y - 0.5, y + 0.74);
    // The way in, and it's the nicest bit of wall.
    s.block(tone(c, 4), [-76., 0., 15., 22.], y - 1., y + 8.);
    s.block(tone(c, 9), [-76., 0., 11., 11.], y + 7.9, y + 12.);
    for k in [-1., 1.] {
        s.light(
            SHADE,
            Vec3::new(-76. + 7.56 * k, y, 0.),
            Vec2::X * k,
            [4.4, 6.4],
            true,
        );
        s.light(
            tone(c, -40),
            Vec3::new(-76. + 5.56 * k, y + 8.6, 0.),
            Vec2::X * k,
            [5., 2.8],
            true,
        );
    }
    s.block(tone(c, 3), [20., 64., 64., 12.], y - 1., y + 5.);
    for i in 0..s.steps(7, 7, 0) {
        s.dome_on(tone(c, 9), [-7. + 9. * i as f32, 64.], y + 4.9, 3.2, 1.8);
    }
    // Cypresses, in lines. Some of them are four hundred. They stand up very straight for it.
    let grown = if now { 1. } else { 0.42 };
    for i in 0..68 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let u = -68. + 8.2 * ((i / 2) % 17) as f32;
        let p = if i < 34 {
            Vec2::new(u, 8.6 * side)
        } else {
            Vec2::new(u, 50. * side)
        };
        if p.x.abs() < 16. && i < 34
            || p.y > 45. && (p.x - 20.).abs() < 34.
            || (p.x.abs() - 37.).abs() < 4.
        {
            continue;
        }
        let h = (14. + 3. * odd(i)) * grown;
        s.post([116, 92, 72], p, &[(0.4, y - 0.4), (0.3, y + 0.2 * h)], 5);
        s.post(
            tone([48, 92, 58], (i as i32 * 5) % 15 - 7),
            p,
            &[
                (0.07 * h, y + 0.1 * h),
                (0.11 * h, y + 0.38 * h),
                (0., y + h),
            ],
            s.steps(8, 6, 5),
        );
    }
    for i in 0..s.steps(56, 36, 12) {
        let p = Vec2::new(
            -64. + 128. * odd(i),
            (16. + 22. * odd(i + 30)) * if i % 2 == 0 { -1. } else { 1. },
        );
        if (p.x.abs() - 37.).abs() > 6. && p.length() > 24. {
            bush(s, p, y - 0.1, 3.6 + 2. * odd(i + 3), i);
        }
    }
    homes(s, c, 50, half, y, |p| p.x.abs() < 86. && p.y.abs() < 84.);
    bush(s, Vec2::new(-92., 40.), y, 20., 2);
    crowd(s, if now { 30 } else { 16 }, [0., 5.6, 120., 3.], y + 0.58);
}

/// The Red Tower, in Alanya. It's got eight sides, so wherever the pirates come from there's one that's cross with them.
pub(super) fn red_tower(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 225.];
    let shore = |z: f32| 27. + 5. * (0.03 * z).sin() + 2.5 * (0.08 * z).sin();
    let high = |p: Vec2| {
        let d = shore(p.y) - p.x;
        LOW + 2.4 * ease(0., 4., d)
            + 58. * ease(42., 190., d)
            + 3. * slow(p, 0.06) * ease(44., 70., d)
    };
    ground(s, half, [124, 146], high, |p, _, steep| {
        let d = shore(p.y) - p.x;
        if d < 0. {
            return mix([96, 196, 194], [28, 106, 146], ease(0., -40., d));
        }
        mix(
            mix(
                [222, 204, 166],
                mix([122, 136, 82], [176, 156, 112], 0.5 + 0.9 * slow(p, 0.06)),
                ease(12., 46., d),
            ),
            [204, 180, 146],
            ease(0.5, 0.95, steep),
        )
    });
    let y = LOW + 2.4;
    let red: Colour = [192, 98, 70];
    let stone: Colour = [214, 196, 162];
    // Thirty-three metres. They ran out of big stones halfway so they did the top in bricks. Everybody likes the top best.
    s.post(stone, Vec2::ZERO, &[(16.6, y - 3.), (15.4, y + 12.)], 8);
    s.post(red, Vec2::ZERO, &[(15.4, y + 11.9), (15.1, y + 30.4)], 8);
    s.post(
        tone(red, 10),
        Vec2::ZERO,
        &[(15.5, y + 30.3), (15.5, y + 31.2)],
        8,
    );
    for side in 0..8 {
        let a = TAU * (side as f32 + 0.5) / 8.;
        s.placed(13.9 * Vec2::from_angle(a), a - 0.5 * PI, |s| {
            for k in 0..5 {
                s.block(
                    tone(red, 6),
                    [-4.8 + 2.4 * k as f32, 0., 1.5, 1.],
                    y + 31.1,
                    y + 33.,
                );
            }
            for (i, lo) in [5., 14., 19.5, 25.].into_iter().enumerate() {
                for u in [-3., 3.] {
                    let u = if i % 2 == 0 { u } else { 0.5 * u };
                    if s.near() {
                        s.patch(
                            SHADE,
                            Vec3::new(u, y + lo, 0.56),
                            Vec2::Y,
                            [-0.25, 0.25],
                            [0., 2.2],
                        );
                    }
                }
            }
            if side % 2 == 0 && s.near() {
                s.block(tone(red, -12), [0., 0.9, 2.6, 1.4], y + 26., y + 29.);
            }
        });
    }
    s.light(
        SHADE,
        Vec3::new(-15.5 * (PI / 8.).cos() - 0.9, y + 0.4, 0.),
        -Vec2::X,
        [2.6, 4.2],
        true,
    );
    // The wall. It goes up the hill, and then it keeps going, for four miles. It must have been somebody's job to walk round it.
    for (k, way) in [(0, Vec2::new(-1., -0.16)), (1, Vec2::new(-0.12, 1.))] {
        let n = if k == 0 { 15 } else { 12 };
        for i in 0..n {
            let q = way * (18. + 9. * i as f32);
            let q = if k == 1 {
                Vec2::new(shore(q.y) - 13., q.y)
            } else {
                q
            };
            if !on(1.03 * q, half) {
                continue;
            }
            let g = high(q);
            s.placed(q, way.to_angle(), |s| {
                s.block(
                    tone(stone, (i * 5) % 11 - 6),
                    [0., 0., 9.6, 2.],
                    g - 6.,
                    g + 7.,
                );
                for u in [-3.4, 0., 3.4] {
                    s.block(tone(stone, 5), [u, 0., 1.9, 1.9], g + 6.9, g + 8.2);
                }
            });
            if i % 5 == 4 {
                s.block(tone(stone, -7), [q.x, q.y, 7., 7.], g - 7., g + 11.);
            }
        }
    }
    sheds(s, stone, [shore(132.) - 15., 132.], y);
    // Houses up the hill, with pots on.
    for i in 0..70 {
        let q = Vec2::new(
            -28. - 15. * (i / 14) as f32 - 4. * odd(i),
            -138. + 20. * (i % 14) as f32 + 6. * odd(i + 20),
        );
        if !on(1.1 * q, half) || (q.y - 0.16 * q.x).abs() < 15. || q.y > 90. && q.x > -36. {
            continue;
        }
        let g = high(q);
        let h = 4.6 + 2. * odd(i + 4);
        s.block(
            tone([236, 224, 204], (i as i32 * 7) % 17 - 9),
            [q.x, q.y, 9., 8.],
            g - 6.,
            g + h,
        );
        s.ridged(
            tone([202, 102, 68], (i as i32 * 5) % 15 - 7),
            [q.x, q.y, 10.2, 9.],
            g + h - 0.1,
            2.2,
        );
        let p = q.x + 4.56;
        for u in [-2., 2.] {
            s.light(
                [102, 76, 60],
                Vec3::new(p, g + 1.6, q.y + u),
                Vec2::X,
                [1.3, 2.2],
                true,
            );
        }
    }
    for i in 0..if now { 7 } else { 9 } {
        let q = Vec2::new(54. + 46. * odd(i), -110. + 27. * i as f32);
        if on(1.04 * q, half) {
            dhow(s, q, 1.2 + 0.7 * odd(i), LOW + 0.1);
        }
    }
    for i in 0..s.steps(110, 70, 20) {
        let q = Vec2::new(-34. - 120. * odd(i), -170. + 340. * odd(i + 60));
        if on(1.1 * q, half) && (q.y - 0.16 * q.x).abs() > 9. {
            bush(s, q, high(q) - 0.3, 4. + 4. * odd(i + 1), i);
        }
    }
    crowd(s, if now { 24 } else { 14 }, [4., -38., 22., 34.], y);
}

/// The shipyard. It's five caves that somebody built on purpose. The ships went in backwards so they could come out quick.
fn sheds(s: &mut Site, stone: Colour, [x, z]: [f32; 2], y: f32) {
    for i in 0..6 {
        s.block(
            tone(stone, 3 * (i % 2)),
            [x, z - 27.5 + 11. * i as f32, 40., 2.4],
            y - 4.,
            y + 7.4,
        );
    }
    for i in 0..5 {
        let u = z - 22. + 11. * i as f32;
        s.block([42, 84, 96], [x + 2., u, 38., 8.8], y - 4., y - 1.6);
        s.block([62, 54, 52], [x - 15., u, 6., 8.8], y - 4., y + 7.3);
        let n = s.steps(8, 6, 4);
        for k in 0..n {
            let at = |k: usize| {
                let t = 2. * k as f32 / n as f32 - 1.;
                (4.34 * t, y + 3.6 + 3.6 * (1. - t.abs().powf(1.7)).max(0.))
            };
            let ((a, p), (b, q)) = (at(k), at(k + 1));
            s.block(
                tone(stone, -6),
                [x, u + 0.5 * (a + b), 39.4, b - a + 0.04],
                p.min(q),
                y + 8.2,
            );
        }
    }
    s.block(tone(stone, 6), [x, z, 40.4, 58.], y + 8.1, y + 9.2);
}

/// Ishak Pasha's palace. It's on a rock looking at Mount Ararat. It took ninety-nine years, so the man who ordered it never got to sit down in it.
pub(super) fn ishak(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let high = |p: Vec2| {
        let q = Vec2::new((p.x - 8.).abs() - 66., p.y.abs() - 30.);
        let off = q.max(Vec2::ZERO).length();
        let east = ease(60., 78., p.x);
        LOW + 32. - 24. * ease(1., 30., off) * (1. - east)
            + 12. * east * ease(78., 130., p.x)
            + 2.5 * slow(p, 0.06) * ease(6., 26., off)
    };
    ground(s, half, [124, 110], high, |p, _, steep| {
        mix(
            mix([188, 166, 124], [156, 150, 102], 0.5 + 0.9 * slow(p, 0.05)),
            [172, 142, 112],
            ease(0.4, 0.85, steep),
        )
    });
    let y = LOW + 32.;
    let c: Colour = [212, 176, 126];
    let roof: Colour = [150, 142, 136];
    s.block(tone(c, -6), [0., 0., 117., 51.], y - 11., y + 0.62);
    let y = y + 0.62;
    yard(s, c, [0., 0., 115., 50.], 1.6, [y - 2., y + 7.]);
    // The front door. It's got so many carvings that the door's gone shy.
    s.block(tone(c, 10), [57.5, 0., 4., 13.], y - 9., y + 12.);
    s.light(
        tone(c, -24),
        Vec3::new(59.56, y - 0.6, 0.),
        Vec2::X,
        [6.6, 9.6],
        true,
    );
    s.light(
        SHADE,
        Vec3::new(59.64, y - 0.6, 0.),
        Vec2::X,
        [3.4, 5.],
        true,
    );
    for k in [-1., 1.] {
        s.post(
            tone(c, 14),
            Vec2::new(59.4, 4.9 * k),
            &[(0.5, y - 1.), (0.42, y + 9.6)],
            8,
        );
        s.block(tone(c, -3), [24., 21. * k, 62., 7.], y - 1., y + 5.);
        s.block(roof, [24., 21. * k, 63., 7.6], y + 4.9, y + 5.5);
        arches(
            s,
            [92, 72, 60],
            [Vec2::new(-4., 17.5 * k), Vec2::new(54., 17.5 * k)],
            -Vec2::Y * k,
            8,
            y,
            [2.8, 3.8],
        );
    }
    // Another door, and another yard. By now you've forgotten what you came for.
    s.block(tone(c, 6), [20., 0., 3., 40.], y - 1., y + 7.6);
    s.light(SHADE, Vec3::new(21.56, y, 0.), Vec2::X, [3.6, 5.6], true);
    s.light(SHADE, Vec3::new(18.44, y, 0.), -Vec2::X, [3.6, 5.6], true);
    // The mosque. It's got a dome and a stripy tower, like a stick of rock.
    s.block(tone(c, 4), [-12., -14., 22., 20.], y - 9., y + 11.);
    s.block(tone(c, 12), [-12., -14., 23., 21.], y + 10.9, y + 11.7);
    let p = Vec2::new(-12., -14.);
    s.post(
        tone(c, 6),
        p,
        &[(7.2, y + 11.6), (7.2, y + 15.4)],
        s.steps(24, 16, 8),
    );
    for i in 0..if s.near() { 12 } else { 0 } {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 12.);
        let q = p + 7.24 * d;
        s.light(SHADE, Vec3::new(q.x, y + 12.4, q.y), d, [1., 2.], true);
    }
    s.dome_on(tone(c, 14), [p.x, p.y], y + 15.3, 7.2, 5.6);
    s.post([226, 190, 92], p, &[(0.16, y + 20.7), (0., y + 23.)], 5);
    let m = Vec2::new(2., -22.6);
    let n = s.steps(14, 10, 8);
    s.block(c, [m.x, m.y, 5.2, 5.2], y - 9., y + 12.);
    for i in 0..13 {
        let (a, b) = (y + 11.9 + 1.5 * i as f32, y + 13.45 + 1.5 * i as f32);
        s.post(
            if i % 2 == 0 {
                [232, 204, 158]
            } else {
                [172, 96, 72]
            },
            m,
            &[(1.8, a), (1.79, b)],
            n,
        );
    }
    s.post(
        tone(c, 12),
        m,
        &[(1.8, y + 31.2), (2.8, y + 32.4), (2.8, y + 33.4)],
        n,
    );
    s.post(c, m, &[(1.4, y + 33.3), (1.35, y + 37.)], n);
    s.post(roof, m, &[(1.8, y + 36.9), (0., y + 41.5)], n);
    // His own little house for afterwards. It's got a pointed hat.
    let t = Vec2::new(2., 1.);
    s.post(tone(c, 9), t, &[(2.9, y - 0.4), (2.9, y + 4.8)], 8);
    s.post(tone(c, -10), t, &[(3.3, y + 4.7), (0., y + 8.6)], 8);
    // The part where they all lived. There's hot air in the walls, so they'd got radiators before anybody.
    for (i, r) in [
        [-42., 16., 30., 15.],
        [-42., -16., 30., 15.],
        [-52., 0., 9., 18.],
        [-14., 17., 24., 14.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * i as i32 - 5), r, y - 9., y + 9.);
        s.block(
            roof,
            [r[0], r[1], r[2] + 0.8, r[3] + 0.8],
            y + 8.9 + 0.13 * i as f32,
            y + 9.6 + 0.13 * i as f32,
        );
    }
    for k in [-1., 1.] {
        arches(
            s,
            [82, 64, 56],
            [Vec2::new(-56., 25. * k), Vec2::new(-28., 25. * k)],
            Vec2::Y * k,
            7,
            y + 3.6,
            [1.5, 3.],
        );
        arches(
            s,
            [82, 64, 56],
            [Vec2::new(-56., 25. * k), Vec2::new(-28., 25. * k)],
            Vec2::Y * k,
            7,
            y - 3.,
            [1.3, 2.],
        );
    }
    arches(
        s,
        [82, 64, 56],
        [Vec2::new(-57.5, -20.), Vec2::new(-57.5, 20.)],
        -Vec2::X,
        9,
        y + 3.6,
        [1.6, 3.2],
    );
    for i in 0..if s.near() { 8 } else { 0 } {
        s.rod(
            [112, 82, 62],
            Vec3::new(-57.4, y + 2.4, -18. + 5.2 * i as f32),
            Vec3::new(-60., y + 2.9, -18. + 5.2 * i as f32),
            0.22,
        );
    }
    if now {
        // It's got a glass roof on some of it. It's a bit like a greenhouse for a palace.
        s.block([176, 206, 216], [-36., 0., 20., 16.], y + 7.6, y + 8.2);
        for i in 0..4 {
            s.block(
                [142, 152, 160],
                [-45. + 6. * i as f32, 0., 0.3, 16.2],
                y - 0.2,
                y + 8.4,
            );
        }
    } else {
        s.ridged(roof, [-36., 0., 21., 17.], y + 7., 3.2);
        s.block(c, [-36., 0., 20., 16.], y - 1., y + 7.1);
        for i in 0..8 {
            let q = Vec2::new(72. + 6. * i as f32, -12. + 20. * odd(i));
            beast(
                s,
                Beast {
                    coat: [[126, 86, 62], [72, 60, 56]][i % 2],
                    size: [1.9, 1.5, 0.6],
                    horns: 0.,
                },
                q,
                3. * odd(i),
                high(q),
            );
        }
    }
    for i in 0..s.steps(46, 30, 10) {
        let q = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.58 + 0.18 * odd(i));
        s.boulder(
            tone([172, 146, 118], (i as i32 * 7) % 19 - 9),
            q,
            high(q) - 0.6,
            1.4 + 2. * odd(i + 2),
        );
    }
    for i in 0..12 {
        let q = Vec2::new(-100. + 14. * i as f32, 74. + 16. * odd(i));
        beast(
            s,
            if i % 4 == 0 { GOAT } else { SHEEP },
            q,
            6. * odd(i),
            high(q),
        );
    }
    crowd(s, if now { 20 } else { 26 }, [38., 0., 28., 26.], y);
    crowd(s, 8, [8., 2., 16., 20.], y);
}

/// Sultan Han. It was a hotel for camels. They got a room each and the first three days were free.
pub(super) fn han(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [145., 120.];
    flat(s, half, 3., |p| {
        let lawn = if now {
            ease(33., 38., p.y.abs()) * ease(70., 60., p.x)
        } else {
            0.
        };
        mix(steppe(p), [118, 154, 88], lawn)
    });
    let y = LOW + 3.;
    let c: Colour = [212, 192, 156];
    // The open half, for summer, and the shut half, for when the camels' noses are cold.
    s.block(tone(c, 8), [28., 0., 62., 50.], y - 1., y + 0.62);
    let y = y + 0.62;
    yard(s, c, [28., 0., 62., 50.], 2.2, [y - 1.6, y + 8.]);
    s.block(c, [-30., 0., 55., 36.], y - 1.6, y + 8.4);
    s.block(tone(c, 6), [-30., 0., 55., 8.6], y + 8.3, y + 11.4);
    for k in [-1., 1.] {
        for i in 0..2 {
            s.ridged(
                tone(c, -4 - 5 * i),
                [-30., k * (8.6 + 8.6 * i as f32), 54., 8.4],
                y + 8.3,
                1.1,
            );
        }
    }
    s.ridged(tone(c, 2), [-30., 0., 55.4, 9.], y + 11.3, 1.4);
    let p = Vec2::new(-28., 0.);
    s.block(tone(c, 9), [p.x, p.y, 8.4, 8.4], y + 11.2, y + 14.);
    s.post(tone(c, 6), p, &[(4., y + 13.9), (4., y + 16.4)], 8);
    s.post(tone(c, -6), p, &[(4.5, y + 16.3), (0., y + 21.)], 8);
    for i in 0..8 {
        let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        let q = p + 3.76 * d;
        s.light(SHADE, Vec3::new(q.x, y + 14.3, q.y), d, [1., 1.7], true);
    }
    // Lumps all along the outside, and no two the same. I think the builder got bored.
    for (i, (x, z)) in [
        (-57., -18.),
        (-38., -19.),
        (-20., -19.),
        (-57., 18.),
        (-38., 19.),
        (-20., 19.),
        (-58., 0.),
        (12., -26.),
        (34., -26.),
        (12., 26.),
        (34., 26.),
        (58., -25.),
        (58., 25.),
    ]
    .into_iter()
    .enumerate()
    {
        let q = Vec2::new(x, z);
        let r = if x == 58. { 4.2 } else { 2.9 };
        let n = [8, s.steps(14, 10, 8), 4, 6][i % 4];
        s.post(
            tone(c, (i as i32 * 5) % 13 - 5),
            q,
            &[(r, y - 1.6), (0.94 * r, y + 9.4)],
            n,
        );
    }
    // The door's marble. It's thirteen metres, for a camel, and a camel's two.
    let m: Colour = [234, 228, 216];
    s.block(m, [59.6, 0., 4.4, 12.], y - 1.6, y + 13.);
    for (w, h, t, c) in [
        (8.8, 11.6, 0.06, tone(m, -22)),
        (7.2, 10., 0.12, tone(m, -6)),
        (5.8, 8.8, 0.18, tone(m, -40)),
        (3.4, 4.6, 0.24, SHADE),
    ] {
        s.light(c, Vec3::new(61.8 + t, y - 0.6, 0.), Vec2::X, [w, h], true);
    }
    s.light(SHADE, Vec3::new(57.34, y, 0.), -Vec2::X, [3.4, 4.6], true);
    s.block(m, [-2., 0., 2.6, 10.4], y - 1., y + 11.6);
    s.light(
        tone(m, -34),
        Vec3::new(-0.64, y, 0.),
        Vec2::X,
        [6., 9.],
        true,
    );
    s.light(SHADE, Vec3::new(-0.56, y, 0.), Vec2::X, [3., 4.4], true);
    // Arches down one side for parking, and doors down the other for people.
    s.block(tone(c, 4), [28., 19., 54., 9.6], y - 1., y + 7.);
    s.block(tone(c, 2), [28., -19.4, 54., 8.8], y - 1., y + 6.6);
    arches(
        s,
        [102, 84, 72],
        [Vec2::new(3., 14.2), Vec2::new(54., 14.2)],
        -Vec2::Y,
        10,
        y,
        [3.8, 5.6],
    );
    arches(
        s,
        [102, 84, 72],
        [Vec2::new(3., -15.), Vec2::new(54., -15.)],
        Vec2::Y,
        9,
        y,
        [1.5, 2.8],
    );
    // A little mosque on legs, in the middle. The camels could walk about underneath it if they said sorry.
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(m, [28. + 2.9 * a, 2.9 * b, 2., 2.], y - 0.2, y + 3.9);
    }
    s.block(tone(m, -8), [28., 0., 8., 8.], y + 3.2, y + 4.4);
    s.block(tone(m, -2), [28., 0., 7.4, 7.4], y + 4.3, y + 8.6);
    s.taper(tone(c, 3), [28., 0., 8.2, 8.2], y + 8.5, y + 9.8, [3., 3.]);
    for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let q = Vec2::new(28., 0.) + 3.76 * d;
        s.light(SHADE, Vec3::new(q.x, y + 5.2, q.y), d, [1.3, 2.3], true);
    }
    for k in [-1., 1.] {
        for i in 0..7 {
            let h = y + 0.6 * (i + 1) as f32;
            s.block(
                tone(m, -12),
                [32.4, k * (4.6 - 0.62 * i as f32), 1.2, 0.66],
                h - 0.7,
                h,
            );
        }
    }
    let y = y - 0.62;
    if now {
        // They sell carpets across the road, so there's carpets.
        for i in 0..6 {
            let q = Vec2::new(78., -22. + 9. * i as f32);
            s.block(
                [[176, 46, 52], [42, 72, 126], [196, 122, 52]][i % 3],
                [q.x, q.y, 4.4, 6.6],
                y - 0.3,
                y + 0.62,
            );
            s.block([232, 212, 172], [q.x, q.y, 2.4, 4.4], y, y + 0.72);
        }
        for i in 0..s.steps(30, 22, 10) {
            let q = Vec2::new(
                -64. + 120. * odd(i),
                (40. + 14. * odd(i + 9)) * if i % 2 == 0 { -1. } else { 1. },
            );
            bush(s, q, y - 0.1, 6. + 3. * odd(i + 3), i);
        }
    } else {
        for i in 0..13 {
            let q = Vec2::new(70. + 3.6 * i as f32, 3. * (0.6 * i as f32).sin());
            camel(s, q, PI, y);
        }
        for i in 0..5 {
            camel(
                s,
                Vec2::new(12. + 8. * i as f32, -9. + 2. * odd(i)),
                6. * odd(i),
                y + 0.62,
            );
        }
    }
    homes(
        s,
        [216, 192, 154],
        if now { 60 } else { 34 },
        half,
        y,
        |p| p.x.abs() < 74. && p.y.abs() < 58. || p.x > 60. && p.y.abs() < 24.,
    );
    crowd(s, 20, [30., -8., 44., 11.], y + 0.62);
    crowd(s, 10, [72., 8., 12., 16.], y);
}
