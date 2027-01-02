//! Very old places. Some of them haven't got a roof, so I don't have to look for the window.
use super::*;

/// Hecatomnus's tomb. It was going to be the biggest tomb in the world, and then they stopped. Now it's one pillar with a stork on.
pub(super) fn hecatomnus(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 115.];
    flat(s, half, 3., |p| {
        mix([196, 184, 160], [146, 156, 104], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 3.;
    let c: Colour = [222, 214, 198];
    // A terrace, a hundred and thirty by ninety. It's ten metres up, so the houses at the bottom only see its feet.
    s.taper(
        tone(c, -12),
        [0., 0., 130., 90.],
        y - 1.,
        y + 9.4,
        [127., 87.],
    );
    s.block([186, 178, 142], [0., 0., 125., 85.], y + 9., y + 10.);
    let y = y + 10.;
    for (i, r) in [
        [0., 43.2, 128., 1.4],
        [0., -43.2, 128., 1.4],
        [63.2, 0., 1.4, 86.],
        [-63.2, 0., 1.4, 86.],
    ]
    .into_iter()
    .enumerate()
    {
        if now {
            s.broken(tone(c, -3 * i as i32 - 3), r, y - 0.7, 0.9);
        } else {
            s.block(tone(c, -3 * i as i32 - 3), r, y - 0.7, y + 1.1);
        }
    }
    for i in 0..5 {
        let k = 1.4 * i as f32;
        s.block(
            tone(c, 3 * i - 9),
            [-8., 0., 43. - k, 36. - k],
            y - 1.,
            y + 0.62 + 0.6 * i as f32,
        );
    }
    let b = y + 3.;
    // The way in's a little corridor, and the door weighs five tonnes. So they must've really not wanted anybody to see.
    let door = Vec2::new(12.9, -6.);
    s.block(tone(c, -8), [door.x, door.y, 3., 6.], y - 1., y + 4.2);
    s.light(
        SHADE,
        Vec3::new(door.x + 1.56, y, door.y),
        Vec2::X,
        [2.2, 3.],
        false,
    );
    if now {
        // The stork's been coming for ages. It's on top of somebody called Menander, and it hasn't asked.
        let p = Vec2::new(6.4, 4.);
        let n = s.steps(20, 14, 8);
        s.block(tone(c, 8), [p.x, p.y, 2.6, 2.6], b - 0.2, b + 0.9);
        s.post(tone(c, 5), p, &[(1.05, b + 0.8), (0.88, b + 9.4)], n);
        if s.near() {
            for i in 0..16 {
                s.post(
                    tone(c, -9),
                    p + 0.96 * Vec2::from_angle(TAU * i as f32 / 16.),
                    &[(0.1, b + 1.2), (0.08, b + 9.2)],
                    4,
                );
            }
        }
        s.post(tone(c, 9), p, &[(0.9, b + 9.3), (1.5, b + 10.4)], n);
        s.block(tone(c, 12), [p.x, p.y, 2.5, 2.5], b + 10.3, b + 10.8);
        s.post([142, 112, 78], p, &[(1., b + 10.7), (1.5, b + 11.7)], 9);
        bird(s, [240, 238, 232], p, 0.6, b + 11.6, 1.1);
        // A white lid, for where they dug. It's called a shelter. It's where I shelter.
        for (x, z) in [(-24., -12.), (-24., 11.), (-4., -12.), (-4., 11.)] {
            s.block([122, 130, 138], [x, z, 0.4, 0.4], b - 0.3, b + 5.);
        }
        s.block([232, 234, 232], [-14., -0.5, 24., 27.], b + 4.9, b + 5.4);
        bits(s, c, 90, [36., 4., 36., 50.], y);
        for i in 0..8 {
            let p = Vec2::new(-50. + 14. * i as f32, if i % 2 == 0 { -34. } else { 34. });
            bush(s, p, y - 0.1, 5. + 2. * odd(i), i);
        }
    } else {
        // They've got a crane, which is two sticks and some shouting.
        for i in 0..14 {
            let p = Vec2::new(-25. + 33. * odd(i), -12. + 24. * odd(i + 6));
            s.block(
                tone(c, (i as i32 * 5) % 13 - 4),
                [p.x, p.y, 2.4, 1.6],
                b - 0.2,
                b + 1. + 0.9 * (i % 2) as f32,
            );
        }
        for k in [-1., 1.] {
            s.beam(
                [132, 96, 64],
                Vec3::new(-2. + 3. * k, b, 8.),
                Vec3::new(-2., b + 12., 8.),
                0.45,
            );
        }
        s.rod(
            [176, 152, 112],
            Vec3::new(-2., b + 11.8, 8.),
            Vec3::new(-2., b + 4., 8.),
            0.1,
        );
        s.block(tone(c, 10), [-2., 8., 2.2, 1.6], b + 2.8, b + 4.);
        bits(s, tone(c, 8), 60, [38., 6., 34., 46.], y);
    }
    let lo = LOW + 3.;
    for i in 0..90 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.62 + 0.3 * i as f32 / 90.);
        if on(1.07 * p, half) && (p.x.abs() > 74. || p.y.abs() > 54.) {
            cottage(s, p, lo, i);
        }
    }
    bush(s, Vec2::new(-54., 0.), y - 0.1, 21., 2);
    crowd(s, if now { 14 } else { 30 }, [30., 0., 30., 50.], y);
}

