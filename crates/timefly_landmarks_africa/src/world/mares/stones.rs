//! Stones. Some of them are for cutting with, some have got somebody underneath, some have got a picture on, and one lot's a dinosaur.
use super::*;

/// Draws lines on a flat bit of rock that faces `+z`. It's done with another rock, so you can't rub it out.
fn scratch(s: &mut Site, c: Colour, at: Vec3, r: f32, lines: &[[f32; 4]]) {
    if !s.near() {
        return;
    }
    for &[a, b, x, y] in lines {
        s.rod(
            c,
            at + Vec3::new(r * a, r * b, 0.05),
            at + Vec3::new(r * x, r * y, 0.05),
            0.05 * r.min(1.2) + 0.02,
        );
    }
}

/// A horse with somebody on it.
const HORSE: [[f32; 4]; 8] = [
    [-0.8, 0.5, 0.5, 0.5],
    [-0.8, 0.5, -0.9, -0.5],
    [-0.6, 0.5, -0.6, -0.5],
    [0.3, 0.5, 0.3, -0.5],
    [0.5, 0.5, 0.6, -0.5],
    [0.5, 0.5, 0.9, 1.1],
    [0.9, 1.1, 1.3, 0.9],
    [-0.1, 0.5, -0.1, 1.5],
];
/// Something with long horns. They go right back over it.
const ORYX: [[f32; 4]; 8] = [
    [-0.8, 0.3, 0.6, 0.4],
    [-0.8, 0.3, -0.8, -0.6],
    [-0.6, 0.3, -0.5, -0.6],
    [0.4, 0.4, 0.3, -0.6],
    [0.6, 0.4, 0.6, -0.6],
    [0.6, 0.4, 1., 0.8],
    [1., 0.8, 1.3, 0.6],
    [1., 0.8, 0., 1.4],
];
/// One of those people with a round head.
const MAN: [[f32; 4]; 9] = [
    [0., -0.1, 0., 0.7],
    [0., -0.1, -0.4, -0.9],
    [0., -0.1, 0.4, -0.9],
    [-0.6, 0.2, 0., 0.5],
    [0., 0.5, 0.7, 0.9],
    [-0.25, 0.95, 0., 0.7],
    [0., 0.7, 0.25, 0.95],
    [0.25, 0.95, 0., 1.2],
    [0., 1.2, -0.25, 0.95],
];
/// Nobody knows.
const WIGGLE: [[f32; 4]; 7] = [
    [-1., -0.6, -0.6, 0.6],
    [-0.6, 0.6, -0.2, -0.6],
    [-0.2, -0.6, 0.2, 0.6],
    [0.2, 0.6, 0.6, -0.6],
    [0.6, -0.6, 1., 0.6],
    [-1., -0.9, 1., -0.9],
    [-1., 0.9, 1., 0.9],
];
const LADDER: [[f32; 4]; 7] = [
    [-0.4, -1., -0.4, 1.],
    [0.4, -1., 0.4, 1.],
    [-0.4, -0.7, 0.4, -0.7],
    [-0.4, -0.3, 0.4, -0.3],
    [-0.4, 0.1, 0.4, 0.1],
    [-0.4, 0.5, 0.4, 0.5],
    [-0.4, 0.9, 0.4, 0.9],
];

