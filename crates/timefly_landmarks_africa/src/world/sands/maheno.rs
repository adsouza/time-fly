//! The Maheno, on the beach at K'gari. She was going to Osaka to be made into other things, and she got off
//! early. `+x` is her nose and `+z` is the sea.
use super::*;

const BEACH: Colour = [234, 216, 178];
const SEA: Colour = [82, 158, 168];
const FOAM: Colour = [240, 244, 242];
const HULL: Colour = [92, 72, 64];
const RUST: Colour = [150, 84, 56];
const HOUSE: Colour = [206, 198, 182];

pub(super) fn wreck(s: &mut Site) {
    let phase = s.phase.unwrap_or("rust");
    s.block(BEACH, [0., -6., 230., 58.], -6., LOW);
    s.block(FOAM, [0., 24., 230., 8.], -6., LOW + 0.04);
    s.block(SEA, [0., 54., 230., 58.], -6., LOW - 0.22);
    for i in 0..s.steps(30, 18, 8) {
        let x = -112. + 224. * odd(i);
        let r = 5. + 5. * odd(i + 40);
        s.boulder(
            [[112, 134, 84], [226, 208, 168]][i % 2],
            Vec2::new(x, -40. - 5. * odd(i + 80)),
            LOW - 0.4,
            r,
        );
    }
    s.block([226, 208, 168], [0., -44., 230., 22.], -6., 3.4);
    for i in 0..5 {
        let z = 34. + 11. * i as f32;
        s.block(
            FOAM,
            [-30. + 26. * odd(i + 9), z, 90. + 60. * odd(i), 1.6],
            -5.,
            LOW + 0.02,
        );
    }
    match phase {
        "ashore" => {
            ship(s, 0.07);
            folk(
                s,
                &[
                    (-30., -12.),
                    (-26., -13.),
                    (12., -12.),
                    (16., -14.),
                    (18., -12.),
                ],
                LOW,
            );
            // A bride. Somebody'd said the church was a long way off.
            s.post(
                FOAM,
                Vec2::new(22., -13.),
                &[
                    (0.8, LOW - 0.1),
                    (0.24, LOW + 1.2),
                    (0.16, LOW + 1.6),
                    (0., LOW + 1.75),
                ],
                8,
            );
        }
        "holes" => {
            for (a, b, tilt, drop) in [(-52., 3., -0.05, 1.6), (4., 58., 0.06, 2.6)] {
                hulk(s, [a, b], 7.4 - drop, tilt, 0.24);
            }
            for x in [-30., -6.] {
                s.block(tone(HOUSE, -40), [x, 0., 15., 9.], 5., 8.6);
            }
            folk(s, &[(-20., -13.), (-14., -14.), (34., -12.)], LOW);
        }
        _ => {
            for (a, b, h, tilt) in [
                (-54., -20., 3.2, 0.03),
                (-14., 18., 4.6, -0.04),
                (26., 58., 5.2, 0.08),
            ] {
                hulk(s, [a, b], h, tilt, 0.52);
            }
            folk(
                s,
                &[(-24., -14.), (8., -13.), (12., -15.), (44., -14.)],
                LOW,
            );
            // A dingo, who lives here, and has seen it.
            if s.near() {
                s.block([206, 158, 96], [28., -17., 1., 0.36], LOW + 0.35, LOW + 0.7);
                s.block(
                    [206, 158, 96],
                    [28.6, -17., 0.4, 0.26],
                    LOW + 0.6,
                    LOW + 0.92,
                );
                for (x, z) in [(27.6, -17.1), (28.4, -17.1), (28.4, -16.9), (27.6, -16.9)] {
                    s.block([206, 158, 96], [x, z, 0.1, 0.1], LOW - 0.1, LOW + 0.4);
                }
            }
        }
    }
}

/// How wide the ship is, from the middle to one side, `x` along.
fn beam(x: f32) -> f32 {
    7.6 * (1. - ((x.abs() - 24.).max(0.) / 37.).powi(2)).max(0.02)
}

