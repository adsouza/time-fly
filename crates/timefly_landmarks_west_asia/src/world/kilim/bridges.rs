//! Going over things, and sitting down afterwards to watch somebody else do something.
use super::*;

/// One hole in a bridge: a pier on the left and the slopes that make the point. `p` is the middle of the hole.
pub(crate) fn span(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    [w, pier, wide]: [f32; 3],
    [lo, spring, top]: [f32; 3],
) {
    let h = 0.5 * w;
    for k in [-1., 1.] {
        for (a, b, d) in [(1., 0.72, 1.1), (0.72, 0.08, 0.9)] {
            let at =
                |u: f32| Vec3::new(p.x + k * h * u, spring + (top - spring) * (1. - u * u), p.y);
            let (a, b) = (at(a), at(b));
            let m = 0.5 * (a + b);
            s.block(
                c,
                [m.x, p.y, (a.x - b.x).abs() + 0.3, wide],
                m.y + 0.2,
                top + d,
            );
        }
    }
    s.block(
        tone(c, -4),
        [p.x - h - 0.5 * pier, p.y, pier, wide],
        lo,
        top + 1.,
    );
}

/// Uzunkopru. That means long bridge. It's got a hundred and seventy-four arches, and the river needs about five. They wanted to be sure.
pub(super) fn uzun(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [330., 130.];
    let river = |z: f32| 30. + 14. * (0.02 * z).sin();
    let high = |p: Vec2| {
        LOW + 2.4 - 2. * ease(25., 18., (p.x - river(p.y)).abs())
            + 1.2 * slow(p, 0.03) * ease(12., 30., p.y.abs())
    };
    ground(s, half, [150, 96], high, |p, _, _| {
        if (p.x - river(p.y)).abs() < 20. {
            return [96, 142, 138];
        }
        let field = [
            [146, 162, 88],
            [186, 172, 98],
            [122, 150, 84],
            [206, 188, 116],
        ][((p.x / 46.).floor() + 2. * (p.y / 38.).floor()).rem_euclid(4.) as usize];
        mix(field, [150, 162, 104], 0.5 + 0.4 * slow(p, 0.03))
    });
    let y = LOW + 2.4;
    let c: Colour = if now {
        [206, 190, 158]
    } else {
        [226, 210, 176]
    };
    let wide = if now { 7. } else { 5.6 };
    let deck = |x: f32| y + 7.4 + 1.6 * ease(160., 20., (x - 30.).abs());
    for i in 0..46 {
        let x = -299. + 13.4 * i as f32;
        let top = deck(x);
        let tint = tone(c, (i * 7) % 13 - 6);
        span(
            s,
            tint,
            Vec2::new(x, 0.),
            [9.8, 3.7, wide],
            [LOW - 1.5, top - 5., top - 1.],
        );
        s.block(tone(c, 4), [x - 1.8, 0., 13.5, wide], top - 0.2, top + 0.5);
        for k in [-1., 1.] {
            s.block(
                tone(c, 9),
                [x - 1.8, 0.5 * wide * k, 13.5, 0.5],
                top + 0.3,
                top + 1.4,
            );
            if s.near() {
                // Everybody gets an animal. This one's an elephant. He'd never seen one, so he asked a friend.
                s.patch(
                    tone(c, -40),
                    Vec3::new(x - 6.7, top - 1.8, (0.5 * wide + 0.04) * k),
                    Vec2::Y * k,
                    [-0.7, 0.7],
                    [0., 1.3],
                );
            }
        }
        if (x - 30.).abs() < 34. {
            for k in [-1., 1.] {
                s.post(
                    tone(c, -7),
                    Vec2::new(x - 6.7, (0.5 * wide + 0.4) * k),
                    &[(1.9, LOW - 1.5), (1.9, y + 2.), (0., y + 4.4)],
                    8,
                );
            }
        }
    }
    for i in 0..if now { 70 } else { 26 } {
        let p = Vec2::new(150. + 165. * odd(i), -104. + 208. * odd(i + 31));
        if p.y.abs() > 15. && on(1.1 * p, half) {
            cottage(s, p, y, i);
        }
    }
    if !now {
        for i in 0..7 {
            let x = -230. + 26. * i as f32;
            beast(
                s,
                Beast {
                    coat: [166, 122, 82],
                    size: [2.6, 1.9, 0.8],
                    horns: 0.,
                },
                Vec2::new(x, 0.),
                0.,
                deck(x) + 0.5,
            );
        }
    }
    for i in 0..s.steps(90, 60, 18) {
        let p = Vec2::new(-310. + 440. * odd(i), -112. + 224. * odd(i + 43));
        if p.y.abs() > 18. && (p.x - river(p.y)).abs() > 27. && on(1.08 * p, half) {
            pine(s, p, high(p), [1.7, 9. + 5. * odd(i)], i);
        }
    }
    let t = Vec2::new(-20., 48.);
    bush(s, t, high(t) - 0.2, 24., 1);
    for i in 0..10 {
        let p = Vec2::new(-120. + 60. * odd(i), 36. + 30. * odd(i + 2));
        beast(s, SHEEP, p, 6. * odd(i), high(p));
    }
    crowd(s, 26, [0., 0., 300., 3.], deck(0.) + 0.4);
}

