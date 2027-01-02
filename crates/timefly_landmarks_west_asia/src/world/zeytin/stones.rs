//! Temples, and a bridge that the river walked away from.
use super::*;

/// Haci Bayram. There's a Roman temple and a mosque and they're touching. Nobody told them off, and it's been six hundred years.
pub(super) fn bayram(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [80., 76.];
    flat(s, half, 3.4, |p| {
        mix([206, 196, 178], [184, 176, 156], 0.5 + 0.9 * slow(p, 0.08))
    });
    let y = LOW + 3.4;
    let c: Colour = if now {
        [206, 190, 164]
    } else {
        [232, 224, 208]
    };
    s.block(tone(c, -12), [0., 0., 58., 39.], y - 1., y + 0.9);
    s.block(tone(c, -6), [0., 0., 55., 36.], y, y + 2.);
    let b = y + 2.;
    if now {
        // The two long walls are still up, with all of the emperor's good deeds on. He wrote it himself. There aren't any bad ones.
        for v in [-1., 1.] {
            for i in 0..11 {
                let x = -17. + 3.4 * i as f32;
                let h = 10.6 - 2.4 * odd(i + if v > 0. { 20 } else { 0 });
                s.block(
                    tone(c, (i as i32 * 5) % 9 - 4),
                    [x, 6.4 * v, 3.44, 1.2],
                    b - 0.3,
                    b + h,
                );
            }
            for i in 0..if s.near() { 9 } else { 0 } {
                for (k, w) in [(1., 1.3), (-1., 0.9)] {
                    s.patch(
                        tone(c, -34),
                        Vec3::new(-14. + 3.4 * i as f32, b + 2., 6.4 * v + 0.64 * k),
                        Vec2::Y * k,
                        [-w, w],
                        [0., 3.4],
                    );
                }
            }
        }
        s.block(tone(c, 6), [16., -4.2, 1.6, 4.], b - 0.3, b + 10.);
        s.block(tone(c, 3), [16., 4.2, 1.6, 4.], b - 0.3, b + 10.);
        s.block(tone(c, 9), [16., 0., 1.7, 5.4], b + 8.4, b + 10.2);
        legs(s, c, [0., 0., 48., 29.], [15, 8], [b, 0.8, 9.4], |k| {
            if k % 5 == 0 { 0.07 + 0.1 * odd(k) } else { 0. }
        });
        mosque(s, y);
    } else {
        temple(s, c, [0., 0., 48., 29.], [15, 8], [b, 0.85, 9.8]);
        for i in 0..14 {
            let p = Vec2::new(-52. + 104. * odd(i + 4), 40. + 12. * odd(i + 40));
            if on(1.1 * p, half) {
                cottage(s, p, y, i);
            }
        }
        // That's for burning things on. I kept well back.
        s.block(tone(c, -5), [42., 0., 7., 9.], y - 0.5, y + 2.6);
        s.block([206, 92, 46], [42., 0., 1.6, 1.6], y + 2.5, y + 3.6);
    }
    big(s, Vec2::new(-46., 34.), y, 12.);
    for i in 0..26 {
        let a = 0.24 * i as f32;
        let p = Vec2::new(56. * a.cos(), 52. * a.sin());
        if on(p, half) && (p.y < 20. || p.x < -20.) {
            bush(s, p, y, 5. + 3. * odd(i), i);
        }
    }
    crowd(s, if now { 40 } else { 26 }, [46., 12., 14., 44.], y);
}

