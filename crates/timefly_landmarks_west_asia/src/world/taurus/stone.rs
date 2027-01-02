//! Rocks, mostly. Some of them have been moved about by people.
use super::*;

/// Karain. It's a cave, and people were in it for such a long time that nobody can say the number without coughing.
pub(super) fn karain(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 150.];
    let high = |p: Vec2| {
        let z = p.y + 7. * (0.045 * p.x).sin();
        let way = 1. - ease(13., 10., p.x.abs()) * ease(-52., -46., p.y);
        LOW + 5.
            + 30. * ease(34., -26., z)
            + 26. * ease(-30., -40., z) * way
            + 30. * ease(-40., -110., z)
            + 3. * slow(p, 0.08) * ease(50., 20., z)
    };
    ground(s, half, [110, 110], high, |p, _, steep| {
        mix(
            mix([112, 128, 80], [168, 152, 112], 0.5 + 0.9 * slow(p, 0.06)),
            mix(
                [206, 200, 188],
                [226, 176, 132],
                0.5 + 0.5 * (0.11 * p.x).sin(),
            ),
            ease(0.45, 0.95, steep),
        )
    });
    let rock: Colour = [204, 196, 182];
    // The front of the hill, with the door in. Nobody made the door. It was like that.
    let g = high(Vec2::new(0., -18.));
    s.block([46, 38, 36], [0., -44., 26., 3.], g - 6., g + 15.);
    s.block([150, 124, 98], [0., -31., 24., 27.], g - 12., g + 0.7);
    s.taper(
        tone(rock, -12),
        [0., -35., 25., 18.],
        g + 11.6,
        g + 19.,
        [20., 11.],
    );
    for (i, [x, z, up, r]) in [
        [-14., -25., -2., 5.5],
        [-15.5, -29., 6., 6.5],
        [-12., -28., 13., 5.5],
        [-5., -27., 15.4, 5.6],
        [3.5, -28., 16., 6.],
        [11., -28., 13.4, 5.8],
        [15., -29., 6.4, 6.4],
        [14.5, -24., -2., 5.2],
        [-22., -31., 2., 7.5],
        [22., -31., 3., 7.8],
        [0., -34., 20., 8.],
    ]
    .into_iter()
    .enumerate()
    {
        let c = mix(rock, [222, 182, 142], 0.6 * odd(i));
        s.boulder(c, Vec2::new(x, z), g + up, r);
    }
    for i in 0..s.steps(11, 8, 4) {
        let x = -7.5 + 1.5 * i as f32;
        s.post(
            tone(rock, (i as i32 * 5) % 17 - 12),
            Vec2::new(x, -27.5 + 2. * odd(i)),
            &[(0., g + 7.4 + 3.4 * odd(i + 4)), (0.75, g + 12.6)],
            6,
        );
    }
    let y = g + 0.7;
    if now {
        // Stairs, and a gate, and a lady with a torch. Before, you just had to be told.
        for i in 0..26 {
            let z = -15.4 + 2.1 * i as f32;
            let q = Vec2::new(5. * (0.12 * z).sin(), z);
            let h = high(q) + 0.6;
            s.block([186, 176, 158], [q.x, q.y, 3., 2.2], h - 3., h);
        }
        for i in 0..13 {
            let x = -9. + 1.5 * i as f32;
            s.block([92, 96, 102], [x, -17.4, 0.12, 0.12], y - 0.2, y + 2.3);
        }
        s.block([92, 96, 102], [0., -17.4, 18.2, 0.14], y + 2.2, y + 2.4);
        crowd(s, 8, [0., -22., 12., 7.], y);
        s.block(
            [222, 206, 178],
            [34., 62., 16., 10.],
            high(Vec2::new(34., 62.)) - 4.,
            high(Vec2::new(34., 62.)) + 4.,
        );
        s.ridged(
            [186, 96, 68],
            [34., 62., 18., 12.],
            high(Vec2::new(34., 62.)) + 3.9,
            2.8,
        );
        crowd(s, 8, [12., 66., 20., 10.], high(Vec2::new(12., 66.)));
    } else {
        // A fire, and the people it belongs to. They've got dinner, and dinner's got horns.
        s.post(
            [92, 84, 80],
            Vec2::new(0., -21.),
            &[(1.3, y - 0.3), (1., y + 0.25)],
            8,
        );
        for (r, h, c) in [(0.85, 1.9, [242, 122, 42]), (0.5, 1.5, [252, 206, 82])] {
            s.post(c, Vec2::new(0., -21.), &[(r, y + 0.2), (0., y + h)], 6);
        }
        crowd(s, 12, [0., -21., 15., 8.], y);
        for i in 0..7 {
            let q = Vec2::new(-50. + 15. * i as f32, 56. + 20. * odd(i));
            beast(
                s,
                Beast {
                    coat: [172, 128, 82],
                    size: [1.3, 0.95, 0.45],
                    horns: 0.7,
                },
                q,
                0.4 + odd(i),
                high(q),
            );
        }
        for i in 0..5 {
            let q = Vec2::new(-30. + 8. * i as f32, 32. + 6. * odd(i));
            s.rod(
                [132, 102, 72],
                Vec3::new(q.x, high(q), q.y),
                Vec3::new(q.x + 0.5, high(q) + 2.1, q.y),
                0.05,
            );
        }
        crowd(s, 6, [-16., 36., 34., 8.], high(Vec2::new(-16., 36.)));
    }
    for i in 0..s.steps(190, 120, 34) {
        let q = Vec2::from_angle(2.4 * i as f32) * 117. * (i as f32 / 190.).sqrt();
        let mouth = q.x.abs() < 46. && q.y > -50. && q.y < 30.
            || now && (q - Vec2::new(28., 64.)).length() < 22.;
        if !mouth {
            bush(s, q, high(q) - 0.3, 3.4 + 3.4 * odd(i), i);
        }
    }
    let t = Vec2::new(0., -112.);
    bush(s, t, high(t) - 0.2, 12., 1);
}

