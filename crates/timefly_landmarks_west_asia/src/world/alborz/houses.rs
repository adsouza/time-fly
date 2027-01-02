//! Four lots of houses. One's yellow, one's red, one's got the best ceiling and one's only got one man in it.
use super::*;

/// Masuleh. It's on a hill so steep that they only had room for houses or a street. So the street's on the houses. If you jump, somebody
/// downstairs says excuse me.
pub(super) fn masuleh(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let rise = |z: f32| 62. * ((60. - z) / 130.).clamp(0., 1.);
    let high = |p: Vec2| {
        let up = (60. - p.y).clamp(-60., 200.);
        LOW + 4.
            + if up < 0. {
                0.04 * up
            } else if up < 130. {
                rise(p.y)
            } else {
                62. + 0.3 * (up - 130.)
            }
            + 3. * slow(p, 0.03) * ease(70., 120., p.x.abs())
    };
    ground(s, half, [140, 126], high, |p, _, _| {
        mix([92, 122, 72], [122, 146, 84], 0.5 + 0.9 * slow(p, 0.06))
    });
    let yellow: Colour = [226, 190, 112];
    let stairs: Colour = [176, 162, 142];
    let (rows, deep) = (11, 12.);
    for r in 0..rows {
        let z = 54. - deep * r as f32;
        let y = LOW + 4. + rise(z + 0.5 * deep);
        let up = LOW + 4. + rise(z - 0.5 * deep);
        let wide = 84. - 2.6 * (r as f32 - 4.).abs().powf(1.35);
        let n = (2. * wide / 11.) as usize;
        for i in 0..n {
            let k = i + 23 * r;
            let x = -wide + 11. * (i as f32 + 0.5) + 3. * (1.3 * r as f32).sin();
            if (i + 2 * r) % 9 == 4 {
                // A stairs, between. Everybody's got good knees.
                for j in 0..s.steps(8, 6, 3) {
                    let f = (j as f32 + 0.5) / s.steps(8, 6, 3) as f32;
                    s.block(
                        stairs,
                        [
                            x,
                            z + deep * (0.5 - f),
                            5.,
                            deep / s.steps(8, 6, 3) as f32 + 0.05,
                        ],
                        y - 5.,
                        y + (up - y) * f + 0.4,
                    );
                }
                continue;
            }
            let c = tone(
                if k % 5 == 3 { [236, 216, 176] } else { yellow },
                (k as i32 * 7) % 19 - 9,
            );
            // The roof's flat and it's exactly as high as next door's feet. That's the whole trick.
            let h = up - y + 0.3;
            s.block(c, [x, z - 1.5, 10.9, deep - 3.], y - 5., y + h);
            s.block(
                [156, 138, 112],
                [x, z - 1., 11., deep - 1.6],
                y + h,
                y + h + 0.35,
            );
            if s.near() {
                let front = z + 0.5 * deep - 3.;
                for u in [-3.2, 0., 3.2] {
                    s.patch(
                        [112, 72, 46],
                        Vec3::new(x + u, y + 2.7, front + 0.06),
                        Vec2::Y,
                        [-1.1, 1.1],
                        [0., 1.9],
                    );
                    s.block(
                        [206, 62, 62],
                        [x + u, front + 0.25, 1.9, 0.4],
                        y + 2.35,
                        y + 2.65,
                    );
                }
                s.patch(
                    [92, 60, 40],
                    Vec3::new(x + 2.6, y + 0.2, front + 0.06),
                    Vec2::Y,
                    [-0.6, 0.6],
                    [0., 1.9],
                );
            }
        }
        crowd(
            s,
            if now { 7 } else { 5 },
            [0., z + 4.2, 1.5 * wide, 2.],
            y + 0.65,
        );
    }
    // The mosque, with a bit of a green hat.
    let p = Vec2::new(8., 20.);
    let y = LOW + 4. + rise(20.);
    s.block([232, 212, 166], [p.x, p.y, 12., 11.], y - 3., y + 10.);
    s.post(
        [92, 146, 112],
        p,
        &[(3.4, y + 9.9), (3.2, y + 13.), (0., y + 17.)],
        10,
    );
    for i in 0..s.steps(190, 110, 26) {
        let p = Vec2::new(
            -170. + 340. * (0.618 * i as f32).fract(),
            -140. + 280. * (i as f32 + 0.5) / s.steps(190, 110, 26) as f32,
        );
        if !on(1.06 * p, half) || p.x.abs() < 92. && p.y > -78. && p.y < 74. {
            continue;
        }
        bush(s, p, high(p) - 0.3, 6. + 5. * odd(i), i);
    }
    // The tree at the top's the boss of all the trees.
    let p = Vec2::new(12., -138.);
    bush(s, p, high(p) - 0.3, 12., 1);
}

