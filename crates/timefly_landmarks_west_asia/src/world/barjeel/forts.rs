//! Three forts, and two mosques. The mosques have lasted better.
use super::*;

/// A cannon. It's for saying go away.
fn gun(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        s.beam(
            [66, 64, 68],
            Vec3::new(0., lo + 0.9, -1.),
            Vec3::new(0., lo + 1.2, 1.3),
            0.24,
        );
        s.block(OAK, [0., -0.4, 0.8, 1.5], lo + 0.2, lo + 0.75);
        for v in [-1., 1.] {
            s.block(tone(OAK, -14), [0.5 * v, -0.2, 0.14, 0.7], lo, lo + 0.7);
        }
    });
}

/// Sharjah Fort. One sheikh knocked it down so nobody'd remember the sheikh before. His brother saved one tower and all the doors,
/// and then he had to find where they went.
pub(super) fn sharjah(s: &mut Site) {
    let half = [64., 62.];
    let y = LOW + 2.4;
    let gone = s.phase == Some("destroyed");
    let now = s.phase == Some("now");
    flat(s, half, 2.4, |p| {
        if now {
            mix([212, 196, 168], [196, 176, 146], 0.5 + 0.8 * slow(p, 0.08))
        } else {
            sand(p)
        }
    });
    let c: Colour = [222, 196, 158];
    drum(s, tone(c, -4), Vec2::new(16., -16.), 4.2, [y, 13.]);
    if gone {
        for k in [-1., 1.] {
            s.broken(c, [0., 15. * k, 30., 1.4], y, 1.4);
            s.broken(c, [-15. * k, 0., 1.4, 26.], y, 1.3);
        }
        bits(s, c, 170, [0., 0., 40., 40.], y);
        for i in 0..14 {
            let p = Vec2::new(-12. + 22. * odd(i), -12. + 22. * odd(i + 30));
            s.boulder(tone(c, -8), p, y - 0.4, 1. + 0.9 * odd(i));
        }
        // All the doors, put by. He's written on the back where they go.
        for i in 0..7 {
            s.block(
                tone([122, 88, 62], (i * 9) % 15 - 7),
                [-24. + 0.36 * i as f32, 8., 0.2, 2.2],
                y,
                y + 2.8,
            );
        }
        crowd(s, 7, [-22., 14., 10., 6.], y);
    } else {
        box_wall(s, c, [0., 0., 30., 30.], y, 8.);
        for v in [-1., 1.] {
            s.block(tone(c, 3), [0., 11.6 * v, 27., 5.4], y - 0.5, y + 6.4);
            s.block(tone(c, -3), [12. * v, 0., 4.6, 17.8], y - 0.5, y + 6.2);
        }
        s.block(tone(c, 8), [0., 0., 19.4, 17.8], y - 0.5, y + 0.1);
        drum(s, tone(c, 2), Vec2::new(16., 16.), 3.7, [y, 11.]);
        for (z, h) in [(-15.4, 11.6), (15.4, 10.6)] {
            s.block(tone(c, 5), [-15.4, z, 7., 7.], y - 1., y + h - 2.);
            box_wall(s, tone(c, 5), [-15.4, z, 6.2, 6.2], y + h - 3., 3.);
        }
        s.light(
            [122, 88, 62],
            Vec3::new(2., y, 15.76),
            Vec2::Y,
            [3.2, 4.],
            false,
        );
        if s.near() {
            for i in 0..8 {
                let x = -11. + 3. * i as f32;
                if (x - 2.).abs() > 2. {
                    s.light(
                        SHADE,
                        Vec3::new(x, y + 4.6, 15.76),
                        Vec2::Y,
                        [0.6, 1.1],
                        true,
                    );
                }
                let x = 0.84 * x;
                s.light(SHADE, Vec3::new(x, y, -8.84), Vec2::Y, [1.2, 2.2], true);
                s.light(
                    SHADE,
                    Vec3::new(x, y + 3.3, -8.84),
                    Vec2::Y,
                    [1.2, 2.],
                    true,
                );
            }
        }
        for i in 0..6 {
            gun(s, Vec2::new(-12. + 5. * i as f32, 22.), 0., y);
        }
        crowd(s, 22, [4., 27., 40., 6.], y);
        crowd(s, 7, [0., 0., 16., 12.], y + 0.1);
        if !now {
            for i in 0..6 {
                areesh(s, Vec2::new(-34. + 9.6 * i as f32, 35.), 0.1 * odd(i), y);
            }
            for i in 0..5 {
                camel(s, Vec2::new(26., -12. + 7. * i as f32), 1.4, y);
            }
        }
    }
    for i in 0..7 {
        let a = 0.9 * i as f32 + 2.;
        let p = 31. * Vec2::from_angle(a);
        if p.y < 20. && p.x < 20. {
            palm(s, p, y, 7. + 2.5 * odd(i));
        }
    }
}

