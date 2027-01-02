//! Kings, and drums, and a hut that gets a new hat every seven years.
use super::*;

const CLAY: Colour = [186, 126, 86];

/// A big round house with a hat right down to its knees.
fn great(s: &mut Site, p: Vec2, lo: f32, r: f32, h: f32) {
    s.post(CLAY, p, &[(r, lo - 0.6), (r, lo + 2.2)], s.steps(20, 14, 9));
    let n = s.steps(24, 16, 10);
    for i in 0..4 {
        let (a, b) = (i as f32 / 4., (i + 1) as f32 / 4.);
        let wide = |t: f32| 1.5 * r * (1. - t).powf(0.86);
        let y = |t: f32| lo + 1. + (h - 1.) * t;
        s.post(
            tone(THATCH, -4 + 5 * (i % 2)),
            p,
            &[
                (wide(a) + if i > 0 { 0.16 } else { 0. }, y(a)),
                (wide(b), y(b)),
            ],
            n,
        );
    }
    s.post(OAK, p, &[(0.22, lo + h - 0.7), (0.1, lo + h + 0.9)], 6);
}

/// A drum. You hit it with your hands, and it's a goat.
fn drum(s: &mut Site, p: Vec2, lo: f32) {
    let c = [152, 96, 62];
    s.post(
        c,
        p,
        &[(0.16, lo - 0.1), (0.13, lo + 0.3), (0.24, lo + 0.62)],
        9,
    );
    s.post(
        [236, 222, 192],
        p,
        &[(0.25, lo + 0.6), (0.24, lo + 0.68)],
        9,
    );
}

/// Baro. Once a year everybody's allowed in the pond, all at the same time. The fish have been told about it. They still
/// don't like it.
pub(super) fn baro(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let pond = |p: Vec2| {
        let q = p - Vec2::new(16., 62.);
        (q / Vec2::new(1.7, 1.)).length() - 48. + 6. * slow(p, 0.035)
    };
    let high = move |p: Vec2| {
        LOW + 2.2 * ease(0., 20., pond(p)) + 0.5 * slow(p, 0.05) * ease(14., 30., pond(p))
    };
    ground(s, half, [110, 98], high, |p, _, _| {
        let d = pond(p);
        if d < 0. {
            return mix([132, 126, 92], [92, 116, 102], ease(0., -30., d));
        }
        if d < 9. {
            return [152, 112, 82];
        }
        if (p - Vec2::new(-10., -44.)).length() < 30. {
            return [212, 142, 96];
        }
        mix([142, 142, 76], [186, 132, 86], 0.5 + 0.8 * slow(p, 0.04))
    });
    // Everybody's in up to their knees, with a net like a big sieve.
    let mut wet = Vec::new();
    for i in 0..64 {
        let v = Vec2::from_angle(2.4 * i as f32) * (40. * odd(i + 2).sqrt());
        let p = Vec2::new(16., 62.) + v * Vec2::new(1.6, 0.92);
        wet.push((p.x, p.y));
        if s.near() && i % 2 == 0 {
            let q = p + Vec2::new(0.9, 0.3);
            s.post(
                [206, 186, 142],
                q,
                &[(0.62, LOW - 0.1), (0.4, LOW + 0.3), (0.1, LOW + 0.75)],
                8,
            );
        }
    }
    folk(s, &wet, LOW - 0.5);
    let y = high(Vec2::new(0., -2.));
    let mut dry: Vec<_> = (0..40)
        .map(|i| {
            let v = Vec2::from_angle(PI + PI * i as f32 / 39.) * (60. + 3. * odd(i));
            (16. + 1.66 * v.x, 62. + v.y)
        })
        .filter(|&(x, z)| pond(Vec2::new(x, z)) > 7.)
        .collect();
    for i in 0..5 {
        let p = Vec2::new(-3.2 + 1.6 * i as f32, -3.);
        drum(s, p, y);
        dry.push((p.x, p.y - 0.6));
    }
    folk(s, &dry, y);
    // The big trees in the way. They've got roots like curtains and nobody cuts them, because somebody's in there.
    for i in 0..9 {
        let p = Vec2::new(-112. + 25. * i as f32, -16. - 9. * odd(i));
        if p.x.abs() < 14. {
            continue;
        }
        kapok(s, p, high(p), if i == 2 { 32. } else { 22. + 7. * odd(i) });
    }
    for i in 0..38 {
        let (k, n) = (i / 19, (i % 19) as f32);
        let wide = if k == 0 {
            Vec2::new(40., 26.)
        } else {
            Vec2::new(72., 42.)
        };
        let p = Vec2::new(-10., -62.) + Vec2::from_angle(0.3307 * n + 0.2 * k as f32) * wide;
        if p.y > -34. || (p / Vec2::from(half)).length() > 0.76 {
            continue;
        }
        let lo = high(p);
        if now && i % 3 == 1 {
            s.placed(p, 0.4 * odd(i), |s| {
                s.block([206, 156, 116], [0., 0., 8., 6.], lo - 0.6, lo + 2.8);
                s.taper(TIN, [0., 0., 9.2, 7.2], lo + 2.7, lo + 4.2, [5., 0.3]);
                s.block(DARK, [0., 3.03, 1., 0.1], lo, lo + 2.1);
            });
        } else {
            hut(s, p, lo, 2.7 + 0.6 * odd(i));
        }
    }
    wood(s, half, 90, 7., high, |p| {
        pond(p) < 14. || (p.y < -6. && p.x.abs() < 100.) || slow(p, 0.03) > 0.4
    });
}

