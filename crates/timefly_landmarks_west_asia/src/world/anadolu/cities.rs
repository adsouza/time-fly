//! Old cities. They've all got a theatre or a fountain or both, because there wasn't any telly and there wasn't any pop.
use super::*;

/// Myra. The dead people have got houses in the cliff with front doors and everything. They used to be painted red and blue and yellow.
pub(super) fn myra(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 150.];
    let high = |p: Vec2| {
        let z = p.y + 6. * (0.05 * p.x).sin();
        let bowl = ease(34., 50., p.length());
        LOW + 3.
            + 24. * ease(-22., -58., z) * ease(20., -30., p.x + 22.).max(bowl)
            + 34. * ease(-54., -66., z)
            + 20. * ease(-66., -112., z)
            + 2. * slow(p, 0.07) * ease(-60., -80., z)
    };
    ground(s, half, [124, 120], high, |p, _, steep| {
        mix(
            mix(
                [204, 186, 146],
                [136, 146, 90],
                ease(0.2, 0.9, 0.5 + 0.8 * slow(p, 0.06)),
            ),
            mix(
                [212, 190, 158],
                [186, 142, 108],
                0.5 + 0.5 * (0.13 * p.x).sin(),
            ),
            ease(0.45, 0.95, steep),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [206, 196, 176];
    s.arc(
        tone(c, -4),
        Vec2::new(0., 2.),
        [0., 14.6],
        [PI, TAU],
        s.steps(20, 14, 8),
        [y - 1., y + 0.62],
    );
    seats(s, c, Vec2::new(0., 2.), [14.5, 41.], [y, 17.], now);
    s.arc(
        tone(c, -12),
        Vec2::new(0., 2.),
        [41., 2.4],
        [PI, TAU],
        s.steps(28, 18, 10),
        [y - 3., y + 18.6],
    );
    for i in 0..if s.near() { 15 } else { 0 } {
        let a = PI + PI * (i as f32 + 0.5) / 15.;
        let d = Vec2::from_angle(a);
        let p = Vec2::new(0., 2.) + 43.2 * d;
        if high(p) < y + 9. {
            s.light(SHADE, Vec3::new(p.x, y + 0.5, p.y), d, [3.4, 5.], true);
        }
    }
    s.block(tone(c, 4), [0., 14., 46., 9.], y - 1., y + 1.9);
    // The stage. There's stone faces on the blocks with their mouths open. They've forgotten their lines.
    for i in 0..9 {
        let x = -20. + 5. * i as f32;
        let h = if now { 3. + 4.6 * odd(3 * i) } else { 12. };
        s.block(
            tone(c, (i as i32 * 5) % 11 - 4),
            [x, 17., 3.4, 2.4],
            y,
            y + h,
        );
        if !now {
            s.post(
                tone(MARBLE, 4),
                Vec2::new(x, 13.4),
                &[(0.5, y + 1.8), (0.42, y + 7.)],
                s.steps(10, 7, 4),
            );
        }
    }
    if now {
        bits(s, c, 100, [0., 28., 60., 14.], y);
        for i in 0..5 {
            let p = Vec2::new(-22. + 8. * i as f32, 32.);
            s.block(tone(c, 6), [p.x, p.y, 1.8, 1.5], y - 0.3, y + 1.6);
            s.boulder(tone(c, 12), Vec2::new(p.x, p.y + 0.6), y + 0.35, 0.55);
        }
    } else {
        s.block(tone(c, 7), [0., 17., 44., 2.7], y + 7.6, y + 12.8);
        s.block(tone(MARBLE, 8), [0., 13.6, 44., 1.4], y + 6.9, y + 8.);
    }
    // The tombs. They're cut out of the rock to look like wooden houses, beams and all. It's very hard to knock on.
    for i in 0..26 {
        let x = -122. + 11. * (i % 9) as f32 + 4. * odd(i);
        let row = (i / 9) as f32;
        let z = -60. - 6. * (0.05 * x).sin() + 1.6 - 2.6 * row;
        let g = y + 24. + 10. * row + 3. * odd(i + 5);
        let (w, h) = (4.4 + 2.4 * odd(i + 2), 4.8 + 1.8 * odd(i + 7));
        let rock: Colour = tone([214, 192, 162], (i as i32 * 7) % 15 - 7);
        s.block(rock, [x, z, w, 7.], g - 2.6, g + h);
        for (u, c) in [(-0.25, SHADE), (0.25, tone(SHADE, 14))] {
            s.patch(
                c,
                Vec3::new(x + u * w, g + 0.5, z + 3.56),
                Vec2::Y,
                [-0.18 * w, 0.18 * w],
                [0., 0.6 * h],
            );
        }
        if i % 3 == 0 {
            s.ridged(tone(rock, 8), [x, z, w + 1., 7.6], g + h - 0.1, 1.9);
        } else {
            s.block(
                tone(rock, 10),
                [x, z, w + 0.9, 7.7],
                g + h - 0.1,
                g + h + 0.6,
            );
        }
        if !now {
            let paint: Colour = [[196, 62, 52], [52, 92, 166], [232, 186, 72]][i % 3];
            s.patch(
                paint,
                Vec3::new(x, g + 0.68 * h, z + 3.6),
                Vec2::Y,
                [-0.47 * w, 0.47 * w],
                [0., 0.2 * h],
            );
        }
    }
    for i in 0..40 {
        let p = Vec2::new(-116. + 232. * odd(i), 52. + 52. * odd(i + 31));
        if !on(1.1 * p, half) {
            continue;
        }
        if now && i % 2 == 0 {
            // Tomatoes live in these. They get a glass house and I have to sleep on a lampshade.
            s.block([226, 232, 232], [p.x, p.y, 15., 7.], y - 0.5, y + 2.);
            s.ridged([236, 240, 240], [p.x, p.y, 15., 7.], y + 1.95, 1.3);
        } else {
            cottage(s, p, y, i);
        }
    }
    for i in 0..s.steps(90, 60, 18) {
        let p = Vec2::new(-120. + 240. * odd(i), -74. - 36. * odd(i + 50));
        if on(1.08 * p, half) {
            bush(s, p, high(p) - 0.3, 3. + 2.6 * odd(i + 2), i);
        }
    }
    let t = Vec2::new(0., -112.);
    bush(s, t, high(t) - 0.2, 9., 1);
    crowd(s, if now { 22 } else { 40 }, [0., 6., 22., 10.], y + 0.62);
}

/// Sagalassos. It's a fountain up a mountain. The spring still works after all this time, so they've plugged it back in.
pub(super) fn sagalassos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [155., 140.];
    let high = |p: Vec2| {
        LOW + 24. + 26. * ease(-28., -74., p.y) + 46. * ease(-66., -112., p.y)
            - 20. * ease(36., 100., p.y)
            + 3. * slow(p, 0.06) * ease(34., 56., (p.y - 4.).abs().max(0.7 * p.x.abs()))
    };
    ground(s, half, [118, 108], high, |p, y, steep| {
        let snow = ease(92., 104., y + 4. * slow(p, 0.1));
        mix(
            mix(
                mix([172, 158, 118], [138, 146, 94], 0.5 + 0.9 * slow(p, 0.06)),
                [196, 188, 176],
                ease(0.45, 0.9, steep),
            ),
            [240, 242, 246],
            snow,
        )
    });
    let y = LOW + 24.;
    let c: Colour = [226, 212, 186];
    s.block(tone(c, -4), [0., 4., 62., 46.], y - 9., y + 0.62);
    let y = y + 0.62;
    for i in 0..if s.near() { 12 } else { 0 } {
        s.block(
            tone(c, -14),
            [-28.4 + 5.16 * i as f32, 6., 0.24, 40.],
            y - 0.2,
            y + 0.03,
        );
    }
    // The fountain. It's twenty-eight metres, with six little rooms for statues, and every one of them's posing.
    s.block(tone(c, 5), [0., -19., 29., 6.], y - 1.6, y + 1.9);
    s.block(tone(c, -6), [0., -21.4, 29., 1.6], y + 1.8, y + 9.);
    s.block([186, 168, 142], [0., -14.2, 24., 5.4], y - 0.5, y + 1.3);
    s.block([72, 156, 172], [0., -14.2, 22.8, 4.3], y, y + 1.38);
    let cols = 12;
    for i in 0..cols {
        let x = -13.2 + 2.4 * i as f32;
        let mid = i == 5 || i == 6;
        let z = if mid { -19.6 } else { -17.4 };
        let stone: Colour = [[206, 146, 132], [222, 206, 176], [166, 176, 172]][i % 3];
        s.post(
            stone,
            Vec2::new(x, z),
            &[(0.36, y + 1.8), (0.31, y + 6.6)],
            s.steps(12, 8, 5),
        );
        s.block(tone(c, 12), [x, z, 0.95, 0.95], y + 6.5, y + 7.2);
    }
    for k in [-1., 1.] {
        s.block(tone(c, 9), [8.2 * k, -18.9, 11.6, 4.2], y + 7.1, y + 8.3);
        for (i, u) in [3.6, 8.4, 12.8].into_iter().enumerate() {
            let x = u * k;
            s.ridged(tone(c, 6), [x, -18.2, 3.4, 3.4], y + 8.2, 1.1);
            s.light(
                tone(c, -44),
                Vec3::new(x, y + 2.2, -20.54),
                Vec2::Y,
                [2.4, 4.2],
                true,
            );
            s.standing(
                tone(MARBLE, 14 - 3 * i as i32),
                Vec2::new(x - 0.9 * k, -18.9),
                Vec2::Y,
                y + 1.9,
                2.9,
            );
        }
    }
    // And the water comes down the middle, all day, and nobody's told it there's no one thirsty.
    s.block([206, 232, 238], [0., -18.6, 2.4, 1.6], y + 0.9, y + 6.3);
    s.boulder([232, 244, 246], Vec2::new(0., -16.6), y + 0.9, 0.9);
    // Posts with people on, in the corners. It's so they can see over everybody.
    for (i, (x, z)) in [(-26., -12.), (26., -12.), (-26., 22.), (26., 22.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        let h = if now { [11., 11., 4., 7.5][i] } else { 11. };
        s.block(tone(c, 4), [x, z, 2.6, 2.6], y - 0.4, y + 1.6);
        s.post(
            tone(c, 9),
            p,
            &[(0.75, y + 1.5), (0.62, y + h)],
            s.steps(12, 8, 5),
        );
        if h > 10. {
            s.block(tone(c, 13), [x, z, 1.9, 1.9], y + h - 0.1, y + h + 0.9);
            s.standing([142, 122, 82], p, Vec2::Y, y + h + 0.8, 2.6);
        }
    }
    // A tall thing for a hero. It's got dancing girls round the bottom. They don't know who he was, but he must've been fun.
    let q = Vec2::new(-46., -20.);
    let g = high(q) + 1.;
    s.block(tone(c, -3), [q.x, q.y, 9., 9.], g - 7., g + 2.6);
    s.block(tone(c, 4), [q.x, q.y, 7.6, 7.6], g + 2.5, g + 5.2);
    for i in 0..if s.near() { 6 } else { 0 } {
        s.standing(
            tone(MARBLE, 10),
            Vec2::new(q.x - 3.1 + 1.24 * i as f32, q.y + 3.95),
            Vec2::Y,
            g + 2.9,
            2.,
        );
    }
    s.block(tone(c, 9), [q.x, q.y, 5.6, 6.4], g + 5.1, g + 10.6);
    s.light(
        SHADE,
        Vec3::new(q.x, g + 5.6, q.y + 3.26),
        Vec2::Y,
        [1.7, 3.6],
        true,
    );
    s.ridged(tone(c, 12), [q.x, q.y, 7., 7.4], g + 10.5, 2.1);
    for (i, r) in [[0., 30., 62., 8.], [-37., 8., 9., 30.], [38., 6., 9., 34.]]
        .into_iter()
        .enumerate()
    {
        if now {
            s.block(tone(c, -8), r, y - 9., y + 0.1);
            let [x, z, l, w] = r;
            for k in [-0.5, 0.5] {
                s.broken(
                    tone(c, 4 * i as i32 - 5),
                    [x, z + k * (w - 1.), l, 1.],
                    y,
                    1.7,
                );
                s.broken(
                    tone(c, 4 * i as i32 - 8),
                    [x + k * (l - 1.), z, 1., w - 2.],
                    y,
                    1.7,
                );
            }
        } else {
            s.block(tone(c, 4 * i as i32 - 5), r, y - 9., y + 5.6);
            s.ridged(TILE, [r[0], r[1], r[2] + 1., r[3] + 1.], y + 5.5, 2.);
        }
    }
    if now {
        bits(s, c, 130, [0., 26., 110., 46.], y - 1.4);
    } else {
        for i in 0..34 {
            let p = Vec2::new(-100. + 200. * odd(i), 48. + 42. * odd(i + 17));
            if on(1.1 * p, half) {
                cottage(s, p, high(p), i);
            }
        }
    }
    for i in 0..s.steps(70, 46, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.4 + 0.36 * odd(i));
        if p.y > 40. || p.x.abs() > 56. && p.y > -50. {
            bush(s, p, high(p) - 0.3, 2.6 + 2.4 * odd(i + 1), i);
        }
    }
    let t = Vec2::new(0., -109.);
    s.post(
        [240, 242, 246],
        t,
        &[(14., high(t) - 4.), (0., high(t) + 7.)],
        7,
    );
    crowd(s, if now { 18 } else { 44 }, [0., 6., 46., 26.], y);
}

/// Perge. There's a gate with two fat towers, and behind it there's a street with a stream down the middle, so you could paddle to the shops.
pub(super) fn perge(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 240.];
    let high = |p: Vec2| {
        LOW + 3.
            + 40. * ease(-142., -176., p.y) * ease(128., 84., (p.x - 6.).abs())
            + 1.5 * slow(p, 0.05) * ease(-160., -180., p.y)
    };
    ground(s, half, [110, 116], high, |p, _, steep| {
        mix(
            mix(
                [194, 168, 122],
                [144, 150, 88],
                ease(0.2, 0.9, 0.5 + 0.8 * slow(p, 0.045)),
            ),
            [186, 170, 146],
            ease(0.4, 0.9, steep),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [212, 192, 158];
    gate(s, c, y);
    street(s, c, y);
    // At the top end there's a river god lying down, and all the water comes out from under him. He's pretending he hasn't noticed.
    let z = -136.;
    for k in [-1., 1.] {
        s.block(
            tone(c, 6),
            [7.4 * k, z, 6.2, 9.],
            y - 1.,
            y + if now { 7.4 } else { 10. },
        );
        s.light(
            SHADE,
            Vec3::new(7.4 * k, y + 1., z + 4.56),
            Vec2::Y,
            [2.6, 5.],
            true,
        );
    }
    s.block(
        tone(c, -5),
        [0., z - 3., 9., 3.],
        y - 1.,
        y + if now { 6. } else { 10. },
    );
    s.block(tone(c, 9), [0., z + 1.5, 8.8, 6.], y - 1., y + 2.6);
    s.block([92, 166, 180], [0., z + 7., 8., 5.4], y, y + 1.1);
    s.block([196, 226, 234], [0., z + 4.6, 1.8, 0.5], y + 0.9, y + 2.5);
    s.boulder(MARBLE, Vec2::new(1.4, z + 3.), y + 2.5, 0.75);
    s.taper(MARBLE, [-0.6, z + 3., 4., 1.1], y + 2.5, y + 3.3, [3., 0.7]);
    // A market, with a round thing in the middle. It's for luck. Or for string.
    let q = Vec2::new(54., 24.);
    s.block(tone(c, 8), [q.x, q.y, 62., 62.], y - 1., y + 0.58);
    market(s, y, q);
    let x = -132.;
    running(s, c, y, x);
    walls(s, c, y);
    for i in 0..90 {
        let p = Vec2::new(-64. + 158. * odd(i), -120. + 120. * odd(i + 44));
        if p.x.abs() < 30. || (p - q).abs().max_element() < 38. {
            continue;
        }
        if now {
            if i % 2 == 0 {
                s.broken(
                    tone(c, (i as i32 * 5) % 13 - 6),
                    [p.x, p.y, 9., 7.],
                    y - 0.3,
                    1.4,
                );
            }
        } else {
            cottage(s, p, y, i);
        }
    }
    for i in 0..s.steps(110, 70, 20) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.77 * (i as f32 / 110.).sqrt());
        let clear = (p.x - x).abs() > 28. && p.x.abs() > 24. && (p - q).abs().max_element() > 34.;
        if clear && (now || p.x.abs() > 112.) {
            bush(s, p, high(p) - 0.3, 4. + 3. * odd(i), i);
        }
    }
    let t = Vec2::new(6., -184.);
    bush(s, t, high(t) - 0.2, 12., 2);
    crowd(
        s,
        if now { 24 } else { 50 },
        [5.4, -30., 4., 120.],
        y + 0.62,
    );
    crowd(s, 12, [0., 78., 30., 12.], y);
}

/// The temple at Aizanoi. It's for Zeus upstairs, and there's a big dark room downstairs that nobody's sure about. I'm sure. It's dark.
pub(super) fn aizanoi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [145., 130.];
    flat(s, half, 3., |p| {
        mix([176, 166, 112], [136, 152, 88], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 3.;
    let c: Colour = [214, 208, 196];
    if now {
        s.taper(
            [158, 156, 102],
            [0., 0., 92., 74.],
            y - 1.,
            y + 1.1,
            [80., 62.],
        );
    } else {
        s.block(tone(c, -6), [0., 0., 112., 92.], y - 1., y + 0.62);
    }
    for i in 0..6 {
        let d = 0.9 * i as f32;
        s.block(
            tone(c, 3 * i - 9),
            [0., 0., 58. - 2. * d, 40. - 2. * d],
            y - 1.,
            y + 1.1 + 0.34 * i as f32,
        );
    }
    let lo = y + 2.8;
    // Fifteen along the side and eight across the front. They're all one piece each. You'd only get one go at dropping it.
    let (l, w, h) = (49., 31., 9.6);
    posts(s, c, lo, [l, w, h]);
    if now {
        s.block(
            tone(c, 8),
            [-7., -0.5 * w, 36.5, 1.4],
            lo + h - 0.05,
            lo + h + 1.3,
        );
        s.block(
            tone(c, 6),
            [-0.5 * l, -2., 1.4, 29.],
            lo + h - 0.02,
            lo + h + 1.34,
        );
    } else {
        s.block(
            tone(c, 8),
            [0., 0., l + 1.8, w + 1.8],
            lo + h - 0.05,
            lo + h + 1.5,
        );
        s.ridged(tone(c, -10), [0., 0., l + 2.6, w + 2.8], lo + h + 1.4, 5.2);
    }
    for (i, r) in [
        [-1., -7.7, 32., 1.4],
        [-1., 7.7, 32., 1.4],
        [-16.3, 0., 1.4, 14.],
        [14.3, 0., 1.4, 14.],
    ]
    .into_iter()
    .enumerate()
    {
        if now && i == 3 {
            continue;
        }
        let top = if now { [8.6, 5.2, 9., 0.][i] } else { h };
        s.block(tone(c, 4 * i as i32 - 8), r, lo - 0.5, lo + top);
    }
    if !now {
        s.light(SHADE, Vec3::new(15.06, lo, 0.), Vec2::X, [3.4, 7.], false);
        s.block([222, 186, 92], [-10., 0., 3., 3.], lo, lo + 6.);
    }
    for i in 0..9 {
        s.block(
            tone(c, 2 * i - 8),
            [30. + 0.9 * i as f32, 0., 1., 15.],
            y - 1.,
            y + 2.6 - 0.24 * i as f32,
        );
    }
    // There's a lady's face that fell off the roof. She's on the ground, in leaves. She looks as if she meant to.
    if now {
        s.block(tone(c, 4), [37., -14., 3.6, 2.], y - 0.3, y + 1.4);
        s.boulder(tone(c, 11), Vec2::new(37., -13.6), y + 1.2, 1.35);
        for k in 0..5 {
            let a = PI * (0.1 + 0.2 * k as f32);
            s.boulder(
                tone(c, -3),
                Vec2::new(37. + 1.9 * a.cos(), -13.9),
                y + 1.5 + 1.5 * a.sin(),
                0.65,
            );
        }
        bits(s, c, 150, [2., 20., 92., 40.], y);
        for i in 0..18 {
            let p = Vec2::new(-90. + 30. * odd(i), 30. + 30. * odd(i + 4));
            beast(s, SHEEP, p, 6. * odd(i), y);
        }
    } else {
        for i in 0..68 {
            let t = i as f32 / 68. * 4.;
            let (k, u) = (t as usize, 2. * t.fract() - 1.);
            let p = [
                Vec2::new(53. * u, -43.),
                Vec2::new(53., 43. * u),
                Vec2::new(-53. * u, 43.),
                Vec2::new(-53., -43. * u),
            ][k];
            s.post(
                tone(c, (i * 7) % 9 - 3),
                p,
                &[(0.5, y + 0.5), (0.4, y + 6.4)],
                s.steps(8, 6, 4),
            );
        }
        for (r, a) in [
            ([0., -46., 114., 1.], [0., -44.8, 114., 5.6]),
            ([0., 46., 114., 1.], [0., 44.8, 114., 5.6]),
            ([-56., 0., 1., 91.], [-54.8, 0., 5.6, 84.]),
        ] {
            s.block(tone(c, -8), r, y - 1., y + 6.6);
            s.block(TILE, a, y + 6.3, y + 7.1);
        }
    }
    for i in 0..70 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.5 + 0.26 * i as f32 / 70.);
        if p.x.abs() < 64. && p.y.abs() < 55. || !on(1.08 * p, half) {
            continue;
        }
        if i % 3 == 0 {
            cottage(s, p, y, i);
        } else if now {
            s.post(
                [102, 138, 76],
                p,
                &[(0.5, y - 0.3), (1.3, y + 4.), (0., y + 12. + 4. * odd(i))],
                6,
            );
        }
    }
    bush(s, Vec2::new(-70., -56.), y, 21., 1);
    crowd(s, if now { 14 } else { 36 }, [44., 2., 14., 40.], y + 0.3);
}

/// Zeugma. It means a bridge, and it was made of boats. Then somebody built a dam, and now the river's come up to see what everyone was doing.
pub(super) fn zeugma(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [175., 180.];
    let edge = if now { 22. } else { 74. };
    let shore = |x: f32| edge + 7. * (0.03 * x + 1.).sin() + 3. * (0.09 * x).sin();
    let high = |p: Vec2| {
        let d = shore(p.x) - p.y;
        // Steps all the way down, like a bath.
        let run = (d / 17.).floor() + ease(0.72, 1., (d / 17.).fract());
        LOW + ease(0., 4., d) * (2. + 5.4 * run.clamp(0., 7.))
            + 24. * ease(96., 170., d)
            + 1.6 * slow(p, 0.06) * ease(110., 130., d)
    };
    ground(s, half, [128, 132], high, |p, _, steep| {
        let d = shore(p.x) - p.y;
        if d < 0. {
            let deep = ease(0., -60., d);
            return if now {
                mix([72, 142, 152], [34, 84, 112], deep)
            } else {
                mix([122, 156, 142], [82, 126, 132], deep)
            };
        }
        mix(
            mix([212, 186, 142], [176, 164, 108], 0.5 + 0.9 * slow(p, 0.05)),
            [196, 166, 124],
            ease(0.35, 0.8, steep),
        )
    });
    let c: Colour = [222, 200, 162];
    let hill = Vec2::new(-30., -126.);
    let g = high(hill);
    s.block(
        tone(MARBLE, -4),
        [hill.x, hill.y, 16., 12.],
        g - 6.,
        g + 1.4,
    );
    for i in 0..12 {
        let p = hill + Vec2::new(-6.4 + 2.56 * (i % 6) as f32, if i < 6 { -4.6 } else { 4.6 });
        let h = if now { 1.5 + odd(i) } else { 7.4 };
        s.post(
            MARBLE,
            p,
            &[(0.5, g + 1.3), (0.42, g + h)],
            s.steps(10, 7, 4),
        );
    }
    if !now {
        s.block(tone(MARBLE, -6), [hill.x, hill.y, 9., 6.4], g + 1., g + 7.3);
        s.ridged(TILE, [hill.x, hill.y, 15.4, 11.], g + 7.3, 2.6);
    }
    if now {
        let q = Vec2::new(18., -14.);
        shelter(s, c, q, high);
        for i in 0..40 {
            let p = Vec2::new(-120. + 240. * odd(i), -86. + 90. * odd(i + 20));
            if (p - q).abs().max_element() > 32. && shore(p.x) - p.y > 8. {
                s.broken(
                    tone(c, (i as i32 * 5) % 13 - 7),
                    [p.x, p.y, 9., 1.],
                    high(p) - 0.4,
                    1.7,
                );
            }
        }
        for i in 0..3 {
            dhow(
                s,
                Vec2::new(-60. + 62. * i as f32, 82. + 14. * odd(i)),
                0.3 + i as f32,
                LOW + 0.1,
            );
        }
    } else {
        for i in 0..84 {
            let row = i % 6;
            let x = -128. + 19. * (i / 6) as f32 + 4. * odd(i);
            let p = Vec2::new(x, shore(x) - 11. - 17. * row as f32);
            if !on(1.08 * p, half) || (x - 18.).abs() < 8. || (p - hill).length() < 18. {
                continue;
            }
            let g = high(p);
            if i % 5 == 0 {
                for k in [-1., 1.] {
                    s.block(tone(c, 5), [p.x + 6.4 * k, p.y, 3., 11.], g - 4., g + 4.4);
                    s.ridged(TILE, [p.x + 6.4 * k, p.y, 3.8, 11.8], g + 4.3, 1.1);
                }
                s.block(tone(c, -3), [p.x, p.y - 5.4, 10., 1.8], g - 4., g + 4.3);
                floor(s, p, g + 0.1, i / 5);
            } else {
                cottage(s, p, g, i);
            }
        }
        boats(s, c, shore(18.));
    }
    for i in 0..s.steps(84, 56, 16) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.76 * (i as f32 / 84.).sqrt());
        let d = shore(p.x) - p.y;
        if d > 112. && (p - hill).length() > 13.
            || now && d > 9. && (p - Vec2::new(18., -14.)).abs().max_element() > 30.
        {
            bush(s, p, high(p) - 0.3, 3.2 + 2.4 * odd(i), i);
        }
    }
    let t = Vec2::new(-52., -128.);
    bush(s, t, high(t) - 0.2, 13., 1);
    let p = Vec2::new(14., if now { -14. } else { 62. });
    crowd(
        s,
        if now { 14 } else { 26 },
        [p.x, p.y, 28., 4.],
        high(p) + 0.3,
    );
}

