//! Water, mostly. Where it comes out, where it's been told to go, and two towns it goes through on the way.
use super::*;

/// Eflatun Pinar. A lot of stone people holding up a stone sun over a pond. They've been doing it for over three thousand years. I'd want a go at being the sun.
pub(super) fn eflatun(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [95., 85.];
    let high = |p: Vec2| {
        let pool = (p.x.abs() - 17.).max((p.y - 12.).abs() - 15.5);
        LOW + 2.2 - 1.9 * ease(2., -1., pool)
            + 4. * ease(40., 70., p.length()) * (0.5 + 0.5 * slow(p, 0.05))
    };
    ground(s, half, [124, 110], high, |p, _, _| {
        let pool = (p.x.abs() - 17.).max((p.y - 12.).abs() - 15.5);
        mix(
            [62, 126, 116],
            mix([112, 152, 82], [162, 166, 102], 0.5 + 0.9 * slow(p, 0.08)),
            ease(0., 1.5, pool),
        )
    });
    let y = LOW + 2.2;
    let c: Colour = [166, 142, 122];
    for (i, r) in [
        [-18., 12., 1.8, 33.],
        [18., 12., 1.8, 33.],
        [0., 28.4, 37.8, 1.8],
        [-11.8, -4.4, 14.2, 1.8],
        [11.8, -4.4, 14.2, 1.8],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(
            tone(c, 3 * i as i32 - 7),
            r,
            y - 3.,
            y + if now { 0.62 } else { 1.4 },
        );
    }
    // Everybody at the bottom's a mountain. You can tell by the skirts. They've got holes in, and water comes out.
    for i in 0..5 {
        let x = -5. + 2.5 * i as f32;
        s.block(
            tone(c, (i * 5) % 9 - 4),
            [x, -5., 2.44, 3.],
            y - 2.6,
            y + 0.9,
        );
        s.taper(
            tone(c, 14),
            [x, -3.4, 1.5, 0.7],
            y - 2.2,
            y - 0.5,
            [0.8, 0.5],
        );
        s.boulder(tone(c, 16), Vec2::new(x, -3.4), y - 0.5, 0.36);
        s.taper(
            tone(c, 10),
            [x, -3.4, 0.6, 0.5],
            y - 0.1,
            y + 0.7,
            [0.06, 0.06],
        );
        if s.near() && i % 4 != 0 {
            s.rod(
                [196, 226, 234],
                Vec3::new(x, y - 1.3, -2.95),
                Vec3::new(x, y - 1.95, -2.2),
                0.06,
            );
        }
    }
    for (k, x) in [-4.8, -1.7, 1.7, 4.8].into_iter().enumerate() {
        s.block(
            tone(c, 4 * k as i32 - 6),
            [x, -5.2, if k % 3 == 0 { 2.5 } else { 3.1 }, 2.4],
            y + 0.85,
            y + 4.4,
        );
        for j in 0..2 {
            let v = y + 1.1 + 1.65 * j as f32;
            s.block(tone(c, 15), [x, -3.9, 0.9, 0.4], v, v + 1.1);
            s.boulder(tone(c, 18), Vec2::new(x, -3.9), v + 1., 0.28);
            if s.near() {
                s.beam(
                    tone(c, 12),
                    Vec3::new(x - 0.4, v + 0.9, -3.8),
                    Vec3::new(x - 0.85, v + 1.5, -3.8),
                    0.2,
                );
                s.beam(
                    tone(c, 12),
                    Vec3::new(x + 0.4, v + 0.9, -3.8),
                    Vec3::new(x + 0.85, v + 1.5, -3.8),
                    0.2,
                );
            }
        }
    }
    for k in [-1., 1.] {
        s.block(tone(c, 8), [1.6 * k, -4.6, 1.5, 1.6], y + 0.85, y + 2.8);
        s.boulder(tone(c, 13), Vec2::new(1.6 * k, -4.4), y + 2.7, 0.44);
        s.taper(
            tone(c, 2),
            [2.9 * k, -4.9, 6., 0.5],
            y + 4.1,
            y + 5.,
            [5., 0.5],
        );
    }
    // The sun goes all along the top, and it's got wings. It's one stone. I don't know how they got it up there. I'd have flapped.
    s.block(tone(c, 7), [0., -5.2, 13.4, 2.6], y + 4.35, y + 6.2);
    s.taper(
        tone(c, 15),
        [0., -3.8, 12., 0.4],
        y + 5.,
        y + 5.9,
        [9.6, 0.4],
    );
    s.boulder(tone(c, 19), Vec2::new(0., -3.8), y + 4.9, 0.66);
    if !now {
        for k in [-1., 1.] {
            s.block(tone(c, -4), [9.4 * k, -5.2, 4., 4.], y - 1., y + 5.);
        }
        for i in 0..6 {
            // They've brought presents for the gods. It's mostly bread. The ducks think it's for them.
            s.post(
                [206, 152, 102],
                Vec2::new(-14. + 5.6 * i as f32, 30.4),
                &[(0.3, y - 0.1), (0.5, y + 0.5), (0.3, y + 0.9)],
                8,
            );
        }
    }
    let bull = Vec2::new(7.5, 24.);
    s.block(tone(c, 4), [bull.x, bull.y, 5., 2.4], LOW - 1., LOW + 1.5);
    for k in [-1.5, 0., 1.5] {
        s.boulder(
            tone(c, 12),
            Vec2::new(bull.x + k, bull.y + 1.3),
            LOW + 0.5,
            0.5,
        );
    }
    for i in 0..16 {
        let p = Vec2::new(-15. + 30. * odd(i), 2. + 23. * odd(i + 5));
        if (p - bull).length() > 4. {
            s.post([72, 132, 72], p, &[(0.9, LOW + 0.3), (0.8, LOW + 0.42)], 7);
        }
    }
    for i in 0..s.steps(70, 46, 14) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::from(half)
            * (0.34 + 0.56 * (i as f32 / 70.).sqrt());
        if p.length() > 38. && !(p.y > 30. && p.x.abs() < 14.) {
            let (g, h) = (high(p), 7. + 7. * odd(i));
            if i % 2 == 0 {
                s.post(
                    tone([104, 146, 78], (i as i32 * 7) % 19 - 9),
                    p,
                    &[(0.35, g - 0.3), (1.3, g + 0.35 * h), (0., g + h)],
                    6,
                );
            } else {
                bush(s, p, g - 0.2, 0.7 * h, i);
            }
        }
    }
    let t = Vec2::new(-34., -40.);
    bush(s, t, high(t) - 0.2, 19., 1);
    for i in 0..8 {
        let p = Vec2::new(34. + 24. * odd(i), 20. + 26. * odd(i + 2));
        beast(s, SHEEP, p, 6. * odd(i), high(p));
    }
    crowd(s, if now { 10 } else { 22 }, [0., 34., 30., 6.], y);
}

