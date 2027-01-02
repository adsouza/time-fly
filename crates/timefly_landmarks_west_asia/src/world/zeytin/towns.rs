//! Towns with something sticking up in the middle of them.
use super::*;

/// The Yivli Minaret. Yivli means it's got ribs. I've landed in a groove and you get a very nice nap.
pub(super) fn yivli(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [78., 72.];
    flat(s, half, 3.4, |p| {
        mix([206, 192, 166], [184, 172, 148], 0.5 + 0.9 * slow(p, 0.08))
    });
    let y = LOW + 3.4;
    let brick: Colour = if now { [186, 108, 78] } else { [196, 120, 88] };
    let p = Vec2::new(14., -4.);
    s.block([212, 196, 166], [p.x, p.y, 5.6, 5.6], y - 1., y + 6.5);
    s.block([226, 212, 184], [p.x, p.y, 6., 6.], y + 6.2, y + 6.8);
    s.post([206, 176, 142], p, &[(2.9, y + 6.7), (2.7, y + 9.6)], 8);
    let n = s.steps(8, 6, 5);
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let q = p + 1.72 * Vec2::new(a.cos(), a.sin());
        s.post(
            tone(brick, (i * 3) % 7 - 3),
            q,
            &[(0.86, y + 9.4), (0.8, y + 28.6)],
            n,
        );
        // It used to have blue tiles all the way up. People say there's a few left. I've found four.
        for k in 0..if s.near() { 12 } else { 0 } {
            if now && (k * 5 + i as usize) % 7 > 1 {
                continue;
            }
            let t = y + 10.4 + 1.5 * k as f32;
            s.post([42, 142, 156], q, &[(0.89, t), (0.89, t + 0.5)], n);
        }
    }
    s.post(brick, p, &[(1.7, y + 9.4), (1.7, y + 28.8)], 8);
    s.post(
        [222, 206, 178],
        p,
        &[(2.5, y + 28.4), (3.3, y + 29.8), (3.3, y + 30.9)],
        s.steps(12, 9, 6),
    );
    s.post(
        brick,
        p,
        &[(1.35, y + 30.8), (1.3, y + 34.)],
        s.steps(10, 8, 6),
    );
    s.post(
        LEAD,
        p,
        &[(1.6, y + 33.9), (0., y + 38.)],
        s.steps(10, 8, 6),
    );
    // Six domes, like eggs in a box. The pillars inside are from all over the place and none of them match.
    let m = [-10., 8.];
    s.block([206, 186, 152], [m[0], m[1], 30., 20.], y - 1., y + 7.2);
    for i in 0..6 {
        let q = [
            m[0] - 9.6 + 9.6 * (i % 3) as f32,
            m[1] - 4.8 + 9.6 * (i / 3) as f32,
        ];
        let c = tone(if now { TILE } else { [206, 120, 82] }, (i * 5) % 9 - 4);
        s.post(c, Vec2::from(q), &[(4.6, y + 7.1), (4.5, y + 8.2)], 8);
        s.dome_on(c, q, y + 8.1, 4.5, 3.4);
    }
    for (v, l) in [
        (Vec2::Y, 13.),
        (-Vec2::Y, 13.),
        (-Vec2::X, 8.),
        (Vec2::X, 8.),
    ] {
        let t = Vec2::new(-v.y, v.x);
        let o = Vec2::from(m) + if v.x == 0. { 10. } else { 15. } * v;
        arches(s, SHADE, [o - l * t, o + l * t], v, 5, y + 1.6, [1.5, 3.4]);
    }
    s.light(
        [96, 66, 48],
        Vec3::new(5.08, y, 6.),
        Vec2::X,
        [2.4, 4.4],
        true,
    );
    if now {
        // You can see water running under the floor, through a window. It's the Romans'. They left it on.
        s.block([122, 172, 186], [-10., 23.4, 12., 2.6], y - 0.4, y + 0.3);
    }
    for i in 0..34 {
        let a = TAU * i as f32 / 34.;
        let q = Vec2::new(
            (48. + 6. * odd(i)) * a.cos(),
            (44. + 6. * odd(i + 9)) * a.sin(),
        );
        if on(1.02 * q, half) && !(q.x > 20. && q.y.abs() < 20.) {
            cottage(s, q, y, i);
        }
    }
    for i in 0..16 {
        let q = Vec2::new(
            -34. + 70. * odd(i),
            -30. + 4. * odd(i + 5) + if i % 2 == 0 { 58. } else { 0. },
        );
        s.post([126, 102, 80], q, &[(0.3, y - 0.4), (0.22, y + 3.)], 5);
        s.post(
            tone(LEAF, (i as i32 * 7) % 19 - 9),
            q,
            &[(1.2, y + 2.4), (2.5, y + 4.2), (0., y + 6.4)],
            7,
        );
        if s.full() {
            for k in 0..5 {
                let a = 1.3 * k as f32;
                s.boulder(
                    [236, 142, 42],
                    q + 2. * Vec2::new(a.cos(), a.sin()),
                    y + 3.6,
                    0.28,
                );
            }
        }
    }
    crowd(s, if now { 44 } else { 24 }, [30., 4., 22., 34.], y);
}

