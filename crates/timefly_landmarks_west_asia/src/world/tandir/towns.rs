//! Houses, mostly, and a clock, and a school made of concrete and trees.
use super::*;

/// Beypazari. The top room's a hat on a hat. You put your best things in it, and if there's a fire it's the last to go.
pub(super) fn beypazari(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [72., 62.];
    let high = |p: Vec2| LOW + 1.2 + 12. * ease(18., -56., p.y) + 0.3 * slow(p, 0.06);
    let street = |p: Vec2| {
        (p.y - 15.)
            .abs()
            .min((p.x + 24.).abs() + if p.y > 15. { 40. } else { 0. })
    };
    ground(s, half, [124, 106], high, |p, _, _| {
        if street(p) < 3.4 {
            return mix([188, 178, 164], [170, 160, 146], 0.5 + 0.9 * slow(p, 0.2));
        }
        mix([126, 142, 86], [168, 150, 110], 0.5 + 0.9 * slow(p, 0.06))
    });
    let plaster: Colour = if now {
        [240, 236, 224]
    } else {
        [222, 208, 184]
    };
    let konak = |i: usize, hat: bool| Konak {
        wall: tone(plaster, (i as i32 * 7) % 15 - 9),
        wood: tone([116, 82, 58], (i as i32 * 5) % 17 - 8),
        roof: tone(TILE, (i as i32 * 7) % 21 - 10),
        hat,
        flat: false,
    };
    let p = Vec2::new(0., 3.);
    konak(1, true).put(s, p, 0., high(Vec2::new(0., 9.)), [14., 12.]);
    for i in 0..18 {
        let (row, col) = (i / 6, i % 6);
        let q = Vec2::new(
            -58. + 20.5 * col as f32 + 4. * odd(i),
            [3.4, -17., -37.][row] + 2. * odd(i + 8),
        );
        if (row == 0 && (col == 2 || col == 3))
            || (q.x + 24.).abs() < 9.
            || !on(1.12 * (q.abs() + 5.), half)
        {
            continue;
        }
        let g = high(q + Vec2::Y * 5.);
        konak(i, i % 3 == 0).put(s, q, 0., g, [10. + 2. * odd(i + 2), 9.5]);
    }
    for i in 0..5 {
        let q = Vec2::new(-42. + 21. * i as f32, 29. + 1.5 * odd(i));
        konak(i + 30, i == 1).put(s, q, PI, high(q - Vec2::Y * 5.), [11., 9.5]);
    }
    for i in 0..s.steps(46, 30, 12) {
        let q = Vec2::new(-64. + 128. * odd(i), -54. + 108. * odd(i + 80));
        let row = [3.4, -17., -37., 29.].iter().any(|z| (q.y - z).abs() < 8.2);
        if on(1.08 * q, half) && street(q) > 6. && !row {
            bush(s, q, high(q), 3. + 2.4 * odd(i), i);
        }
    }
    // Carrots. They've got so many carrots here that there's a statue of one. It's a bit much, and I like it.
    for i in 0..if now { 4 } else { 3 } {
        let x = -8. + 8. * i as f32;
        let g = high(Vec2::new(x, 19.5));
        s.block([146, 108, 74], [x, 19.5, 3., 1.6], g - 0.3, g + 0.9);
        for k in 0..if s.near() { 6 } else { 0 } {
            s.block(
                [236, 132, 52],
                [x - 1.2 + 0.46 * k as f32, 19.5, 0.2, 1.1],
                g + 0.85,
                g + 1.08,
            );
        }
    }
    let q = Vec2::new(-8., -46.);
    big(s, q, high(q), 17.);
    crowd(s, if now { 26 } else { 18 }, [2., 15., 70., 4.], LOW + 1.5);
}

