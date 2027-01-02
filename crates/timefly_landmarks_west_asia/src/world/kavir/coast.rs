//! Two seasides, a desert, a very old village and a very, very old tree.
use super::*;

/// Laft. Every house has got a chimney for wind, and there's three hundred and sixty-six wells, so there's one for every day, and one for the
/// day that's only sometimes.
pub(super) fn laft(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 180.];
    let shore = |x: f32| 84. + 6. * (0.03 * x).sin() + 3. * (0.07 * x + 1.).sin();
    let high = |p: Vec2| {
        let d = shore(p.x) - p.y;
        let q = (p - Vec2::new(10., -84.)) / Vec2::new(1.5, 1.);
        let bowl = 15. * ease(58., 40., q.length()) - 11. * ease(33., 24., q.length());
        LOW + 3. * ease(0., 9., d)
            + bowl
            + 6. * ease(30., 15., p.distance(Vec2::new(-20., -26.)))
            + slow(p, 0.05) * ease(40., 70., d) * ease(44., 64., q.length())
    };
    ground(s, half, [146, 138], high, |p, _, steep| {
        let d = shore(p.x) - p.y;
        if d < 0. {
            return mix([96, 176, 166], [46, 132, 142], ease(0., -40., d));
        }
        mix(
            mix([222, 202, 160], dust(p), ease(2., 14., d)),
            [196, 158, 112],
            ease(0.2, 0.6, steep),
        )
    });
    let y = LOW + 3.;
    // The wells. They're just holes, all next to each other, and they all know each other's business.
    for i in 0..s.steps(64, 40, 12) {
        let p = Vec2::new(10., -84.)
            + Vec2::new(1.4, 1.) * 21. * (i as f32 / 64.).sqrt() * Vec2::from_angle(2.4 * i as f32);
        let g = high(p);
        let n = s.steps(8, 6, 4);
        s.post([226, 210, 178], p, &[(1.1, g - 0.5), (0.95, g + 0.62)], n);
        s.post([46, 92, 102], p, &[(0.65, g), (0.65, g + 0.68)], n);
    }
    // The castle. It's mostly the idea of a castle now.
    let p = Vec2::new(-20., -26.);
    let g = high(p);
    let c: Colour = [206, 172, 128];
    for (i, r) in [
        [0., -11., 24., 1.8],
        [0., 11., 24., 1.8],
        [-12., 0., 1.8, 22.],
        [12., 0., 1.8, 22.],
    ]
    .into_iter()
    .enumerate()
    {
        let r = [p.x + r[0], p.y + r[1], r[2], r[3]];
        if now {
            s.broken(tone(c, 3 * i as i32 - 4), r, g - 2., 4.5);
        } else {
            s.block(tone(c, 3 * i as i32 - 4), r, g - 4., g + 5.5);
        }
    }
    for (i, (a, b)) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .into_iter()
        .enumerate()
    {
        let h = if now { [5.2, 2.2, 6., 3.4][i] } else { 8. };
        s.post(
            tone(c, 6),
            p + Vec2::new(12. * a, 11. * b),
            &[(3.2, g - 4.), (2.7, g + h)],
            s.steps(14, 10, 6),
        );
    }
    for i in 0..66 {
        let k = i % 17;
        let x = -138. + 17.2 * k as f32 + 4. * odd(i);
        let q = Vec2::new(x, shore(x) - 20. - 17. * (i / 17) as f32 - 3. * odd(i + 20));
        if (q - p).abs().max_element() < 30.
            || !on(1.1 * q, half)
            || ((q - Vec2::new(10., -84.)) / Vec2::new(1.5, 1.)).length() < 57.
        {
            continue;
        }
        badgir(
            s,
            tone([222, 200, 164], (i as i32 * 7) % 21 - 11),
            q,
            high(q),
            4. + 1.5 * odd(i + 8),
            i,
        );
    }
    for q in [Vec2::new(70., -34.), Vec2::new(-80., -42.)] {
        let g = high(q);
        s.post(
            [232, 222, 200],
            q,
            &[(7., g - 3.), (7., g + 1.4)],
            s.steps(20, 14, 8),
        );
        s.dome_on([240, 232, 214], [q.x, q.y], g + 1.3, 6.6, 4.);
        s.light(
            SHADE,
            Vec3::new(q.x, g, q.y + 7.04),
            Vec2::Y,
            [1.8, 2.2],
            true,
        );
    }
    for i in 0..6 {
        let x = -96. + 38. * i as f32;
        dhow(
            s,
            Vec2::new(x, shore(x) + 15. + 26. * odd(i)),
            0.3 + 2.4 * odd(i + 2),
            LOW,
        );
    }
    for i in 0..s.steps(22, 14, 5) {
        let x = -140. + 280. * (0.618 * i as f32).fract();
        palm(s, Vec2::new(x, shore(x) - 10.), y - 0.3, 6. + 3. * odd(i));
    }
    crowd(s, if now { 18 } else { 24 }, [0., 72., 200., 5.], y - 0.4);
    crowd(s, 6, [10., -84., 30., 18.], high(Vec2::new(10., -84.)));
}