/// The towers. They had pointed hats on once. They've taken them off, as if somebody important came by.
fn gate(s: &mut Site, c: Colour, y: f32) {
    let now = s.phase == Some("now");
    let z = 66.;
    for (i, x) in [-12., 12.].into_iter().enumerate() {
        let n = s.steps(26, 18, 10);
        let p = Vec2::new(x, z);
        let h = if now { [12.4, 11.2][i] } else { 15. };
        s.post(tone(c, 5 * i as i32), p, &[(6.5, y - 1.), (6.3, y + h)], n);
        s.post(tone(c, 12), p, &[(6.7, y + 6.6), (6.7, y + 7.3)], n);
        if now {
            s.broken(tone(c, 4), [x, z - 2., 8., 4.], y + h - 0.3, 1.5);
        } else {
            s.post(TILE, p, &[(7.2, y + h - 0.1), (0., y + h + 5.6)], n);
        }
        for k in 0..if s.near() { 5 } else { 0 } {
            let d = Vec2::from_angle(0.5 * PI + 0.5 * (k as f32 - 2.));
            let q = p + 6.44 * d;
            s.light(SHADE, Vec3::new(q.x, y + 8.6, q.y), d, [0.9, 1.7], false);
        }
    }
    // Behind them there's a yard shaped like a horseshoe. It had a statue in every hole.
    for k in [-1., 1.] {
        let (a, b) = if k > 0. {
            (-0.5 * PI + 0.35, 0.5 * PI)
        } else {
            (0.5 * PI, 1.5 * PI - 0.35)
        };
        s.arc(
            tone(c, -4),
            Vec2::new(0., 49.),
            [13., 2.4],
            [a, b],
            s.steps(14, 9, 5),
            [y - 1., y + if now { 6.5 } else { 11. }],
        );
        for i in 0..if s.near() { 5 } else { 0 } {
            let a = -0.9 + 0.45 * i as f32;
            let d = Vec2::new(a.cos() * k, a.sin());
            let q = Vec2::new(0., 49.) + 12.94 * d;
            s.light(
                tone(c, -52),
                Vec3::new(q.x, y + 1.4, q.y),
                -d,
                [2.2, 3.6],
                true,
            );
            if !now {
                s.standing(MARBLE, Vec2::new(0., 49.) + 12. * d, -d, y + 0.6, 2.5);
            }
        }
    }
    s.block(tone(c, 9), [0., 49., 24., 22.], y - 1., y + 0.6);
    for (x, w) in [(-9., 3.), (-3.4, 2.4), (3.4, 2.4), (9., 3.)] {
        s.block(
            MARBLE,
            [x, 35., w, 3.],
            y - 1.,
            y + if now { 2.2 } else { 9. },
        );
    }
    if !now {
        s.block(tone(MARBLE, 6), [0., 35., 22., 3.4], y + 8.9, y + 11.4);
    }
}

