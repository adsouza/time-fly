//! The Lion Man slab at Twyfelfontein, Namibia: a sheet of red sandstone among fallen blocks,
//! its animals pecked through the dark varnish, a lion with a bent tail and five toes largest.
use super::beasts::{ELEPHANT, GIRAFFE, HORSE, OSTRICH};
use super::figures::{Figure, Ink, Wall, dab, draw, pose, ring};
use super::rock::{Rock, block, boulder, chance, corner, noise};
use super::*;

const VARNISH: [Colour; 3] = [[118, 68, 50], [130, 77, 56], [142, 86, 63]];
const SANDSTONE: [Colour; 3] = [[142, 88, 62], [168, 108, 76], [190, 130, 94]];
const PECKED: Colour = [232, 184, 146];

/// The slab's foot and head, `(z, y)`.
const FOOT: Vec2 = Vec2::new(3.6, 0.5);
const HEAD: Vec2 = Vec2::new(1.0, 5.2);

pub(super) fn lion_man(s: &mut Site) {
    let section = |x: f32| {
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let rough = 0.4 * rock::ease((x.abs() - 5.2) / 1.2);
        vec![
            corner(FOOT.x + 0.9 + 0.3 * wave(2.0, 3), 0.0, 1, 0.1, 1),
            corner(FOOT.x, FOOT.y, 6, rough, 0),
            corner(HEAD.x, HEAD.y, 2, 0.15, 1),
            corner(HEAD.x - 1.0, HEAD.y + 0.5 + 0.3 * wave(2.5, 4), 3, 0.3, 1),
            corner(-4.0, 3.4, 3, 0.6, 1),
            corner(-6.0, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 8.0,
        ends_m: 2.2,
        step_m: 0.7,
        beds_m: Vec2::new(3.0, 2.2),
        palettes: &[VARNISH, SANDSTONE],
        seed: 127,
        section: &section,
    }
    .build(s);
    for (i, (at, yaw, size)) in [
        ([-14.0, -2.0], 0.5, [4.6, 5.6, 6.0]),
        ([13.0, -3.0], -0.4, [4.2, 6.6, 6.5]),
        ([1.0, -13.0], 0.15, [7.0, 8.5, 7.0]),
        ([-22.0, -10.0], 0.9, [4.0, 4.6, 5.0]),
        ([22.0, 4.0], 0.8, [2.8, 3.4, 4.0]),
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::from(at), yaw, |o| {
            block(o, SANDSTONE, size, 230 + i as u32)
        });
    }
    for (i, [x, z, r]) in [[-8.0, 6.0, 1.2], [6.8, 6.5, 0.8], [14.0, 7.0, 1.5]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, SANDSTONE, at, Vec3::new(r, r * 0.7, r), 240 + i as u32);
    }
    if s.full() {
        animals(s);
    }
}

fn animals(s: &mut Site) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    let worn = if s.phase == Some("worn") { 0.34 } else { 0.0 };
    let ink = Ink(blend(PECKED, VARNISH[1], worn), 0);
    let both = [Some(ink), Some(ink)];
    draw(s, wall, &LION, pose(-1.4, 2.3, 2.3), both);
    // Each toe of the paw that ends its tail.
    for i in 0..5 {
        let toe = Vec2::from_angle(-0.3 + 0.55 * i as f32) * 0.2;
        dab(s, wall, ink, Vec2::new(1.42, 4.42) + toe, 0.052, i);
    }
    for (figure, x, y, size, right) in [
        (&GIRAFFE, -4.9, 2.5, 1.9, false),
        (&GIRAFFE, 3.6, 2.9, 1.7, true),
        (&RHINO, -4.7, 0.6, 1.6, false),
        (&RHINO, 3.4, 0.5, 1.5, true),
        (&HORSE, -2.6, 0.7, 1.1, false),
        (&KUDU, -1.2, 0.6, 1.2, false),
        (&KUDU, 4.9, 2.1, 1.0, true),
        (&OSTRICH, 0.4, 1.4, 0.8, false),
        (&OSTRICH, -3.1, 2.4, 0.7, false),
        (&ELEPHANT, 1.6, 1.4, 1.1, false),
        (&HORSE, -4.2, 4.5, 0.8, false),
    ] {
        let at = pose(x, y, size);
        let at = if right { at.facing_right() } else { at };
        draw(s, wall, figure, at, both);
    }
    // Prints and rings: the tracks a hunter reads, and signs no one now can.
    for i in 0..16_usize {
        let r = |k: usize| chance(3 * i + k, 132);
        let at = Vec2::new(-5.0 + 10.0 * r(0), 0.3 + 4.6 * r(1));
        if r(2) < 0.35 {
            ring(s, wall, ink, at, 0.11, 0.035);
        } else {
            for side in [-0.035, 0.035] {
                dab(s, wall, ink, at + Vec2::X * side, 0.04, i as u32);
            }
        }
    }
}

