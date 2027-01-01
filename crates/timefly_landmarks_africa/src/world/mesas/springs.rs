//! Two in white stone, and two that came on a ship.
use super::*;

/// The water temple at Zaghouan. The mountain's at `-z`, and the water wants to go to Carthage.
pub(super) fn zaghouan(s: &mut Site) {
    let new = s.phase == Some("spring");
    let high = |p: Vec2| {
        let up = 26. * ease(-24., -96., p.y - 0.1 * p.x.abs())
            + 5. * ease(24., 90., p.x.abs()) * ease(40., -20., p.y);
        LOW + 1. + up + 3.4 * ease(18., 4., p.y) * ease(44., 30., p.x.abs()) + 0.5 * slow(p, 0.08)
    };
    ground(s, [112., 100.], [80, 72], high, |p, _, steep| {
        let c = mix([122, 136, 82], [162, 152, 102], 0.5 + 0.8 * slow(p, 0.07));
        mix(c, [176, 166, 152], 1.5 * steep - 0.3)
    });
    let y = LOW + 5.;
    let c: Colour = if new {
        [236, 226, 204]
    } else {
        [206, 190, 156]
    };
    // The terrace, like a horseshoe that's been put down carefully.
    let n = 18;
    let at = |k: f32, r: f32| {
        let a = PI + PI * k / n as f32;
        Vec2::new(r * a.cos(), r * a.sin() - 4.)
    };
    let mut floor: Vec<Vec2> = (0..=n).map(|k| at(k as f32, 17.)).collect();
    floor.extend([Vec2::new(17., 12.), Vec2::new(-17., 12.)]);
    s.polygon(tone(c, -12), &floor, LOW - 1., y);
    for k in 0..n {
        let (a, b) = (at(k as f32, 17.4), at(k as f32 + 1., 17.4));
        if (7..11).contains(&k) {
            continue;
        }
        let h = if new { 6.6 } else { 2.6 + 3.6 * odd(k + 3) };
        s.walling(c, [a, b], 1.2, [y - 2., y + h]);
        if k % 3 == 1 && s.near() {
            let m = 0.5 * (at(k as f32, 16.7) + at(k as f32 + 1., 16.7));
            s.post(
                [116, 102, 86],
                m,
                &[(0.5, y + 1.6), (0.5, y + 3.6), (0., y + 4.2)],
                7,
            );
            if new {
                s.post(
                    WHITE,
                    0.95 * m,
                    &[(0.34, y + 1.5), (0.3, y + 2.9), (0., y + 3.5)],
                    6,
                );
            }
        }
    }
    for k in 0..=12 {
        let p = at(1.5 * k as f32, 13.4);
        if k == 6 {
            continue;
        }
        if new {
            column(s, tone(c, 8), p, y, [0.42, 5.4]);
        } else if k % 2 == 0 {
            column(s, tone(c, 8), p, y, [0.42, 1.2 + 2.6 * odd(k + 60)]);
        }
    }
    if new {
        for k in 0..n {
            if (7..11).contains(&k) {
                continue;
            }
            let (a, b) = (
                0.5 * (at(k as f32, 17.) + at(k as f32, 13.)),
                0.5 * (at(k as f32 + 1., 17.) + at(k as f32 + 1., 13.)),
            );
            s.walling(tone(TILE, 10), [a, b], 5.4, [y + 5.3, y + 6.]);
        }
    }
    // The little house at the back, for whoever it is that lives in springs.
    let z = -23.;
    for d in [-1., 1.] {
        s.block(c, [4.4 * d, z, 1.2, 10.], y - 2., y + 8.);
    }
    s.block(c, [0., z - 5., 10., 1.2], y - 2., y + 8.);
    s.block(tone(c, -12), [0., z, 8., 10.], y - 2., y + 0.5);
    for d in [-3., 3.] {
        column(s, tone(c, 8), Vec2::new(d, z + 6.4), y, [0.5, 7.4]);
    }
    s.block(c, [0., z + 6., 10.6, 1.8], y + 7.3, y + 8.3);
    if new {
        s.ridged(TILE, [0., z + 0.6, 13.4, 11.4], y + 8.2, 2.8);
        s.post(
            WHITE,
            Vec2::new(0., z - 2.),
            &[(0.9, y + 0.4), (0.7, y + 3.6), (0.3, y + 4.4)],
            8,
        );
    } else {
        s.block(tone(c, -6), [0., z - 1.6, 9.6, 6.], y + 7.9, y + 8.5);
    }
    // The basin's two rounds stuck together. Nobody's said why.
    let b = LOW + 1.6;
    for d in [-4., 4.] {
        s.ring(c, Vec2::new(d, 21.), [4.6, 5.6], b - 1.4, b + 1.);
        s.post(
            if new { [86, 156, 172] } else { [132, 142, 112] },
            Vec2::new(d, 21.),
            &[(4.7, b - 1.), (4.7, b + 0.5)],
            14,
        );
    }
    for d in [-1., 1.] {
        for k in 0..6 {
            s.block(
                tone(c, -4 * (k % 2)),
                [13. * d, 20.2 - 1.4 * k as f32, 5., 1.5],
                LOW - 0.6,
                LOW + 1.2 + 0.66 * k as f32,
            );
        }
    }
    if new {
        s.girder(
            c,
            1.2,
            Vec3::new(9., b - 0.2, 24.),
            Vec3::new(76., b - 1., 24.),
            [1.8, 1.4],
        );
        folk(
            s,
            &[(-3., 28.), (-1., 29.), (6., 29.)],
            high(Vec2::new(0., 28.)),
        );
        folk(s, &[(0., -8.), (2., -4.), (-4., 0.)], y);
    } else {
        for i in 0..4 {
            let x = 24. + 15. * i as f32;
            s.block(c, [x, 24., 7. + 4. * odd(i), 1.8], LOW - 0.4, LOW + 2.2);
        }
        folk(s, &[(-2., 2.), (0., 3.), (4., 30.)], y);
        bits(s, c, [34., 30.], 40, high, |p| p.y > 28.);
    }
    wood(s, [108., 96.], 190, 8., high, |p| {
        p.x.abs() < 27. && p.y > -36. || p.y > 12. && p.x > 0. && p.y < 34.
    });
}