/// Malabadi. It's one big jump with a bend in it. There's rooms inside the bridge, for when you've had enough of outside.
pub(super) fn malabadi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 145.];
    let high = |p: Vec2| {
        let d = (p.x + 6. * (0.02 * p.y).sin()).abs();
        LOW + 7. - 6.4 * ease(37., 20., d)
            + 6. * ease(70., 170., p.x.abs())
            + 2. * slow(p, 0.04) * ease(18., 46., p.y.abs())
    };
    ground(s, half, [130, 104], high, |p, _, steep| {
        if (p.x + 6. * (0.02 * p.y).sin()).abs() < 24. {
            return [84, 136, 142];
        }
        mix(
            mix([196, 176, 126], [156, 156, 98], 0.5 + 0.9 * slow(p, 0.04)),
            [176, 152, 118],
            ease(0.3, 0.7, steep),
        )
    });
    let c: Colour = if now {
        [206, 184, 142]
    } else {
        [222, 200, 156]
    };
    let w = 7.2;
    let peak = LOW + 25.5;
    let n = s.steps(18, 12, 8);
    for i in 0..n {
        let at = |i: usize| {
            let u = 2. * i as f32 / n as f32 - 1.;
            Vec2::new(
                20.4 * u,
                LOW + 4. + 20.4 * (1. - u.abs().powf(1.9)).powf(0.62),
            )
        };
        let (a, b) = (at(i), at(i + 1));
        let m = 0.5 * (a + b);
        s.block(
            tone(c, (i as i32 * 5) % 7 - 3),
            [m.x, 0., b.x - a.x + 0.06, w],
            m.y,
            peak + 1.8 - 0.16 * m.x.abs(),
        );
        if s.near() {
            for k in [-1., 1.] {
                s.beam(
                    tone(c, 18),
                    Vec3::new(a.x, a.y + 0.7, 0.5 * w * k),
                    Vec3::new(b.x, b.y + 0.7, 0.5 * w * k),
                    0.5,
                );
            }
        }
    }
    for k in [-1., 1.] {
        s.block(
            tone(c, -5),
            [26. * k, 0., 11.6, w + 1.],
            LOW - 2.,
            peak - 2.2,
        );
        for v in [-1., 1.] {
            s.post(
                tone(c, -8),
                Vec2::new(25. * k, 4. * v),
                &[(4.6, LOW - 2.), (4.6, LOW + 7.), (0., LOW + 13.)],
                s.steps(12, 9, 6),
            );
            arches(
                s,
                SHADE,
                [Vec2::new(22. * k, 4.1 * v), Vec2::new(30. * k, 4.1 * v)],
                Vec2::Y * v,
                2,
                peak - 8.,
                [1.5, 2.8],
            );
            // There's a lion and a sun and some people. The lion's smiling. I don't think he's supposed to be.
            s.patch(
                [172, 126, 86],
                Vec3::new(26. * k, peak - 12.4, 4.14 * v),
                Vec2::Y * v,
                [-1.4, 1.4],
                [0., 2.4],
            );
        }
        // The rest of it goes down and round a corner. You can't see who's coming, so you've got to sing.
        for i in 0..13 {
            let u = i as f32;
            let x = 35. + 8.4 * u;
            let bend = 0.0035 * (x - 30.).powi(2) * if k > 0. { 1. } else { -0.6 };
            let top = (peak - 2.6 - 1.15 * u).max(high(Vec2::new(k * x, bend)) + 1.2);
            s.block(tone(c, (i * 5) % 9 - 4), [k * x, bend, 8.7, w], LOW, top);
            for v in [-1., 1.] {
                s.block(
                    tone(c, 8),
                    [k * x, bend + 0.5 * w * v, 8.6, 0.5],
                    top - 0.2,
                    top + 1.1,
                );
            }
            if i == 1 || i == 3 {
                for v in [-1., 1.] {
                    s.light(
                        SHADE,
                        Vec3::new(
                            k * x,
                            high(Vec2::new(k * x, 0.)) - 0.6,
                            bend + (0.5 * w + 0.05) * v,
                        ),
                        Vec2::Y * v,
                        [5., 7.6],
                        true,
                    );
                }
            }
        }
    }
    if now {
        s.block(
            tone([206, 196, 176], -4),
            [-96., -46., 26., 12.],
            high(Vec2::new(-96., -46.)) - 3.,
            high(Vec2::new(-96., -46.)) + 4.4,
        );
    }
    for i in 0..16 {
        let p = Vec2::new(-150. + 90. * odd(i), -90. + 180. * odd(i + 7));
        if on(1.15 * p, half) && p.y.abs() > 30. && !now {
            tent(s, tone([92, 76, 66], (i as i32 * 7) % 15 - 7), p, high(p));
        }
    }
    for i in 0..s.steps(90, 60, 16) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.88 * (i as f32 / 90.).sqrt());
        if p.x.abs() > 42. && p.y.abs() > 26. {
            bush(s, p, high(p) - 0.3, 3. + 4. * odd(i), i);
        }
    }
    let t = Vec2::new(70., 66.);
    bush(s, t, high(t) - 0.2, 27., 1);
    canoe(s, Vec2::new(-2., 38.), 1.4, LOW + 0.7);
    for i in 0..9 {
        let p = Vec2::new(-90. + 34. * odd(i), 44. + 26. * odd(i + 2));
        beast(s, SHEEP, p, 6. * odd(i), high(p));
    }
    crowd(s, 9, [0., 0., 16., 4.], peak + 1.5);
}