/// The street. It's a very long one, and it's nearly all pillars.
fn street(s: &mut Site, c: Colour, y: f32) {
    let now = s.phase == Some("now");
    s.block(tone(c, 7), [0., -50., 25., 166.], y - 1., y + 0.62);
    s.block(tone(c, -16), [0., -50., 3.2, 164.], y - 0.5, y + 1.05);
    s.block(
        if now { [150, 142, 112] } else { [72, 156, 172] },
        [0., -50., 2.2, 163.],
        y,
        y + 1.15,
    );
    for k in [-1., 1.] {
        for i in 0..32 {
            let p = Vec2::new(8.6 * k, 30. - 5.1 * i as f32);
            let up = !now || (i * 7 + if k > 0. { 3 } else { 0 }) % 11 < 4;
            let h = if up { 6.4 } else { 0.8 + 1.4 * odd(i) };
            s.post(
                tone([222, 212, 196], (i as i32 * 5) % 15 - 7),
                p,
                &[(0.5, y + 0.5), (0.42, y + h)],
                s.steps(10, 6, 4),
            );
            if up {
                s.block(
                    tone(MARBLE, 8),
                    [p.x, p.y, 1.2, 1.2],
                    y + h - 0.1,
                    y + h + 0.6,
                );
            }
        }
        if now {
            s.broken(tone(c, -6), [14.6 * k, -50., 1.2, 164.], y + 0.1, 1.8);
        } else {
            s.block(tone(c, -6), [14.6 * k, -50., 1.2, 164.], y - 1., y + 6.6);
            s.taper(
                TILE,
                [11.8 * k, -50., 8.6, 165.],
                y + 6.9,
                y + 8.6,
                [1., 165.],
            );
            s.block(tone(c, -16), [20. * k, -50., 9.4, 164.], y - 1., y + 5.6);
        }
    }
}

