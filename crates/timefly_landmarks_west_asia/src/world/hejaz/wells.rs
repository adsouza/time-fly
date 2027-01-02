//! Holes with something in. Mostly it's water. One of them's oil, and everybody was ever so pleased.
use super::*;

/// Al-Jumaymah. Zubaydah was a queen, and she had pools dug all the way from Kufa to Mecca, so nobody'd be thirsty.
/// Nobody asked her to.
pub(super) fn jumaymah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 96.];
    let pool = |p: Vec2| p.abs().max_element();
    let high = move |p: Vec2| {
        let side = ease(106., 78., p.x.abs()) * ease(92., 66., p.y.abs());
        let dig = 3.5 * ease(16.4, 15., pool(p));
        let bank = if now {
            1.6 * ease(9., 0., (p.length() - 30.).abs())
        } else {
            0.
        };
        LOW + side * (4.4 + bank - dig + 0.4 * slow(p, 0.05) * ease(20., 30., pool(p)))
    };
    let green = if now { [126, 146, 96] } else { [176, 172, 112] };
    ground(s, half, [104, 92], high, |p, _, _| {
        if pool(p) < 15.4 {
            return if now { [112, 132, 106] } else { [92, 146, 152] };
        }
        mix(sand(p), green, 0.5 + 0.7 * slow(p, 0.03))
    });
    let c: Colour = [206, 190, 162];
    let y = LOW + 4.4;
    for k in [-1., 1.] {
        s.block(c, [0., 16.2 * k, 34., 1.8], y - 3.8, y + 0.7);
        s.block(c, [16.2 * k, 0., 1.8, 34.], y - 3.8, y + 0.7);
    }
    for f in 0..11 {
        // Eleven lots of steps, all in a row, so nobody has to wait for anybody.
        let z = -12.5 + 2.5 * f as f32;
        for i in 0..s.steps(8, 5, 2) {
            let t = i as f32 / s.steps(8, 5, 2) as f32;
            s.block(
                tone(c, 9),
                [15. - 3.4 * t, z, 1.8, 1.5],
                y - 3.8,
                y - 3. * t,
            );
        }
    }
    if now {
        folk(s, &[(-22., 6.), (-22.6, 7.4)], y);
        for i in 0..7 {
            let p = Vec2::new(-40. + 4. * i as f32, 34. + 6. * odd(i));
            camel(s, p, 6. * odd(i), high(p));
        }
    } else {
        caravan(s, 18, Vec2::new(-60., 34.), Vec2::new(40., 28.), high);
        for i in 0..8 {
            let p = Vec2::new(-48. + 12. * i as f32, -38. - 6. * odd(i));
            tent(
                s,
                [[226, 214, 186], [82, 74, 72], [172, 82, 66]][i % 3],
                p,
                high(p),
            );
        }
        let all: Vec<_> = (0..11).map(|f| (18.6, -12.5 + 2.5 * f as f32)).collect();
        folk(s, &all, y);
    }
    let p = Vec2::new(-44., -18.);
    bush(s, p, high(p), 9., 1);
}