/// Laodicea. It got a letter saying it was lukewarm. Somebody actually wrote that down and posted it.
pub(super) fn laodicea(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 180.];
    let high = |p: Vec2| {
        LOW + 3.
            + 20. * ease(-92., -150., p.y) * ease(150., 90., (p.x + 60.).abs())
            + 1.4 * slow(p, 0.05) * ease(-130., -150., p.y)
    };
    ground(s, half, [124, 112], high, |p, _, steep| {
        mix(
            mix(
                [196, 174, 128],
                [152, 152, 96],
                ease(0.3, 0.9, 0.5 + 0.8 * slow(p, 0.045)),
            ),
            [186, 170, 142],
            ease(0.4, 0.8, steep),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [224, 212, 190];
    street(s, c, y);
    temple(s, c, y);
    let q = Vec2::new(44., 0.);
    church(s, c, y, q);
    seats(s, c, Vec2::new(-60., -92.), [9., 42.], [y, 20.], false);
    s.block(tone(c, 3), [-60., -84., 34., 6.], y - 1., y + 1.8);
    if !now {
        s.block(tone(c, 6), [-60., -80., 40., 3.], y, y + 12.);
    }
    if now {
        bits(s, c, 150, [20., 104., 250., 50.], y);
        bits(s, c, 90, [110., 0., 60., 80.], y);
        for i in 0..36 {
            let p = Vec2::new(-150. + 300. * odd(i), 84. + 50. * odd(i + 31));
            if on(1.08 * p, half) {
                s.broken(
                    tone(c, (i as i32 * 5) % 13 - 8),
                    [p.x, p.y, 10., 1.1],
                    y - 0.3,
                    1.5,
                );
            }
        }
    } else {
        for i in 0..120 {
            let p = Vec2::new(-180. + 360. * odd(i), -80. + 220. * odd(i + 61));
            let busy = (p - Vec2::new(-70., -2.))
                .abs()
                .cmplt(Vec2::new(32., 50.))
                .all()
                || (p - q).abs().cmplt(Vec2::new(36., 30.)).all()
                || (p.y - 56.).abs() < 20.
                || p.y < -46. && p.x < 2.;
            if !busy && on(1.07 * p, half) {
                cottage(s, p, high(p), i);
            }
        }
    }
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::from_angle(2.4 * i as f32 + 0.5) * Vec2::from(half) * (0.72 + 0.2 * odd(i));
        if p.y > 84. || p.y < -140. || p.x > 110. && p.y < 30. {
            bush(s, p, high(p) - 0.3, 4. + 3. * odd(i), i);
        }
    }
    let t = Vec2::new(-60., -154.);
    bush(s, t, high(t) - 0.2, 11., 1);
    crowd(s, if now { 26 } else { 56 }, [0., 56., 260., 9.], y + 0.62);
}

/// Anazarbus. The road's thirty-four metres wide. You could have a whole argument crossing it and make up by the other side.
pub(super) fn anazarbus(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 210.];
    let edge = |p: Vec2| p.x - 96. - 9. * (0.035 * p.y).sin() - 4. * (0.11 * p.y).sin();
    let high = |p: Vec2| {
        LOW + 3.
            + 74. * ease(-4., 11., edge(p))
            + 12. * ease(10., 46., edge(p))
            + 7. * ease(-40., -4., edge(p))
            + 3. * slow(p, 0.06) * ease(4., 14., edge(p))
    };
    ground(s, half, [136, 150], high, |p, _, steep| {
        mix(
            mix([166, 158, 102], [202, 182, 132], 0.5 + 0.9 * slow(p, 0.045)),
            mix(
                [202, 188, 164],
                [162, 142, 118],
                0.5 + 0.5 * (0.12 * p.y + 0.4 * (0.3 * p.x).sin()).sin(),
            ),
            ease(0.5, 1.1, steep),
        )
    });
    let y = LOW + 3.;
    let c: Colour = [216, 196, 160];
    let x = -44.;
    s.block(tone(c, -5), [x, -42., 34., 250.], y - 1., y + 0.62);
    let y = y + 0.62;
    for k in [-1., 1.] {
        for i in 0..34 {
            let p = Vec2::new(x + 15. * k, 74. - 7.2 * i as f32);
            let up = !now || (i * 7 + if k > 0. { 4 } else { 0 }) % 10 < 4;
            let h = if up { 8. } else { 0.9 + odd(i) };
            s.post(
                tone([192, 182, 172], (i as i32 * 5) % 17 - 8),
                p,
                &[(0.58, y - 0.1), (0.48, y + h)],
                s.steps(10, 7, 4),
            );
            if up {
                s.block(
                    tone(MARBLE, 4),
                    [p.x, p.y, 1.4, 1.4],
                    y + h - 0.1,
                    y + h + 0.7,
                );
            }
        }
        if !now {
            s.block(
                tone(c, 8),
                [x + 15. * k, -44.6, 1.4, 240.],
                y + 8.6,
                y + 9.7,
            );
            s.block(
                tone(TILE, -5),
                [x + 18.8 * k, -44.6, 8., 241.],
                y + 9.6,
                y + 10.3,
            );
            s.block(tone(c, -7), [x + 24. * k, -44.6, 4., 240.], y - 1.6, y + 9.);
        }
    }
    for i in 0..if s.near() { 30 } else { 0 } {
        s.block(
            tone(c, -18),
            [x, 78. - 8.2 * i as f32, 27., 0.26],
            y - 0.3,
            y + 0.03,
        );
    }
    arch(s, c, y, x);
    // The castle's along the top. It's a very long wall for keeping people off a cliff.
    let top = |z: f32| {
        let p = Vec2::new(122. + 8. * (0.035 * z).sin(), z);
        (p, high(p))
    };
    for i in 0..13 {
        let (p, a) = top(-96. + 16. * i as f32);
        let (q, b) = top(-80. + 16. * i as f32);
        if !on(1.1 * q, half) || !on(1.1 * p, half) {
            continue;
        }
        let way = q - p;
        s.placed(0.5 * (p + q), way.to_angle(), |s| {
            s.block(
                tone([196, 176, 144], (i * 5) % 11 - 5),
                [0., 0., way.length() + 0.4, 2.4],
                a.min(b) - 4.,
                a.max(b) + if now { 5. } else { 7. },
            )
        });
        s.post(
            tone([196, 176, 144], (i * 7) % 13 - 6),
            p,
            &[
                (4.2, a - 5.),
                (4., a + if now { 7. - 1.5 * odd(i as usize) } else { 9.6 }),
            ],
            s.steps(12, 8, 5),
        );
    }
    let (p, a) = top(0.);
    keep(s, [202, 182, 148], [p.x + 9., p.y, 11.], a - 4., a + 15.);
    // And some stairs cut in the rock, straight up. I counted them by going up the other way, in the air, next to them, feeling bad.
    for i in 0..s.steps(40, 24, 12) {
        let t = i as f32 / (s.steps(40, 24, 12) - 1) as f32;
        let p = Vec2::new(76. + 36. * t, 64. - 20. * t);
        let g = high(p);
        s.block(
            tone([216, 202, 176], (i as i32 * 5) % 9 - 4),
            [p.x, p.y, 2.4, 3.4],
            g - 5.,
            g + 0.7,
        );
    }
    for i in 0..110 {
        let p = Vec2::new(-170. + 244. * odd(i), -160. + 300. * odd(i + 41));
        if (p.x - x).abs() < 34. || edge(p) > -26. || !on(1.08 * p, half) {
            continue;
        }
        if !now {
            cottage(s, p, high(p), i);
        } else if i % 2 == 0 {
            s.broken(
                tone(c, (i as i32 * 5) % 15 - 9),
                [p.x, p.y, 9., 1.2],
                high(p) - 0.3,
                1.6,
            );
        } else {
            bush(s, p, high(p) - 0.2, 3. + 2.6 * odd(i), i);
        }
    }
    if now {
        bits(s, c, 120, [x, -40., 44., 220.], y - 0.5);
        for i in 0..12 {
            beast(
                s,
                SHEEP,
                Vec2::new(10. + 30. * odd(i), 96. + 34. * odd(i + 5)),
                6. * odd(i),
                LOW + 3.,
            );
        }
    }
    let t = Vec2::new(138., 0.);
    bush(s, t, high(t) - 0.2, 17., 1);
    crowd(s, if now { 16 } else { 60 }, [x, 20., 22., 130.], y);
}