/// All of her, leaning over a bit.
fn ship(s: &mut Site, lean: f32) {
    let n = s.steps(20, 14, 9);
    let at = |i: usize| -60. + 120. * i as f32 / n as f32;
    let turn = |y: f32, z: f32| Vec2::new(y - z * lean, z + y * lean);
    for i in 0..n {
        let [a, b] = [at(i), at(i + 1)];
        for side in [-1., 1.] {
            for (c, lo, hi) in [(RUST, -0.4, 2.6), ([58, 62, 66], 2.6, 8.)] {
                let q = [(a, lo), (b, lo), (b, hi), (a, hi)].map(|(x, y)| {
                    let v = turn(y, side * beam(x));
                    Vec3::new(x, v.x, v.y)
                });
                face(s.m.part(c), &q, Vec3::Z * side);
            }
        }
        let deck = [(a, -1.), (b, -1.), (b, 1.), (a, 1.)].map(|(x, k)| {
            let v = turn(7.9, k * beam(x));
            Vec3::new(x, v.x, v.y)
        });
        face(s.m.part([176, 148, 112]), &deck, Vec3::Y);
    }
    let shift = |y: f32| y * lean;
    for (x, l, w, lo, hi) in [
        (-4., 66., 11., 7.6, 10.6),
        (0., 48., 9., 10.5, 13.2),
        (20., 10., 10., 13., 15.4),
    ] {
        s.block(HOUSE, [x, shift(lo + 1.), l, w], lo, hi);
        if s.near() {
            let count = (l / 2.4) as usize;
            for i in 0..count {
                let u = x + l * ((i as f32 + 0.5) / count as f32 - 0.5);
                for side in [-1., 1.] {
                    let z = shift(lo + 1.) + side * (0.5 * w + 0.03);
                    s.block([72, 88, 98], [u, z, 0.9, 0.08], lo + 1.1, lo + 2.);
                }
            }
        }
    }
    for x in [-9., 7.] {
        s.beam(
            [168, 62, 50],
            Vec3::new(x, 13., shift(13.)),
            Vec3::new(x - 1.4, 21.4, shift(21.4)),
            1.7,
        );
        s.beam(
            [46, 46, 48],
            Vec3::new(x - 1.4, 21.3, shift(21.3)),
            Vec3::new(x - 1.7, 23., shift(23.)),
            1.72,
        );
    }
    for x in [-42., 40.] {
        s.rod(
            [146, 116, 82],
            Vec3::new(x, 7.6, shift(8.)),
            Vec3::new(x - 1., 29., shift(29.)),
            0.24,
        );
    }
}

/// What's left between two places along her: plates with bits missing, and the ribs behind them. `gone`
/// is how much the sea's had.
fn hulk(s: &mut Site, [a, b]: [f32; 2], h: f32, tilt: f32, gone: f32) {
    let n = s.steps(18, 11, 6);
    let step = (b - a) / n as f32;
    let mid = 0.5 * (a + b);
    for i in 0..=n {
        let x = a + step * i as f32;
        let y = h + tilt * (x - mid);
        for side in [-1., 1.] {
            let w = beam(x);
            let foot = Vec3::new(x, -0.4, side * 0.86 * w);
            let top = Vec3::new(x, y, side * w);
            s.beam(tone(RUST, -24), foot, top, 0.2);
            if i == n || odd(i * 7 + 40 + side as usize) < gone {
                continue;
            }
            let u = x + step;
            let k = 0.55 + 0.45 * odd(i + 90);
            let q = [
                Vec3::new(x, -0.4, side * 0.86 * w),
                Vec3::new(u, -0.4, side * 0.86 * beam(u)),
                Vec3::new(u, k * y, side * (0.86 + 0.14 * k) * beam(u)),
                Vec3::new(x, y, side * w),
            ];
            let c = tone(
                if i.is_multiple_of(3) { HULL } else { RUST },
                9 * (i as i32 % 3) - 9,
            );
            face(s.m.part(c), &q, Vec3::Z);
            face(s.m.part(c), &q, Vec3::NEG_Z);
        }
        if i.is_multiple_of(2) && odd(i + 130) > gone {
            let w = beam(x);
            s.beam(
                RUST,
                Vec3::new(x, y - 0.4, -w),
                Vec3::new(x, y - 0.4, w),
                0.17,
            );
        }
    }
    // The boilers. They were the heaviest thing on her, so they stayed in.
    if a < 0. && b > 0. {
        for z in [-3., 3.] {
            s.beam(
                tone(HULL, -10),
                Vec3::new(-5., 2., z),
                Vec3::new(5., 2., z),
                2.,
            );
        }
    }
}
