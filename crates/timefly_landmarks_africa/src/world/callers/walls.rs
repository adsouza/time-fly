//! Walls that were a great deal of trouble to somebody: mud ones, stone ones, and one made of houses.
use super::*;

/// A piece of Kano's city wall along `x`, [x, length], `h` tall. It's got a walk on top, and points to hide behind.
fn rampart(s: &mut Site, c: Colour, [x, l]: [f32; 2], lo: f32, h: f32) {
    s.taper(c, [x, 0., l, 11.], lo - 1., lo + h, [l, 3.6]);
    if h > 10. {
        for i in 0..s.steps((l / 1.7) as usize, (l / 1.7) as usize, 0) {
            let at = x - 0.5 * l + 0.85 + 1.7 * i as f32;
            s.taper(
                c,
                [at, 1.3, 1.1, 0.8],
                lo + h - 0.1,
                lo + h + 1.3,
                [0.4, 0.4],
            );
        }
    }
}

/// Kano's wall, at the gate called Na'isa. Outside's at `+z`.
pub(super) fn kano(s: &mut Site) {
    let phase = s.phase.unwrap_or("gone");
    let gap = phase != "wall";
    let high = |p: Vec2| {
        let through = if gap { ease(5., 9., p.x.abs()) } else { 1. };
        let deep = if phase == "gone" { 1.4 } else { 4. };
        LOW + 4.6 - deep * (1. - ((p.y - 14.) / 6.5).powi(2)).max(0.) * through
            + 0.3 * slow(p, 0.07)
    };
    ground(s, [126., 104.], [84, 90], high, |p, _, _| {
        if gap && p.x.abs() < 4. {
            return [196, 152, 110];
        }
        mix([202, 156, 110], [176, 142, 92], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = LOW + 4.6;
    let c: Colour = [188, 130, 88];
    match phase {
        "wall" => rampart(s, c, [0., 176.], y, 14.),
        "gate" => {
            for d in [-1., 1.] {
                rampart(s, c, [48. * d, 78.], y, 14.);
                s.taper(
                    tone(c, 10),
                    [6.6 * d, 0., 5.6, 13.],
                    y - 1.,
                    y + 9.,
                    [5., 12.],
                );
                s.block([116, 76, 50], [2.9 * d, 2., 2.2, 0.3], y - 0.2, y + 5.4);
            }
            // The prince was late home and they wouldn't open up. So he made this. They put a door in it, to be tidy.
            s.block(tone(c, 10), [0., 0., 18., 12.], y + 6., y + 9.6);
            for i in 0..7 {
                s.taper(
                    tone(c, 16),
                    [-8.1 + 2.7 * i as f32, 5.4, 1.3, 1.],
                    y + 9.5,
                    y + 11.2,
                    [0.4, 0.4],
                );
            }
            for i in 0..4 {
                s.block(
                    [226, 206, 172],
                    [-5.4 + 3.6 * i as f32, 6.1, 1.5, 0.2],
                    y + 7.2,
                    y + 8.6,
                );
            }
        }
        _ => {
            for i in 0..18 {
                let x = -82. + 9.6 * i as f32;
                if x.abs() > 7. && i % 5 != 3 {
                    s.taper(
                        tone(c, (20. * odd(i)) as i32 - 10),
                        [x, 1. - 2. * odd(i + 9), 9.4, 5. + 5. * odd(i + 20)],
                        y - 1.,
                        y + 2. + 5. * odd(i + 40),
                        [3. + 5. * odd(i + 60), 1.6],
                    );
                }
            }
        }
    }
    // The town. All the houses have got ears.
    for i in 0..40 {
        let p = Vec2::new(
            -81. + 18. * (i % 10) as f32 + 3. * odd(i),
            -24. - 15. * (i / 10) as f32,
        );
        if p.x.abs() < 7. || (p / Vec2::new(118., 96.)).length() > 0.9 {
            continue;
        }
        let v = high(p);
        let h = 3. + 1.4 * odd(i + 70);
        let wall = tone([196, 146, 102], (24. * odd(i + 90)) as i32 - 12);
        s.block(wall, [p.x, p.y, 12., 8.], v - 0.6, v + h);
        s.patch(
            DARK,
            Vec3::new(p.x, v, p.y + 4.02),
            Vec2::Y,
            [-0.6, 0.6],
            [0., 2.],
        );
        if s.near() {
            for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                s.taper(
                    wall,
                    [p.x + 5.5 * a, p.y + 3.5 * b, 0.9, 0.9],
                    v + h - 0.1,
                    v + h + 1.1,
                    [0.3, 0.3],
                );
            }
        }
    }
    match phase {
        "wall" => folk(s, &[(-6., 30.), (-4.6, 31.), (8., 34.)], y),
        "gate" => folk(
            s,
            &[(0., 12.), (1.4, 20.), (-1., 24.), (0., -14.), (2., 34.)],
            y,
        ),
        _ => {
            for (i, x) in [-24., 20., 40.].into_iter().enumerate() {
                // Donkeys. Each of them's taking home a bit of the wall.
                let p = Vec2::new(x, 10. + 3. * i as f32);
                let v = high(p);
                let d = Beast {
                    coat: [142, 126, 112],
                    size: [1.4, 1.05, 0.46],
                    horns: 0.,
                };
                beast(s, d, p, i as f32, v);
                s.block(c, [p.x, p.y, 0.8, 1.2], v + 0.7, v + 1.3);
                folk(s, &[(p.x + 2.4, p.y)], v);
            }
        }
    }
    for i in 0..8 {
        let p = Vec2::new(-70. + 19. * i as f32, 48. + 22. * odd(i + 17));
        if p.x.abs() > 8. {
            bush(s, p, high(p), 10., i);
        }
    }
}

/// Surame's inner wall, where the road comes in. Outside's at `+z`.
pub(super) fn surame(s: &mut Site) {
    let town = s.phase == Some("town");
    let line = |x: f32| 6. - 0.0016 * x * x;
    let high = |p: Vec2| {
        let through = ease(5., 8., p.x.abs());
        let deep = if town { 3.4 } else { 2. };
        let d = p.y - line(p.x);
        LOW + 4. - deep * (1. - ((d - 11.) / 6.).powi(2)).max(0.) * through + 0.3 * slow(p, 0.07)
    };
    ground(s, [130., 108.], [98, 90], high, |p, _, _| {
        if p.x.abs() < 3.4 {
            return [206, 142, 92];
        }
        mix([192, 122, 78], [156, 132, 82], 0.5 + 0.9 * slow(p, 0.08))
    });
    let y = LOW + 4.;
    let stone: Colour = [136, 92, 70];
    let n = 28;
    for i in 0..n {
        let on = |i: usize| {
            let x = -98. + 7. * i as f32;
            Vec2::new(x, line(x))
        };
        let (a, b) = (on(i), on(i + 1));
        let m = 0.5 * (a + b);
        if m.x.abs() < 5. {
            continue;
        }
        let c = tone(stone, (24. * odd(i)) as i32 - 12);
        let h = if town { 5. } else { 0.9 + 1.7 * odd(i + 30) };
        s.walling(c, [a, b], if town { 2.4 } else { 3.2 }, [y - 1.5, y + h]);
        if town {
            s.walling(tone(c, 14), [a, b], 1., [y + h - 0.1, y + h + 0.9]);
        }
    }
    for d in [-1., 1.] {
        let h = if town { 7. } else { 3.4 };
        s.taper(
            tone(stone, -10),
            [7.6 * d, line(7.), 5., 5.],
            y - 1.5,
            y + h,
            [4., 4.],
        );
    }
    // Thorns. You can jump into the ditch, but you'll wish you'd knocked.
    for i in 0..s.steps(170, 90, 30) {
        let x = -92. + 184. * odd(i + 50);
        if x.abs() < 9. || !town && i % 4 != 0 {
            continue;
        }
        let p = Vec2::new(x, line(x) + 8. + 6. * odd(i + 150));
        s.boulder(
            tone([126, 116, 76], (24. * odd(i)) as i32 - 12),
            p,
            high(p) - 0.2,
            0.7 + 0.5 * odd(i + 250),
        );
    }
    if town {
        for i in 0..36 {
            let p = Vec2::new(
                -76. + 17. * (i % 9) as f32 + 5. * odd(i + 4),
                -22. - 15. * (i / 9) as f32,
            );
            if p.x.abs() > 6. && (p / Vec2::new(118., 96.)).length() < 0.92 {
                hut(s, p, high(p), 2.4 + 0.8 * odd(i + 14));
            }
        }
        s.beam(
            OAK,
            Vec3::new(-7., y + 5., line(0.)),
            Vec3::new(7., y + 5., line(0.)),
            0.5,
        );
        folk(
            s,
            &[(-3., 14.), (3., 14.), (0., 24.), (1., 30.), (0., -12.)],
            y,
        );
        for i in 0..4 {
            let p = Vec2::new(-22. + 6. * i as f32, 34. + 4. * odd(i));
            cow(s, p, i as f32, high(p), i);
        }
    } else {
        folk(s, &[(0., 8.), (1.4, 9.)], y);
    }
    for i in 0..s.steps(50, 30, 14) {
        let p = Vec2::from_angle(TAU * odd(i + 500)) * Vec2::new(112., 92.) * odd(i + 540).sqrt();
        let d = p.y - line(p.x);
        if p.x.abs() > 8. && (d > 24. || !town && d < -8.) {
            thorn(s, p, high(p), 4.5 + 3. * odd(i + 580));
        }
    }
}

/// A beehive house, made like a basket.
fn beehive(s: &mut Site, p: Vec2, lo: f32, r: f32, i: usize) {
    let c = tone([192, 162, 104], (26. * odd(i + 3)) as i32 - 13);
    s.post(
        c,
        p,
        &[
            (r, lo - 0.3),
            (0.94 * r, lo + 0.4 * r),
            (0.6 * r, lo + 0.82 * r),
            (0., lo + r),
        ],
        8,
    );
}

/// UMgungundlovu, where Dingane lived. The gate's at the bottom, `+z`, and the king's at the top. It's drawn at a third of the size.
pub(super) fn dingane(s: &mut Site) {
    let phase = s.phase.unwrap_or("again");
    let high = |p: Vec2| LOW + 0.3 + 11. * ease(100., -90., p.y) + 0.4 * slow(p, 0.06);
    let oval = |p: Vec2| (p / Vec2::new(122., 98.)).length();
    ground(s, [150., 124.], [84, 72], high, |p, _, _| {
        let grass = mix([172, 152, 92], [136, 142, 78], 0.5 + 0.8 * slow(p, 0.05));
        let inside = ease(0.72, 0.66, oval(p));
        let bare = if phase == "king" { 0.9 } else { 0.2 };
        mix(grass, [176, 126, 88], bare * inside)
    });
    let king = phase == "king";
    for row in 0..4 {
        let k = 0.96 - 0.075 * row as f32;
        let n = 92 - 8 * row;
        for i in 0..n {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32) / n as f32;
            let p = Vec2::from_angle(a) * Vec2::new(122., 98.) * k;
            if p.y > 0. && p.x.abs() < 9. {
                continue;
            }
            let v = high(p);
            let id = i + 100 * row;
            if king || phase == "again" && p.y < -60. && p.x.abs() < 26. {
                beehive(s, p, v, 2.9, id);
            } else if s.full() || id % 3 == 0 {
                // It's only the floor. The floor was polished, and it didn't burn.
                let c: Colour = if phase == "burnt" {
                    [62, 54, 50]
                } else {
                    [186, 130, 96]
                };
                s.post(c, p, &[(2.7, v - 0.3), (2.6, v + 0.3)], 8);
            }
        }
    }
    // The king's house. There were twenty-two posts in it, and every one of them was wearing beads from top to bottom.
    let top = Vec2::new(0., -56.);
    let v = high(top);
    if king {
        beehive(s, top, v, 6., 1);
    } else {
        s.post([176, 122, 90], top, &[(5.6, v - 0.3), (5.5, v + 0.3)], 12);
        for i in 0..22 {
            let p = top + Vec2::from_angle(2.4 * i as f32) * (0.9 * (i as f32).sqrt());
            let c: Colour = if phase == "burnt" {
                DARK
            } else {
                [122, 92, 70]
            };
            s.post(
                c,
                p,
                &[
                    (0.14, v + 0.2),
                    (
                        0.12,
                        v + 0.7 + if phase == "burnt" { 1.4 * odd(i) } else { 0. },
                    ),
                ],
                5,
            );
        }
    }
    if king {
        for (k, n) in [(0.66, 150), (1.03, 190)] {
            for i in 0..s.steps(n, n / 2, n / 4) {
                let a = TAU * i as f32 / s.steps(n, n / 2, n / 4) as f32;
                let p = Vec2::from_angle(a) * Vec2::new(122., 98.) * k;
                if p.y > 0. && p.x.abs() < 6. {
                    continue;
                }
                s.block(OAK, [p.x, p.y, 0.5, 0.5], high(p) - 0.3, high(p) + 1.9);
            }
        }
        for i in 0..s.steps(40, 24, 10) {
            let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(56., 34.) * odd(i + 60).sqrt()
                + Vec2::new(0., 14.);
            cow(s, p, 6. * odd(i + 120), high(p), i);
        }
        for i in 0..s.steps(40, 20, 0) {
            let p = Vec2::new(-30. + 6. * (i % 10) as f32, -26. + 3. * (i / 10) as f32);
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        folk(s, &[(4., -46.), (6., -45.)], high(Vec2::new(5., -45.)));
    }
}
