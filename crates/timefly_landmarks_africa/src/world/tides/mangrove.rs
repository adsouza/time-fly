//! The Sundarbans, which is a wood that's standing in the sea, with somebody stripy in it.
use super::*;

const RIVER: Colour = [142, 138, 114];
const MUD: Colour = [136, 122, 98];

/// A mangrove: a tree on its fingertips.
fn mangrove(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark = [122, 106, 88];
    s.post(
        bark,
        p,
        &[(0.04 * h, lo + 0.1 * h), (0.025 * h, lo + 0.7 * h)],
        5,
    );
    if s.full() {
        for k in 0..5 {
            let a = Vec2::from_angle(TAU * k as f32 / 5. + i as f32);
            s.rod(
                bark,
                point(p, lo + 0.22 * h),
                point(p + 0.17 * h * a, lo - 0.2),
                0.05,
            );
        }
    }
    let c = tone([82, 112, 60], (30. * odd(i + 77)) as i32 - 15);
    s.boulder(c, p, lo + 0.7 * h, 0.34 * h);
    if s.near() {
        let q = p + 0.2 * h * Vec2::from_angle(2.7 * i as f32);
        s.boulder(tone(c, 9), q, lo + 0.56 * h, 0.24 * h);
    }
}

/// The wood, and the spikes that come up out of the mud so that it can breathe.
fn wood(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    high: impl Fn(Vec2) -> f32,
    ok: impl Fn(Vec2) -> bool,
) {
    for i in 0..s.steps(n, 2 * n / 3, n / 3) {
        let p = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 1011) - 1.) * Vec2::from(half);
        if ok(p) && (p / Vec2::from(half)).length() < 0.78 {
            mangrove(s, p, high(p) + 0.4, 6. + 6. * odd(i + 2011), i);
        }
    }
    for i in 0..s.steps(500, 0, 0) {
        let p = Vec2::new(2. * odd(i + 21) - 1., 2. * odd(i + 1521) - 1.) * Vec2::from(half);
        if ok(p) && p.length() < 50. {
            let y = high(p) + LOW - 0.3;
            s.block([112, 98, 80], [p.x, p.y, 0.07, 0.07], y, y + 0.5);
        }
    }
}

/// A tiger. It can swim. It's got eyes on the front, so it's always looking at you.
fn tiger(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let coat = [222, 142, 62];
    let size = [1.9, 1., 0.5];
    beast(
        s,
        Beast {
            coat,
            size,
            horns: 0.,
        },
        p,
        turn,
        lo,
    );
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        for i in 0..6 {
            let x = -0.8 + 0.3 * i as f32;
            s.block(SOOT, [x, 0., 0.09, 0.53], lo + 0.56, lo + 1.02);
        }
        s.rod(
            coat,
            Vec3::new(-0.95, lo + 0.9, 0.),
            Vec3::new(-1.8, lo + 0.5, 0.2),
            0.05,
        );
        s.rod(
            coat,
            Vec3::new(-1.8, lo + 0.5, 0.2),
            Vec3::new(-2.1, lo + 0.9, 0.2),
            0.05,
        );
        s.block(FEATHER, [1.54, 0., 0.06, 0.2], lo + 0.86, lo + 1.02);
    });
}

const DEER: Beast = Beast {
    coat: [192, 128, 76],
    size: [1.1, 0.85, 0.36],
    horns: 0.4,
};

/// A thin wooden boat with a cover on.
fn boat(s: &mut Site, p: Vec2, turn: f32, who: &[(f32, f32)]) {
    s.placed(p, turn, |s| {
        s.taper(OAK, [0., 0., 6., 1.], LOW - 0.2, LOW + 0.5, [9., 1.5]);
        s.post(
            THATCH,
            Vec2::new(-0.6, 0.),
            &[(0.7, LOW + 0.4), (0.76, LOW + 1.1), (0.4, LOW + 1.5)],
            8,
        );
        folk(s, who, LOW + 0.3);
    });
}