/// A temple front-on to `+z`, with four columns, or what's left.
fn temple(s: &mut Site, x: f32, c: Colour, [l, w, h]: [f32; 3], lo: f32, whole: bool) {
    let z = -26.;
    s.block(tone(c, -8), [x, z, l + 1., w + 1.], lo - 1., lo + 2.6);
    let up = lo + 2.5;
    let back = [x, z - 0.18 * w, l - 1., 0.62 * w];
    s.block(c, back, up, up + if whole { h } else { 0.7 * h });
    s.patch(
        DARK,
        Vec3::new(x, up, z + 0.13 * w + 0.03),
        Vec2::Y,
        [-1.1, 1.1],
        [0., 0.6 * h],
    );
    for i in 0..4 {
        let p = Vec2::new(x + (l - 1.6) * (i as f32 / 3. - 0.5), z + 0.44 * w);
        column(s, tone(c, 8), p, up, [0.5, h]);
    }
    s.block(c, [x, z + 0.44 * w, l, 1.5], up + h - 0.1, up + h + 1.1);
    if whole {
        s.block(c, [x, z, l, w], up + h - 0.1, up + h + 1.);
        // The roof goes front to back, so this is the pointed end.
        for k in 0..5 {
            let t = k as f32 / 5.;
            s.block(
                tone(TILE, 4 * k),
                [x, z, (l + 0.8) * (1. - t), w + 0.8],
                up + h + 0.9 + 0.5 * k as f32,
                up + h + 1.45 + 0.5 * k as f32,
            );
        }
    } else {
        for k in 0..4 {
            let t = k as f32 / 5.;
            s.block(
                tone(c, 4),
                [x, z + 0.44 * w, l * (1. - t), 1.3],
                up + h + 1. + 0.5 * k as f32,
                up + h + 1.55 + 0.5 * k as f32,
            );
        }
    }
}