/// Ayvalik. Everybody here made olive oil. It went up in smoke a bit, and that's what all the chimneys are.
pub(super) fn ayvalik(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 125.];
    let edge = |x: f32| 52. + 3. * (0.06 * x).sin();
    let high = |p: Vec2| {
        LOW + 2.6 * ease(1., -3., p.y - edge(p.x))
            + 15. * ease(10., -96., p.y)
            + 1.2 * slow(p, 0.04) * ease(-30., -80., p.y)
    };
    ground(s, half, [110, 106], high, |p, _, _| {
        mix(
            mix(
                [196, 182, 156],
                mix([156, 162, 102], [186, 172, 116], 0.5 + 0.9 * slow(p, 0.05)),
                ease(-50., -62., p.y),
            ),
            sea(p.y - edge(p.x)),
            ease(-1.5, 1., p.y - edge(p.x)),
        )
    });
    let y = LOW + 2.6;
    for i in 0..6 {
        let x = -84. + 33. * i as f32;
        let c = tone([216, 172, 142], 7 * (i % 3) - 8);
        let r = [x, 32., 28., 20.];
        s.block(c, r, y - 2., y + 8.4);
        for k in [-1., 1.] {
            s.ridged(
                tone(TILE, 3 * i - 6),
                [x, 32. + 5. * k, 29., 10.4],
                y + 8.3,
                2.8,
            );
        }
        for (v, m) in [(Vec2::Y, 42.), (-Vec2::Y, 22.)] {
            for f in 0..2 {
                let a = Vec2::new(x - 13., m);
                panes(
                    s,
                    [92, 112, 122],
                    [a, a + 26. * Vec2::X],
                    v,
                    6,
                    y + 1.4 + 3.6 * f as f32,
                    [1.4, 2.2],
                );
            }
        }
        // The chimneys are all a bit different. Some of them have had their hats taken off.
        let h =
            [27., 22., 31., 20., 25., 23.][i as usize] - if now && i % 2 == 1 { 7. } else { 0. };
        let q = Vec2::new(x + 9., 17.6);
        let b = tone([176, 92, 66], 5 * (i % 3) - 5);
        s.block(tone(b, -8), [q.x, q.y, 4., 4.], y - 1., y + 4.);
        s.post(b, q, &[(1.6, y + 3.9), (1., y + h)], 8);
        s.post(tone(b, 12), q, &[(1.3, y + h - 0.9), (1.4, y + h + 0.1)], 8);
        if !now && s.near() {
            for k in 0..3 {
                let p = q + (1.2 + 2.2 * k as f32) * Vec2::new(0.9, -0.3);
                s.boulder([196, 192, 188], p, y + 20. - 3. * k as f32 + 0. * h, 0.1);
            }
        }
        for k in 0..if s.near() { 9 } else { 0 } {
            let p = Vec2::new(
                x - 10. + 2.4 * k as f32,
                45. + 1.8 * odd(k + 6 * i as usize),
            );
            s.post(
                tone([172, 122, 78], 3 * k as i32 - 12),
                p,
                &[(0.5, y - 0.2), (0.66, y + 0.6), (0.5, y + 1.3)],
                7,
            );
        }
    }
    church(s, now, &high);
    for i in 0..56 {
        let p = Vec2::new(-112. + 18. * (i % 13) as f32, 3. - 15. * (i / 13) as f32);
        if on(1.04 * p, half) && !(p.x.abs() < 24. && p.y < -2. && p.y > -42.) {
            townhouse(s, p, high(p), i);
        }
    }
    for i in 0..s.steps(190, 110, 30) {
        let p = Vec2::new(-120. + 240. * odd(i), -62. - 50. * odd(i + 300));
        if on(1.03 * p, half) {
            olive(s, p, high(p), 4. + 2.6 * odd(i), i);
        }
    }
    for i in 0..8 {
        let p = Vec2::new(-74. + 21. * i as f32, 62. + 12. * odd(i));
        if on(p, half) {
            canoe(s, p, 1.2 + 0.7 * odd(i), LOW + 0.12);
        }
    }
    crowd(s, if now { 36 } else { 44 }, [0., 46., 170., 4.], y);
}

