//! Cueva Pintada in the Sierra de San Francisco, Baja California: a rock shelter over 200 m long
//! halfway up a canyon wall, its back covered with people and animals larger than life.
use super::beasts::{DEER, IBEX, TURTLE};
use super::figures::{Figure, Ink, Pose, Wall, draw, pose, trace};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const TUFF: [Colour; 3] = [[142, 104, 82], [164, 124, 98], [184, 146, 116]];
const WALL: [Colour; 3] = [[198, 168, 134], [206, 176, 142], [212, 184, 150]];
const DESERT: [Colour; 3] = [[134, 118, 84], [156, 134, 100], [174, 150, 116]];
const RED: Colour = [152, 46, 32];
const BLACK: Colour = [40, 32, 32];
const WHITE: Colour = [234, 224, 204];

const FACE: f32 = 8.0;
/// The shelter's floor is a ledge this high (m) over the scree.
const LEDGE: f32 = 9.0;
/// The back wall in three lengths, each flat: from and to (x), and how far back it stands.
const WALLS: [[f32; 3]; 3] = [[-90.0, -31.0, 7.0], [-27.0, 44.0, 9.0], [48.0, 90.0, 7.5]];
/// How high (m) the painted part of the back wall stands over its foot.
const PAINTED: f32 = 5.4;

pub(super) fn cueva_pintada(s: &mut Site) {
    let mut depths = vec![[-106.0, 0.4]];
    for [from, to, deep] in WALLS {
        depths.extend([[from, deep], [to, deep]]);
    }
    depths.push([106.0, 0.4]);
    let section = |x: f32| {
        let depth = along(&depths, x);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let lip = LEDGE + 8.4 + 1.0 * wave(9.0, 2);
        let crest = 43.0 + 4.0 * wave(27.0, 6) + 1.6 * wave(8.0, 7);
        vec![
            corner(FACE + 25.0 + 4.0 * wave(15.0, 3), 0.0, 5, 1.6, 2),
            corner(FACE + 2.0 + 0.8 * wave(7.0, 5), LEDGE - 0.4, 3, 0.15, 0),
            corner(FACE - depth, LEDGE, 4, 0.0, 1),
            corner(FACE - depth, LEDGE + PAINTED, 4, 0.4, 1),
            corner(FACE, lip, 7, 1.4, 0),
            corner(FACE - 1.0, 0.72 * crest, 2, 0.8, 0),
            corner(FACE - 5.0, 0.76 * crest, 4, 1.4, 0),
            corner(FACE - 7.0, crest, 5, 1.0, 2),
            corner(-22.0, crest + 1.0, 6, 1.6, 2),
            corner(-48.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 122.0,
        ends_m: 20.0,
        step_m: 2.2,
        beds_m: Vec2::new(38.0, 2.2),
        palettes: &[TUFF, WALL, DESERT],
        seed: 79,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-72.0, 30.0, 3.0],
        [-38.0, 33.0, 2.2],
        [6.0, 31.0, 3.4],
        [41.0, 34.0, 1.8],
        [79.0, 29.0, 2.8],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, TUFF, at, Vec3::new(r, r * 0.8, r), 170 + i as u32);
    }
    if !s.full() {
        return;
    }
    let faded = match s.phase {
        Some("worn") => 0.3,
        Some("fresh") => 0.08,
        _ => 0.0,
    };
    let inks = [RED, BLACK, WHITE].map(|c| blend(c, WALL[1], faded));
    for (i, panel) in WALLS.iter().enumerate() {
        mural(s, panel, 400 + 10 * i as u32, inks);
    }
}

/// Covers a length of wall: great animals first, then people over them, then small creatures.
fn mural(s: &mut Site, &[from, to, deep]: &[f32; 3], seed: u32, inks: [Colour; 3]) {
    let foot = Vec2::new(FACE - deep, LEDGE);
    let wall = &Wall::over((from + to) / 2.0, foot, foot + Vec2::Y);
    let half = (to - from) / 2.0 - 1.5;
    let begun = s.phase == Some("begun");
    let count = |gap: f32| (2.0 * half / gap) as usize;
    let r = |k: usize, salt| chance(k, seed + salt);
    for i in 0..count(3.6) {
        if begun && i % 3 != 1 {
            continue;
        }
        let size = 1.7 + 1.1 * r(i, 1);
        let x = -half + 3.6 * i as f32 + 0.7 * r(i, 2);
        let mut at = pose(
            x,
            0.3 + (PAINTED - 1.5 * size - 0.5).max(0.1) * r(i, 3),
            size,
        );
        if r(i, 4) < 0.4 {
            at.at.x += size;
            at = at.facing_right();
        }
        let beast = if r(i, 5) < 0.6 { &DEER } else { &IBEX };
        let colour = inks[usize::from(r(i, 6) < 0.4)];
        let layer = 2 * (i % 2);
        let ink = Some(Ink(colour, layer));
        draw(s, wall, beast, at, [ink, ink]);
        if r(i, 7) < 0.5 {
            trace(s, wall, beast, at, Ink(inks[2], layer + 1), 0.014);
        }
    }
    for i in 0..count(2.5) {
        if begun && i % 4 != 2 {
            continue;
        }
        let size = 2.3 + 1.7 * r(i, 11);
        let x = -half + 1.0 + 2.5 * i as f32 + 0.5 * r(i, 12);
        let at = pose(x, 0.15 + (PAINTED - 1.12 * size).max(0.0) * r(i, 13), size);
        // Red to one side and black to the other, or all of one.
        let halves = match r(i, 14) {
            c if c < 0.55 => [inks[0], inks[1]],
            c if c < 0.8 => [inks[0]; 2],
            _ => [inks[1]; 2],
        };
        person(
            s,
            wall,
            at,
            halves,
            4 + 2 * (i % 3),
            [r(i, 15) < 0.3, r(i, 16) < 0.5],
            inks[2],
        );
    }
    for i in 0..count(5.0) {
        if begun {
            break;
        }
        let x = -half + 2.0 + 5.0 * i as f32 + r(i, 21);
        let at = pose(x, 0.3 + 3.8 * r(i, 22), 0.8 + 0.5 * r(i, 23));
        let figure = [&HARE, &VULTURE, &FISH, &TURTLE][(4.0 * r(i, 24)) as usize % 4];
        let ink = Some(Ink(inks[usize::from(r(i, 25) < 0.5)], 11));
        draw(s, wall, figure, at, [ink, ink]);
    }
}