/// The temple at Shekhertek, `gone` of the way to not being one. Its door's at `+z`.
fn shrine(s: &mut Site, g: f32, gone: bool) {
    let c = if gone { tone(BRICK, -22) } else { BRICK };
    s.block(tone(c, -10), [0., 0., 10.4, 10.4], g - 1.6, g + 0.8);
    // Four walls, each with a pointed hole in it for looking out of.
    for (i, a) in [0., PI / 2., PI, 1.5 * PI].into_iter().enumerate() {
        s.placed(Vec2::ZERO, a, |s| {
            for x in [-2.9, 2.9] {
                s.block(c, [x, 3.7, 2.8, 1.2], g + 0.7, g + 5.);
            }
            s.block(c, [0., 3.7, 3.1, 1.2], g + 3.4, g + 5.);
            for (w, h) in [(0.9, 3.), (0.5, 3.24)] {
                for x in [-1., 1.] {
                    s.block(
                        tone(c, -8),
                        [x * (1.5 - 0.5 * w), 3.7, w * 0.4, 1.1],
                        g + h - 0.5,
                        g + 3.5,
                    );
                }
            }
            for k in 0..5 {
                let x = -3.6 + 1.8 * k as f32;
                if k != 2 {
                    s.block(tone(c, 14), [x, 4.34, 0.8, 0.12], g + 1.6, g + 2.7);
                    s.block(tone(c, 14), [x, 4.34, 0.8, 0.12], g + 3.2, g + 4.2);
                }
            }
        });
        // The top of the wall bends, like a bamboo house that's been rained on.
        if !gone || i != 1 {
            s.placed(Vec2::ZERO, i as f32 * PI / 2., |s| {
                for k in 0..7 {
                    let x = -3.9 + 1.3 * k as f32;
                    let up = 0.7 * (1. - (x / 4.4).powi(2));
                    s.block(c, [x, 3.9, 1.34, 1.1], g + 4.9, g + 5.3 + up);
                }
            });
        }
    }
    let ring: &[(f32, f32)] = &[
        (4.2, 5.),
        (4., 5.9),
        (3.4, 7.),
        (2.2, 7.9),
        (0.9, 8.4),
        (0., 8.6),
    ];
    let ring: Vec<(f32, f32)> = ring.iter().map(|&(r, y)| (r, g + y)).collect();
    s.post(tone(c, 6), Vec2::ZERO, &ring, 14);
    if gone {
        // There's a tree on it. It's holding it down, or up.
        for a in [0.4f32, 1.5, 2.6, 4.2] {
            let v = Vec2::from_angle(a);
            s.rod(
                [142, 126, 104],
                Vec3::new(0.4, g + 8.4, 0.),
                point(4.1 * v, g + 4.8),
                0.16,
            );
            s.rod(
                [142, 126, 104],
                point(4.1 * v, g + 4.8),
                point(4.7 * v, g + 0.4),
                0.13,
            );
        }
        s.post(
            [142, 126, 104],
            Vec2::new(0.4, 0.),
            &[(0.4, g + 8.2), (0.26, g + 11.)],
            6,
        );
        s.boulder(LEAF, Vec2::new(0.4, 0.), g + 11.6, 2.4);
        s.boulder(tone(LEAF, 9), Vec2::new(-1., 1.2), g + 10.6, 1.6);
    } else {
        s.rod(
            [206, 172, 92],
            Vec3::new(0., g + 8.4, 0.),
            Vec3::new(0., g + 10., 0.),
            0.12,
        );
    }
}

