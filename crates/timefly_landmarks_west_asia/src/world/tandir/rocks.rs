//! Rooms cut out of rock, and rooms made of it.
use super::*;

/// Koramaz. It's a round room with a hundred and twelve little holes in the wall, and somebody's in every one. They've each got a pot. It's very tidy and nobody pushes.
pub(super) fn koramaz(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [38., 34.];
    let high = |p: Vec2| {
        let cliff = p.y + 1.4 + 2.2 * slow(p, 0.14);
        LOW + 1.6
            + 8.9 * ease(0.8, -2.6, cliff) * ease(5.3, 6.5, p.length())
            + 2.2 * ease(-8., -26., p.y)
            + 0.3 * slow(p, 0.2)
    };
    ground(s, half, [128, 116], high, |p, _, steep| {
        mix(
            mix([158, 158, 92], [188, 172, 118], 0.5 + 0.9 * slow(p, 0.09)),
            mix([214, 190, 152], [190, 164, 130], 0.5 + 0.9 * slow(p, 0.17)),
            ease(0.35, 0.9, steep),
        )
    });
    let rock: Colour = [216, 192, 154];
    let y = LOW + 1.9;
    let n = s.steps(36, 24, 14);
    let turn = [0.98 * PI, 2.02 * PI];
    s.post(tone(rock, -16), Vec2::ZERO, &[(5.2, y - 1.5), (5.2, y)], n);
    s.arc(rock, Vec2::ZERO, [4.6, 2.4], turn, n, [y - 1., y + 4.9]);
    // The ceiling goes in and in, like the inside of half an egg.
    let rows = s.steps(7, 5, 3);
    for k in 0..rows {
        let t = (k as f32 + 1.) / rows as f32;
        let r = 4.6 * (1. - t * t).max(0.).sqrt();
        let lo = y + 4.8 + 3.1 * k as f32 / rows as f32;
        s.arc(
            tone(rock, 4 - 3 * k as i32),
            Vec2::ZERO,
            [r, 7. - r],
            turn,
            n,
            [lo, lo + 3.1 / rows as f32 + 0.1],
        );
    }
    for i in 0..if s.near() { 112 } else { 0 } {
        let (row, col) = (i / 16, i % 16);
        let a = PI + PI * (col as f32 + 0.5) / 16.;
        let v = Vec2::from_angle(a);
        let h = y + 0.7 + 0.58 * row as f32;
        let q = 4.56 * v;
        s.patch(SHADE, Vec3::new(q.x, h, q.y), -v, [-0.2, 0.2], [0., 0.38]);
        if !now {
            // That's them.
            let q = 4.46 * v;
            s.post(
                tone([186, 112, 76], (i * 7) % 19 - 9),
                q,
                &[(0.07, h + 0.01), (0.13, h + 0.14), (0.07, h + 0.28)],
                6,
            );
        }
    }
    let c = Vec2::new(0., -12.);
    let g = high(c);
    if now {
        // The pigeons' front door. It's on the roof, because they're pigeons.
        for v in [
            [-1.1, 0., 0.5, 2.7],
            [1.1, 0., 0.5, 2.7],
            [0., -1.1, 2.2, 0.5],
            [0., 1.1, 2.2, 0.5],
        ] {
            s.block(
                tone(rock, -20),
                [c.x + v[0], c.y + v[1], v[2], v[3]],
                g - 1.,
                g + 2.8,
            );
        }
        s.block(SHADE, [c.x, c.y, 1.8, 1.8], g - 0.5, g + 1.9);
        for i in 0..22 {
            let p = Vec2::new(-14. + 28. * odd(i), -15. + 7. * odd(i + 40));
            if (p - c).length() > 2. {
                pigeon(s, i, p, high(p) + 0.05);
            }
        }
        for i in 0..5 {
            let p = Vec2::new(-2.6 + 1.2 * i as f32, 0.4 + 2. * odd(i + 77));
            pigeon(s, i, p, y);
        }
    } else {
        for i in 0..7 {
            let p = Vec2::new(-7. - 1.1 * (i % 4) as f32, 4. + 1.4 * (i / 4) as f32);
            s.post(
                [184, 112, 76],
                p,
                &[
                    (0.16, high(p) - 0.1),
                    (0.3, high(p) + 0.35),
                    (0.14, high(p) + 0.66),
                ],
                7,
            );
        }
    }
    let q = Vec2::new(-22., -16.);
    big(s, q, high(q), 11.);
    for i in 0..s.steps(54, 36, 14) {
        let p = Vec2::new(-34. + 68. * odd(i), -30. + 60. * odd(i + 90));
        if on(1.08 * p, half) && p.length() > 11. && p.x.abs() > 6. && (p - q).length() > 4. {
            bush(s, p, high(p), 1.2 + 2. * odd(i), i);
        }
    }
    crowd(s, if now { 5 } else { 9 }, [3., 14., 14., 9.], LOW + 1.6);
}