/// Kultepe. They wrote everything down on little bits of clay, in clay envelopes. One of them's a man asking why nobody's written.
pub(super) fn kultepe(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [420., 380.];
    let m = Vec2::new(-130., 60.);
    let town = Vec2::new(214., -96.);
    let high = |p: Vec2| {
        let q = (p - m) / Vec2::new(1., 1.08);
        let r = q.length() + 9. * (3. * q.y.atan2(q.x)).sin();
        LOW + 3.
            + 21. * ease(236., 196., r)
            + 1.5 * slow(p, 0.03) * ease(200., 180., r) * ease(120., 150., r)
    };
    ground(s, half, [164, 150], high, |p, _, steep| {
        let field = (0.016 * p.x + 0.5 * (0.011 * p.y).sin()).sin() * (0.019 * p.y).sin();
        let out = ease(240., 262., (p - m).length()) * ease(120., 150., (p - town).length());
        let dry = mix([186, 166, 122], [162, 150, 102], 0.5 + 0.9 * slow(p, 0.025));
        mix(
            mix(
                dry,
                mix([212, 190, 122], [122, 150, 82], ease(-0.25, 0.25, field)),
                out,
            ),
            [172, 148, 112],
            ease(0.3, 0.6, steep),
        )
    });
    let y = LOW + 24.;
    let c: Colour = [196, 164, 122];
    // The palace. King Warshama had about fifty rooms downstairs. I'd never find the jam.
    let at = m + Vec2::new(14., -6.);
    s.block(tone(c, 6), [at.x, at.y, 112., 104.], y - 4., y + 0.62);
    for i in 0..49_i32 {
        let (a, b) = (i % 7 - 3, i / 7 - 3);
        if a.abs() < 2 && b.abs() < 2 {
            continue;
        }
        let r = [at.x + 15. * a as f32, at.y + 14. * b as f32, 15., 14.];
        let c = tone(c, ((a * 5 + b * 3).rem_euclid(13)) - 6);
        if now {
            s.broken(tone(c, 8), [r[0], r[1] - 6.6, 14., 1.3], y + 0.3, 1.3);
            s.broken(tone(c, 4), [r[0] - 7., r[1], 1.3, 12.], y + 0.3, 1.3);
        } else {
            let h = 5.6 + if (a + b) % 2 == 0 { 2. } else { 0. };
            s.block(c, r, y - 1., y + h);
            s.block(
                tone(c, 12),
                [r[0], r[1], 13., 12.],
                y + h - 0.1,
                y + h + 0.25,
            );
        }
    }
    if !now {
        for k in [-1., 1.] {
            keep(
                s,
                tone(c, -5),
                [at.x + 9. * k, at.y + 50., 8.],
                y - 1.,
                y + 11.,
            );
        }
        s.block([122, 86, 58], [at.x, at.y + 50., 10., 3.], y + 5., y + 9.);
    }
    // The bottom town's all shopkeepers from Ashur, a thousand kilometres away. They'd brought tin. And cloth. And a lot of complaints.
    let g = LOW + 3.;
    let n = s.steps(150, 150, 150);
    for i in 0..n {
        let p = town
            + Vec2::new(
                -108. + 15.4 * (i % 15) as f32 + 2. * odd(i),
                -92. + 19.5 * (i / 15) as f32 + 2. * odd(i + 7),
            );
        if !on(1.05 * p, half) || (p - m).length() < 262. || (i % 15) % 5 == 4 {
            continue;
        }
        let c = tone(c, (i as i32 * 7) % 21 - 10);
        if now {
            if i % 3 == 0 {
                s.broken([172, 158, 136], [p.x, p.y - 5., 12., 1.1], g - 0.3, 1.1);
                s.broken([166, 150, 128], [p.x - 6., p.y, 1.1, 10.], g - 0.3, 1.1);
            }
            continue;
        }
        let h = 5.4 + 1.2 * odd(i + 2);
        s.block([152, 142, 126], [p.x, p.y, 13., 13.], g - 1., g + 0.9);
        s.block(
            c,
            [p.x, p.y, 12.7, 12.7],
            g + 0.8,
            g + if i % 4 == 0 { 3.2 } else { h },
        );
        if i % 4 == 0 {
            s.block(tone(c, 6), [p.x, p.y - 3., 12.5, 6.4], g + 3., g + h);
        }
        s.light(
            SHADE,
            Vec3::new(p.x + 2., g, p.y + 6.56),
            Vec2::Y,
            [1.4, 2.6],
            false,
        );
        panes(
            s,
            [84, 64, 52],
            [
                Vec2::new(p.x - 5., p.y + 6.35),
                Vec2::new(p.x + 5., p.y + 6.35),
            ],
            Vec2::Y,
            3,
            g + 3.7,
            [0.8, 1.],
        );
    }
    let b = Vec2::new(70., 170.);
    if now {
        // A roof for where they're digging, and a house for the people who dig.
        s.block(
            [226, 226, 220],
            [town.x - 60., town.y + 70., 30., 20.],
            g + 5.4,
            g + 6.,
        );
        for (u, v) in [(-14., -9.), (14., -9.), (14., 9.), (-14., 9.)] {
            s.block(
                [122, 130, 138],
                [town.x - 60. + u, town.y + 70. + v, 0.5, 0.5],
                g - 0.5,
                g + 5.5,
            );
        }
        for i in 0..3 {
            cottage(s, b + Vec2::new(20. * i as f32, 8. * odd(i)), g, i);
        }
        crowd(s, 18, [at.x, at.y, 30., 26.], y + 0.62);
    } else {
        // Donkeys. Two hundred at a time. They did all the walking, and it's the men who got in the history.
        for i in 0..22 {
            let p = Vec2::new(40. + 11. * i as f32, 66. + 9. * (0.4 * i as f32).sin());
            if on(1.1 * p, half) {
                beast(s, HORSE, p, 0.1, g);
                if s.near() {
                    s.block(
                        [[186, 72, 62], [222, 196, 142], [82, 112, 142]][i % 3],
                        [p.x, p.y, 0.9, 1.3],
                        g + 1.1,
                        g + 1.9,
                    );
                }
            }
        }
        crowd(s, 40, [120., 76., 130., 12.], g);
        crowd(s, 20, [at.x, at.y, 30., 26.], y + 0.62);
    }
    for i in 0..s.steps(60, 40, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.5 + 0.42 * odd(i));
        if (p - m).length() > 262. && (p - town).abs().max_element() > 122. {
            bush(s, p, g - 0.2, 7. + 6. * odd(i), i);
        }
    }
    bush(s, m + Vec2::new(-110., -30.), y - 0.3, 20., 2);
}