/// A thin house with a shop at the bottom. They're pink and blue and yellow, and they're all trying to be temples.
fn townhouse(s: &mut Site, p: Vec2, g: f32, i: usize) {
    let c = [
        [226, 186, 166],
        [206, 212, 216],
        [232, 212, 158],
        [216, 166, 142],
        [226, 218, 202],
    ][i * 3 % 5];
    let h = 7. + 1.8 * odd(i);
    s.block(c, [p.x, p.y, 13., 9.6], g - 3., g + h);
    s.ridged(
        tone(TILE, (i as i32 * 5) % 15 - 7),
        [p.x, p.y, 14., 10.8],
        g + h - 0.1,
        2.2,
    );
    for f in 0..2 {
        let a = Vec2::new(p.x - 5.8, p.y + 4.8);
        panes(
            s,
            [84, 106, 122],
            [a, a + 11.6 * Vec2::X],
            Vec2::Y,
            4,
            g + 1. + 3.2 * f as f32,
            [1., 1.9],
        );
    }
}

/// It was a church, and then everybody had to swap countries, so it's a mosque with a clock. It's still got a clock. It's the same time for everybody.
fn church(s: &mut Site, now: bool, high: &impl Fn(Vec2) -> f32) {
    let p = Vec2::new(0., -22.);
    let y = high(Vec2::new(0., -32.)) + 0.4;
    s.block([196, 176, 152], [p.x, p.y, 40., 28.], y - 7., y);
    let c: Colour = [226, 196, 166];
    s.block(c, [p.x, p.y, 27., 16.], y - 0.2, y + 9.6);
    s.ridged(TILE, [p.x, p.y, 28.4, 17.6], y + 9.5, 4.4);
    for v in [-Vec2::Y, Vec2::Y] {
        let o = p + 8. * v;
        arches(
            s,
            [246, 236, 220],
            [o - 12. * Vec2::X, o + 12. * Vec2::X],
            v,
            5,
            y + 2.6,
            [2., 4.4],
        );
        arches(
            s,
            [84, 106, 122],
            [o + 0.05 * v - 12. * Vec2::X, o + 0.05 * v + 12. * Vec2::X],
            v,
            5,
            y + 2.9,
            [1.3, 3.6],
        );
    }
    let t = Vec2::new(p.x - 15.6, p.y + 3.);
    s.block(tone(c, 6), [t.x, t.y, 4.6, 4.6], y - 1., y + 15.);
    for v in [Vec2::Y, -Vec2::X] {
        let q = t + 2.36 * v;
        s.light(
            [244, 242, 232],
            Vec3::new(q.x, y + 11., q.y),
            v,
            [2.2, 2.4],
            true,
        );
        let q = t + 2.42 * v;
        s.patch(
            SHADE,
            Vec3::new(q.x, y + 11.9, q.y),
            v,
            [-0.1, 0.1],
            [0., 1.],
        );
        s.patch(
            SHADE,
            Vec3::new(q.x, y + 11.9, q.y),
            v,
            [0., 0.7],
            [-0.1, 0.1],
        );
    }
    s.post(tone(c, -6), t, &[(2., y + 14.9), (2., y + 17.4)], 8);
    s.dome_on(tone(TILE, -6), [t.x, t.y], y + 17.3, 2.1, 1.8);
    if now {
        minaret(
            s,
            [232, 226, 214],
            Vec2::new(p.x + 16.4, p.y - 2.),
            y,
            [1.1, 21.],
        );
    }
}

