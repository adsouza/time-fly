//! Uan Muhuggiag in the Tadrart Acacus, Libya: a long shelter at the foot of a varnished cliff,
//! its boat of round-headed people under the herders' pied cattle and files of women.
use super::beasts::{CATTLE, PIED};
use super::figures::{Figure, Ink, Wall, draw, line, pose, rounded, trace};
use super::game_pass::ARCHER;
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const VARNISH: [Colour; 3] = [[82, 60, 50], [112, 80, 62], [146, 106, 78]];
const WALL: [Colour; 3] = [[212, 176, 134], [219, 184, 142], [226, 192, 151]];
const SAND: [Colour; 3] = [[206, 172, 126], [216, 184, 138], [226, 196, 152]];
const RED: Colour = [154, 54, 38];
const WHITE: Colour = [242, 234, 216];
const GREEN: Colour = [150, 146, 96];

/// The back wall in three lengths, each flat: from and to (x), and how far in it stands.
const WALLS: [[f32; 3]; 3] = [[-21.0, -8.5, 5.2], [-6.0, 7.0, 6.4], [9.5, 21.0, 5.0]];
/// The cliff's face, and the foot and head (y) of the painted wall at its back.
const FACE: f32 = 13.0;
const PAINTED: [f32; 2] = [1.0, 5.6];

pub(super) fn uan_muhuggiag(s: &mut Site) {
    let mut depths = vec![[-25.0, 0.4]];
    for [from, to, deep] in WALLS {
        depths.extend([[from, deep], [to, deep]]);
    }
    depths.push([25.0, 0.4]);
    let section = |x: f32| {
        let deep = along(&depths, x);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let crest = 42.0 + 4.0 * wave(15.0, 6) + 1.8 * wave(5.0, 7);
        vec![
            corner(FACE + 6.0 + 1.2 * wave(7.0, 3), 0.0, 3, 0.4, 2),
            corner(FACE - deep + 0.6, PAINTED[0] - 0.2, 1, 0.0, 2),
            corner(FACE - deep, PAINTED[0], 5, 0.0, 1),
            corner(FACE - deep, PAINTED[1], 3, 0.2, 1),
            corner(FACE + 0.5 * wave(4.0, 2), 7.6, 6, 1.1, 0),
            corner(FACE - 2.0, 0.6 * crest, 5, 1.6, 0),
            corner(FACE - 7.0, crest, 5, 1.6, 0),
            corner(-14.0, crest + 1.0, 6, 2.0, 0),
            corner(-32.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 44.0,
        ends_m: 13.0,
        step_m: 1.3,
        beds_m: Vec2::new(12.0, 2.6),
        palettes: &[VARNISH, WALL, SAND],
        seed: 211,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-27.0, 21.0, 2.6],
        [-12.0, 22.5, 1.4],
        [15.0, 21.5, 1.9],
        [29.0, 20.0, 3.0],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, VARNISH, at, Vec3::new(r, r * 0.8, r), 310 + i as u32);
    }
    if !s.full() {
        return;
    }
    let faded = match s.phase {
        Some("worn") => 0.34,
        Some("fresh") => 0.16,
        Some("herds") => 0.08,
        _ => 0.0,
    };
    let inks = [RED, WHITE, GREEN].map(|c| blend(c, WALL[1], faded));
    round_heads(s, &wall(1), inks);
    if s.phase != Some("begun") {
        herds(s, inks);
    }
    if matches!(s.phase, Some("fresh" | "worn")) {
        women(s, inks);
    }
}

fn wall(i: usize) -> Wall {
    let [from, to, deep] = WALLS[i];
    let z = FACE - deep;
    Wall::over(
        (from + to) / 2.0,
        Vec2::new(z, PAINTED[0]),
        Vec2::new(z, PAINTED[1]),
    )
}

/// People in red outline seated in a boat, one of them upside down, and a tall pale figure.
fn round_heads(s: &mut Site, wall: &Wall, [red, white, green]: [Colour; 3]) {
    let ink = Ink(red, 1);
    let hull = [
        [-2.7, 3.3],
        [-2.3, 2.8],
        [-1.2, 2.55],
        [0.4, 2.55],
        [1.5, 2.8],
        [1.9, 3.35],
    ]
    .map(Vec2::from);
    line(s, wall, ink, &rounded(&hull, false, 3), 0.09);
    for i in 0..5 {
        let mut at = pose(-1.9 + 0.75 * i as f32, 2.68, 1.15);
        if i == 3 {
            at = pose(at.at.x, 3.9, 1.15).turned(PI);
        }
        draw(s, wall, &SEATED, at, [Some(Ink(white, 0)), None]);
        trace(s, wall, &SEATED, at, ink, 0.03);
    }
    draw(
        s,
        wall,
        &SEATED,
        pose(-4.7, 0.9, 3.0),
        [Some(Ink(green, 0)), None],
    );
    trace(s, wall, &SEATED, pose(-4.7, 0.9, 3.0), ink, 0.014);
}

