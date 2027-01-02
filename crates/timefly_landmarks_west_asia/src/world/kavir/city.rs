//! Tehran. There's a big white thing, a gate like a book, and the longest row of trees I've ever had to sit in.
use super::*;

/// The Azadi Tower. A student drew it. He entered a competition, and they said all right then, and now it's the size
/// of a hill.
pub(super) fn azadi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [200., 165.];
    flat(s, half, 3., |p| {
        let q = p / Vec2::new(1.25, 1.);
        let (r, a) = (q.length(), q.y.atan2(q.x));
        let star = (6. * a + 0.09 * r).sin() * (6. * a - 0.09 * r).sin();
        let lawn = mix([104, 152, 76], [122, 164, 86], 0.5 + 0.9 * slow(p, 0.05));
        let paved = ease(0.12, 0.02, star)
            .max(ease(42., 38., r))
            .max(ease(112., 115., r))
            .max(ease(8., 6.5, p.x.abs()))
            .max(ease(9., 7.5, p.y.abs()));
        mix(lawn, [214, 204, 186], paved)
    });
    let y = LOW + 3.;
    let white: Colour = [236, 232, 222];
    s.block(tone(white, -16), [0., 0., 72., 50.], y - 1., y + 0.62);
    let y = y + 0.62;
    // It's wide at the bottom, and it goes in, and then it changes its mind and goes up. I've done it in slices, like bread lying down.
    let wide = |h: f32| 10.2 + 21. * (1. - h / 25.).max(0.).powf(1.9);
    let deep = |h: f32| 7.6 + 8. * (1. - h / 25.).max(0.).powf(1.7) + 1.3 * ease(26., 42., h);
    let arch = |h: f32| {
        if h < 21. {
            10.4 * (1. - (h / 21.).powf(1.7)).powf(0.8)
        } else {
            0.
        }
    };
    let side = |h: f32| {
        if h < 12. {
            5.2 * (1. - (h / 12.).powf(2.)).sqrt()
        } else {
            0.
        }
    };
    let n = s.steps(44, 24, 9);
    for i in 0..n {
        let (lo, hi) = (42. * i as f32 / n as f32, 42. * (i + 1) as f32 / n as f32);
        let h = 0.5 * (lo + hi);
        let (w, d, a, b) = (wide(h), deep(h), arch(h), side(h));
        let c = tone(white, [-2, 2][i % 2]);
        let low = if i == 0 { y - 1. } else { y + lo };
        if a < 0.3 {
            s.block(c, [0., 0., 2. * w, 2. * d], low, y + hi);
            continue;
        }
        for k in [-1., 1.] {
            let (x, l) = (0.5 * (w + a) * k, w - a);
            if b < 0.3 {
                s.block(c, [x, 0., l, 2. * d], low, y + hi);
            } else {
                for j in [-1., 1.] {
                    s.block(c, [x, 0.5 * (d + b) * j, l, d - b], low, y + hi);
                }
            }
        }
    }
    for k in [-1., 1.] {
        // Ribs, and blue in between, like looking up a very posh sleeve.
        for i in 0..if s.near() { 9 } else { 0 } {
            let u = (i as f32 - 4.) / 4.;
            let b = [
                Vec3::new(1.4 * u, y + 21.5, (deep(21.5) + 0.25) * k),
                Vec3::new(8.6 * u, y + 34., (deep(34.) + 0.35) * k),
            ];
            s.beam(
                if i % 2 == 0 {
                    tone(white, 8)
                } else {
                    [66, 152, 172]
                },
                b[0],
                b[1],
                0.55,
            );
        }
        s.light(
            [66, 92, 112],
            Vec3::new(0., y + 35., (deep(37.) + 0.2) * k),
            Vec2::Y * k,
            [3., 4.6],
            true,
        );
        for u in [-6., 6.] {
            s.light(
                [66, 92, 112],
                Vec3::new(u, y + 35., (deep(37.) + 0.2) * k),
                Vec2::Y * k,
                [2., 3.6],
                true,
            );
        }
    }
    s.block(tone(white, 6), [0., 0., 21.6, 18.6], y + 41.9, y + 43.2);
    for i in 0..5 {
        for k in [-1., 1.] {
            s.block(
                tone(white, 2),
                [-8.6 + 4.3 * i as f32, 7.4 * k, 2.3, 2.4],
                y + 43.1,
                y + 45.,
            );
        }
    }
    s.block([86, 156, 166], [0., 0., 8., 6.], y + 43.1, y + 44.4);
    for k in [-1., 1.] {
        s.block([96, 162, 180], [62. * k, 0., 22., 5.], y - 0.5, y + 0.2);
        for i in 0..5 {
            s.post(
                [232, 242, 244],
                Vec2::new((54. + 4. * i as f32) * k, 0.),
                &[(0.3, y), (0.1, y + 4.), (0.7, y + 4.1), (0., y + 4.5)],
                6,
            );
        }
    }
    for i in 0..s.steps(70, 44, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(1.25, 1.) * (72. + 54. * odd(i));
        if on(1.1 * p, half) && p.x.abs() > 12. && p.y.abs() > 13. {
            bush(s, p, y - 0.8, if now { 7. } else { 3.5 } + 2. * odd(i), i);
        }
    }
    crowd(s, if now { 40 } else { 26 }, [0., 0., 110., 46.], y);
}