/// The three temples at Sbeitla. Most people share. These didn't want to.
pub(super) fn sbeitla(s: &mut Site) {
    let phase = s.phase.unwrap_or("stood");
    let whole = phase == "market";
    let high = |p: Vec2| LOW + 0.6 + 0.4 * slow(p, 0.06) * ease(54., 66., p.length());
    ground(s, [96., 92.], [48, 46], high, |p, _, _| {
        if p.x.abs() < 31. && p.y > -37. && p.y < 37. {
            mix([216, 202, 172], [202, 186, 152], 0.5 + 0.8 * slow(p, 0.2))
        } else {
            mix([192, 166, 116], [162, 152, 96], 0.5 + 0.8 * slow(p, 0.07))
        }
    });
    let y = LOW + 0.6;
    let c: Colour = if whole {
        [232, 212, 172]
    } else {
        [216, 186, 136]
    };
    if phase == "fallen" {
        for (i, x) in [-16., 0., 16.].into_iter().enumerate() {
            s.block(tone(c, -8), [x, -26., 11.6, 17.], y - 1., y + 2.6);
            s.block(c, [x, -29., 10., 9.], y + 2.4, y + 4. + 2. * odd(i + 2));
            for k in 0..4 {
                let p = Vec2::new(x - 4. + 2.7 * k as f32, -19.);
                let a = p + Vec2::new(0.8, 4.) + 5. * Vec2::from_angle(1.2 + odd(k + 4 * i));
                s.rod(
                    tone(c, 8),
                    Vec3::new(p.x, y + 0.5, p.y + 4.),
                    Vec3::new(a.x, y + 0.5, a.y + 2.),
                    0.46,
                );
            }
        }
        s.block(c, [0., 30., 30., 1.6], y - 0.5, y + 3.);
        bits(s, c, [30., 34.], 110, high, |_| true);
        folk(s, &[(6., 14.), (-12., 22.)], y);
    } else {
        for (x, k) in [
            (-16., [11., 16., 7.4]),
            (0., [11.6, 17., 8.6]),
            (16., [11., 16., 7.4]),
        ] {
            temple(s, x, c, k, y, whole);
        }
        for d in [-8., 8.] {
            s.block(c, [d, -24., 5., 2.4], y + 4.9, y + 6.2);
            s.block(c, [d, -24., 5., 2.4], y + 1.9, y + 2.6);
        }
        for (x, l, n) in [(-16., 11., 7), (16., 11., 7)] {
            for k in 0..n {
                s.block(
                    tone(c, 6 * (k % 2)),
                    [x, -17.2 + 0.7 * k as f32, l - 2., 0.72],
                    y - 0.5,
                    y + 2.5 - 0.34 * k as f32,
                );
            }
        }
        for d in [-1., 1.] {
            s.block(
                tone(c, -6),
                [30. * d, 0., 1.4, 70.],
                y - 0.6,
                y + if whole { 4.6 } else { 3. },
            );
        }
        // The way in's an arch with two smaller ones, one each side, for smaller people.
        let z = 36.;
        for x in [-28.0_f32, -19., -10., -4.4, 4.4, 10., 19., 28.] {
            let l = if x.abs() < 11. { 2.4 } else { 9. };
            s.block(
                c,
                [x, z, l, 2.6],
                y - 0.6,
                y + if x.abs() < 11. { 7. } else { 4. },
            );
        }
        s.block(c, [0., z, 23., 2.6], y + 6.4, y + 8.4);
        s.block(c, [7.2, z, 4., 2.6], y + 4.2, y + 6.6);
        s.block(c, [-7.2, z, 4., 2.6], y + 4.2, y + 6.6);
        s.block(tone(c, 10), [0., z, 24., 3.4], y + 8.3, y + 8.9);
        if whole {
            for d in [-1., 1.] {
                for k in 0..9 {
                    column(
                        s,
                        tone(c, 8),
                        Vec2::new(25. * d, -12. + 5. * k as f32),
                        y,
                        [0.36, 4.2],
                    );
                }
                s.block(tone(TILE, 6), [27.4 * d, 8., 6., 44.], y + 4.1, y + 4.7);
            }
            for (i, (x, z)) in [(-12., 6.), (-4., 16.), (8., 8.), (14., 20.)]
                .into_iter()
                .enumerate()
            {
                s.block(
                    [[206, 92, 72], [236, 206, 116], [92, 132, 172], WHITE][i],
                    [x, z, 4., 3.],
                    y + 2.2,
                    y + 2.5,
                );
                for (a, b) in [(-1.8, -1.3), (-1.8, 1.3), (1.8, -1.3), (1.8, 1.3)] {
                    s.rod(
                        OAK,
                        Vec3::new(x + a, y - 0.2, z + b),
                        Vec3::new(x + a, y + 2.3, z + b),
                        0.07,
                    );
                }
                folk(s, &[(x, z + 2.4), (x + 1.4, z + 2.8)], y);
            }
        } else {
            folk(s, &[(-3., 10.), (-1., 11.), (12., 4.)], y);
            bits(s, c, [27., 24.], 26, high, |p| p.y > 0. || p.x.abs() > 19.);
        }
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(86., 82.) * (0.72 + 0.2 * odd(i));
        bush(s, p, high(p), 4.4, i);
    }
}