/// A person from the front with raised arms, each half in its own colour: a woman's breasts
/// show under her arms, and some wear a headdress.
fn person(
    s: &mut Site,
    wall: &Wall,
    at: Pose,
    halves: [Colour; 2],
    layer: usize,
    [woman, plumed]: [bool; 2],
    white: Colour,
) {
    for (half, colour) in [at, at.facing_right()].into_iter().zip(halves) {
        let ink = Ink(colour, layer);
        draw(s, wall, &HALF_PERSON, half, [Some(ink), None]);
        if woman {
            draw(s, wall, &BREAST, half, [Some(ink), None]);
        }
        if plumed {
            draw(s, wall, &HEADDRESS, half, [None, Some(ink)]);
        }
        trace(s, wall, &HALF_PERSON, half, Ink(white, layer + 1), 0.007);
    }
}

const HALF_PERSON: Figure = Figure {
    fills: &[&[
        [0.0, 0.93],
        [0.05, 0.91],
        [0.06, 0.84],
        [0.045, 0.79],
        [0.11, 0.765],
        [0.19, 0.79],
        [0.215, 0.88],
        [0.21, 1.0],
        [0.265, 1.0],
        [0.275, 0.87],
        [0.25, 0.73],
        [0.15, 0.68],
        [0.13, 0.52],
        [0.135, 0.36],
        [0.115, 0.17],
        [0.105, 0.06],
        [0.18, 0.02],
        [0.17, 0.0],
        [0.055, 0.0],
        [0.045, 0.18],
        [0.03, 0.33],
        [0.0, 0.35],
    ]],
    lines: &[],
};
const BREAST: Figure = Figure {
    fills: &[&[[0.12, 0.66], [0.22, 0.64], [0.235, 0.59], [0.13, 0.58]]],
    lines: &[],
};
const HEADDRESS: Figure = Figure {
    fills: &[],
    lines: &[
        (0.03, &[[0.015, 0.91], [0.02, 1.03]]),
        (0.028, &[[0.04, 0.90], [0.09, 1.0]]),
    ],
};

/// A hare sitting up, ears back.
const HARE: Figure = Figure {
    fills: &[
        &[
            [0.0, 0.52],
            [0.10, 0.64],
            [0.20, 0.60],
            [0.26, 0.48],
            [0.48, 0.52],
            [0.68, 0.42],
            [0.76, 0.22],
            [0.70, 0.04],
            [0.46, 0.0],
            [0.44, 0.06],
            [0.34, 0.16],
            [0.26, 0.0],
            [0.18, 0.0],
            [0.20, 0.24],
            [0.14, 0.42],
        ],
        &[[0.12, 0.62], [0.20, 0.96], [0.27, 0.98], [0.22, 0.58]],
    ],
    lines: &[(0.05, &[[0.18, 0.60], [0.34, 0.90]])],
};
/// A vulture from below, wings spread.
const VULTURE: Figure = Figure {
    fills: &[&[
        [0.0, 0.80],
        [0.06, 0.72],
        [0.10, 0.62],
        [0.40, 0.68],
        [0.72, 0.56],
        [0.62, 0.48],
        [0.36, 0.44],
        [0.11, 0.40],
        [0.13, 0.12],
        [0.0, 0.16],
        [-0.13, 0.12],
        [-0.11, 0.40],
        [-0.36, 0.44],
        [-0.62, 0.48],
        [-0.72, 0.56],
        [-0.40, 0.68],
        [-0.10, 0.62],
        [-0.06, 0.72],
    ]],
    lines: &[],
};
const FISH: Figure = Figure {
    fills: &[&[
        [0.0, 0.30],
        [0.20, 0.44],
        [0.50, 0.46],
        [0.82, 0.34],
        [1.02, 0.48],
        [0.98, 0.29],
        [1.02, 0.10],
        [0.82, 0.24],
        [0.50, 0.14],
        [0.20, 0.16],
    ]],
    lines: &[
        (0.05, &[[0.40, 0.44], [0.52, 0.60]]),
        (0.05, &[[0.36, 0.16], [0.46, 0.02]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&HALF_PERSON, &BREAST, &HEADDRESS, &HARE, &VULTURE, &FISH];