/// Dibba Al-Hisn. They melt old glass and make it into new glass, and they squash dates till the jam runs out. It runs down a little road
/// into a pot. I've been in the pot.
pub(super) fn dibba(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [78., 72.];
    let y = LOW + 2.6;
    let mound = |p: Vec2| ease(4., 0., (p.x.abs() - 15.).max((p.y + 6.).abs() - 11.));
    let high = |p: Vec2| {
        let side = ease(0.97, 0.76, (p / Vec2::from(half)).length());
        LOW + side * (2.6 + 2.6 * mound(p))
    };
    ground(s, half, [84, 78], high, |p, _, steep| {
        let c = mix(sand(p), [196, 176, 146], 0.5 + slow(p, 0.07));
        mix(c, [172, 142, 112], ease(0.3, 0.9, steep))
    });
    let top = y + 2.6;
    let c: Colour = [206, 180, 144];
    let keep = Vec2::new(4., -7.);
    if now {
        // Sheikh Saqr took the round one off and put a square one on.
        s.taper(
            c,
            [keep.x, keep.y, 7.4, 6.6],
            top - 1.,
            top + 10.4,
            [6.7, 5.9],
        );
        box_wall(s, tone(c, 5), [keep.x, keep.y, 5.4, 4.6], top + 8.8, 2.9);
        for k in 0..3 {
            let out = 3.34 - 0.07 * k as f32;
            s.light(
                [[116, 84, 60], SHADE, SHADE][k],
                Vec3::new(keep.x, top + [0., 4., 7.][k], keep.y + out),
                Vec2::Y,
                [[1.3, 2.3], [0.7, 1.2], [0.7, 1.2]][k],
                k > 0,
            );
        }
        for k in [-1., 1.] {
            s.broken(c, [0., -6. + 10. * k, 28., 1.2], top, 1.5);
            s.broken(c, [14. * k, -6., 1.2, 17.], top, 1.4);
        }
    } else {
        drum(s, c, keep, 4., [top, 11.7]);
        box_wall(s, c, [0., -6., 30., 22.], top, 4.4);
    }
    for (x, z) in [(-15., 5.), (15., 5.), (-15., -17.)] {
        let p = Vec2::new(x, z);
        if now {
            let n = 14;
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                s.placed(p + 3.6 * Vec2::from_angle(a), a - 0.5 * PI, |s| {
                    let h = top + 0.6 + 0.6 * odd(i);
                    s.block(tone(c, -7), [0., 0., 1.7, 0.9], y - 1., h);
                });
            }
        } else {
            drum(s, tone(c, -4), p, 4.2, [y, 8.6]);
            gun(s, p + Vec2::new(0., 0.4), 0., y + 7.3);
        }
    }
    // Where the glass gets done again.
    let p = Vec2::new(-22., 22.);
    for i in 0..3 {
        let q = p + Vec2::new(5. * i as f32, 1.6 * odd(i));
        if now {
            s.ring([156, 96, 72], q, [0.7, 1.3], y - 0.3, y + 0.8);
        } else {
            s.post(
                [172, 106, 76],
                q,
                &[(1.4, y - 0.4), (1.2, y + 1.1), (0.4, y + 2.1)],
                10,
            );
            s.light(
                [250, 166, 76],
                Vec3::new(q.x, y + 0.2, q.y + 1.3),
                Vec2::Y,
                [0.7, 0.8],
                true,
            );
        }
        for k in 0..4 {
            let g: [Colour; 4] = [
                [92, 166, 156],
                [66, 112, 176],
                [156, 186, 106],
                [196, 126, 72],
            ];
            s.post(
                g[(i + k) % 4],
                q + Vec2::new(-1.2 + 0.7 * k as f32, 3.),
                &[(0.2, y), (0.24, y + 0.3), (0.08, y + 0.7)],
                7,
            );
        }
    }
    // And where the dates do.
    let p = Vec2::new(20., 22.);
    s.block([196, 168, 132], [p.x, p.y, 11., 7.], y - 0.5, y + 0.6);
    for i in 0..9 {
        let x = p.x - 4.8 + 1.2 * i as f32;
        s.block([222, 200, 166], [x, p.y, 0.5, 6.4], y + 0.5, y + 0.8);
    }
    for i in 0..if now { 0 } else { 16 } {
        let q = [
            p.x - 3.6 + 2.4 * (i % 4) as f32,
            p.y - 2. + 1.3 * (i / 4) as f32,
            2.,
            1.1,
        ];
        s.block([146, 102, 66], q, y + 0.75, y + 1.3 + 0.5 * odd(i));
    }
    s.ring(
        [176, 116, 82],
        p + Vec2::new(0., 4.6),
        [0.4, 0.8],
        y - 0.3,
        y + 0.8,
    );
    for i in 0..if now { 0 } else { 7 } {
        areesh(s, Vec2::new(-36. + 11.5 * i as f32, 37.), 0.12 * odd(i), y);
    }
    for i in 0..s.steps(20, 15, 7) {
        let p = Vec2::from_angle(2.4 * i as f32) * (35. + 17. * odd(i));
        if p.y < 12. && on(p, half) {
            palm(s, p, y, 7. + 3. * odd(i));
        }
    }
    bits(s, c, if now { 70 } else { 14 }, [0., 14., 50., 14.], y);
    crowd(s, if now { 6 } else { 26 }, [0., 29., 46., 6.], y);
}

