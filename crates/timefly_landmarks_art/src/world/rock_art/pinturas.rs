//! Cueva de las Manos (Río Pinturas, Patagonia): a tall shelter mouth in a canyon wall and the
//! overhung faces to either side, crowded with stencilled hands over older hunting scenes.
use super::figures::{Figure, GUANACO, HUNTER, Ink, Wall, dab, draw, line, pose, stencil};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const CLIFF: [Colour; 3] = [[150, 112, 92], [170, 130, 104], [186, 148, 120]];
const INNER: [Colour; 3] = [[168, 134, 108], [178, 144, 116], [184, 150, 122]];
const TOP: [Colour; 3] = [[146, 130, 96], [156, 138, 104], [166, 146, 112]];
const BARE: Colour = [180, 146, 118];
const BLACK: Colour = [44, 34, 32];
const OXBLOOD: Colour = [118, 34, 30];
const RED: Colour = [168, 58, 38];
const OCHRE: Colour = [204, 138, 48];
const WHITE: Colour = [232, 224, 206];

/// The canyon wall's face stands here, its shelter's back wall [`DEEP`] behind.
const FACE_Z: f32 = 11.0;
const DEEP: f32 = 14.0;
/// The faces either side of the mouth hang over their feet by this much.
const LEAN: f32 = 2.6;

/// How far back the foot of the wall stands at `x`, and how high its overhang starts.
const DEPTH: &[[f32; 2]] = &[
    [-33.0, 0.4],
    [-30.0, LEAN],
    [-10.0, LEAN],
    [-6.5, DEEP],
    [6.5, DEEP],
    [10.0, LEAN],
    [30.0, LEAN],
    [33.0, 0.4],
];
const LIP: &[[f32; 2]] = &[[-10.0, 6.5], [-5.0, 10.0], [5.0, 10.0], [10.0, 6.5]];

fn section(x: f32) -> Vec<rock::Corner> {
    let wave = 0.45 * noise(Vec2::new(x / 3.0, 0.0), 44);
    let (depth, lip) = (along(DEPTH, x), along(LIP, x) + wave);
    // The ceiling falls from the mouth to a low back wall.
    let back = lip - 0.42 * depth;
    let crest = 21.0 + along(&[[-30.0, -3.0], [-8.0, 0.5], [12.0, 2.0], [30.0, -2.0]], x);
    vec![
        corner(FACE_Z - depth, 0.0, 4, 0.0, 1),
        corner(FACE_Z - depth, back, 4, 0.25, 1),
        corner(FACE_Z, lip, 7, 0.9, 0),
        corner(FACE_Z - 1.8, crest, 4, 0.7, 2),
        corner(-9.0, crest - 1.5, 4, 1.2, 2),
        corner(-18.0, 0.0, 1, 0.0, 2),
    ]
}

pub(super) fn cueva_de_las_manos(s: &mut Site) {
    Rock {
        half_m: 36.0,
        ends_m: 7.0,
        step_m: 1.1,
        beds_m: Vec2::new(14.0, 1.8),
        palettes: &[CLIFF, INNER, TOP],
        seed: 41,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [[-19.0, 13.6, 1.5], [15.0, 14.4, 1.9], [26.0, 13.2, 1.2]]
        .into_iter()
        .enumerate()
    {
        boulder(
            s,
            CLIFF,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, r * 0.8, r * 0.9),
            60 + i as u32,
        );
    }
    if s.full() {
        paintings(s);
    }
}

fn wall(x: f32, depth: f32) -> Wall {
    let z = FACE_Z - depth;
    Wall::over(x, Vec2::new(z, 0.0), Vec2::new(z, 1.0))
}

/// The three phases, each over the last: the hunts, the hands, then signs in bright red.
fn paintings(s: &mut Site) {
    let phase = s.phase.unwrap_or("signs");
    let worn = match phase {
        "hunts" => 0.0,
        "hands" => 0.12,
        "signs" => 0.2,
        _ => 0.3,
    };
    let [left, back, right] = [wall(-20.0, LEAN), wall(0.0, DEEP), wall(20.0, LEAN)];
    hunts(s, &left, worn, 1);
    hunts(s, &right, worn, 2);
    // The first hunters left a few hands of their own.
    hands(s, &right, worn, 14, [8.5, 4.4], 5);
    if phase == "hunts" {
        return;
    }
    hands(s, &left, worn, 190, [9.0, 4.6], 11);
    hands(s, &right, worn, 150, [9.0, 4.6], 12);
    hands(s, &back, worn, 70, [5.8, 3.4], 13);
    if phase != "hands" {
        signs(s, &right, worn);
    }
}