/// Shekhertek: a temple a very long way into the wood. The creek's at `+x`.
pub(super) fn shekhertek(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let half = [130., 110.];
    let creek = |p: Vec2| (p.x - 62. - 9. * (0.05 * p.y).sin()).abs() - 11.;
    let high = |p: Vec2| {
        let bank = 1.2 * ease(0., 7., creek(p));
        bank + 1.1 * ease(26., 12., p.length()) * f32::from(u8::from(phase != "quiet"))
            + 0.14 * (0.3 * p.x).sin() * (0.27 * p.y).cos()
    };
    ground(s, half, [96, 82], high, |p, _, _| {
        let d = creek(p);
        if d < 0. {
            RIVER
        } else {
            let green = 0.5 + 0.5 * (0.12 * p.x + 0.1 * p.y).sin();
            let c = mix(MUD, [112, 118, 72], 0.7 * green * ease(3., 12., d));
            if phase == "temple" && p.length() < 24. {
                [172, 156, 112]
            } else {
                c
            }
        }
    });
    let road = |p: Vec2| p.y.abs() < 5. && p.x > 4. && p.x < 52.;
    let clear = match phase {
        "quiet" => 0.,
        "temple" => 25.,
        _ => 8.6,
    };
    wood(s, half, 620, high, |p| {
        creek(p) > 1.5 && p.length() > clear && (phase == "quiet" || phase == "left" || !road(p))
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let g = hi(Vec2::new(5., 5.));
    for i in 0..7 {
        let p = Vec2::new(-24. + 7. * odd(i), 14. + 13. * odd(i + 40));
        beast(s, DEER, p, TAU * odd(i + 80), hi(p));
    }
    match phase {
        "quiet" => {
            tiger(s, Vec2::new(48., 12.), 0.4, hi(Vec2::new(48., 12.)));
        }
        "temple" => {
            shrine(s, g, false);
            s.block([186, 122, 92], [30., 0., 40., 2.6], g - 1.4, g + 0.1);
            boat(s, Vec2::new(60., 10.), 1.4, &[(2., 0.), (-2.6, 0.)]);
            boat(s, Vec2::new(63., -14.), 1.6, &[(2., 0.)]);
            folk(s, &[(14., 0.5), (18., -0.4), (3., 9.), (-3., 10.)], g + 0.1);
            for i in 0..3 {
                let p = Vec2::new(-15., -12. + 11. * i as f32);
                house(
                    s,
                    [[186, 156, 112], THATCH],
                    [p.x, p.y, 6., 4.4],
                    g - 0.3,
                    2.2,
                );
            }
        }
        _ => {
            shrine(s, g, true);
            if phase == "left" {
                tiger(s, Vec2::new(1.5, 8.), 0.5, g - 0.2);
            } else {
                // A path on legs, a yard up. The tigers go underneath.
                for i in 0..11 {
                    let x = 9. + 4.3 * i as f32;
                    s.block([192, 188, 180], [x, 0., 4.3, 1.9], g + 1.1, g + 1.3);
                    for z in [-0.9, 0.9] {
                        s.block([176, 172, 164], [x, z, 0.24, 0.24], g - 2., g + 1.2);
                        s.block([102, 132, 102], [x, z, 4.3, 0.07], g + 2.1, g + 2.2);
                        s.block([102, 132, 102], [x - 2., z, 0.09, 0.09], g + 1.2, g + 2.2);
                    }
                }
                lookout(s, Vec2::new(30., -9.), hi(Vec2::new(30., -9.)));
                folk(
                    s,
                    &[(14., 0.3), (17., -0.3), (19., 0.4), (40., 0.)],
                    g + 1.3,
                );
                boat(s, Vec2::new(60., 6.), 1.4, &[(2., 0.)]);
                tiger(s, Vec2::new(-14., -13.), 0.7, hi(Vec2::new(-14., -13.)));
            }
        }
    }
}

/// A tower for looking for tigers from. They've seen you already.
fn lookout(s: &mut Site, p: Vec2, lo: f32) {
    s.placed(p, 0., |s| {
        let c = [206, 200, 186];
        for x in [-2., 2.] {
            for z in [-2., 2.] {
                s.block(c, [x, z, 0.44, 0.44], lo - 1., lo + 12.6);
            }
        }
        for y in [4., 8.] {
            s.block(tone(c, -12), [0., 0., 4.6, 4.6], lo + y, lo + y + 0.26);
        }
        s.block([112, 142, 112], [0., 0., 5.4, 5.4], lo + 12.5, lo + 12.9);
        for k in 0..2 {
            let y = lo + 4. * k as f32;
            for i in 0..9 {
                let x = if k == 0 {
                    -1.7 + 0.42 * i as f32
                } else {
                    1.7 - 0.42 * i as f32
                };
                let up = y + 0.44 * (i + 1) as f32;
                s.block(c, [x, 2.7, 0.44, 0.9], up - 0.16, up);
            }
        }
        for a in [0., PI / 2., PI, 1.5 * PI] {
            s.placed(Vec2::ZERO, a, |s| {
                s.block([112, 142, 112], [0., 2.24, 4.6, 0.1], lo + 9.1, lo + 9.3);
            });
        }
        folk(s, &[(0.6, 1.4), (-0.8, 1.5)], lo + 8.26);
    });
}

/// Netidhopani: a heap of bricks, a pond and a tower, and a net. The river's at `-z`.
pub(super) fn netidhopani(s: &mut Site) {
    let phase = s.phase.unwrap_or("tower");
    let half = [130., 110.];
    let bank = |p: Vec2| p.y + 52. + 6. * (0.05 * p.x).sin();
    let pond = |p: Vec2| ((p - Vec2::new(24., 14.)) / Vec2::new(13., 10.)).length();
    let high = |p: Vec2| {
        let mound = if phase == "quiet" {
            0.
        } else {
            1.6 * ease(17., 6., (p + Vec2::new(8., 0.)).length())
        };
        let y = 1.3 * ease(0., 8., bank(p)) + mound;
        if phase == "tower" {
            y * ease(0.86, 1.12, pond(p)) + 0.5 * ease(1.12, 0.9, pond(p))
        } else {
            y
        }
    };
    ground(s, half, [96, 82], high, |p, _, _| {
        if bank(p) < 0. {
            RIVER
        } else if phase == "tower" && pond(p) < 0.92 {
            [96, 128, 112]
        } else {
            let green = 0.5 + 0.5 * (0.14 * p.x - 0.1 * p.y).sin();
            mix(MUD, [116, 122, 74], 0.8 * green * ease(4., 14., bank(p)))
        }
    });
    let open = |p: Vec2| match phase {
        "quiet" => false,
        "temple" => p.x.abs() < 36. && p.y < 30.,
        "ruin" => (p + Vec2::new(8., 0.)).length() < 8.,
        _ => p.x.abs() < 44. && p.y < 34.,
    };
    wood(s, half, 620, high, |p| bank(p) > 2. && !open(p));
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let g = hi(Vec2::new(-8., 0.)) - 0.2;
    match phase {
        "quiet" => {
            // It's halfway across. Only its head's out.
            tiger(s, Vec2::new(10., -64.), 0.2, LOW - 0.8);
        }
        "temple" => {
            net_temple(s, g, &hi);
        }
        _ => {
            // It isn't very much. It's a good deal for bricks that nobody's told to stay.
            for i in 0..4 {
                let a = PI / 2. * i as f32;
                let v = Vec2::from_angle(a) * 3.;
                let p = Vec2::new(-8., 0.) + v;
                let top = [2.2, 1.1, 1.7, 0.8][i];
                let size = if i % 2 == 0 { [1.1, 6.4] } else { [6.4, 1.1] };
                s.broken(
                    tone(BRICK, -16),
                    [p.x, p.y, size[0], size[1]],
                    g - 1.4,
                    1.4 + top,
                );
            }
            for i in 0..s.steps(70, 30, 0) {
                let a = Vec2::from_angle(TAU * odd(i + 5)) * (2. + 8. * odd(i + 205));
                let p = Vec2::new(-8., 0.) + a;
                s.block(
                    tone(BRICK, (30. * odd(i)) as i32 - 26),
                    [p.x, p.y, 0.6, 0.4],
                    hi(p) - 0.3,
                    hi(p) + 0.24,
                );
            }
            tree(s, LEAF, Vec2::new(-10.4, 1.), g, 8.);
            if phase == "ruin" {
                tiger(s, Vec2::new(-3., 6.), 0.9, hi(Vec2::new(-3., 6.)));
            } else {
                let p = Vec2::new(4., 16.);
                lookout(s, p, hi(p));
                // The people are inside the net and the tiger isn't. It's the wrong way round from a zoo.
                net_fence(s, &hi);
                s.block([176, 160, 132], [-2., -46., 2.4, 30.], 1.6, 1.9);
                for i in 0..6 {
                    s.block(OAK, [-2., -34. - 5. * i as f32, 2.6, 0.3], -0.6, 1.7);
                }
                house(
                    s,
                    [[206, 200, 172], [152, 92, 74]],
                    [-28., -12., 10., 6.],
                    hi(Vec2::new(-28., -12.)) + 0.3,
                    2.8,
                );
                folk(s, &[(-2., -36.), (-2., -44.), (-18., -4.), (10., 24.)], 1.9);
                boat(s, Vec2::new(4., -58.), 0.1, &[(2., 0.), (-2.6, 0.)]);
                tiger(s, Vec2::new(34., 42.), -1.9, hi(Vec2::new(34., 42.)));
                for i in 0..5 {
                    let p = Vec2::new(16. + 5. * i as f32, 30. + 3. * odd(i));
                    beast(s, DEER, p, TAU * odd(i + 80), hi(p));
                }
            }
        }
    }
}

fn net_temple(s: &mut Site, g: f32, hi: &dyn Fn(Vec2) -> f32) {
    s.placed(Vec2::new(-8., 0.), PI, |s| {
        s.block(tone(BRICK, -8), [0., 0., 9., 9.], g - 1.6, g + 0.8);
        s.block(BRICK, [0., 0., 7., 7.], g + 0.7, g + 5.4);
        let tall: Vec<(f32, f32)> = [
            (4.4, 5.3),
            (4.2, 8.),
            (3.4, 11.),
            (2.2, 13.2),
            (0.8, 14.2),
            (0.8, 14.9),
            (0., 15.2),
        ]
        .iter()
        .map(|&(r, y)| (r, g + y))
        .collect();
        s.post(tone(BRICK, 6), Vec2::ZERO, &tall, 12);
        pane(s, SOOT, Vec3::new(0., g + 0.8, 3.5), Vec2::Y, [1.6, 2.8]);
        for i in 0..3 {
            s.block(
                tone(BRICK, -8),
                [0., 5. + 0.7 * i as f32, 3., 0.7],
                g - 1.4,
                g + 0.56 - 0.24 * i as f32,
            );
        }
    });
    for (x, z) in [(14., 6.), (22., -6.), (12., -18.), (-28., 12.)] {
        let y = hi(Vec2::new(x, z));
        house(s, [[186, 156, 112], THATCH], [x, z, 6.4, 4.6], y, 2.2);
    }
    boat(s, Vec2::new(-4., -58.), 0.2, &[(2., 0.), (-2.6, 0.)]);
    boat(s, Vec2::new(14., -61.), -0.1, &[(2., 0.)]);
    folk(
        s,
        &[(-6., -12.), (-9., -14.), (4., -20.), (16., 12.)],
        hi(Vec2::new(4., -18.)),
    );
}

fn net_fence(s: &mut Site, hi: &dyn Fn(Vec2) -> f32) {
    for i in 0..26 {
        let (x, z, along) = match i {
            0..=15 => (-42. + 5.6 * i as f32, 34., true),
            16..=20 => (-43., 31. - 13. * (i - 16) as f32, false),
            _ => (44., 31. - 13. * (i - 21) as f32, false),
        };
        let y = hi(Vec2::new(x, z));
        s.block(OAK, [x, z, 0.2, 0.2], y - 0.8, y + 3.);
        let size = if along { [5.6, 0.05] } else { [0.05, 13.] };
        let mid = if along { [x + 2.8, z] } else { [x, z - 6.5] };
        for h in [0.8, 1.7, 2.6] {
            s.block(
                [122, 142, 172],
                [mid[0], mid[1], size[0], size[1]],
                y + h,
                y + h + 0.08,
            );
        }
    }
}