/// Harput. They ran out of water when they were building the castle, and there was loads of milk. So it's a milk castle. I've licked it, and it's gone off.
pub(super) fn harput(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [175., 150.];
    let rock = [
        [22., -36.],
        [66., -52.],
        [112., -34.],
        [122., 12.],
        [96., 52.],
        [50., 50.],
        [20., 14.],
    ];
    let high = |p: Vec2| {
        let d = super::super::esnaf::inside(&rock, p) + 3. * slow(p, 0.09);
        LOW + 15. * ease(128., 20., p.x + 0.6 * p.y)
            + 2. * slow(p, 0.03)
            + 2.
            + 25. * ease(-13., 3., d)
            + 5. * ease(0., 34., d)
    };
    ground(s, half, [136, 118], high, |p, _, steep| {
        mix(
            mix([192, 172, 128], [152, 152, 98], 0.5 + 0.9 * slow(p, 0.035)),
            mix([176, 158, 134], [152, 134, 114], 0.5 + 0.9 * slow(p, 0.08)),
            ease(0.5, 1., steep),
        )
    });
    let c: Colour = if now {
        [188, 168, 138]
    } else {
        [212, 194, 162]
    };
    let at = [
        [30., -32.],
        [66., -44.],
        [104., -30.],
        [113., 11.],
        [92., 44.],
        [54., 43.],
        [28., 12.],
        [30., -32.],
    ]
    .map(Vec2::from);
    for (i, w) in at.windows(2).enumerate() {
        let g = high(w[0]).min(high(w[1]));
        let h = if now {
            [11., 6., 12., 5., 13., 10., 7.][i]
        } else {
            14.
        };
        walls(
            s,
            tone(c, 3 * i as i32 - 9),
            w,
            [g - 12., g + h],
            22.,
            &[0.],
        );
        let g = high(w[0]);
        let h = if now {
            [15., 9., 17., 8., 19., 12., 10.][i]
        } else {
            20.
        };
        keep(
            s,
            tone(c, 4 * (i as i32 % 3)),
            [w[0].x, w[0].y, 11.],
            g - 12.,
            g + h,
        );
    }
    let k = Vec2::new(70., -6.);
    keep(s, tone(c, 6), [k.x, k.y, 15.], high(k) - 3., high(k) + 24.);
    s.block(
        [176, 176, 180],
        [k.x, k.y, 0.5, 0.5],
        high(k) + 23.5,
        high(k) + 36.,
    );
    s.block(
        [202, 46, 46],
        [k.x + 3., k.y, 5.6, 0.2],
        high(k) + 31.6,
        high(k) + 35.8,
    );
    for i in 0..18 {
        let p = Vec2::new(40. + 62. * odd(i), -30. + 62. * odd(i + 30));
        if super::super::esnaf::inside(&rock, p) < 17. || (p - k).length() < 15. {
            continue;
        }
        let g = high(p);
        if now {
            s.broken(tone(c, -8), [p.x, p.y, 9., 1.2], g - 2., 3.4);
            s.broken(tone(c, -12), [p.x + 4., p.y + 4., 1.2, 7.], g - 2., 3.4);
        } else {
            s.block(
                tone(c, (i as i32 * 7) % 15 - 9),
                [p.x, p.y, 9., 8.],
                g - 3.,
                g + 4.4,
            );
        }
    }
    // It's full of churches and mosques and they're all very old. This one's for the Virgin Mary, and it's stuck to the rock like a swallow's nest.
    let q = Vec2::new(8., 34.);
    let g = high(q);
    s.block(tone(c, -4), [q.x, q.y, 20., 11.], g - 9., g + 7.);
    s.block(tone(c, -14), [q.x, q.y, 20.6, 11.6], g + 6.9, g + 7.7);
    arches(
        s,
        SHADE,
        [q + Vec2::new(-9., 5.5), q + Vec2::new(9., 5.5)],
        Vec2::Y,
        3,
        g + 2.,
        [1.1, 2.6],
    );
    leaning(s, now, high(Vec2::new(-74., -40.)) + 0.8);
    for i in 0..if now { 40 } else { 52 } {
        let p = Vec2::new(-132. + 140. * odd(i), -94. + 176. * odd(i + 80));
        if on(1.06 * p, half)
            && (p - Vec2::new(-74., -26.)).length() > 36.
            && (p - q).length() > 20.
            && p.x < 4.
        {
            if now {
                cottage(s, p, high(p), i);
            } else {
                let g = high(p);
                let h = 4. + 1.4 * odd(i);
                s.block(
                    tone([202, 176, 136], (i as i32 * 7) % 19 - 9),
                    [p.x, p.y, 10., 8.],
                    g - 3.,
                    g + h,
                );
                panes(
                    s,
                    SHADE,
                    [p + Vec2::new(-4., 4.), p + Vec2::new(4., 4.)],
                    Vec2::Y,
                    2,
                    g + 1.1,
                    [0.9, 1.6],
                );
            }
        }
    }
    for i in 0..if now { 90 } else { 40 } {
        let p = Vec2::new(-140. + 280. * odd(i + 2), -116. + 232. * odd(i + 500));
        if on(1.05 * p, half)
            && super::super::esnaf::inside(&rock, p) < -16.
            && (p - Vec2::new(-74., -30.)).length() > 32.
        {
            bush(s, p, high(p), 4. + 3. * odd(i), i);
        }
    }
    crowd(
        s,
        if now { 24 } else { 30 },
        [-74., -16., 46., 8.],
        high(Vec2::new(-74., -40.)) + 0.8,
    );
}