/// Abyaneh. It's all red because the ground is, and it's two thousand metres up. The ladies wear big white scarves with roses on. I kept
/// landing on them by mistake.
pub(super) fn abyaneh(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 170.];
    let high = |p: Vec2| {
        let up = (40. - p.y + 10. * (0.02 * p.x).sin()).max(-60.);
        LOW + 5.
            + if up < 0. {
                0.14 * up
            } else {
                0.36 * up.min(90.) + 0.62 * (up - 90.).max(0.)
            }
            + 2.4 * slow(p, 0.05) * ease(60., 130., up.abs())
    };
    ground(s, half, [146, 126], high, |p, _, _| {
        let red = mix([186, 102, 72], [156, 84, 62], 0.5 + 0.9 * slow(p, 0.05));
        let green = mix([96, 136, 72], [136, 160, 82], 0.5 + 0.9 * slow(p, 0.06));
        mix(red, green, ease(52., 66., p.y - 10. * (0.02 * p.x).sin()))
    });
    let red: Colour = [196, 112, 80];
    for r in 0..9 {
        for i in 0..15 {
            let k = i + 15 * r;
            let p = Vec2::new(
                -101. + 14.4 * i as f32 + 3. * odd(k),
                36. - 13. * r as f32
                    + 2.5 * odd(k + 50)
                    + 10. * (0.02 * (-101. + 14.4 * i as f32)).sin(),
            );
            if (i + r) % 7 == 3
                || p.x.abs() > 112. - 7. * (r as f32 - 2.).max(0.)
                || (p - Vec2::new(-22., -4.)).length() < 17.
            {
                continue;
            }
            let y = high(p);
            let h = 5.5 + 3.5 * odd(k + 9);
            let c = tone(red, (k as i32 * 7) % 23 - 11);
            s.block(c, [p.x, p.y, 11.6, 10.4], y - 6., y + h);
            s.block(
                tone(c, -18),
                [p.x, p.y, 12.2, 11.],
                y + h - 0.3,
                y + h + 0.12,
            );
            if s.near() {
                let f = p.y + 5.2;
                for u in [-3.4, 0., 3.4] {
                    s.patch(
                        [96, 64, 46],
                        Vec3::new(p.x + u, y + 3.3, f + 0.06),
                        Vec2::Y,
                        [-0.8, 0.8],
                        [0., 1.6],
                    );
                }
                if k % 3 == 0 {
                    // Wooden balconies. They lean out and gossip with each other.
                    s.block([126, 86, 60], [p.x, f + 0.9, 5., 1.8], y + 2.9, y + 3.2);
                    s.block([136, 96, 66], [p.x, f + 1.7, 5., 0.12], y + 3.2, y + 4.1);
                }
            }
        }
    }
    // The old mosque and its little dome, and the shrine with a blue pointy one.
    let p = Vec2::new(-22., -4.);
    let y = high(p);
    s.block(tone(red, 10), [p.x, p.y, 20., 17.], y - 6., y + 7.);
    s.light(
        SHADE,
        Vec3::new(p.x, y + 1., p.y + 8.56),
        Vec2::Y,
        [4., 5.],
        true,
    );
    s.dome_on(tone(red, 18), [p.x - 3., p.y - 2.], y + 6.9, 4., 3.);
    let p = Vec2::new(70., 52.);
    let y = high(p);
    s.block(tone(red, 14), [p.x, p.y, 16., 14.], y - 5., y + 6.5);
    s.post(SKY, p, &[(4.2, y + 6.4), (4.2, y + 8.4), (0., y + 16.)], 8);
    // A fort on the top, for when it was somebody else's turn to be cross.
    let p = Vec2::new(-64., -98.);
    let y = high(p);
    let h = if now { 5. } else { 9. };
    rooms(s, tone(red, -8), [p.x, p.y, 34., 26.], y - 3., 3. + h);
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.post(
            tone(red, -2),
            p + Vec2::new(17. * a, 13. * b),
            &[(3.6, y - 7.), (3., y + h + 1.)],
            s.steps(12, 9, 6),
        );
    }
    for i in 0..s.steps(90, 56, 16) {
        let p = Vec2::new(
            -170. + 340. * (0.618 * i as f32).fract(),
            70. + 62. * odd(i),
        );
        if on(1.06 * p, half) && (p - Vec2::new(70., 52.)).length() > 16. {
            bush(s, p, high(p) - 0.3, 5. + 4. * odd(i), i);
        }
    }
    for i in 0..if now { 18 } else { 24 } {
        let p = Vec2::new(
            -84. + 9.4 * (i % 18) as f32,
            50. + 6. * (i / 18) as f32 + 10. * (0.02 * (-84. + 9.4 * (i % 18) as f32)).sin(),
        );
        let y = high(p);
        crowd(s, 1, [p.x, p.y, 0.3, 0.3], y);
        if s.near() && i % 2 == 0 {
            s.boulder([244, 236, 232], p + Vec2::new(1.4, 0.), y + 0.5, 0.45);
            s.boulder([86, 112, 92], p + Vec2::new(1.4, 0.), y - 0.1, 0.5);
        }
    }
    let p = Vec2::new(-150., 40.);
    bush(s, p, high(p), 14., 1);
}