/// The mosque, which stands on the temple's toe, and the tomb in front.
fn mosque(s: &mut Site, y: f32) {
    let wall: Colour = [198, 140, 108];
    let [x, z] = [14., 33.];
    s.block([204, 194, 176], [x, z, 27., 21.], y - 1., y + 2.4);
    s.block(wall, [x, z, 26.4, 20.4], y + 2.3, y + 9.);
    s.hipped(TILE, [x, z, 28.6, 22.6], [y + 8.9, y + 13.]);
    for (v, l) in [
        (Vec2::Y, 12.),
        (-Vec2::Y, 12.),
        (Vec2::X, 9.),
        (-Vec2::X, 9.),
    ] {
        let t = Vec2::new(-v.y, v.x);
        let o = Vec2::new(x, z) + if v.x == 0. { 10.2 } else { 13.2 } * v;
        for (k, h) in [(1., 2.), (5.4, 1.8)] {
            arches(
                s,
                [238, 232, 216],
                [o - l * t, o + l * t],
                v,
                6,
                y + 1.8 + k,
                [1.5, h + 0.5],
            );
            arches(
                s,
                SHADE,
                [o + 0.05 * v - l * t, o + 0.05 * v + l * t],
                v,
                6,
                y + 2. + k,
                [1., h],
            );
        }
    }
    minaret(
        s,
        [192, 124, 92],
        Vec2::new(x + 8., z + 12.4),
        y,
        [1.4, 29.],
    );
    // Haci Bayram's in here. He grew vegetables and he taught people. He sold the vegetables and he didn't charge for the rest.
    let t = [x + 20.5, z + 1.];
    s.block([222, 212, 192], [t[0], t[1], 9., 9.], y - 1., y + 6.4);
    s.light(
        SHADE,
        Vec3::new(t[0] + 4.56, y, t[1]),
        Vec2::X,
        [1.6, 3.4],
        true,
    );
    s.post(
        tone([222, 212, 192], 6),
        Vec2::from(t),
        &[(4., y + 6.3), (4., y + 8.4)],
        8,
    );
    s.dome_on(LEAD, t, y + 8.3, 4.1, 3.6);
}

/// Assos. Aristotle came for three years and looked at animals. I expect he'd have liked me. He thought flies came out of mud, so we'd have had a talk.
pub(super) fn assos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 150.];
    let edge = |x: f32| 92. + 5. * (0.05 * x).sin();
    let slope = |p: Vec2| {
        let d = p.y - edge(p.x);
        let hill = ease(104., 30., (p - Vec2::new(0., -44.)).length());
        LOW + 3. * ease(3., -5., d)
            + ease(0., -40., d) * (8. + 6. * slow(p, 0.03))
            + 34. * hill * ease(0., -26., d)
    };
    let t = Vec2::new(38., 42.);
    let high = |p: Vec2| {
        let d = (p - t).length().max(1.4 * (p.y - t.y));
        let g = slope(p);
        g + (slope(t).min(g) - 0.3 - g) * ease(22.5, 20., d)
    };
    ground(s, half, [126, 126], high, |p, _, steep| {
        let d = p.y - edge(p.x);
        mix(
            mix(
                mix([132, 142, 86], [182, 168, 116], 0.5 + 0.9 * slow(p, 0.04)),
                [162, 148, 128],
                ease(0.5, 1., steep),
            ),
            sea(d),
            ease(-2., 1.5, d),
        )
    });
    let c: Colour = if now {
        [176, 162, 142]
    } else {
        [206, 194, 172]
    };
    let o = Vec2::new(0., -44.);
    let y = high(o) + 0.6;
    s.block(tone(c, -10), [o.x, o.y, 36., 20.], y - 7., y + 0.4);
    s.block(tone(c, -4), [o.x, o.y, 33., 17.], y - 1., y + 1.);
    if now {
        // Six of them have been stood up again. From the sea it looks like a comb.
        legs(
            s,
            tone(c, 8),
            [o.x, o.y, 30., 14.],
            [13, 6],
            [y + 1., 0.55, 5.2],
            |k| match k {
                24..=29 => 1.,
                k if k % 3 == 0 => 0.1 + 0.3 * odd(k),
                _ => 0.,
            },
        );
        bits(s, c, 50, [o.x, o.y, 40., 26.], y + 0.4);
    } else {
        temple(s, c, [o.x, o.y, 30., 14.], [13, 6], [y + 1., 0.55, 5.2]);
    }
    // The wall goes all the way round and it's as high as a house. Somebody was worried.
    let n = 26;
    for i in 0..n {
        let at = |i: usize| {
            let a = TAU * i as f32 / n as f32;
            o + Vec2::new(88. * a.cos(), 62. * a.sin())
        };
        let (p, q) = (at(i), at(i + 1));
        if now && i % 9 == 4 {
            continue;
        }
        let g = high(p).min(high(q));
        let h = if now { 3. + 5. * odd(i) } else { 9. };
        walls(s, tone(c, -6), &[p, q], [g - 3., g + h], 8., &[0.]);
        if i % 4 == 1 {
            let h = if now { h + 2. } else { 14. };
            keep(s, tone(c, 2), [p.x, p.y, 7.], high(p) - 5., high(p) + h);
        }
    }
    let g = high(t);
    seats(s, tone(c, 4), t, [7., 21.], [g - 1.5, 9.], now);
    s.block(
        tone(c, -8),
        [t.x, t.y + 9., 20., 5.],
        g - 6.,
        g + if now { 1. } else { 5. },
    );
    for i in 0..if now { 26 } else { 16 } {
        let p = Vec2::new(-96. + 192. * odd(i + 3), -112. + 16. * odd(i + 60));
        if on(1.06 * p, half) {
            cottage(s, p, high(p), i);
        }
    }
    harbour(s, now, edge(-40.), c);
    big(s, Vec2::new(-24., -60.), high(Vec2::new(-24., -60.)), 17.);
    for i in 0..s.steps(150, 90, 24) {
        let p = Vec2::new(-130. + 260. * odd(i), -126. + 204. * odd(i + 300));
        if on(1.04 * p, half) && (p - o).length() > 30. && (p - t).length() > 27. {
            olive(s, p, high(p), 4. + 2.6 * odd(i), i);
        }
    }
    crowd(
        s,
        if now { 16 } else { 20 },
        [o.x + 22., o.y, 9., 20.],
        y - 0.6,
    );
}