/// Mantasoa. There's a queen, and a man from Gascony, and she's told him to make everything.
pub(super) fn mantasoa(s: &mut Site) {
    let works = s.phase == Some("works");
    let pond = |p: Vec2| ((p - Vec2::new(62., 26.)) / Vec2::new(30., 24.)).length();
    let high = |p: Vec2| {
        LOW + 0.4
            + 1.2 * ease(0.95, 1.12, pond(p))
            + 11. * ease(-34., -96., p.y)
            + 0.6 * slow(p, 0.06) * ease(1., 1.3, pond(p))
    };
    ground(s, [112., 100.], [84, 76], high, |p, _, _| {
        if pond(p) < 1. {
            [86, 132, 142]
        } else if p.x.abs() < 24. && p.y.abs() < 24. {
            mix([186, 122, 86], [172, 132, 92], 0.5 + 0.8 * slow(p, 0.1))
        } else {
            mix([126, 146, 82], [156, 152, 96], 0.5 + 0.8 * slow(p, 0.07))
        }
    });
    let y = high(Vec2::ZERO);
    let c: Colour = [172, 162, 150];
    // The furnace. It's a fat stone tower and it's been told to be hot.
    s.taper(c, [0., 0., 11., 11.], y - 1., y + 11., [7.4, 7.4]);
    for k in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * k as f32, |s| {
            s.block([96, 82, 72], [0., 5.3, 3.4, 0.9], y - 0.2, y + 3.4);
        });
    }
    let brick = [186, 106, 76];
    let halls = [
        [-24., -4., 14., 30.],
        [22., -14., 26., 12.],
        [-6., -28., 30., 11.],
    ];
    for (i, at) in halls.into_iter().enumerate() {
        let v = high(Vec2::new(at[0], at[1]));
        if works {
            s.block([c, brick, c][i], at, v - 1.4, v + 6.);
            s.ridged(
                [142, 116, 82],
                [at[0], at[1], at[2] + 1.6, at[3] + 1.6],
                v + 5.9,
                4.6,
            );
            let n = (at[2] / 4.6) as usize;
            for k in 0..n {
                door(
                    s,
                    [
                        at[0] - 0.5 * at[2] + at[2] * (k as f32 + 0.5) / n as f32,
                        at[1] + 0.5 * at[3],
                    ],
                    v + 0.9,
                    [1.6, 3.2],
                );
            }
        } else {
            s.rooms_left([c, brick, c][i], at, [3, 2], 0.9, [v - 0.4, 3.4]);
        }
    }
    if works {
        s.post(
            brick,
            Vec2::new(0., -3.4),
            &[(1.9, y + 9.), (1.3, y + 19.4)],
            10,
        );
        for k in 0..4 {
            s.boulder(
                [212, 208, 204],
                Vec2::new(0.8 * k as f32, -3.4 - 1.2 * k as f32),
                y + 18. + 1.9 * k as f32 - 0.3 * (k * k) as f32,
                0.9 + 0.35 * k as f32,
            );
        }
        // Cannons in one heap, and teacups in the other. Don't mix them up.
        for k in 0..6 {
            let (x, v) = (11. + 1.5 * (k % 3) as f32, 0.5 + 0.8 * (k / 3) as f32);
            s.rod(
                [82, 84, 88],
                Vec3::new(x, y + v, 10.),
                Vec3::new(x, y + v, 14.4),
                0.44,
            );
        }
        for k in 0..12 {
            s.boulder(
                WHITE,
                Vec2::new(4. + 0.9 * (k % 4) as f32, 15. + 0.9 * (k / 4) as f32),
                y - 0.05,
                0.34,
            );
        }
        for k in 0..12 {
            let p = Vec2::new(-12. + 5. * (k % 6) as f32, 20. + 6. * (k / 6) as f32);
            folk(s, &[(p.x, p.y)], high(p));
            s.boulder([126, 96, 76], p, high(p) + 1.66, 0.34);
        }
        for i in 0..9 {
            let p = Vec2::new(-82. + 13. * i as f32, 58. + 8. * odd(i));
            hut(s, p, high(p), 2.6);
        }
    } else {
        bits(s, c, [40., 34.], 70, high, |p| {
            p.length() > 9. && pond(p) > 1.1
        });
        for (x, z) in [(-12., 12.), (9., 17.), (14., 2.)] {
            s.rod(
                [92, 84, 82],
                Vec3::new(x, y + 0.3, z),
                Vec3::new(x + 3., y + 0.3, z + 1.8),
                0.4,
            );
        }
        folk(s, &[(4., 20.), (-36., 24.)], y);
        s.block(
            [176, 96, 72],
            [-50., 30., 12., 8.],
            high(Vec2::new(-50., 30.)) - 1.,
            high(Vec2::new(-50., 30.)) + 5.,
        );
        s.ridged(
            THATCH,
            [-50., 30., 14., 10.],
            high(Vec2::new(-50., 30.)) + 4.9,
            4.,
        );
        door(s, [-50., 34.], high(Vec2::new(-50., 30.)), [1.4, 2.4]);
    }
    wood(s, [108., 96.], 170, 11., high, |p| {
        p.x.abs() < 44. && p.y.abs() < 42. || pond(p) < 1.2 || p.y > 46.
    });
}