/// The clock in Izmir. It's got four little fountains round its feet and a crowd of pigeons, and they all know when lunch is.
pub(super) fn clock(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [60., 60.];
    flat(s, half, 1.2, |p| {
        let r = p.length();
        let ring = ((r / 7.) as i32) % 2 == 0;
        tone([204, 194, 180], if ring && r < 43. { 9 } else { -6 })
    });
    let y = LOW + 1.2;
    let (marble, pink): (Colour, Colour) = ([238, 234, 224], [196, 132, 116]);
    for k in 0..4 {
        let r = 7.2 - 0.6 * k as f32;
        s.post(
            tone(marble, -4 * (k % 2)),
            Vec2::ZERO,
            &[(r, y - 0.5), (r, y + 0.35 * (k + 1) as f32)],
            8,
        );
    }
    let b = y + 1.4;
    s.block(marble, [0., 0., 4.6, 4.6], b - 0.2, b + 7.2);
    for k in 0..4 {
        let v = Vec2::from_angle(0.5 * PI * k as f32);
        let q = 2.3 * v;
        s.light(
            tone(marble, -30),
            Vec3::new(q.x, b, q.y),
            v,
            [2.1, 4.6],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(q.x, b, q.y) + 0.05 * Vec3::new(v.x, 0., v.y),
            v,
            [1.5, 4.],
            true,
        );
        let u = Vec2::from_angle(0.5 * PI * (k as f32 + 0.5));
        fountain(s, marble, pink, 4.35 * u, b);
    }
    s.block(tone(marble, 6), [0., 0., 5.6, 5.6], b + 7.1, b + 7.6);
    s.post(marble, Vec2::ZERO, &[(2.1, b + 7.5), (2., b + 12.)], 8);
    let c = b + 12.;
    s.block(tone(marble, 4), [0., 0., 4., 4.], c - 0.1, c + 3.4);
    for k in 0..4 {
        let v = Vec2::from_angle(0.5 * PI * k as f32);
        let t = Vec2::new(-v.y, v.x);
        // Ten past ten. It's always ten past ten when I draw a clock, because then it looks pleased.
        s.placed(2.02 * v, v.to_angle() - 0.5 * PI, |s| {
            s.patch(
                [66, 62, 64],
                Vec3::new(0., c + 0.5, 0.01),
                Vec2::Y,
                [-1.15, 1.15],
                [0., 2.3],
            );
            s.patch(
                [250, 246, 232],
                Vec3::new(0., c + 0.68, 0.05),
                Vec2::Y,
                [-0.96, 0.96],
                [0., 1.94],
            );
            s.patch(
                SHADE,
                Vec3::new(0., c + 1.65, 0.09),
                Vec2::Y,
                [-0.06, 0.06],
                [0., 0.76],
            );
            s.patch(
                SHADE,
                Vec3::new(0., c + 1.62, 0.09),
                Vec2::Y,
                [0., 0.55],
                [0., 0.12],
            );
        });
        let q = 1.75 * v + 1.75 * t;
        s.post(pink, q, &[(0.3, c - 0.1), (0.26, c + 3.5)], 6);
        for j in [-1., 0., 1.] {
            let q = 1.45 * v + 1.2 * j * t;
            s.post(tone(marble, 3), q, &[(0.16, c + 3.7), (0.14, c + 5.8)], 6);
        }
    }
    s.block(tone(marble, 8), [0., 0., 4.8, 4.8], c + 3.3, c + 3.8);
    s.post(
        [168, 138, 76],
        Vec2::ZERO,
        &[(0.6, c + 4.2), (0.4, c + 5.1), (0.1, c + 5.4)],
        8,
    );
    s.block(tone(marble, 8), [0., 0., 3.9, 3.9], c + 5.7, c + 6.1);
    s.dome_on(tone(LEAD, 8), [0., 0.], c + 6., 1.6, 2.);
    s.post(
        [212, 178, 82],
        Vec2::ZERO,
        &[(0.12, c + 7.8), (0.05, c + 9.8)],
        5,
    );
    for i in 0..44 {
        let a = TAU * odd(i);
        let r = 11. + 12. * odd(i + 30);
        let p = r * Vec2::from_angle(a);
        pigeon(s, i, p, y + 0.03);
    }
    for i in 0..12 {
        let p = 47. * Vec2::from_angle(TAU * (i as f32 + 0.5) / 12.);
        if now {
            palm(s, p, y, 8. + 2. * odd(i));
        } else if i % 2 == 0 {
            bush(s, p, y, 4.5 + odd(i), i);
        }
    }
    crowd(s, if now { 34 } else { 24 }, [4., 22., 56., 14.], y);
}

