//! Tamgaly in Kazakhstan, the fourth group: steps of shining dark rock over a small canyon, its
//! sun-headed gods ranged above a row of dancers.
use super::altai::chariot;
use super::beasts::{AUROCHS, CAMEL, CATTLE, DEER, HORSE, IBEX, ORANT};
use super::figures::{Figure, Ink, Wall, dab, draw, line, pose, ring};
use super::game_pass::ARCHER;
use super::lindosa::DANCER;
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const VARNISH: [Colour; 3] = [[62, 48, 43], [71, 55, 48], [81, 63, 54]];
const ROCK: [Colour; 3] = [[92, 72, 60], [116, 92, 74], [140, 114, 92]];
const STEPPE: [Colour; 3] = [[136, 128, 82], [154, 144, 96], [170, 156, 112]];
const PECKED: Colour = [218, 184, 144];

/// The faces, each flat: from and to (x), and how far back it stands.
const FACES: [[f32; 3]; 3] = [[-17.0, -7.0, 0.7], [-5.4, 5.4, 0.0], [7.0, 17.0, 0.8]];
const FOOT: Vec2 = Vec2::new(5.6, 1.5);
const HEAD: Vec2 = Vec2::new(5.0, 6.7);

pub(super) fn sun_gods(s: &mut Site) {
    let backs: Vec<[f32; 2]> = FACES
        .iter()
        .flat_map(|[from, to, back]| [[*from, *back], [*to, *back]])
        .collect();
    let section = |x: f32| {
        let back = along(&backs, x);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let past = x.abs() > 17.6;
        let (rough, look) = if past { (0.7, 1) } else { (0.0, 0) };
        let crest = 14.0 + 1.6 * wave(8.0, 6);
        vec![
            corner(FOOT.x + 3.6 + 0.6 * wave(4.0, 3), 0.0, 2, 0.3, 2),
            corner(FOOT.x + 0.7 - back, FOOT.y - 0.3, 1, 0.1, 1),
            corner(FOOT.x - back, FOOT.y, 5, rough, look),
            corner(HEAD.x - back, HEAD.y, 2, 0.2, 1),
            corner(HEAD.x - 1.8 - back, HEAD.y + 0.8, 3, 0.5, 2),
            corner(HEAD.x - 2.6, HEAD.y + 3.4, 2, 0.5, 0),
            corner(HEAD.x - 5.4, crest - 1.6, 4, 0.7, 1),
            corner(-6.0, crest, 5, 0.9, 2),
            corner(-20.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 24.0,
        ends_m: 7.0,
        step_m: 0.9,
        beds_m: Vec2::new(4.0, 1.5),
        palettes: &[VARNISH, ROCK, STEPPE],
        seed: 157,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [[-13.0, 10.5, 1.3], [-6.0, 11.0, 0.8], [11.0, 11.2, 1.5]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, ROCK, at, Vec3::new(r, r * 0.7, r), 280 + i as u32);
    }
    if !s.full() {
        return;
    }
    let dulled = match s.phase {
        Some("worn") => 0.34,
        Some("fresh") => 0.1,
        _ => 0.0,
    };
    let ink = Ink(blend(PECKED, VARNISH[1], dulled), 0);
    let wall = |i: usize| {
        let [from, to, back] = FACES[i];
        let set = Vec2::X * back;
        Wall::over((from + to) / 2.0, FOOT - set, HEAD - set)
    };
    pantheon(s, &wall(1), ink);
    beasts(s, &wall(0), &wall(2), ink);
    if s.phase != Some("begun") {
        let ink = Ink(blend(PECKED, VARNISH[1], 0.5 * dulled), 1);
        chase(s, &wall(0), ink, 163);
        chase(s, &wall(2), ink, 167);
    }
}

/// The great panel: seven gods over ten dancers, with a worshipper and a woman giving birth.
fn pantheon(s: &mut Site, wall: &Wall, ink: Ink) {
    let both = [Some(ink), Some(ink)];
    for (k, [x, y, size]) in [
        [-4.2, 2.9, 1.5],
        [-2.8, 3.3, 1.3],
        [-1.4, 3.0, 1.6],
        [0.1, 3.4, 1.4],
        [1.5, 2.9, 1.6],
        [2.9, 3.3, 1.4],
        [4.2, 2.9, 1.5],
    ]
    .into_iter()
    .enumerate()
    {
        sun_head(s, wall, ink, Vec2::new(x, y), size, k);
    }
    for i in 0..10 {
        let x = -3.6 + 0.62 * i as f32;
        draw(s, wall, &DANCER, pose(x, 1.5, 0.75), both);
    }
    draw(s, wall, &ORANT, pose(3.6, 1.2, 1.1), both);
    draw(s, wall, &BIRTH, pose(-4.3, 0.9, 1.1), both);
    draw(s, wall, &CATTLE, pose(-2.6, 0.35, 0.95), both);
    draw(s, wall, &HORSE, pose(0.3, 0.4, 0.9), both);
}

/// A god with the sun for a head: rings within rings, or a ring of dots, and rays round it.
fn sun_head(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, size: f32, k: usize) {
    let both = [Some(ink), Some(ink)];
    draw(s, wall, &GOD, pose(at.x, at.y, size), both);
    let sun = at + Vec2::Y * 0.80 * size;
    let r = 0.17 * size;
    ring(s, wall, ink, sun, r, 0.05 * size);
    if k.is_multiple_of(2) {
        ring(s, wall, ink, sun, 0.5 * r, 0.04 * size);
    } else {
        dab(s, wall, ink, sun, 0.35 * r, k as u32);
    }
    let rays = 11 + k % 4;
    for i in 0..rays {
        let ray = Vec2::from_angle(TAU * i as f32 / rays as f32);
        if k % 3 == 1 {
            dab(s, wall, ink, sun + 1.5 * r * ray, 0.035 * size, i as u32);
        } else {
            let ends = [sun + 1.15 * r * ray, sun + 1.7 * r * ray];
            line(s, wall, ink, &ends, 0.03 * size);
        }
    }
}

/// The herds of the same carvers on the faces to either side: bulls, horses, camels, a chariot.
fn beasts(s: &mut Site, left: &Wall, right: &Wall, ink: Ink) {
    let both = [Some(ink), Some(ink)];
    for (wall, figure, x, y, size) in [
        (left, &AUROCHS, -4.4, 2.4, 2.2),
        (left, &HORSE, -1.4, 3.0, 1.5),
        (left, &CAMEL, 1.4, 2.4, 1.7),
        (left, &CATTLE, -3.0, 0.5, 1.5),
        (left, &HORSE, 2.4, 0.5, 1.3),
        (right, &CATTLE, -4.2, 2.6, 1.8),
        (right, &AUROCHS, 1.6, 2.7, 2.0),
        (right, &HORSE, -4.0, 0.6, 1.4),
        (right, &CAMEL, 2.6, 0.5, 1.5),
    ] {
        draw(s, wall, figure, pose(x, y, size), both);
    }
    chariot(s, right, ink, Vec2::new(-0.9, 1.5), 1.5);
    draw(s, left, &ARCHER, pose(0.6, 0.6, 1.1), both);
}

/// The Saka's smaller animals between them: wild goats and deer run down by hunters.
fn chase(s: &mut Site, wall: &Wall, ink: Ink, seed: u32) {
    let both = [Some(ink), Some(ink)];
    for k in 0..11_usize {
        let r = |salt: usize| chance(4 * k + salt, seed);
        let x = -4.6 + 0.86 * k as f32 + 0.3 * r(0);
        let y = [4.3, 1.9, 0.1][k % 3] + 0.25 * r(1);
        let figure = if k % 4 == 3 { &DEER } else { &IBEX };
        draw(s, wall, figure, pose(x, y, 0.5 + 0.2 * r(2)), both);
    }
    draw(s, wall, &ARCHER, pose(4.3, 4.2, 0.7), both);
}

/// A god's body under its sun.
const GOD: Figure = Figure {
    fills: &[&[[-0.07, 0.62], [0.07, 0.62], [0.06, 0.28], [-0.06, 0.28]]],
    lines: &[
        (0.05, &[[0.05, 0.56], [0.20, 0.46], [0.16, 0.30]]),
        (0.05, &[[-0.05, 0.56], [-0.22, 0.52], [-0.30, 0.64]]),
        (0.055, &[[0.03, 0.30], [0.10, 0.14], [0.05, 0.0]]),
        (0.055, &[[-0.03, 0.30], [-0.10, 0.14], [-0.05, 0.0]]),
    ],
};
/// A woman giving birth, knees drawn up.
const BIRTH: Figure = Figure {
    fills: &[
        &[[-0.08, 0.92], [0.0, 1.0], [0.08, 0.92], [0.0, 0.82]],
        &[[-0.09, 0.80], [0.09, 0.80], [0.11, 0.42], [-0.11, 0.42]],
        &[[-0.05, 0.26], [0.0, 0.32], [0.05, 0.26], [0.0, 0.18]],
    ],
    lines: &[
        (0.06, &[[0.08, 0.76], [0.28, 0.62], [0.24, 0.44]]),
        (0.06, &[[-0.08, 0.76], [-0.28, 0.62], [-0.24, 0.44]]),
        (0.07, &[[0.08, 0.44], [0.36, 0.42], [0.28, 0.10]]),
        (0.07, &[[-0.08, 0.44], [-0.36, 0.42], [-0.28, 0.10]]),
        (0.04, &[[0.0, 0.42], [0.0, 0.30]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&GOD, &BIRTH];
