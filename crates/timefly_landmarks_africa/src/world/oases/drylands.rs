//! Sand, and what people put on it.
use super::*;

/// The lagoon at Khnifiss. The water's at `+z` and the dunes are behind you, moving.
pub(super) fn khnifiss(s: &mut Site) {
    let phase = s.phase.unwrap_or("pink");
    let shore = |p: Vec2| p.y - 16. - 7. * (0.045 * p.x).sin();
    let isle = |p: Vec2| ((p - Vec2::new(-26., 58.)) / Vec2::new(24., 9.)).length();
    let dune = |p: Vec2| (0.11 * p.y + 1.1 * (0.045 * p.x).sin()).sin().max(-0.4);
    let high = |p: Vec2| {
        let up = ease(4., -6., shore(p));
        LOW + 0.1
            + 1.5 * up
            + 4.6 * ease(-12., -44., shore(p)) * (0.6 + dune(p))
            + 1.4 * ease(1., 0.6, isle(p)) * f32::from(phase == "pink")
    };
    ground(s, [116., 100.], [116, 100], high, |p, y, _| {
        if y < LOW + 0.4 {
            return mix([92, 162, 162], [62, 126, 142], shore(p) / 50.);
        }
        mix([232, 202, 152], [216, 178, 126], 0.5 + 0.9 * dune(p))
    });
    let y = LOW + 1.6;
    let at = Vec2::new(8., -4.);
    match phase {
        "tower" => {
            s.block([206, 182, 142], [at.x, at.y, 8.6, 8.6], y - 1., y + 1.2);
            s.taper(
                [216, 192, 152],
                [at.x, at.y, 8., 8.],
                y + 1.1,
                y + 10.,
                [7.6, 7.6],
            );
            for i in 0..4 {
                for d in [-1., 1.] {
                    let u = -3. + 2. * i as f32;
                    s.block(
                        [206, 182, 142],
                        [at.x + u, at.y + 3.5 * d, 1., 0.7],
                        y + 9.9,
                        y + 11.,
                    );
                    s.block(
                        [206, 182, 142],
                        [at.x + 3.5 * d, at.y + u, 0.7, 1.],
                        y + 9.9,
                        y + 11.,
                    );
                }
            }
            door(s, [at.x, at.y + 4.], y + 1.2, [1.3, 2.3]);
            s.rod(
                OAK,
                Vec3::new(at.x, y + 9.9, at.y),
                Vec3::new(at.x, y + 15., at.y),
                0.1,
            );
            s.block(
                [226, 72, 56],
                [at.x + 1.3, at.y, 2.4, 0.08],
                y + 13.2,
                y + 14.8,
            );
            s.placed(Vec2::new(-26., 50.), 0.3, |s| {
                let hull = [(-9., 1.6), (6., 2.4), (9.6, 0.), (6., -2.4), (-9., -1.6)];
                s.polygon(OAK, &hull.map(Vec2::from), LOW - 0.3, LOW + 2.6);
                for x in [-3.6, 3.4] {
                    s.rod(
                        OAK,
                        Vec3::new(x, LOW + 2.4, 0.),
                        Vec3::new(x, LOW + 11., 0.),
                        0.16,
                    );
                    s.block(WHITE, [x + 0.3, 0., 0.14, 6.4], LOW + 4.6, LOW + 10.);
                }
            });
            for i in 0..4 {
                camel(
                    s,
                    Vec2::new(-20. + 5. * i as f32, 2.),
                    0.4 * i as f32,
                    high(Vec2::new(-20. + 5. * i as f32, 2.)),
                );
            }
            folk(s, &[(4., 6.), (7., 8.), (11., 5.), (-8., 4.)], y);
        }
        "sand" => {
            s.broken([206, 182, 142], [at.x, at.y, 8., 8.], y - 1., 2.4);
            s.post(
                [226, 192, 140],
                at + Vec2::new(-3., -2.),
                &[(8., y - 0.6), (5.4, y + 1.), (0., y + 2.2)],
                12,
            );
            for i in 0..7 {
                let p = Vec2::new(-30. + 11. * i as f32, 27.);
                bird(s, [236, 232, 226], p, i as f32, LOW + 0.1, 0.5);
            }
        }
        _ => {
            for i in 0..s.steps(110, 70, 0) {
                // That's what shrimps do to you. Nobody's tried it with people.
                let p = Vec2::new(-48. + 84. * odd(i), 27. + 15. * odd(i + 140));
                bird(s, [242, 156, 162], p, 6. * odd(i + 280), LOW + 0.1, 1.1);
            }
            for i in 0..s.steps(40, 24, 0) {
                let a = Vec2::from_angle(TAU * odd(i)) * odd(i + 60).sqrt();
                let p = Vec2::new(-26. + 17. * a.x, 58. + 6. * a.y);
                s.boulder([196, 172, 132], p, high(p) - 0.1, 0.36);
                if i % 2 == 0 {
                    bird(s, [242, 156, 162], p, a.x, high(p) + 0.2, 0.3);
                }
            }
            for (i, x) in [32., 39., 45.].into_iter().enumerate() {
                let p = Vec2::new(x, 21. + 2. * i as f32);
                let c = [[62, 122, 176], [226, 226, 216], [62, 146, 116]][i];
                s.placed(p, 1.2, |s| {
                    let hull = [(-3., 0.7), (1.6, 0.9), (3.4, 0.), (1.6, -0.9), (-3., -0.7)];
                    s.polygon(c, &hull.map(Vec2::from), LOW, LOW + 0.9 + 0.1 * i as f32);
                });
            }
            folk(s, &[(28., 9.), (30., 10.)], y);
        }
    }
}