/// The church at Ambodifotatra. The sea's at `+x`.
pub(super) fn church(s: &mut Site) {
    let new = s.phase == Some("built");
    let shore = |p: Vec2| p.x - 24. - 4. * (0.07 * p.y).sin();
    let high = |p: Vec2| {
        let sea = ease(-2., 8., shore(p));
        LOW + 2.6 - 2.5 * sea + 3. * ease(-20., -90., p.x) + 0.3 * slow(p, 0.08) * (1. - sea)
    };
    ground(s, [96., 92.], [78, 76], high, |p, _, _| {
        let d = shore(p);
        if d > 5. {
            mix([112, 186, 182], [62, 132, 156], (d - 5.) / 40.)
        } else if d > -3. {
            [236, 220, 182]
        } else {
            mix([112, 142, 72], [142, 156, 86], 0.5 + 0.8 * slow(p, 0.08))
        }
    });
    let y = LOW + 2.6;
    let (c, roof): (Colour, Colour) = if new {
        ([232, 220, 192], [162, 126, 86])
    } else {
        ([240, 226, 182], [196, 62, 52])
    };
    s.block(c, [0., 0., 13., 27.], y - 1., y + 7.);
    // The roof goes front to back.
    s.placed(Vec2::ZERO, 0.5 * PI, |s| {
        s.ridged(roof, [0., 0., 28.6, 15.], y + 6.9, 4.6)
    });
    for d in [-1., 1.] {
        for k in 0..5 {
            s.block(
                tone(c, -10),
                [6.7 * d, -10. + 5. * k as f32, 0.8, 1.],
                y - 0.6,
                y + 6.,
            );
            if s.near() {
                s.patch(
                    DARK,
                    Vec3::new(6.53 * d, y + 2., -7.5 + 5. * (k % 4) as f32),
                    Vec2::X * d,
                    [-0.6, 0.6],
                    [0., 2.8],
                );
            }
        }
    }
    s.block(tone(c, 6), [0., 14.6, 5.4, 3.6], y - 1., y + 11.);
    s.block(tone(c, -12), [0., 14.6, 6., 4.2], y + 7.6, y + 8.1);
    s.taper(roof, [0., 14.6, 6., 4.2], y + 10.9, y + 14.6, [0.2, 0.2]);
    s.rod(
        [92, 86, 82],
        Vec3::new(0., y + 14.3, 14.6),
        Vec3::new(0., y + 16.4, 14.6),
        0.1,
    );
    s.block([92, 86, 82], [0., 14.6, 1.1, 0.16], y + 15.5, y + 15.7);
    door(s, [0., 16.4], y, [1.9, 3.4]);
    s.patch(
        DARK,
        Vec3::new(0., y + 8.6, 16.43),
        Vec2::Y,
        [-0.7, 0.7],
        [0., 1.6],
    );
    if new {
        // It's iron, the altar, and it's from an empress. It's quite heavy to say thank you for.
        s.block([92, 96, 102], [5., 22., 3.4, 1.5], y + 0.5, y + 1.9);
        s.block([112, 116, 122], [5., 22., 3.8, 1.8], y + 1.8, y + 2.1);
        for d in [-1., 1.] {
            s.rod(
                OAK,
                Vec3::new(5. + d, y + 0.3, 19.),
                Vec3::new(5. + d, y + 0.3, 26.),
                0.16,
            );
        }
        folk(
            s,
            &[
                (2.4, 20.),
                (2.4, 24.),
                (7.6, 20.),
                (7.6, 24.),
                (-4., 21.),
                (-5., 22.),
            ],
            y,
        );
        s.placed(Vec2::new(62., 20.), 1.9, |s| {
            let side = [(-11., 2.4), (7., 2.8), (13., 0.), (7., -2.8), (-11., -2.4)];
            s.polygon([82, 66, 56], &side.map(Vec2::from), LOW - 0.4, LOW + 3.);
            for x in [-5., 4.] {
                s.rod(
                    OAK,
                    Vec3::new(x, LOW + 2.8, 0.),
                    Vec3::new(x, LOW + 17., 0.),
                    0.24,
                );
                s.block([236, 228, 206], [x + 0.5, 0., 0.2, 8.], LOW + 6., LOW + 11.);
                s.block(
                    [236, 228, 206],
                    [x + 0.5, 0., 0.2, 6.],
                    LOW + 11.5,
                    LOW + 15.5,
                );
            }
        });
    } else {
        folk(
            s,
            &[(-3., 21.), (-1., 22.), (1., 21.), (3., 23.), (6., 20.)],
            y,
        );
        s.block([226, 216, 192], [0., 27., 3., 16.], y - 0.5, y + 0.32);
    }
    for i in 0..30 {
        let p = Vec2::new(18. - 96. * odd(i), -84. + 168. * odd(i + 50));
        if p.x.abs() < 13. && p.y > -20. && p.y < 36. || (p / Vec2::new(96., 92.)).length() > 0.9 {
            continue;
        }
        if i % 5 == 0 && p.x < -20. {
            hut(s, p, high(p), 2.6);
        } else {
            palm(s, p, high(p), 8. + 4. * odd(i + 90));
        }
    }
}