/// And there's a place for running. It's two hundred and thirty-four metres, and twelve thousand people came to watch you not win.
fn running(s: &mut Site, c: Colour, y: f32, x: f32) {
    let now = s.phase == Some("now");
    let mid = 36.;
    let rows = s.steps(10, 6, 3);
    for k in 0..rows {
        let d = 11.5 / rows as f32;
        let r = 11.5 + d * k as f32;
        let top = y + 1. + 8.4 * (k + 1) as f32 / rows as f32;
        let c = tone(c, ((k * 5) % 9) as i32 - 5);
        for (i, u) in [-1., 1.].into_iter().enumerate() {
            let cut = if now { 10. * odd(2 * k + i) } else { 0. };
            s.block(
                c,
                [x + u * (r + 0.5 * d), mid - 0.5 * cut, d + 0.03, 172. - cut],
                y - 1.,
                top,
            );
        }
        s.arc(
            c,
            Vec2::new(x, mid - 86.),
            [r, d + 0.03],
            [PI, TAU],
            s.steps(14, 10, 6),
            [y - 1., top],
        );
    }
    s.block(
        [206, 180, 138],
        [x, mid - 2., 22.8, 168.],
        y - 0.5,
        y + 0.58,
    );
}

/// The walls go round, with square towers. They went up in a hurry and came down very slowly.
fn walls(s: &mut Site, c: Colour, y: f32) {
    let now = s.phase == Some("now");
    for (i, (a, b)) in [
        (Vec2::new(19., 66.), Vec2::new(92., 66.)),
        (Vec2::new(-19., 66.), Vec2::new(-72., 60.)),
        (Vec2::new(-72., 60.), Vec2::new(-78., -110.)),
        (Vec2::new(92., 66.), Vec2::new(108., -104.)),
    ]
    .into_iter()
    .enumerate()
    {
        let way = b - a;
        let n = (way.length() / 24.).round() as usize;
        for k in 0..n {
            let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
            let h = if now { 2.4 + 4. * odd(k + 5 * i) } else { 8. };
            s.placed(p, way.to_angle(), |s| {
                s.block(
                    tone(c, (k as i32 * 5) % 11 - 6),
                    [0., 0., way.length() / n as f32 + 0.4, 2.2],
                    y - 1.,
                    y + h,
                )
            });
            let q = a.lerp(b, (k as f32 + 1.) / n as f32);
            s.block(
                tone(c, 3),
                [q.x, q.y, 6.4, 6.4],
                y - 1.,
                y + if now {
                    4. + 7. * odd(k + 7 * i + 2)
                } else {
                    11.
                },
            );
        }
    }
}