/// The street's called Syria Street, because if you go along it far enough that's what you get.
fn street(s: &mut Site, c: Colour, y: f32) {
    let now = s.phase == Some("now");
    s.block(tone(c, -6), [0., 56., 330., 12.], y - 1., y + 0.62);
    for i in 0..if s.near() { 40 } else { 0 } {
        s.block(
            tone(c, -20),
            [-160. + 8.2 * i as f32, 56., 0.3, 11.6],
            y,
            y + 0.66,
        );
    }
    for k in [-1., 1.] {
        let z = 56. + 8.6 * k;
        s.block(tone(c, 5), [0., z, 330., 5.], y - 1., y + 0.95);
        for i in 0..40 {
            let x = -160. + 8.2 * i as f32;
            let up = !now || (i * 5 + if k > 0. { 2 } else { 0 }) % 9 < 4;
            s.post(
                tone(MARBLE, (i * 5) % 13 - 6),
                Vec2::new(x, z - 1.8 * k),
                &[(0.5, y + 0.8), (0.42, y + if up { 6.6 } else { 2. })],
                s.steps(9, 6, 4),
            );
        }
        if !now {
            s.block(tone(c, 9), [0., z - 1.8 * k, 330., 1.2], y + 6.5, y + 7.5);
            s.block(
                tone(TILE, -4),
                [0., z + 1.3 * k, 331., 7.4],
                y + 7.4,
                y + 8.,
            );
        }
    }
}