/// One of the four fountains. It's got its own roof, so the water doesn't get wet.
fn fountain(s: &mut Site, c: Colour, pink: Colour, p: Vec2, y: f32) {
    s.post(tone(c, -6), p, &[(1.25, y - 0.4), (1.25, y + 0.8)], 8);
    s.post([82, 152, 166], p, &[(1.02, y + 0.3), (1.02, y + 0.86)], 8);
    for k in 0..4 {
        let q = p + 1.05 * Vec2::from_angle(0.5 * PI * k as f32 + 0.25 * PI);
        s.post(pink, q, &[(0.15, y), (0.13, y + 3.1)], 6);
    }
    s.post(tone(c, 5), p, &[(1.42, y + 3.), (1.42, y + 3.5)], 8);
    s.dome_on(tone(c, -3), [p.x, p.y], y + 3.45, 1.2, 1.2);
    s.post([212, 178, 82], p, &[(0.07, y + 4.5), (0.03, y + 5.4)], 5);
}

/// Kemaliye. Every house looks over the top of the next one's head at the river. Nobody minds, and they all say good morning.
pub(super) fn kemaliye(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 76.];
    let edge = |x: f32| 52. + 3. * (0.06 * x).sin();
    let high = |p: Vec2| {
        LOW + 2.6 * ease(1.5, -3., p.y - edge(p.x))
            + 25. * ease(44., -50., p.y)
            + 7. * ease(-44., -74., p.y)
            + 0.3 * slow(p, 0.07)
    };
    ground(s, half, [124, 112], high, |p, _, steep| {
        let d = p.y - edge(p.x);
        mix(
            mix(
                mix([96, 138, 74], [142, 152, 88], 0.5 + 0.9 * slow(p, 0.06)),
                [170, 154, 132],
                ease(-48., -66., p.y).max(ease(0.9, 1.4, steep)),
            ),
            mix([74, 142, 138], [62, 124, 126], 0.5 + 0.9 * slow(p, 0.05)),
            ease(-1., 1.5, d),
        )
    });
    for i in 0..24 {
        let (row, col) = (i / 6, i % 6);
        let q = Vec2::new(
            -60. + 23. * col as f32 + 10. * (row % 2) as f32 + 3. * odd(i),
            [32., 13., -6., -25.][row] + 2. * odd(i + 20),
        );
        if !on(1.12 * (q.abs() + Vec2::splat(4.)), half) {
            continue;
        }
        let g = high(q + Vec2::Y * 5.);
        // Somebody's put a tin coat on them. It goes ping when it rains.
        let tin = now && i % 3 != 1;
        Konak {
            wall: if tin {
                tone([172, 170, 164], (i as i32 * 7) % 21 - 10)
            } else {
                tone([206, 180, 146], (i as i32 * 7) % 19 - 9)
            },
            wood: tone([118, 82, 58], (i as i32 * 5) % 15 - 7),
            roof: if now {
                tone([156, 92, 78], (i as i32 * 7) % 25 - 12)
            } else {
                [182, 158, 124]
            },
            hat: false,
            flat: !now,
        }
        .put(s, q, 0., g, [9.6 + 2. * odd(i + 2), 9.]);
    }
    // Water down the middle of the road, on purpose. It keeps the houses cool and it keeps me busy.
    for k in 0..14 {
        let z = -36. + 6. * k as f32;
        let q = Vec2::new(-2. + 1.4 * (0.5 * k as f32).sin(), z);
        let g = high(q)
            .max(high(q + Vec2::Y * 2.9))
            .max(high(q - Vec2::Y * 2.9));
        s.block([196, 186, 168], [q.x, z, 3.2, 6.1], g - 3., g + 0.1);
        s.block([104, 172, 180], [q.x + 0.9, z, 0.6, 6.1], g - 1., g + 0.16);
    }
    for i in 0..s.steps(90, 60, 20) {
        let q = Vec2::new(-78. + 156. * odd(i), -48. + 94. * odd(i + 130));
        let row = [32., 13., -6., -25.]
            .iter()
            .any(|z| (q.y - z - 1.).abs() < 7.4);
        if on(1.06 * q, half) && !row && (q.x + 2.).abs() > 4.5 {
            bush(s, q, high(q), 3. + 3. * odd(i), i);
        }
    }
    if !now {
        // Logs, going past. They've come all the way from another town by themselves.
        for i in 0..3 {
            let q = Vec2::new(-36. + 32. * i as f32, 62.);
            s.placed(q, 0.1, |s| {
                for k in 0..4 {
                    s.block(
                        tone([152, 112, 76], 5 * k),
                        [0., 0.9 * k as f32 - 1.4, 8., 0.8],
                        LOW - 0.4,
                        LOW + 0.5,
                    );
                }
            });
        }
    }
    let q = Vec2::new(36., -46.);
    big(s, q, high(q), 20.);
    let q = Vec2::new(20., 43.);
    crowd(s, if now { 14 } else { 10 }, [q.x, q.y, 20., 2.], high(q));
}