/// The oasis at Tighmert. The old house's gate is at `+z`.
pub(super) fn tighmert(s: &mut Site) {
    let trade = s.phase == Some("caravan");
    let high = |p: Vec2| LOW + 0.5 + 0.4 * slow(p, 0.07);
    ground(s, [106., 92.], [66, 58], high, |p, _, _| {
        let c = mix([212, 172, 122], [196, 156, 106], 0.5 + 0.8 * slow(p, 0.07));
        let green = ease(0.5, 0.2, (p.y / 46.).abs()) * ease(26., 40., p.x.abs());
        mix(c, [126, 142, 82], green)
    });
    let y = high(Vec2::ZERO);
    let c = MUD;
    for (x, z, l, w) in [
        (0., -17., 40., 4.),
        (-18., 0., 4., 30.),
        (18., 0., 4., 30.),
        (-11.5, 17., 17., 4.),
        (11.5, 17., 17., 4.),
    ] {
        s.block(c, [x, z, l, w], y - 0.7, y + 5.);
    }
    s.block(tone(c, 8), [0., 17., 7., 4.6], y + 3.4, y + 6.4);
    for (x, z) in [(-18., -17.), (18., -17.), (-18., 17.), (18., 17.)] {
        s.taper(tone(c, 6), [x, z, 7., 7.], y - 0.7, y + 9.4, [5.6, 5.6]);
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            s.taper(
                WHITE,
                [x + 2.3 * a, z + 2.3 * b, 1., 1.],
                y + 9.3,
                y + 10.7,
                [0.2, 0.2],
            );
        }
        door(s, [x, z + 3.1], y + 6.2, [0.6, 1.]);
    }
    for x in [-14., -9., 9., 14.] {
        door(s, [x, 19.], y + 2.6, [0.6, 0.8]);
    }
    if trade {
        for i in 0..s.steps(14, 9, 4) {
            let p = Vec2::new(-46. + 6.4 * i as f32, 33. + 3. * (0.5 * i as f32).sin());
            camel(s, p, 0.1, high(p));
            if i % 2 == 0 {
                folk(s, &[(p.x + 2.4, p.y + 1.)], high(p));
            }
            if i % 3 == 0 {
                s.block(
                    [236, 232, 222],
                    [p.x + 0.3, p.y + 1.5, 1.3, 0.5],
                    high(p) + 1.2,
                    high(p) + 1.9,
                );
            }
        }
        for i in 0..4 {
            let p = Vec2::new(-30. + 16. * i as f32, 50.);
            tent(s, [226, 206, 166], p, high(p));
        }
        folk(s, &[(-3., 24.), (1., 23.), (5., 26.)], y);
    } else {
        folk(s, &[(0., 24.), (2., 25.)], y);
        camel(s, Vec2::new(14., 27.), 2.8, high(Vec2::new(14., 27.)));
        s.block([92, 126, 152], [6., 21.6, 2.2, 0.2], y + 0.8, y + 1.9);
        s.rod(
            OAK,
            Vec3::new(6., y - 0.3, 21.5),
            Vec3::new(6., y + 0.9, 21.5),
            0.07,
        );
    }
    palms(s, [100., 86.], 150, high, |p| {
        p.x.abs() < 30. && p.y > -28. || p.y > 24. && p.x.abs() < 60.
    });
}