/// A temple with a yard in front. They've put a glass floor in, so I walked across it upside down.
fn temple(s: &mut Site, c: Colour, y: f32) {
    let now = s.phase == Some("now");
    let t = Vec2::new(-70., 2.);
    s.block(tone(c, 3), [t.x, t.y, 46., 82.], y - 1., y + 0.58);
    for i in 0..34 {
        let (k, j) = (if i % 2 == 0 { -1. } else { 1. }, i / 2);
        let p = Vec2::new(t.x + 20. * k, t.y + 38. - 4.6 * j as f32);
        let up = !now || j < 8;
        s.post(
            tone(MARBLE, (i * 7) % 11 - 4),
            p,
            &[(0.55, y + 0.5), (0.46, y + if up { 7.4 } else { 1.5 })],
            s.steps(10, 7, 4),
        );
        if up {
            s.block(tone(MARBLE, 7), [p.x, p.y, 1.3, 1.3], y + 7.3, y + 8.);
        }
    }
    for k in [-1., 1.] {
        s.block(
            tone(c, 8),
            [
                t.x + 20. * k,
                if now { t.y + 21. } else { t.y },
                1.3,
                if now { 36. } else { 78. },
            ],
            y + 7.9,
            y + 8.8,
        );
    }
    let q = Vec2::new(t.x, t.y - 26.);
    for i in 0..7 {
        s.block(
            tone(c, 2 * i - 4),
            [q.x, q.y + 12. - 0.6 * i as f32, 16., 1.4],
            y - 0.5,
            y + 0.9 + 0.36 * i as f32,
        );
    }
    s.block(tone(c, 6), [q.x, q.y, 16., 20.], y - 1., y + 3.1);
    for i in 0..4 {
        s.post(
            tone([222, 206, 192], 3 * i),
            Vec2::new(q.x - 6.6 + 4.4 * i as f32, q.y + 8.6),
            &[(0.7, y + 3.), (0.58, y + 12.)],
            s.steps(12, 8, 5),
        );
    }
    s.block(
        tone(MARBLE, 6),
        [q.x, q.y + 8.6, 15.6, 1.9],
        y + 11.9,
        y + 13.6,
    );
    s.taper(
        tone(MARBLE, 2),
        [q.x, q.y + 8.6, 16., 2.],
        y + 13.5,
        y + 16.6,
        [0.5, 2.],
    );
    if now {
        s.broken(tone(c, -5), [q.x - 7., q.y - 2., 1.4, 14.], y + 3., 4.);
        s.broken(tone(c, -5), [q.x + 7., q.y - 2., 1.4, 14.], y + 3., 3.);
        s.block([146, 196, 206], [q.x, q.y - 1., 11., 14.], y + 3., y + 3.72);
    } else {
        s.block(tone(c, -3), [q.x, q.y - 2., 14.6, 15.], y + 3., y + 12.);
        s.ridged(TILE, [q.x, q.y - 0.4, 16., 19.6], y + 13.5, 3.);
    }
}