/// Aspendos. Two people wanted to marry the king's daughter, so one made this and one made the water come. It's a true story if you don't check.
pub(super) fn aspendos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 190.];
    let high = |p: Vec2| {
        LOW + 3.
            + 27.
                * ease(74., 18., (p - Vec2::new(0., -76.)).length())
                * ease(4., -30., p.y)
                * ease(48., 62., p.length())
            + 2. * slow(p, 0.04) * ease(60., 90., p.length())
    };
    ground(s, half, [130, 130], high, |p, _, _| {
        let yard = (p.x.abs() - 54.).max((p.y - 40.).abs() - 24.);
        mix(
            [216, 200, 164],
            mix([142, 152, 92], [186, 170, 116], 0.5 + 0.9 * slow(p, 0.05)),
            ease(0., 3., yard),
        )
    });
    let y = LOW + 3.;
    let c: Colour = if now {
        [206, 184, 144]
    } else {
        [228, 212, 180]
    };
    seats(s, c, Vec2::ZERO, [12., 47.], [y, 22.], false);
    s.post(
        tone(c, 9),
        Vec2::ZERO,
        &[(12., y - 1.), (12., y + 0.64)],
        s.steps(24, 16, 9),
    );
    // A roof on posts, all the way round the top, for the people who got in last.
    let n = s.steps(28, 18, 0);
    for i in 0..n {
        let d = Vec2::from_angle(PI + PI * (i as f32 + 0.5) / n as f32);
        s.block(
            tone(c, 6),
            [45.6 * d.x, 45.6 * d.y, 1.6, 1.6],
            y + 21.5,
            y + 26.,
        );
    }
    s.arc(
        tone(c, 3),
        Vec2::ZERO,
        [44.4, 3.],
        [PI, TAU],
        s.steps(28, 18, 10),
        [y + 25.9, y + 27.2],
    );
    // The wall at the back. It's the best one left anywhere. The emperor's guest list's on it, and also me.
    let z = 17.;
    s.block(c, [0., z, 100., 9.], y - 1., y + 22.);
    s.block(tone(c, 7), [0., z, 101., 10.], y + 21.9, y + 23.2);
    for (k, x) in [(-1., -51.), (1., 51.)] {
        s.block(
            tone(c, -5),
            [x, z - 7., 12., 23.],
            y - 1.,
            y + 23.9 + 0.2 * k,
        );
    }
    for (v, w, h, m) in [(0.6, 3., 5.6, 5), (9., 2.2, 3.8, 15), (16., 1.6, 2.2, 17)] {
        arches(
            s,
            SHADE,
            [Vec2::new(-46., z + 4.5), Vec2::new(46., z + 4.5)],
            Vec2::Y,
            m,
            y + v,
            [w, h],
        );
    }
    for (i, v) in [0.6, 9.4].into_iter().enumerate() {
        for k in 0..10 {
            let x = -26. + 5.8 * k as f32;
            let up = !now || (k * 7 + i) % 5 == 0;
            s.post(
                tone(MARBLE, (k as i32 * 5) % 9 - 4),
                Vec2::new(x, z - 6.2),
                &[(0.5, y + v), (0.42, y + v + if up { 6.6 } else { 1. })],
                s.steps(9, 6, 4),
            );
        }
        if !now {
            s.block(
                tone(MARBLE, 5),
                [0., z - 5.6, 56., 2.6],
                y + v + 6.5,
                y + v + 8.3,
            );
        }
    }
    s.block(
        tone([156, 112, 76], if now { 6 } else { 0 }),
        [0., z - 7.5, 56., 7.],
        y - 1.,
        y + 1.9,
    );
    aqueduct(s, c, y, now);
    for i in 0..s.steps(120, 80, 20) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.88 * (i as f32 / 120.).sqrt());
        let busy = p.x.abs() < 64. && p.y > -56. && p.y < 66. || p.y > 82. && p.y < 122.;
        if !busy {
            bush(s, p, high(p) - 0.3, 3.4 + 4. * odd(i), i);
        }
    }
    let t = Vec2::new(-90., 30.);
    bush(s, t, high(t) - 0.2, 37., 1);
    crowd(s, if now { 24 } else { 40 }, [0., 44., 84., 26.], y);
}