/// Termessos. Alexander the Great came to have a go at it and then he went round. It's the only time anybody's been beaten by stairs.
pub(super) fn termessos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 170.];
    let high = |p: Vec2| {
        let r = p.length();
        let bowl = if p.y < 4. {
            ease(14., 36., r)
        } else {
            ease(14., 36., p.x.abs()) * ease(26., 4., p.y)
        };
        LOW + 46. + 15. * bowl + 20. * ease(-52., -110., p.y) - 40. * ease(34., 92., p.y)
            + 3. * slow(p, 0.06) * ease(44., 66., r)
    };
    ground(s, half, [124, 124], high, |p, _, steep| {
        mix(
            mix([120, 132, 84], [170, 160, 126], 0.5 + 0.9 * slow(p, 0.06)),
            mix(
                [198, 196, 190],
                [222, 196, 164],
                0.5 + 0.5 * (0.09 * p.x).sin(),
            ),
            ease(0.45, 0.95, steep),
        )
    });
    let c: Colour = [208, 202, 190];
    let y = LOW + 46.;
    s.block(tone(c, -6), [0., 4., 30., 20.], y - 3., y + 0.62);
    // The seats. Four thousand people, and all of them can see the stage and the sea and each other's sandwiches.
    let rows = s.steps(24, 12, 6);
    let deep = 21. / rows as f32;
    for k in 0..rows {
        let r = 15. + deep * (k as f32 + 0.5);
        let top = y + 0.9 + 15. * (k + 1) as f32 / rows as f32;
        let n = s.steps(22, 16, 10);
        for i in 0..n {
            let a = PI + PI * (i as f32 + 0.5) / n as f32;
            if now && (i * 7 + k * 11) % 31 == 0 {
                continue;
            }
            let wide = PI * (r + 0.5 * deep) / n as f32;
            let c = tone(
                c,
                ((i * 5 + k * 3) % 11) as i32 - 6 - if i % 5 == 0 { 16 } else { 0 },
            );
            s.placed(r * Vec2::from_angle(a), a - 0.5 * PI, |s| {
                s.block(c, [0., 0., wide + 0.05, deep + 0.04], top - 4., top)
            });
        }
    }
    // The stage had a wall behind it with doors in, so you could come in cross and go out crosser.
    for (i, x) in [-14., -7., 0., 7., 14.].into_iter().enumerate() {
        let h = if now { [5.4, 6.2, 3., 6., 4.6][i] } else { 9. };
        s.block(tone(c, 3 * i as i32 - 4), [x, 16., 4.6, 1.8], y - 4., y + h);
    }
    if now {
        s.block(tone(c, 7), [-10.5, 16., 3., 1.8], y + 4.2, y + 5.4);
        s.block(tone(c, 7), [10.5, 16., 3., 1.8], y + 3.6, y + 4.6);
        bits(s, c, 90, [0., 9., 36., 16.], y);
        bits(s, c, 130, [-60., 40., 90., 60.], y - 1.);
    } else {
        s.block(tone(c, 7), [0., 16., 33., 2.2], y + 5.6, y + 10.2);
        for i in 0..10 {
            s.post(
                tone(c, 14),
                Vec2::new(-15. + 3.33 * i as f32, 13.4),
                &[(0.42, y + 0.5), (0.36, y + 6.)],
                s.steps(10, 7, 4),
            );
        }
        s.block(tone(c, 11), [0., 13.6, 33., 1.4], y + 5.9, y + 6.9);
    }
    // Other buildings. They had a god's house, and a gym, and some very big cupboards in the ground for water.
    for (i, (q, [l, w])) in [
        (Vec2::new(-74., 4.), [26., 16.]),
        (Vec2::new(-66., 42.), [17., 11.]),
        (Vec2::new(70., 2.), [15., 22.]),
        (Vec2::new(-92., -34.), [14., 10.]),
    ]
    .into_iter()
    .enumerate()
    {
        let g = high(q) + 1.;
        let c = tone(c, 4 * i as i32 - 6);
        s.block(c, [q.x, q.y, l, w], g - 7., g + 0.62);
        if now {
            yard(
                s,
                c,
                [q.x, q.y, l - 4., w - 4.],
                1.2,
                [g, g + 3.6 + 0.5 * i as f32],
            );
            s.block(tone(c, 9), [q.x - 0.5 * l + 2., q.y, 1.6, 4.], g, g + 8.5);
            bits(s, c, 26, [q.x, q.y, l + 14., w + 14.], g - 0.5);
        } else {
            s.block(c, [q.x, q.y, l - 7., w - 6.], g, g + 7.);
            for k in 0..14 {
                let (u, v) = (-0.5 + (k % 7) as f32 / 6., if k < 7 { -0.5 } else { 0.5 });
                s.post(
                    tone(c, 12),
                    q + Vec2::new(u * (l - 2.4), v * (w - 2.4)),
                    &[(0.5, g + 0.5), (0.42, g + 7.)],
                    s.steps(9, 6, 4),
                );
            }
            s.ridged([196, 110, 80], [q.x, q.y, l, w], g + 6.9, 0.26 * w);
        }
    }
    // The dead people are all in big stone boxes, and the boxes have all slid down the hill. It looks like somebody's moving house.
    for i in 0..s.steps(34, 24, 8) {
        let q = Vec2::new(-90. + 180. * odd(i), -58. - 40. * odd(i + 30));
        let g = high(q);
        s.placed(q, if now { 3. * odd(i + 5) } else { 0. }, |s| {
            s.block(
                tone(c, (i as i32 * 5) % 15 - 9),
                [0., 0., 2.6, 1.3],
                g - 1.4,
                g + 1.5,
            );
            if !now || i % 3 == 0 {
                s.ridged(tone(c, 4), [0., 0., 2.9, 1.6], g + 1.45, 0.8);
            }
        });
    }
    for i in 0..s.steps(210, 130, 36) {
        let q = Vec2::from_angle(2.4 * i as f32) * 132. * (i as f32 / 210.).sqrt();
        let busy = q.length() < 46.
            || [(-74., 4.), (-66., 42.), (70., 2.), (-92., -34.)]
                .iter()
                .any(|&(x, z)| (q - Vec2::new(x, z)).length() < 20.);
        if !busy && (now || i % 3 == 0) {
            bush(s, q, high(q) - 0.3, 5. + 4. * odd(i), i);
        }
    }
    let t = Vec2::new(0., -124.);
    bush(s, t, high(t) - 0.2, 14., 2);
    crowd(s, if now { 12 } else { 44 }, [0., 4., 24., 14.], y + 0.62);
}

