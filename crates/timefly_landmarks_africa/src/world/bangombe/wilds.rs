//! A lake with islands that float off, and three lots of trees with somebody looking out of them.
use super::*;
use crate::world::falls::Fall;

/// Upemba. People have been here fishing for more than a thousand years, and the grass keeps moving house. `+x` is the lake.
pub(super) fn upemba(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let bank = |p: Vec2| p.x - 2. - 16. * (0.03 * p.y).sin();
    let high = |p: Vec2| {
        LOW + 2.2 * ease(2., -9., bank(p)) + 0.3 * slow(p, 0.05) * ease(-9., -20., bank(p))
    };
    ground(s, half, [118, 106], high, |p, y, _| {
        if y < LOW + 0.14 {
            return mix([72, 104, 112], [92, 122, 112], 0.5 + 0.8 * slow(p, 0.03));
        }
        mix([206, 182, 132], lush(p), ease(-4., -16., bank(p)))
    });
    for i in 0..s.steps(230, 130, 60) {
        // Papyrus. It hasn't got any roots in the bottom. If there's a wind, off it goes.
        let k = i % 9;
        let middle = Vec2::new(
            34. + 84. * odd(k + 3),
            -84. + 20. * k as f32 + 8. * odd(k + 30),
        );
        let p = middle + Vec2::from_angle(TAU * odd(i)) * Vec2::new(12., 7.) * odd(i + 400).sqrt();
        if (p / Vec2::from(half)).length() < 0.84 {
            let h = 2.6 + 1.4 * odd(i + 60);
            s.post(
                [112, 142, 72],
                p,
                &[(0.5, LOW - 0.2), (0.3, LOW + 0.7 * h), (1.1, LOW + h)],
                5,
            );
        }
    }
    for i in 0..20 {
        let p = Vec2::new(
            -92. + 17. * (i % 5) as f32 + 5. * odd(i),
            -60. + 31. * (i / 5) as f32 + 6. * odd(i + 20),
        );
        if bank(p) < -14. {
            let y = high(p);
            if now && i % 3 == 0 {
                s.block([182, 134, 98], [p.x, p.y, 7., 5.], y - 0.4, y + 2.7);
                s.ridged(TIN, [p.x, p.y, 8., 6.], y + 2.6, 1.3);
            } else {
                hut(s, p, y - 0.1, 2.7);
            }
        }
    }
    for i in 0..if now { 11 } else { 7 } {
        let p = Vec2::new(24. + 60. * odd(i), -74. + 15. * i as f32);
        canoe(s, p, 0.6 * odd(i), LOW + 0.05);
    }
    for i in 0..if now { 4 } else { 8 } {
        let p = Vec2::new(58. + 7. * odd(i), 10. + 9. * odd(i + 9));
        hippo(s, p, TAU * odd(i), LOW);
    }
    for i in 0..26 {
        let p = Vec2::new(-34. + 22. * odd(i), -50. + 100. * odd(i + 30));
        if bank(p) < -8. {
            folk(s, &[(p.x, p.y)], high(p));
        }
    }
    // Racks with fish on. They smell so much you can see it.
    for i in 0..6 {
        let p = Vec2::new(-26., -46. + 16. * i as f32);
        if bank(p) < -8. {
            let y = high(p);
            s.block([172, 142, 96], [p.x, p.y, 5., 2.4], y + 1., y + 1.14);
            s.block([196, 196, 188], [p.x, p.y, 4.4, 1.8], y + 1.1, y + 1.24);
            for (x, z) in [(-2.2, -1.), (2.2, -1.), (-2.2, 1.), (2.2, 1.)] {
                s.block(OAK, [p.x + x, p.y + z, 0.16, 0.16], y - 0.3, y + 1.1);
            }
        }
    }
    wood(s, half, 46, 11., high, |p| {
        bank(p) > -14. || p.x > -100. && p.y.abs() < 74.
    });
}