/// A very small harbour with very old stone houses in it. They used to keep acorns in them. They do breakfast now.
fn harbour(s: &mut Site, now: bool, z: f32, c: Colour) {
    let y = LOW + 2.;
    for (a, b) in [
        (Vec2::new(-64., z - 2.), Vec2::new(-62., z + 22.)),
        (Vec2::new(-62., z + 22.), Vec2::new(-36., z + 26.)),
    ] {
        let m = 0.5 * (a + b);
        s.placed(m, (b - a).to_angle(), |s| {
            s.block(
                tone(c, -6),
                [0., 0., (b - a).length() + 4., 5.],
                LOW - 1.,
                y,
            );
        });
    }
    for i in 0..7 {
        let x = -66. + 11. * i as f32;
        let h = 6. + 2.6 * odd(i);
        s.block(
            tone(c, 5 * i as i32 - 12),
            [x, z - 9., 10.2, 8.],
            y - 3.,
            y + h,
        );
        s.ridged(
            tone(TILE, 3 * i as i32),
            [x, z - 9., 11., 9.],
            y + h - 0.1,
            1.9,
        );
        panes(
            s,
            SHADE,
            [Vec2::new(x - 4.6, z - 5.), Vec2::new(x + 4.6, z - 5.)],
            Vec2::Y,
            3,
            y + 1.4,
            [1., 1.8],
        );
    }
    for i in 0..if now { 7 } else { 4 } {
        let p = Vec2::new(-54. + 7. * i as f32, z + 9. + 5. * odd(i));
        canoe(s, p, 1.4 + 0.3 * odd(i), LOW + 0.1);
    }
}

