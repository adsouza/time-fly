//! Three that are made of squares.
use super::*;

/// The Great Mosque of Nedroma. The yard's at the back, and the prayer wall's at `+z`.
pub(super) fn nedroma(s: &mut Site) {
    let tall = s.phase == Some("minaret");
    let high = |p: Vec2| LOW + 0.6 + 5. * ease(24., -66., p.y) + 0.2 * slow(p, 0.09);
    ground(s, [72., 68.], [48, 46], high, |p, _, _| {
        mix([212, 196, 166], [192, 172, 142], 0.5 + 0.8 * slow(p, 0.08))
    });
    let y = high(Vec2::new(0., 0.));
    s.block(WHITE, [0., 6., 27., 17.], y - 2., y + 4.);
    for i in 0..9 {
        let x = -12. + 3. * i as f32;
        s.ridged([186, 102, 72], [x, 6., 3., 17.4], y + 3.9, 1.4);
    }
    for d in [-1., 1.] {
        s.block(WHITE, [11.4 * d, -8., 4.2, 11.4], y - 2., y + 3.8);
        s.ridged([186, 102, 72], [11.4 * d, -8., 4.8, 11.8], y + 3.7, 1.5);
    }
    s.block(WHITE, [0., -14., 27., 1.4], y - 2., y + 3.4);
    s.block([226, 216, 196], [0., -8., 18.6, 11.], y - 1., y + 0.36);
    s.post(
        [172, 196, 196],
        Vec2::new(0., -8.),
        &[(1.3, y + 0.3), (1.5, y + 1.)],
        9,
    );
    for x in [-9., -3., 3., 9.] {
        door(s, [x, 14.5], high(Vec2::new(x, 15.)), [1.4, 2.5]);
    }
    if tall {
        let (x, z, c) = (10.6, -15., [212, 176, 132]);
        s.block(c, [x, z, 4.8, 4.8], y - 2., y + 19.);
        s.block(tone(c, 14), [x, z, 5.3, 5.3], y + 17.6, y + 18.3);
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            s.block(c, [x + 2. * a, z + 2. * b, 0.8, 0.8], y + 18.9, y + 20.2);
        }
        s.block(c, [x, z, 2.2, 2.2], y + 18.9, y + 22.4);
        s.post(
            WHITE,
            Vec2::new(x, z),
            &[(1.1, y + 22.3), (0.9, y + 23.1), (0., y + 23.8)],
            8,
        );
        for k in 0..4 {
            s.placed(Vec2::new(x, z), 0.5 * PI * k as f32, |s| {
                for v in [7., 12.] {
                    s.patch(
                        tone(c, -34),
                        Vec3::new(0., y + v, 2.44),
                        Vec2::Y,
                        [-1.6, 1.6],
                        [0., 3.6],
                    );
                    s.patch(
                        tone(c, 10),
                        Vec3::new(0., y + v + 0.5, 2.5),
                        Vec2::Y,
                        [-1., 1.],
                        [0., 2.6],
                    );
                }
            });
        }
    }
    for i in 0..44 {
        let (a, b) = ((i % 7) as f32 - 3., (i / 7) as f32);
        let p = Vec2::new(17. * a + 3. * odd(i), -56. + 17. * b + 2. * odd(i + 60));
        if p.x.abs() < 21. && p.y > -25. && p.y < 32. || p.y > 36. {
            continue;
        }
        let v = high(p);
        let c = tone(WHITE, -((34. * odd(i + 120)) as i32));
        s.block(c, [p.x, p.y, 10., 9.], v - 1.6, v + 3.2 + 2. * odd(i + 180));
        s.ridged(
            [186, 106, 76],
            [p.x, p.y, 10.8, 10.],
            v + 3.1 + 2. * odd(i + 180),
            1.8,
        );
        door(s, [p.x + 1., p.y + 4.5], v, [1.1, 2.]);
    }
    folk(
        s,
        &[(-4., 20.), (-2., 21.), (6., 19.), (12., 24.), (0., -6.)],
        high(Vec2::new(0., 20.)),
    );
}