/// The gate of the University of Tehran. It's on the badge. A student designed this one as well. It's meant to be a bird or maybe some books,
/// and I've looked from underneath and I think it's a bird reading.
pub(super) fn university(s: &mut Site) {
    let now = s.phase == Some("now");
    let gate = s.phase != Some("built");
    let half = [130., 160.];
    flat(s, half, 3., |p| {
        let lawn = mix([104, 148, 76], [126, 164, 88], 0.5 + 0.9 * slow(p, 0.05));
        let path = (p.x.abs() - 8.)
            .min(p.y.mul_add(-1., 74.))
            .min((p.y + 62.).abs() - 9.);
        mix([206, 200, 188], lawn, ease(0., 1.5, path))
    });
    let y = LOW + 3.;
    let grey: Colour = [214, 210, 200];
    if gate {
        // Slabs that lean out from each other as they go up. Nobody's holding them.
        for (x, h, w) in [
            (-7.4, 15., 7.),
            (7.4, 15., 7.),
            (-20.4, 11., 5.4),
            (20.4, 11., 5.4),
        ] {
            let n = s.steps(20, 12, 5);
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let t = 0.5 * (a + b);
                let out = w * t.powf(1.8);
                let thick = 1.5 - 0.7 * t;
                for k in [-1., 1.] {
                    s.block(
                        tone(grey, (2. * k) as i32),
                        [
                            x + k * (0.5 + out),
                            68.,
                            thick + w * 1.8 * t.powf(0.8) / n as f32,
                            2.6,
                        ],
                        if i == 0 { y - 1. } else { y + h * a },
                        y + h * b,
                    );
                }
            }
            s.block(tone(grey, -12), [x, 68., 1.6, 1.8], y - 1., y + 0.45 * h);
        }
        for i in 0..if s.near() { 40 } else { 0 } {
            let x = -33. + 66. * i as f32 / 39.;
            if x.abs() > 4. && x.abs() < 10. || (x.abs() - 20.4).abs() < 1.6 {
                continue;
            }
            s.block([72, 92, 82], [x, 68., 0.12, 0.12], y, y + 2.6);
        }
    } else {
        for x in [-5., 5.] {
            s.block([206, 176, 136], [x, 68., 1.8, 1.8], y - 1., y + 4.6);
        }
    }
    for k in [-1., 1.] {
        s.block(tone(grey, -8), [50. * k, 68., 32., 0.5], y - 1., y + 1.2);
    }
    // The faculties. They're very straight, so that the thinking goes straight too.
    for (x, z, w, d, h) in [
        (0., -92., 88., 18., 15.),
        (-58., -22., 20., 62., 13.),
        (58., -22., 20., 62., 13.),
    ] {
        let c: Colour = [222, 206, 176];
        s.block(c, [x, z, w, d], y - 1., y + h);
        s.block(tone(c, 9), [x, z, w + 1., d + 1.], y + h - 0.1, y + h + 0.7);
        let (n, along) = if w > d { (15, true) } else { (11, false) };
        for i in 0..if s.near() { n } else { 0 } {
            let u = ((i as f32 + 0.5) / n as f32 - 0.5) * w.max(d);
            for t in 0..3 {
                let lo = y + 1.5 + 4. * t as f32;
                if along {
                    s.patch(
                        [92, 112, 122],
                        Vec3::new(x + u, lo, z + 0.5 * d + 0.06),
                        Vec2::Y,
                        [-1.2, 1.2],
                        [0., 2.4],
                    );
                } else {
                    let k = -x.signum();
                    s.patch(
                        [92, 112, 122],
                        Vec3::new(x + (0.5 * w + 0.06) * k, lo, z + u),
                        Vec2::X * k,
                        [-1.2, 1.2],
                        [0., 2.4],
                    );
                }
            }
        }
    }
    s.block([228, 214, 186], [0., -80., 24., 8.], y - 1., y + 17.5);
    for i in 0..6 {
        s.block(
            [238, 228, 204],
            [-10. + 4. * i as f32, -74.6, 1.3, 1.3],
            y - 1.,
            y + 14.,
        );
    }
    s.block([238, 228, 204], [0., -75.2, 24., 3.4], y + 13.9, y + 15.4);
    for i in 0..18 {
        let p = Vec2::new(
            if i % 2 == 0 { -13. } else { 13. },
            50. - 12. * (i / 2) as f32,
        );
        plane(
            s,
            p,
            y,
            if now {
                17.
            } else if gate {
                13.
            } else {
                5.
            },
            i,
        );
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(-34. + 68. * (0.618 * i as f32).fract(), -50. + 96. * odd(i));
        if p.x.abs() > 20. {
            bush(s, p, y - 0.2, 4. + 3. * odd(i), i);
        }
    }
    bush(s, Vec2::new(-96., 20.), y, 24., 1);
    crowd(s, if now { 44 } else { 24 }, [0., 20., 13., 110.], y);
}