/// Harran. The houses are beehives, except with people. There's a hole in the top of each one, so I've been in nearly all of them.
pub(super) fn harran(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 200.];
    flat(s, half, 3., |p| {
        mix([206, 168, 122], [182, 142, 98], 0.5 + 0.9 * slow(p, 0.04))
    });
    let y = LOW + 3.;
    let c: Colour = [212, 182, 138];
    // The Great Mosque. It's a hundred and seven metres one way and a hundred and four the other. So it's nearly a square. Nobody mentioned it.
    let (l, w, z) = (107., 104., -52.);
    s.block(tone(c, 8), [0., z, l, w], y - 1., y + 0.62);
    let y = y + 0.62;
    let m = Vec2::new(12., z - 46.);
    if now {
        for r in [
            [0., z - 51., l, 1.8],
            [-52.6, z, 1.8, w],
            [52.6, z, 1.8, w],
            [0., z + 51., l, 1.8],
        ] {
            s.broken(tone(c, (r[0] * 0.1) as i32), r, y - 0.2, 1.7);
        }
        // One bit of wall with a big arch. It's the bit in everybody's photographs.
        for k in [-1., 1.] {
            s.block(tone(c, 6), [45.5, z + 6.2 * k, 2.4, 5.4], y - 1., y + 12.);
        }
        let n = s.steps(10, 8, 4);
        for i in 0..n {
            let at = |i: usize| {
                let t = 2. * i as f32 / n as f32 - 1.;
                (3.55 * t, y + 7. + 3.4 * (1. - t * t).max(0.).sqrt())
            };
            let ((a, u), (b, v)) = (at(i), at(i + 1));
            s.block(
                tone(c, 10),
                [45.5, z + 0.5 * (a + b), 2.4, b - a + 0.04],
                u.min(v),
                y + 12.6,
            );
        }
        for i in 0..s.steps(36, 24, 8) {
            let q = Vec2::new(-44. + 11. * (i % 9) as f32, z + 12. + 9. * (i / 9) as f32);
            s.post(
                tone(c, (i as i32 * 7) % 13 - 4),
                q,
                &[(0.9, y - 0.2), (0.8, y + 0.7 + 1.8 * odd(i))],
                8,
            );
        }
        bits(s, c, 140, [0., z + 10., 96., 84.], y);
    } else {
        yard(s, c, [0., z, l, w], 1.8, [y - 1.6, y + 9.]);
        s.block(tone(c, 5), [0., z + 34., l - 4., 33.], y, y + 9.5);
        for k in 0..4 {
            s.ridged(
                [176, 132, 92],
                [0., z + 21.8 + 8.2 * k as f32, l - 3., 8.4],
                y + 9.4,
                2.8,
            );
        }
        arches(
            s,
            [92, 70, 58],
            [Vec2::new(-50., z + 17.4), Vec2::new(50., z + 17.4)],
            -Vec2::Y,
            19,
            y,
            [3.6, 6.],
        );
        s.post(
            [92, 162, 176],
            Vec2::new(0., z - 14.),
            &[(5., y - 0.2), (5., y + 0.66)],
            8,
        );
        s.post(
            tone(c, 14),
            Vec2::new(0., z - 14.),
            &[(5.7, y - 0.2), (5.7, y + 0.6)],
            8,
        );
        crowd(s, 44, [0., z - 12., 84., 50.], y);
    }
    // The tower. It's thirty-three metres, and people looked at stars off it. They measured the Moon. I think they used their thumb.
    s.block(tone(c, -4), [m.x, m.y, 7., 7.], y - 1.6, y + 12.);
    s.block([186, 122, 86], [m.x, m.y, 6.4, 6.4], y + 11.9, y + 33.3);
    for k in [-1., 1.] {
        for lo in [4., 14., 23.] {
            s.light(
                SHADE,
                Vec3::new(m.x, y + lo, m.y + 3.56 * k),
                Vec2::Y * k,
                [1.2, 2.6],
                true,
            );
            s.light(
                SHADE,
                Vec3::new(m.x + 3.56 * k, y + lo, m.y),
                Vec2::X * k,
                [1.2, 2.6],
                true,
            );
        }
    }
    if !now {
        s.block(tone(c, 9), [m.x, m.y, 7.6, 7.6], y + 32.4, y + 33.4);
        s.dome_on(tone(c, 4), [m.x, m.y], y + 33.3, 2.8, 2.9);
    }
    let y = y - 0.62;
    if !now {
        homes(s, c, 110, half, y, |p| {
            (p.y - z).abs() < 62. && p.x.abs() < 64.
        });
        for i in 0..7 {
            camel(
                s,
                Vec2::new(-60. + 11. * i as f32, 24. + 2. * odd(i)),
                0.1,
                y,
            );
        }
        return;
    }
    // The beehives. Each one's a room, so a big house is a whole lot of them holding hands.
    for (k, q) in [
        Vec2::new(-74., 58.),
        Vec2::new(-26., 76.),
        Vec2::new(28., 62.),
        Vec2::new(78., 70.),
        Vec2::new(6., 118.),
        Vec2::new(-62., 108.),
        Vec2::new(66., 112.),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..8 {
            let p = q + Vec2::new(4.9 * (i % 4) as f32 - 7.4, if i < 4 { -2.5 } else { 2.5 });
            let clay = tone([206, 164, 116], ((i * 5 + k * 3) % 15) as i32 - 7);
            s.block(clay, [p.x, p.y, 5., 5.1], y - 1., y + 2.3);
            let h = 2.6 + 0.5 * odd(i + 3 * k);
            let n = s.steps(12, 8, 6);
            s.post(
                tone(clay, 7),
                p,
                &[
                    (2.5, y + 2.2),
                    (2.15, y + 2.2 + 0.36 * h),
                    (1.45, y + 2.2 + 0.7 * h),
                    (0.42, y + 2.2 + h),
                ],
                n,
            );
            s.post(SHADE, p, &[(0.3, y + 2.1 + h), (0.3, y + 2.28 + h)], 6);
            for j in 0..if s.near() { 4 } else { 0 } {
                let d = Vec2::from_angle(0.8 + 1.57 * j as f32);
                let at = p + 1.95 * d;
                s.block(tone(clay, -22), [at.x, at.y, 0.3, 0.3], y + 3., y + 3.5);
            }
            if i > 3 && i % 2 == 0 {
                s.light(
                    [92, 66, 52],
                    Vec3::new(p.x, y, p.y + 2.6),
                    Vec2::Y,
                    [1.1, 1.9],
                    true,
                );
            }
        }
        yard(
            s,
            [196, 154, 108],
            [q.x, q.y + 11., 21., 12.],
            0.5,
            [y - 0.6, y + 1.5],
        );
    }
    // The castle's over there, with half its corners.
    for i in 0..26 {
        let q =
            Vec2::from_angle(2.4 * i as f32) * 30. * (i as f32 / 26.).sqrt() + Vec2::new(112., 20.);
        if on(1.1 * q, half) {
            s.block(
                tone([146, 132, 122], (i as i32 * 7) % 17 - 8),
                [q.x, q.y, 8., 7.],
                y - 1.,
                y + 3. + 8. * odd(i),
            );
        }
    }
    for i in 0..14 {
        let q = Vec2::new(-120. + 14. * odd(i), 10. + 34. * odd(i + 7));
        beast(s, if i % 3 == 0 { GOAT } else { SHEEP }, q, 6. * odd(i), y);
    }
    for i in 0..9 {
        bush(
            s,
            Vec2::new(-90. + 24. * i as f32, 94. + 5. * odd(i)),
            y,
            4. + 2. * odd(i),
            i,
        );
    }
    crowd(s, 16, [0., 88., 120., 14.], y);
}