/// The lion: toes on every foot, and a tail that rises straight and bends at a right angle.
const LION: Figure = Figure {
    fills: &[&[
        [0.0, 0.42],
        [0.02, 0.52],
        [0.08, 0.58],
        [0.12, 0.66],
        [0.17, 0.59],
        [0.30, 0.54],
        [0.60, 0.52],
        [0.84, 0.55],
        [0.92, 0.44],
        [0.88, 0.26],
        [0.90, 0.06],
        [0.82, 0.04],
        [0.79, 0.24],
        [0.60, 0.32],
        [0.36, 0.30],
        [0.31, 0.06],
        [0.23, 0.04],
        [0.23, 0.28],
        [0.17, 0.40],
        [0.06, 0.38],
    ]],
    lines: &[
        (0.045, &[[0.88, 0.50], [0.92, 0.70], [0.92, 0.90]]),
        (0.045, &[[0.92, 0.90], [1.08, 0.91], [1.20, 0.91]]),
        (0.05, &[[0.38, 0.32], [0.44, 0.18], [0.42, 0.04]]),
        (0.05, &[[0.74, 0.32], [0.70, 0.18], [0.72, 0.04]]),
        (0.03, &[[0.18, 0.05], [0.27, 0.04], [0.33, 0.09]]),
        (0.03, &[[0.78, 0.05], [0.86, 0.04], [0.92, 0.09]]),
        (0.03, &[[0.37, 0.04], [0.47, 0.05]]),
        (0.03, &[[0.67, 0.04], [0.77, 0.05]]),
    ],
};
pub(super) const RHINO: Figure = Figure {
    fills: &[&[
        [0.0, 0.26],
        [0.03, 0.38],
        [0.12, 0.44],
        [0.20, 0.54],
        [0.32, 0.60],
        [0.60, 0.58],
        [0.84, 0.58],
        [0.95, 0.44],
        [0.92, 0.22],
        [0.92, 0.0],
        [0.82, 0.0],
        [0.80, 0.18],
        [0.56, 0.18],
        [0.40, 0.20],
        [0.38, 0.0],
        [0.28, 0.0],
        [0.27, 0.22],
        [0.18, 0.26],
        [0.06, 0.20],
    ]],
    lines: &[
        (0.05, &[[0.02, 0.32], [-0.04, 0.48], [-0.02, 0.62]]),
        (0.04, &[[0.09, 0.42], [0.08, 0.54]]),
        (0.02, &[[0.94, 0.48], [1.0, 0.34]]),
    ],
};
pub(super) const KUDU: Figure = Figure {
    fills: &[&[
        [0.0, 0.78],
        [0.06, 0.86],
        [0.14, 0.88],
        [0.20, 0.74],
        [0.32, 0.66],
        [0.60, 0.62],
        [0.84, 0.62],
        [0.93, 0.50],
        [0.88, 0.28],
        [0.90, 0.0],
        [0.84, 0.0],
        [0.80, 0.24],
        [0.66, 0.34],
        [0.40, 0.34],
        [0.33, 0.18],
        [0.34, 0.0],
        [0.28, 0.0],
        [0.26, 0.24],
        [0.18, 0.46],
        [0.12, 0.70],
        [0.04, 0.72],
    ]],
    lines: &[
        (
            0.03,
            &[[0.11, 0.86], [0.20, 1.0], [0.12, 1.12], [0.24, 1.26]],
        ),
        (
            0.03,
            &[[0.13, 0.86], [0.30, 0.96], [0.26, 1.10], [0.40, 1.20]],
        ),
        (0.04, &[[0.40, 0.36], [0.45, 0.18], [0.42, 0.0]]),
        (0.04, &[[0.76, 0.34], [0.73, 0.18], [0.76, 0.0]]),
        (0.02, &[[0.92, 0.56], [0.99, 0.40]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&LION, &RHINO, &KUDU];
