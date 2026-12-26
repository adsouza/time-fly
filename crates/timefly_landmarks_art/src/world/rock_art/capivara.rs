//! Boqueirão da Pedra Furada in the Serra da Capivara, Brazil: a sandstone cliff leaning out over
//! 70 m of painted wall, its people, deer, rheas and capybaras small, red and never still.
use super::beasts::{DEER, OSTRICH};
use super::figures::{Figure, HUNTER, Ink, P, Wall, draw, line, pose, stamp};
use super::lindosa::DANCER;
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

/// The cliff is streaked from top to foot by the rain.
const STREAKED: [Colour; 3] = [[112, 88, 78], [178, 128, 98], [206, 158, 122]];
const WALL: [Colour; 3] = [[214, 174, 132], [221, 182, 141], [228, 190, 150]];
const CAATINGA: [Colour; 3] = [[96, 104, 62], [120, 118, 76], [150, 134, 102]];
const RED: Colour = [160, 48, 32];
const OCHRE: Colour = [206, 140, 44];
const WHITE: Colour = [240, 232, 214];
const GREY: Colour = [92, 88, 92];

/// The painted walls, each flat: from and to (x), and how far back it stands.
const PANELS: [[f32; 3]; 3] = [[-35.0, -13.0, 0.9], [-9.0, 13.0, 0.0], [17.0, 35.0, 1.0]];
const FOOT: Vec2 = Vec2::new(14.0, 1.6);
const HEAD: Vec2 = Vec2::new(16.0, 8.4);