/// The church. It's got eleven round bits along the sides, like a caterpillar.
fn church(s: &mut Site, c: Colour, y: f32, q: Vec2) {
    let now = s.phase == Some("now");
    s.block(tone(c, 7), [q.x, q.y, 48., 36.], y - 1., y + 0.58);
    let tall = if now { 2.6 } else { 9. };
    for k in [-1., 1.] {
        s.block(
            tone(c, (4. * k) as i32),
            [q.x, q.y + 12. * k, 40., 1.4],
            y - 1.,
            y + tall,
        );
        for i in 0..4 {
            let x = q.x - 14.4 + 9.6 * i as f32;
            let (a, b) = if k > 0. { (0., PI) } else { (PI, TAU) };
            s.arc(
                tone(c, 2 * i - 3),
                Vec2::new(x, q.y + 12.4 * k),
                [0., 3.6],
                [a, b],
                s.steps(9, 6, 4),
                [y - 1., y + tall - 0.4],
            );
        }
        for i in 0..5 {
            s.block(
                tone(MARBLE, 2 * i - 4),
                [q.x - 14. + 7. * i as f32, q.y + 5.6 * k, 1.7, 1.5],
                y,
                y + if now { 4.6 } else { 8. },
            );
        }
    }
    s.block(
        tone(c, -4),
        [q.x - 20., q.y, 1.4, 24.],
        y - 1.,
        y + tall + 0.2,
    );
    s.block(
        tone(c, -4),
        [q.x + 20., q.y + 8.4, 1.4, 8.],
        y - 1.,
        y + tall + 0.2,
    );
    s.block(
        tone(c, -4),
        [q.x + 20., q.y - 8.4, 1.4, 8.],
        y - 1.,
        y + tall + 0.2,
    );
    s.arc(
        tone(c, 2),
        Vec2::new(q.x + 20., q.y),
        [4., 1.3],
        [-0.5 * PI, 0.5 * PI],
        s.steps(10, 7, 4),
        [y - 1., y + tall],
    );
    for i in 0..if s.near() { 12 } else { 0 } {
        let p = [
            q.x - 15. + 6. * (i % 6) as f32,
            q.y - 8.8 + 17.6 * (i / 6) as f32,
        ];
        s.block(
            [[166, 86, 72], [72, 112, 132], [226, 196, 132]][i % 3],
            [p[0], p[1], 4.4, 3.8],
            y,
            y + 0.66,
        );
    }
    if now {
        for (x, z) in [
            (-27., -20.),
            (-27., 20.),
            (0., -20.),
            (0., 20.),
            (29., -20.),
            (29., 20.),
        ] {
            s.block(
                [126, 134, 142],
                [q.x + x, q.y + z, 0.8, 0.8],
                y - 1.,
                y + 11.,
            );
        }
        for i in 0..7 {
            s.block(
                tone([226, 228, 224], if i % 2 == 0 { 0 } else { -7 }),
                [q.x - 25.7 + 9. * i as f32, q.y, 9., 44.],
                y + 10.9 + 0.1 * (i % 2) as f32,
                y + 11.7 + 0.1 * (i % 2) as f32,
            );
        }
    } else {
        s.ridged(TILE, [q.x, q.y, 42., 13.], y + 12., 3.4);
        s.block(tone(c, 5), [q.x, q.y, 41., 12.], y + 8., y + 12.1);
        for k in [-1., 1.] {
            s.block(
                tone(TILE, -6),
                [q.x, q.y + 9.2 * k, 42., 7.4],
                y + 8.9,
                y + 9.5,
            );
        }
    }
}