fn market(s: &mut Site, y: f32, q: Vec2) {
    let now = s.phase == Some("now");
    for i in 0..44 {
        let t = (i % 11) as f32 / 11.;
        let p = q + match i / 11 {
            0 => Vec2::new(-25. + 50. * t, -25.),
            1 => Vec2::new(25., -25. + 50. * t),
            2 => Vec2::new(25. - 50. * t, 25.),
            _ => Vec2::new(-25., 25. - 50. * t),
        };
        let h = if now && i % 4 != 1 { 1. + odd(i) } else { 5.6 };
        s.post(
            tone([196, 190, 186], (i as i32 * 7) % 19 - 9),
            p,
            &[(0.44, y + 0.5), (0.38, y + h)],
            s.steps(10, 6, 4),
        );
    }
    s.post(
        MARBLE,
        q,
        &[(6., y - 0.5), (6., y + 1.5)],
        s.steps(20, 14, 8),
    );
    if !now {
        for i in 0..10 {
            s.post(
                MARBLE,
                q + 5. * Vec2::from_angle(TAU * i as f32 / 10.),
                &[(0.36, y + 1.4), (0.3, y + 6.)],
                7,
            );
        }
        s.post(TILE, q, &[(6., y + 5.9), (0., y + 9.)], s.steps(20, 14, 8));
    }
}