/// A line of guanacos driven toward waiting hunters.
fn hunts(s: &mut Site, wall: &Wall, worn: f32, seed: u32) {
    for herd in 0..3_usize {
        let colour = [OXBLOOD, BLACK, OCHRE][(herd + seed as usize) % 3];
        let ink = Some(Ink(blend(colour, BARE, worn), 0));
        let (x0, y) = (-7.5 + 1.8 * herd as f32, 1.0 + 1.35 * herd as f32);
        for i in 0..9_usize {
            let sway = chance(i + herd * 20, seed);
            let at = pose(x0 + 1.05 * i as f32, y + 0.3 * sway, 0.5 + 0.2 * sway);
            draw(s, wall, &GUANACO, at, [ink, ink]);
        }
        for i in 0..4_usize {
            let step = chance(i + herd * 9, seed + 40);
            let at = pose(x0 - 1.5 + 0.42 * i as f32, y + 0.5 * step - 0.1, 0.42);
            draw(s, wall, &HUNTER, at.facing_right(), [ink, ink]);
        }
    }
}

/// `count` stencilled hands scattered over a wall's `[half-width, height]`, crowding to its
/// middle and laid over one another.
fn hands(s: &mut Site, wall: &Wall, worn: f32, count: usize, [half, high]: [f32; 2], seed: u32) {
    for i in 0..count {
        let r = |k: usize| chance(i * 7 + k, seed);
        let x = half * (r(0) + r(1) - 1.0);
        let y = 0.6 + (high - 1.1) * (0.35 * r(2) + 0.65 * r(3));
        let pigment = [OXBLOOD, BLACK, RED, WHITE, OCHRE, RED, OXBLOOD][(r(4) * 6.99) as usize];
        let hand = pose(x, y, 0.23 + 0.05 * r(5)).turned(1.3 * (r(6) - 0.5));
        // Left hands outnumber right by far: the pigment pipe was held in the right.
        let hand = if i % 11 == 0 {
            hand.facing_right()
        } else {
            hand
        };
        stencil(
            s,
            wall,
            [blend(pigment, BARE, worn), BARE],
            hand,
            seed * 97 + i as u32,
        );
    }
}

/// The last phase: zigzags, dots and a stick lizard in bright red.
fn signs(s: &mut Site, wall: &Wall, worn: f32) {
    let ink = Ink(blend([196, 44, 30], BARE, worn * 0.6), 3);
    for (row, x) in [(0, -4.4_f32), (1, 2.4)] {
        let run: Vec<Vec2> = (0..12)
            .map(|i| {
                let rise = if i % 2 == 0 { 0.0 } else { 0.22 };
                Vec2::new(x + 0.2 * i as f32, 4.1 + 0.35 * row as f32 + rise)
            })
            .collect();
        line(s, wall, ink, &run, 0.05);
    }
    for i in 0..14 {
        let at = Vec2::new(-1.4 + 0.22 * i as f32, 4.9 + 0.1 * chance(i, 3));
        dab(s, wall, ink, at, 0.06, i as u32);
    }
    draw(
        s,
        wall,
        &LIZARD,
        pose(5.6, 1.5, 0.9),
        [Some(ink), Some(ink)],
    );
}

/// The matuasto, a lizard seen from above.
const LIZARD: Figure = Figure {
    fills: &[&[
        [0.0, 1.0],
        [0.09, 0.88],
        [0.07, 0.78],
        [0.13, 0.60],
        [0.08, 0.38],
        [0.0, 0.0],
        [-0.08, 0.38],
        [-0.13, 0.60],
        [-0.07, 0.78],
        [-0.09, 0.88],
    ]],
    lines: &[
        (
            0.05,
            &[
                [-0.30, 0.86],
                [-0.24, 0.70],
                [0.0, 0.70],
                [0.24, 0.70],
                [0.30, 0.86],
            ],
        ),
        (
            0.05,
            &[
                [-0.30, 0.24],
                [-0.24, 0.42],
                [0.0, 0.44],
                [0.24, 0.42],
                [0.30, 0.24],
            ],
        ),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&GUANACO, &HUNTER, &LIZARD];