/// The arch of Caracalla at Tebessa. It's an arch on every side, so you can't be going the wrong way.
pub(super) fn arch(s: &mut Site) {
    let phase = s.phase.unwrap_or("open");
    let high = |p: Vec2| LOW + 0.6 + 0.1 * slow(p, 0.1);
    ground(s, [72., 66.], [30, 28], high, |p, _, _| {
        mix([206, 190, 156], [186, 168, 132], 0.5 + 0.8 * slow(p, 0.09))
    });
    let y = LOW + 0.6;
    let c: Colour = [222, 196, 148];
    for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        s.block(c, [3.9 * a, 3.9 * b, 3.1, 3.1], y - 0.7, y + 9.);
        for (u, v) in [(5.9, 3.), (5.9, 4.9), (3., 5.9), (4.9, 5.9)] {
            s.block(tone(c, -6), [u * a, v * b, 1., 1.], y - 0.5, y + 0.9);
            s.post(
                tone(c, 12),
                Vec2::new(u * a, v * b),
                &[(0.4, y + 0.8), (0.34, y + 8.)],
                8,
            );
            s.block(tone(c, 12), [u * a, v * b, 1., 1.], y + 7.9, y + 8.8);
        }
    }
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
            for i in 0..5 {
                // The round bit over the way through, in steps.
                let t = (i as f32 - 2.) / 2.5;
                let rise = (1. - t * t).sqrt();
                s.block(
                    c,
                    [0.94 * (i as f32 - 2.), 3.9, 0.95, 3.1],
                    y + 5. + 2.3 * rise,
                    y + 9.,
                );
            }
        });
    }
    s.block(tone(c, 8), [0., 0., 12.6, 12.6], y + 8.7, y + 9.7);
    s.block(c, [0., 0., 10.9, 10.9], y + 9.6, y + 11.6);
    s.block(tone(c, 8), [0., 0., 11.8, 11.8], y + 11.5, y + 12.1);
    if phase == "new" {
        for (a, b) in [(0., 1.), (0., -1.), (1., 0.), (-1., 0.)] {
            let (x, z) = (3.9 * a, 3.9 * b);
            for (u, v) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                s.post(
                    tone(c, 12),
                    Vec2::new(x + u, z + v),
                    &[(0.2, y + 12.), (0.17, y + 15.)],
                    6,
                );
            }
            s.block(c, [x, z, 2.8, 2.8], y + 14.9, y + 15.4);
            s.taper(c, [x, z, 2.8, 2.8], y + 15.3, y + 16.6, [0.2, 0.2]);
            s.post(
                [196, 142, 82],
                Vec2::new(x, z),
                &[(0.34, y + 12.), (0.3, y + 13.6), (0., y + 14.4)],
                7,
            );
        }
        folk(
            s,
            &[(2., 12.), (4., 13.), (-7., 10.), (10., 3.), (-12., -4.)],
            y,
        );
        for i in 0..8 {
            let p = Vec2::new(if i < 4 { -28. } else { 28. }, -40. + 24. * (i % 4) as f32);
            s.block([232, 222, 200], [p.x, p.y, 14., 11.], y - 0.5, y + 5.);
            s.ridged([186, 96, 68], [p.x, p.y, 15., 12.4], y + 4.9, 2.4);
            door(s, [p.x, p.y + 5.5], y, [1.5, 2.6]);
        }
    } else {
        for d in [-1., 1.] {
            let b: Colour = [196, 172, 132];
            s.block(b, [33. * d, 0., 54., 3.], y - 0.7, y + 9.);
            for i in 0..14 {
                s.block(
                    tone(b, 8),
                    [d * (8. + 3.9 * i as f32), 0.9, 1.9, 1.],
                    y + 8.9,
                    y + 10.2,
                );
            }
            s.block(tone(b, -6), [38. * d, 2., 9., 9.], y - 0.7, y + 13.);
            for (a, c) in [
                (-3.4, -3.4),
                (-3.4, 3.4),
                (3.4, -3.4),
                (3.4, 3.4),
                (0., 3.4),
                (0., -3.4),
            ] {
                s.block(
                    tone(b, 8),
                    [38. * d + a, 2. + c, 1.8, 1.8],
                    y + 12.9,
                    y + 14.2,
                );
            }
        }
        if phase == "gate" {
            for d in [-1., 1.] {
                s.block([186, 162, 126], [5. * d, 0., 1.2, 4.8], y - 0.4, y + 7.4);
            }
            s.block([186, 162, 126], [0., -5., 4.8, 1.2], y - 0.4, y + 7.4);
            s.block(OAK, [-1.2, 5.4, 2.3, 0.3], y - 0.2, y + 4.8);
            folk(s, &[(1., 9.), (3., 10.), (-20., 7.)], y);
            for i in 0..5 {
                folk(s, &[(-46. + 20. * i as f32 + 3., 0.)], y + 9.);
            }
        } else {
            for i in 0..8 {
                let p = Vec2::new(-46. + 13. * i as f32, -34. - 9. * odd(i));
                s.block(
                    tone(WHITE, -((26. * odd(i)) as i32)),
                    [p.x, p.y, 11., 11.],
                    y - 0.5,
                    y + 6. + 5. * odd(i + 20),
                );
            }
            for x in [-24., -14., 14., 24.] {
                bush(s, Vec2::new(x, 22.), y, 6., x as i32 as usize % 7);
            }
            folk(s, &[(0., 14.), (2., 15.), (-4., -12.), (9., 20.)], y);
        }
    }
}