/// Justinian's bridge. It took them ever so long, and it's ever so big, and then the river moved three kilometres to the right. It didn't even leave a note.
pub(super) fn bridge(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [215., 90.];
    let way = |z: f32| if now { 16. + 9. * (0.05 * z).sin() } else { 0. };
    let wide = if now { 7. } else { 82. };
    let high = |p: Vec2| {
        LOW + 2.6 - 2.3 * ease(wide + 9., wide, (p.x - way(p.y)).abs()) + 0.3 * slow(p, 0.05)
            - 0.3 * ease(wide + 9., wide, (p.x - way(p.y)).abs()) * slow(p, 0.05)
    };
    ground(s, half, [150, 80], high, |p, _, _| {
        let d = (p.x - way(p.y)).abs();
        mix(
            if now { [92, 132, 116] } else { [88, 142, 148] },
            mix([122, 152, 82], [176, 166, 102], 0.5 + 0.9 * slow(p, 0.045)),
            ease(wide + 1., wide + 4., d),
        )
    });
    let c: Colour = if now {
        [188, 178, 158]
    } else {
        [226, 218, 198]
    };
    let lo = LOW - 1.;
    let deck = LOW + 11.6;
    for i in 0..7 {
        let x = -86.4 + 28.8 * i as f32;
        span(
            s,
            tone(c, (i * 5) % 9 - 4),
            Vec2::new(x, 0.),
            [23., 5.8, 9.85],
            [lo, LOW + 1.4, deck - 1.],
        );
        // Most of these have the point on the wrong side. I told them. They said it was on purpose.
        let q = x - 14.4;
        s.polygon(
            tone(c, -8),
            &[
                Vec2::new(q - 2.9, 4.8),
                Vec2::new(q + 2.9, 4.8),
                Vec2::new(q, 9.6),
            ],
            lo,
            LOW + 7.4,
        );
        s.post(
            tone(c, -6),
            Vec2::new(q, -4.9),
            &[(2.9, lo), (2.9, LOW + 7.)],
            s.steps(12, 8, 6),
        );
    }
    s.block(tone(c, -4), [103.2, 0., 6., 9.85], lo, deck);
    for (k, a, b) in [(-1., 103.7, 182.), (1., 106., 182.)] {
        for i in 0..8 {
            let t = [i as f32 / 8., (i + 1) as f32 / 8.];
            let x = t.map(|t| k * (a + (b - a) * t));
            let m = 0.5 * (x[0] + x[1]);
            s.block(
                tone(c, (i * 7) % 9 - 5),
                [m, 0., (x[0] - x[1]).abs() + 0.1, 9.85],
                lo + 1.,
                deck + 0.1 - 5.6 * t[1],
            );
            if i % 3 == 1 {
                for v in [-Vec2::Y, Vec2::Y] {
                    s.light(
                        SHADE,
                        Vec3::new(m, LOW + 2.4, 4.98 * v.y),
                        v,
                        [3.6, 4.2],
                        true,
                    );
                }
            }
        }
    }
    for v in [-1., 1.] {
        for i in 0..13 {
            let x = -93. + 15.5 * i as f32;
            if now && odd(i + 50) < 0.5 {
                continue;
            }
            s.block(tone(c, 7), [x, 4.6 * v, 15.5, 0.6], deck - 0.4, deck + 1.1);
        }
    }
    // A little round room at the end, with nobody in. They think it might be for saying a prayer before you cross. I said one.
    let e = Vec2::new(194., -3.);
    let top = LOW + if now { 11. } else { 13.6 };
    s.arc(
        tone(c, -5),
        e,
        [6.2, 4.4],
        [0.5 * PI, 1.5 * PI],
        s.steps(14, 10, 6),
        [LOW, top],
    );
    if !now {
        s.dome_on(tone(TILE, 8), [e.x, e.y], top - 0.1, 6.3, 3.);
        let w = Vec2::new(-196., 0.);
        for k in [-1., 1.] {
            s.block(tone(c, 5), [w.x, 4.6 * k, 5., 3.2], LOW, LOW + 9.);
        }
        s.block(tone(c, 9), [w.x, 0., 5.4, 12.8], LOW + 7.8, LOW + 12.6);
        for i in 0..5 {
            canoe(
                s,
                Vec2::new(-60. + 29. * i as f32, 26. + 20. * odd(i)),
                1.5,
                LOW + 0.5,
            );
        }
    }
    big(s, Vec2::new(128., -52.), high(Vec2::new(128., -52.)), 19.);
    for i in 0..s.steps(120, 70, 20) {
        let p = Vec2::new(-190. + 380. * odd(i), -76. + 152. * odd(i + 200));
        if on(p, half) && p.y.abs() > 13. && (p.x - way(p.y)).abs() > wide + 9. {
            bush(s, p, high(p), 3. + 5. * odd(i), i);
        }
    }
    for i in 0..if now { 12 } else { 0 } {
        let p = Vec2::new(-66. + 9. * (i % 6) as f32, 34. + 12. * odd(i));
        beast(s, SHEEP, p, 2. * odd(i), high(p));
    }
    crowd(s, if now { 14 } else { 24 }, [0., 0., 150., 6.], deck);
}