fn posts(s: &mut Site, c: Colour, y: f32, [l, w, h]: [f32; 3]) {
    let now = s.phase == Some("now");
    let lo = y;
    for i in 0..42 {
        let (p, side) = match i {
            0..15 => (Vec2::new(-0.5 * l + l * i as f32 / 14., -0.5 * w), 0),
            15..30 => (Vec2::new(-0.5 * l + l * (i - 15) as f32 / 14., 0.5 * w), 1),
            30..36 => (Vec2::new(-0.5 * l, -0.5 * w + w * (i - 29) as f32 / 7.), 2),
            _ => (Vec2::new(0.5 * l, -0.5 * w + w * (i - 35) as f32 / 7.), 3),
        };
        let up = !now || side == 0 && i < 11 || side == 2;
        let n = s.steps(14, 9, 5);
        if up {
            s.post(
                tone(c, (i as i32 * 5) % 11 - 4),
                p,
                &[(0.62, lo - 0.2), (0.48, lo + h - 0.7)],
                n,
            );
            s.block(tone(c, 10), [p.x, p.y, 1.5, 1.5], lo + h - 0.8, lo + h);
        } else if i % 3 != 1 {
            s.post(
                tone(c, -8),
                p,
                &[(0.62, lo - 0.2), (0.6, lo + 0.5 + 1.1 * odd(i))],
                n,
            );
        }
    }
}