/// Al Bidya. It's got one leg in the middle and four hats. It's the oldest one in the Emirates and there's only room for about
/// twenty people and me.
pub(super) fn bidya(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 82.];
    let hill = |p: Vec2| {
        let q = (p - Vec2::new(-4., -40.)) / Vec2::new(44., 24.);
        ease(1., 0.25, q.length() + 0.06 * (0.2 * p.x).sin())
    };
    let high = |p: Vec2| {
        let side = ease(0.97, 0.78, (p / Vec2::from(half)).length());
        LOW + side * 3. + 13. * hill(p) * ease(0.97, 0.85, (p / Vec2::from(half)).length())
    };
    ground(s, half, [92, 90], high, |p, h, steep| {
        let gravel = mix([196, 166, 132], [172, 140, 112], 0.5 + 0.9 * slow(p, 0.08));
        let rock = mix([142, 110, 88], [116, 90, 76], 0.5 + 0.8 * slow(p, 0.13));
        let c = mix(gravel, rock, ease(LOW + 3.6, LOW + 7., h));
        mix(c, [98, 76, 66], ease(0.7, 1.4, steep))
    });
    let y = LOW + 3.;
    let c: Colour = if now {
        [226, 202, 164]
    } else {
        [216, 188, 148]
    };
    s.block(tone(c, -6), [0., 0., 7.4, 7.4], y - 1., y + 0.2);
    s.taper(c, [0., 0., 6.9, 6.9], y, y + 3.1, [6.6, 6.6]);
    s.block(tone(c, 6), [0., 0., 6.9, 6.9], y + 3., y + 3.4);
    // Each hat's a hat on a hat on a hat. None of them's the same size. They didn't measure.
    for (x, z, r, h) in [
        (-1.6, -1.6, 1.66, 2.),
        (1.6, -1.6, 1.6, 1.7),
        (-1.6, 1.6, 1.56, 1.6),
        (1.6, 1.6, 1.63, 1.85),
    ] {
        let p = Vec2::new(x, z);
        let n = s.steps(18, 14, 8);
        let b = y + 3.3;
        for (k, w) in [1., 0.74, 0.44].into_iter().enumerate() {
            let lo = b + h * [0., 0.36, 0.68][k];
            s.post(
                tone(c, 3 * k as i32),
                p,
                &[
                    (w * r, lo),
                    (0.96 * w * r, lo + 0.16 * h),
                    (0.68 * w * r, lo + 0.36 * h),
                ],
                n,
            );
        }
        s.post(
            c,
            p,
            &[
                (0.14, b + 0.98 * h),
                (0.16, b + 1.06 * h),
                (0., b + 1.2 * h),
            ],
            7,
        );
    }
    s.block(tone(c, 4), [0., 3.5, 2.2, 0.5], y, y + 3.);
    s.light(
        [116, 82, 58],
        Vec3::new(0., y + 0.2, 3.78),
        Vec2::Y,
        [1.4, 2.2],
        true,
    );
    s.block(tone(c, 4), [0., -3.7, 1.8, 0.9], y - 0.5, y + 2.4);
    if s.near() {
        for i in 0..4 {
            s.placed(Vec2::ZERO, 0.5 * PI * i as f32, |s| {
                for x in [-2.2, 2.2] {
                    for k in 0..3 {
                        s.light(
                            SHADE,
                            Vec3::new(x - 0.4 + 0.4 * k as f32, y + 1.9, 3.43),
                            Vec2::Y,
                            [0.22, 0.5],
                            true,
                        );
                    }
                }
            });
        }
    }
    // The yard, with a wall just right for sitting on.
    let t = tone(c, -12);
    s.block(t, [0., -6.6, 15., 0.6], y - 0.8, y + 1.4);
    s.block(t, [-7.2, 1.4, 0.6, 15.4], y - 0.8, y + 1.4);
    s.block(t, [7.2, 1.4, 0.6, 15.4], y - 0.8, y + 1.38);
    for v in [-1., 1.] {
        s.block(t, [4.4 * v, 9.2, 6., 0.6], y - 0.8, y + 1.4);
    }
    s.ring(t, Vec2::new(11.6, 5.), [1., 1.5], y - 0.5, y + 0.9);
    for (i, (x, z)) in [(-22., -36.), (14., -40.)].into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let g = high(p);
        drum(s, [166, 132, 102], p, 2.9, [g - 1., 7.6 + 0.6 * i as f32]);
        s.light(
            SHADE,
            Vec3::new(x, g + 2.3, z + 2.96),
            Vec2::Y,
            [0.8, 1.4],
            false,
        );
    }
    for i in 0..s.steps(26, 19, 8) {
        let p = Vec2::new(-60. + 120. * odd(i), 4. + 46. * odd(i + 30));
        if on(p, half) && p.x.abs() > 15. && hill(p) < 0.02 {
            palm(s, p, high(p), 6.5 + 3. * odd(i));
        }
    }
    if !now {
        for i in 0..5 {
            areesh(
                s,
                Vec2::new(-34. + 15. * i as f32, 34. + 4. * odd(i)),
                0.3 * odd(i),
                y,
            );
        }
    }
    for i in 0..7 {
        let p = Vec2::new(-26. + 12. * odd(i), 16. + 8. * odd(i + 8));
        beast(s, GOAT, p, 6. * odd(i), y);
    }
    bits(s, [142, 110, 88], 40, [0., -12., 60., 8.], y);
    crowd(s, if now { 12 } else { 18 }, [0., 14., 22., 7.], y);
}