/// The Titus Tunnel. The river kept filling up the harbour with mud, so they sent it through a mountain. Titus gets his name on it. He didn't dig.
pub(super) fn titus(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 155.];
    let mid = |z: f32| 12. * (0.022 * z).sin();
    let high = |p: Vec2| {
        let d = (p.x - mid(p.y)).abs();
        let hill = LOW
            + 6.
            + 44. * ease(150., -60., p.y + 0.3 * p.x)
            + 12. * slow(p, 0.022)
            + 3. * slow(p, 0.06);
        let bed = LOW + 2. + 7. * ease(140., -120., p.y);
        let roof = ease(-58., -54., p.y) * ease(-12., -16., p.y);
        let cut = ease(7.6, 3.9, d) * (1. - roof);
        hill.max(bed + 1.) * (1. - cut) + bed * cut
    };
    ground(s, half, [176, 150], high, |p, y, steep| {
        let bed = LOW + 2. + 7. * ease(140., -120., p.y);
        let rock = mix(
            [202, 186, 160],
            [166, 142, 118],
            0.5 + 0.5 * (0.35 * y + 0.06 * p.y).sin(),
        );
        if (p.x - mid(p.y)).abs() < 5. && y < bed + 1.5 {
            return if now {
                mix(rock, [156, 146, 122], 0.6)
            } else {
                [92, 146, 146]
            };
        }
        mix(
            mix([94, 124, 70], [156, 152, 100], 0.5 + 0.9 * slow(p, 0.04)),
            rock,
            ease(0.5, 1., steep),
        )
    });
    let c: Colour = [196, 178, 150];
    // Both ends of the long bit. It's ninety metres, and it's black, and it's got a bend in it, so you can't see out. I went in. I came out quicker.
    for (z, v) in [(-12., 1.), (-58., -1.)] {
        let p = Vec2::new(mid(z), z + 1.4 * v);
        let g = LOW + 2. + 7. * ease(140., -120., z);
        s.block(tone(c, -6), [p.x, p.y - 2. * v, 15., 5.], g + 5.8, g + 12.);
        for k in [-1., 1.] {
            s.block(
                tone(c, -12),
                [p.x + 5.3 * k, p.y - 2. * v, 4.4, 5.],
                g - 2.,
                g + 6.,
            );
        }
        s.block([26, 24, 26], [p.x, p.y - 0.4 * v, 6.4, 2.], g - 1., g + 6.);
    }
    // Somebody's carved the boss's name. It's very neat. It must've been hard with your feet wet.
    let z = 14.;
    let g = LOW + 2. + 7. * ease(140., -120., z);
    s.block(tone(c, 14), [mid(z) - 7.6, z, 1.2, 6.], g + 5., g + 9.);
    for i in 0..if s.near() { 4 } else { 0 } {
        s.patch(
            tone(c, -46),
            Vec3::new(mid(z) - 6.94, g + 5.5 + 0.8 * i as f32, z),
            Vec2::X,
            [-2.3, 2.3],
            [0., 0.34],
        );
    }
    // A little bridge, a Roman one.
    let z = 62.;
    let p = Vec2::new(mid(z), z);
    let g = LOW + 2. + 7. * ease(140., -120., z);
    let top = high(p + Vec2::X * 9.)
        .max(high(p - Vec2::X * 9.))
        .max(g + 6.);
    s.block(tone(c, 4), [p.x, p.y, 19., 3.6], top - 0.9, top + 0.7);
    for k in [-1., 1.] {
        s.block(
            tone(c, -3),
            [p.x + 5.6 * k, p.y, 4., 3.4],
            g - 1.,
            top - 0.8,
        );
        s.beam(
            tone(c, 0),
            Vec3::new(p.x + 3.8 * k, top - 3.4, p.y),
            Vec3::new(p.x + 1. * k, top - 1.1, p.y),
            1.5,
        );
    }
    // The dam at the top, and the cave with the cradles. That's graves, really, but they're very small and there's twelve in a row, so it's called that.
    let d = Vec2::new(mid(-112.) + 3., -112.);
    let g = high(d);
    s.block(
        tone(c, -2),
        [d.x + 16., d.y, 26., 5.],
        g - 4.,
        g + if now { 9. } else { 13. },
    );
    let q = Vec2::new(78., 44.);
    let g = high(q);
    s.block(tone(c, 3), [q.x, q.y - 6., 27., 14.], g - 8., g + 7.4);
    s.block(tone(SHADE, -4), [q.x, q.y + 0.8, 23., 0.6], g - 1., g + 5.4);
    for i in 0..5 {
        s.block(
            tone(c, 11),
            [q.x - 10. + 5. * i as f32, q.y + 1.5, 0.9, 1.4],
            g - 1.,
            g + 5.5,
        );
    }
    s.block(tone(c, 9), [q.x, q.y + 1.4, 24.6, 2.], g + 5.3, g + 6.6);
    s.block(tone(c, 6), [q.x, q.y + 5., 27., 8.], g - 8., g + 0.62);
    if !now {
        for i in 0..18 {
            let z = -96. + 12. * i as f32;
            if z > -64. && z < -4. {
                continue;
            }
            let p = Vec2::new(mid(z) + 11. * if i % 2 == 0 { 1. } else { -1. }, z);
            let g = high(p);
            s.block([146, 108, 72], [p.x, p.y, 2.6, 1.6], g - 0.4, g + 1.1);
            s.boulder(c, p + Vec2::new(2.4, 1.), g - 0.3, 0.9);
        }
        for z in [-84., 34., 88.] {
            let p = Vec2::new(mid(z) + 12., z);
            crowd(s, 9, [p.x, p.y, 5., 12.], high(p) + 0.3);
        }
    } else {
        crowd(s, 10, [q.x, q.y + 5., 22., 5.], g + 0.62);
        crowd(s, 5, [p.x, p.y, 15., 2.], top + 0.7);
    }
    for i in 0..s.steps(190, 120, 30) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.9 * (i as f32 / 190.).sqrt());
        let d = (p.x - mid(p.y)).abs();
        if d > 11. && (p - q).abs().max_element() > 19. {
            bush(s, p, high(p) - 0.3, 3. + 3.4 * odd(i), i);
        }
    }
    let t = Vec2::new(-50., -120.);
    bush(s, t, high(t) - 0.2, 24., 1);
}

