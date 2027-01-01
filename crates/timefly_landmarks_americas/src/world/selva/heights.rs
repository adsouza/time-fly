//! Three things that stand up out of the forest.
use super::*;
use timefly_landmarks_kit::world::falls::Fall;

/// The Voltzberg: one stone. It's just one, and it's as high as a church on a church on a church.
pub(super) fn voltzberg(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let half = [430., 380.];
    let dome = |p: Vec2| {
        let v = p / Vec2::new(240., 185.);
        let r = v.length() * (1. + 0.06 * (3. * v.y.atan2(v.x) + 0.6).sin());
        236. * (1. - r.powf(2.6)).max(0.).powf(0.62)
    };
    let high = |p: Vec2| 1. + dome(p) + 2. * (0.03 * p.x).sin() * (0.026 * p.y).cos();
    ground(s, half, [128, 112], high, |p, y, _| {
        if dome(p) < 1. {
            return tone(FLOOR, (12. * (0.05 * p.x).sin()) as i32);
        }
        // It's got streaks down it, where the rain's been going the same way for a very long time.
        let a = p.y.atan2(p.x);
        let streak = (23. * a + 2. * (7. * a).sin()).sin() * ease(230., 150., y);
        let bald = mix([116, 108, 104], [78, 74, 76], 0.5 + 0.5 * streak);
        mix(
            bald,
            [122, 132, 82],
            0.7 * ((0.06 * p.x).sin() * (0.05 * p.y).cos() - 0.3),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 990, 27., true, lo, |p| dome(p) < 1.);
    for i in 0..s.steps(60, 30, 0) {
        // A few cactuses that got up here and won't say how.
        let p = Vec2::new(-120. + 240. * odd(i + 5), -90. + 180. * odd(i + 105));
        if dome(p) > 150. {
            s.boulder([112, 132, 76], p, lo(p) + 0.6, 0.9 + 0.6 * odd(i + 205));
        }
    }
    for i in 0..14 {
        // Orange birds with half a plate on their heads. The boys all show off, and the girls sit and mark it.
        let p = Vec2::new(262. + 14. * odd(i + 7), 40. + 18. * odd(i + 107));
        if s.near() && dome(p) < 1. {
            let y = lo(p) + 0.4 + 2.4 * odd(i + 207);
            s.rod([132, 112, 92], point(p, lo(p)), point(p, y), 0.06);
            s.boulder([236, 122, 42], p, y + 0.24, 0.26);
            s.boulder([242, 142, 52], p + Vec2::new(0.24, 0.), y + 0.48, 0.18);
        }
    }
    let top = high(Vec2::ZERO) - 0.4;
    match phase {
        "paper" => {
            folk(s, &[(0., 0.), (2., 1.), (-3., 2.)], top);
            s.ridged(
                [222, 212, 186],
                [8., -3., 4., 3.],
                lo(Vec2::new(8., -3.)),
                2.2,
            );
        }
        "walk" => {
            folk(
                s,
                &[(0., 0.), (1.6, 1.), (-2., 1.4), (-4., -1.), (5., 2.)],
                top,
            );
            for i in 0..5 {
                let p = Vec2::new(200. - 34. * i as f32, 12. + 4. * (i % 2) as f32);
                folk(s, &[(p.x, p.y)], high(p) - 0.2);
            }
        }
        _ => {}
    }
}

/// A big cat, painted on a wall that looks along `+z`. Red, with spots. `k` is how long.
fn jaguar(s: &mut Site, at: Vec3, k: f32, way: f32) {
    let red = [162, 66, 46];
    let mut bit = |x: f32, y: f32, w: f32, h: f32| {
        s.block(
            red,
            [at.x + way * k * x, at.z, k * w, 0.3],
            at.y + k * y,
            at.y + k * (y + h),
        );
    };
    bit(0., 0.24, 0.66, 0.24);
    bit(0.42, 0.36, 0.22, 0.2);
    bit(0.36, 0.55, 0.06, 0.03);
    bit(0.47, 0.55, 0.06, 0.03);
    for x in [-0.28, -0.16, 0.16, 0.27] {
        bit(x, 0., 0.07, 0.26);
    }
    bit(-0.4, 0.42, 0.2, 0.05);
    bit(-0.5, 0.42, 0.05, 0.24);
}

/// Chiribiquete: a table for somebody very large, with pictures on the side. The wall looks along `+z`.
pub(super) fn chiribiquete(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let half = [330., 280.];
    let wall = |p: Vec2| -12. - p.y - 9. * (0.035 * p.x).sin() - 5. * (0.09 * p.x).sin();
    // How far inside the table you are. The front of it's straight where the pictures are.
    let on = |p: Vec2| {
        let bent = if p.x.abs() < 44. { -12. - p.y } else { wall(p) };
        bent.min(200. - p.x.abs() - 0.2 * p.y.abs() + 12. * (0.05 * p.y).sin())
            .min(170. + p.y + 14. * (0.03 * p.x).sin())
    };
    let high = |p: Vec2| {
        let d = on(p);
        1. + 8. * ease(-60., -2., d) + 74. * ease(-1., 7., d) + 6. * ease(10., 60., d)
    };
    ground(s, half, [142, 120], high, |p, y, steep| {
        if steep > 1.1 {
            tone(
                [186, 156, 126],
                (18. * (0.42 * y + 0.4 * (0.08 * p.x).sin()).sin()) as i32,
            )
        } else if y > 60. {
            mix(
                [142, 146, 92],
                [168, 156, 136],
                0.5 + 0.7 * (0.07 * p.x).sin() * (0.08 * p.y).cos(),
            )
        } else {
            tone(FLOOR, (12. * (0.06 * p.x).sin()) as i32)
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 680, 22., true, lo, |p| {
        on(p) < -16. && !(p.x.abs() < 46. && p.y < 40.)
    });
    for i in 0..s.steps(120, 80, 30) {
        let p = Vec2::new(-190. + 380. * odd(i + 5), -160. + 150. * odd(i + 105));
        if on(p) > 12. {
            tree(s, [112, 132, 76], p, lo(p), 3. + 3. * odd(i + 205));
        }
    }
    // A ledge to stand on, and an overhang, so the rain can't do any rubbing out.
    s.block([176, 148, 120], [0., -9., 84., 8.], 0., 12.);
    s.block([196, 168, 138], [0., -13.2, 82., 3.], 11., 33.);
    s.block([172, 142, 114], [0., -11., 88., 9.], 33., 38.);
    let face = -11.66;
    for i in 0..s.steps(13, 9, 5) {
        let x = -34. + 5.8 * i as f32;
        let up = [14., 20., 26.][i % 3];
        jaguar(
            s,
            Vec3::new(x, up, face),
            5. + 2. * odd(i + 5),
            if i % 2 == 0 { 1. } else { -1. },
        );
    }
    if s.near() {
        for i in 0..70 {
            // Small people, all with their arms up. There are deer too, but I can't do deer.
            let [x, y] = [-39. + 78. * odd(i + 15), 12.8 + 18. * odd(i + 115)];
            s.block([152, 62, 46], [x, face, 0.18, 0.2], y, y + 0.8);
            s.block([152, 62, 46], [x, face, 0.7, 0.2], y + 0.54, y + 0.68);
        }
    }
    match phase {
        "painters" => {
            folk(
                s,
                &[
                    (-20., -8.),
                    (-6., -8.6),
                    (12., -8.),
                    (14., -7.),
                    (26., -8.4),
                ],
                12.,
            );
            for x in [-7., 25.] {
                // A ladder. It's a tree with the good bits left on.
                s.beam(
                    OAK,
                    Vec3::new(x, 12., -7.),
                    Vec3::new(x + 1., 25., -11.),
                    0.16,
                );
                for k in 0..8 {
                    let t = k as f32 / 8.;
                    let m = Vec3::new(x + t, 12.6 + 12. * t, -7. - 4. * t);
                    s.rod(OAK, m - 0.5 * Vec3::X, m + 0.5 * Vec3::X, 0.06);
                }
            }
            s.boulder([226, 122, 52], Vec2::new(4., -6.6), 12.3, 0.5);
        }
        "seen" => {
            // It's gone past the window. He's got his nose on the glass.
            s.placed(Vec2::new(-10., 74.), 0.1, |s| {
                let c = [236, 232, 222];
                s.beam(c, Vec3::new(-3.6, 66., 0.), Vec3::new(3.4, 65.6, 0.), 0.8);
                s.beam(c, Vec3::new(-7., 66.8, 0.), Vec3::new(-3., 66., 0.), 0.34);
                s.block(c, [0.8, 0., 1.6, 13.], 66.6, 66.8);
                s.block(c, [-6.6, 0., 1., 4.4], 66.8, 66.94);
                s.block([182, 72, 58], [-6.8, 0., 1.2, 0.16], 66.9, 68.6);
                s.block(PANE, [1.8, 0., 1.5, 1.5], 65.9, 66.5);
            });
        }
        _ => {}
    }
}

/// The Arcoíris falls, off the edge of the Huanchaca. Down's at `+z`.
pub(super) fn rainbow(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [280., 250.];
    let pool = |p: Vec2| (p - Vec2::new(0., 26.)).length() - 34.;
    let run = [(0., 40., 15.), (-14., 110., 13.), (10., 220., 14.)];
    let above = [(0., -8., 24.), (12., -90., 20.), (-20., -230., 20.)];
    let rim = |p: Vec2| {
        // It's bent round, like somebody holding a bath.
        -p.y + 0.0042 * p.x * p.x - 5. * (0.06 * p.x).sin() * (0.04 * p.x).abs().min(1.)
    };
    let high = |p: Vec2| {
        let d = rim(p);
        let bank = ease(0., 26., along(p, &run).min(pool(p)));
        let brook = ease(0., 6., along(p, &above));
        1. + (10. * bank + 14. * ease(20., 120., p.x.abs()) * bank) * ease(-2., -40., d)
            + (88. + 1.8 * brook) * ease(-3., 3., d)
    };
    let wet = |p: Vec2| {
        if rim(p) > 3. {
            along(p, &above) < 1.
        } else {
            along(p, &run).min(pool(p)) < 1.
        }
    };
    ground(s, half, [158, 142], high, |p, y, steep| {
        if wet(p) && steep < 1. {
            let foam = 1. - 0.03 * (p - Vec2::new(0., 10.)).length();
            mix(mix(TEA, [96, 104, 82], 0.5), [226, 232, 226], foam)
        } else if steep > 1. {
            tone([172, 126, 102], (16. * (0.36 * y).sin()) as i32)
        } else if y > 80. {
            mix(
                [156, 156, 96],
                [122, 142, 82],
                0.5 + 0.5 * (0.05 * p.x).sin() * (0.06 * p.y).cos(),
            )
        } else {
            tone([92, 116, 66], (12. * (0.08 * p.x).sin()) as i32)
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    jungle(s, half, 570, 19., true, lo, |p| {
        !wet(p)
            && (rim(p) < -9. && along(p, &run).min(pool(p)) > 5.
                || rim(p) > 14. && along(p, &above) > 8. && odd((p.x * 7.) as usize % 97) > 0.4)
    });
    for (x, w) in [(-14., 17.), (0., 19.), (14., 17.)] {
        s.waterfall(Fall {
            lip: Vec3::new(x, 89.4, 4.2),
            out: Vec2::Y,
            wide: w,
            drop: 88.,
            throw: 9.,
        });
    }
    // There's one most days. It lives in the spray, and moves when you do.
    let bands = [
        [214, 82, 72],
        [232, 152, 72],
        [236, 214, 92],
        [112, 176, 102],
        [92, 136, 202],
        [136, 102, 182],
    ];
    let n = s.steps(26, 16, 9);
    for (k, c) in bands.into_iter().enumerate() {
        let r = 46. - 1.1 * k as f32;
        let at = |i: usize| {
            let a = PI * (0.04 + 0.92 * i as f32 / n as f32);
            Vec3::new(r * a.cos(), 2. + r * a.sin(), 40.)
        };
        for i in 0..n {
            s.rod(c, at(i), at(i + 1), 0.42);
        }
    }
    for i in 0..10 {
        let at = Vec3::new(
            -60. + 13. * i as f32,
            50. + 20. * odd(i + 3),
            60. + 40. * odd(i + 33),
        );
        glider(s, [[226, 72, 56], [72, 122, 206]][i % 2], at, 0.4, 1.3);
    }
    match phase {
        "map" => {
            // The Colonel. He's drawing the edge of Bolivia, and there's rather a lot of it.
            canoe(s, OAK, Vec2::new(-10., 86.), 1.3, &[(-1.4, 0.), (1.2, 0.)]);
            let p = Vec2::new(26., 70.);
            folk(s, &[(26., 70.), (28., 72.), (31., 69.)], lo(p));
            s.block(LIME, [27.4, 70.6, 1.2, 0.8], lo(p) + 0.9, lo(p) + 0.96);
            s.ridged(
                [212, 202, 172],
                [34., 74., 3.6, 3.],
                lo(Vec2::new(34., 74.)),
                2.,
            );
        }
        "park" => {
            let p = Vec2::new(-34., 66.);
            let y = lo(p) + 0.4;
            s.block([166, 136, 102], [p.x, p.y, 9., 6.], y - 5., y);
            for z in [-2.9, 2.9] {
                s.block(OAK, [p.x, p.y + z, 9., 0.12], y + 0.9, y + 1.02);
            }
            folk(s, &[(-36., 65.), (-33., 66.), (-32., 64.6)], y);
        }
        _ => {}
    }
}