/// The Great Mosque. Its minaret's been leaning for eight hundred years. The one in Pisa gets all the postcards.
fn leaning(s: &mut Site, now: bool, y: f32) {
    let m = [-74., -36.];
    s.block([188, 176, 152], [m[0], m[1] + 6., 58., 50.], y - 10., y);
    let c: Colour = if now {
        [186, 168, 138]
    } else {
        [212, 192, 158]
    };
    for (r, h) in [
        ([m[0], m[1] - 13., 34., 15.], 8.),
        ([m[0] - 13., m[1] + 3., 8., 18.], 7.2),
        ([m[0] + 13., m[1] + 3., 8., 18.], 7.2),
        ([m[0], m[1] + 14., 34., 5.], 7.2),
    ] {
        s.block(c, r, y - 0.2, y + h);
        s.block(
            [142, 148, 122],
            [r[0], r[1], r[2] + 0.6, r[3] + 0.6],
            y + h - 0.1,
            y + h + 0.7,
        );
    }
    s.dome_on([156, 152, 138], [m[0], m[1] - 14.], y + 8.6, 4.2, 3.);
    let o = Vec2::new(m[0], m[1] + 16.5);
    arches(
        s,
        SHADE,
        [o - 15. * Vec2::X, o + 15. * Vec2::X],
        Vec2::Y,
        5,
        y + 1.2,
        [1.6, 3.6],
    );
    let p = Vec2::new(m[0] + 20.6, m[1] - 9.);
    let brick: Colour = [178, 106, 76];
    s.block(c, [p.x, p.y, 6.4, 6.4], y - 1., y + 5.);
    let n = s.steps(12, 9, 6);
    for i in 0..13 {
        let (a, b) = (1.7 * i as f32, 1.7 * (i + 1) as f32);
        let q = p + Vec2::new(0.12 * (a + 0.8), 0.);
        let r = 2.5 - 0.05 * i as f32;
        let ink = tone(brick, if i % 3 == 1 { 16 } else { (i * 3) % 5 - 2 });
        s.post(ink, q, &[(r, y + 4.9 + a), (r - 0.05, y + 5. + b)], n);
    }
    let q = p + Vec2::new(2.8, 0.);
    s.post(
        tone(brick, 18),
        q,
        &[(2.1, y + 26.8), (2.9, y + 27.8), (2.9, y + 28.8)],
        n,
    );
    let q = q + Vec2::new(0.3, 0.);
    s.post(brick, q, &[(1.5, y + 28.7), (1.4, y + 32.)], n);
    s.post(
        LEAD,
        q + Vec2::new(0.1, 0.),
        &[(1.6, y + 31.9), (0., y + 35.)],
        n,
    );
}