/// A kapok tree. It's the sort you could lose your mum in.
fn kapok(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let bark: Colour = [172, 156, 136];
    s.post(
        bark,
        p,
        &[
            (0.09 * h, lo - 0.5),
            (0.05 * h, lo + 0.18 * h),
            (0.03 * h, lo + 0.75 * h),
        ],
        8,
    );
    for i in 0..s.steps(5, 5, 0) {
        let v = Vec2::from_angle(1.257 * i as f32) * 0.13 * h;
        s.beam(
            bark,
            Vec3::new(p.x + v.x, lo - 0.1, p.y + v.y),
            Vec3::new(p.x, lo + 0.2 * h, p.y),
            0.03 * h,
        );
    }
    for (i, (r, y)) in [(0.34, 0.62), (0.28, 0.76)].into_iter().enumerate() {
        s.post(
            tone([92, 132, 66], 9 * i as i32),
            p,
            &[
                (0.4 * r * h, lo + y * h),
                (r * h, lo + (y + 0.08) * h),
                (0.7 * r * h, lo + (y + 0.18) * h),
                (0., lo + (y + 0.24) * h),
            ],
            s.steps(11, 9, 7),
        );
    }
}

/// Niani. This was the middle of an empire, and the King went on his holidays with so much gold that he broke the
/// shops.
pub(super) fn niani(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 200.];
    let high = |p: Vec2| {
        let q = p - Vec2::new(-20., -96.);
        let hill = 42. * ease(96., 12., (q / Vec2::new(1.3, 0.8)).length());
        LOW + 0.5 + hill + (0.5 + 0.04 * hill) * slow(p, 0.05)
    };
    ground(s, half, [124, 108], high, |p, _, steep| {
        if steep > 0.55 {
            return mix([152, 106, 78], [126, 112, 72], 0.5 + 0.8 * slow(p, 0.06));
        }
        if !now && (p - Vec2::new(0., 52.)).length() < 70. {
            return [202, 146, 102];
        }
        mix([176, 132, 88], [152, 146, 82], 0.5 + 0.8 * slow(p, 0.03))
    });
    // There's a wall on the hill, for if somebody came. Somebody did.
    for i in 0..s.steps(40, 26, 14) {
        let a = TAU * i as f32 / s.steps(40, 26, 14) as f32;
        let p = Vec2::new(-20., -96.) + Vec2::from_angle(a) * Vec2::new(70., 43.);
        if now && odd(i) < 0.4 {
            continue;
        }
        let h = if now { 0.9 } else { 2.2 };
        let y = high(p);
        s.placed(p, a - 0.5 * PI, |s| {
            s.block([136, 106, 86], [0., 0., 8.6, 1.4], y - 2., y + h);
        });
    }
    if now {
        // The King's well. It's still got water in it. And that's his tree, and it never grew, because he told it not to.
        let p = Vec2::new(16., 40.);
        let y = high(p);
        s.post([152, 132, 112], p, &[(1.6, y - 0.4), (1.5, y + 0.8)], 12);
        s.post(DARK, p, &[(1.1, y + 0.7), (1.1, y + 0.84)], 12);
        let q = Vec2::new(-14., 46.);
        bush(s, q, high(q), 2.6, 1);
        for i in 0..s.steps(14, 14, 7) {
            let v = q + 3.4 * Vec2::from_angle(TAU * i as f32 / s.steps(14, 14, 7) as f32);
            s.boulder([142, 112, 92], v, high(v) - 0.3, 0.55);
        }
        for i in 0..s.steps(9, 9, 5) {
            let p = Vec2::new(44. + 9. * (i % 3) as f32, 30. + 9. * (i / 3) as f32);
            let y = high(p);
            s.broken([172, 122, 88], [p.x, p.y, 7., 0.8], y - 0.5, 1.2);
            s.broken([172, 122, 88], [p.x - 3.4, p.y + 3., 0.8, 6.], y - 0.5, 1.1);
        }
        folk(
            s,
            &[(12., 44.), (-10., 51.), (-9., 52.)],
            high(Vec2::new(0., 48.)),
        );
        for i in 0..5 {
            let p = Vec2::new(-90. + 9. * i as f32, 70. + 12. * odd(i));
            cow(s, p, 6. * odd(i), high(p), i);
        }
    } else {
        palace(s, Vec2::new(0., 48.), high(Vec2::new(0., 48.)));
        for i in 0..54 {
            let a = 2.4 * i as f32;
            let p = Vec2::new(0., 56.)
                + Vec2::from_angle(a) * (42. + 84. * odd(i)) * Vec2::new(1.2, 0.8);
            if high(p) > LOW + 4. || (p / Vec2::from(half)).length() > 0.74 {
                continue;
            }
            hut(s, p, high(p), 2.8 + 0.7 * odd(i));
        }
    }
    wood(s, half, 120, 9., high, |p| {
        p.distance(Vec2::new(0., 52.)) < if now { 62. } else { 118. } || slow(p, 0.03) > 0.4
    });
}