/// The aqueduct, which goes up a tower and down again. It's so the water gets a rest. I'm only a fly but I've never seen water sit down.
fn aqueduct(s: &mut Site, c: Colour, y: f32, now: bool) {
    let z = 102.;
    for i in 0..19 {
        let x = -148. + 16. * i as f32;
        if x.abs() > 150. || now && (i == 8 || i == 9 || i == 10) {
            continue;
        }
        s.block(
            tone(c, (i * 5) % 11 - 8),
            [x - 6., z, 4., 5.4],
            y - 4.,
            y + 12.,
        );
        s.block(
            tone(c, (i * 7) % 11 - 6),
            [x, z, 16.1, 5.],
            y + 10.4,
            y + 14.,
        );
        for k in [-1., 1.] {
            s.block(
                tone(c, -7),
                [x + 2. + 4.6 * k, z, 3.4, 5.],
                y + 8.4,
                y + 10.5,
            );
        }
    }
    for x in [-96., 96.] {
        s.taper(
            tone(c, -3),
            [x, z, 11., 9.],
            y - 4.,
            y + if now { 25. } else { 29. },
            [7., 7.],
        );
        for k in [-1., 1.] {
            s.beam(
                tone(c, 3),
                Vec3::new(x + 26. * k, y + 11.6, z),
                Vec3::new(x + 3. * k, y + if now { 22. } else { 27.4 }, z),
                3.,
            );
        }
        for v in [-1., 1.] {
            s.light(
                SHADE,
                Vec3::new(x, y, z + 4.3 * v),
                Vec2::Y * v,
                [3.4, 7.],
                true,
            );
        }
    }
}