/// Kong. They build the ships on the beach, out of wood, with no drawing. The man just looks at it. I asked him how he knows. He looked at me
/// as well.
pub(super) fn kong(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let shore = |x: f32| 40. + 6. * (0.025 * x).sin() + 2.5 * (0.07 * x + 1.).sin();
    let high = |p: Vec2| {
        let d = shore(p.x) - p.y;
        LOW + 3.2 * ease(0., 26., d) + 0.8 * slow(p, 0.05) * ease(50., 80., d)
    };
    ground(s, half, [146, 128], high, |p, _, _| {
        let d = shore(p.x) - p.y;
        if d < 0. {
            return mix([92, 172, 170], [32, 96, 122], ease(0., -60., d));
        }
        mix([232, 214, 174], dust(p), ease(22., 40., d))
    });
    let y = LOW + 3.2;
    for i in 0..84 {
        let x = -150. + 15.2 * (i % 21) as f32 + 3. * odd(i);
        let q = Vec2::new(
            x,
            shore(x) - 42. - 18.5 * (i / 21) as f32 - 3. * odd(i + 20),
        );
        if !on(1.1 * q, half) || (q - Vec2::new(30., -24.)).abs().max_element() < 22. {
            continue;
        }
        badgir(
            s,
            tone([230, 212, 178], (i as i32 * 7) % 21 - 12),
            q,
            high(q),
            if i % 3 == 0 { 8. } else { 4.8 },
            i,
        );
    }
    // The mosque, with one thin minaret, so the boats know which way up home is.
    let p = Vec2::new(30., -24.);
    let c: Colour = [240, 234, 218];
    s.block(c, [p.x, p.y, 24., 18.], y - 2., y + 5.6);
    for i in 0..if s.near() { 5 } else { 0 } {
        s.light(
            tone(c, -70),
            Vec3::new(p.x - 9. + 4.5 * i as f32, y, p.y + 9.06),
            Vec2::Y,
            [2.8, 4.],
            true,
        );
    }
    s.post(
        tone(c, 5),
        p + Vec2::new(-14.5, 6.),
        &[
            (1.7, y - 2.),
            (1.4, y + 15.),
            (2., y + 15.5),
            (2., y + 16.4),
            (1., y + 16.5),
            (0.9, y + 19.),
            (0., y + 21.),
        ],
        s.steps(14, 10, 6),
    );
    // Two lenjes, being made. One's just ribs. It looks like a fish somebody's finished.
    for (x, done) in [(-64., false), (-26., true)] {
        let at = Vec2::new(x, shore(x) - 17.);
        let g = high(at);
        let wood: Colour = [156, 108, 70];
        s.placed(at, 0.12, |s| {
            s.block(tone(wood, -18), [0., 0., 24., 0.7], g + 0.3, g + 1.1);
            let n = s.steps(15, 11, 6);
            for i in 0..n {
                let t = 2. * (i as f32 + 0.5) / n as f32 - 1.;
                let w = 3.9 * (1. - t.abs().powf(2.6)) + 0.4;
                let top = g + 4.4 + 1.6 * t * t;
                for k in [-1., 1.] {
                    let a = Vec3::new(11.4 * t, g + 1., 0.3 * k);
                    let b = Vec3::new(11.6 * t, g + 2.2, 0.8 * w * k);
                    s.beam(wood, a, b, 0.45);
                    s.beam(wood, b, Vec3::new(11.8 * t, top, w * k), 0.45);
                }
                if done {
                    s.block(
                        tone(wood, 12),
                        [11.6 * t, 0., 23.6 / n as f32 + 0.1, 1.9 * w],
                        g + 1.6,
                        top - 0.5,
                    );
                }
            }
            for i in 0..if s.near() { 8 } else { 0 } {
                let u = -10. + 2.9 * i as f32;
                for k in [-1., 1.] {
                    s.beam(
                        [126, 96, 72],
                        Vec3::new(u, g - 0.2, 6. * k),
                        Vec3::new(u, g + 3., 3.4 * k),
                        0.2,
                    );
                }
            }
        });
        crowd(s, 7, [at.x, at.y + 7.5, 22., 2.], g);
    }
    for i in 0..if now { 7 } else { 10 } {
        let x = -120. + 27. * i as f32;
        dhow(
            s,
            Vec2::new(x, shore(x) + 24. + 52. * odd(i)),
            0.3 + 2.4 * odd(i + 2),
            LOW,
        );
    }
    for i in 0..s.steps(26, 16, 6) {
        let x = -145. + 290. * (0.618 * i as f32).fract();
        palm(s, Vec2::new(x, shore(x) - 32.), y - 0.4, 6. + 4. * odd(i));
    }
    crowd(s, 24, [60., 22., 120., 6.], high(Vec2::new(60., 22.)));
}