/// Mudurnu. Every Friday the shopkeepers stand in the street and say a prayer, and then they have bread. It's been seven hundred years, and nobody's ever been late.
pub(super) fn mudurnu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 175.];
    let river = |z: f32| 12. + 9. * (0.022 * z).sin();
    let high = |p: Vec2| {
        let d = (p.x - river(p.y)).abs();
        LOW + 2.6 - 2.4 * ease(8., 2., d)
            + 54. * ease(66., 168., p.x.abs())
            + 2.5 * slow(p, 0.05) * ease(70., 110., p.x.abs())
    };
    ground(s, half, [140, 144], high, |p, _, _| {
        if (p.x - river(p.y)).abs() < 3.6 {
            return [92, 146, 146];
        }
        let hill = mix([92, 126, 72], [176, 158, 112], 0.5 + 0.9 * slow(p, 0.045));
        mix([204, 190, 164], hill, ease(50., 76., p.x.abs()))
    });
    let y = LOW + 2.6;
    for i in 0..40 {
        let z = -171. + 8.78 * i as f32;
        let (a, b) = (
            Vec2::new(river(z - 4.6), z - 4.6),
            Vec2::new(river(z + 4.6), z + 4.6),
        );
        if on(1.03 * a, half) && on(1.03 * b, half) {
            s.placed(0.5 * (a + b), (b.x - a.x).atan2(b.y - a.y), |s| {
                s.block([92, 146, 146], [0., 0., 9.6, 11.], LOW - 0.5, LOW + 1.5)
            });
        }
    }
    let c: Colour = [216, 196, 162];
    // Sultan Bayezid's mosque's nearly all dome. It's twenty metres across, with no posts. So there's nothing to hide behind.
    let m = Vec2::new(50., -28.);
    s.block(tone(c, 7), [m.x, m.y, 27., 32.], y - 2., y + 0.62);
    s.block(c, [m.x, m.y - 2., 22.6, 22.6], y, y + 8.6);
    s.block(tone(c, 9), [m.x, m.y - 2., 23.2, 23.2], y + 8.5, y + 9.1);
    s.post(
        tone(c, 4),
        m - 2. * Vec2::Y,
        &[(10.6, y + 9.), (10.6, y + 10.4)],
        8,
    );
    s.dome_on(LEAD, [m.x, m.y - 2.], y + 10.3, 10.2, 6.6);
    s.block(tone(c, -4), [m.x, m.y + 12.4, 22.6, 6.4], y, y + 5.6);
    for i in 0..3 {
        s.dome_on(
            tone(LEAD, 5),
            [m.x - 7.2 + 7.2 * i as f32, m.y + 12.4],
            y + 5.5,
            3.,
            1.9,
        );
        s.light(
            SHADE,
            Vec3::new(m.x - 7.2 + 7.2 * i as f32, y + 0.6, m.y + 15.66),
            Vec2::Y,
            [3.4, 4.2],
            true,
        );
    }
    for k in [-1., 1.] {
        arches(
            s,
            SHADE,
            [
                Vec2::new(m.x + 11.3 * k, m.y - 10.),
                Vec2::new(m.x + 11.3 * k, m.y + 6.),
            ],
            Vec2::X * k,
            3,
            y + 1.8,
            [1.2, 2.8],
        );
    }
    minaret(s, tone(c, 6), m + Vec2::new(13.4, 9.), y, [1.3, 29.]);
    if now {
        // Suleiman's has got one as well. And there's a clock on the hill, so it's everybody against the clock.
        let q = Vec2::new(-52., 26.);
        s.block(
            tone([232, 220, 198], 3),
            [q.x, q.y, 17., 17.],
            y - 2.,
            y + 7.6,
        );
        s.taper(
            tone(TILE, -4),
            [q.x, q.y, 18.6, 18.6],
            y + 7.5,
            y + 12.,
            [1., 1.],
        );
        minaret(s, [232, 222, 204], q + Vec2::new(10.4, 5.), y, [1., 22.]);
        for k in [-1., 1.] {
            arches(
                s,
                SHADE,
                [
                    Vec2::new(q.x - 7., q.y + 8.5 * k),
                    Vec2::new(q.x + 7., q.y + 8.5 * k),
                ],
                Vec2::Y * k,
                3,
                y + 1.6,
                [1.2, 3.],
            );
        }
        let t = Vec2::new(-100., -20.);
        let g = high(t);
        s.taper(
            tone(c, -6),
            [t.x, t.y, 5.6, 5.6],
            g - 4.,
            g + 3.,
            [4.6, 4.6],
        );
        s.block([142, 98, 66], [t.x, t.y, 4., 4.], g + 2.9, g + 11.);
        for v in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let q = t + 2.06 * v;
            s.patch(
                [242, 238, 226],
                Vec3::new(q.x, g + 8., q.y),
                v,
                [-0.9, 0.9],
                [0., 1.8],
            );
        }
        s.taper(
            tone(TILE, -9),
            [t.x, t.y, 5., 5.],
            g + 10.9,
            g + 14.6,
            [0.2, 0.2],
        );
    }
    // The shops. Wood, two rows, with the shutters that fold down to be a table.
    for k in [-1., 1.] {
        for i in 0..15 {
            let p = Vec2::new(-20. + 7.4 * k, -56. + 8.2 * i as f32);
            let c = tone([166, 122, 84], (i * 7) % 21 - 10);
            let h = 3.6 + 1.6 * (i % 3) as f32;
            s.block(c, [p.x, p.y, 7.6, 8.], y - 2., y + h);
            s.placed(p, 0.5 * PI, |s| {
                s.ridged(
                    tone(TILE, (i * 5) % 15 - 8),
                    [0., 0., 8.4, 9.],
                    y + h - 0.1,
                    1.6,
                )
            });
            s.block(tone(SHADE, 12), [p.x - 3.84 * k, p.y, 0.2, 5.6], y, y + 2.5);
            s.block(
                tone(c, 20),
                [p.x - 4.4 * k, p.y, 1.1, 5.4],
                y + 0.5,
                y + 0.75,
            );
            for j in 0..if s.near() { 3 } else { 0 } {
                s.block(
                    [[186, 142, 92], [206, 72, 62], [222, 206, 172]][(i as usize + j) % 3],
                    [p.x - 4.4 * k, p.y - 1.7 + 1.7 * j as f32, 0.7, 0.9],
                    y + 0.7,
                    y + 1.3,
                );
            }
        }
    }
    for i in 0..170 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let j = i / 2;
        let p = Vec2::new(
            side * (40. + 17.5 * (j % 5) as f32 + 3. * odd(i)),
            -150. + 18.6 * (j / 5) as f32 + 4. * odd(i + 9),
        );
        let busy = (p - m).abs().max_element() < 27.
            || now
                && ((p - Vec2::new(-52., 26.)).abs().max_element() < 20.
                    || (p - Vec2::new(-100., -20.)).length() < 15.);
        if busy || !on(1.1 * p, half) || (p.x - river(p.y)).abs() < 14. {
            continue;
        }
        let g = high(p);
        let h = if now || i % 3 == 0 { 7.4 } else { 4.6 };
        s.block(
            tone([156, 142, 124], (i as i32 * 5) % 11 - 5),
            [p.x, p.y, 11., 9.],
            g - 6.,
            g + 1.4,
        );
        s.block(
            tone([240, 230, 208], (i as i32 * 7) % 15 - 8),
            [p.x, p.y, 10.8, 8.8],
            g + 1.3,
            g + h,
        );
        for v in [g + 1.4, g + 4.3] {
            if v < g + h - 1. {
                s.block([126, 88, 62], [p.x, p.y, 11.2, 9.2], v, v + 0.28);
                panes(
                    s,
                    [102, 72, 54],
                    [
                        Vec2::new(p.x - 5., p.y + 4.4),
                        Vec2::new(p.x + 5., p.y + 4.4),
                    ],
                    Vec2::Y,
                    4,
                    v + 0.9,
                    [0.9, 1.5],
                );
            }
        }
        s.ridged(
            tone(TILE, (i as i32 * 5) % 17 - 9),
            [p.x, p.y, 12.8, 11.],
            g + h - 0.1,
            2.,
        );
    }
    for i in 0..s.steps(120, 80, 22) {
        let p = Vec2::new(
            (if i % 2 == 0 { -1. } else { 1. }) * (128. + 30. * odd(i)),
            -130. + 260. * odd(i + 60),
        );
        if on(1.06 * p, half) {
            let (g, h) = (high(p), 7. + 5. * odd(i));
            s.post(
                tone([56, 96, 62], (i as i32 * 7) % 21 - 10),
                p,
                &[(0.5, g - 0.3), (0.24 * h, g + 0.2 * h), (0., g + h)],
                6,
            );
        }
    }
    let t = Vec2::new(-152., 0.);
    bush(s, t, high(t) - 0.2, 15., 2);
    crowd(s, if now { 44 } else { 50 }, [-20., 2., 4.6, 100.], y);
}

