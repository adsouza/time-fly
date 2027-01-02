//! A castle, a poet, half a mosque and a church with a mosque's hat on.
use super::*;

/// The Arg of Karim Khan, in Shiraz. He could've called himself king, and he said no thank you. Then he built himself a castle. So he'd
/// thought about it.
pub(super) fn arg(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [155., 130.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c: Colour = [206, 158, 112];
    let (a, b) = (60., 45.);
    s.block([212, 196, 166], [0., 0., 2. * a, 2. * b], y - 1., y + 0.62);
    for (r, k) in [
        ([0., -b, 2. * a, 3.], 0),
        ([0., b, 2. * a, 3.], 3),
        ([-a, 0., 3., 2. * b], -4),
        ([a, 0., 3., 2. * b], 5),
    ] {
        s.taper(tone(c, k), r, y - 1., y + 12., [r[2] - 0.2, r[3] - 0.2]);
    }
    // All the bricks go in and out in a pattern, so it looks knitted.
    for i in 0..if s.near() { 19 } else { 0 } {
        let x = -a + 11. + 5.4 * i as f32;
        for k in [-1., 1.] {
            s.light(
                tone(c, -22),
                Vec3::new(x, y + 2., (b + 1.52) * k),
                Vec2::Y * k,
                [3.4, 7.6],
                true,
            );
        }
    }
    for (i, (p, q)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(a * p, b * q);
        let n = s.steps(24, 16, 8);
        s.post(
            tone(c, 6),
            p,
            &[
                (6.4, y - 1.),
                (5.6, y + 13.4),
                (5.9, y + 13.6),
                (5.9, y + 14.),
            ],
            n,
        );
        for k in 0..if s.near() { 5 } else { 0 } {
            let r = 6.4 - 0.056 * (2.2 * k as f32 + 1.8);
            let lo = y + 1.8 + 2.2 * k as f32;
            s.post(
                tone(c, if (i + k) % 2 == 0 { -26 } else { 24 }),
                p,
                &[(r + 0.05, lo), (r + 0.02, lo + 0.9)],
                n,
            );
        }
    }
    // The door, with a picture on of a man sorting out a monster.
    s.block(tone(c, 10), [a + 1., 0., 4., 10.], y - 1., y + 12.6);
    s.light(SHADE, Vec3::new(a + 3.06, y, 0.), Vec2::X, [4., 5.], true);
    s.patch(
        [86, 146, 166],
        Vec3::new(a + 3.08, y + 6., 0.),
        Vec2::X,
        [-3.4, 3.4],
        [0., 4.6],
    );
    s.patch(
        [232, 196, 112],
        Vec3::new(a + 3.12, y + 6.6, 0.),
        Vec2::X,
        [-1.6, 0.4],
        [0., 3.2],
    );
    s.patch(
        [206, 92, 72],
        Vec3::new(a + 3.16, y + 6.6, 0.),
        Vec2::X,
        [0.2, 2.2],
        [0., 1.8],
    );
    // Inside there's rooms round three sides, and orange trees, and a long pond.
    for (r, d) in [
        ([-50., 0., 14., 70.], Vec2::X),
        ([2., -36., 84., 12.], Vec2::Y),
        ([2., 36., 84., 12.], -Vec2::Y),
    ] {
        s.block(tone(c, 14), r, y, y + 7.);
        s.block(
            [146, 112, 82],
            [r[0], r[1], r[2] + 1.6, r[3] + 1.6],
            y + 7.,
            y + 7.7,
        );
        let n = if d.x == 0. { 13 } else { 9 };
        for i in 0..if s.near() { n } else { 0 } {
            let u = (i as f32 - 0.5 * (n - 1) as f32) * 6.2;
            let at = Vec2::new(r[0], r[1])
                + d * (if d.x == 0. { 0.5 * r[3] } else { 0.5 * r[2] } + 0.06)
                + d.perp() * u;
            s.light(
                [92, 72, 66],
                Vec3::new(at.x, y + 0.9, at.y),
                d,
                [3.4, if i == n / 2 { 5.4 } else { 4. }],
                true,
            );
        }
    }
    s.block([86, 156, 166], [6., 0., 66., 6.], y + 0.3, y + 1.02);
    s.block([226, 216, 196], [6., 0., 67.6, 7.6], y, y + 0.94);
    for i in 0..18 {
        let p = Vec2::new(-24. + 7.4 * (i % 9) as f32, if i < 9 { -14. } else { 14. });
        bush(s, p, y + 0.5, 4.5 + if now { 2. } else { 0. }, 1);
        for k in 0..if s.near() { 5 } else { 0 } {
            s.boulder(
                [242, 146, 46],
                p + 1.3 * Vec2::from_angle(1.26 * k as f32),
                y + 3. + 0.6 * odd(k),
                0.25,
            );
        }
    }
    for i in 0..44 {
        let t = TAU * i as f32 / 44.;
        let p = Vec2::from_angle(t) * Vec2::new(1.15, 1.) * (80. + 38. * odd(i));
        if !on(1.08 * p, half) || p.x > 60. && p.y.abs() < 24. {
            continue;
        }
        let c = tone([212, 178, 138], (i as i32 * 7) % 21 - 9);
        s.block(c, [p.x, p.y, 12., 10.], y - 1., y + 5. + 3. * odd(i + 3));
    }
    bush(s, Vec2::new(84., 40.), y, 16., 2);
    crowd(s, if now { 20 } else { 14 }, [88., 0., 34., 36.], y);
    for i in 0..if now { 0 } else { 6 } {
        beast(
            s,
            Beast {
                coat: [[126, 86, 62], [206, 196, 182]][i % 2],
                size: [1.9, 1.5, 0.6],
                horns: 0.,
            },
            Vec2::new(72. + 5. * i as f32, -18.),
            0.2 * odd(i),
            y,
        );
    }
}

/// Ferdowsi's tomb, in Tous. He wrote one poem and it took him thirty years. It's got fifty thousand bits. I'd have stopped for a biscuit.
pub(super) fn ferdowsi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 150.];
    flat(s, half, 3., |p| {
        let path = (p.x.abs() - 11. + 40. * ease(-2., -4., p.y + 26.))
            .min((p.x.abs() - 24.).max((p.y + 40.).abs() - 24.));
        mix(
            [222, 210, 186],
            mix([104, 148, 76], [126, 164, 88], 0.5 + 0.9 * slow(p, 0.05)),
            ease(0., 1.5, path),
        )
    });
    let y = LOW + 3.;
    let white: Colour = [232, 226, 212];
    let (x, z) = (0., -40.);
    for (i, w) in [30., 27.4, 25., 22.6].into_iter().enumerate() {
        s.block(
            tone(white, -12 + 4 * i as i32),
            [x, z, w, w],
            y - 1.,
            y + 0.9 * (i + 1) as f32,
        );
    }
    let lo = y + 3.6;
    s.block(white, [x, z, 15., 15.], lo - 0.5, lo + 10.6);
    s.block(tone(white, 7), [x, z, 17.4, 17.4], lo + 10.5, lo + 11.6);
    for (i, w) in [15.4, 13.2, 11.].into_iter().enumerate() {
        s.block(
            tone(white, 2 + 3 * i as i32),
            [x, z, w, w],
            lo + 11.5,
            lo + 12.4 + 0.9 * i as f32,
        );
    }
    // The posts have got two bulls each on the top, back to back, holding it up with their necks.
    for side in 0..4 {
        s.placed(Vec2::new(x, z), 0.5 * PI * side as f32, |s| {
            for u in [-7.4, -2.6, 2.6, 7.4] {
                if u == 7.4 {
                    continue;
                }
                s.post(
                    tone(white, 5),
                    Vec2::new(u, 7.6),
                    &[(1., lo), (0.75, lo + 0.9), (0.68, lo + 8.)],
                    s.steps(12, 8, 5),
                );
                s.block(tone(white, 9), [u, 7.7, 2.5, 1.2], lo + 8., lo + 9.3);
                s.block(tone(white, 4), [u, 7.7, 1.5, 1.3], lo + 9.2, lo + 10.5);
            }
            s.patch(
                tone(white, -22),
                Vec3::new(0., lo + 2.2, 7.56),
                Vec2::Y,
                [-1.8, 1.8],
                [0., 5.4],
            );
            if side == 0 {
                // A man with wings, over the middle. He's just got here.
                s.patch(
                    [196, 176, 142],
                    Vec3::new(0., lo + 8.4, 7.58),
                    Vec2::Y,
                    [-3.2, 3.2],
                    [0., 0.6],
                );
                s.patch(
                    [196, 176, 142],
                    Vec3::new(0., lo + 8.1, 7.6),
                    Vec2::Y,
                    [-0.5, 0.5],
                    [0., 1.9],
                );
            }
        });
    }
    s.block([216, 206, 186], [0., 44., 10., 94.], y - 0.5, y + 0.62);
    s.block([92, 162, 176], [0., 44., 7.6, 91.6], y, y + 0.7);
    for i in 0..8 {
        s.post(
            [232, 242, 244],
            Vec2::new(0., 8. + 10. * i as f32),
            &[
                (0.3, y + 0.6),
                (0.12, y + 2.6),
                (0.5, y + 2.7),
                (0., y + 3.),
            ],
            6,
        );
    }
    for k in [-1., 1.] {
        for i in 0..9 {
            let p = Vec2::new(16. * k, -6. + 12. * i as f32);
            s.post(
                tone([62, 102, 62], (i * 5) % 9 - 4),
                p,
                &[
                    (1.2, y - 0.5),
                    (1.5, y + 2.),
                    (0., y + 7. + if now { 4. } else { 0. }),
                ],
                7,
            );
        }
    }
    for i in 0..s.steps(110, 66, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * (30. + 110. * odd(i));
        if on(1.08 * p, half) && (p.x.abs() > 32. || p.y < -74.) {
            bush(s, p, y - 0.2, if now { 8. } else { 4. } + 4. * odd(i), i);
        }
    }
    // He's here as well, sitting down with his hat on, made of marble.
    s.block(tone(white, -20), [0., -18., 2.4, 2.4], y - 0.5, y + 1.7);
    s.taper(white, [0., -18., 1.5, 1.5], y + 1.6, y + 3.4, [0.9, 0.9]);
    s.boulder(white, Vec2::new(0., -18.), y + 3.2, 0.42);
    bush(s, Vec2::new(-70., -60.), y, 23., 1);
    crowd(s, if now { 26 } else { 12 }, [0., -14., 18., 22.], y);
}

