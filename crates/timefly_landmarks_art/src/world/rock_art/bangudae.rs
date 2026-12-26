//! Bangudae at Daegok-ri: a flat panel under a jutting brow beside a stream near Ulsan, crowded
//! with whales, turtles and boats to one side and deer, boars and tigers to the other.
use super::beasts::{DEER, TURTLE};
use super::figures::{Figure, Ink, Pose, Wall, draw, engrave, line, pose};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const SHALE: [Colour; 3] = [[104, 96, 86], [126, 115, 102], [148, 135, 118]];
const PANEL: [Colour; 3] = [[142, 122, 102], [150, 129, 108], [157, 136, 115]];
const WOODS: [Colour; 3] = [[66, 88, 48], [82, 102, 56], [110, 108, 82]];
const PECKED: Colour = [220, 204, 174];

/// The panel's foot and head, `(z, y)`.
const FOOT: Vec2 = Vec2::new(6.0, 1.5);
const HEAD: Vec2 = Vec2::new(5.7, 6.9);

pub(super) fn panel(s: &mut Site) {
    let section = |x: f32| {
        // Past the smooth panel the cliff comes forward, rough as the rest.
        let out = along(&[[-16.0, 1.7], [-13.5, 0.0], [12.0, 0.0], [14.5, 1.9]], x);
        let rough = if out > 0.01 { 0.5 } else { 0.0 };
        let look = usize::from(out < 1.0);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let crest = 23.0 + 2.6 * wave(11.0, 6) + 1.0 * wave(4.0, 7);
        vec![
            corner(FOOT.x + 4.0 + 0.8 * wave(4.0, 3), 0.0, 2, 0.4, 0),
            corner(FOOT.x + out + 0.7, FOOT.y - 0.3, 1, 0.1, 0),
            corner(FOOT.x + out, FOOT.y, 6, rough, look),
            corner(HEAD.x + out, HEAD.y, 2, 0.2, 0),
            corner(HEAD.x + 2.4 + 0.4 * wave(3.0, 2), HEAD.y + 1.3, 6, 0.9, 0),
            corner(HEAD.x + 1.0, 0.75 * crest, 3, 0.9, 0),
            corner(HEAD.x - 3.0, crest, 4, 1.0, 2),
            corner(-8.0, crest + 1.0, 6, 1.4, 2),
            corner(-26.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 27.0,
        ends_m: 9.0,
        step_m: 0.9,
        beds_m: Vec2::new(7.0, 1.0),
        palettes: &[SHALE, PANEL, WOODS],
        seed: 83,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [[-14.0, 11.5, 1.2], [9.5, 12.5, 0.9], [17.0, 11.0, 1.6]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, SHALE, at, Vec3::new(r, r * 0.6, r), 180 + i as u32);
    }
    if s.full() {
        let dulled = match s.phase {
            Some("worn") => 0.45,
            Some("fresh") => 0.14,
            _ => 0.0,
        };
        let pecked = blend(PECKED, PANEL[1], dulled);
        sea(s, Ink(pecked, 0));
        if s.phase != Some("begun") {
            land(s, Ink(blend(pecked, PANEL[1], 0.12), 2));
        }
    }
}

fn wall() -> Wall {
    Wall::over(0.0, FOOT, HEAD)
}

/// The whales, pecked whole and swimming up the rock, with turtles at their head and boats.
fn sea(s: &mut Site, ink: Ink) {
    let wall = &wall();
    let both = [Some(ink), Some(ink)];
    // Each whale's place, length, and turn from straight up.
    for [x, y, long, turn] in [
        [-3.7, 2.3, 1.7, 0.10],
        [-3.0, 0.9, 1.3, -0.12],
        [-2.3, 2.7, 1.5, 0.05],
        [-1.7, 1.1, 1.4, 0.22],
        [-1.0, 2.9, 1.2, -0.18],
        [-4.5, 0.8, 1.2, 0.30],
        [-5.1, 2.6, 1.1, 0.42],
        [-0.6, 1.2, 1.1, -0.08],
        [-9.4, 1.3, 1.5, -0.35],
        [-8.2, 2.2, 1.0, 0.15],
    ] {
        whale(s, wall, pose(x, y, long).turned(turn), ink);
    }
    for [x, y] in [[-3.9, 4.35], [-3.3, 4.6], [-2.7, 4.35]] {
        draw(s, wall, &TURTLE, pose(x, y, 0.52), both);
    }
    for ([x, y], crew) in [([-1.7, 4.5], 9), ([-6.6, 1.1], 7), ([0.3, 0.4], 6)] {
        boat(s, wall, ink, Vec2::new(x, y), crew);
    }
    // The men who drum or call, one at the panel's head and one at its foot.
    draw(s, wall, &CALLER, pose(-4.8, 4.2, 0.7), both);
    draw(s, wall, &CALLER, pose(1.1, 1.3, 0.6).facing_right(), both);
}

/// A whale seen from above, with the grooves of its throat or a calf over its back.
fn whale(s: &mut Site, wall: &Wall, at: Pose, ink: Ink) {
    draw(s, wall, &WHALE, at, [Some(ink), Some(ink)]);
    let bare = Ink(PANEL[1], ink.1 + 1);
    if chance((at.at.x * 10.0).abs() as usize, 5) < 0.5 {
        for x in [-0.05, 0.0, 0.05] {
            let groove = [[x, 0.60], [0.7 * x, 0.88]].map(Vec2::from);
            let groove = groove.map(|p| at.at + Vec2::from_angle(at.turn).rotate(p) * at.size);
            line(s, wall, bare, &groove, 0.018 * at.size);
        }
    } else {
        let calf = Pose {
            at: at.at + Vec2::from_angle(at.turn).rotate(Vec2::new(0.0, 0.42)) * at.size,
            size: 0.36 * at.size,
            ..at
        };
        draw(s, wall, &WHALE, calf, [Some(bare), None]);
    }
}

fn boat(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, crew: usize) {
    let long = 0.13 * (crew + 3) as f32;
    let hull = [
        [0.0, 0.16],
        [0.18, 0.03],
        [0.5, 0.0],
        [0.82, 0.03],
        [1.0, 0.18],
    ];
    let hull = hull.map(|[x, y]| at + Vec2::new(x * long, y));
    line(
        s,
        wall,
        ink,
        &super::figures::rounded(&hull, false, 3),
        0.055,
    );
    for i in 0..crew {
        let foot = at + Vec2::new(0.13 * (i + 2) as f32, 0.04);
        line(s, wall, ink, &[foot, foot + Vec2::Y * 0.17], 0.035);
    }
}

/// The land animals, cut in outline over and beside the whales, and a fence with a beast in it.
fn land(s: &mut Site, ink: Ink) {
    let wall = &wall();
    let deer = [
        [1.2, 2.2, 0.8, 0.0],
        [2.3, 2.9, 0.7, 1.0],
        [3.2, 1.9, 0.9, 0.0],
        [4.5, 2.7, 0.7, 0.0],
        [5.8, 1.0, 0.8, 1.0],
        [2.0, 0.6, 0.7, 0.0],
        [8.2, 1.4, 0.8, 0.0],
        [9.6, 2.6, 0.7, 1.0],
        [-0.1, 3.7, 0.6, 0.0],
        [6.9, 3.0, 0.6, 1.0],
    ];
    for [x, y, size, right] in deer {
        engrave(s, wall, &DEER, turned(pose(x, y, size), right), ink, 0.028);
    }
    for [x, y, size, right] in [
        [3.3, 0.5, 1.0, 0.0],
        [1.0, 3.6, 0.9, 1.0],
        [4.4, 1.6, 0.8, 1.0],
        [7.0, 0.6, 1.0, 0.0],
    ] {
        engrave(s, wall, &TIGER, turned(pose(x, y, size), right), ink, 0.028);
    }
    for [x, y, size, right] in [
        [2.6, 4.2, 0.8, 0.0],
        [5.2, 3.7, 0.8, 1.0],
        [4.6, 0.4, 0.7, 0.0],
        [10.4, 0.9, 0.8, 0.0],
    ] {
        engrave(s, wall, &BOAR, turned(pose(x, y, size), right), ink, 0.032);
    }
    // The net: stakes and the ropes between them.
    let net = Vec2::new(-0.2, 2.75);
    for i in 0..6 {
        let x = 0.13 * i as f32;
        line(
            s,
            wall,
            ink,
            &[net + Vec2::X * x, net + Vec2::new(x, 0.55)],
            0.022,
        );
    }
    for i in 0..4 {
        let y = 0.05 + 0.15 * i as f32;
        line(
            s,
            wall,
            ink,
            &[net + Vec2::Y * y, net + Vec2::new(0.65, y)],
            0.022,
        );
    }
}

fn turned(at: Pose, right: f32) -> Pose {
    if right > 0.5 { at.facing_right() } else { at }
}

const WHALE: Figure = Figure {
    fills: &[&[
        [0.0, 1.0],
        [0.08, 0.94],
        [0.13, 0.78],
        [0.14, 0.58],
        [0.10, 0.34],
        [0.04, 0.14],
        [0.18, 0.05],
        [0.16, 0.0],
        [0.0, 0.05],
        [-0.16, 0.0],
        [-0.18, 0.05],
        [-0.04, 0.14],
        [-0.10, 0.34],
        [-0.14, 0.58],
        [-0.13, 0.78],
        [-0.08, 0.94],
    ]],
    lines: &[
        (0.05, &[[0.11, 0.66], [0.22, 0.56], [0.25, 0.46]]),
        (0.05, &[[-0.11, 0.66], [-0.22, 0.56], [-0.25, 0.46]]),
    ],
};
/// A person in profile with hands to the mouth and bent knees.
const CALLER: Figure = Figure {
    fills: &[
        &[[-0.06, 0.92], [0.02, 1.0], [0.09, 0.93], [0.02, 0.84]],
        &[[-0.05, 0.82], [0.10, 0.82], [0.13, 0.44], [-0.02, 0.42]],
    ],
    lines: &[
        (0.06, &[[0.0, 0.74], [-0.16, 0.76], [-0.10, 0.92]]),
        (0.07, &[[0.04, 0.44], [-0.10, 0.24], [-0.02, 0.0]]),
        (0.05, &[[-0.04, 0.46], [-0.18, 0.52]]),
    ],
};
const TIGER: Figure = Figure {
    fills: &[&[
        [0.0, 0.46],
        [0.06, 0.56],
        [0.16, 0.56],
        [0.28, 0.48],
        [0.60, 0.46],
        [0.84, 0.48],
        [0.90, 0.38],
        [0.88, 0.18],
        [0.90, 0.0],
        [0.82, 0.0],
        [0.80, 0.20],
        [0.70, 0.27],
        [0.36, 0.25],
        [0.32, 0.12],
        [0.32, 0.0],
        [0.24, 0.0],
        [0.23, 0.22],
        [0.16, 0.36],
        [0.04, 0.38],
    ]],
    lines: &[
        (0.03, &[[0.86, 0.44], [1.02, 0.48], [1.10, 0.66]]),
        (0.03, &[[0.32, 0.46], [0.35, 0.28]]),
        (0.03, &[[0.44, 0.45], [0.46, 0.27]]),
        (0.03, &[[0.56, 0.45], [0.58, 0.28]]),
        (0.03, &[[0.68, 0.46], [0.69, 0.28]]),
        (0.03, &[[0.79, 0.46], [0.79, 0.24]]),
    ],
};
const BOAR: Figure = Figure {
    fills: &[&[
        [0.0, 0.26],
        [0.10, 0.36],
        [0.20, 0.48],
        [0.38, 0.56],
        [0.66, 0.52],
        [0.86, 0.44],
        [0.90, 0.28],
        [0.86, 0.0],
        [0.79, 0.0],
        [0.76, 0.18],
        [0.42, 0.16],
        [0.38, 0.0],
        [0.31, 0.0],
        [0.29, 0.18],
        [0.16, 0.20],
        [0.03, 0.20],
    ]],
    lines: &[(0.03, &[[0.89, 0.40], [0.98, 0.34]])],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&WHALE, &CALLER, &TIGER, &BOAR];