/// Stratonikeia. Her husband let her marry his son, and then the son named a town after her. I've read it three times and it still says that.
pub(super) fn stratonikeia(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [165., 190.];
    flat(s, half, 3., |p| {
        mix([196, 178, 132], [132, 150, 86], 0.5 + 0.9 * slow(p, 0.045))
    });
    let y = LOW + 3.;
    let c: Colour = [226, 216, 196];
    avenue(s, c, y, now);
    gymnasium(s, c, y, now);
    seats(s, c, Vec2::new(-96., 52.), [10., 42.], [y, 17.], now);
    s.block(tone(c, 4), [-96., 62., 34., 7.], y - 1., y + 1.9);
    if now {
        // Some of the village stayed when everybody else moved. So there's a marble city with somebody's washing in it.
        for i in 0..22 {
            let p = Vec2::new(
                -46. + 15. * (i % 7) as f32 + 4. * odd(i),
                98. + 19. * (i / 7) as f32 + 5. * odd(i + 5),
            );
            if on(1.12 * p, half) {
                cottage(s, p, y, i);
            }
        }
        for i in 0..26 {
            let p = Vec2::new(-60. + 120. * odd(i), 84. + 76. * odd(i + 13));
            if on(1.08 * p, half) {
                bush(s, p, y - 0.1, 9. + 5. * odd(i), i);
            }
        }
        s.block([236, 226, 206], [34., 88., 12., 12.], y - 1., y + 5.6);
        s.taper(
            tone(TILE, -4),
            [34., 88., 13.4, 13.4],
            y + 5.5,
            y + 8.6,
            [1., 1.],
        );
        minaret(s, [236, 228, 210], Vec2::new(42., 84.), y, [0.9, 15.]);
        bits(s, c, 170, [0., -20., 150., 130.], y);
    } else {
        for i in 0..110 {
            let p = Vec2::new(-150. + 300. * odd(i), -70. + 230. * odd(i + 55));
            let busy = p.x.abs() < 24.
                || p.x > 22. && p.x < 124. && p.y.abs() < 74.
                || (p - Vec2::new(-96., 36.)).length() < 60.;
            if on(1.1 * p, half) && !busy {
                cottage(s, p, y, i);
            }
        }
    }
    for i in 0..s.steps(70, 46, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.66 + 0.24 * odd(i));
        if p.y < -74. && p.x.abs() > 28. || p.x.abs() > 130. {
            bush(s, p, y - 0.1, 5. + 3. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-52., -60.), y - 0.1, 26., 1);
    crowd(s, if now { 16 } else { 40 }, [0., -50., 7.6, 120.], y + 0.6);
}

