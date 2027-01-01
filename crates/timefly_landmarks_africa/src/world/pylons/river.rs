//! Three things to do with the river: ask it, borrow some, and live next to it.
use super::*;

/// The Nilometer on Roda: a square hole with a stick in it. You go down and ask the river how it is.
pub(super) fn gauge(s: &mut Site) {
    let roof = s.phase != Some("open");
    let pit = |p: Vec2| p.abs().max_element();
    let y = LOW + 7.;
    let high = |p: Vec2| LOW + 0.2 + 6.8 * ease(33., 20., (p / Vec2::new(1., 1.2)).length());
    ground(
        s,
        [52., 60.],
        [52, 60],
        |p| high(p) - 6.8 * ease(6.4, 5.4, pit(p)),
        |p, _, _| {
            if pit(p) < 6. {
                WATER
            } else {
                mix([146, 152, 92], sandy(p), 0.5 + 0.6 * slow(p, 0.2))
            }
        },
    );
    let c: Colour = [222, 204, 166];
    let water = LOW + if roof { 0.9 } else { 2.6 };
    for (a, b) in [
        ([-5.8, 0., 1.6, 13.2], 0),
        ([5.8, 0., 1.6, 13.2], 1),
        ([0., -5.8, 10., 1.6], 2),
        ([0., 5.8, 10., 1.6], 3),
    ] {
        s.block(tone(c, -4 * b), a, LOW - 0.2, y + 0.8);
    }
    s.block(WATER, [0., 0., 10., 10.], LOW - 0.2, water);
    for i in 0..14 {
        // Steps down the sides. You stop when your feet get wet, and that's the answer.
        let t = i as f32;
        let h = y - 0.44 * t;
        if h > water {
            s.block(tone(c, 8), [-4.5 + 0.64 * t, -4.5, 0.66, 1.], h - 0.5, h);
        }
    }
    s.block(c, [0., 0., 1.4, 1.4], LOW - 0.1, LOW + 0.8);
    s.post(
        [236, 230, 214],
        Vec2::ZERO,
        &[
            (0.5, LOW + 0.7),
            (0.46, y + 0.6),
            (0.7, y + 1.1),
            (0.7, y + 1.5),
        ],
        8,
    );
    for i in 0..s.steps(14, 10, 0) {
        let h = LOW + 1.1 + 0.46 * i as f32;
        s.post([122, 92, 72], Vec2::ZERO, &[(0.53, h), (0.53, h + 0.06)], 8);
    }
    s.block(OAK, [0., 0., 11., 0.5], y + 1.5, y + 2.);
    if roof {
        for d in [-1., 1.] {
            for u in [-5.6, -1.9, 1.9, 5.6] {
                s.block(c, [u, 5.8 * d, 0.9, 0.9], y + 0.7, y + 4.4);
                s.block(c, [5.8 * d, u, 0.9, 0.9], y + 0.7, y + 4.4);
            }
            s.block(c, [0., 5.8 * d, 13.2, 1.5], y + 4.4, y + 5.4);
            s.block(c, [5.8 * d, 0., 1.5, 10.4], y + 4.4, y + 5.4);
        }
        s.post(
            [112, 122, 126],
            Vec2::ZERO,
            &[(7.4, y + 5.3), (5.2, y + 7.4), (0., y + 16.)],
            12,
        );
        folk(s, &[(9., 2.), (10.2, 3.), (1., 11.)], y);
    } else {
        // That's the man who reads it. If it's sixteen he's allowed to shout.
        folk(
            s,
            &[(8., 0.), (9.4, 1.4), (10., -1.), (2., 9.), (-9., 3.)],
            y,
        );
    }
    for (x, z) in [(14., 14.), (-15., 12.), (-13., -15.), (16., -12.)] {
        let p = Vec2::new(x, z);
        palm(s, p, high(p) - 0.1, 8. + 0.1 * x);
    }
}

/// Four wheels in a canal. Nobody's pushing. The water lifts the water. The canal runs along `x`.
pub(super) fn wheels(s: &mut Site) {
    let old = s.phase == Some("wheels");
    let high = |p: Vec2| LOW + 0.2 + 1.8 * ease(6., 9., p.y.abs()) + 0.1 * slow(p, 0.1);
    ground(s, [60., 40.], [60, 60], high, |p, _, _| {
        if p.y.abs() < 6.6 {
            mix(WATER, [92, 132, 112], 0.5 + 0.5 * slow(p, 0.3))
        } else if old {
            mix([112, 142, 72], [152, 156, 86], 0.5 + 0.6 * slow(p, 0.15))
        } else {
            mix([186, 172, 146], [122, 142, 82], 0.5 + 0.9 * slow(p, 0.09))
        }
    });
    let y = LOW + 2.;
    let c: Colour = if old {
        [196, 176, 138]
    } else {
        [172, 162, 146]
    };
    for i in 0..4 {
        let x = -12. + 8. * i as f32;
        for z in [-6.6, -3.4] {
            s.block(c, [x, z, 2.2, 0.8], LOW - 0.1, LOW + 3.6);
            s.block(c, [x - 2.6, z, 3., 0.8], LOW - 0.1, LOW + 2.2);
        }
        wheel(s, Vec3::new(x, LOW + 2.9, -5.), 2.4, old, 0.2 * i as f32);
        // It tips out up there, and it runs off down the trough to somebody's beans.
        s.block(OAK, [x, -8.6, 0.9, 3.2], LOW + 4.1, LOW + 4.3);
    }
    s.block(c, [1., -10.6, 32., 1.1], LOW, LOW + 4.1);
    s.block(WATER, [1., -10.6, 32., 0.6], LOW + 3.9, LOW + 4.16);
    for i in 0..s.steps(16, 11, 5) {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(-42. + 84. * odd(i), side * (16. + 11. * odd(i + 20)));
        palm(s, p, high(p), 7. + 4. * odd(i + 40));
    }
    folk(s, &[(4., 10.), (5.4, 10.6), (-9., 11.)], y);
    if old {
        let p = Vec2::new(14., 13.);
        super::super::rift::cow(s, p, 0.4, high(p), 1);
    }
}