/// Haddaj. It's a well, and it's so big that lots of camels pull up the water at once, all going different ways, and
/// none of them bump.
pub(super) fn haddaj(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 90.];
    let high = move |p: Vec2| {
        let side = ease(96., 72., p.x.abs()) * ease(86., 64., p.y.abs());
        LOW + side * (4. + 0.4 * slow(p, 0.05) * ease(34., 46., p.length()))
    };
    ground(s, half, [80, 72], high, |p, _, _| {
        let farm = mix([116, 142, 76], [156, 146, 92], 0.5 + 0.8 * slow(p, 0.06));
        mix([206, 172, 126], farm, ease(34., 46., p.length()))
    });
    let y = LOW + 4.;
    let c: Colour = [186, 160, 126];
    s.ring(c, Vec2::ZERO, [9., 11.], y - 2., y + 0.9);
    s.post(
        [44, 62, 66],
        Vec2::ZERO,
        &[(9.1, y - 1.), (9.1, y + 0.3)],
        20,
    );
    let n = 36;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        s.placed(Vec2::from_angle(a) * 10., a - 0.5 * PI, |s| {
            for x in [-0.5, 0.5] {
                s.beam(
                    OAK,
                    Vec3::new(x, y + 0.5, 0.8),
                    Vec3::new(x, y + 4., -1.2),
                    0.26,
                );
            }
            s.beam(
                OAK,
                Vec3::new(-0.6, y + 3.8, -1.1),
                Vec3::new(0.6, y + 3.8, -1.1),
                0.2,
            );
            s.beam(
                [142, 112, 82],
                Vec3::new(-0.16, y + 3.8, -1.1),
                Vec3::new(0.16, y + 3.8, -1.1),
                1.,
            );
            if now || i % 3 > 0 {
                return;
            }
            let from = Vec3::new(0., y + 4.2, -1.1);
            s.rod([196, 172, 122], from, Vec3::new(0., y + 1.3, 12.), 0.05);
            camel(s, Vec2::new(0., 13.2), -0.5 * PI, y);
            folk(s, &[(1.4, 13.6)], y);
            s.rod([196, 172, 122], from, Vec3::new(0., y + 1., -1.6), 0.05);
            s.boulder([126, 92, 66], Vec2::new(0., -1.7), y + 0.7, 0.4);
        });
    }
    if now {
        s.ring([206, 190, 162], Vec2::ZERO, [15., 30.], y - 0.5, y + 0.12);
        folk(s, &[(13., 4.), (14., 5.), (-13., 6.), (4., 16.)], y + 0.1);
    }
    for i in 0..s.steps(70, 46, 16) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(74., 66.) * (0.56 + 0.44 * odd(i + 2));
        if p.length() > 36. {
            palm(s, p, high(p), 7. + 2.6 * odd(i));
        }
    }
    let p = Vec2::new(-40., -24.);
    bush(s, p, high(p), 12.6, 1);
}

/// Samallaqi. It's a wall across a valley. Nobody's sure who built it. It's so old that it's forgotten what it was
/// holding.
pub(super) fn samallaqi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let floor = |p: Vec2| p.x.abs() - 82. - 10. * slow(p, 0.03);
    let high = move |p: Vec2| {
        let side = ease(166., 138., p.x.abs()) * ease(146., 116., p.y.abs());
        let behind = if now { 7.4 } else { 4. };
        let fill = behind * ease(4., -4., p.y);
        LOW + side
            * (2.4
                + fill * ease(20., 0., floor(p))
                + 24. * ease(0., 44., floor(p))
                + 0.5 * slow(p, 0.06))
    };
    ground(s, half, [116, 104], high, |p, _, _| {
        if floor(p) < 2. {
            if p.y < 0. && !now {
                return mix([112, 152, 152], [86, 132, 136], 0.5 + 0.7 * slow(p, 0.03));
            }
            let field = (0.075 * p.x + 0.4 * slow(p, 0.03)).sin() > 0.;
            return if p.y < -8. && field {
                [122, 148, 76]
            } else {
                [186, 162, 126]
            };
        }
        mix([162, 136, 112], [136, 116, 98], 0.5 + 0.8 * slow(p, 0.05))
    });
    let c: Colour = [172, 152, 128];
    let y = LOW + 2.4;
    for i in 0..30 {
        let x = -101.5 + 7. * i as f32;
        if (84. ..96.).contains(&x) {
            continue;
        }
        let worn = if now && i % 7 == 3 { 1.6 } else { 0. };
        for step in 0..4 {
            let t = step as f32;
            let tint = tone(c, (i * 5 + step * 7) % 15 - 7);
            let top = y + 10. - 2.4 * t - if step == 0 { worn } else { 0. };
            s.block(tint, [x, 1.4 * t - 2., 7.02, 10.], y - 3., top);
        }
    }
    for (x, z) in [(-20., 29.), (-8., 30.)] {
        let p = Vec2::new(x, z);
        let y = high(p);
        s.ring(tone(c, 10), p, [1.5, 2.3], y - 0.5, y + 0.9);
        s.post([52, 76, 82], p, &[(1.55, y - 0.3), (1.55, y + 0.6)], 12);
    }
    folk(
        s,
        &[(-17., 28.), (-5., 31.), (-4., 32.)],
        high(Vec2::new(-10., 30.)),
    );
    if !now {
        folk(s, &[(10., 0.), (24., 0.5), (26., -0.4)], y + 10.);
    }
    for i in 0..s.steps(44, 28, 10) {
        let p = Vec2::new(-130. + 260. * odd(i + 30), 18. + 84. * odd(i + 130));
        if p.x.abs() > 32. {
            thorn(s, p, high(p), 4. + 2. * odd(i));
        }
    }
    let p = Vec2::new(-118., -40.);
    bush(s, p, high(p), 12., 1);
}