/// Kbor Klib: three big blocks in a row, and stairs in between. Nobody's sure.
pub(super) fn kbor(s: &mut Site) {
    let new = s.phase == Some("shields");
    let high = |p: Vec2| LOW + 0.6 + 0.5 * slow(p, 0.05) * ease(28., 40., p.length());
    ground(s, [92., 84.], [56, 52], high, |p, _, _| {
        if !new && p.y > 34. && (1.1 * p.y).sin() > 0. {
            [172, 146, 96]
        } else {
            mix([196, 176, 112], [162, 156, 92], 0.5 + 0.8 * slow(p, 0.06))
        }
    });
    let y = LOW + 0.6;
    let c: Colour = if new {
        [226, 212, 178]
    } else {
        [192, 172, 138]
    };
    for (i, x) in [-15.6, 0., 15.6].into_iter().enumerate() {
        s.block(tone(c, -8), [x, 0., 13.4, 15.4], y - 0.7, y + 0.9);
        if new {
            s.block(c, [x, 0., 12., 14.], y + 0.8, y + 7.4);
            s.block(tone(c, 10), [x, 0., 13., 15.], y + 7.3, y + 8.2);
            for d in [-3.6, 0., 3.6] {
                s.placed(Vec2::new(x + d, 7.), 0., |s| {
                    let round: [Vec2; 10] =
                        std::array::from_fn(|k| Vec2::from_angle(TAU * k as f32 / 10.) * 1.2);
                    for w in round.windows(2) {
                        let (a, b) = (w[0], w[1]);
                        let m = 0.5 * (a.x.abs() + b.x.abs());
                        let v = [y + 4.4 + a.y.min(b.y), y + 4.4 + a.y.max(b.y)];
                        s.block(
                            tone(c, -26),
                            [0., 0.1, 2. * m.max(0.2), 0.3],
                            v[0],
                            v[1] + 0.02,
                        );
                    }
                });
            }
            s.block(tone(c, 6), [x, -1., 3., 3.], y + 8.1, y + 9.4);
        } else {
            s.block(c, [x, 0., 11.6, 13.4], y + 0.8, y + 3.4);
            let h = [1.8, 2.6, 1.2][i];
            s.block(tone(c, -6), [x - 1., -1., 8., 9.], y + 3.3, y + 3.4 + h);
            s.broken(tone(c, 4), [x + 1., 4.6, 8., 3.4], y + 3.3, 1.6);
        }
    }
    for x in [-7.8, 7.8] {
        for k in 0..7 {
            let h = if new {
                1.1 * (k + 1) as f32
            } else {
                0.5 * (k + 1) as f32
            };
            s.block(
                tone(c, 4 * (k % 2)),
                [x, 6. - 2. * k as f32, 3.8, 2.02],
                y - 0.6,
                y + h,
            );
        }
    }
    if new {
        folk(
            s,
            &[
                (-8., 11.),
                (-7., 12.),
                (8., 12.),
                (0., 16.),
                (3., 17.),
                (-14., 15.),
            ],
            y,
        );
        folk(s, &[(0., 1.)], y + 8.2);
    } else {
        for i in 0..s.steps(70, 44, 18) {
            let p = Vec2::new(-29. + 58. * odd(i), -14. + 28. * odd(i + 90));
            if p.y.abs() > 8.4 || p.x.abs() > 23. {
                s.boulder(
                    tone(c, (24. * odd(i)) as i32 - 12),
                    p,
                    high(p) - 0.3,
                    0.4 + 0.7 * odd(i + 180),
                );
            }
        }
        folk(s, &[(7., 15.), (9., 16.)], y);
        for i in 0..12 {
            let p = Vec2::new(-36. + 3. * i as f32, 24. + 6. * odd(i));
            s.boulder(WHITE, p, high(p), 0.5);
        }
    }
    for i in 0..16 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(82., 74.) * (0.66 + 0.3 * odd(i));
        bush(s, p, high(p), 4.6, i);
    }
}