/// The way in from the north, and the long street behind it.
fn avenue(s: &mut Site, c: Colour, y: f32, now: bool) {
    // The gate. Two ways in, and a fountain in between, so you could wash before anybody saw you.
    let z = -84.;
    s.block(tone(c, -8), [0., z - 13., 42., 22.], y - 1., y + 0.62);
    for k in [-1., 1.] {
        for (u, w) in [(10.4, 3.4), (19.4, 3.8)] {
            s.block(tone(c, (3. * k) as i32), [u * k, z, w, 5.], y - 1., y + 9.);
        }
        let up = !now || k < 0.;
        s.block(
            tone(c, 6),
            [14.8 * k, z, 12.8, 5.2],
            y + if up { 7. } else { 6.9 },
            y + if up { 11.6 } else { 7.8 },
        );
        for j in [-1., 1.] {
            s.beam(
                tone(c, 2),
                Vec3::new((14.8 + 2.9 * j) * k, y + 5.6, z),
                Vec3::new((14.8 + 0.9 * j) * k, y + 7.2, z),
                1.5,
            );
        }
        for i in 0..4 {
            let p = Vec2::new((2.4 + 2.4 * i as f32) * k, z + 1.5 - 0.5 * i as f32);
            let h = if now && (i + if k > 0. { 1 } else { 0 }) % 3 == 0 {
                2.4
            } else {
                7.
            };
            s.post(
                tone(MARBLE, 3 * i - 5),
                p,
                &[(0.46, y + 0.9), (0.4, y + h)],
                s.steps(10, 7, 4),
            );
        }
    }
    s.arc(
        tone(c, -5),
        Vec2::new(0., z + 1.),
        [8., 1.4],
        [0., PI],
        s.steps(14, 9, 6),
        [y - 1., y + if now { 5. } else { 11. }],
    );
    s.arc(
        tone(c, 7),
        Vec2::new(0., z - 3.),
        [7.4, 1.],
        [PI, TAU],
        s.steps(14, 9, 6),
        [y - 1., y + 1.9],
    );
    s.post(
        if now { [166, 166, 126] } else { [82, 156, 172] },
        Vec2::new(0., z - 2.),
        &[(7.2, y - 0.5), (7.2, y + 1.)],
        s.steps(14, 9, 6),
    );
    s.block(tone(c, 3), [0., -4., 8.7, 150.], y - 1., y + 0.6);
    for k in [-1., 1.] {
        for i in 0..28 {
            let p = Vec2::new(6. * k, -72. + 5.3 * i as f32);
            let up = !now || (i * 7 + if k > 0. { 2 } else { 0 }) % 9 < 4;
            s.post(
                tone(MARBLE, (i * 5) % 13 - 6),
                p,
                &[(0.46, y - 0.1), (0.38, y + if up { 5.4 } else { 1.3 })],
                s.steps(9, 6, 4),
            );
            if up {
                s.block(tone(MARBLE, 6), [p.x, p.y, 1.1, 1.1], y + 5.3, y + 5.9);
            }
        }
        if !now {
            s.block(tone(c, 6), [6. * k, 0., 1.1, 146.], y + 5.8, y + 6.6);
            s.block(tone(TILE, -3), [9.4 * k, 0., 8., 147.], y + 6.5, y + 7.1);
        }
    }
}