/// The Borujerdi House, in Kashan. A man called Borujerdi was getting married, and the bride's family had a very good house. So he rang the
/// same builder and said one like that, please, but with more roof.
pub(super) fn borujerdi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [95., 95.];
    flat(s, half, 3., dust);
    let y = LOW + 3.;
    let c: Colour = [224, 192, 146];
    s.block(tone(c, 12), [0., 0., 34., 62.], y - 1., y + 0.6);
    let y = y + 0.6;
    // The yard, with a pond, and everybody's rooms looking at it.
    for k in [-1., 1.] {
        s.block(tone(c, -5), [15. * k, 9., 6., 38.], y - 1., y + 6.);
        for i in 0..if s.near() { 7 } else { 0 } {
            s.light(
                tone(c, -58),
                Vec3::new(11.95 * k, y + 0.8, -7. + 5.2 * i as f32),
                -Vec2::X * k,
                [3.2, 4.2],
                true,
            );
        }
    }
    s.block(tone(c, -3), [0., 28., 34., 6.], y - 1., y + 6.5);
    s.light(SHADE, Vec3::new(5., y, 31.06), Vec2::Y, [2.6, 3.8], true);
    s.block([196, 190, 176], [0., 9., 7., 21.], y - 0.2, y + 0.5);
    s.block([86, 156, 166], [0., 9., 5.8, 19.8], y, y + 0.54);
    for (x, z) in [(-6., 2.), (6., 2.), (-6., 16.), (6., 16.)] {
        bush(s, Vec2::new(x, z), y, 3.5 + odd(x.abs() as usize), 1);
    }
    // The big hall. The roof's got a lantern with six ears, and that's how the light comes in without the sun.
    s.block(c, [0., -18., 30., 17.], y - 1., y + 9.5);
    s.block(tone(c, 9), [0., -10.5, 17., 3.], y - 1., y + 12.);
    s.light(
        tone(c, -50),
        Vec3::new(0., y + 0.5, -8.94),
        Vec2::Y,
        [9., 9.5],
        true,
    );
    s.light(
        SHADE,
        Vec3::new(0., y + 0.5, -8.88),
        Vec2::Y,
        [3., 4.4],
        true,
    );
    for k in [-1., 1.] {
        for t in 0..2 {
            s.light(
                tone(c, -54),
                Vec3::new(11.6 * k, y + 0.6 + 4.6 * t as f32, -9.44),
                Vec2::Y,
                [4., 3.8],
                true,
            );
        }
    }
    let p = Vec2::new(0., -19.);
    s.post(
        tone(c, 6),
        p,
        &[(6.2, y + 9.4), (5.9, y + 11.)],
        s.steps(24, 16, 8),
    );
    s.dome_on(tone(c, 12), [p.x, p.y], y + 10.9, 5.8, 3.8);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        let d = Vec2::from_angle(a);
        s.placed(p + 4.3 * d, a - 0.5 * PI, |s| {
            s.block(tone(c, 9), [0., 0., 3., 2.4], y + 10., y + 13.);
            s.dome_on(tone(c, 15), [0., 0.], y + 12.9, 1.5, 1.1);
            s.light(
                SHADE,
                Vec3::new(0., y + 11., 1.26),
                Vec2::Y,
                [1.5, 1.8],
                true,
            );
        });
    }
    s.post(
        tone(c, 6),
        p,
        &[
            (2.5, y + 14.2),
            (2.4, y + 16.),
            (1.4, y + 17.2),
            (0., y + 17.8),
        ],
        s.steps(14, 10, 6),
    );
    // The wind towers. They go up to get it and down to give it to you.
    for (x, z, h) in [(-12.4, -24.5, 20.), (12.4, -24.5, 20.), (13.5, 28., 16.)] {
        s.block(tone(c, 4), [x, z, 4.6, 3.8], y - 1., y + h);
        s.block(tone(c, 12), [x, z, 5.2, 4.4], y + h - 0.1, y + h + 0.6);
        for k in [-1., 1.] {
            for j in [-1.4, 0., 1.4] {
                s.patch(
                    SHADE,
                    Vec3::new(x + j, y + h - 6., z + 1.96 * k),
                    Vec2::Y * k,
                    [-0.45, 0.45],
                    [0., 5.],
                );
            }
        }
    }
    for i in 0..46 {
        let a = TAU * i as f32 / 46.;
        let p = Vec2::from_angle(a) * (50. + 30. * odd(i));
        if p.x.abs() < 24. && p.y.abs() < 40. || !on(1.08 * p, half) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 8);
        s.block(c, [p.x, p.y, 10., 9.], y - 1.6, y + 3.8 + odd(i + 4));
        s.dome_on(tone(c, 7), [p.x, p.y], y + 3.7 + odd(i + 4), 2.8, 1.9);
    }
    crowd(s, if now { 12 } else { 8 }, [0., 9., 20., 32.], y);
}