/// Touran. It's got wild asses, and cheetahs, and a lake that's only salt. There's about a dozen cheetahs in the whole country, and this is
/// where they'd be if they were anywhere.
pub(super) fn touran(s: &mut Site) {
    let half = [240., 220.];
    let edge = |p: Vec2| (p / Vec2::from(half)).length();
    let pan =
        |p: Vec2| ((p - Vec2::new(-30., 20.)) / Vec2::new(1.7, 1.)).length() + 9. * slow(p, 0.03);
    let high = |p: Vec2| {
        let rim = ease(1., 0.86, edge(p));
        let d = ease(52., 76., pan(p));
        let sand = ease(20., 70., p.x + 0.5 * p.y);
        let u = 0.06 * (p.x + 0.35 * p.y) + 0.5 * (0.025 * p.y).sin();
        let dune = 7. * (0.5 + 0.5 * u.sin()).powf(1.6) * sand * d;
        let hill = 42.
            * ease(-66., -165., p.y + 16. * slow(p, 0.025))
            * (0.7 + 0.3 * slow(p, 0.05))
            * ease(90., -40., p.x - 30.);
        LOW + rim * (2.4 + d + dune + hill)
    };
    ground(s, half, [170, 156], high, |p, y, steep| {
        let e = pan(p);
        let sand = ease(20., 70., p.x + 0.5 * p.y);
        let plain = mix([192, 166, 126], [166, 142, 106], 0.5 + 0.9 * slow(p, 0.05));
        let rock = mix(
            [156, 122, 98],
            [126, 98, 82],
            0.5 + 0.45 * (0.4 * y + 1.5 * (0.04 * p.x).sin()).sin(),
        );
        let land = mix(
            mix(plain, [226, 192, 142], sand),
            rock,
            ease(0.3, 0.7, steep) * (1. - sand),
        );
        mix(
            mix([244, 242, 238], [216, 212, 208], 0.5 + 0.9 * slow(p, 0.09)),
            land,
            ease(50., 62., e),
        )
    });
    for i in 0..13 {
        // Onagers. They look like a donkey that's been ironed.
        let p = Vec2::new(-112. + 11. * i as f32, 104. + 13. * (1.9 * i as f32).sin());
        beast(
            s,
            Beast {
                coat: [206, 166, 118],
                size: [2., 1.35, 0.6],
                horns: 0.,
            },
            p,
            0.2 + 0.4 * odd(i),
            high(p),
        );
    }
    for i in 0..9 {
        let p = Vec2::new(66. + 9. * odd(i), 78. + 8. * i as f32);
        beast(
            s,
            Beast {
                coat: [216, 186, 142],
                size: [1.05, 0.75, 0.32],
                horns: 0.3,
            },
            p,
            2. + odd(i),
            high(p),
        );
    }
    for (x, z) in [(-60., -40.), (-52., -46.), (-66., -50.)] {
        // Three cheetahs. I counted them twice in case.
        let p = Vec2::new(x, z);
        beast(
            s,
            Beast {
                coat: [222, 180, 108],
                size: [1.3, 0.85, 0.34],
                horns: 0.,
            },
            p,
            0.6,
            high(p),
        );
    }
    for i in 0..s.steps(110, 64, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * (40. + 190. * odd(i));
        if on(1.1 * p, half) && pan(p) > 70. {
            let g = high(p);
            s.boulder(
                [[142, 146, 92], [162, 156, 102]][i % 2],
                p,
                g - 0.3,
                0.9 + 0.9 * odd(i + 5),
            );
        }
    }
}