/// Niksar. It was a capital for a bit. There's a school up in the castle with a hole in the roof, so that the learning can get out.
pub(super) fn niksar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 130.];
    let high = |p: Vec2| {
        let d = (p / Vec2::new(1.55, 1.)).length() + 3.5 * slow(p, 0.06);
        LOW + 3. + 26. * ease(76., 42., d) + 1.4 * slow(p, 0.05) * ease(40., 60., d)
    };
    ground(s, half, [124, 108], high, |p, _, steep| {
        mix(
            mix([122, 148, 82], [168, 162, 106], 0.5 + 0.9 * slow(p, 0.045)),
            mix([132, 142, 92], [162, 148, 122], 0.5 + 0.9 * slow(p, 0.09)),
            ease(0.4, 0.9, steep),
        )
    });
    let c: Colour = if now {
        [176, 162, 138]
    } else {
        [206, 190, 160]
    };
    let n = 22;
    let at = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        Vec2::new(66. * a.cos(), 41. * a.sin())
    };
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        let g = high(p).min(high(q));
        let h = if now { 2.6 + 7. * odd(i + 3) } else { 10. };
        if !(now && i % 8 == 5) {
            walls(
                s,
                tone(c, 2 * (i as i32 % 5) - 5),
                &[p, q],
                [g - 8., g + h],
                10.,
                &[0.],
            );
        }
        if i % 4 == 2 {
            let h = if now { h + 3. } else { 15. };
            keep(s, tone(c, 4), [p.x, p.y, 8.], high(p) - 9., high(p) + h);
        }
    }
    school(s, now, high(Vec2::ZERO) + 0.6);
    let k = Vec2::new(44., -6.);
    keep(s, tone(c, 7), [k.x, k.y, 11.], high(k) - 2., high(k) + 19.);
    s.block(
        [176, 176, 180],
        [k.x, k.y, 0.4, 0.4],
        high(k) + 18.5,
        high(k) + 29.,
    );
    let flag: Colour = if now { [202, 46, 46] } else { [62, 122, 92] };
    s.block(
        flag,
        [k.x + 2.6, k.y, 4.8, 0.2],
        high(k) + 25.4,
        high(k) + 28.8,
    );
    // Somebody buried nearly nineteen thousand coins up here and then couldn't remember where. They must've been so cross.
    if s.near() {
        let p = Vec2::new(-34., 18.);
        let g = high(p);
        for i in 0..34 {
            let q = p + 1.7 * odd(i) * Vec2::new((2.4 * i as f32).cos(), (2.4 * i as f32).sin());
            s.block(
                [226, 196, 112],
                [q.x, q.y, 0.34, 0.34],
                g - 0.2,
                g + 0.2 + 0.5 * odd(i + 9),
            );
        }
    }
    for i in 0..if now { 110 } else { 46 } {
        let a = 2.39996 * i as f32;
        let r = 1.22 + 0.6 * odd(i);
        let p = Vec2::new(70. * r * a.cos(), 62. * r * a.sin());
        if on(1.05 * p, half) && (high(p) - high(p + 5. * Vec2::Y)).abs() < 3.4 {
            cottage(s, p, high(p), i);
        }
    }
    for i in 0..s.steps(130, 80, 20) {
        let p = Vec2::new(-132. + 264. * odd(i + 1), -112. + 224. * odd(i + 600));
        let d = (p / Vec2::new(1.55, 1.)).length();
        if on(1.03 * p, half) && d > 47. {
            pine(s, p, high(p), [2.1, 6. + 5. * odd(i)], i);
        }
    }
    crowd(
        s,
        if now { 16 } else { 30 },
        [-2., 21., 54., 8.],
        high(Vec2::new(0., 21.)) + 0.1,
    );
}