/// The palace at Ramsar. It was the Shah's holiday house, and it's only got a few rooms, and it's got a garden the size of a town. He
/// only wanted to hear the sea.
pub(super) fn ramsar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 150.];
    let high = |p: Vec2| {
        LOW + 3.
            + 26. * ease(-50., -140., p.y + 12. * slow(p, 0.02))
            + 1.5 * slow(p, 0.04) * ease(-40., -70., p.y)
    };
    ground(s, half, [120, 110], high, |p, _, _| {
        let lawn = mix([112, 156, 78], [136, 172, 92], 0.5 + 0.9 * slow(p, 0.05));
        let path = (p.x.abs() - 5. + 60. * ease(-16., -20., p.y))
            .min((p.y - 14.).abs() - 4. + 60. * ease(66., 72., p.x.abs()))
            .min((p - Vec2::new(0., 64.)).length() - 19.);
        mix(
            [222, 206, 176],
            mix(lawn, [72, 106, 62], ease(-44., -66., p.y)),
            ease(0., 2., path),
        )
    });
    let y = LOW + 3.;
    let white: Colour = [236, 232, 222];
    s.block(tone(white, -14), [0., -8., 36., 22.], y - 1., y + 1.4);
    let lo = y + 1.4;
    s.block(white, [0., -9., 31., 17.], lo - 1., lo + 6.6);
    s.block(tone(white, 7), [0., -9., 32.6, 18.6], lo + 6.5, lo + 7.3);
    s.taper(
        [172, 92, 70],
        [0., -9., 31., 17.],
        lo + 7.2,
        lo + 10.6,
        [17., 4.],
    );
    s.block(tone(white, 4), [0., 1.5, 13., 5.], lo + 5.8, lo + 7.2);
    s.ridged(tone(white, 9), [0., 1.5, 13.6, 5.6], lo + 7.1, 1.9);
    for i in 0..4 {
        s.post(
            white,
            Vec2::new(-5. + 10. * i as f32 / 3., 3.2),
            &[(0.62, lo), (0.5, lo + 5.2), (0.8, lo + 5.8)],
            s.steps(12, 9, 6),
        );
    }
    s.light(SHADE, Vec3::new(0., lo, -0.44), Vec2::Y, [2.6, 4.2], true);
    for k in [-1., 1.] {
        for i in 0..2 {
            s.light(
                [92, 112, 122],
                Vec3::new(k * (8.8 + 4. * i as f32), lo + 1.2, -0.44),
                Vec2::Y,
                [2., 3.8],
                true,
            );
        }
        for i in 0..3 {
            s.light(
                [92, 112, 122],
                Vec3::new(15.56 * k, lo + 1.2, -14. + 5. * i as f32),
                Vec2::X * k,
                [2., 3.8],
                true,
            );
        }
        // A lion each side. They're marble, so they're very good at it.
        let p = Vec2::new(5.4 * k, 9.);
        s.block(tone(white, -16), [p.x, p.y, 1.6, 3.4], y - 0.5, y + 1.3);
        s.taper(white, [p.x, p.y, 0.9, 2.6], y + 1.2, y + 2.3, [0.7, 2.2]);
        s.boulder(tone(white, 5), p + Vec2::new(0., 1.2), y + 2., 0.6);
        for i in 0..5 {
            s.post(
                tone([66, 106, 66], (i * 5) % 9 - 4),
                Vec2::new(9.5 * k, 24. + 13. * i as f32),
                &[
                    (1.3, y - 0.5),
                    (1.5, y + 2.),
                    (0., y + 7. + if now { 3. } else { 0. }),
                ],
                7,
            );
        }
        for i in 0..4 {
            palm(
                s,
                Vec2::new(k * (26. + 11. * i as f32), 22.),
                y,
                6. + if now { 4. } else { 0. } + 2. * odd(i),
            );
        }
    }
    for i in 0..5 {
        s.block(
            tone(white, -6),
            [0., 5.6 - 0.4 * i as f32 + 1., 11., 0.45],
            y - 0.5,
            y + 0.3 * (i + 1) as f32,
        );
    }
    s.post(
        tone(white, -8),
        Vec2::new(0., 64.),
        &[(9., y - 1.), (9., y + 0.9)],
        s.steps(32, 20, 10),
    );
    s.post(
        [86, 156, 172],
        Vec2::new(0., 64.),
        &[(8.2, y), (8.2, y + 0.94)],
        s.steps(32, 20, 10),
    );
    s.post(
        white,
        Vec2::new(0., 64.),
        &[
            (0.9, y),
            (0.5, y + 2.4),
            (2.2, y + 2.9),
            (0.4, y + 3.),
            (0.3, y + 4.2),
            (1.1, y + 4.5),
            (0., y + 5.1),
        ],
        12,
    );
    for i in 0..s.steps(190, 110, 26) {
        let p = Vec2::new(
            -150. + 300. * (0.618 * i as f32).fract(),
            -130. + 260. * (i as f32 + 0.5) / s.steps(190, 110, 26) as f32,
        );
        if !on(1.06 * p, half) || p.y > -34. && (p.x.abs() < 74. || i % 2 == 0) {
            continue;
        }
        bush(s, p, high(p) - 0.3, 7. + 6. * odd(i), i);
    }
    // One very big tree, so you know where up stops.
    let p = Vec2::new(-96., -20.);
    bush(s, p, high(p) - 0.3, 31., 1);
    for i in 0..10 {
        // Orange trees. You can smell them from the sea, so the ships know when it's Tuesday.
        let p = Vec2::new(-60. + 30. * (i % 5) as f32, if i < 5 { 40. } else { 88. });
        if p.x.abs() < 20. {
            continue;
        }
        bush(s, p, y, 4., 1);
        for k in 0..if s.near() { 6 } else { 0 } {
            let a = TAU * k as f32 / 6.;
            s.boulder(
                [242, 146, 46],
                p + 1.15 * Vec2::from_angle(a),
                y + 2.3 + 0.5 * odd(k),
                0.28,
            );
        }
    }
    crowd(s, if now { 12 } else { 4 }, [0., 40., 8., 46.], y);
}