/// The second parliament in Ankara. The first one was too small, and the third one's enormous, and this one was just right for thirty-six years.
pub(super) fn parliament(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [76., 64.];
    flat(s, half, 1.3, |p| {
        if p.y > 20. && p.x.abs() < 6. || (p.y - 42.).abs() < 5. {
            [206, 196, 180]
        } else {
            mix([112, 142, 78], [142, 152, 92], 0.5 + 0.9 * slow(p, 0.07))
        }
    });
    let y = LOW + 1.3;
    let (c, trim): (Colour, Colour) = ([214, 186, 158], [238, 228, 208]);
    s.block([156, 138, 128], [0., -4., 72., 31.], y - 1., y + 1.6);
    s.block(c, [0., -4., 71., 30.], y + 1.5, y + 12.);
    s.block(trim, [0., -4., 71.5, 30.5], y + 6.5, y + 7.);
    s.hipped(TILE, [0., -4., 75., 34.], [y + 11.9, y + 15.6]);
    for v in [-1., 1.] {
        let x = 30. * v;
        s.block(tone(c, 5), [x, -3., 12.6, 34.], y, y + 12.8);
        s.hipped(tone(TILE, -6), [x, -3., 15.4, 36.8], [y + 12.7, y + 16.8]);
        rows(
            s,
            trim,
            [Vec2::new(x - 5.4, 14.), Vec2::new(x + 5.4, 14.)],
            Vec2::Y,
            3,
            y,
        );
        rows(
            s,
            trim,
            [Vec2::new(36.3 * v, -18.), Vec2::new(36.3 * v, 12.)],
            Vec2::X * v,
            8,
            y,
        );
        rows(
            s,
            trim,
            [Vec2::new(23. * v, 11.), Vec2::new(8. * v, 11.)],
            Vec2::Y,
            5,
            y,
        );
    }
    rows(
        s,
        trim,
        [Vec2::new(-23., -19.), Vec2::new(23., -19.)],
        -Vec2::Y,
        15,
        y,
    );
    // The porch. Three arches, and a balcony for waving.
    s.block(tone(c, 8), [0., 11.5, 15.4, 9.], y - 1., y + 13.6);
    s.hipped(tone(TILE, 4), [0., 11., 18., 12.], [y + 13.5, y + 17.]);
    for x in [-4.6, 0., 4.6] {
        for (k, w, h) in [(0, 3.4, 5.4), (1, 2.7, 4.8)] {
            let col = if k == 0 { trim } else { SHADE };
            let z = 16. + 0.05 * k as f32;
            s.light(col, Vec3::new(x, y + 1.3, z), Vec2::Y, [w, h], true);
            s.light(
                col,
                Vec3::new(x, y + 7.6, z),
                Vec2::Y,
                [0.8 * w, 0.86 * h],
                true,
            );
        }
        s.block([72, 142, 152], [x, 16.06, 2.6, 0.1], y + 12.6, y + 13.1);
    }
    s.block(trim, [0., 16.8, 14., 1.6], y + 6.9, y + 7.9);
    for k in 0..5 {
        s.block(
            tone([196, 186, 172], 4 * (k % 2)),
            [0., 20.4 - 0.6 * k as f32, 15., 2.4],
            y - 0.4,
            y + 0.26 * (k + 1) as f32,
        );
    }
    for x in [-13., 13.] {
        let p = Vec2::new(x, 27.);
        s.post([222, 220, 214], p, &[(0.16, y), (0.1, y + 19.)], 6);
        s.block([206, 42, 48], [x + 2., 27., 3.8, 0.1], y + 16., y + 18.6);
        for k in [-1., 1.] {
            s.patch(
                [250, 248, 244],
                Vec3::new(x + 1.9, y + 16.8, 27. + 0.08 * k),
                Vec2::Y * k,
                [-0.5, 0.5],
                [0., 1.],
            );
        }
    }
    let n = if now { 30 } else { 16 };
    for i in 0..n {
        let a = TAU * i as f32 / n as f32 + 0.1;
        let p = Vec2::new(66. * a.cos(), 54. * a.sin());
        if on(1.05 * p, half) && !(p.y > 20. && p.x.abs() < 18.) {
            let h = if now { 8. + 4. * odd(i) } else { 3. + odd(i) };
            bush(s, p, y, h, i);
        }
    }
    for i in 0..8 {
        pine(
            s,
            Vec2::new(-22. + 6.3 * i as f32 + if i > 3 { 1. } else { -1. }, 33.5),
            y,
            [1.2, if now { 7. } else { 2.4 }],
            i,
        );
    }
    crowd(s, if now { 16 } else { 34 }, [0., 42., 84., 7.], y);
}

