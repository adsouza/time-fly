//! Tsagaan Salaa in the Mongolian Altai: a dark outcrop polished by the ice on a slope over the
//! river, pecked with elk and wild oxen, then with chariots, archers and laden yaks.
use super::beasts::{AUROCHS, CATTLE, DEER, HORSE, IBEX, ridden};
use super::figures::{Ink, P, Wall, draw, engrave, line, pose, ring};
use super::game_pass::ARCHER;
use super::lindosa::DANCER;
use super::rock::{Rock, block, boulder, corner, noise};
use super::*;

const POLISHED: [Colour; 3] = [[84, 66, 60], [95, 75, 67], [106, 84, 74]];
const SLATE: [Colour; 3] = [[98, 88, 80], [122, 108, 96], [146, 130, 114]];
const GRASS: [Colour; 3] = [[118, 118, 72], [138, 132, 86], [152, 142, 106]];
const PECKED: Colour = [216, 200, 174];

/// The polished face's foot and head, `(z, y)`.
const FOOT: Vec2 = Vec2::new(4.6, 0.6);
const HEAD: Vec2 = Vec2::new(1.6, 5.4);

pub(super) fn tsagaan_salaa(s: &mut Site) {
    let section = |x: f32| {
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let rough = 0.5 * rock::ease((x.abs() - 10.4) / 1.4);
        let edge = usize::from(x.abs() > 12.5);
        vec![
            corner(FOOT.x + 1.6 + 0.5 * wave(3.0, 3), 0.0, 1, 0.2, 2),
            corner(FOOT.x, FOOT.y, 6, rough, edge),
            corner(HEAD.x, HEAD.y, 2, 0.2, 1),
            corner(HEAD.x - 1.8, HEAD.y + 1.0 + 0.7 * wave(3.4, 6), 4, 0.5, 1),
            corner(-5.0, 4.6, 3, 0.7, 2),
            corner(-11.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 15.0,
        ends_m: 4.0,
        step_m: 0.9,
        beds_m: Vec2::new(5.0, 2.4),
        palettes: &[POLISHED, SLATE, GRASS],
        seed: 173,
        section: &section,
    }
    .build(s);
    for (i, (at, yaw, size)) in [
        ([-23.0, -5.0], 0.3, [5.0, 4.4, 6.0]),
        ([22.0, -7.0], -0.25, [6.0, 5.2, 7.0]),
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::from(at), yaw, |o| {
            block(o, SLATE, size, 290 + i as u32)
        });
    }
    for (i, [x, z, r]) in [[-13.0, 8.0, 1.0], [5.0, 9.0, 0.7], [15.0, 6.5, 1.3]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, SLATE, at, Vec3::new(r, r * 0.6, r), 295 + i as u32);
    }
    if !s.full() {
        return;
    }
    let dulled = match s.phase {
        Some("worn") => 0.36,
        Some("fresh") => 0.12,
        _ => 0.0,
    };
    let wall = &Wall::over(0.0, FOOT, HEAD);
    let ink = |more: f32, layer| Ink(blend(PECKED, POLISHED[1], dulled + more), layer);
    great_beasts(s, wall, ink(0.05, 0));
    if s.phase != Some("begun") {
        herders(s, wall, ink(-0.08, 1));
    }
}

/// The oldest figures, large and in outline: elk, wild oxen and horses, each alone.
fn great_beasts(s: &mut Site, wall: &Wall, ink: Ink) {
    for (figure, x, y, size, width) in [
        (&DEER, -9.9, 1.6, 2.4, 0.024),
        (&AUROCHS, -6.8, 2.6, 2.9, 0.02),
        (&DEER, -2.9, 1.5, 2.4, 0.022),
        (&HORSE, 0.6, 3.1, 2.1, 0.024),
        (&AUROCHS, 3.4, 1.3, 3.1, 0.02),
        (&DEER, 7.4, 2.0, 2.2, 0.024),
    ] {
        engrave(s, wall, figure, pose(x, y, size), ink, width);
    }
}

/// The Bronze Age over them: chariots, archers at deer and goats, and a household on the move.
fn herders(s: &mut Site, wall: &Wall, ink: Ink) {
    let both = [Some(ink), Some(ink)];
    for (x, y, size) in [(-9.0, 0.05, 1.4), (0.9, 0.95, 1.8), (7.4, 0.15, 1.5)] {
        chariot(s, wall, ink, Vec2::new(x, y), size);
    }
    for i in 0..4 {
        let x = -6.4 + 1.5 * i as f32;
        draw(s, wall, &CATTLE, pose(x, 0.3, 1.0), both);
        // The bundled tent on its back, and whoever leads or drives it.
        let load: [P; 3] = [[0.32, 0.72], [0.55, 0.82], [0.78, 0.72]];
        let load = load.map(|p| Vec2::new(x, 0.3) + Vec2::from(p));
        line(s, wall, ink, &load, 0.16);
        draw(s, wall, &DANCER, pose(x - 0.24, 0.3, 0.6), both);
    }
    // In the gaps between the great beasts, which stay clear to read.
    for (x, y, size) in [(-5.4, 1.75, 0.8), (-0.35, 4.3, 0.8), (4.3, 0.15, 0.8)] {
        draw(s, wall, &ARCHER, pose(x, y, size), both);
    }
    for (x, y) in [(-6.9, 1.6), (2.9, 4.5), (5.6, 0.2)] {
        ridden(s, wall, &HORSE, [0.52, 0.66], pose(x, y, 0.8), ink);
    }
    for (k, (x, y, size)) in [
        (-7.3, 2.1, 0.55),
        (-4.6, 1.7, 0.7),
        (-3.6, 1.9, 0.6),
        (-0.3, 3.0, 0.6),
        (4.4, 4.5, 0.65),
        (5.6, 4.4, 0.7),
        (9.6, 1.0, 0.6),
    ]
    .into_iter()
    .enumerate()
    {
        let beast = if k % 3 == 1 { &DEER } else { &IBEX };
        draw(s, wall, beast, pose(x, y, size), both);
    }
}

/// A chariot as if from above: two spoked wheels, the box, a pole and the team laid either side.
pub(super) fn chariot(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, size: f32) {
    for side in [-1.0, 1.0] {
        let hub = at + size * Vec2::new(0.76, 0.5 + 0.30 * side);
        ring(s, wall, ink, hub, 0.17 * size, 0.035 * size);
        for i in 0..3 {
            let spoke = 0.16 * size * Vec2::from_angle(0.3 + PI * i as f32 / 3.0);
            line(s, wall, ink, &[hub - spoke, hub + spoke], 0.022 * size);
        }
        // Each horse lies on its side, back to the pole.
        let turn = if side > 0.0 { 0.0 } else { PI };
        let team = pose(at.x + 0.02 * size, at.y + 0.53 * size, 0.46 * size);
        let team = if side > 0.0 {
            team
        } else {
            pose(at.x + 0.02 * size, at.y + 0.47 * size, 0.46 * size)
                .facing_right()
                .turned(turn)
        };
        draw(s, wall, &HORSE, team, [Some(ink), Some(ink)]);
    }
    let run = |points: [P; 2]| points.map(|p| at + size * Vec2::from(p));
    line(s, wall, ink, &run([[0.0, 0.5], [0.76, 0.5]]), 0.03 * size);
    line(s, wall, ink, &run([[0.76, 0.2], [0.76, 0.8]]), 0.035 * size);
    line(s, wall, ink, &run([[0.68, 0.5], [0.88, 0.5]]), 0.16 * size);
}