pub(super) fn pedra_furada(s: &mut Site) {
    let backs: Vec<[f32; 2]> = PANELS
        .iter()
        .flat_map(|[from, to, back]| [[*from, *back], [*to, *back]])
        .collect();
    let section = |x: f32| {
        let back = along(&backs, x);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let past = x.abs() > 38.0 + 2.0 * wave(5.0, 1);
        let (bare, look) = if past { (1.0, 0) } else { (0.0, 1) };
        let crest = 54.0 + 5.0 * wave(17.0, 6) + 2.0 * wave(6.0, 7);
        vec![
            corner(FOOT.x + 9.0 + 1.4 * wave(6.0, 3), 0.0, 3, 0.4, 2),
            corner(FOOT.x + 1.0 - back, FOOT.y - 0.4, 1, 0.1, 0),
            corner(FOOT.x - back, FOOT.y, 6, bare, look),
            corner(HEAD.x - back, HEAD.y, 3, 0.4, 0),
            corner(HEAD.x + 6.0 + 1.2 * wave(9.0, 2), 13.5, 8, 1.4, 0),
            corner(HEAD.x + 4.0, 0.7 * crest, 5, 1.8, 0),
            corner(HEAD.x - 3.0, crest, 5, 1.6, 0),
            corner(-12.0, crest + 2.0, 6, 2.2, 2),
            corner(-34.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 58.0,
        ends_m: 15.0,
        step_m: 1.5,
        beds_m: Vec2::new(2.6, 34.0),
        palettes: &[STREAKED, WALL, CAATINGA],
        seed: 113,
        section: &section,
    }
    .build(s);
    for (i, [x, r]) in [[-29.0, 1.8], [-4.0, 1.2], [21.0, 2.3], [37.0, 1.5]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, FOOT.x + 10.5);
        boulder(s, STREAKED, at, Vec3::new(r, r * 0.8, r), 220 + i as u32);
    }
    if !s.full() {
        return;
    }
    let faded = if s.phase == Some("worn") { 0.32 } else { 0.0 };
    let inks = [RED, OCHRE, WHITE, GREY].map(|c| blend(c, WALL[1], faded));
    for (i, panel) in PANELS.iter().enumerate() {
        paint(s, panel, 600 + 10 * i as u32, inks);
    }
}

/// Fills a wall with scenes, each in a patch of its own that the next runs into.
fn paint(s: &mut Site, &[from, to, back]: &[f32; 3], seed: u32, inks: [Colour; 4]) {
    let set = Vec2::X * back;
    let wall = &Wall::over(from, FOOT - set, HEAD - set);
    let columns = ((to - from - 1.4) / 2.7).floor() as usize;
    for k in 0..3 * columns {
        let r = |salt: usize| chance(8 * k + salt, seed);
        let (row, column) = (k % 3, k / 3);
        let at = Vec2::new(
            0.1 + 2.7 * column as f32 + 0.65 * ((row + column) % 3) as f32 + 0.4 * r(0),
            0.25 + 2.0 * row as f32 + 0.75 * r(1),
        );
        let colour = match (r(2) * 12.0) as usize {
            0 => inks[1],
            1 => inks[2],
            2 => inks[3],
            _ => inks[0],
        };
        scene(s, wall, at, (r(3) * 7.0) as usize, Ink(colour, k % 2), &r);
    }
}

fn scene(s: &mut Site, wall: &Wall, at: Vec2, which: usize, ink: Ink, r: &impl Fn(usize) -> f32) {
    let both = [Some(ink), Some(ink)];
    match which {
        0 => family(s, wall, at, ink),
        1 => draw(s, wall, &DEER, pose(at.x + 0.2, at.y, 1.5), both),
        2 => tree_dance(s, wall, at, ink),
        3 => {
            for i in 0..4 {
                let rhea = pose(at.x + 0.62 * i as f32, at.y + 0.1 * r(4 + i), 0.6);
                draw(s, wall, &OSTRICH, rhea, both);
            }
        }
        4 => {
            // A hunt: the deer turns to run and the people close in.
            let deer = pose(at.x + 1.3, at.y + 0.3, 1.1).facing_right();
            draw(s, wall, &DEER, deer, both);
            for i in 0..4 {
                let x = at.x + 1.5 + 0.3 * i as f32;
                let hunter = pose(x, at.y + 0.35 * (i % 3) as f32, 0.45);
                stamp(s, wall, &HUNTER, hunter, ink);
            }
        }
        5 => {
            // People stacked shoulder on shoulder, as acrobats stand.
            for i in 0..6_usize {
                let row = usize::from(i > 2) + usize::from(i > 4);
                let x = [0.3, 0.75, 1.2, 0.52, 0.97, 0.75][i];
                let person = pose(at.x + x, at.y + 0.5 * row as f32, 0.55);
                stamp(s, wall, &DANCER, person, ink);
            }
        }
        _ => {
            for i in 0..7 {
                let x = at.x + 0.2 + 0.36 * i as f32;
                stamp(s, wall, &DANCER, pose(x, at.y + 0.2, 0.62), ink);
            }
        }
    }
}

/// A capybara and its young, the park's emblem.
fn family(s: &mut Site, wall: &Wall, at: Vec2, ink: Ink) {
    let both = [Some(ink), Some(ink)];
    draw(s, wall, &CAPYBARA, pose(at.x + 0.1, at.y, 1.4), both);
    for x in [1.55, 2.05] {
        draw(s, wall, &CAPYBARA, pose(at.x + x, at.y, 0.45), both);
    }
}

/// People round a branching tree, arms lifted.
fn tree_dance(s: &mut Site, wall: &Wall, at: Vec2, ink: Ink) {
    let run = |points: &[P]| -> Vec<Vec2> { points.iter().map(|p| at + Vec2::from(*p)).collect() };
    line(s, wall, ink, &run(&[[1.3, 0.0], [1.3, 1.5]]), 0.06);
    for i in 0..5 {
        let y = 0.5 + 0.2 * i as f32;
        let twig = [[1.05, y + 0.22], [1.3, y], [1.55, y + 0.22]];
        line(s, wall, ink, &run(&twig), 0.035);
    }
    for x in [0.25, 0.75, 1.85, 2.35] {
        stamp(s, wall, &DANCER, pose(at.x + x, at.y, 0.7), ink);
    }
}

const CAPYBARA: Figure = Figure {
    fills: &[&[
        [0.0, 0.44],
        [0.02, 0.56],
        [0.12, 0.62],
        [0.19, 0.68],
        [0.24, 0.61],
        [0.46, 0.66],
        [0.76, 0.64],
        [0.93, 0.50],
        [0.95, 0.32],
        [0.88, 0.20],
        [0.90, 0.0],
        [0.82, 0.0],
        [0.78, 0.18],
        [0.56, 0.20],
        [0.38, 0.18],
        [0.36, 0.0],
        [0.28, 0.0],
        [0.27, 0.22],
        [0.20, 0.36],
        [0.08, 0.38],
    ]],
    lines: &[
        (0.05, &[[0.42, 0.20], [0.44, 0.0]]),
        (0.05, &[[0.74, 0.20], [0.73, 0.0]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&CAPYBARA];
