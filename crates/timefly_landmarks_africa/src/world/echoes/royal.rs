//! Where a queen lived, and where somebody's stopped living.
use super::*;

const TILE: Colour = [162, 86, 62];

/// A Mahafaly tomb. The posts look east, which is `+z`.
pub(super) fn tomb(s: &mut Site) {
    let later = s.phase == Some("later");
    let high = |p: Vec2| LOW + 0.6 + 1.1 * slow(p, 0.045) * ease(16., 40., p.length());
    ground(s, [84., 76.], [48, 44], high, |p, _, _| {
        mix([206, 132, 92], [222, 162, 116], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = LOW + 0.6;
    let c: Colour = if later {
        [176, 166, 156]
    } else {
        [206, 192, 176]
    };
    s.block(tone(c, -8), [0., 0., 14., 14.], y - 0.8, y + 1.2);
    for i in 0..s.steps(110, 60, 16) {
        let p = Vec2::new(13. * (odd(i) - 0.5), 13. * (odd(i + 200) - 0.5));
        s.boulder(
            tone(c, (30. * odd(i + 400)) as i32 - 15),
            p,
            y + 0.9,
            0.62 + 0.2 * odd(i + 90),
        );
    }
    if s.near() {
        for k in 0..4 {
            for i in 0..11 {
                for j in 0..2 {
                    let u = -6.4 + 1.28 * i as f32 + 0.3 * j as f32;
                    let p = [
                        Vec2::new(u, 7.05),
                        Vec2::new(7.05, u),
                        Vec2::new(u, -7.05),
                        Vec2::new(-7.05, u),
                    ][k];
                    let w = if k % 2 == 0 { [1.1, 0.16] } else { [0.16, 1.1] };
                    let v = y + 0.05 + 0.58 * j as f32;
                    s.block(
                        tone(c, (40. * odd(i + 20 * j + 50 * k)) as i32 - 20),
                        [p.x, p.y, w[0], w[1]],
                        v,
                        v + 0.52,
                    );
                }
            }
        }
    }
    for (x, z) in [
        (-7.6, 7.6),
        (7.6, 7.6),
        (-7.6, -7.6),
        (7.6, -7.6),
        (0., 7.9),
    ] {
        s.taper(tone(c, 10), [x, z, 0.9, 0.5], y - 0.5, y + 2.1, [0.5, 0.36]);
    }
    let post: Colour = if later {
        [196, 158, 112]
    } else {
        [152, 96, 62]
    };
    for i in 0..8 {
        let (x, z) = (-5.25 + 3.5 * (i % 4) as f32, if i < 4 { 4.6 } else { 1. });
        aloalo(s, post, [x, y + 1.5, z], i, later);
    }
    for i in 0..s.steps(22, 12, 0) {
        // Every one of these was lunch for a lot of people who were sad.
        let p = Vec2::new(-6. + 12. * odd(i + 7), -5.6 + 5. * odd(i + 70));
        horns(s, p, y + 1.7, 6.3 * odd(i + 3));
    }
    for (x, z) in [(-10.5, 8.5), (10.5, 8.5)] {
        octopus(s, Vec2::new(x, z), y, 6.5);
    }
    for i in 0..26 {
        let p = Vec2::from_angle(2.4 * i as f32) * (26. + 1.9 * i as f32) * Vec2::new(1., 0.9);
        if p.length() < 70. && !(p.y > 0. && p.x.abs() < 14.) {
            if i % 3 == 0 {
                octopus(s, p, high(p), 5. + 3. * odd(i))
            } else {
                thorn(s, p, high(p), 3.4 + odd(i))
            }
        }
    }
    if later {
        for i in 0..5 {
            let p = Vec2::new(18. + 4. * (i % 3) as f32, 14. + 5. * (i / 3) as f32);
            let goat = Beast {
                coat: [[226, 216, 202], [122, 92, 72]][i % 2],
                size: [1.1, 0.8, 0.4],
                horns: 0.3,
            };
            beast(s, goat, p, 5. * odd(i), high(p));
        }
        folk(s, &[(-6., 18.)], high(Vec2::new(-6., 18.)));
    } else {
        folk(
            s,
            &[
                (-6., 16.),
                (-4., 17.),
                (-2., 16.),
                (2., 17.),
                (4., 16.),
                (7., 18.),
                (-9., 19.),
            ],
            y,
        );
        for i in 0..4 {
            let p = Vec2::new(20. + 4. * i as f32, 20. + 3. * (i % 2) as f32);
            cow(s, p, 2. + i as f32, high(p), i);
        }
    }
}

/// A tall thin post that's mostly holes, with something you liked on the top.
fn aloalo(s: &mut Site, c: Colour, [x, y, z]: [f32; 3], i: usize, later: bool) {
    s.block(c, [x, z, 0.3, 0.22], y - 0.4, y + 0.5);
    s.block(c, [x, z, 0.3, 0.22], y + 2.7, y + 2.9);
    for k in 0..4 {
        let v = y + 0.5 + 0.56 * k as f32;
        for d in [-1., 1.] {
            s.rod(
                c,
                Vec3::new(x, v, z),
                Vec3::new(x + 0.3 * d, v + 0.28, z),
                0.07,
            );
            s.rod(
                c,
                Vec3::new(x + 0.3 * d, v + 0.28, z),
                Vec3::new(x, v + 0.56, z),
                0.07,
            );
        }
    }
    let t = y + 2.9;
    if later && i % 4 == 2 {
        // He always wanted to go on one.
        s.block([222, 222, 216], [x, z, 1.3, 0.26], t + 0.2, t + 0.5);
        s.block([196, 82, 66], [x + 0.1, z, 0.34, 1.7], t + 0.3, t + 0.4);
        s.block([196, 82, 66], [x - 0.55, z, 0.24, 0.1], t + 0.45, t + 0.85);
        s.block(c, [x, z, 0.1, 0.1], t - 0.1, t + 0.25);
    } else if i % 3 == 1 {
        bird(
            s,
            if later { [82, 122, 172] } else { c },
            Vec2::new(x, z),
            1.6,
            t,
            0.16,
        );
    } else {
        let paint = if later {
            [[226, 206, 142], [92, 132, 112]][i % 2]
        } else {
            c
        };
        beast(
            s,
            Beast {
                coat: paint,
                size: [0.8, 0.5, 0.26],
                horns: 0.3,
            },
            Vec2::new(x, z),
            0.,
            t - 0.02,
        );
    }
}

fn horns(s: &mut Site, p: Vec2, y: f32, turn: f32) {
    s.placed(p, turn, |s| {
        s.block([226, 216, 196], [0., 0., 0.34, 0.6], y - 0.2, y + 0.24);
        for d in [-1., 1.] {
            s.rod(
                [92, 82, 72],
                Vec3::new(0.15 * d, y + 0.16, -0.2),
                Vec3::new(0.62 * d, y + 0.5, -0.3),
                0.07,
            );
            s.rod(
                [92, 82, 72],
                Vec3::new(0.62 * d, y + 0.5, -0.3),
                Vec3::new(0.5 * d, y + 1., -0.3),
                0.05,
            );
        }
    });
}

/// An octopus tree. It's only got arms.
fn octopus(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c: Colour = [122, 136, 92];
    for k in 0..s.steps(7, 5, 3) {
        let v = Vec2::from_angle(0.9 * k as f32 + p.x);
        let [a, b] = [(0.14, 0.45), (0.3, 1.)].map(|(r, t)| {
            Vec3::new(
                p.x + r * h * v.x,
                lo + t * h * (0.9 + 0.02 * k as f32),
                p.y + r * h * v.y,
            )
        });
        s.rod(c, Vec3::new(p.x, lo - 0.4, p.y), a, 0.03 * h);
        s.rod(c, a, b, 0.02 * h);
    }
}

/// The Queen's Palace, Antananarivo. It looks along `+z`, which is over the edge.
pub(super) fn palace(s: &mut Site) {
    let phase = s.phase.unwrap_or("roof");
    let high = |p: Vec2| {
        let q = (p / Vec2::new(112., 88.)).length();
        LOW + 1.
            + 24. * ease(1., 0.5, q + 0.03 * (4. * p.y.atan2(p.x)).sin())
            + 0.3 * slow(p, 0.08) * ease(0.5, 0.7, q)
    };
    ground(s, [114., 98.], [76, 66], high, |p, _, steep| {
        let q = (p / Vec2::new(112., 88.)).length();
        if q < 0.46 {
            [206, 172, 142]
        } else {
            mix(
                [142, 142, 82],
                [186, 106, 76],
                1.1 * steep + 0.4 * slow(p, 0.08),
            )
        }
    });
    let y = high(Vec2::ZERO);
    if phase == "wood" {
        timber(s, y);
    } else {
        stone(s, y, phase == "shell");
    }
    // Tombs, like little wooden houses on a stone table, and the queen's other houses.
    for x in [-44., -37.] {
        s.block(GRANITE, [x, -8., 6., 7.], y - 0.6, y + 1.5);
        s.block([172, 72, 56], [x, -8., 3.6, 4.4], y + 1.4, y + 3.8);
        s.ridged([112, 82, 66], [x, -8., 4.8, 5.4], y + 3.7, 2.);
    }
    if phase != "shell" {
        s.block([186, 112, 76], [41., -4., 9., 7.], y - 0.6, y + 5.);
        s.ridged([112, 82, 66], [41., -4., 11., 9.], y + 4.9, 5.);
    }
    for i in 0..26 {
        let a = TAU * i as f32 / 26.;
        let p = Vec2::from_angle(a) * Vec2::new(78., 62.);
        let v = high(p);
        s.block(
            [[212, 132, 96], [226, 186, 142], [196, 106, 82]][i % 3],
            [p.x, p.y, 6., 5.],
            v - 3.,
            v + 4.6,
        );
        s.ridged(TILE, [p.x, p.y, 7., 6.2], v + 4.5, 2.8);
    }
    for i in 0..22 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(96., 78.) * (0.94 + 0.08 * odd(i));
        bush(s, p, high(p), 5., i);
    }
    match phase {
        "shell" => {
            folk(
                s,
                &[
                    (-6., 24.),
                    (-3., 25.),
                    (0., 24.),
                    (2., 25.),
                    (5., 24.),
                    (9., 26.),
                ],
                y,
            );
        }
        "wood" => {
            for i in 0..14 {
                folk(s, &[(-19.5 + 3. * i as f32, 24. + 2. * (i % 2) as f32)], y);
            }
        }
        _ => folk(s, &[(-8., 22.), (4., 23.), (6., 22.), (14., 24.)], y),
    }
}

/// All wood, and one post in the middle that holds the whole lot up.
fn timber(s: &mut Site, y: f32) {
    let c: Colour = [172, 116, 76];
    s.block(GRANITE, [0., 0., 42., 32.], y - 1., y + 0.7);
    s.block(c, [0., 0., 30., 20.], y + 0.6, y + 22.);
    for k in 0..3 {
        let v = y + 0.7 + 7.1 * k as f32;
        for i in 0..8 {
            let x = -19. + 38. * i as f32 / 7.;
            for z in [-14., 14.] {
                s.block(tone(c, 14), [x, z, 0.7, 0.7], v, v + 7.1);
            }
        }
        for i in 1..5 {
            for x in [-19., 19.] {
                s.block(
                    tone(c, 14),
                    [x, -14. + 28. * i as f32 / 5., 0.7, 0.7],
                    v,
                    v + 7.1,
                );
            }
        }
        if k > 0 {
            s.block(tone(c, -14), [0., 0., 39.4, 29.4], v - 0.3, v + 0.2);
            for z in [-14.4, 14.4] {
                s.block(tone(c, 20), [0., z, 39.4, 0.2], v + 0.9, v + 1.2);
            }
        }
        for i in 0..5 {
            s.patch(
                DARK,
                Vec3::new(-11. + 5.5 * i as f32, v + 0.3, 10.03),
                Vec2::Y,
                [-0.8, 0.8],
                [0.4, 3.8],
            );
        }
    }
    roof(s, [96, 72, 58], [42., 32.], [y + 22., y + 37.]);
}

/// A roof that goes up and up, with three little windows looking out of it.
fn roof(s: &mut Site, c: Colour, [l, w]: [f32; 2], [lo, hi]: [f32; 2]) {
    s.taper(c, [0., 0., l, w], lo - 0.1, hi, [0.42 * l, 0.5]);
    for k in 0..3 {
        let (x, v) = (-6. + 6. * k as f32, lo + 3.);
        s.block(tone(c, 18), [x, 0.36 * w, 2., 3.4], v, v + 2.4);
        s.patch(
            DARK,
            Vec3::new(x, v, 0.36 * w + 1.73),
            Vec2::Y,
            [-0.6, 0.6],
            [0.3, 1.9],
        );
    }
}

/// The same house with a stone coat on. A Scottish man measured it up.
fn stone(s: &mut Site, y: f32, burnt: bool) {
    let c: Colour = if burnt {
        [162, 146, 134]
    } else {
        [196, 182, 166]
    };
    s.block(c, [0., 0., 44., 34.], y - 1., y + 0.6);
    for (x, z) in [(-18., -13.), (18., -13.), (-18., 13.), (18., 13.)] {
        s.block(c, [x, z, 7., 7.], y + 0.5, y + 27.);
        s.block(tone(c, 12), [x, z, 7.6, 7.6], y + 26.9, y + 27.7);
        for k in 0..3 {
            let out = z.signum();
            s.patch(
                DARK,
                Vec3::new(x, y + 2. + 8. * k as f32, z + 3.53 * out),
                Vec2::new(0., out),
                [-0.9, 0.9],
                [0., 4.4],
            );
        }
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            s.taper(
                tone(c, 12),
                [x + 3.1 * a, z + 3.1 * b, 1., 1.],
                y + 27.6,
                y + 29.6,
                [0.3, 0.3],
            );
        }
    }
    for k in 0..3 {
        let v = y + 0.6 + 7.4 * k as f32;
        for z in [-14., 14.] {
            arches(s, c, [0., z], 29., 7, v, false);
        }
        for x in [-19., 19.] {
            arches(s, c, [x, 0.], 19., 5, v, true);
        }
        if !burnt {
            s.block(tone(c, -50), [0., 0., 33., 23.], v - 0.2, v + 7.5);
        }
    }
    if burnt {
        for i in 0..s.steps(30, 18, 6) {
            let p = Vec2::new(-13. + 26. * odd(i), -8. + 16. * odd(i + 40));
            s.rod(
                [62, 54, 50],
                Vec3::new(p.x, y + 0.6, p.y),
                Vec3::new(
                    p.x + 4. * odd(i + 9) - 2.,
                    y + 1.4 + 1.6 * odd(i + 80),
                    p.y + 3.,
                ),
                0.3,
            );
        }
        for x in [-15., 15.] {
            s.rod(
                [196, 172, 92],
                Vec3::new(x, y, 20.),
                Vec3::new(x, y + 2., 20.),
                0.1,
            );
        }
        s.rod(
            [196, 172, 92],
            Vec3::new(-15., y + 1.6, 20.),
            Vec3::new(15., y + 1.6, 20.),
            0.06,
        );
    } else {
        roof(s, [112, 122, 136], [36., 27.], [y + 22.6, y + 37.]);
    }
}

/// A row of arches, one storey of them.
fn arches(s: &mut Site, c: Colour, [x, z]: [f32; 2], long: f32, n: usize, lo: f32, side: bool) {
    let at = |u: f32, w: f32| {
        if side {
            [x, z + u, 1.6, w]
        } else {
            [x + u, z, w, 1.6]
        }
    };
    let bay = long / n as f32;
    for i in 0..=n {
        s.block(c, at(bay * i as f32 - 0.5 * long, 1.3), lo - 0.1, lo + 5.4);
    }
    s.block(c, at(0., long), lo + 5.3, lo + 7.4);
    s.block(tone(c, 12), at(0., long + 0.3), lo + 6.8, lo + 7.3);
    if s.full() {
        for i in 0..n {
            for d in [-1., 1.] {
                let u = bay * (i as f32 + 0.5) - 0.5 * long + d * (0.5 * bay - 0.95);
                s.block(c, at(u, 0.7), lo + 4.5, lo + 5.4);
            }
        }
    }
}