/// Priene. It's on a slope so steep that the streets across are streets and the streets up are stairs. They drew it with a ruler first and then looked at the hill.
pub(super) fn priene(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 170.];
    let slope = |p: Vec2| {
        let cliff = ease(
            -70.,
            -104.,
            p.y + 7. * slow(p, 0.05) + 5. * (0.11 * p.x).sin(),
        );
        LOW + 3.
            + 17. * ease(120., -60., p.y)
            + 52. * cliff * ease(150., 90., p.x.abs())
            + 1.4 * slow(p, 0.06) * cliff
    };
    let t = Vec2::new(36., -38.);
    let foot = slope(Vec2::new(t.x, t.y + 6.));
    let high = |p: Vec2| {
        let d = (p - t).length().max(1.4 * (p.y - t.y));
        let g = slope(p);
        g + (foot.min(g) - 0.3 - g) * ease(29., 26., d)
    };
    ground(s, half, [136, 136], high, |p, y, steep| {
        let low = mix([142, 148, 92], [188, 172, 124], 0.5 + 0.9 * slow(p, 0.04));
        mix(
            mix(
                low,
                [92, 112, 72],
                ease(20., 27., y) * ease(0.5, 0.2, steep),
            ),
            mix([188, 174, 156], [156, 142, 128], 0.5 + 0.9 * slow(p, 0.09)),
            ease(0.5, 0.9, steep),
        )
    });
    let c: Colour = if now {
        [206, 200, 188]
    } else {
        [236, 230, 218]
    };
    let o = Vec2::new(-26., -6.);
    let y = high(Vec2::new(o.x, o.y - 14.)) + 0.6;
    s.block(tone(c, -14), [o.x, o.y, 56., 36.], y - 9., y);
    s.block(tone(c, -5), [o.x, o.y, 41., 23.], y - 1., y + 1.2);
    if now {
        // Five got put back up. They're three metres shorter than they should be, so they've been to the hairdresser.
        legs(
            s,
            c,
            [o.x, o.y, 36., 18.],
            [11, 6],
            [y + 1.2, 0.7, 9.4],
            |k| match k {
                14 | 16 | 18 | 20 | 22 => 1.,
                k if k % 2 == 0 => 0.06 + 0.16 * odd(k),
                _ => 0.,
            },
        );
        for i in 0..if s.near() { 46 } else { 0 } {
            let p = o + Vec2::new(50. * odd(i) - 25., 12.6 + 4.4 * odd(i + 70));
            s.placed(p, 3. * odd(i + 9), |s| {
                s.block(tone(c, -8), [0., 0., 1.7, 1.5], y - 1.5, y + 0.9);
            });
        }
    } else {
        temple(s, c, [o.x, o.y, 36., 18.], [11, 6], [y + 1.2, 0.7, 11.2]);
    }
    let g = foot;
    seats(s, tone(c, 2), t, [9., 27.], [g - 1., 10.], now);
    s.block(
        tone(c, -7),
        [t.x, t.y + 12., 24., 4.],
        g - 6.,
        g + if now { 2.6 } else { 5. },
    );
    // These are for important people. They've got arms and lion's feet. The chairs have, I mean.
    for i in 0..5 {
        let a = PI * (1.16 + 0.17 * i as f32);
        let p = t + 8. * Vec2::new(a.cos(), a.sin());
        s.block(tone(c, 12), [p.x, p.y, 0.9, 0.9], g - 1., g + 0.7);
        s.block(tone(c, 12), [p.x, p.y - 0.4, 0.9, 0.2], g, g + 1.4);
    }
    grid(s, c, now, &high);
    let q = Vec2::new(-92., -124.);
    big(s, q, high(q), 16.);
    for i in 0..s.steps(190, 110, 30) {
        let p = Vec2::new(-150. + 300. * odd(i), -146. + 290. * odd(i + 400));
        let town = p.x.abs() < 98. && p.y > -62. && p.y < 92.;
        if on(1.03 * p, half) && (!town || now && i % 3 == 0 && p.y > 24.) {
            let steep = (high(p) - high(p + 3. * Vec2::Y)).abs();
            if steep < 2.4 {
                pine(s, p, high(p), [1.9, 7. + 5. * odd(i)], i);
            }
        }
    }
    crowd(s, if now { 12 } else { 22 }, [o.x, o.y + 15., 46., 4.], y);
}