/// The Mékrou. The bank's been cut like a cake, and every layer's somebody's. The bank's at `-z`.
pub(super) fn mekrou(s: &mut Site) {
    let phase = s.phase.unwrap_or("axes");
    let half = [108., 96.];
    let river = |p: Vec2| (p.y - 20. - 9. * (0.035 * p.x).sin()).abs();
    let bank = |p: Vec2| -p.y - 6. + 8. * (0.04 * p.x).sin() * ease(20., 46., p.x.abs());
    let high = |p: Vec2| {
        LOW + 1.5 * ease(12., 19., river(p))
            + 9. * ease(0., 5., bank(p))
            + 0.3 * slow(p, 0.07) * ease(18., 26., river(p))
    };
    ground(s, half, [108, 96], high, |p, y, _| {
        if river(p) < 13. {
            return [102, 132, 112];
        }
        if bank(p) > 0.2 && y - LOW < 9.9 {
            return [186, 128, 92];
        }
        let dry = mix([212, 172, 104], [172, 146, 84], 0.5 + 0.9 * slow(p, 0.05));
        mix([112, 142, 74], dry, ease(14., 30., river(p)))
    });
    for i in 0..s.steps(64, 64, 32) {
        let p = Vec2::new(
            -98. + 196. * odd(i),
            if i % 2 == 0 {
                -24. - 60. * odd(i + 70)
            } else {
                46. + 40. * odd(i + 70)
            },
        );
        let open = p.y > 0. && p.x.abs() < 20.;
        if inside(p, half, 0.88) && !open && (p.y < -34. || p.y > 0.) {
            bush(s, p, high(p), 7. + 4. * odd(i + 3), i);
        }
    }
    // Somebody's cut the bank straight, so you can see. Bottom stripe: the big axes. Next: the small ones. Top: pots.
    for (i, c) in [
        [196, 122, 82],
        [142, 130, 122],
        [206, 146, 98],
        [156, 142, 128],
        [186, 108, 76],
        [132, 112, 98],
        [212, 166, 112],
    ]
    .into_iter()
    .enumerate()
    {
        let t = i as f32;
        s.block(
            c,
            [0., -13.6 - 0.5 * t, 38., 16.],
            LOW + 1.2 + 1.3 * t,
            LOW + 2.5 + 1.3 * t,
        );
    }
    let top = Vec2::new(-34., -46.);
    bush(s, top, high(top), 14., 1);
    for (x, t) in [(-44., 0.3), (-38., 1.9), (52., 2.4)] {
        hippo(
            s,
            Vec2::new(x, 20. + 9. * (0.035_f32 * x).sin()),
            t,
            LOW - 0.75,
        );
    }
    let y = high(Vec2::new(0., 4.));
    match phase {
        "axes" => {
            for i in 0..9 {
                let p = Vec2::new(-16. + 4. * i as f32, 3. - 2.4 * odd(i));
                let v = high(p);
                folk(s, &[(p.x, p.y)], v);
                for k in 0..5 {
                    let q = p + Vec2::from_angle(1.3 * k as f32) * 1.1;
                    s.boulder([152, 142, 136], q, v - 0.1, 0.16 + 0.12 * odd(i + k));
                }
            }
            for (x, z, k) in [(26., 46., 1.), (34., 50., 0.9)] {
                let p = Vec2::new(x, z);
                elephant(s, p, 3.4, high(p), k);
            }
        }
        "dye" => {
            for i in 0..12 {
                // You dip it, and it comes out green, and then it goes blue while you're looking at it.
                let p = Vec2::new(-15. + 6. * (i % 6) as f32, 44. + 6. * (i / 6) as f32);
                let v = high(p);
                s.ring([182, 142, 108], p, [1., 1.4], v - 0.4, v + 0.66);
                s.post([44, 58, 112], p, &[(1.05, v - 0.3), (1.05, v + 0.5)], 9);
                if i % 2 == 0 {
                    folk(s, &[(p.x + 2.1, p.y)], v);
                }
            }
            for i in 0..5 {
                let x = -16. + 7. * i as f32;
                let v = high(Vec2::new(x, 60.));
                for d in [-2.6, 2.6] {
                    s.rod(
                        OAK,
                        Vec3::new(x + d, v - 0.2, 60.),
                        Vec3::new(x + d, v + 2.3, 60.),
                        0.07,
                    );
                }
                s.block(
                    [[52, 72, 136], [86, 112, 166], [38, 48, 92]][i % 3],
                    [x, 60., 4.6, 0.08],
                    v + 0.6,
                    v + 2.2,
                );
            }
            for i in 0..7 {
                let p = Vec2::new(-26. + 9. * i as f32, 70. + 4. * odd(i));
                hut(s, p, high(p) - 0.1, 2.5);
            }
        }
        _ => {
            for i in 0..3 {
                let x = -12. + 9. * i as f32;
                for (d, n) in [(0., 0), (0.8, 1)] {
                    let z = -3. - 1.4 * d - 0.6 * n as f32;
                    s.rod(
                        OAK,
                        Vec3::new(x + d, y - 0.3, 4.),
                        Vec3::new(x + d, y + 7., z),
                        0.08,
                    );
                }
                folk(s, &[(x - 1.4, 4.), (x + 2., 5.)], high(Vec2::new(x, 4.)));
            }
            for (x, z) in [(-12., 46.), (-5., 48.), (3., 46.)] {
                let p = Vec2::new(x, z);
                tent(s, [226, 218, 196], p, high(p));
            }
        }
    }
}