/// Kibyra. They had gladiators, and a floor with Medusa on it. If you look at her you turn to stone. I've looked. I think it's only if you're not a fly.
pub(super) fn kibyra(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 165.];
    let high = |p: Vec2| {
        let pit = ((p.x - 40.).abs() - 20.).max(-p.y - 102.).max(p.y - 84.);
        LOW + 4.
            + 12. * ease(13., 23., pit) * ease(84., 56., p.y) * ease(120., 60., (p.x - 40.).abs())
            + 5. * ease(-60., -160., p.x)
            + 2. * slow(p, 0.04) * ease(60., 110., p.length())
    };
    ground(s, half, [132, 116], high, |p, _, _| {
        let track = ((p.x - 40.).abs() - 15.).max(-p.y - 100.).max(p.y - 84.);
        mix(
            [222, 198, 150],
            mix([142, 148, 92], [190, 174, 124], 0.5 + 0.9 * slow(p, 0.05)),
            ease(0., 3., track),
        )
    });
    let y = LOW + 4.;
    let c: Colour = if now {
        [206, 198, 178]
    } else {
        [230, 224, 206]
    };
    // The stadium. It's a hundred and ninety-five metres, and ten thousand people, and all of them shouting at two men and a lion.
    let rows = s.steps(12, 7, 4);
    for k in 0..rows {
        let t = (k + 1) as f32 / rows as f32;
        let (r, deep, top) = (
            16. + 24. * k as f32 / rows as f32,
            24. / rows as f32,
            y + 1. + 13. * t,
        );
        for v in [-1., 1.] {
            let cut = if now && v > 0. {
                26. + 30. * odd(k)
            } else {
                0.
            };
            s.block(
                tone(c, (k as i32 * 5) % 9 - 4),
                [
                    40. + v * (r + 0.5 * deep),
                    -8. + 0.5 * cut,
                    deep + 0.04,
                    176. - cut,
                ],
                y - 3.,
                top,
            );
        }
        s.arc(
            tone(c, (k as i32 * 5) % 9 - 4),
            Vec2::new(40., -96.),
            [r, deep + 0.04],
            [PI, TAU],
            s.steps(22, 14, 8),
            [y - 3., top],
        );
    }
    for i in 0..7 {
        let x = 22. + 6. * i as f32;
        let up = !now || i % 3 != 1;
        s.block(
            tone(c, 4 * i - 10),
            [x, 88., 1.8, 2.4],
            y - 1.,
            y + if up { 7. } else { 2. },
        );
        if up && i < 6 && !(now && i % 3 == 0) {
            s.block(tone(c, 7), [x + 3., 88., 7.8, 2.6], y + 6.9, y + 8.6);
        }
    }
    if !now {
        for k in 0..6 {
            let p = Vec2::new(36. + 9. * (k % 2) as f32, -50. + 34. * (k / 2) as f32);
            s.block([176, 132, 96], [p.x, p.y, 0.5, 0.5], y, y + 1.3);
            s.boulder([206, 162, 122], p, y + 1.2, 0.24);
            s.block([176, 62, 52], [p.x + 0.5, p.y, 0.12, 0.8], y + 0.3, y + 1.2);
        }
    }
    odeon(s, c, now, &high);
    // Graves, all along the way in, with the fights carved on, one after another. So it's a comic.
    for i in 0..14 {
        let p = Vec2::new(
            40. + if i % 2 == 0 { -12. } else { 12. },
            102. + 6. * (i / 2) as f32,
        );
        let g = high(p);
        s.block(
            tone(c, (i * 5) % 13 - 8),
            [p.x, p.y, 3.4, 3.],
            g - 1.,
            g + 1.4,
        );
        s.ridged(tone(c, 4), [p.x, p.y, 3.8, 3.4], g + 1.3, 1.1);
    }
    for i in 0..44 {
        let p = Vec2::new(
            -176. + 34. * (i % 4) as f32 + 9. * odd(i),
            -100. + 21. * (i / 4) as f32,
        );
        if on(1.14 * p, half) && (p - Vec2::new(-90., 16.)).length() > 50. {
            if now {
                s.broken(
                    tone(c, (i as i32 * 5) % 13 - 9),
                    [p.x, p.y, 13., 1.4],
                    high(p) - 1.,
                    1.4,
                );
            } else {
                cottage(s, p, high(p), i);
            }
        }
    }
    for i in 0..s.steps(110, 70, 20) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::from(half) * (0.88 * (i as f32 / 110.).sqrt());
        if (p.x > 92. || p.y < -142. || p.x < -30. && now)
            && (p - Vec2::new(-90., 16.)).length() > 52.
        {
            pine(s, p, high(p), [1.9, 6. + 4. * odd(i)], i);
        }
    }
    let t = Vec2::new(128., 60.);
    bush(s, t, high(t) - 0.2, 29., 1);
    if now {
        bits(s, c, 60, [40., 92., 60., 18.], y);
    }
    crowd(s, if now { 12 } else { 30 }, [40., 70., 24., 20.], y);
}