/// The gym. It's the biggest one they'd ever done. Two hundred and sixty-seven metres, and everybody's got nothing on and they're covered in oil.
fn gymnasium(s: &mut Site, c: Colour, y: f32, now: bool) {
    let q = Vec2::new(74., 0.);
    s.block([196, 180, 142], [q.x, q.y, 88., 132.], y - 1., y + 0.58);
    for i in 0..56 {
        let t = (i % 14) as f32 / 14.;
        let p = q + match i / 14 {
            0 => Vec2::new(-40. + 80. * t, -62.),
            1 => Vec2::new(40., -62. + 124. * t),
            2 => Vec2::new(40. - 80. * t, 62.),
            _ => Vec2::new(-40., 62. - 124. * t),
        };
        let h = if now && i % 5 > 1 { 0.9 + odd(i) } else { 6. };
        s.post(
            tone(MARBLE, (i as i32 * 5) % 11 - 5),
            p,
            &[(0.5, y + 0.5), (0.42, y + h)],
            s.steps(9, 6, 4),
        );
    }
    for (i, r) in [
        [q.x, q.y - 66., 92., 1.6],
        [q.x, q.y + 66., 92., 1.6],
        [q.x + 45., q.y, 1.6, 130.],
        [q.x - 45., q.y, 1.6, 130.],
    ]
    .into_iter()
    .enumerate()
    {
        if now {
            s.broken(tone(c, 3 * i as i32 - 9), r, y - 0.5, 2.6);
        } else {
            s.block(tone(c, 3 * i as i32 - 9), r, y - 1., y + 7.);
        }
    }
    if !now {
        for (r, k) in [
            ([q.x, q.y - 64., 91., 5.], 0.),
            ([q.x, q.y + 64., 91., 5.], 0.),
            ([q.x + 42.6, q.y, 5., 124.], 0.05),
            ([q.x - 42.6, q.y, 5., 124.], 0.05),
        ] {
            s.block(tone(TILE, -5), r, y + 6.3 + k, y + 7.2 + k);
        }
    }
    let p = Vec2::new(q.x, q.y - 48.);
    s.arc(
        tone(c, 5),
        p,
        [11., 1.6],
        [PI, TAU],
        s.steps(16, 11, 7),
        [y - 1., y + if now { 4.4 } else { 9. }],
    );
    for i in 0..8 {
        let d = Vec2::from_angle(PI + PI * (i as f32 + 0.5) / 8.);
        let h = if now && i % 3 == 1 { 2. } else { 5.6 };
        s.post(
            MARBLE,
            p + 9.4 * d,
            &[(0.5, y + 0.5), (0.42, y + h)],
            s.steps(10, 7, 4),
        );
    }
}