/// Simena, by Kekova. Half the town went under the sea in an earthquake. There's a stone box that stands in the water like it's testing it with
/// its toe.
pub(super) fn simena(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 190.];
    let shore = |x: f32| 84. + 8. * (0.035 * x).sin() + 4. * (0.09 * x + 1.).sin();
    let high = |p: Vec2| {
        let d = shore(p.x) - p.y;
        let top = Vec2::new(p.x * 0.72, p.y + 14.).length();
        LOW + 2.2 * ease(0., 5., d)
            + 12. * ease(6., 70., d)
            + 32. * ease(84., 16., top)
            + 2.5 * slow(p, 0.07) * ease(10., 40., d) * ease(26., 44., top)
    };
    ground(s, half, [134, 134], high, |p, _, steep| {
        let d = shore(p.x) - p.y;
        if d < 0. {
            return mix([112, 204, 188], [32, 112, 142], ease(0., -36., d));
        }
        mix(
            mix([126, 134, 84], [178, 160, 122], 0.5 + 0.9 * slow(p, 0.07)),
            [200, 190, 172],
            ease(0.35, 0.8, steep),
        )
    });
    let c: Colour = [206, 194, 170];
    // The castle, on the top. There's a tiny theatre in it with seven rows. It's for people who don't like crowds.
    let y = high(Vec2::new(0., -14.));
    let n = 15;
    for i in 0..n {
        let at = |i: usize| {
            let a = TAU * i as f32 / n as f32;
            Vec2::new(0., -14.) + Vec2::new(29., 19.) * Vec2::from_angle(a)
        };
        let (a, b) = (at(i), at(i + 1));
        let g = high(0.5 * (a + b));
        let d = b - a;
        if !now && i % 5 == 2 {
            continue;
        }
        s.placed(0.5 * (a + b), d.to_angle(), |s| {
            s.block(
                tone(c, (i as i32 * 5) % 11 - 5),
                [0., 0., d.length() + 1., 1.6],
                g - 6.,
                y + 3.4,
            );
            for k in 0..if now { 5 } else { 0 } {
                s.block(
                    tone(c, 4),
                    [d.length() * (0.2 * k as f32 - 0.4), 0., 1.2, 1.5],
                    y + 3.3,
                    y + 4.7,
                );
            }
        });
        if i % 4 == 0 {
            s.block(tone(c, 7), [a.x, a.y, 5., 5.], g - 7., y + 7.);
        }
    }
    let t = Vec2::new(-9., -17.);
    for k in 0..s.steps(7, 4, 3) {
        let r = 3.4 + 0.9 * k as f32;
        for i in 0..8 {
            let a = PI + PI * (i as f32 + 0.5) / 8.;
            s.placed(t + r * Vec2::from_angle(a), a - 0.5 * PI, |s| {
                s.block(
                    tone(c, 9 - 3 * (i % 2)),
                    [0., 0., 0.4 * r + 0.3, 0.92],
                    y - 2.,
                    y + 0.7 + 0.4 * k as f32,
                )
            });
        }
    }
    if now {
        s.post(
            [226, 226, 222],
            Vec2::new(12., -14.),
            &[(0.12, y - 1.), (0.1, y + 13.)],
            6,
        );
        s.block([206, 42, 46], [14., -14., 3.8, 0.12], y + 10.2, y + 12.8);
    } else {
        s.block(tone(c, 10), [10., -14., 9., 13.], y - 2., y + 1.);
        s.block(tone(c, 4), [10., -14., 5., 9.], y + 0.9, y + 6.);
        s.ridged([196, 110, 80], [10., -14., 8.4, 12.4], y + 6.4, 2.2);
        for (u, v) in [(-3.4, -5.4), (3.4, -5.4), (3.4, 5.4), (-3.4, 5.4)] {
            s.post(
                tone(c, 12),
                Vec2::new(10. + u, -14. + v),
                &[(0.45, y + 0.9), (0.4, y + 6.6)],
                8,
            );
        }
    }
    // Houses, all down the hill. You can't drive here. You have to come by boat, or be able to fly.
    for i in 0..s.steps(64, 64, 64) {
        let x = -112. + 15.4 * (i % 16) as f32 + 5. * odd(i);
        let q = Vec2::new(
            x,
            shore(x) - 12. - 13.5 * (i / 16) as f32 - 3. * odd(i + 20),
        );
        if !on(1.1 * q, half) || i % 5 == 3 {
            continue;
        }
        let g = high(q);
        let h = 3.4 + 1.8 * odd(i + 3);
        s.block(
            tone([232, 222, 204], (i as i32 * 7) % 19 - 10),
            [q.x, q.y, 8.5, 7.],
            g - 5.,
            g + h,
        );
        s.ridged(
            tone([202, 104, 70], (i as i32 * 5) % 17 - 8),
            [q.x, q.y, 9.6, 8.],
            g + h - 0.1,
            2.,
        );
        arches(
            s,
            [96, 74, 60],
            [
                Vec2::new(q.x - 3.4, q.y + 3.5),
                Vec2::new(q.x + 3.4, q.y + 3.5),
            ],
            Vec2::Y,
            3,
            g + 0.4,
            [1.2, 2.],
        );
        if now && i % 3 == 0 {
            s.boulder([206, 62, 132], q + Vec2::new(4.6, 3.6), g + 0.6, 1.5);
        }
    }
    // Stone boxes with boat lids on. One's in the sea. It's got the best view and the wettest feet.
    for (i, (q, dip)) in [
        (Vec2::new(-34., 99.), 0.),
        (Vec2::new(-96., 26.), 1.),
        (Vec2::new(-84., 12.), 1.),
        (Vec2::new(92., 18.), 1.),
        (Vec2::new(104., 34.), 1.),
        (Vec2::new(78., 2.), 1.),
    ]
    .into_iter()
    .enumerate()
    {
        let g = if dip == 0. && now {
            LOW - 0.5
        } else if dip == 0. {
            LOW + 0.3
        } else {
            high(q)
        };
        s.placed(q, 0.3 * i as f32, |s| {
            s.block(tone(c, -10), [0., 0., 4., 2.4], g - 2., g + 1.3);
            s.block(tone(c, -3), [0., 0., 3.4, 1.9], g + 1.2, g + 3.2);
            s.block(tone(c, 4), [0., 0., 3.7, 2.2], g + 3.1, g + 3.5);
            s.taper(tone(c, 2), [0., 0., 3.6, 2.1], g + 3.4, g + 4.4, [3.4, 1.5]);
            s.taper(tone(c, 6), [0., 0., 3.4, 1.5], g + 4.3, g + 5., [3.1, 0.2]);
        });
    }
    sunk(s, shore, half);
    for i in 0..if now { 6 } else { 4 } {
        let q = Vec2::new(-90. + 34. * i as f32, 124. + 8. * odd(i));
        if on(1.03 * q, half) {
            dhow(s, q, 0.4 * i as f32, LOW + 0.1);
        }
    }
    for i in 0..s.steps(120, 76, 22) {
        let q = Vec2::from_angle(2.4 * i as f32) * 146. * (i as f32 / 120.).sqrt();
        let d = shore(q.x) - q.y;
        if d > 66. && (q - Vec2::new(0., -14.)).length() > 38. {
            bush(s, q, high(q) - 0.3, 3.6 + 3. * odd(i), i);
        }
    }
    crowd(
        s,
        if now { 12 } else { 16 },
        [-10., 76., 120., 6.],
        LOW + 2.2,
    );
}