/// Mor Gabriel. It's been a monastery since before there was a Tuesday, nearly. They still get up at five.
pub(super) fn gabriel(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [86., 80.];
    let high = |p: Vec2| {
        LOW + 1. + 5. * ease(84., 50., (p * Vec2::new(1., 1.08)).length()) + 0.4 * slow(p, 0.05)
    };
    ground(s, half, [110, 104], high, |p, _, _| {
        mix([178, 122, 84], [198, 152, 108], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 6.2;
    let c: Colour = [226, 204, 160];
    s.block(tone(c, -14), [0., 0., 74., 62.], y - 5., y + 0.3);
    // The big church goes sideways. You come in and it's all to the left and the right of you.
    s.block(c, [0., 0., 28., 21.], y, y + 9.);
    let steps = s.steps(7, 5, 3);
    for k in 0..steps {
        let at = |k: usize| k as f32 / steps as f32;
        let wide = 15. * (1. - at(k) * at(k)).max(0.).sqrt();
        s.block(
            tone(c, 7),
            [0., 0., 27., wide],
            y + 8.9 + 3.6 * at(k) - 0.1,
            y + 8.9 + 3.6 * at(k + 1),
        );
    }
    for (i, x) in [-8., 0., 8.].into_iter().enumerate() {
        s.light(
            SHADE,
            Vec3::new(x, y + 0.3, 10.56),
            Vec2::Y,
            [2.2, if i == 1 { 4.6 } else { 3.6 }],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(x, y + 6., 10.56),
            Vec2::Y,
            [0.9, 1.7],
            true,
        );
    }
    // Theodora's. Eight arches, and a round roof made of bricks. It got used for the cooking.
    let t = Vec2::new(-26., -12.);
    s.post(tone(c, -6), t, &[(7.8, y - 0.5), (7.8, y + 8.6)], 8);
    for k in 0..8 {
        let v = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
        let q = t + 7.24 * v;
        s.light(SHADE, Vec3::new(q.x, y + 0.4, q.y), v, [3., 5.4], true);
    }
    s.dome_on([196, 136, 100], [t.x, t.y], y + 8.5, 6.9, 5.2);
    for (i, r) in [
        [24., -14., 18., 16.],
        [26., 6., 16., 14.],
        [-26., 11., 18., 18.],
        [0., -22., 26., 12.],
    ]
    .into_iter()
    .enumerate()
    {
        let h = 5.4 + 1.3 * (i % 3) as f32;
        s.block(tone(c, 3 - 4 * i as i32), r, y - 1., y + h);
        let (x, z) = (r[0], r[1] + 0.5 * r[3]);
        arches(
            s,
            SHADE,
            [Vec2::new(x - 0.45 * r[2], z), Vec2::new(x + 0.45 * r[2], z)],
            Vec2::Y,
            4,
            y + 0.4,
            [1.8, 3.2],
        );
    }
    let w = [[-36., -30.], [36., -30.], [36., 30.], [5., 30.]];
    let v = [[-5., 30.], [-36., 30.], [-36., -30.]];
    let top = if now { 5.6 } else { 7. };
    for part in [&w[..], &v[..]] {
        for k in part.windows(2) {
            walls(
                s,
                tone(c, -3),
                &[Vec2::from(k[0]), Vec2::from(k[1])],
                [y - 4., y + top],
                8.,
                &[0.],
            );
        }
    }
    s.block(tone(c, 5), [0., 30., 11., 4.], y + 5.4, y + 8.4);
    for x in [-4.6, 4.6] {
        s.block(tone(c, 2), [x, 30., 2.6, 4.], y - 4., y + 5.6);
    }
    belfry(s, c, Vec2::new(17., 19.), y, now);
    for i in 0..s.steps(64, 44, 20) {
        let a = TAU * i as f32 / 64. + 0.1 * odd(i);
        let p = Vec2::new(
            (56. + 15. * odd(i + 3)) * a.cos(),
            (47. + 15. * odd(i + 8)) * a.sin(),
        );
        if on(1.06 * p, half) && !(p.y > 30. && p.x.abs() < 9.) {
            bush(s, p, high(p), 3. + 2. * odd(i), i);
        }
    }
    crowd(s, if now { 22 } else { 26 }, [0., 20., 30., 12.], y + 0.3);
}

/// The bells. They didn't have any at the start, so there was a board and you hit it.
fn belfry(s: &mut Site, c: Colour, p: Vec2, y: f32, now: bool) {
    let h = if now { 15. } else { 6. };
    s.block(tone(c, 4), [p.x, p.y, 4.4, 4.4], y - 1., y + h);
    if !now {
        s.block([138, 98, 66], [p.x, p.y + 3.4, 3., 0.2], y + 1.6, y + 2.1);
        return;
    }
    for (x, z) in [(-1.7, -1.7), (1.7, -1.7), (-1.7, 1.7), (1.7, 1.7)] {
        s.block(c, [p.x + x, p.y + z, 0.8, 0.8], y + h - 0.1, y + h + 3.2);
    }
    s.block(tone(c, 6), [p.x, p.y, 4.8, 4.8], y + h + 3.1, y + h + 3.6);
    s.dome_on(tone(c, 9), [p.x, p.y], y + h + 3.5, 2., 1.8);
    s.post(
        [152, 124, 72],
        p,
        &[(0.8, y + h + 1.1), (0.5, y + h + 2.1), (0.1, y + h + 2.6)],
        8,
    );
}
