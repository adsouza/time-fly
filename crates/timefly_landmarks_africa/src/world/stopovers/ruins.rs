//! Two that have been left: one smells, and one doesn't.
use super::*;

/// The fish works at Lixus. The water's at `+z`.
pub(super) fn lixus(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let wet = phase != "quiet";
    let shore = |p: Vec2| p.y - 40. - 3. * (0.06 * p.x).sin();
    let high = |p: Vec2| {
        let bank = ease(3., -5., shore(p));
        LOW + 0.1
            + 1.7 * if wet { bank } else { 1. }
            + 15. * ease(-16., -84., p.y)
            + 0.4 * slow(p, 0.08) * bank
    };
    ground(s, [116., 100.], [90, 78], high, |p, _, _| {
        if shore(p) > 0. {
            return if wet {
                mix([86, 136, 142], [66, 112, 126], shore(p) / 30.)
            } else {
                mix([116, 136, 82], [146, 146, 96], 0.5 + 0.8 * slow(p, 0.1))
            };
        }
        mix([142, 146, 86], [186, 166, 116], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = LOW + 1.9;
    let stone: Colour = [206, 186, 148];
    if phase == "first" {
        for i in 0..7 {
            let p = Vec2::new(-34. + 11. * i as f32, -6. - 9. * odd(i));
            let v = high(p);
            s.block([222, 206, 172], [p.x, p.y, 7., 5.], v - 0.9, v + 3.);
            door(s, [p.x, p.y + 2.5], v, [1., 1.9]);
        }
        ship(s, Vec2::new(-14., 52.), 0.3);
        ship(s, Vec2::new(26., 56.), 2.9);
        for i in 0..6 {
            let p = Vec2::new(-8. + 2. * i as f32, 30.);
            s.post(
                [186, 112, 76],
                p,
                &[
                    (0.16, y - 0.1),
                    (0.34, y + 0.5),
                    (0.16, y + 1.),
                    (0.2, y + 1.1),
                ],
                7,
            );
        }
        folk(s, &[(-9., 27.), (0., 26.), (4., 32.), (14., 20.)], y);
    } else {
        // Each of those is a bath for fish. You put in a fish, and some salt, and another fish, and you wait till it's sauce.
        for block in 0..3 {
            for i in 0..10 {
                let (x, z) = (
                    -38. + 30. * block as f32 + 4.6 * (i % 5) as f32,
                    6. + 4.8 * (i / 5) as f32,
                );
                let low = !wet && odd(i + 10 * block) < 0.3;
                let h = if low { 0.5 } else { 1.1 };
                for (a, b, l, w) in [
                    (0., -2.2, 4.8, 0.5),
                    (0., 2.2, 4.8, 0.5),
                    (-2.15, 0., 0.5, 4.4),
                    (2.15, 0., 0.5, 4.4),
                ] {
                    s.block(stone, [x + a, z + b, l, w], y - 0.6, y + h);
                }
                let fill: Colour = match (wet, i % 3) {
                    (true, 0) => [232, 228, 216],
                    (true, _) => [132, 92, 62],
                    _ => [126, 136, 82],
                };
                s.block(fill, [x, z, 4., 4.], y - 0.5, y + 0.7 * h);
            }
        }
        if wet {
            for block in 0..3 {
                let x = -28.8 + 30. * block as f32;
                let z = -4.;
                s.block([226, 212, 182], [x, z, 25., 7.], y - 0.8, y + 4.);
                s.ridged([186, 102, 72], [x, z, 26.4, 8.6], y + 3.9, 2.4);
                for i in 0..4 {
                    door(s, [x - 9. + 6. * i as f32, z + 3.5], y, [1.5, 2.5]);
                }
            }
            ship(s, Vec2::new(-14., 52.), 0.3);
            for i in 0..s.steps(24, 24, 8) {
                let p = Vec2::new(-30. + 2.4 * i as f32, 24. + 3. * (i % 2) as f32);
                s.post(
                    [192, 122, 86],
                    p,
                    &[
                        (0.14, y - 0.1),
                        (0.3, y + 0.5),
                        (0.14, y + 1.),
                        (0.18, y + 1.1),
                    ],
                    6,
                );
            }
            folk(
                s,
                &[
                    (-26., 20.),
                    (-10., 21.),
                    (4., 20.),
                    (22., 20.),
                    (30., 28.),
                    (0., 30.),
                ],
                y,
            );
        } else {
            for block in 0..3 {
                let x = -28.8 + 30. * block as f32;
                s.broken(stone, [x, -7.4, 25., 0.9], y - 0.8, 1.8);
                s.broken(stone, [x - 12.4, -4., 0.9, 7.], y - 0.8, 1.4);
            }
            folk(s, &[(2., 24.), (3.4, 25.)], y);
            cow(s, Vec2::new(-20., 52.), 1., high(Vec2::new(-20., 52.)), 1);
            cow(s, Vec2::new(-10., 60.), 2.4, high(Vec2::new(-10., 60.)), 0);
        }
    }
    wood(s, [112., 96.], 90, 7., high, |p| {
        shore(p) > -14. || p.y > -18. && p.x.abs() < 54.
    });
}

/// A round ship from Tyre, or it might be from Rome. It's got a horse on the front.
fn ship(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let side = [
            (-7., 0.),
            (-5., 1.9),
            (4., 2.1),
            (7.4, 0.),
            (4., -2.1),
            (-5., -1.9),
        ];
        let lo = LOW - 0.3;
        s.polygon(OAK, &side.map(Vec2::from), lo, lo + 2.);
        s.rod(
            [126, 82, 56],
            Vec3::new(6.8, lo + 1.6, 0.),
            Vec3::new(8., lo + 4., 0.),
            0.24,
        );
        s.rod(
            [126, 82, 56],
            Vec3::new(8., lo + 4., 0.),
            Vec3::new(8.9, lo + 3.7, 0.),
            0.2,
        );
        s.rod(
            OAK,
            Vec3::new(0., lo + 1.8, 0.),
            Vec3::new(0., lo + 9., 0.),
            0.16,
        );
        s.block([232, 220, 190], [0.3, 0., 0.14, 6.4], lo + 4., lo + 8.4);
        folk(s, &[(-3., 0.4), (3., -0.4)], lo + 2.);
    });
}

/// El Gour: a big round cake of stones, and somebody under it.
pub(super) fn gour(s: &mut Site) {
    let round = s.phase == Some("round");
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.06) * ease(20., 30., p.length());
    ground(s, [84., 76.], [52, 48], high, |p, _, _| {
        mix([206, 166, 112], [172, 152, 92], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = LOW + 0.5;
    let c: Colour = if round {
        [222, 204, 166]
    } else {
        [186, 162, 126]
    };
    let steps = if round { 6 } else { 4 };
    for i in 0..steps {
        let r = 20. - 1.1 * i as f32;
        let lo = y + 0.8 * i as f32 - if i == 0 { 0.6 } else { 0.05 };
        s.post(
            tone(c, 8 * (i % 2)),
            Vec2::ZERO,
            &[(r, lo), (r, y + 0.8 * (i + 1) as f32)],
            40,
        );
    }
    if round {
        s.post(
            tone(c, -6),
            Vec2::ZERO,
            &[
                (14., y + 4.7),
                (10.6, y + 6.6),
                (5.4, y + 8.4),
                (0., y + 9.2),
            ],
            24,
        );
    } else {
        s.post(
            [156, 152, 92],
            Vec2::ZERO,
            &[(16., y + 3.1), (12., y + 4.2), (6., y + 4.9), (0., y + 5.1)],
            18,
        );
        for i in 0..s.steps(50, 30, 12) {
            let p = Vec2::from_angle(TAU * odd(i)) * (19. + 7. * odd(i + 60));
            s.boulder(
                tone(c, (24. * odd(i)) as i32 - 12),
                p,
                high(p) - 0.3,
                0.4 + 0.4 * odd(i + 120),
            );
        }
    }
    // A table, on the sunrise side. On the longest day you stand on top and it's pointing at the sun.
    let at = Vec2::new(26., -16.);
    s.placed(at, 0.55, |s| {
        s.block(
            c,
            [0., 0., 7., 5.],
            y - 0.5,
            y + if round { 1.2 } else { 0.7 },
        );
        if round {
            s.block(tone(c, 8), [0., 0., 5.8, 3.8], y + 1.1, y + 1.7);
        }
    });
    if round {
        for i in 0..s.steps(24, 14, 0) {
            let p = Vec2::from_angle(0.7 + 0.09 * i as f32) * (26. + 3. * odd(i));
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        folk(s, &[(8., 28.), (-22., 18.)], y);
        for i in 0..5 {
            let p = Vec2::new(-34. + 6. * i as f32, 38. + 6. * odd(i));
            cow(s, p, i as f32, high(p), i);
        }
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(70., 62.) * (0.7 + 0.26 * odd(i));
        bush(s, p, high(p), 5.5, i);
    }
}