/// The King's house, with a wall round, and a place to sit under a big umbrella with a gold bird on.
fn palace(s: &mut Site, p: Vec2, y: f32) {
    let c: Colour = [196, 136, 94];
    s.placed(p, 0., |s| {
        for side in [-1., 1.] {
            s.block(c, [side * 24., 0., 1.2, 40.], y - 0.8, y + 3.6);
        }
        s.block(c, [0., -20., 49.2, 1.2], y - 0.8, y + 3.6);
        for x in [-14.5, 14.5] {
            s.block(c, [x, 20., 20.2, 1.2], y - 0.8, y + 3.6);
        }
        for x in [-4.4, 4.4] {
            s.taper(tone(c, 6), [x, 20., 3., 2.6], y - 0.8, y + 6.4, [1.4, 1.4]);
        }
        s.block(tone(c, 4), [0., -10., 17., 11.], y - 0.6, y + 5.2);
        let top: [Vec2; 2] = [Vec2::new(-8.4, -4.6), Vec2::new(8.4, -4.6)];
        s.merlons(tone(c, 8), top, y + 5.1, 1.7, [0.9, 0.9, 0.7]);
        s.post(
            tone(c, 10),
            Vec2::new(0., -10.),
            &[(4., y + 5.1), (3.2, y + 7.2), (0., y + 8.8)],
            14,
        );
        s.block(DARK, [0., -4.47, 1.8, 0.1], y, y + 2.8);
        // Three steps with silk on, and you're not allowed to sneeze.
        for i in 0..3 {
            let i = i as f32;
            s.block(
                [196, 72, 62],
                [0., 2., 6. - 1.4 * i, 5. - 1.3 * i],
                y - 0.2,
                y + 0.62 + 0.4 * i,
            );
        }
        s.post(OAK, Vec2::new(0., 1.), &[(0.1, y + 1.), (0.08, y + 5.)], 6);
        s.post(
            [226, 172, 72],
            Vec2::new(0., 1.),
            &[(2.7, y + 4.3), (1.6, y + 5.1), (0., y + 5.5)],
            12,
        );
        folk(s, &[(0., 2.4)], y + 1.42);
        let mut all: Vec<_> = (0..12)
            .map(|i| (if i % 2 == 0 { -5. } else { 5. }, 3. + 1.1 * i as f32))
            .collect();
        all.extend([(0., 9.), (-15., 0.), (15., -2.), (16., 6.)]);
        folk(s, &all, y);
        for (x, z) in [(-16., -12.), (16., -12.), (-16., 10.), (16., 12.)] {
            hut(s, Vec2::new(x, z), y, 3.);
        }
    });
}