/// Dammam Number Seven. They dug six and there wasn't anything. So they did one more, and there was.
pub(super) fn seven(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 76.];
    let high = |p: Vec2| LOW + ease(80., 54., p.length()) * 2.;
    ground(s, half, [56, 50], high, |p, _, _| {
        let c = mix(sand(p), [226, 206, 172], 0.4);
        if now && p.abs().max_element() < 24. {
            [206, 196, 182]
        } else {
            c
        }
    });
    let y = LOW + 2.;
    let steel: Colour = [122, 124, 130];
    if now {
        s.block([176, 168, 158], [0., 0., 7., 7.], y - 0.5, y + 0.6);
        let red: Colour = [196, 62, 52];
        s.post(
            steel,
            Vec2::ZERO,
            &[(0.34, y + 0.5), (0.34, y + 3.4), (0.16, y + 4.)],
            10,
        );
        for (h, l) in [(1.4, 1.3), (2.4, 1.7)] {
            s.beam(
                steel,
                Vec3::new(-l, y + h, 0.),
                Vec3::new(l, y + h, 0.),
                0.34,
            );
            for x in [-l, l] {
                s.beam(
                    red,
                    Vec3::new(x, y + h, 0.3),
                    Vec3::new(x, y + h, 0.42),
                    0.9,
                );
            }
        }
        s.block([142, 96, 76], [0., 9., 3.4, 0.6], y - 0.3, y + 1.7);
        s.block(WHITE, [0., 9.32, 2.8, 0.1], y + 0.4, y + 1.5);
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            let p = Vec2::from_angle(a) * 20.;
            palm(s, p, y, 7. + odd(i));
        }
        folk(s, &[(1.5, 12.), (-1.2, 12.6), (3., 13.)], y);
    } else {
        for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let foot = Vec3::new(3.6 * x, y - 0.3, 3.6 * z);
            s.beam(steel, foot, Vec3::new(0.9 * x, y + 38., 0.9 * z), 0.34);
        }
        for i in 0..11 {
            let t = i as f32 / 11.;
            let (r, lo) = (3.6 - 2.7 * t, y + 38. * t);
            let up = (3.6 - 2.7 * (t + 1. / 11.), y + 38. * (t + 1. / 11.));
            for k in 0..4 {
                let c = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
                let (a, b) = (c[k], c[(k + 1) % 4]);
                let p = Vec3::new(r * a.0, lo, r * a.1);
                s.rod(steel, p, Vec3::new(r * b.0, lo, r * b.1), 0.1);
                if s.near() {
                    s.rod(steel, p, Vec3::new(up.0 * b.0, up.1, up.0 * b.1), 0.08);
                }
            }
        }
        s.block([152, 122, 92], [0., 0., 9., 9.], y - 0.4, y + 1.6);
        s.block([176, 150, 116], [9., 0., 8., 5.], y - 0.4, y + 3.);
        s.ridged(METAL, [9., 0., 8.8, 5.8], y + 2.9, 1.3);
        for z in [-16., 16.] {
            let p = Vec2::new(-26., z);
            s.post(
                [146, 142, 138],
                p,
                &[(5., y - 0.4), (5., y + 4.4), (0., y + 5.4)],
                16,
            );
        }
        for i in 0..6 {
            s.beam(
                SHADE,
                Vec3::new(2. + i as f32 * 0.4, y + 0.3, 8.),
                Vec3::new(2. + i as f32 * 0.4, y + 0.3, 17.),
                0.3,
            );
        }
        folk(
            s,
            &[(-2., 6.4), (3., 6.), (6., 6.4), (-5., 2.), (-7., 9.)],
            y,
        );
        folk(s, &[(0., 3.)], y + 1.6);
    }
}