/// Tagalagal. It's nearly at the top of a mountain, under a stone as big as a house, and it's where somebody thought of a pot.
pub(super) fn tagalagal(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [92., 84.];
    let high = |p: Vec2| {
        let back = ease(4., -34., p.y + 7. * (0.07 * p.x).sin());
        let side = ease(34., 66., p.x.abs());
        LOW + 1. + 15. * back + 6. * side * ease(50., 20., p.y) + 0.8 * slow(p, 0.09) * back
    };
    ground(s, half, [92, 84], high, |p, _, steep| {
        let grit = mix([206, 162, 122], [182, 132, 98], 0.5 + 0.8 * slow(p, 0.07));
        let grit = if now {
            grit
        } else {
            mix(grit, [132, 146, 82], 0.5)
        };
        mix(grit, [142, 112, 96], ease(0.25, 0.8, steep))
    });
    for i in 0..s.steps(54, 40, 22) {
        let p = Vec2::new(-78. + 156. * odd(i), -6. - 62. * odd(i + 80));
        if inside(p, half, 0.84) && !(p.x.abs() < 15. && p.y > -26.) {
            let r = 2. + 3.6 * odd(i + 7);
            s.boulder(
                tone([166, 126, 104], (i % 4) as i32 * 9 - 14),
                p,
                high(p) - 0.45 * r,
                r,
            );
        }
    }
    let y = LOW + 1.;
    let c: Colour = [172, 130, 106];
    // Two stones have been holding the other one up for longer than there's been pots.
    for (x, r, d) in [(-8.6, 3.2, -8), (8.8, 3.6, -14)] {
        s.post(
            tone(c, d),
            Vec2::new(x, -11.),
            &[
                (r + 1., y - 1.),
                (r + 0.4, y + 2.4),
                (r - 0.4, y + 5.2),
                (r - 1., y + 8.),
            ],
            7,
        );
    }
    s.post(
        tone(c, 6),
        Vec2::new(0., -10.),
        &[
            (8., y + 6.),
            (13., y + 7.4),
            (13.4, y + 10.),
            (10., y + 13.6),
            (4., y + 15.2),
            (0., y + 15.6),
        ],
        s.steps(18, 14, 10),
    );
    s.patch(
        [62, 50, 46],
        Vec3::new(0., y, -13.),
        Vec2::Y,
        [-6., 6.],
        [-0.4, 6.4],
    );
    if now {
        for i in 0..4 {
            let x = -3.9 + 2.6 * i as f32;
            s.rod(
                WHITE,
                Vec3::new(x, y + 0.2, 2.),
                Vec3::new(x, y + 0.2, -7.),
                0.05,
            );
        }
        for i in 0..14 {
            let p = Vec2::new(-5. + 10. * odd(i), -5. + 8. * odd(i + 9));
            s.block([162, 92, 66], [p.x, p.y, 0.34, 0.26], y - 0.1, y + 0.1);
        }
        folk(s, &[(-2., -2.), (2.6, 0.), (-5., 5.), (4., 6.)], y);
        for (x, z) in [(-14., 20.), (-8., 23.)] {
            tent(s, [226, 218, 196], Vec2::new(x, z), high(Vec2::new(x, z)));
        }
        for i in 0..3 {
            let p = Vec2::new(8. + 5. * i as f32, 26.);
            camel(s, p, 0.2, high(p));
        }
        return;
    }
    for i in 0..9 {
        let p = Vec2::new(-5.6 + 1.5 * i as f32, 1. + 2. * (odd(i) - 0.5));
        pot(s, p, high(p), 0.34 + 0.16 * odd(i + 4));
    }
    let fire = Vec2::new(5., 7.);
    for (r, v, c) in [(0.8, 1.1, [226, 122, 46]), (0.5, 1.8, [246, 192, 76])] {
        s.post(c, fire, &[(r, y - 0.2), (0., y + v)], 6);
    }
    for k in 0..7 {
        let q = fire + Vec2::from_angle(0.9 * k as f32) * 1.2;
        s.boulder([92, 82, 78], q, y - 0.2, 0.34);
    }
    for i in 0..5 {
        // You rub the grass seeds with a stone until they give up.
        let p = Vec2::new(-12. + 3.6 * i as f32, 11. + odd(i));
        s.block(
            [146, 126, 114],
            [p.x, p.y, 1.1, 0.7],
            high(p) - 0.2,
            high(p) + 0.3,
        );
        folk(s, &[(p.x, p.y + 1.1)], high(p));
    }
    folk(s, &[(-3., 3.), (0.6, 3.4), (7.4, 7.), (3., 9.)], y);
    for (x, z, h) in [(-28., 26., 7.), (30., 30., 6.), (-44., 10., 6.5)] {
        let p = Vec2::new(x, z);
        thorn(s, p, high(p), h);
    }
    for i in 0..6 {
        let p = Vec2::new(14. + 7. * i as f32, 46. + 6. * odd(i));
        let sheep = Beast {
            coat: [196, 146, 98],
            size: [1.4, 1., 0.46],
            horns: 0.5,
        };
        if inside(p, half, 0.84) {
            beast(s, sheep, p, 0.4, high(p));
        }
    }
}