/// Lomami. There's a monkey here with a face like somebody's uncle, and until 2007 nobody who wrote books had noticed.
pub(super) fn lomami(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [124., 112.];
    let bed = |p: Vec2| (p.y - 30. - 14. * (0.03 * p.x).sin()).abs();
    let high =
        |p: Vec2| LOW + 2.2 * ease(17., 26., bed(p)) + 0.4 * slow(p, 0.05) * ease(26., 40., bed(p));
    ground(s, half, [104, 94], high, |p, y, _| {
        if y < LOW + 0.14 {
            return [92, 78, 54];
        }
        mix([196, 168, 122], litter(p), ease(0.4, 2., y - LOW))
    });
    let glade = Vec2::new(-10., -18.);
    for i in 0..7 {
        let p = glade + Vec2::from_angle(0.9 * i as f32) * (3. + 4. * odd(i));
        ape(
            s,
            p,
            TAU * odd(i + 8),
            high(p),
            0.6 + 0.1 * odd(i),
            [52, 48, 48],
        );
    }
    // Lesulas. They've got a blue bottom as well, but I said I wouldn't mention it.
    for i in 0..5 {
        let p = glade + Vec2::new(16. + 3. * i as f32, 9. + 3. * odd(i));
        ape(s, p, 1.8 + odd(i), high(p), 0.4, [176, 146, 92]);
    }
    for i in 0..4 {
        let p = Vec2::new(-64. + 9. * i as f32, -6. - 4. * odd(i));
        elephant(s, p, 0.4, high(p), [0.9, 0.8, 0.5, 0.85][i]);
    }
    for i in 0..3 {
        let x = -20. + 30. * i as f32;
        croc(s, Vec2::new(x, 30. + 14. * (0.03 * x).sin()), odd(i), LOW);
    }
    if now {
        for i in 0..5 {
            let p = Vec2::new(28. + 9. * i as f32, -8. - 5. * (i % 2) as f32);
            super::super::grassland::tent(s, [122, 142, 96], p, high(p));
        }
        folk(
            s,
            &[(32., 0.), (34., 1.), (44., -1.), (6., -8.)],
            high(Vec2::new(34., 0.)),
        );
        for x in [30., 42.] {
            canoe(
                s,
                Vec2::new(x, 20. + 14. * (0.03 * x).sin()),
                0.1,
                LOW + 0.05,
            );
        }
    }
    forest(s, half, 190, high, |p| {
        bed(p) < 25.
            || p.distance(glade) < 15.
            || p.distance(glade + Vec2::new(22., 10.)) < 11.
            || p.distance(Vec2::new(-52., -8.)) < 20.
            || p.distance(Vec2::new(46., -8.)) < 24.
    });
}

/// Moukalaba-Doudou. It's got a wood and it's got a lawn and it's got a river down the middle, and gorillas come out on the lawn.
pub(super) fn moukalaba(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let bed = |p: Vec2| (p.y - 24. - 20. * (0.024 * p.x).sin()).abs();
    let high = |p: Vec2| {
        LOW + 2. * ease(13., 22., bed(p))
            + 0.4 * slow(p, 0.05) * ease(22., 40., bed(p))
            + 26. * ease(-46., -104., p.y + 12. * (0.03 * p.x).sin())
    };
    ground(s, half, [118, 106], high, |p, y, _| {
        if y < LOW + 0.14 {
            return [98, 104, 82];
        }
        let c = mix(lush(p), litter(p), ease(-48., -58., p.y));
        mix([186, 172, 112], c, ease(0.3, 1.7, y - LOW))
    });
    for i in 0..s.steps(110, 70, 34) {
        let x = -118. + 236. * odd(i);
        let side = if i % 2 == 0 { 14. } else { -14. };
        let p = Vec2::new(x, 24. + 20. * (0.024 * x).sin() + side + 3. * odd(i + 90));
        if (p / Vec2::from(half)).length() < 0.84 && (x - 4.).abs() > 18. {
            let (y, h) = (high(p), 2.4 + 1.2 * odd(i + 60));
            s.post(
                [112, 142, 72],
                p,
                &[(0.4, y - 0.3), (0.3, y + 0.7 * h), (1., y + h)],
                5,
            );
        }
    }
    for i in 0..if now { 14 } else { 20 } {
        let x = -40. + 90. * odd(i);
        let p = Vec2::new(x, 24. + 20. * (0.024 * x).sin() - 6. + 12. * odd(i + 40));
        hippo(s, p, TAU * odd(i + 3), LOW);
    }
    for i in 0..if now { 7 } else { 11 } {
        let p = Vec2::new(-74. + 11. * i as f32, -16. - 9. * odd(i));
        elephant(s, p, 0.3 * odd(i), high(p), [1., 0.9, 0.5, 0.95][i % 4]);
    }
    for i in 0..9 {
        let p = Vec2::new(34. + 20. * odd(i), -28. + 12. * odd(i + 20));
        let back = if i == 0 {
            [168, 168, 170]
        } else {
            [52, 48, 48]
        };
        ape(
            s,
            p,
            TAU * odd(i + 5),
            high(p),
            if i == 0 { 1. } else { 0.5 + 0.3 * odd(i) },
            back,
        );
    }
    for i in 0..8 {
        let p = Vec2::new(-66. + 80. * odd(i), 72. + 14. * odd(i + 20));
        let b = Beast {
            coat: [126, 104, 88],
            size: [2., 1.3, 0.6],
            horns: 0.9,
        };
        beast(s, b, p, 2. + odd(i), high(p));
    }
    for i in 0..10 {
        let x = -60. + 12. * i as f32;
        let p = Vec2::new(x, 24. + 20. * (0.024 * x).sin() - 12.);
        bird(s, [236, 234, 226], p, TAU * odd(i), high(p), 0.5);
    }
    if now {
        folk(
            s,
            &[(70., 66.), (71.6, 66.6), (73., 66.)],
            high(Vec2::new(71., 66.)),
        );
    }
    forest(s, half, 150, high, |p| p.y > -50.);
}

