//! Rock 1 of Naquane in the Val Camonica, Italy: a sheet of violet sandstone smoothed by the
//! ice, its looms, warriors, huts and deer hammered in by Bronze and Iron Age hands.
use super::beasts::{DEER, HORSE, ORANT, ridden};
use super::engraved::{SOLE, WARRIOR};
use super::figures::{Figure, Ink, P, Wall, dab, draw, line, pose, ring};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const POLISHED: [Colour; 3] = [[106, 98, 108], [118, 109, 118], [130, 120, 128]];
const MOSS: [Colour; 3] = [[78, 92, 52], [98, 108, 66], [122, 120, 96]];
const PECKED: Colour = [208, 200, 202];

/// The sheet's foot and head, `(z, y)`: 9 m of rock at a gentle tilt.
const FOOT: Vec2 = Vec2::new(5.4, 0.8);
const HEAD: Vec2 = Vec2::new(-2.6, 4.7);

pub(super) fn naquane(s: &mut Site) {
    let section = |x: f32| {
        let sag = along(&[[-20.5, 0.9], [-17.4, 0.0], [17.4, 0.0], [20.5, 0.9]], x);
        let edge = 0.6 * noise(Vec2::new(x / 3.0, 0.0), 4);
        vec![
            corner(FOOT.x + 1.6 + edge, 0.0, 2, 0.15, 1),
            corner(FOOT.x, FOOT.y - 0.5 * sag, 6, 0.12 * sag, 0),
            corner(HEAD.x, HEAD.y - sag, 3, 0.25, 0),
            corner(HEAD.x - 2.6 + edge, HEAD.y + 0.5 - sag, 4, 0.4, 1),
            corner(-13.0, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 22.0,
        ends_m: 5.0,
        step_m: 1.0,
        beds_m: Vec2::new(6.0, 1.6),
        palettes: &[POLISHED, MOSS],
        seed: 137,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [[-19.0, 6.6, 0.9], [20.0, 5.6, 1.2], [-9.0, -11.5, 1.6]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, MOSS, at, Vec3::new(r, r * 0.7, r), 250 + i as u32);
    }
    if !s.full() {
        return;
    }
    let dulled = match s.phase {
        Some("worn") => 0.55,
        Some("fresh") => 0.12,
        _ => 0.0,
    };
    let ink = Ink(blend(PECKED, POLISHED[1], dulled), 0);
    let wall = &Wall::over(0.0, FOOT, HEAD);
    looms(s, wall, ink);
    if s.phase != Some("begun") {
        hunts(s, wall, Ink(blend(ink.0, POLISHED[1], 0.08), 1));
    }
}

/// The Bronze Age: upright looms with their weights, and people at prayer.
fn looms(s: &mut Site, wall: &Wall, ink: Ink) {
    let both = [Some(ink), Some(ink)];
    for (x, y) in [
        (-15.6, 5.4),
        (-13.6, 5.9),
        (-11.4, 5.2),
        (-2.4, 6.3),
        (0.2, 5.8),
        (9.4, 6.0),
        (12.6, 5.6),
    ] {
        loom(s, wall, ink, Vec2::new(x, y));
    }
    for k in 0..16_usize {
        let r = |salt: usize| chance(4 * k + salt, 139);
        let x = -16.4 + 2.05 * k as f32 + 0.8 * r(0);
        let at = pose(x, 0.5 + 3.8 * r(1), 0.7 + 0.35 * r(2));
        draw(s, wall, &ORANT, at, both);
    }
    for k in 0..60 {
        let at = Vec2::new(-16.8 + 33.6 * chance(k, 141), 0.3 + 8.0 * chance(k, 142));
        dab(s, wall, ink, at, 0.045, k as u32);
    }
}

/// An upright loom: two posts, the beam and heddles across them, and weights on the threads.
fn loom(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2) {
    let mut run = |a: P, b: P, width: f32| {
        let ends = [a, b].map(|p| at + Vec2::from(p));
        line(s, wall, ink, &ends, width);
    };
    run([0.0, 0.0], [0.0, 1.5], 0.07);
    run([1.0, 0.0], [1.0, 1.5], 0.07);
    for y in [0.62, 0.95, 1.38] {
        run([-0.12, y], [1.12, y], 0.055);
    }
    for i in 0..6 {
        let x = 0.17 + 0.13 * i as f32;
        run([x, 0.24], [x, 1.38], 0.022);
    }
    for i in 0..6 {
        let weight = at + Vec2::new(0.17 + 0.13 * i as f32, 0.2);
        dab(s, wall, ink, weight, 0.055, i);
    }
}

/// The Iron Age: deer hunts, duels, huts on posts, prints of feet and the labyrinth.
fn hunts(s: &mut Site, wall: &Wall, ink: Ink) {
    let both = [Some(ink), Some(ink)];
    for (k, [x, y]) in [
        [-15.8, 2.2],
        [-10.6, 3.4],
        [-6.6, 1.4],
        [-3.6, 4.2],
        [2.6, 3.4],
        [6.8, 1.8],
        [11.8, 3.6],
        [14.4, 1.2],
    ]
    .into_iter()
    .enumerate()
    {
        let size = 1.0 + 0.4 * chance(k, 143);
        draw(s, wall, &DEER, pose(x, y, size), both);
        // The hunter rides or runs behind, and his dogs are at its heels.
        if k % 2 == 0 {
            let horse = pose(x + size + 0.9, y, 1.0);
            ridden(s, wall, &HORSE, [0.52, 0.66], horse, ink);
        }
        for i in 0..2 {
            let dog = pose(x + size + 0.05, y + 0.42 * i as f32, 0.42);
            draw(s, wall, &DOG, dog, both);
        }
    }
    for x in [-12.8, -0.6, 4.9, 9.9, 15.8] {
        draw(s, wall, &WARRIOR, pose(x, 1.0, 0.95), both);
        let rival = pose(x - 0.95, 1.0, 0.95).facing_right();
        draw(s, wall, &WARRIOR, rival, both);
    }
    for (x, y) in [(-8.6, 6.0), (4.0, 6.2), (6.4, 6.6), (15.0, 6.2)] {
        hut(s, wall, ink, Vec2::new(x, y));
    }
    labyrinth(s, wall, ink, Vec2::new(-6.0, 6.9));
    for i in 0..6 {
        let at = pose(8.4 + 0.24 * i as f32, 4.7 + 0.12 * (i % 2) as f32, 0.36);
        draw(s, wall, &SOLE, at, both);
    }
}

/// A house on posts, broader above than below, under a peaked roof.
fn hut(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2) {
    let runs: [&[P]; 6] = [
        &[[0.25, 0.0], [0.25, 0.45]],
        &[[0.75, 0.0], [0.75, 0.45]],
        &[[0.15, 0.45], [0.85, 0.45]],
        &[[0.15, 0.45], [-0.02, 0.95], [1.02, 0.95], [0.85, 0.45]],
        &[[-0.16, 0.90], [0.5, 1.42], [1.16, 0.90]],
        &[[0.5, 0.45], [0.5, 1.42]],
    ];
    for points in runs {
        let run: Vec<Vec2> = points.iter().map(|p| at + 1.1 * Vec2::from(*p)).collect();
        line(s, wall, ink, &run, 0.055);
    }
}

fn labyrinth(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2) {
    for i in 1..5 {
        ring(s, wall, ink, at, 0.17 * i as f32, 0.05);
    }
    let way = [[0.0, 0.0], [0.0, -0.95]].map(|p| at + Vec2::from(p));
    line(s, wall, ink, &way, 0.05);
}

const DOG: Figure = Figure {
    fills: &[&[
        [0.0, 0.52],
        [0.10, 0.64],
        [0.18, 0.76],
        [0.24, 0.62],
        [0.50, 0.56],
        [0.86, 0.56],
        [0.90, 0.40],
        [0.96, 0.0],
        [0.86, 0.0],
        [0.76, 0.32],
        [0.42, 0.32],
        [0.30, 0.0],
        [0.20, 0.0],
        [0.22, 0.38],
        [0.12, 0.48],
    ]],
    lines: &[(0.07, &[[0.86, 0.52], [1.04, 0.64], [1.06, 0.82]])],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&DOG];
