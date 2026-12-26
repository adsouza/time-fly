//! Manda Guéli in the Ennedi, Chad: a perched shelter in a sandstone cliff, its pied cattle and
//! small dark people painted over with white and red camels at full stretch.
use super::beasts::{CATTLE, HORSE, PIED, ridden};
use super::figures::{Figure, HUNTER, Ink, Wall, draw, pose, stamp};
use super::lindosa::DANCER;
use super::rock::{Rock, along, block, boulder, chance, corner, noise};
use super::*;

const SANDSTONE: [Colour; 3] = [[142, 88, 58], [174, 112, 74], [200, 138, 96]];
const WALL: [Colour; 3] = [[218, 172, 124], [224, 180, 132], [230, 188, 141]];
const SAND: [Colour; 3] = [[204, 160, 112], [216, 174, 126], [226, 188, 142]];
const RED: Colour = [152, 52, 34];
const BROWN: Colour = [92, 48, 36];
const WHITE: Colour = [244, 236, 220];

/// The painted wall stands at the back of a ledge this high (m) over the talus.
const LEDGE: f32 = 15.0;
const FOOT: Vec2 = Vec2::new(8.0, LEDGE + 0.2);
const HEAD: Vec2 = Vec2::new(8.6, LEDGE + 4.8);
/// The painted wall's half length (m).
const HALF: f32 = 15.0;

pub(super) fn manda_gueli(s: &mut Site) {
    let section = |x: f32| {
        let out = along(
            &[
                [-HALF - 4.5, 3.4],
                [-HALF - 0.6, 0.0],
                [HALF + 0.6, 0.0],
                [HALF + 4.0, 3.6],
            ],
            x,
        );
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let (rough, look) = if out > 0.8 { (0.9, 0) } else { (0.0, 1) };
        let crest = 47.0 + 5.0 * wave(13.0, 6) + 2.4 * wave(4.5, 7);
        vec![
            corner(FOOT.x + 19.0 + 2.0 * wave(9.0, 3), 0.0, 4, 1.2, 2),
            corner(FOOT.x + 5.4, 8.6, 4, 1.0, 0),
            corner(FOOT.x + 1.5 + out, LEDGE, 1, 0.0, 0),
            corner(FOOT.x + out, FOOT.y, 5, rough, look),
            corner(HEAD.x + out, HEAD.y, 2, 0.3, 0),
            corner(HEAD.x + 4.0 + 0.8 * wave(4.0, 2), HEAD.y + 2.2, 6, 1.2, 0),
            corner(HEAD.x + 2.6, 0.76 * crest, 5, 1.6, 0),
            corner(HEAD.x - 3.0, crest, 5, 1.6, 0),
            corner(-13.0, crest - 3.0, 6, 2.0, 0),
            corner(-28.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 40.0,
        ends_m: 12.0,
        step_m: 1.3,
        beds_m: Vec2::new(15.0, 2.0),
        palettes: &[SANDSTONE, WALL, SAND],
        seed: 191,
        section: &section,
    }
    .build(s);
    // The towers it stands among, cut from the same plateau.
    for (i, (at, yaw, size)) in [
        ([-66.0, -14.0], 0.25, [17.0, 36.0, 22.0]),
        ([62.0, -20.0], -0.3, [13.0, 44.0, 18.0]),
        ([84.0, 2.0], 0.5, [8.0, 21.0, 11.0]),
        ([-91.0, 6.0], -0.4, [7.0, 15.0, 10.0]),
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::from(at), yaw, |o| {
            block(o, SANDSTONE, size, 320 + i as u32)
        });
    }
    for (i, [x, z, r]) in [
        [-22.0, 25.0, 3.0],
        [-7.0, 27.5, 2.0],
        [9.0, 26.5, 2.7],
        [25.0, 24.0, 3.4],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, SANDSTONE, at, Vec3::new(r, r * 0.8, r), 300 + i as u32);
    }
    if !s.full() {
        return;
    }
    let faded = match s.phase {
        Some("worn") => 0.3,
        Some("fresh") => 0.12,
        _ => 0.0,
    };
    let inks = |more: f32| [RED, BROWN, WHITE].map(|c| blend(c, WALL[1], faded + more));
    cattle(s, inks(0.05));
    if s.phase != Some("begun") {
        camels(s, inks(-0.1));
    }
}