/// Chega Sofla. It's six thousand years old. They had a little temple with stones standing up in it, and some of the stones had goats on, having
/// an argument.
pub(super) fn chega(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [160., 145.];
    let high = |p: Vec2| LOW + 3. + 2.2 * ease(74., 30., p.length() + 8. * slow(p, 0.05));
    ground(s, half, [122, 112], high, |p, _, _| {
        let strip = ((p.x + 9. * (0.012 * p.y).sin()) / 27.).floor();
        let field = mix(
            [142, 162, 84],
            [212, 192, 122],
            0.5 + 0.5 * (2.4 * strip).sin(),
        );
        mix(
            dust(p),
            field,
            ease(70., 84., p.length() + 8. * slow(p, 0.05)),
        )
    });
    let y = LOW + 5.2;
    let c = tone(MUD, 2);
    let stone: Colour = [212, 204, 186];
    // The platform, and the stones all along it like people waiting for a bus.
    s.block(tone(c, 10), [0., -6., 17., 11.], y - 1.5, y + 0.9);
    s.block(tone(c, 14), [0., -9.6, 17., 3.4], y - 1., y + 1.5);
    for i in 0..22 {
        let p = Vec2::new(
            -7.6 + 1.5 * (i % 11) as f32,
            if i < 11 { -9.8 } else { -6.4 },
        );
        let lo = y + if i < 11 { 1.4 } else { 0.8 };
        let h = (0.8 + 1. * odd(i)) * if now && i % 3 == 0 { 0.4 } else { 1. };
        s.taper(
            tone(stone, (i as i32 * 7) % 15 - 8),
            [p.x, p.y, 0.7, 0.4],
            lo,
            lo + h,
            [0.45, 0.3],
        );
        if h > 1.2 && s.near() {
            s.block(
                [136, 106, 82],
                [p.x, p.y + 0.16, 0.35, 0.16],
                lo + 0.5 * h,
                lo + 0.68 * h,
            );
        }
    }
    if now {
        // Now there's a roof on posts, for the sun, and the floors of the other houses.
        for (x, z) in [(-11., -14.), (11., -14.), (-11., 3.), (11., 3.)] {
            s.block([136, 142, 146], [x, z, 0.3, 0.3], y - 1., y + 5.);
        }
        s.block([226, 226, 220], [0., -5.5, 24., 19.], y + 5., y + 5.25);
    } else {
        for (r, h) in [
            ([-9., -6., 1.1, 12.6], 3.4),
            ([9., -6., 1.1, 12.6], 3.4),
            ([0., -12.4, 19., 1.1], 3.4),
            ([-6., 0.4, 7., 1.1], 2.4),
            ([6., 0.4, 7., 1.1], 2.4),
        ] {
            s.block(c, r, y - 1.5, y + h);
        }
    }
    for i in 0..30 {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * (27. + 34. * (i as f32 / 30.).sqrt());
        let g = high(p);
        let c = tone(c, (i * 7) % 21 - 9);
        if now {
            if i % 3 == 0 {
                s.broken(c, [p.x, p.y, 8., 7.], g - 0.5, 1.3);
            }
        } else {
            s.block(c, [p.x, p.y, 8., 7.], g - 1.5, g + 3.);
            s.block([176, 146, 96], [p.x, p.y, 8.6, 7.6], g + 2.9, g + 3.4);
            s.light(
                SHADE,
                Vec3::new(p.x, g, p.y + 3.56),
                Vec2::Y,
                [1.2, 2.],
                true,
            );
        }
    }
    // The tombs, made of bricks. They're the first ones anybody ever made out of bricks, that we know about. All the doors face west.
    for i in 0..8 {
        let p = Vec2::new(-92. + 9. * (i % 4) as f32, 34. + 11. * (i / 4) as f32);
        let g = high(p);
        for (r, t) in [
            ([0., -1.9, 5., 0.5], 0),
            ([0., 1.9, 5., 0.5], 3),
            ([2.3, 0., 0.5, 4.], -3),
            ([0.4, 0., 0.5, 3.4], 5),
        ] {
            s.block(
                tone([196, 142, 102], t),
                [p.x + r[0], p.y + r[1], r[2], r[3]],
                g - 0.6,
                g + 0.95,
            );
        }
        if !now && i % 2 == 0 {
            s.block(
                tone(stone, -6),
                [p.x + 1.3, p.y, 2.8, 4.4],
                g + 0.9,
                g + 1.2,
            );
        }
    }
    for i in 0..if now { 10 } else { 16 } {
        let p = Vec2::new(30. + 56. * odd(i), 50. + 22. * odd(i + 20));
        beast(
            s,
            Beast {
                coat: [[226, 216, 200], [86, 66, 56], [166, 122, 86]][i % 3],
                size: [0.95, 0.7, 0.35],
                horns: 0.5,
            },
            p,
            6. * odd(i),
            high(p),
        );
    }
    crowd(s, if now { 7 } else { 26 }, [0., 9., 34., 10.], y);
    bush(
        s,
        Vec2::new(-60., -64.),
        high(Vec2::new(-60., -64.)),
        14.,
        2,
    );
}