/// The bridge. Every plank's got a boat under it, and every boat wishes it was going somewhere.
fn boats(s: &mut Site, c: Colour, a: f32) {
    let n = 13;
    for i in 0..n {
        let z = a + 2. + 5.6 * i as f32;
        s.block([122, 88, 62], [18., z, 11., 2.6], LOW - 0.5, LOW + 1.);
        s.taper(
            [142, 102, 70],
            [25., z, 4., 2.6],
            LOW - 0.4,
            LOW + 1.5,
            [3.4, 0.5],
        );
        s.taper(
            [142, 102, 70],
            [11., z, 4., 2.6],
            LOW - 0.4,
            LOW + 1.5,
            [3.4, 0.5],
        );
    }
    s.block(
        [182, 148, 104],
        [18., a + 30., 5.4, 78.],
        LOW + 0.9,
        LOW + 1.35,
    );
    for k in [-1., 1.] {
        s.block(
            tone(c, -6),
            [18. + 5. * k, a - 3., 3.4, 5.],
            LOW - 1.,
            LOW + 10.,
        );
    }
    s.block(tone(c, 4), [18., a - 3., 14., 5.4], LOW + 7., LOW + 10.6);
    for i in 0..8 {
        beast(
            s,
            HORSE,
            Vec2::new(18., a + 8. + 7. * i as f32),
            1.57,
            LOW + 1.35,
        );
    }
}