/// The herders' time: long-horned cattle, red, dark or pied, and small dark people.
fn cattle(s: &mut Site, [red, brown, white]: [Colour; 3]) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    for k in 0..24_usize {
        let r = |salt: usize| chance(6 * k + salt, 193);
        let (row, column) = (k % 2, k / 2);
        let x = -14.4 + 2.35 * column as f32 + 0.5 * r(0) + 0.9 * row as f32;
        let y = 0.5 + 1.75 * row as f32 + 0.4 * r(1);
        let at = pose(x, y, 1.2 + 0.4 * r(2));
        let coat = [red, brown, white, red][(r(3) * 4.0) as usize % 4];
        let ink = Some(Ink(coat, 0));
        draw(s, wall, &CATTLE, at, [ink, ink]);
        if coat != white && r(4) < 0.6 {
            draw(s, wall, &PIED, at, [Some(Ink(white, 1)), None]);
        }
    }
    for k in 0..26_usize {
        let r = |salt: usize| chance(4 * k + salt, 197);
        let at = pose(-14.4 + 1.1 * k as f32, 0.2 + 3.7 * r(0), 0.42);
        let figure = if r(1) < 0.5 { &DANCER } else { &HUNTER };
        stamp(s, wall, figure, at, Ink(brown, 1));
    }
}

/// The camel riders, white and red at the gallop from one end of the wall to the other, with
/// horsemen among them.
fn camels(s: &mut Site, [red, brown, white]: [Colour; 3]) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    for k in 0..16_usize {
        let r = |salt: usize| chance(5 * k + salt, 199);
        let x = -14.2 + 1.78 * k as f32 + 0.3 * r(0);
        let y = [0.4, 2.3, 1.3][k % 3] + 0.3 * r(1);
        let colour = [white, red, white, brown][k % 4];
        let at = pose(x, y, 1.45 + 0.3 * r(2));
        if k % 5 == 3 {
            let at = pose(x, y, 1.2);
            ridden(s, wall, &HORSE, [0.52, 0.66], at, Ink(red, 3));
        } else {
            ridden(
                s,
                wall,
                &GALLOPING,
                [0.55, 0.70],
                at,
                Ink(colour, 2 + k % 2),
            );
        }
    }
}

/// A camel at a flying gallop, neck out and legs flung fore and aft.
const GALLOPING: Figure = Figure {
    fills: &[&[
        [-0.06, 0.74],
        [-0.03, 0.82],
        [0.06, 0.83],
        [0.12, 0.74],
        [0.18, 0.60],
        [0.27, 0.58],
        [0.38, 0.64],
        [0.50, 0.78],
        [0.62, 0.68],
        [0.78, 0.58],
        [0.86, 0.48],
        [0.80, 0.36],
        [0.64, 0.38],
        [0.46, 0.34],
        [0.30, 0.34],
        [0.18, 0.42],
        [0.10, 0.56],
        [0.03, 0.70],
    ]],
    lines: &[
        (0.05, &[[0.26, 0.40], [0.04, 0.26], [-0.16, 0.22]]),
        (0.05, &[[0.32, 0.38], [0.14, 0.16], [-0.04, 0.06]]),
        (0.05, &[[0.78, 0.42], [0.98, 0.28], [1.18, 0.26]]),
        (0.05, &[[0.72, 0.40], [0.88, 0.18], [1.06, 0.08]]),
        (0.025, &[[0.85, 0.50], [0.98, 0.56], [1.06, 0.50]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&GALLOPING];