/// The mosque at Zuzan. It had two enormous arches looking at each other. They only got to look at each other for about two years, and then
/// the Mongols came.
pub(super) fn zuzan(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 130.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c: Colour = [206, 164, 116];
    let blue: Colour = [56, 156, 172];
    s.block(tone(c, 12), [0., 0., 44., 62.], y - 1., y + 0.62);
    for k in [-1., 1.] {
        let (w, h) = if k < 0. { (19., 21.) } else { (15., 16.) };
        let z = 26. * k;
        // Two walls and a back and a roof, if there's still a roof.
        for u in [-1., 1.] {
            let r = [u * (0.5 * w - 1.6), z + 4. * k, 3.2, 18.];
            if now {
                let t = if u * k > 0. { h } else { h - 5. };
                s.block(tone(c, (3. * u) as i32), r, y - 1., y + t);
                s.broken(tone(c, 7), r, y + t - 0.4, 1.6);
            } else {
                s.block(tone(c, (3. * u) as i32), r, y - 1., y + h);
            }
        }
        let back = if now { h - 3. } else { h };
        s.block(tone(c, -8), [0., z + 12.4 * k, w, 2.4], y - 1., y + back);
        s.light(
            tone(c, -34),
            Vec3::new(0., y + 1., z + 11.1 * k),
            -Vec2::Y * k,
            [0.4 * w, 0.5 * h],
            true,
        );
        // The blue writing. It goes all along the top, and it says who paid.
        s.patch(
            blue,
            Vec3::new(0., y + 0.66 * h, z + 11.12 * k),
            -Vec2::Y * k,
            [-0.5 * w + 3.3, 0.5 * w - 3.3],
            [0., 1.8],
        );
        for u in [-1., 1.] {
            s.patch(
                blue,
                Vec3::new(u * (0.5 * w - 1.6), y + 3., z - 5.06 * k),
                -Vec2::Y * k,
                [-0.7, 0.7],
                [0., h - 7.],
            );
        }
        if !now {
            let n = s.steps(10, 7, 4);
            for i in 0..n {
                let at = |i: usize| {
                    let t = 2. * i as f32 / n as f32 - 1.;
                    (
                        (0.5 * w - 3.2) * t,
                        y + h - 6.5 + 5. * (1. - t.abs().powf(1.6)),
                    )
                };
                let ((a, u), (b, v)) = (at(i), at(i + 1));
                s.block(
                    tone(c, (i % 2) as i32 * 6),
                    [0.5 * (a + b), z + 4. * k, b - a + 0.05, 18.],
                    u.min(v),
                    y + h,
                );
            }
            s.block(
                tone(c, 9),
                [0., z - 4.4 * k, w + 1.4, 1.],
                y + h - 0.2,
                y + h + 1.,
            );
        }
    }
    for k in [-1., 1.] {
        let r = [18. * k, 0., 7., 38.];
        if now {
            s.broken(tone(c, -6), r, y + 0.3, 1.8);
        } else {
            s.block(tone(c, 5), r, y - 1., y + 7.);
            for i in 0..if s.near() { 6 } else { 0 } {
                s.light(
                    tone(c, -58),
                    Vec3::new(14.44 * k, y + 0.8, -15. + 6. * i as f32),
                    -Vec2::X * k,
                    [4., 5.],
                    true,
                );
            }
        }
    }
    for i in 0..46 {
        let p = Vec2::from_angle(TAU * i as f32 / 46.) * (62. + 50. * odd(i));
        if !on(1.08 * p, half) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 9);
        if now && i % 4 != 0 {
            s.broken(c, [p.x, p.y, 10., 9.], y - 0.3, 1.5);
        } else {
            s.block(c, [p.x, p.y, 11., 10.], y - 1., y + 3.8);
            s.dome_on(tone(c, 8), [p.x, p.y], y + 3.7, 3.4, 2.1);
        }
    }
    if now {
        for i in 0..18 {
            let p = Vec2::new(-34. + 68. * odd(i), 44. + 26. * odd(i + 9));
            beast(
                s,
                Beast {
                    coat: [[226, 216, 200], [86, 66, 56]][i % 2],
                    size: [0.9, 0.65, 0.35],
                    horns: 0.2,
                },
                p,
                6. * odd(i),
                y,
            );
        }
        crowd(s, 3, [0., 0., 16., 20.], y + 0.62);
    } else {
        crowd(s, 34, [0., 0., 22., 34.], y + 0.62);
        for i in 0..8 {
            camel(
                s,
                Vec2::new(-40. + 2. * odd(i), -40. + 9. * i as f32),
                1.5,
                y,
            );
        }
    }
}