/// The arch. There's three ways through, a big one and two small ones, so you've got to know how important you are.
fn arch(s: &mut Site, c: Colour, y: f32, x: f32) {
    let now = s.phase == Some("now");
    let z = 104.;
    for (u, w) in [(-12.9, 3.6), (-5.1, 4.), (5.1, 4.), (12.9, 3.6)] {
        s.block(tone(c, 6), [x + u, z, w, 5.6], y - 1.6, y + 10.6);
        for k in [-1., 1.] {
            s.post(
                [92, 88, 92],
                Vec2::new(x + u, z + 3.9 * k),
                &[(0.5, y + 1.3), (0.42, y + 7.6)],
                s.steps(12, 8, 5),
            );
            s.block(tone(c, 12), [x + u, z + 3.9 * k, 1.8, 1.8], y - 1., y + 1.4);
            s.block(MARBLE, [x + u, z + 3.9 * k, 1.5, 1.5], y + 7.5, y + 8.4);
        }
    }
    for (u, w, lo) in [(-9., 4.4, 5.4), (9., 4.4, 5.4), (0., 6.4, 9.)] {
        s.block(tone(c, 2), [x + u, z, w, 5.5], y + lo, y + 10.6);
        for k in [-1., 1.] {
            s.beam(
                tone(c, -3),
                Vec3::new(x + u + 0.5 * w * k, y + lo - 1.4, z),
                Vec3::new(x + u + 0.2 * w * k, y + lo + 0.4, z),
                1.3,
            );
        }
    }
    s.block(tone(c, 10), [x, z, 30.6, 6.6], y + 10.5, y + 11.6);
    if now {
        s.broken(tone(c, 3), [x - 2., z, 24., 4.8], y + 11.5, 1.6);
    } else {
        s.block(tone(c, 5), [x, z, 28., 5.], y + 11.5, y + 14.4);
        for k in [-1., 0., 1.] {
            s.standing(
                [176, 142, 72],
                Vec2::new(x + 7. * k, z),
                Vec2::Y,
                y + 14.3,
                2.8,
            );
        }
    }
}