/// One wheel, black with tar, groaning. It faces along `z`.
fn wheel(s: &mut Site, at: Vec3, r: f32, old: bool, turn: f32) {
    let c: Colour = if old { [112, 82, 58] } else { [66, 56, 50] };
    let n = s.steps(16, 12, 8);
    let on = |i: usize, r: f32, z: f32| {
        let a = turn + TAU * i as f32 / n as f32;
        at + Vec3::new(r * a.cos(), r * a.sin(), z)
    };
    for z in [-0.5, 0.5] {
        for i in 0..n {
            s.rod(c, on(i, r, z), on(i + 1, r, z), 0.12);
            if i % 2 == 0 {
                s.rod(c, on(i, 0.1, z), on(i, r, z), 0.08);
            }
        }
    }
    for i in 0..n {
        s.rod(tone(c, 20), on(i, r, -0.5), on(i, r, 0.5), 0.15);
    }
    s.beam(c, at - Vec3::Z * 1.9, at + Vec3::Z * 1.9, 0.2);
}

/// The Amasyali house in Rosetta: red bricks and black bricks, taking turns. The front's at `+z`.
pub(super) fn house(s: &mut Site) {
    let now = s.phase == Some("now");
    ground(
        s,
        [44., 40.],
        [36, 32],
        |p| LOW + 0.2 + 0.1 * slow(p, 0.1),
        |p, _, _| mix([196, 172, 136], [172, 152, 122], 0.5 + 0.6 * slow(p, 0.2)),
    );
    let y = LOW + 0.3;
    tall(s, [0., 0., 13., 11.], y, 4, [162, 82, 62]);
    tall(s, [-12.6, -1.4, 10.6, 10.], y, 3, [152, 88, 68]);
    if !now {
        tall(s, [12.6, -1., 10.4, 10.], y, 3, [168, 92, 66]);
    }
    for (x, z) in [(20., 8.), (-21., 9.)] {
        palm(s, Vec2::new(x, z), y, 9.);
    }
    folk(s, &[(2., 9.), (3.4, 10.), (-6., 10.)], y);
    if now {
        folk(s, &[(12., 9.), (13.4, 8.4), (11., 7.6)], y);
    } else {
        // Sacks of rice. That's what it's all been built out of, if you think about it.
        for i in 0..6 {
            s.post(
                [226, 206, 166],
                Vec2::new(6. + 1. * (i % 3) as f32, 7. + 0.9 * (i / 3) as f32),
                &[(0.42, y), (0.5, y + 0.5), (0.2, y + 0.95)],
                8,
            );
        }
    }
}

/// A house that gets a bit wider every time it goes up a floor.
fn tall(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, floors: usize, brick: Colour) {
    let black: Colour = [72, 60, 56];
    let white: Colour = [226, 218, 200];
    for f in 0..floors {
        let out = 0.35 * f as f32;
        let [lo, hi] = [3.7 * f as f32, 3.7 * (f + 1) as f32].map(|h| y + h);
        let front = z + 0.5 * w + out;
        s.block(
            brick,
            [x, z + 0.5 * out, l, w + out],
            lo - if f == 0 { 0.4 } else { 0. },
            hi,
        );
        s.block(OAK, [x, front + 0.02, l + 0.1, 0.24], hi - 0.2, hi);
        if s.near() {
            for k in 0..4 {
                let h = lo + 0.35 + 0.84 * k as f32;
                s.patch(
                    black,
                    Vec3::new(x, h, front + 0.02),
                    Vec2::Y,
                    [-0.49 * l, 0.49 * l],
                    [0., 0.28],
                );
                s.patch(
                    white,
                    Vec3::new(x, h + 0.3, front + 0.02),
                    Vec2::Y,
                    [-0.49 * l, 0.49 * l],
                    [0., 0.07],
                );
            }
        }
        if f == 0 {
            s.block(
                tone(white, -10),
                [x + 0.2 * l, front + 0.1, 2.6, 0.3],
                y,
                y + 3.1,
            );
            s.block(DARK, [x + 0.2 * l, front + 0.2, 1.5, 0.3], y, y + 2.4);
            continue;
        }
        for d in [-1., 0., 1.] {
            // Windows made of little turned bits of wood. You can look out and it's nobody's business.
            let u = x + 0.3 * l * d;
            let deep = if d == 0. { 1.2 } else { 0.4 };
            s.block(
                [132, 92, 62],
                [u, front + 0.5 * deep, 1.9, deep],
                lo + 0.9,
                lo + 2.9,
            );
            s.block(
                tone([132, 92, 62], -26),
                [u, front + deep + 0.02, 1.5, 0.08],
                lo + 1.2,
                lo + 2.6,
            );
        }
    }
    let top = y + 3.7 * floors as f32;
    s.block(
        tone(brick, 10),
        [x, z - 0.3 * w, 0.5 * l, 0.3 * w],
        top,
        top + 2.2,
    );
}
