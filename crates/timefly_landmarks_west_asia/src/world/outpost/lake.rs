//! Round the lake. It's very low down and very quiet, and everybody who went there told somebody.
use super::*;

/// Bar'am. It's a front. It's the best front anybody's got, and you go in and you're outside again.
pub(super) fn baram(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [60., 60.], 3., |p| {
        let grass = mix([122, 148, 78], [176, 162, 106], 0.5 + 0.9 * slow(p, 0.06));
        mix(
            [212, 196, 164],
            grass,
            ease(13., 24., (p / Vec2::new(1., 1.2)).length()),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [222, 208, 180];
    s.block(tone(c, -5), [0., 0., 16.4, 26.], y - 1., y + 0.64);
    let h = 8.6;
    // The front: three doors, and one window like half a pie.
    let z = 8.;
    for (x, l) in [(-7., 1.2), (-3.4, 2.6), (3.4, 2.6), (7., 1.2)] {
        s.block(c, [x, z, l, 1.1], y, y + 4.);
    }
    s.block(c, [0., z, 15.2, 1.1], y + 3.4, y + if now { 6. } else { h });
    for x in [-5.55, 0., 5.55] {
        let w = if x == 0. { 2.9 } else { 2. };
        s.block(tone(c, 12), [x, z + 0.1, w + 0.7, 1.16], y + 3.3, y + 3.8);
    }
    let pie: Vec<_> = (0..=8)
        .map(|i| 1.7 * Vec2::from_angle(PI * i as f32 / 8.))
        .collect();
    s.relief(SHADE, Vec3::new(0., y + 4.1, z + 0.56), Vec2::Y, &pie, 0.1);
    let wreath: Vec<_> = (0..9)
        .map(|i| 0.3 * Vec2::from_angle(TAU * i as f32 / 9.))
        .collect();
    s.relief(
        tone(c, -26),
        Vec3::new(0., y + 3.55, z + 0.7),
        Vec2::Y,
        &wreath,
        0.08,
    );
    for x in [-7., 7.] {
        if now {
            s.broken(c, [x, -2., 1.1, 20.], y, 2.2);
        } else {
            s.block(c, [x, -2., 1.1, 20.], y, y + h);
        }
    }
    s.block(c, [0., -12., 15.2, 1.1], y, y + if now { 1.9 } else { h });
    let inside = [[-3.4, 6.], [-3.4, -10.], [3.4, -10.], [3.4, 6.]].map(Vec2::from);
    for k in 0..3 {
        columns::row(
            s,
            tone(c, 7),
            [inside[k], inside[k + 1]],
            if k == 1 { 3 } else { 6 },
            [y + 0.6, 4.4],
            0.34,
            !now,
        );
    }
    // The porch. Six outside, and one's got a friend still holding on.
    for i in 0..6 {
        let p = Vec2::new(-7. + 2.8 * i as f32, 12.);
        if !now || i == 5 {
            columns::column(s, tone(c, 7), p, [y + 0.6, 4.6], 0.36);
        } else {
            s.post(
                tone(c, 7),
                p,
                &[(0.36, y + 0.5), (0.34, y + 1.2 + 1.6 * odd(i))],
                8,
            );
        }
    }
    if !now {
        s.block(tone(c, 9), [0., 12., 15.6, 0.9], y + 5.15, y + 6.);
        s.taper(
            [186, 112, 82],
            [0., 10.4, 16.4, 4.6],
            y + 5.95,
            y + 7.2,
            [16.4, 2.],
        );
        s.placed(Vec2::new(0., -2.), 0.5 * PI, |s| {
            s.ridged([186, 112, 82], [0., 0., 21.6, 16.4], y + h - 0.05, 4.)
        });
        let line = [(-7.6, 0.), (0., 3.7), (7.6, 0.)].map(Vec2::from);
        s.relief(tone(c, 5), Vec3::new(0., y + h, 8.86), Vec2::Y, &line, 0.12);
        for i in 0..7 {
            let a = 2.5 + 0.72 * i as f32;
            let p = 32. * Vec2::from_angle(a);
            s.block(
                tone(c, (i * 5) % 15 - 12),
                [p.x, p.y, 9., 8.],
                y - 1.,
                y + 3.6,
            );
        }
    }
    crowd(s, if now { 5 } else { 18 }, [0., 18., 16., 7.], y);
    for i in 0..s.steps(28, 20, 7) {
        let p = Vec2::from_angle(2.4 * i as f32) * (42. + 6. * odd(i));
        bush(s, p, LOW + 1.6, 5. + 2. * odd(i), i);
    }
    bush(s, Vec2::new(-26., -30.), LOW + 2.9, 15.6, 1);
}

/// Water on the `+z` side, past `shore`.
fn lakeside(s: &mut Site, half: [f32; 2], shore: f32, yard: impl Fn(Vec2) -> bool) {
    let edge = move |p: Vec2| shore + 4. * (0.06 * p.x).sin() + 2. * (0.15 * p.x).sin();
    let [a, b] = half;
    let high = move |p: Vec2| {
        let side = ease(a - 4., a - 26., p.x.abs()) * ease(4. - b, 26. - b, p.y);
        LOW + side * (1.1 * ease(0., -3., p.y - edge(p)) + 2. * ease(-4., -16., p.y - edge(p)))
    };
    ground(s, half, [96, 92], high, |p, y, _| {
        if y < LOW + 0.4 && p.y > shore - 20. {
            return mix(
                [112, 166, 176],
                [62, 122, 152],
                ease(0., 24., p.y - edge(p)),
            );
        }
        if yard(p) {
            return [212, 198, 172];
        }
        let grass = mix([116, 150, 76], [162, 160, 100], 0.5 + 0.9 * slow(p, 0.06));
        mix(grass, [96, 92, 90], ease(-9., -4., p.y - edge(p)))
    });
    for i in 0..s.steps(60, 36, 12) {
        let x = -0.8 * a + 1.6 * a * (i as f32 + odd(i)) / s.steps(60, 36, 12) as f32;
        let r = 0.8 + 1.1 * odd(i + 70);
        s.boulder(
            tone([92, 88, 88], (i as i32 * 5) % 15 - 7),
            Vec2::new(x, edge(Vec2::new(x, 0.)) - 1. + 2. * odd(i + 90)),
            LOW - 0.3,
            r,
        );
    }
}

/// Capernaum. There's a white synagogue, and all the houses are black, so it looks like it's just had a bath. Peter lived
/// over the road. You can look down through the floor and see his kitchen.
pub(super) fn capernaum(s: &mut Site) {
    let now = s.phase == Some("now");
    lakeside(s, [90., 118.], 92., |p| {
        p.x.abs() < 28. && (-52. ..38.).contains(&p.y)
    });
    let y = LOW + 3.1;
    let c: Colour = [234, 226, 206];
    let b = tone(BASALT, 9);
    s.placed(Vec2::new(0., -16.), 0., |s| synagogue(s, now, y));
    // The black houses.
    for i in 0..15 {
        let p = Vec2::new(-20. + 10. * (i % 5) as f32, -7. + 9. * (i / 5) as f32);
        if now {
            rooms(s, b, [p.x, p.y, 9.4, 8.4], y, 1.2);
        } else {
            s.block(
                tone(b, (i * 5) % 11 - 5),
                [p.x, p.y, 8.6, 7.6],
                y - 1.,
                y + 3.2,
            );
            s.block([186, 160, 122], [p.x, p.y, 7.8, 6.8], y + 3.1, y + 3.3);
        }
    }
    // Peter's.
    let p = Vec2::new(0., 34.);
    if now {
        // It's a church on legs. It's sort of hovering. It doesn't want to tread on anything.
        for r in [4., 8.4] {
            for i in 0..8 {
                let (a, d) = (TAU * (i as f32 + 0.5) / 8., TAU / 8.);
                span(
                    s,
                    b,
                    0.9,
                    [p + r * Vec2::from_angle(a), p + r * Vec2::from_angle(a + d)],
                    [y - 1., y + 1.2],
                );
            }
        }
        for i in 0..8 {
            let q = p + 10.4 * Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            s.block([186, 182, 174], [q.x, q.y, 1.4, 1.4], y - 1., y + 4.);
        }
        let shell = |s: &mut Site, c: Colour, r: [f32; 2], y: [f32; 2]| {
            s.post(c, p, &[(r[0], y[0]), (r[1], y[1])], 8)
        };
        shell(s, [176, 172, 164], [10.6, 13.], [y + 3.9, y + 5.]);
        shell(s, [92, 122, 136], [12.4, 12.4], [y + 5., y + 8.]);
        shell(s, [196, 192, 182], [13.4, 13.4], [y + 7.9, y + 9.2]);
        shell(s, [176, 172, 164], [8., 7.], [y + 9.1, y + 10.2]);
    } else {
        s.post(tone(b, 6), p, &[(9.4, y - 1.), (9.4, y + 3.6)], 8);
        s.post([186, 112, 82], p, &[(10., y + 3.55), (5., y + 5.2)], 8);
        s.post(tone(c, -7), p, &[(4.7, y + 4.6), (4.7, y + 7.4)], 8);
        s.post([186, 112, 82], p, &[(5.3, y + 7.35), (0., y + 10.)], 8);
    }
    crowd(s, if now { 16 } else { 18 }, [0., 17.6, 44., 3.], y);
    boats(s, 98., now);
    for i in 0..s.steps(30, 20, 7) {
        let p = Vec2::new(
            if i % 2 == 0 { -1. } else { 1. } * (38. + 24. * odd(i)),
            -52. + 84. * odd(i + 50),
        );
        palm(s, p, LOW + 2.4, 6. + 3. * odd(i));
    }
    bush(s, Vec2::new(-34., -48.), LOW + 3., 18., 1);
}

/// The white one.
fn synagogue(s: &mut Site, now: bool, y: f32) {
    let c: Colour = [234, 226, 206];
    let b = tone(BASALT, 9);
    s.block(b, [4., -14., 34., 28.], y - 1., y + 1.3);
    let lo = y + 1.3;
    let h = 9.;
    for (i, (x, z, l, w)) in [
        (-9.4, -14., 1.2, 24.),
        (9.4, -14., 1.2, 24.),
        (0., -26., 20., 1.2),
        (-6.8, -2., 6.4, 1.2),
        (6.8, -2., 6.4, 1.2),
    ]
    .into_iter()
    .enumerate()
    {
        let top = if !now {
            h
        } else {
            [6.6, 2.4, 6.6, 3.6, 4.4][i]
        };
        s.block(
            tone(c, (i as i32 * 3) % 7 - 3),
            [x, z, l, w],
            lo - 0.2,
            lo + top,
        );
    }
    for k in [-1., 1.] {
        columns::row(
            s,
            tone(c, 7),
            [Vec2::new(4.8 * k, -24.), Vec2::new(4.8 * k, -4.)],
            7,
            [lo, 5.6],
            0.42,
            !now,
        );
        s.block(tone(c, 5), [8.1 * k, -14., 1., 22.], lo - 0.1, lo + 0.66);
    }
    columns::row(
        s,
        tone(c, 7),
        [Vec2::new(-4.8, -23.), Vec2::new(4.8, -23.)],
        3,
        [lo, 5.6],
        0.42,
        true,
    );
    if !now {
        s.block(c, [0., -2., 8., 1.2], lo + 4., lo + h);
        s.placed(Vec2::new(0., -14.), 0.5 * PI, |s| {
            s.ridged([190, 114, 82], [0., 0., 26., 21.], lo + h - 0.05, 4.6)
        });
        let line = [(-9.6, 0.), (0., 4.3), (9.6, 0.)].map(Vec2::from);
        s.relief(
            tone(c, 7),
            Vec3::new(0., lo + h, -0.98),
            Vec2::Y,
            &line,
            0.14,
        );
        let pie: Vec<_> = (0..=8)
            .map(|i| 1.9 * Vec2::from_angle(PI * i as f32 / 8.))
            .collect();
        s.relief(SHADE, Vec3::new(0., lo + 5.6, -1.36), Vec2::Y, &pie, 0.1);
        for x in [-6.8, 0., 6.8] {
            s.light(SHADE, Vec3::new(x, lo, -1.36), Vec2::Y, [2.2, 3.8], false);
        }
    }
    for i in 0..5 {
        s.block(
            tone(b, 9),
            [0., -0.2 + 0.8 * i as f32, 20., 0.84],
            y - 1.,
            lo - 0.22 * i as f32,
        );
    }
}

/// Fishing boats, out past `z`.
fn boats(s: &mut Site, z: f32, now: bool) {
    for i in 0..if now { 2 } else { 4 } {
        let p = Vec2::new(-44. + 26. * i as f32, z + 7. + 9. * odd(i));
        s.placed(p, 0.5 * odd(i), |s| {
            s.taper(
                [142, 102, 70],
                [0., 0., 6.4, 1.7],
                LOW - 0.2,
                LOW + 1.,
                [8.6, 2.5],
            );
            s.rod(
                OAK,
                Vec3::new(0., LOW + 0.9, 0.),
                Vec3::new(0., LOW + 6.4, 0.),
                0.12,
            );
            s.taper(
                [236, 226, 204],
                [0.2, 0., 0.12, 3.6],
                LOW + 1.9,
                LOW + 6.,
                [0.12, 2.6],
            );
            folk(s, &[(-2., 0.), (1.8, 0.2)], LOW + 0.7);
        });
    }
}

/// Tabgha. There was five loaves and two fish and five thousand people, and there was some left over. It's on the floor.
/// Whoever did the floor only put in four loaves. I think they'd had one.
pub(super) fn tabgha(s: &mut Site) {
    let now = s.phase == Some("now");
    flat(s, [90., 90.], 3., |p| {
        if p.x.abs() < 24. && (-34. ..30.).contains(&p.y) {
            return [212, 198, 172];
        }
        mix([116, 150, 76], [162, 160, 100], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 3.1;
    let c: Colour = if now {
        [212, 200, 176]
    } else {
        [226, 212, 182]
    };
    let roof: Colour = [192, 108, 76];
    // +x is east; you come in from the yard at the other end, like you're meant to.
    s.block(c, [6., -6., 30., 19.], y - 1., y + 5.);
    for k in [-1., 1.] {
        s.taper(
            roof,
            [6., -6. + 7.2 * k, 31., 5.6],
            y + 4.95,
            y + 6.6,
            [31., 2.6],
        );
        for i in 0..6 {
            let x = -5. + 4.4 * i as f32;
            s.light(
                SHADE,
                Vec3::new(x, y + 2., -6. + 9.54 * k),
                Vec2::new(0., k),
                [1., 1.9],
                true,
            );
        }
    }
    s.block(c, [6., -6., 30., 9.6], y + 4.9, y + 9.);
    s.ridged(roof, [6., -6., 31., 10.6], y + 8.95, 3.);
    s.block(c, [17., -6., 7., 24.], y - 1., y + 8.8);
    s.ridged(roof, [17., -6., 8., 25.], y + 8.75, 2.6);
    s.post(c, Vec2::new(21.4, -6.), &[(4., y - 1.), (4., y + 7.)], 10);
    s.post(
        roof,
        Vec2::new(21.4, -6.),
        &[(4.4, y + 6.95), (0.3, y + 9.)],
        10,
    );
    for z in [-9., -6., -3.] {
        s.light(SHADE, Vec3::new(-9.04, y, z), -Vec2::X, [1.5, 2.8], true);
    }
    // The yard, with a pool that's got fish in, in case.
    for (x, z, l, w) in [
        (-17., 3.4, 16., 3.),
        (-17., -15.4, 16., 3.),
        (-25.4, -6., 3., 21.8),
    ] {
        s.block(c, [x, z, l, w], y + 3., y + 3.6);
        s.taper(
            roof,
            [x, z, l + 0.8, w + 0.8],
            y + 3.55,
            y + 4.5,
            [l + 0.4, w - 1.6],
        );
    }
    for i in 0..6 {
        let x = -23. + 2.8 * i as f32;
        for z in [2.2, -14.2] {
            columns::column(s, tone(c, 9), Vec2::new(x, z), [y, 3.1], 0.24);
        }
        if i < 5 {
            columns::column(
                s,
                tone(c, 9),
                Vec2::new(-24.2, -12.6 + 3. * i as f32),
                [y, 3.1],
                0.24,
            );
        }
    }
    s.post(
        tone(c, -9),
        Vec2::new(-16., -6.),
        &[(3., y - 1.), (3., y + 0.8)],
        8,
    );
    s.post(
        [92, 156, 172],
        Vec2::new(-16., -6.),
        &[(2.5, y + 0.5), (2.5, y + 0.9)],
        8,
    );
    // The floor picture, so big you can see it from up here. It's two fish with a basket in the middle.
    let m = Vec2::new(-4., 20.);
    s.block([232, 222, 198], [m.x, m.y, 17., 9.], y - 1., y + 0.6);
    let flat_shape = |s: &mut Site, c: Colour, p: Vec2, pts: &[(f32, f32)], h: f32| {
        let line: Vec<_> = pts.iter().map(|&(x, z)| m + p + Vec2::new(x, z)).collect();
        s.polygon(c, &line, y + 0.5, y + h);
    };
    for k in [-1., 1.] {
        let fish: Vec<(f32, f32)> = (0..12)
            .map(|i| {
                let a = TAU * i as f32 / 12.;
                (1.1 * a.cos(), 2.7 * a.sin())
            })
            .collect();
        flat_shape(s, [176, 92, 76], Vec2::new(5.4 * k, -0.6), &fish, 0.66);
        flat_shape(
            s,
            [176, 92, 76],
            Vec2::new(5.4 * k, 2.6),
            &[(-1.2, 1.1), (0., -0.9), (1.2, 1.1)],
            0.68,
        );
        flat_shape(
            s,
            [72, 82, 96],
            Vec2::new(5.4 * k, -2.2),
            &[(-0.3, -0.3), (0.3, -0.3), (0.3, 0.3), (-0.3, 0.3)],
            0.72,
        );
    }
    flat_shape(
        s,
        [162, 122, 76],
        Vec2::new(0., 1.),
        &[(-1.4, 2.4), (1.4, 2.4), (2.1, -1.2), (-2.1, -1.2)],
        0.66,
    );
    for x in [-1.4, -0.5, 0.5, 1.4] {
        let bun: Vec<(f32, f32)> = (0..8)
            .map(|i| {
                (
                    0.52 * (TAU * i as f32 / 8.).cos(),
                    0.62 * (TAU * i as f32 / 8.).sin(),
                )
            })
            .collect();
        flat_shape(s, [222, 172, 102], Vec2::new(x, -0.9), &bun, 0.72);
    }
    if now {
        for i in 0..8 {
            let p = Vec2::new(-20. + 6. * i as f32, -42.);
            s.block(tone(c, -5), [p.x, p.y, 6.04, 9.], y - 2., y + 6.);
            s.light(
                SHADE,
                Vec3::new(p.x, y + 0.2, p.y + 4.54),
                Vec2::Y,
                [2., 2.8],
                true,
            );
        }
        s.taper(roof, [1., -42., 49.6, 10.4], y + 5.95, y + 8., [46., 0.4]);
    }
    crowd(s, if now { 14 } else { 16 }, [-4., 32., 34., 8.], y);
    for i in 0..s.steps(34, 22, 8) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(side * (34. + 26. * odd(i)), -56. + 88. * odd(i + 50));
        if i % 3 == 0 {
            palm(s, p, LOW + 2.4, 6. + 3. * odd(i));
        } else {
            bush(s, p, LOW + 2.4, 5. + 2.4 * odd(i), i);
        }
    }
    bush(s, Vec2::new(34., -40.), LOW + 3., 17., 1);
}
