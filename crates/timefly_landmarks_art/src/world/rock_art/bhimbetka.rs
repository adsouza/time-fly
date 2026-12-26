//! Zoo Rock at Bhimbetka, India: a leaning wall under a quartzite tor, its white and red herds
//! painted one over another for thousands of years, with riders and drummers over the last.
use super::beasts::{AUROCHS, DEER, ELEPHANT, HORSE, IBEX, ridden};
use super::figures::{HUNTER, Ink, Wall, draw, line, pose, stamp};
use super::lindosa::DANCER;
use super::rock::{Rock, along, block, boulder, chance, corner, noise};
use super::*;

const QUARTZITE: [Colour; 3] = [[134, 106, 90], [158, 126, 106], [180, 148, 124]];
const WALL: [Colour; 3] = [[188, 146, 110], [196, 154, 118], [204, 162, 126]];
const SCRUB: [Colour; 3] = [[104, 100, 60], [126, 116, 74], [152, 132, 98]];
const RED: Colour = [146, 44, 34];
const WHITE: Colour = [238, 228, 208];

/// The painted wall's foot and head, `(z, y)`: it leans out over whoever stands before it.
const FOOT: Vec2 = Vec2::new(2.4, 1.1);
const HEAD: Vec2 = Vec2::new(4.9, 7.6);

pub(super) fn zoo_rock(s: &mut Site) {
    let section = |x: f32| {
        let out = along(&[[-13.0, 2.8], [-10.4, 0.0], [10.4, 0.0], [13.0, 2.6]], x);
        let rough = if out > 0.01 { 0.8 } else { 0.0 };
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let crest = 16.0 + 2.6 * wave(5.0, 6) + 1.2 * wave(2.3, 7);
        vec![
            corner(FOOT.x + 4.2 + 0.7 * wave(4.0, 3), 0.0, 2, 0.3, 2),
            corner(FOOT.x + out + 0.7, FOOT.y - 0.3, 1, 0.1, 0),
            corner(FOOT.x + out, FOOT.y, 6, rough, usize::from(out < 1.0)),
            corner(HEAD.x + 0.4 * out, HEAD.y, 2, 0.2, 0),
            corner(HEAD.x + 1.7 + 0.5 * wave(3.0, 2), HEAD.y + 1.2, 4, 0.8, 0),
            corner(HEAD.x + 0.4, 0.8 * crest, 3, 0.9, 0),
            corner(HEAD.x - 3.0, crest, 4, 0.9, 0),
            corner(-6.0, 0.86 * crest, 5, 1.2, 0),
            corner(-10.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 17.0,
        ends_m: 4.0,
        step_m: 0.9,
        beds_m: Vec2::new(5.0, 1.4),
        palettes: &[QUARTZITE, WALL, SCRUB],
        seed: 101,
        section: &section,
    }
    .build(s);
    // The tors either side, split from the same ridge.
    for (i, (at, yaw, size)) in [
        ([-23.0, -3.0], 0.35, [6.0, 11.0, 9.0]),
        ([24.0, -4.0], -0.3, [6.5, 13.0, 10.0]),
        ([33.0, 5.0], 0.5, [3.6, 6.0, 5.0]),
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::from(at), yaw, |o| {
            block(o, QUARTZITE, size, 210 + i as u32)
        });
    }
    for (i, [x, z, r]) in [[-11.5, 9.5, 1.3], [8.0, 10.5, 0.9], [14.0, 9.0, 1.6]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, QUARTZITE, at, Vec3::new(r, r * 0.7, r), 215 + i as u32);
    }
    if s.full() {
        let faded = match s.phase {
            Some("worn") => 0.36,
            Some("fresh") => 0.14,
            _ => 0.0,
        };
        let ink = |c| blend(c, WALL[1], faded);
        herds(s, ink(WHITE), ink(RED));
        if s.phase != Some("begun") {
            riders(s, blend(RED, WALL[1], 0.6 * faded));
        }
    }
}

/// Deer, wild cattle, elephants and antelope, the white ones first and the red over them.
fn herds(s: &mut Site, white: Colour, red: Colour) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    let beasts = [&DEER, &AUROCHS, &IBEX, &DEER, &ELEPHANT, &DEER, &AUROCHS];
    for k in 0..42_usize {
        let r = |salt: usize| chance(6 * k + salt, 103);
        let (row, column) = (k % 4, k / 4);
        let x = -9.4 + 1.75 * column as f32 + 0.35 * row as f32 + 0.6 * r(0);
        let y = 1.0 + 1.2 * row as f32 + 1.0 * r(1);
        let mut at = pose(x, y, 0.9 + 0.8 * r(2) * r(2));
        if r(3) < 0.35 {
            at = pose(x + at.size, y, at.size).facing_right();
        }
        let ink = if k % 5 < 3 {
            Ink(white, k % 2)
        } else {
            Ink(red, 2)
        };
        let beast = beasts[(r(4) * 7.0) as usize % 7];
        draw(s, wall, beast, at, [Some(ink), Some(ink)]);
    }
    for k in 0..12_usize {
        let x = -9.0 + 1.6 * k as f32 + 0.5 * chance(k, 107);
        let y = 0.4 + 0.5 * chance(k, 108);
        let hunter = pose(x, y, 0.55);
        stamp(s, wall, &HUNTER, hunter, Ink(red, 2));
    }
}

/// The last painters' procession: horsemen, an elephant and its driver, and people on foot.
fn riders(s: &mut Site, red: Colour) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    let ink = Ink(red, 3);
    for (k, x) in [-8.6, -6.6, -4.7, 1.2, 3.1, 5.2].into_iter().enumerate() {
        let y = 2.1 + 0.4 * chance(k, 109);
        ridden(s, wall, &HORSE, [0.52, 0.66], pose(x, y, 1.15), ink);
    }
    ridden(s, wall, &ELEPHANT, [0.42, 0.75], pose(-2.4, 2.0, 1.9), ink);
    for k in 0..7 {
        let x = 1.0 + 0.5 * k as f32;
        stamp(s, wall, &DANCER, pose(x, 4.9, 0.62), ink);
    }
    let foot = [[0.8, 4.85], [4.3, 4.85]].map(Vec2::from);
    line(s, wall, ink, &foot, 0.03);
}