/// The floors are pictures, made of little stones. I like the girl with the big eyes. She looks at you wherever you fly.
fn floor(s: &mut Site, p: Vec2, g: f32, i: usize) {
    let inks: [Colour; 4] = [[166, 72, 62], [62, 102, 132], [226, 182, 96], [92, 122, 92]];
    s.block([236, 226, 206], [p.x, p.y, 7., 6.], g - 1., g + 0.64);
    s.block(inks[i % 4], [p.x, p.y, 5.8, 4.8], g, g + 0.7);
    s.block([240, 230, 208], [p.x, p.y, 4.8, 3.8], g, g + 0.76);
    for k in 0..if s.near() { 6 } else { 0 } {
        let d = Vec2::new(-1.6 + 1.6 * (k % 3) as f32, if k < 3 { -0.9 } else { 0.9 });
        s.block(
            inks[(i + k + 1) % 4],
            [p.x + d.x, p.y + d.y, 0.95, 0.95],
            g,
            g + 0.8 + 0.01 * k as f32,
        );
    }
}

/// A big roof on legs, so the pictures don't get rained on.
fn shelter(s: &mut Site, c: Colour, q: Vec2, high: impl Fn(Vec2) -> f32) {
    let g = high(q);
    for i in 0..8 {
        let p = q + Vec2::new(-13. + 8.7 * (i % 4) as f32, if i < 4 { -7. } else { 7. });
        floor(s, p, high(p) + 0.3, i);
        s.broken(tone(c, 3), [p.x + 4., p.y, 0.9, 11.], high(p) - 0.5, 2.6);
    }
    for i in 0..12 {
        let p = q + Vec2::new(-22. + 8.8 * (i % 6) as f32, if i < 6 { -16. } else { 16. });
        s.block([142, 150, 158], [p.x, p.y, 0.7, 0.7], high(p) - 1., g + 11.);
    }
    for k in 0..5 {
        s.ridged(
            tone([236, 238, 236], if k % 2 == 0 { 0 } else { -8 }),
            [q.x - 20. + 10. * k as f32, q.y, 10., 35.],
            g + 10.9,
            2.2,
        );
    }
}