/// A round pot. It's got a round bottom as well, so you can't put it down.
fn pot(s: &mut Site, p: Vec2, y: f32, r: f32) {
    s.post(
        [156, 88, 62],
        p,
        &[
            (0.5 * r, y - 0.1),
            (r, y + 0.7 * r),
            (0.8 * r, y + 1.3 * r),
            (0.9 * r, y + 1.5 * r),
        ],
        s.steps(9, 6, 4),
    );
}

/// Jobaria. It's as long as two buses. Its head's at `+x`.
pub(super) fn jobaria(s: &mut Site) {
    let dig = s.phase == Some("dig");
    let half = [108., 96.];
    let cliff = |p: Vec2| -p.y - 48. - 8. * (0.05 * p.x).sin() - 3. * (0.15 * p.x).sin();
    let hole = |p: Vec2| {
        if dig {
            ease(
                1.05,
                0.9,
                ((p - Vec2::new(0., 8.)) / Vec2::new(19., 9.)).length(),
            )
        } else {
            0.
        }
    };
    let high = |p: Vec2| {
        LOW + 2.2 - 1.5 * hole(p)
            + 15. * ease(0., 9., cliff(p))
            + 0.5 * slow(p, 0.07) * (1. - hole(p))
    };
    ground(s, half, [122, 108], high, |p, y, _| {
        let t = cliff(p);
        let sand = mix([232, 182, 126], [212, 152, 98], 0.5 + 0.8 * slow(p, 0.05));
        if t > 0. {
            // It was the bottom of a river. Now it's the top of a cliff.
            return mix([168, 86, 66], [222, 166, 122], ease(5., 16., y - LOW));
        }
        mix(sand, [172, 102, 80], 0.9 * hole(p))
    });
    let bone: Colour = [226, 206, 176];
    let y = high(Vec2::new(0., 8.));
    let sunk = if dig { 0.12 } else { -0.12 };
    // Neck, and then middle, and then tail, and then more tail.
    for i in 0..44 {
        let t = i as f32 / 43.;
        let x = 14. - 28. * t;
        let z = 8. + 2.4 * (4.6 * t).sin() - 1.;
        let r = if t < 0.3 {
            0.34 + 0.5 * t
        } else {
            0.52 * (1.06 - t) / 0.76
        };
        if dig || i % 4 == 0 {
            s.boulder(bone, Vec2::new(x, z), y + sunk - 0.2 * r, r.max(0.09) * 1.3);
        }
    }
    s.block(bone, [14.9, 7.2, 1., 0.6], y + sunk - 0.1, y + sunk + 0.6);
    if dig {
        for i in 0..11 {
            let x = 4.4 - 0.62 * i as f32;
            for d in [-1., 1.] {
                s.beam(
                    bone,
                    Vec3::new(x, y + 0.34, 8.8 + 0.3 * d),
                    Vec3::new(x - 0.5, y + 0.24, 8.8 + 2.7 * d),
                    0.17,
                );
            }
        }
        for (x, d) in [(3.6, -1.), (3.2, 1.), (-3.4, -1.), (-3., 1.)] {
            // A leg bone. You could hide behind it. They did, for a photo.
            s.beam(
                bone,
                Vec3::new(x, y + 0.35, 8.8 + 2.9 * d),
                Vec3::new(x + 1.9, y + 0.35, 8.8 + 5.2 * d),
                0.46,
            );
        }
        folk(
            s,
            &[(7., 5.), (-8., 11.), (0., 12.6), (10., 11.), (-12., 6.)],
            y,
        );
        for i in 0..9 {
            let p = Vec2::new(-22. + 3.4 * (i % 5) as f32, 24. + 3. * (i / 5) as f32);
            s.boulder(WHITE, p, high(p) - 0.2, 0.6 + 0.4 * odd(i));
        }
        for i in 0..7 {
            let p = Vec2::new(12. + 7. * (i % 4) as f32, 30. + 7. * (i / 4) as f32);
            tent(
                s,
                [[226, 218, 196], [92, 132, 156], [206, 142, 62]][i % 3],
                p,
                high(p),
            );
        }
        for i in 0..8 {
            let p = Vec2::new(-4. + 8. * odd(i), 22. + 6. * odd(i + 9));
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        // They said it was Jobar. He's a monster, and he's in all the stories, and that's his back.
        folk(
            s,
            &[(-3., 11.), (0., 12.), (4., 11.4)],
            high(Vec2::new(0., 12.)),
        );
        for i in 0..14 {
            let p = Vec2::new(-34. + 68. * odd(i), 26. + 22. * odd(i + 9));
            if i % 2 == 0 {
                camel(s, p, TAU * odd(i + 3), high(p));
            } else {
                let goat = Beast {
                    coat: [[226, 216, 196], [72, 60, 56]][(i / 2) % 2],
                    size: [0.95, 0.72, 0.3],
                    horns: 0.2,
                };
                beast(s, goat, p, TAU * odd(i + 3), high(p));
            }
        }
        for (x, z) in [(42., 40.), (50., 36.)] {
            let p = Vec2::new(x, z);
            s.ridged([142, 92, 70], [x, z, 6.4, 4.8], high(p) + 0.4, 1.8);
            for (a, b) in [(-3., -2.2), (3., -2.2), (-3., 2.2), (3., 2.2)] {
                s.block(
                    OAK,
                    [x + a, z + b, 0.14, 0.14],
                    high(p) - 0.3,
                    high(p) + 0.6,
                );
            }
        }
    }
    for i in 0..8 {
        let p = Vec2::new(-84. + 24. * i as f32, -26. + 9. * odd(i));
        if inside(p, half, 0.84) {
            thorn(s, p, high(p), 4. + 1.5 * odd(i + 2));
        }
    }
}

/// Bourzanga. The chiefs are at the top of the hill, under the stones, and the jars are at the bottom, and they're nobody's that anyone can remember.
pub(super) fn bourzanga(s: &mut Site) {
    let phase = s.phase.unwrap_or("jars");
    let half = [104., 94.];
    let hill = |p: Vec2| ((p - Vec2::new(0., -24.)) / Vec2::new(52., 42.)).length();
    let high = |p: Vec2| LOW + 1. + 11. * ease(1.15, 0.62, hill(p)) + 0.25 * slow(p, 0.07);
    ground(s, half, [84, 76], high, |p, _, steep| {
        let soil = mix([206, 142, 96], [182, 116, 78], 0.5 + 0.8 * slow(p, 0.06));
        mix(soil, [142, 88, 68], ease(0.15, 0.5, steep))
    });
    let clay: Colour = [172, 104, 74];
    for i in 0..17 {
        let p = Vec2::new(-26. + 6.4 * (i % 9) as f32, 44. + 6. * (i / 9) as f32);
        let y = high(p);
        if i % 2 == 0 {
            s.ring(tone(clay, i % 3 * 8 - 8), p, [0.5, 0.66], y - 0.4, y + 0.3);
            s.post([72, 54, 46], p, &[(0.52, y - 0.3), (0.52, y + 0.12)], 8);
        } else {
            // Two jars, mouth to mouth, and you go in the middle. It's like being a sweet.
            for d in [-0.8, 0.8] {
                s.boulder(
                    tone(clay, i % 3 * 8 - 8),
                    p + Vec2::new(d, 0.),
                    y - 0.35,
                    0.72,
                );
            }
        }
    }
    let n = match phase {
        "jars" => 0,
        "stones" => 64,
        _ => 109,
    };
    for i in 0..n {
        let (a, b) = (i % 12, i / 12);
        let p = Vec2::new(-22. + 4. * a as f32, -44. + 4.4 * b as f32);
        let p = p + Vec2::new(2. * odd(i) - 1., 2. * odd(i + 60) - 1.);
        // There's four black ones and two red ones. I don't know what they did.
        let c: Colour = match i {
            7 | 31 | 58 | 90 => [62, 58, 58],
            20 | 77 => [156, 86, 62],
            _ => [222, 216, 206],
        };
        let h = if i == 40 {
            1.51
        } else {
            0.6 + 0.7 * odd(i + 9)
        };
        s.taper(
            c,
            [p.x, p.y, 0.6, 0.36],
            high(p) - 0.4,
            high(p) + h,
            [0.36, 0.24],
        );
    }
    for i in 0..s.steps(26, 26, 14) {
        let a = TAU * i as f32 / 26.;
        let p = Vec2::from_angle(a) * Vec2::new(86., 77.);
        if p.y < 62. || p.x.abs() > 34. {
            thorn(s, p, high(p), 6. + 2. * odd(i));
        }
    }
    let tree = Vec2::new(-32., -24.);
    s.tree(tree, high(tree) - 0.3, 9.);
    match phase {
        "jars" => {
            for i in 0..8 {
                let p = Vec2::new(-26. + 7.4 * i as f32, 62. + 5. * odd(i));
                hut(s, p, high(p) - 0.1, 2.4);
            }
            for i in 0..18 {
                let p = Vec2::new(-20. + 40. * odd(i), 54. + 4. * odd(i + 8));
                folk(s, &[(p.x, p.y)], high(p));
            }
        }
        "stones" => {
            let shaft = Vec2::new(8., -14.);
            let y = high(shaft);
            s.ring([146, 92, 70], shaft, [1.2, 2.2], y - 0.4, y + 0.5);
            s.post([42, 34, 32], shaft, &[(1.25, y - 0.3), (1.25, y + 0.14)], 4);
            for i in 0..26 {
                let q = shaft + Vec2::from_angle(0.24 * i as f32) * (4.4 + 1.6 * (i % 2) as f32);
                folk(s, &[(q.x, q.y)], high(q));
            }
        }
        _ => {
            folk(
                s,
                &[(4., 4.), (6., 5.), (-12., 50.)],
                high(Vec2::new(5., 4.)),
            );
            for i in 0..6 {
                let p = Vec2::new(38. + 9. * (i % 3) as f32, 40. + 9. * (i / 3) as f32);
                s.block(
                    [206, 158, 116],
                    [p.x, p.y, 6.6, 5.],
                    high(p) - 0.5,
                    high(p) + 2.8,
                );
                s.ridged(TIN, [p.x, p.y, 7.2, 5.6], high(p) + 2.7, 0.9);
            }
        }
    }
}

/// Pobé-Mengao. The pictures are high up, where you can't reach, so somebody must have stood on somebody.
pub(super) fn pobe(s: &mut Site) {
    let carve = s.phase == Some("carved");
    let half = [102., 92.];
    let high = |p: Vec2| {
        LOW + 0.9 + 5. * ease(-2., -42., p.y + 5. * (0.06 * p.x).sin()) + 0.25 * slow(p, 0.07)
    };
    ground(s, half, [82, 74], high, |p, _, _| {
        let soil = mix([212, 156, 106], [186, 126, 84], 0.5 + 0.8 * slow(p, 0.06));
        mix(soil, [136, 146, 84], 0.5 * ease(0.1, 0.8, slow(p, 0.04)))
    });
    let rock: Colour = [122, 102, 94];
    let pale: Colour = [226, 196, 164];
    for (i, (x, z, l, h)) in [
        (-40., -14., 15., 9.),
        (-22., -21., 17., 12.),
        (-2., -16., 16., 10.5),
        (17., -22., 18., 14.),
        (38., -15., 15., 8.5),
    ]
    .into_iter()
    .enumerate()
    {
        let y = high(Vec2::new(x, z)) - 1.;
        s.taper(
            tone(rock, (i % 3) as i32 * 8 - 8),
            [x, z, l, 9.],
            y,
            y + h,
            [0.7 * l, 8.9],
        );
        s.boulder(
            tone(rock, 10 - (i % 3) as i32 * 6),
            Vec2::new(x - 1., z - 1.),
            y + h - 2.6,
            4.4,
        );
        let at = Vec3::new(x, y + 0.56 * h, z + 4.5);
        for (k, u) in [-0.24 * l, 0.06 * l, 0.27 * l].into_iter().enumerate() {
            let what: &[[f32; 4]] = [&HORSE[..], &ORYX, &MAN, &LADDER][(i + 2 * k + k * k) % 4];
            let v = 0.13 * h * [1., -0.6, 0.7][k];
            scratch(s, pale, at + Vec3::new(u, v, 0.), 1.25, what);
        }
    }
    for i in 0..s.steps(50, 34, 14) {
        let p = Vec2::new(-72. + 144. * odd(i), -8. - 44. * odd(i + 60));
        if inside(p, half, 0.84) && !(p.x.abs() < 50. && p.y > -26.) {
            let r = 1.2 + 2.4 * odd(i + 7);
            s.boulder(tone(rock, (i % 4) as i32 * 9 - 14), p, high(p) - 0.4 * r, r);
        }
    }
    for i in 0..4 {
        // These ones ring. You hit that one and it goes bong, and you hit that one and it goes bing.
        let p = Vec2::new(-14. + 7. * i as f32, 3. + odd(i));
        let y = high(p);
        for d in [-0.9, 0.9] {
            s.boulder(tone(rock, -12), p + Vec2::new(d, 0.), y - 0.3, 0.5);
        }
        s.block(tone(rock, 14), [p.x, p.y, 3.1, 0.9], y + 0.5, y + 0.95);
    }
    let g: Colour = [162, 142, 126];
    for i in 0..3 {
        let p = Vec2::new(18. + 5. * i as f32, 6. + 2. * odd(i));
        let y = high(p);
        // A game. You've got to have beans. The holes are two rows of six, and that's it, forever.
        s.block(g, [p.x, p.y, 2.6, 1.2], y - 0.4, y + 0.58);
        if s.near() {
            for k in 0..12 {
                let (a, b) = ((k % 6) as f32, (k / 6) as f32);
                s.block(
                    DARK,
                    [p.x - 1. + 0.4 * a, p.y - 0.3 + 0.6 * b, 0.24, 0.24],
                    y + 0.5,
                    y + 0.61,
                );
            }
        }
    }
    for i in 0..s.steps(22, 22, 12) {
        let p = Vec2::new(-84. + 168. * odd(i), 34. + 42. * odd(i + 20));
        if inside(p, half, 0.84) && p.x.abs() > 12. {
            thorn(s, p, high(p), 5. + 2. * odd(i));
        }
    }
    if carve {
        for (x, h) in [(-27., 4.6), (11., 5.2)] {
            let p = Vec2::new(x, -14.6);
            let y = high(p);
            for d in [-0.4, 0.4] {
                s.rod(
                    OAK,
                    Vec3::new(x + d, y - 0.2, -12.),
                    Vec3::new(x + d, y + h, -15.6),
                    0.08,
                );
            }
            s.figure([196, 102, 62], p, y + 0.55 * h, 1.7);
        }
        folk(
            s,
            &[
                (-14., 4.6),
                (-7., 4.8),
                (0., 4.8),
                (7., 4.6),
                (18., 8.),
                (20., 4.4),
                (-24., -8.),
            ],
            high(Vec2::new(0., 4.)),
        );
        for i in 0..9 {
            let p = Vec2::new(-34. + 9. * i as f32, 24. + 7. * odd(i));
            hut(s, p, high(p) - 0.1, 2.4);
        }
    } else {
        folk(
            s,
            &[(-3., 7.), (-1., 8.), (2., 7.4), (22., 9.)],
            high(Vec2::new(0., 7.)),
        );
        for i in 0..8 {
            let p = Vec2::new(-20. + 50. * odd(i), 18. + 9. * odd(i + 9));
            let goat = Beast {
                coat: [[226, 216, 196], [72, 60, 56], [166, 112, 76]][i % 3],
                size: [0.95, 0.72, 0.3],
                horns: 0.2,
            };
            beast(s, goat, p, TAU * odd(i + 3), high(p));
        }
    }
}

/// Dramandougou. It isn't pictures of anything. It's just lines, all over, and somebody meant every one of them.
pub(super) fn dramandougou(s: &mut Site) {
    let carve = s.phase == Some("carved");
    let half = [92., 84.];
    let high = |p: Vec2| {
        let t = p.y + 6. * (0.05 * p.x).sin();
        LOW + 0.9 + 0.35 * slow(p, 0.07) + 1.6 * ease(-12., -34., t)
    };
    ground(s, half, [74, 68], high, |p, _, _| {
        let soil = mix([202, 138, 92], [172, 142, 82], 0.5 + 0.9 * slow(p, 0.05));
        mix(soil, [112, 142, 72], 0.5 * ease(0., 0.8, slow(p, 0.06)))
    });
    let rock: Colour = [192, 132, 100];
    let line: Colour = [112, 70, 56];
    for (i, (x, z, l, h)) in [
        (-27., -12., 17., 8.),
        (-7., -17., 21., 11.),
        (16., -14., 20., 9.4),
        (35., -9., 14., 6.6),
    ]
    .into_iter()
    .enumerate()
    {
        let y = high(Vec2::new(x, z)) - 1.;
        // The stone's in layers, so it's got shelves.
        for k in 0..4 {
            let t = k as f32;
            let w = l - 1.1 * t + 0.9 * odd(i + k);
            s.block(
                tone(rock, (k as i32 * 3 + i as i32) % 4 * 8 - 12),
                [x + 0.8 * odd(i + 3 * k), z - 0.35 * t, w, 9.],
                y + 0.25 * h * t,
                y + 0.25 * h * (t + 1.),
            );
        }
        for k in 0..4 {
            let at = Vec3::new(
                x - 0.3 * l + 0.2 * l * k as f32 + 0.5,
                y + 0.25 * h * ((k % 2) as f32 + 1.5),
                z + 4.5 - 0.35 * ((k % 2) as f32 + 1.),
            );
            let what: &[[f32; 4]] = [&WIGGLE[..], &LADDER, &WIGGLE][(i + k) % 3];
            scratch(s, line, at, 0.11 * h, what);
        }
    }
    for i in 0..s.steps(70, 54, 26) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(80., 73.) * (0.35 + 0.63 * odd(i));
        let front = p.y > -28. && p.y < 46. && p.x.abs() < 48.;
        if !front {
            bush(s, p, high(p), 6. + 3.4 * odd(i + 3), i);
        }
    }
    let p = Vec2::new(-34., -36.);
    bush(s, p, high(p), 14., 2);
    if carve {
        for (x, z) in [(-27., -5.6), (-9., -10.4), (14., -7.4)] {
            let p = Vec2::new(x, z);
            folk(s, &[(x, z), (x + 2.4, z + 0.6)], high(p));
            s.boulder([122, 112, 106], p + Vec2::new(0.8, 0.9), high(p) - 0.1, 0.3);
        }
        for i in 0..7 {
            let p = Vec2::new(-30. + 10. * i as f32, 24. + 8. * odd(i));
            hut(s, p, high(p) - 0.1, 2.5);
        }
        folk(
            s,
            &[(-6., 14.), (-3., 15.), (8., 12.)],
            high(Vec2::new(0., 14.)),
        );
    } else {
        for i in 0..12 {
            let p = Vec2::new(-34. + 12. * (i % 6) as f32, 22. + 9. * (i / 6) as f32);
            let v = high(p);
            s.block([122, 156, 72], [p.x, p.y, 10., 1.3], v - 0.5, v + 0.6);
            s.block([142, 166, 82], [p.x, p.y + 3., 10., 1.3], v - 0.5, v + 0.58);
        }
        folk(
            s,
            &[(-8., 2.), (-5., 3.), (-2., 2.4), (1., 3.), (16., 4.)],
            high(Vec2::new(-4., 3.)),
        );
    }
}