/// Everybody's house is the same size. That's fair. I still think the one by the theatre's better.
fn grid(s: &mut Site, c: Colour, now: bool, high: &impl Fn(Vec2) -> f32) {
    for i in 0..9 {
        for j in 0..6 {
            let k = 9 * j + i;
            let p = Vec2::new(-92. + 23. * i as f32, -44. + 25. * j as f32);
            let busy = p.x > -60. && p.x < 8. && p.y < 20. || p.x > 2. && p.x < 72. && p.y < -14.;
            if busy {
                continue;
            }
            let g = high(p);
            if (3..=5).contains(&i) && j == 3 {
                // The market. It's got a roof round it in case it rains on the fish.
                if i == 4 {
                    s.block(tone(c, -9), [p.x, p.y, 64., 19.], g - 6., g + 1.6);
                    let h = if now { 1.2 } else { 6. };
                    for m in 0..14 {
                        let x = p.x - 30. + 4.6 * m as f32;
                        s.post(
                            c,
                            Vec2::new(x, p.y - 5.),
                            &[(0.4, g + 1.5), (0.34, g + 1.6 + h)],
                            6,
                        );
                    }
                    if !now {
                        s.block(tone(TILE, 4), [p.x, p.y - 7., 64., 5.4], g + 7.5, g + 8.3);
                        s.block(tone(c, -4), [p.x, p.y - 9.4, 64., 0.8], g, g + 7.6);
                    }
                    crowd(
                        s,
                        if now { 4 } else { 22 },
                        [p.x, p.y + 4., 54., 8.],
                        g + 1.6,
                    );
                }
                continue;
            }
            for (u, v) in [(-4.7, -4.9), (4.7, -4.9), (-4.7, 4.9), (4.7, 4.9)] {
                let m = k * 4 + usize::from(u > 0.) + 2 * usize::from(v > 0.);
                let r = [p.x + u, p.y + v, 9., 9.4];
                let g = high(Vec2::new(r[0], r[1]));
                let ink = tone(c, (m as i32 * 7) % 17 - 14);
                if now {
                    if odd(m) < 0.66 {
                        s.broken(
                            ink,
                            [r[0], r[1] + 4.2, 9., 0.9],
                            g - 2.4,
                            2.9 + 1.4 * odd(m + 5),
                        );
                        s.broken(
                            ink,
                            [r[0] + 4.1, r[1], 0.9, 8.],
                            g - 2.4,
                            2.9 + 1.4 * odd(m + 8),
                        );
                    }
                } else {
                    let h = 4. + 1.6 * odd(m);
                    s.block(ink, r, g - 4., g + h);
                    s.block(
                        tone(TILE, (m as i32 * 5) % 15 - 7),
                        [r[0], r[1], 9.3, 9.7],
                        g + h - 0.1,
                        g + h + 0.7,
                    );
                    panes(
                        s,
                        SHADE,
                        [
                            Vec2::new(r[0] - 4., r[1] + 4.7),
                            Vec2::new(r[0] + 4., r[1] + 4.7),
                        ],
                        Vec2::Y,
                        2,
                        g + 1.,
                        [0.9, 1.6],
                    );
                }
            }
        }
    }
}