/// Birougou. It's where the rain lives. It comes down here first and then it goes to everybody else's house.
pub(super) fn birougou(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 116.];
    let bed = |p: Vec2| (p.x - 12. * (0.04 * p.y).sin()).abs();
    let step = |p: Vec2| ease(-10., -16., p.y);
    let high = |p: Vec2| {
        let gully = ease(7., 15., bed(p));
        let hills = 22. * ease(18., 76., p.x.abs() + 9. * (0.05 * p.y).sin());
        LOW + 13. * step(p) + 1.8 * gully + hills * (0.75 + 0.25 * slow(p, 0.05))
    };
    ground(s, half, [116, 104], high, |p, _, steep| {
        if bed(p) < 8. && steep < 0.9 {
            return [104, 124, 112];
        }
        mix(litter(p), [104, 98, 88], ease(0.9, 1.5, steep))
    });
    let lip = 12. * (-0.44_f32).sin();
    s.waterfall(Fall {
        lip: Vec3::new(lip, LOW + 13.2, -10.6),
        out: Vec2::Y,
        wide: 11.,
        drop: 12.8,
        throw: 2.4,
    });
    for i in 0..14 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(lip + side * (7. + 4. * odd(i)), -11. + 9. * odd(i + 30));
        s.boulder([112, 106, 98], p, high(p) - 0.5, 1. + 1.2 * odd(i + 4));
    }
    // Sun-tailed monkeys. They've got a tail that's gone orange at the end, like they dipped it.
    for i in 0..6 {
        let p = Vec2::new(14. + 3. * i as f32, 20. + 6. * odd(i));
        let y = high(p);
        ape(s, p, 2. + odd(i), y, 0.4, [92, 92, 88]);
        if s.full() {
            s.rod(
                [226, 142, 62],
                Vec3::new(p.x + 0.2, y + 0.2, p.y - 0.2),
                Vec3::new(p.x + 0.8, y + 0.7, p.y - 0.7),
                0.06,
            );
        }
    }
    for i in 0..5 {
        let p = Vec2::new(-24. - 3. * i as f32, 24. + 8. * odd(i));
        ape(
            s,
            p,
            odd(i),
            high(p),
            if i == 1 { 1. } else { 0.7 },
            [52, 48, 48],
        );
    }
    if now {
        folk(
            s,
            &[(13., 44.), (14.4, 45.), (15.6, 44.)],
            high(Vec2::new(14., 44.)),
        );
    }
    giant(s, Vec2::new(-34., -4.), high(Vec2::new(-34., -4.)), 24., 5);
    forest(s, half, 190, high, |p| {
        bed(p) < 13. || p.y > 8. && p.y < 52. && p.x.abs() < 40.
    });
}
