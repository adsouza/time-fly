//! The upper terrace of Boyukdash at Gobustan, Azerbaijan: a tumble of limestone blocks over the
//! Caspian plain, cut with wild oxen larger than a person, reed boats and rows of dancers.
use super::beasts::{AUROCHS, DEER, IBEX};
use super::figures::{Figure, HUNTER, Ink, Wall, draw, engrave, line, pose, ring, rounded};
use super::lindosa::DANCER;
use super::rock::{Rock, block, boulder, chance, corner, noise};
use super::*;

const LIMESTONE: [Colour; 3] = [[142, 126, 102], [166, 149, 120], [188, 172, 142]];
const FACE: [Colour; 3] = [[128, 110, 88], [138, 119, 95], [148, 129, 104]];
const CUT: Colour = [226, 208, 174];

const FOOT: Vec2 = Vec2::new(4.4, 0.7);
const HEAD: Vec2 = Vec2::new(4.0, 7.3);

pub(super) fn terrace(s: &mut Site) {
    let section = |x: f32| {
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let rough = 0.5 * rock::ease((x.abs() - 8.4) / 1.2);
        let crest = 9.6 + 0.9 * wave(4.0, 6);
        vec![
            corner(FOOT.x + 1.0 + 0.4 * wave(3.0, 3), 0.0, 1, 0.2, 1),
            corner(FOOT.x, FOOT.y, 6, rough, 0),
            corner(HEAD.x, HEAD.y, 2, 0.3, 1),
            corner(HEAD.x - 1.2, crest, 4, 0.5, 1),
            corner(-4.6, crest - 1.2, 4, 0.8, 1),
            corner(-6.6, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 11.6,
        ends_m: 2.2,
        step_m: 0.8,
        beds_m: Vec2::new(7.0, 1.8),
        palettes: &[FACE, LIMESTONE],
        seed: 149,
        section: &section,
    }
    .build(s);
    for (i, (at, yaw, size)) in [
        ([-18.0, 1.0], 0.55, [5.4, 8.4, 7.0]),
        ([18.5, 0.0], -0.6, [5.8, 7.2, 8.0]),
        ([-7.0, -14.0], 0.2, [7.4, 11.0, 8.0]),
        ([11.0, -14.0], -0.15, [6.4, 9.6, 7.0]),
        ([-28.0, -8.0], 1.1, [4.6, 6.6, 6.0]),
        ([28.0, -9.0], 0.7, [5.0, 6.0, 6.4]),
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::from(at), yaw, |o| {
            block(o, LIMESTONE, size, 260 + i as u32)
        });
    }
    for (i, [x, z, r]) in [
        [-10.0, 10.0, 1.7],
        [-3.0, 12.5, 1.0],
        [9.0, 11.0, 2.0],
        [20.0, 11.5, 1.3],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, LIMESTONE, at, Vec3::new(r, r * 0.8, r), 270 + i as u32);
    }
    if !s.full() {
        return;
    }
    let dulled = match s.phase {
        Some("worn") => 0.42,
        Some("fresh") => 0.12,
        _ => 0.0,
    };
    let ink = Ink(blend(CUT, FACE[1], dulled), 0);
    people(s, ink);
    if s.phase != Some("begun") {
        herds(s, Ink(blend(ink.0, FACE[1], 0.08), 1));
    }
}

/// The first carvers' tall men with bows at the shoulder and belted hips, and a row of dancers.
fn people(s: &mut Site, ink: Ink) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    let both = [Some(ink), Some(ink)];
    for (x, y, size) in [
        (-7.6, 3.5, 1.9),
        (-6.4, 3.3, 1.8),
        (-5.2, 3.6, 1.9),
        (5.6, 3.5, 1.8),
        (6.9, 3.7, 1.7),
    ] {
        draw(s, wall, &TALL_MAN, pose(x, y, size), both);
    }
    for i in 0..9 {
        let at = pose(-7.6 + 0.58 * i as f32, 0.5 + 0.04 * i as f32, 0.95);
        draw(s, wall, &DANCER, at, both);
    }
}