/// Aghem n'Draa: a round stone cupboard with a ditch. The way in's at `+z`.
pub(super) fn aghem(s: &mut Site) {
    let full = s.phase == Some("full");
    let high = |p: Vec2| {
        let r = p.length();
        let ditch = ease(21., 23., r)
            * ease(29., 27., r)
            * if p.x.abs() < 2.4 && p.y > 0. { 0. } else { 1. };
        LOW + 2.4 - if full { 1.9 } else { 0.9 } * ditch + 0.3 * slow(p, 0.06)
    };
    ground(s, [82., 76.], [92, 86], high, |p, _, _| {
        mix([226, 176, 116], [212, 158, 102], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 2.4;
    let c: Colour = [186, 122, 82];
    let n = 20;
    let at = |i: usize, r: f32| Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32 + 0.5 * PI) * r;
    for i in 0..n - 1 {
        let h = if full || odd(i) > 0.5 {
            7.
        } else {
            2.4 + 3.6 * odd(i + 30)
        };
        s.walling(
            tone(c, (14. * odd(i)) as i32 - 7),
            [at(i, 17.5), at(i + 1, 17.5)],
            1.6,
            [y - 1., y + h],
        );
    }
    for k in [3, 9, 15] {
        let p = at(k, 17.8);
        let top = if full || k == 9 { 9.4 } else { 4.6 };
        s.post(tone(c, 10), p, &[(2.6, y - 1.), (2., y + top)], 10);
    }
    let cells = if full { 16 } else { 11 };
    for i in 0..cells {
        let a = Vec2::from_angle(TAU * (i as f32 + 0.5) / 16. + 0.5 * PI + 0.2);
        let p = 12.6 * a;
        s.placed(p, a.to_angle(), |s| {
            s.block(
                tone(c, if i % 2 == 0 { 14 } else { 4 }),
                [0., 0., 5.4, 4.],
                y - 0.5,
                y + if full { 4. } else { 1.4 + 2. * odd(i + 60) },
            );
        });
    }
    if full {
        for i in 0..8 {
            let p = Vec2::from_angle(0.8 * i as f32) * (3. + 2. * odd(i));
            s.post(
                [202, 122, 82],
                p,
                &[(0.3, y - 0.1), (0.55, y + 0.7), (0.25, y + 1.3)],
                7,
            );
        }
        for i in 0..6 {
            let p = Vec2::new(5. + 5. * i as f32, 40. + 2. * odd(i));
            camel(s, p, 3.1, high(p));
            s.block(
                [126, 76, 46],
                [p.x - 0.2, p.y, 1.1, 1.3],
                high(p) + 1.3,
                high(p) + 2.,
            );
        }
        folk(
            s,
            &[(0., 34.), (2., 37.), (-3., 38.), (0., 6.), (-2., 3.)],
            y,
        );
    } else {
        for i in 0..s.steps(40, 26, 10) {
            let p = Vec2::from_angle(TAU * odd(i)) * (18. + 6. * odd(i + 50));
            s.boulder(
                tone(c, (24. * odd(i)) as i32 - 12),
                p,
                high(p) - 0.3,
                0.4 + 0.5 * odd(i + 100),
            );
        }
        s.post(
            [222, 172, 114],
            Vec2::new(-11., -8.),
            &[(8., y - 0.4), (5., y + 1.6), (0., y + 2.6)],
            12,
        );
        folk(s, &[(3., 38.), (4.6, 39.)], y);
    }
    for i in 0..9 {
        let p = Vec2::from_angle(2.4 * i as f32) * (52. + 18. * odd(i));
        bush(s, p, high(p), 2.8, i);
    }
}

/// The Medracen: sixty columns and a flight of steps that goes all the way round.
pub(super) fn medracen(s: &mut Site) {
    let new = s.phase == Some("king");
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.05) * ease(30., 42., p.length());
    ground(s, [96., 88.], [56, 52], high, |p, _, _| {
        mix([212, 176, 126], [172, 156, 96], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 0.5;
    let c: Colour = if new {
        [226, 206, 166]
    } else {
        [206, 172, 128]
    };
    s.post(
        tone(c, -8),
        Vec2::ZERO,
        &[(29.5, y - 0.7), (29.5, y + 0.8)],
        60,
    );
    s.post(c, Vec2::ZERO, &[(28.4, y + 0.7), (28.4, y + 4.4)], 60);
    s.post(
        tone(c, 8),
        Vec2::ZERO,
        &[(29.3, y + 4.2), (29.3, y + 5.2)],
        60,
    );
    for i in 0..s.steps(60, 60, 30) {
        let p = Vec2::from_angle(TAU * i as f32 / s.steps(60, 60, 30) as f32) * 28.5;
        s.post(tone(c, 12), p, &[(0.5, y + 0.7), (0.4, y + 4.3)], 6);
    }
    let n = s.steps(23, 12, 6);
    for i in 0..n {
        let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let r = 28.6 - 23. * t;
        s.post(
            tone(c, 6 * (i % 2) as i32),
            Vec2::ZERO,
            &[(r, y + 5. + 13.5 * t), (r, y + 5. + 13.5 * u)],
            48,
        );
    }
    if new {
        for i in 0..s.steps(30, 18, 0) {
            let p = Vec2::new(-34. + 2.4 * i as f32, 38. + 3. * odd(i));
            folk(s, &[(p.x, p.y)], high(p));
        }
        s.block(tone(c, -4), [33., 0., 7., 11.], y - 0.5, y + 1.);
    } else {
        for i in 0..s.steps(70, 40, 16) {
            let p = Vec2::from_angle(TAU * odd(i)) * (30. + 7. * odd(i + 80));
            s.boulder(
                tone(c, (20. * odd(i)) as i32 - 10),
                p,
                high(p) - 0.3,
                0.4 + 0.6 * odd(i + 160),
            );
        }
        folk(s, &[(6., 37.), (8., 38.)], y);
        for i in 0..8 {
            let p = Vec2::new(-52. + 4. * i as f32, 50. + 6. * odd(i));
            s.boulder(WHITE, p, high(p), 0.5);
        }
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(84., 76.) * (0.7 + 0.26 * odd(i));
        bush(s, p, high(p), 4., i);
    }
}