/// The school. It was for doctors. It's the first one anybody here built, so they didn't have anybody to ask.
fn school(s: &mut Site, now: bool, y: f32) {
    let c: Colour = if now {
        [186, 170, 144]
    } else {
        [216, 200, 172]
    };
    s.block(tone(c, -10), [0., -4., 38., 33.], y - 4., y);
    let h = if now { 5.4 } else { 7.6 };
    for (i, r) in [
        [-12.5, -4., 9., 29.],
        [12.5, -4., 9., 29.],
        [0., -15., 16.2, 7.],
        [0., 7.6, 16.2, 5.8],
    ]
    .into_iter()
    .enumerate()
    {
        s.block(tone(c, 3 * i as i32 - 5), r, y - 0.2, y + h);
    }
    for k in 0..4 {
        for v in [-1., 1.] {
            let z = -14. + 6.8 * k as f32;
            s.light(
                SHADE,
                Vec3::new(8. * v, y + 0.1, z),
                -v * Vec2::X,
                [1.6, 3.],
                true,
            );
        }
    }
    s.light(SHADE, Vec3::new(0., y, 10.56), Vec2::Y, [3., 5.], true);
    s.light(SHADE, Vec3::new(0., y, -11.44), Vec2::Y, [5.6, 4.8], true);
    if now {
        for (i, v) in [-1., 1.].into_iter().enumerate() {
            s.broken(
                tone(c, -6),
                [12.5 * v, 8., 8.8, 1.4],
                y + h - 0.2,
                1.6 + 0.4 * i as f32,
            );
            s.broken(tone(c, -9), [12.5 * v, -17., 8.8, 1.4], y + h - 0.2, 1.8);
        }
        return;
    }
    // The dome's got a hole in the top. When it rains they all do swimming.
    let n = s.steps(20, 14, 8);
    for (i, (r, t)) in [(8.4, 5.9), (7., 4.6), (5.6, 3.6)].into_iter().enumerate() {
        let lo = y + h - 0.2 + 1.5 * i as f32;
        s.arc(
            tone(c, 4 * i as i32),
            Vec2::new(0., -3.5),
            [r + 1., t],
            [0., TAU],
            n,
            [lo, lo + 1.7],
        );
    }
}