/// Wild oxen in outline, the boats with the sun at the prow, goats, deer and hunters.
fn herds(s: &mut Site, ink: Ink) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    engrave(s, wall, &AUROCHS, pose(-3.4, 3.2, 3.4), ink, 0.02);
    engrave(s, wall, &AUROCHS, pose(0.9, 3.9, 2.9), ink, 0.022);
    let bull = pose(4.6, 1.7, 2.3).facing_right();
    engrave(s, wall, &AUROCHS, bull, ink, 0.026);
    for (x, y, long, crew) in [
        (-2.0, 1.7, 3.0, 13),
        (4.9, 0.6, 2.4, 10),
        (-7.9, 2.2, 2.0, 8),
    ] {
        boat(s, wall, ink, Vec2::new(x, y), long, crew);
    }
    for k in 0..7_usize {
        let r = |salt: usize| chance(4 * k + salt, 151);
        let x = [-7.8, -6.4, -4.8, 1.6, 3.0, 5.6, 7.0][k];
        let beast = if k % 3 == 2 { &DEER } else { &IBEX };
        // Over the men the antlers just clear the top of the face.
        let (y, size) = if (1.0..5.0).contains(&x) {
            (0.4 + 0.3 * r(0), 0.8 + 0.2 * r(1))
        } else {
            (5.58 + 0.08 * r(0), 0.64 + 0.08 * r(1))
        };
        engrave(s, wall, beast, pose(x, y, size), ink, 0.045);
    }
    for i in 0..4 {
        let at = pose(-2.4 + 0.7 * i as f32, 0.45, 0.8);
        draw(s, wall, &HUNTER, at, [Some(ink), Some(ink)]);
    }
}

/// A long boat full of oarsmen, a sun on its raised prow.
fn boat(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, long: f32, crew: usize) {
    let hull = [
        [-0.06, 0.24],
        [0.0, 0.08],
        [0.12, 0.0],
        [0.85, 0.0],
        [0.98, 0.09],
        [1.03, 0.20],
    ]
    .map(|p| at + long * Vec2::from(p));
    line(s, wall, ink, &rounded(&hull, false, 3), 0.075);
    for i in 0..crew {
        let x = long * (0.12 + 0.74 * i as f32 / (crew - 1) as f32);
        let oarsman = [[x, 0.0], [x, 0.34]].map(|p| at + Vec2::from(p));
        line(s, wall, ink, &oarsman, 0.05);
    }
    let sun = at + long * Vec2::new(-0.07, 0.24) + Vec2::Y * 0.14;
    ring(s, wall, ink, sun, 0.12, 0.05);
    for i in 0..8 {
        let ray = Vec2::from_angle(TAU * i as f32 / 8.0);
        line(s, wall, ink, &[sun + 0.17 * ray, sun + 0.27 * ray], 0.03);
    }
}

/// A tall man from the front: a small head, a wasp waist and heavy calves.
const TALL_MAN: Figure = Figure {
    fills: &[
        &[[-0.045, 0.95], [0.0, 1.0], [0.045, 0.95], [0.0, 0.88]],
        &[
            [-0.12, 0.86],
            [0.12, 0.86],
            [0.08, 0.68],
            [0.05, 0.56],
            [0.11, 0.48],
            [0.11, 0.24],
            [0.07, 0.0],
            [0.02, 0.0],
            [0.02, 0.38],
            [-0.02, 0.38],
            [-0.02, 0.0],
            [-0.07, 0.0],
            [-0.11, 0.24],
            [-0.11, 0.48],
            [-0.05, 0.56],
            [-0.08, 0.68],
        ],
    ],
    lines: &[
        (0.035, &[[-0.11, 0.84], [-0.18, 0.70], [-0.14, 0.56]]),
        (0.035, &[[0.11, 0.84], [0.20, 0.72], [0.17, 0.56]]),
        (
            0.02,
            &[[0.10, 1.0], [0.25, 0.86], [0.27, 0.70], [0.20, 0.52]],
        ),
        (0.03, &[[-0.14, 0.54], [0.14, 0.54]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&TALL_MAN];