/// The bit that sank. You can see the floors through the water, and some stairs that just carry on.
fn sunk(s: &mut Site, shore: impl Fn(f32) -> f32, half: [f32; 2]) {
    let now = s.phase == Some("now");
    for i in 0..12 {
        let x = -110. + 20. * i as f32;
        let q = Vec2::new(x, shore(x) + 11. + 9. * odd(i));
        if !on(1.06 * q, half) {
            continue;
        }
        if now {
            for k in [-1., 1.] {
                s.block(
                    [122, 172, 158],
                    [q.x + 4. * k, q.y, 0.8, 8.],
                    LOW - 1.,
                    LOW + 0.62 + 0.25 * odd(i),
                );
            }
            s.block(
                [136, 182, 164],
                [q.x, q.y - 4., 8.8, 0.8],
                LOW - 1.,
                LOW + 0.7 + 0.5 * odd(i + 4),
            );
        } else if i != 4 {
            s.block(
                [196, 186, 166],
                [q.x, q.y - 3., 18., 15.],
                LOW - 2.,
                LOW + 1.4,
            );
            s.block(
                tone([228, 214, 190], i as i32 % 9 - 4),
                [q.x, q.y - 3., 9., 8.],
                LOW + 1.3,
                LOW + 5.6,
            );
            s.ridged([196, 106, 76], [q.x, q.y - 3., 10., 9.], LOW + 5.5, 2.1);
        }
    }
}