/// Vali-e Asr Street. It goes right from the bottom of Tehran to the top, and it's trees all the way, and there's a little river each side to
/// give them a drink. They all hold hands over the top.
pub(super) fn valiasr(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 180.];
    flat(s, half, 3., |p| {
        let x = p.x.abs();
        let town = mix([196, 184, 164], [176, 168, 152], 0.5 + 0.9 * slow(p, 0.06));
        let road: Colour = if now {
            [126, 126, 130]
        } else {
            [206, 186, 152]
        };
        mix(
            road,
            mix([214, 206, 192], town, ease(21., 22., x)),
            ease(8.4, 9., x),
        )
    });
    let y = LOW + 3.;
    for k in [-1., 1.] {
        for j in 0..3 {
            let z = -98. + 98. * j as f32;
            s.block([156, 150, 142], [10.6 * k, z, 2.2, 98.], y - 0.5, y + 0.3);
            s.block([92, 156, 170], [10.6 * k, z, 1.3, 98.], y, y + 0.36);
        }
        for i in 0..25 {
            let z = -144. + 12. * i as f32;
            let h = if now {
                19. + 4. * odd(i + 7)
            } else {
                5. + 1.5 * odd(i)
            };
            plane(s, Vec2::new(12.8 * k, z), y, h, i);
            if s.near() && now && i % 3 == 1 {
                s.block([122, 92, 66], [17. * k, z + 5., 0.8, 2.4], y + 0.4, y + 0.6);
                s.block(
                    [92, 96, 102],
                    [17. * k, z + 5., 0.6, 0.3],
                    y - 0.1,
                    y + 0.45,
                );
            }
        }
        for i in 0..13 {
            let z = -138. + 23. * i as f32;
            let p = Vec2::new(31. * k, z);
            if !on(Vec2::new(1.4 * p.x, 1.09 * p.y), half) {
                continue;
            }
            let c = [
                [222, 206, 178],
                [206, 176, 142],
                [196, 150, 116],
                [214, 212, 204],
            ][(i * 3 + (k > 0.) as usize) % 4];
            let h = if now {
                10. + 7. * (i % 3) as f32
            } else {
                5. + 3.5 * (i % 2) as f32
            };
            s.block(c, [p.x, z, 17., 21.], y - 1., y + h);
            s.block(tone(c, 12), [p.x, z, 17.6, 21.4], y + h - 0.1, y + h + 0.5);
            for t in 0..if s.near() { (h / 3.5) as usize } else { 0 } {
                for u in [-7., -2.4, 2.4, 7.] {
                    let a: Colour = if t == 0 {
                        [[196, 92, 72], [76, 132, 142], [226, 176, 86]][i % 3]
                    } else {
                        [96, 116, 128]
                    };
                    s.patch(
                        a,
                        Vec3::new(p.x - 8.56 * k, y + 0.8 + 3.5 * t as f32, z + u),
                        -Vec2::X * k,
                        [-1.5, 1.5],
                        [0., 2.1],
                    );
                }
            }
        }
    }
    if now {
        // The bus. It's red and it bends in the middle, and it's got its own bit of road, because it's the biggest.
        for (x, z, k) in [(-3.6, -44., 1.), (3.6, 52., -1.), (-3.6, 104., 1.)] {
            for j in [-1., 1.] {
                s.block([206, 52, 46], [x, z + 4.9 * j, 2.6, 9.], y + 0.45, y + 3.2);
                s.block(
                    [236, 236, 232],
                    [x, z + 4.9 * j, 2.4, 8.6],
                    y + 3.15,
                    y + 3.45,
                );
                for q in [-1., 1.] {
                    s.patch(
                        [62, 82, 96],
                        Vec3::new(x + 1.34 * q, y + 1.6, z + 4.9 * j),
                        Vec2::X * q,
                        [-4., 4.],
                        [0., 1.1],
                    );
                    s.block([46, 46, 50], [x + 1.05 * q, z + 7. * j, 0.5, 1.], y, y + 1.);
                }
            }
            s.block([62, 62, 66], [x, z, 2.3, 1.2], y + 0.6, y + 3.1);
            s.patch(
                [62, 82, 96],
                Vec3::new(x, y + 1.5, z + 9.44 * k),
                Vec2::Y * k,
                [-1.1, 1.1],
                [0., 1.4],
            );
        }
    } else {
        for i in 0..5 {
            let p = Vec2::new(if i % 2 == 0 { -3.5 } else { 3.5 }, -90. + 44. * i as f32);
            beast(
                s,
                Beast {
                    coat: [[126, 86, 62], [86, 66, 56]][i % 2],
                    size: [1.9, 1.5, 0.6],
                    horns: 0.,
                },
                p,
                0.5 * PI,
                y,
            );
            s.block([146, 106, 72], [p.x, p.y - 3.4, 1.6, 2.6], y + 0.7, y + 1.5);
        }
    }
    for k in [-1., 1.] {
        crowd(s, if now { 44 } else { 18 }, [16.6 * k, 0., 4., 270.], y);
    }
    bush(s, Vec2::new(66., 20.), y, 32., 2);
}