/// The Cypress of Abarkuh. It's about four thousand years old. Everything I've ever landed on is younger than it, and it's never once said so.
pub(super) fn cypress(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 105.];
    flat(s, half, 3., |p| {
        let r = p.length();
        let scrub = mix(dust(p), [142, 158, 92], ease(-0.1, 0.5, slow(p, 0.06)));
        let park = mix(
            mix([112, 152, 80], [132, 166, 92], 0.5 + 0.9 * slow(p, 0.07)),
            [216, 200, 168],
            ease(1.6, 1., (r - 17.).abs() - 1.).max(ease(3.2, 2.4, p.x.abs()) * ease(16., 17., r)),
        );
        if now {
            mix(park, scrub, ease(38., 42., r))
        } else {
            scrub
        }
    });
    let y = LOW + 3.;
    let n = s.steps(18, 12, 7);
    let (bark, green): (Colour, Colour) = ([146, 116, 90], [62, 104, 62]);
    // The trunk's so fat that seven people can't hug it. It takes eight. I counted as one.
    s.post(
        bark,
        Vec2::ZERO,
        &[(2.6, y - 1.), (1.9, y + 1.), (1.75, y + 4.5)],
        n,
    );
    for i in 0..7 {
        let d = Vec2::from_angle(0.9 * i as f32);
        s.beam(
            tone(bark, (i * 5) % 13 - 6),
            Vec3::new(1.2 * d.x, y + 2., 1.2 * d.y),
            Vec3::new(3.4 * d.x, y + 8., 3.4 * d.y),
            0.9,
        );
    }
    s.post(
        green,
        Vec2::ZERO,
        &[
            (2.2, y + 3.6),
            (5.6, y + 6.4),
            (6.4, y + 10.),
            (5.5, y + 15.),
            (3.6, y + 20.),
            (1.4, y + 23.6),
            (0., y + 25.),
        ],
        n,
    );
    for i in 0..s.steps(44, 26, 0) {
        let h = 5.5 + 15.5 * (i as f32 / 44.);
        let r = 5.9 * (1. - ((h - 9.5) / 15.).powi(2)).max(0.1).sqrt() - 0.9;
        let d = r * Vec2::from_angle(2.4 * i as f32);
        s.boulder(
            tone(green, (i as i32 * 7) % 19 - 8),
            d,
            y + h - 1.3,
            1.9 + 0.7 * odd(i),
        );
    }
    if now {
        for i in 0..26 {
            let a = TAU * i as f32 / 26.;
            let d = 9.5 * Vec2::from_angle(a);
            s.block([112, 118, 122], [d.x, d.y, 0.16, 0.16], y - 0.2, y + 1.1);
        }
        s.ring([126, 132, 136], Vec2::ZERO, [9.42, 9.58], y + 0.95, y + 1.1);
        for i in 0..16 {
            let p = 28. * Vec2::from_angle(TAU * (i as f32 + 0.5) / 16.);
            bush(s, p, y, 3.5 + 2. * odd(i), i);
        }
    } else {
        for i in 0..14 {
            let p = Vec2::from_angle(2.4 * i as f32) * (14. + 20. * odd(i));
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
        for i in 0..5 {
            camel(s, Vec2::new(-30. + 9. * i as f32, 42.), 0.1, y);
        }
    }
    for i in 0..34 {
        let p = Vec2::from_angle(TAU * i as f32 / 34.) * (62. + 34. * odd(i));
        if !on(1.08 * p, half) || p.x.abs() < 8. {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 9);
        s.block(c, [p.x, p.y, 10., 9.], y - 1., y + 3.8);
        s.dome_on(tone(c, 8), [p.x, p.y], y + 3.7, 3., 2.);
    }
    crowd(s, if now { 14 } else { 5 }, [0., 22., 16., 10.], y);
}