/// Julfar. Somebody dropped a coffee bean here seven hundred years ago, and somebody else found it, and it's the oldest one there
/// is. I've dropped loads.
pub(super) fn julfar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 78.];
    let y = LOW + 2.4;
    flat(s, half, 2.4, |p| {
        if now {
            mix([214, 200, 174], [196, 178, 148], 0.5 + 0.8 * slow(p, 0.08))
        } else {
            mix(sand(p), [236, 218, 184], 0.4 + 0.7 * slow(p, 0.06))
        }
    });
    let c: Colour = if now {
        [240, 232, 214]
    } else {
        [226, 208, 176]
    };
    let (l, w, h) = (36.5, 28.5, 4.4);
    s.block(tone(c, -10), [0., 0., l + 1.4, w + 1.4], y - 1., y + 0.3);
    s.block(c, [0., -5.6, l, w - 11.2], y, y + h);
    s.block(
        tone(c, -5),
        [0., -5.6, l - 1.4, w - 12.6],
        y + h - 0.1,
        y + h + 0.25,
    );
    for (r, top) in [
        ([0., -0.5 * w + 0.3, l, 0.6], 0.8),
        ([-0.5 * l + 0.3, -5.6, 0.6, w - 12.4], 0.8),
        ([0.5 * l - 0.3, -5.6, 0.6, w - 12.4], 0.8),
        ([0., 0.5 * w - 11.5, l, 0.6], 0.84),
    ] {
        s.block(tone(c, 5), r, y + h - 0.1, y + h + top);
    }
    // Sixty legs. I did count, but it kept turning out to be sixty-one, and that was me.
    let z = 0.5 * w - 11.2;
    for i in 0..11 {
        let x = -0.46 * l + 0.092 * l * i as f32;
        s.light(
            SHADE,
            Vec3::new(x, y + 0.3, z + 0.05),
            Vec2::Y,
            [2.3, 3.2],
            true,
        );
    }
    // The front garden, with a wall on.
    for v in [-1., 1.] {
        s.block(
            tone(c, -4),
            [v * (0.5 * l - 0.4), 0.5 * w - 5.4, 0.8, 11.4],
            y,
            y + 2.5,
        );
        s.block(
            tone(c, -4),
            [v * 10.4, 0.5 * w - 0.4, 0.5 * l - 2.2, 0.8],
            y,
            y + 2.5,
        );
    }
    s.block(c, [0., -0.5 * w - 0.8, 3., 1.8], y - 0.5, y + 3.2);
    // You go up here and shout that it's time. There's a bit of fence so you don't do it on the way down.
    let p = Vec2::new(6.2, 0.5 * w - 0.6);
    s.block(tone(c, 4), [p.x, p.y, 4., 3.6], y - 0.5, y + 4.6);
    for k in 0..8 {
        s.block(
            tone(c, -3),
            [p.x + 2.3 + 0.6 * k as f32, p.y - 1., 0.62, 1.4],
            y,
            y + 4.2 - 0.5 * k as f32,
        );
    }
    for (u, v) in [
        (-1., -1.),
        (1., -1.),
        (1., 1.),
        (-1., 1.),
        (0., 1.),
        (0., -1.),
    ] {
        s.block(
            OAK,
            [p.x + 1.8 * u, p.y + 1.6 * v, 0.14, 0.14],
            y + 4.5,
            y + 5.8,
        );
    }
    for v in [-1., 1.] {
        for k in [5.1, 5.6] {
            s.block(OAK, [p.x, p.y + 1.6 * v, 3.7, 0.1], y + k, y + k + 0.1);
        }
    }
    s.light(
        [122, 86, 60],
        Vec3::new(p.x, y + 0.3, p.y + 1.85),
        Vec2::Y,
        [1.9, 2.8],
        false,
    );
    if now {
        for i in 0..8 {
            palm(
                s,
                Vec2::new(-30. + 8.6 * i as f32, 26. + 2. * odd(i)),
                y,
                6.5 + 1.5 * odd(i),
            );
        }
    } else {
        for i in 0..13 {
            let p = Vec2::new(-44. + 14.5 * (i % 7) as f32, if i < 7 { 31. } else { -29. });
            let p = p + 2.5 * Vec2::new(odd(i), odd(i + 40));
            if on(p, half) {
                areesh(s, p, 0.3 * (odd(i + 5) - 0.5), y);
            }
        }
        for i in 0..4 {
            hull(s, Vec2::new(-24. + 15. * i as f32, 42.), 0.2 * odd(i), y);
        }
        // Pots from China. They came all that way and they're still whole. I can't get a biscuit across the table.
        for i in 0..18 {
            let p = Vec2::new(-26. + 14. * odd(i), 21. + 5. * odd(i + 50));
            s.post(
                [[222, 232, 236], [112, 146, 182], [156, 186, 156]][i % 3],
                p,
                &[
                    (0.18, y),
                    (0.38, y + 0.35),
                    (0.3, y + 0.6),
                    (0.16, y + 0.76),
                ],
                9,
            );
        }
        for i in 0..5 {
            camel(s, Vec2::new(33., -12. + 7. * i as f32), 1.3, y);
        }
    }
    palm(s, Vec2::new(-32., -12.), y, 10.);
    palm(s, Vec2::new(-35., 2.), y, 9.);
    crowd(s, if now { 16 } else { 34 }, [0., 20., 48., 7.], y);
}