/// The herd: red cattle with white patches walking one way, and the archers who guard them.
fn herds(s: &mut Site, [red, white, _]: [Colour; 3]) {
    for (i, span) in [(0, 6.2), (1, 6.4), (2, 5.7)] {
        let wall = &wall(i);
        for k in 0..9_usize {
            let r = |salt: usize| chance(6 * k + salt, 223 + i as u32);
            let (row, column) = (k % 2, k / 2);
            let x = -span + 0.2 + (2.0 * span - 2.2) / 4.0 * column as f32 + 0.8 * row as f32;
            // The middle wall's upper half keeps the boat.
            let y = 0.35 + if i == 1 { 0.95 } else { 1.75 } * row as f32 + 0.25 * r(0);
            let at = pose(x, y, if i == 1 { 1.1 } else { 1.55 } + 0.25 * r(1));
            let ink = Some(Ink(red, 2));
            draw(s, wall, &CATTLE, at, [ink, ink]);
            if r(2) < 0.75 {
                draw(s, wall, &PIED, at, [Some(Ink(white, 3)), None]);
            }
        }
        for x in [-0.55 * span, 0.35 * span] {
            let ink = Some(Ink(red, 3));
            draw(s, wall, &ARCHER, pose(x, 3.55, 0.8), [ink, ink]);
        }
    }
}

/// The last herders: thirty women under loads in a file, and white figures of two triangles.
fn women(s: &mut Site, [red, white, _]: [Colour; 3]) {
    for (i, colour) in [(0, red), (2, white)] {
        let wall = &wall(i);
        for k in 0..15 {
            let at = pose(-5.2 + 0.72 * k as f32, 3.0 + 0.03 * (k % 3) as f32, 0.85);
            let ink = Some(Ink(colour, 4));
            draw(s, wall, &LADEN, at.facing_right(), [ink, ink]);
        }
    }
    let wall = &wall(1);
    for k in 0..8 {
        let at = pose(2.4 + 0.5 * k as f32, 2.8 + 0.7 * (k % 2) as f32, 0.72);
        let ink = Some(Ink(white, 4));
        draw(s, wall, &TRIANGLES, at, [ink, ink]);
    }
}

/// A round-headed person sitting, arms forward.
const SEATED: Figure = Figure {
    fills: &[
        &[
            [-0.12, 0.88],
            [-0.08, 0.98],
            [0.04, 1.0],
            [0.12, 0.90],
            [0.08, 0.78],
            [-0.06, 0.77],
        ],
        &[
            [-0.08, 0.76],
            [0.10, 0.76],
            [0.17, 0.52],
            [0.15, 0.22],
            [0.10, 0.0],
            [-0.04, 0.0],
            [-0.04, 0.26],
            [-0.22, 0.34],
            [-0.23, 0.42],
            [-0.05, 0.46],
        ],
    ],
    lines: &[],
};
/// A woman bent under the load on her back.
const LADEN: Figure = Figure {
    fills: &[
        &[[-0.20, 0.92], [-0.13, 1.0], [-0.06, 0.92], [-0.13, 0.84]],
        &[
            [-0.14, 0.82],
            [0.0, 0.80],
            [0.08, 0.56],
            [0.16, 0.12],
            [-0.10, 0.12],
            [-0.04, 0.50],
        ],
        &[
            [0.02, 0.88],
            [0.18, 0.92],
            [0.28, 0.74],
            [0.20, 0.56],
            [0.08, 0.60],
        ],
    ],
    lines: &[
        (0.05, &[[-0.06, 0.14], [-0.12, 0.0]]),
        (0.05, &[[0.08, 0.14], [0.14, 0.0]]),
        (0.04, &[[-0.08, 0.72], [-0.26, 0.60], [-0.28, 0.46]]),
    ],
};
/// A running figure of two triangles, point to point, with a plumed head.
const TRIANGLES: Figure = Figure {
    fills: &[
        &[
            [-0.19, 0.80],
            [0.19, 0.80],
            [0.045, 0.54],
            [0.15, 0.32],
            [-0.15, 0.32],
            [-0.045, 0.54],
        ],
        &[
            [-0.07, 0.93],
            [0.0, 1.0],
            [0.07, 0.93],
            [0.05, 0.84],
            [-0.05, 0.84],
        ],
        &[
            [-0.14, 0.33],
            [0.0, 0.33],
            [-0.18, 0.15],
            [-0.32, 0.0],
            [-0.36, 0.05],
        ],
        &[
            [0.0, 0.33],
            [0.14, 0.33],
            [0.24, 0.18],
            [0.20, 0.0],
            [0.13, 0.0],
            [0.13, 0.17],
        ],
    ],
    lines: &[
        (0.07, &[[0.0, 0.78], [0.0, 0.88]]),
        (0.05, &[[-0.17, 0.78], [-0.32, 0.64], [-0.26, 0.50]]),
        (0.05, &[[0.17, 0.78], [0.32, 0.72], [0.42, 0.84]]),
        (0.03, &[[0.02, 0.98], [0.12, 1.14]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&SEATED, &LADEN, &TRIANGLES];