/// The little theatre with a lid, and Medusa on the floor.
fn odeon(s: &mut Site, c: Colour, now: bool, high: &impl Fn(Vec2) -> f32) {
    let p = Vec2::new(-90., 16.);
    let g = high(p) + 1.;
    seats(s, c, p, [9., 30.], [g, 12.], now);
    s.post(
        tone(c, 6),
        p,
        &[(9., g - 2.), (9., g + 0.64)],
        s.steps(24, 14, 8),
    );
    let b = g + 0.66;
    for (r, t, k) in [(7.6, 0.34, -60), (6.2, 0.9, -22), (4.6, 0.4, -74)] {
        s.arc(
            tone([216, 206, 196], k),
            p,
            [r, t],
            [0., TAU],
            s.steps(28, 16, 9),
            [b - 0.4, b + 0.02],
        );
    }
    if s.near() {
        for i in 0..14 {
            let a = TAU * i as f32 / 14.;
            let at = |r: f32, a: f32| Vec3::new(p.x + r * a.cos(), b + 0.1, p.y + r * a.sin());
            s.rod([92, 122, 96], at(2., a), at(3.1, a + 0.22), 0.16);
            s.rod([92, 122, 96], at(3.1, a + 0.22), at(4.2, a - 0.04), 0.13);
        }
        s.post([232, 196, 172], p, &[(2.1, b - 0.3), (2.1, b + 0.12)], 14);
        for k in [-1., 1.] {
            s.post(
                [52, 46, 50],
                p + Vec2::new(0.8 * k, -0.4),
                &[(0.34, b), (0.34, b + 0.16)],
                7,
            );
        }
        s.block([176, 62, 58], [p.x, p.y + 0.95, 1.3, 0.3], b, b + 0.17);
    }
    s.block(
        tone(c, -3),
        [p.x, p.y + 15., 52., 3.],
        g - 3.,
        g + if now { 4.6 } else { 13. },
    );
    arches(
        s,
        SHADE,
        [p + Vec2::new(-24., 16.5), p + Vec2::new(24., 16.5)],
        Vec2::Y,
        7,
        g,
        [2.4, 3.9],
    );
    s.block(tone(c, 7), [p.x, p.y + 24., 52., 15.], g - 4., g + 0.62);
    if !now {
        s.block(tone(TILE, -6), [p.x, p.y - 6., 60., 46.], g + 14.9, g + 16.);
        for x in [-28., 28.] {
            s.block(tone(c, -6), [p.x + x, p.y - 6., 2., 44.], g - 3., g + 15.);
        }
        s.block(tone(c, -6), [p.x, p.y - 28., 58., 2.], g - 3., g + 15.);
    }
}