/// The hut at Fougoumba. If you were going to be King you had to stay in here for a week with nine hats on, and every
/// morning somebody came and took one off.
pub(super) fn fougoumba(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [70., 64.];
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.06) * ease(20., 32., p.length());
    ground(s, half, [56, 52], high, |p, _, _| {
        if p.length() < 18. {
            return [206, 172, 132];
        }
        mix([132, 146, 82], [172, 142, 96], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 0.5;
    let n = s.steps(28, 28, 14);
    for i in 0..n {
        // White pebbles, so you know where to take your shoes off.
        let v = 11.4 * Vec2::from_angle(TAU * i as f32 / n as f32);
        if v.y > 10.6 {
            continue;
        }
        s.boulder([228, 222, 208], v, y - 0.2, 0.42);
    }
    great(s, Vec2::ZERO, y, 5.4, 10.4);
    // Three doors, one each for three places, so nobody had an argument about who went in first.
    for a in [0.5 * PI, 0.5 * PI - 2.1, 0.5 * PI + 2.1] {
        let v = Vec2::from_angle(a);
        s.placed(v * 5.46, a - 0.5 * PI, |s| {
            s.block([226, 206, 172], [0., 0.9, 2.2, 2.2], y - 0.2, y + 2.2);
            s.block(DARK, [0., 2.03, 1.2, 0.1], y, y + 1.9);
            s.block(THATCH, [0., 1.2, 3., 3.4], y + 2.15, y + 2.6);
        });
    }
    let porch = Vec2::new(-19., 15.);
    great(s, porch, high(porch), 2.9, 5.6);
    // The big drum. When it goes, everybody in the mountains knows.
    let p = Vec2::new(9.6, 13.4);
    s.post([142, 92, 62], p, &[(0.5, y - 0.1), (0.9, y + 0.9)], 12);
    s.post([236, 222, 192], p, &[(0.92, y + 0.86), (0.9, y + 0.98)], 12);
    if now {
        s.placed(Vec2::new(28., -16.), -0.4, |s| {
            let y = high(Vec2::new(28., -16.));
            s.block([236, 232, 220], [0., 0., 15., 13.], y - 0.8, y + 4.6);
            s.taper(TIN, [0., 0., 16., 14.], y + 4.5, y + 6.2, [9., 0.4]);
            s.block([236, 232, 220], [-9., 5., 2.6, 2.6], y - 0.8, y + 9.4);
            s.post(
                [92, 142, 112],
                Vec2::new(-9., 5.),
                &[(1.5, y + 9.3), (1.2, y + 10.2), (0., y + 11.)],
                10,
            );
            for i in 0..5 {
                let x = -5.6 + 2.8 * i as f32;
                s.block([92, 122, 112], [x, 6.53, 1., 0.1], y + 1., y + 3.2);
            }
        });
        folk(s, &[(3., 13.), (1., 14.), (-4., 15.)], y);
    } else {
        // That's him. You can hardly see him under all the hats.
        s.figure(WHITE, Vec2::new(0., 10.), y, 1.75);
        s.post(
            WHITE,
            Vec2::new(0., 10.),
            &[(0.42, y + 1.62), (0.5, y + 1.9), (0.3, y + 2.3)],
            9,
        );
        let all: Vec<_> = (0..18)
            .map(|i| {
                let v = Vec2::from_angle(0.5 + 0.126 * i as f32) * (16. + 2. * odd(i));
                (v.x, v.y)
            })
            .collect();
        folk(s, &all, y);
        great(s, Vec2::new(28., -16.), high(Vec2::new(28., -16.)), 5., 8.4);
    }
    for i in 0..9 {
        let p = Vec2::from_angle(2.7 + 0.42 * i as f32) * Vec2::new(44., 39.);
        if p.distance(Vec2::new(28., -16.)) < 15. {
            continue;
        }
        great(s, p, high(p), 3., 5.4);
    }
    for i in 0..s.steps(16, 14, 8) {
        let p = Vec2::from_angle(0.39 * i as f32 + 0.2) * Vec2::new(53., 49.);
        bush(
            s,
            p,
            high(p),
            if i == 0 { 13. } else { 6. + 4. * odd(i) },
            i,
        );
    }
}

/// A Bassari village. It's up on the top so they can see who's coming. And the masks aren't people. I asked, and they
/// said no, they aren't.
pub(super) fn bassari(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 110.];
    let high = |p: Vec2| {
        let q = (p / Vec2::new(1.35, 1.)).length();
        LOW + 17. * ease(84., 36., q) + (0.5 + 1.2 * ease(36., 60., q)) * slow(p, 0.05)
    };
    ground(s, half, [104, 88], high, |p, _, steep| {
        if steep > 0.5 {
            return mix([142, 112, 86], [122, 126, 72], 0.5 + 0.8 * slow(p, 0.07));
        }
        if (p / Vec2::new(1.35, 1.)).length() < 15. {
            return [202, 152, 106];
        }
        mix([146, 146, 78], [172, 142, 92], 0.5 + 0.8 * slow(p, 0.05))
    });
    let stone: Colour = [142, 112, 92];
    for i in 0..26 {
        // All in rows, and all nearly touching, so you can pass the salt.
        let (row, k) = (i / 13, i % 13);
        let x = -36. + 6. * k as f32;
        let p = Vec2::new(
            x,
            if row == 0 { -17. } else { 17. } + 1.6 * slow(Vec2::new(x, 9.), 0.2),
        );
        let y = high(p);
        let r = 2.2 + 0.3 * odd(i);
        s.post(
            tone(stone, (i % 3) as i32 * 7 - 7),
            p,
            &[(r, y - 1.4), (0.96 * r, y + 1.9)],
            s.steps(12, 10, 7),
        );
        let roof = if now && i % 7 == 3 {
            [186, 166, 132]
        } else {
            THATCH
        };
        s.post(
            roof,
            p,
            &[(1.42 * r, y + 1.5), (0.6 * r, y + 3.3), (0., y + 4.7)],
            s.steps(12, 10, 7),
        );
        if s.near() {
            let way = if row == 0 { 1. } else { -1. };
            s.block(DARK, [p.x, p.y + way * r, 0.8, 0.2], y - 0.2, y + 1.5);
        }
    }
    let y = high(Vec2::ZERO);
    // The masks: a round face like a sun, and the rest is leaves.
    for i in 0..6 {
        let p = Vec2::new(-7. + 2.8 * i as f32, 1.5 * (i % 2) as f32);
        if !s.near() {
            break;
        }
        s.post(
            [106, 132, 66],
            p,
            &[(0.5, y), (0.34, y + 1.), (0.26, y + 1.5)],
            8,
        );
        let sun: Vec<Vec2> = (0..12)
            .map(|k| 0.56 * Vec2::from_angle(TAU * k as f32 / 12.))
            .collect();
        s.crest(
            [186, 92, 56],
            Vec3::new(p.x, y + 1.75, p.y + 0.2),
            Vec2::Y,
            &sun,
            0.1,
        );
        s.block(
            [236, 226, 202],
            [p.x, p.y + 0.3, 0.2, 0.08],
            y + 1.5,
            y + 2.,
        );
    }
    let round: Vec<_> = (0..16)
        .map(|i| (-12. + 1.6 * i as f32, 7. + 1.4 * odd(i)))
        .collect();
    folk(s, &round, y);
    wood(s, half, 130, 8., high, |p| {
        (p / Vec2::new(1.35, 1.)).length() < 30. || slow(p, 0.03) > 0.5
    });
    for (i, a) in [0.3_f32, 2.9, 4.4].into_iter().enumerate() {
        let p = Vec2::from_angle(a) * Vec2::new(44., 31.);
        bush(s, p, high(p), 9. + 2. * i as f32, i);
    }
    if !now {
        let p = Vec2::new(4., -6.);
        s.post([72, 62, 58], p, &[(1.1, y - 0.2), (0.9, y + 0.2)], 9);
        s.post([232, 142, 52], p, &[(0.5, y + 0.1), (0., y + 1.2)], 7);
    }
    for i in 0..4 {
        bird(
            s,
            [62, 58, 56],
            Vec2::new(-20. + 9. * i as f32, 20.),
            odd(i),
            y + 6. + odd(i),
            0.,
        );
    }
}