/// Vank Cathedral, in Isfahan. It's an Armenian church, but it's got a dome like next door's mosque. They must have used the same man.
pub(super) fn vank(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [105., 100.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c: Colour = [210, 164, 116];
    s.block([216, 198, 166], [0., 0., 92., 78.], y - 1., y + 0.62);
    let y = y + 0.62;
    for (i, r) in [
        [0., -39., 94., 5.],
        [0., 39., 94., 5.],
        [-46., 0., 5., 78.],
        [46., 0., 5., 78.],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 4 * i as i32 - 6), r, y - 2., y + 5.);
    }
    for i in 0..if s.near() { 14 } else { 0 } {
        let x = -39. + 6. * i as f32;
        s.light(
            tone(c, -50),
            Vec3::new(x, y + 0.6, -36.44),
            Vec2::Y,
            [3.4, 3.6],
            true,
        );
    }
    // The church. The outside's all plain bricks. They've put all the good bits on the inside, every inch, and there's a lot about Hell.
    s.block(c, [0., 0., 24., 15.], y - 1., y + 11.);
    s.block(tone(c, 6), [0., 0., 25., 16.], y + 10.9, y + 11.6);
    for u in [-7., 0., 7.] {
        for k in [-1., 1.] {
            s.light(
                tone(c, -26),
                Vec3::new(u, y + 1., 7.56 * k),
                Vec2::Y * k,
                [5., 8.4],
                true,
            );
            s.light(
                SHADE,
                Vec3::new(u, y + 5.4, 7.6 * k),
                Vec2::Y * k,
                [1.3, 2.4],
                true,
            );
        }
    }
    for i in 0..5 {
        let a = -0.5 * PI + PI * (i as f32 + 0.5) / 5.;
        let d = Vec2::from_angle(a);
        s.placed(Vec2::new(11., 0.) + 3.9 * d, a - 0.5 * PI, |s| {
            s.block(tone(c, 3 * i - 6), [0., 0., 3.1, 3.], y - 1., y + 8.5)
        });
    }
    s.block(tone(c, 8), [3., 0., 10.6, 10.6], y + 11.5, y + 13.);
    let n = s.steps(24, 16, 8);
    let p = Vec2::new(3., 0.);
    s.post(tone(c, 3), p, &[(4.8, y + 12.9), (4.8, y + 16.4)], n);
    for i in 0..if s.near() { 8 } else { 0 } {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let d = Vec2::from_angle(a);
        s.light(
            SHADE,
            Vec3::new(p.x + 4.84 * d.x, y + 13.6, 4.84 * d.y),
            d,
            [1.2, 2.2],
            true,
        );
    }
    s.post(
        tone(c, 12),
        p,
        &[
            (4.9, y + 16.3),
            (5.3, y + 17.8),
            (4.9, y + 19.8),
            (3.5, y + 22.),
            (1.5, y + 23.6),
            (0., y + 24.4),
        ],
        n,
    );
    s.block([226, 190, 92], [p.x, p.y, 0.2, 0.2], y + 24.2, y + 26.4);
    s.block([226, 190, 92], [p.x, p.y, 1.2, 0.2], y + 25.3, y + 25.6);
    s.ridged(tone(c, -6), [-8., 0., 8., 15.], y + 11.5, 1.2);
    // The bell's got its own house, in the yard. And there's another over the gate with a clock on.
    for (q, h, clock) in [
        (Vec2::new(-22., 2.), 11., false),
        (Vec2::new(-30., 38.), 13., true),
    ] {
        for (i, w) in [6.2, 5.2, 4.2].into_iter().enumerate() {
            let t = h / 3.;
            let lo = y + t * i as f32;
            if i == 2 && !clock || i == 1 {
                for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    s.block(
                        tone(c, 4),
                        [q.x + a * (0.5 * w - 0.5), q.y + b * (0.5 * w - 0.5), 1., 1.],
                        lo,
                        lo + t,
                    );
                }
                s.block(
                    tone(c, 8),
                    [q.x, q.y, w + 0.5, w + 0.5],
                    lo + t - 0.5,
                    lo + t + 0.1,
                );
            } else {
                s.block(tone(c, 2), [q.x, q.y, w, w], lo - 1., lo + t);
            }
            if clock && i == 2 {
                for k in [-1., 1.] {
                    s.patch(
                        [242, 238, 226],
                        Vec3::new(q.x, lo + 1., q.y + (0.5 * w + 0.06) * k),
                        Vec2::Y * k,
                        [-1.1, 1.1],
                        [0., 2.2],
                    );
                }
            }
        }
        s.post(
            [176, 112, 82],
            q,
            &[(2.7, y + h), (2.4, y + h + 1.6), (0., y + h + 3.4)],
            8,
        );
    }
    s.light(
        SHADE,
        Vec3::new(-30., y - 0.6, 41.56),
        Vec2::Y,
        [3.6, 4.2],
        true,
    );
    s.block(tone(c, 12), [27., 22., 24., 14.], y - 1., y + 7.);
    panes(s, [92, 82, 82], [16., 38.], [y + 1.4, 29.], [1.5, 3.2], 7);
    for i in 0..10 {
        let p = Vec2::new(-10. + 5. * (i % 5) as f32, if i < 5 { 17. } else { 24. });
        bush(s, p, y, 3. + 2. * odd(i), i);
        s.block(
            [222, 216, 204],
            [
                -36. + 4. * (i % 5) as f32,
                if i < 5 { -22. } else { -28. },
                1.,
                2.2,
            ],
            y - 0.2,
            y + 0.75,
        );
    }
    bush(s, Vec2::new(-32., 20.), y, 13., 2);
    for i in 0..40 {
        let p = Vec2::from_angle(TAU * i as f32 / 40.) * (66. + 24. * odd(i));
        if !on(1.1 * p, half) || p.x.abs() < 56. && p.y.abs() < 49. {
            continue;
        }
        let c = tone([212, 180, 138], (i as i32 * 7) % 21 - 9);
        s.block(
            c,
            [p.x, p.y, 9., 8.],
            y - 1.6,
            y + 4. + if now { 3. * odd(i + 3) } else { 0. },
        );
    }
    crowd(s, if now { 22 } else { 12 }, [0., 20., 60., 14.], y);
}