/// Two floors of windows with points on.
fn rows(s: &mut Site, trim: Colour, w: [Vec2; 2], out: Vec2, n: usize, y: f32) {
    for (k, h) in [(2.5, 3.2), (7.7, 3.4)] {
        arches(s, trim, w, out, n, y + k - 0.25, [2., h + 0.5]);
        arches(
            s,
            [66, 78, 92],
            [w[0] + 0.05 * out, w[1] + 0.05 * out],
            out,
            n,
            y + k,
            [1.4, h],
        );
    }
}

/// The university in Ankara. There wasn't one tree. So everybody went out with a spade, even the boss, and they did it again every year.
pub(super) fn metu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [112., 96.];
    flat(s, half, 1.3, |p| {
        let path = (p.y + 52.).abs() < 5. || ((p.x - 52.).abs() < 3. && p.y > -52. && p.y < -30.);
        if path {
            return [198, 190, 176];
        }
        let bare = mix([198, 178, 128], [178, 158, 112], 0.5 + 0.9 * slow(p, 0.05));
        if now {
            mix([112, 132, 76], bare, 0.25 + 0.3 * slow(p, 0.05).abs())
        } else {
            bare
        }
    });
    let y = LOW + 1.3;
    let c: Colour = [186, 182, 174];
    let brick: Colour = [236, 232, 222];
    // It's all low and grey and it's got gardens inside it, so you can't tell if you're in or out. I was out. I was surprised.
    for (i, r) in [
        [-34., 0., 44., 44., 8.6],
        [14., -18., 52., 16., 5.],
        [14., 20., 52., 18., 5.],
        [48., 1., 18., 56., 6.4],
        [-4., 1., 14., 24., 4.4],
    ]
    .into_iter()
    .enumerate()
    {
        let [x, z, w, d, h] = r;
        s.block(
            if i % 2 == 0 { brick } else { tone(c, 5) },
            [x, z, w - 2.4, d - 2.4],
            y - 1.,
            y + h,
        );
        s.block(
            tone(c, -3 * i as i32),
            [x, z, w, d],
            y + h - 0.1,
            y + h + 1.1,
        );
        for (v, a, b) in [
            (Vec2::Y, w, d),
            (-Vec2::Y, w, d),
            (Vec2::X, d, w),
            (-Vec2::X, d, w),
        ] {
            let t = Vec2::new(-v.y, v.x);
            let o = Vec2::new(x, z) + (0.5 * b - 1.2) * v;
            let n = (a / 3.2) as usize;
            let k = 0.5 * a - 1.6;
            panes(
                s,
                [84, 104, 116],
                [o - k * t, o + k * t],
                v,
                n,
                y + 0.9,
                [2.5, h - 1.6],
            );
            for j in 0..=(a / 8.) as usize {
                let q = Vec2::new(x, z)
                    + (0.5 * b - 0.35) * v
                    + (-0.5 * a + 0.35 + (a - 0.7) * j as f32 / (a / 8.).floor()) * t;
                s.block(tone(c, -10), [q.x, q.y, 0.7, 0.7], y - 0.5, y + h);
            }
        }
        skylights(s, [x, z, w, d], y + h + 1.1);
    }
    s.block(tone(c, 8), [22., 1., 20., 13.], y - 0.2, y + 0.7);
    s.block([82, 146, 158], [22., 1., 18., 11.], y + 0.4, y + 0.78);
    for k in 0..3 {
        s.block(tone(c, 12), [16. + 6. * k as f32, 1., 1.6, 1.6], y, y + 1.);
    }
    s.block(tone(c, -6), [-60., 0., 9., 8.], y + 3.6, y + 4.3);
    for z in [-3.2, 3.2] {
        s.block(tone(c, -10), [-63.6, z, 0.7, 0.7], y - 0.3, y + 3.7);
    }
    s.post(
        [222, 220, 214],
        Vec2::new(-68., -30.),
        &[(0.2, y), (0.12, y + 19.)],
        6,
    );
    s.block([206, 42, 48], [-65.8, -30., 4., 0.1], y + 15.8, y + 18.6);
    for i in 0..s.steps(420, 260, 70) {
        let p = Vec2::new(-106. + 212. * odd(i), -90. + 180. * odd(i + 250));
        let house = p.x > -72. && p.x < 62. && p.y.abs() < 36.;
        if !on(1.05 * p, half)
            || house
            || (p.y + 52.).abs() < 8.
            || ((p.x - 52.).abs() < 5. && p.y < 0. && p.y > -52.)
        {
            continue;
        }
        if now {
            pine(s, p, y, [2.2 + odd(i), 9. + 7. * odd(i + 9)], i);
        } else {
            pine(s, p, y, [0.35, 0.9 + 0.6 * odd(i + 9)], i);
        }
    }
    for i in 0..if now { 3 } else { 7 } {
        bush(
            s,
            Vec2::new(12. + 3.2 * i as f32, -7.5),
            y,
            if now { 4.5 } else { 1. },
            i,
        );
    }
    crowd(s, if now { 40 } else { 16 }, [0., -52., 150., 8.], y);
    if !now {
        crowd(s, 30, [-30., 60., 90., 34.], y);
    }
}

/// Holes in the roof with glass on, in rows, like a waffle.
fn skylights(s: &mut Site, [x, z, w, d]: [f32; 4], y: f32) {
    if !s.near() {
        return;
    }
    let (n, m) = ((w / 5.) as usize, (d / 5.) as usize);
    for i in 0..n {
        for j in 0..m {
            let p = [
                x + w * ((i as f32 + 0.5) / n as f32 - 0.5),
                z + d * ((j as f32 + 0.5) / m as f32 - 0.5),
            ];
            s.block([146, 166, 174], [p[0], p[1], 2.2, 2.2], y - 0.1, y + 0.35);
        }
    }
}
