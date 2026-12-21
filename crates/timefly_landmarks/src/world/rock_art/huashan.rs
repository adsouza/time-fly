//! Huashan on the Ming River in Guangxi: a karst cliff crowded with red figures, their arms
//! raised and knees bent, round leaders with ringed swords, dogs and bronze drums.
use super::figures::{Figure, Ink, Wall, dab, draw, line, pose, stamp};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const KARST: [Colour; 3] = [[138, 132, 118], [160, 153, 136], [180, 172, 152]];
const WASHED: [Colour; 3] = [[190, 166, 128], [202, 182, 146], [212, 196, 164]];
const SCRUB: [Colour; 3] = [[74, 92, 54], [92, 108, 64], [128, 128, 98]];
const HEMATITE: Colour = [164, 46, 30];

/// The painted wall in three panels, each flat and set a little apart from the next: from and to
/// (x), and how far back it stands.
const PANELS: [[f32; 3]; 3] = [[-86.0, -21.0, 0.6], [-18.0, 50.0, 0.0], [53.0, 86.0, 0.8]];
/// The painted wall's foot and head, `(z, y)`: it leans out over the river.
const FOOT: Vec2 = Vec2::new(22.0, 11.0);
const HEAD: Vec2 = Vec2::new(24.5, 53.0);
/// A group of figures has a patch of wall about this wide and high (m) to itself.
const GROUP_M: Vec2 = Vec2::new(7.6, 6.3);
const GROUP_ROWS: usize = 6;

/// The point of the wall's slope at height `y`.
fn slope(y: f32, back: f32) -> Vec2 {
    let t = (y - FOOT.y) / (HEAD.y - FOOT.y);
    FOOT.lerp(HEAD, t) - Vec2::X * back
}

pub(super) fn cliff(s: &mut Site) {
    let backs: Vec<[f32; 2]> = PANELS
        .iter()
        .flat_map(|[from, to, back]| [[*from, *back], [*to, *back]])
        .collect();
    let section = |x: f32| {
        let back = along(&backs, x);
        let wave = |long: f32, seed| 0.5 + 0.5 * noise(Vec2::new(x / long, 0.0), seed);
        // The washed wall ends in a wandering ledge at its foot and under a ragged brow.
        let foot = slope(FOOT.y - 5.0 * wave(8.0, 4), back);
        let head = slope(HEAD.y - 1.0 + 9.0 * wave(11.0, 9), back);
        let brow = 0.7 + 5.0 * wave(9.0, 2).powi(2);
        let crest = 88.0 - 0.0014 * x * x + 24.0 * wave(31.0, 6) + 9.0 * wave(9.0, 7);
        let behind = 14.0 * wave(26.0, 8);
        // Past the panels the wall is as rough and grey as the rest.
        let (bare, look) = match x.abs() - 91.0 - 7.0 * wave(5.0, 1) {
            past if past > 0.0 => (1.4, 0),
            _ => (0.0, 1),
        };
        let scree = |seed| if wave(12.0, seed) > 0.62 { 0 } else { 2 };
        vec![
            corner(30.0 + 2.0 * wave(7.0, 3), 0.0, 3, 0.9, 0),
            corner(foot.x + 1.5 + 3.0 * wave(6.0, 5), foot.y - 1.5, 1, 0.5, 2),
            corner(foot.x, foot.y, 16, bare, look),
            corner(head.x, head.y, 2, 0.5, 0),
            corner(head.x + brow, head.y + 2.0 + brow, 9, 1.8, 0),
            corner(20.0, 0.84 * crest, 4, 1.8, 0),
            corner(9.0, crest, 5, 2.2, 2),
            corner(-12.0 - 0.4 * behind, 0.93 * crest, 5, 2.8, scree(14)),
            corner(-24.0 - 0.7 * behind, 0.62 * crest, 4, 2.8, scree(12)),
            corner(-31.0 - behind, 0.34 * crest, 4, 2.4, scree(13)),
            corner(-40.0 - behind, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: 125.0,
        ends_m: 38.0,
        step_m: 2.2,
        beds_m: Vec2::new(5.0, 26.0),
        palettes: &[KARST, WASHED, SCRUB],
        seed: 67,
        section: &section,
    }
    .build(s);
    for (i, [x, r]) in [[-70.0, 3.4], [-31.0, 2.2], [12.0, 2.8], [58.0, 3.8]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, 34.0);
        boulder(s, KARST, at, Vec3::new(r, r * 0.8, r), 150 + i as u32);
    }
    if !s.full() {
        return;
    }
    let ink = match s.phase {
        Some("worn") => blend(HEMATITE, WASHED[1], 0.32),
        Some("fresh") => blend(HEMATITE, WASHED[1], 0.08),
        _ => HEMATITE,
    };
    for (i, panel) in PANELS.iter().enumerate() {
        // The middle of the cliff filled first, by this telling, and its ends after it.
        if i == 1 || s.phase != Some("begun") {
            crowd(s, panel, 300 + 20 * i as u32, Ink(ink, 0));
        }
    }
}

/// Fills a panel with groups of figures shoulder to shoulder, thinning out up the wall.
fn crowd(s: &mut Site, &[from, to, back]: &[f32; 3], seed: u32, ink: Ink) {
    let middle = (from + to) / 2.0;
    let wall = &Wall::over(middle, slope(FOOT.y, back), slope(HEAD.y, back));
    // Clear of the facets that turn into the next panel.
    let across = (to - from) / 2.0 - 2.4;
    let columns = (2.0 * across / GROUP_M.x).floor();
    let cell = Vec2::new(2.0 * across / columns, GROUP_M.y);
    for column in 0..columns as usize {
        let lift = 1.6 * chance(column, seed + 9);
        for row in 0..GROUP_ROWS {
            let k = column * GROUP_ROWS + row;
            if chance(k, seed + 1) < 0.02 + 0.016 * (row * row) as f32 {
                continue;
            }
            // Every other row of groups starts half a group on.
            let on = column as f32 + 0.5 * (row % 2) as f32;
            if on + 1.0 > columns {
                continue;
            }
            let at = Vec2::new(-across + cell.x * on, 0.7 + lift + cell.y * row as f32);
            if chance(k, seed + 2) < 0.42 {
                court(s, wall, at, cell, seed * 100 + k as u32, ink);
            } else {
                files(s, wall, [at, at + cell], seed * 100 + k as u32, ink);
            }
        }
    }
}

/// A leader over a dog, a drum at one side, and the small figures round them.
fn court(s: &mut Site, wall: &Wall, at: Vec2, cell: Vec2, seed: u32, ink: Ink) {
    let size = 1.9 + 1.1 * chance(0, seed);
    let side = if chance(1, seed) < 0.5 { -1.0 } else { 1.0 };
    let mid = at + Vec2::new(cell.x * (0.42 + 0.16 * chance(2, seed)), 0.5 * size + 0.1);
    draw(
        s,
        wall,
        &LEADER,
        pose(mid.x, mid.y, size),
        [Some(ink), Some(ink)],
    );
    let hilt = mid + Vec2::new(-0.40, 0.44) * size;
    ring(s, wall, ink, hilt, 0.07 * size);
    let dog = pose(mid.x, mid.y - 0.45 * size, 0.42 * size);
    stamp(s, wall, &DOG, dog, ink);
    let drum = mid + Vec2::new(0.70 * side, 0.12) * size;
    ring(s, wall, ink, drum, 0.17 * size);
    dab(s, wall, ink, drum, 0.07 * size, seed);
    // The files on both sides, and one overhead.
    let reach = 0.52 * size;
    let top = mid.y + 1.12 * size;
    let end = at + cell;
    files(s, wall, [at, Vec2::new(mid.x - reach, top)], seed + 1, ink);
    let from = Vec2::new(mid.x + reach + 0.4 * size * (side + 1.0) / 2.0, at.y);
    files(s, wall, [from, Vec2::new(end.x, top)], seed + 2, ink);
    files(s, wall, [Vec2::new(at.x, top), end], seed + 3, ink);
}

/// Files of small figures, one over another, between two corners of the wall. The figures of a
/// patch stand alike, but each file has its own size, start, end and slant.
fn files(s: &mut Site, wall: &Wall, [lo, hi]: [Vec2; 2], seed: u32, ink: Ink) {
    let r = |k: usize, salt| chance(k, seed * 7 + salt);
    let (figure, right) = match r(0, 1) {
        c if c < 0.16 => (&PROFILE, true),
        c if c < 0.32 => (&PROFILE, false),
        _ => (&SQUAT, false),
    };
    let common = 0.95 + 0.7 * r(1, 1);
    let mut y = lo.y;
    for file in 0.. {
        let size = common * (0.8 + 0.4 * r(file, 2));
        if y + size > hi.y {
            break;
        }
        let gap = 0.86 * size;
        let [from, to] = [lo.x + 1.3 * r(file, 3), hi.x - 1.3 * r(file, 4)];
        let slant = 0.16 * (r(file, 5) - 0.5);
        for i in 0..((to - from) / gap).max(0.0) as usize {
            let k = 40 * file + i;
            if r(k, 6) < 0.05 {
                continue;
            }
            let along = gap * (i as f32 + 0.5 + 0.2 * (r(k, 7) - 0.5));
            let up = slant * (along - 0.5 * (to - from)) + 0.14 * size * r(k, 8);
            let mut place = pose(from + along, y + up, size * (0.86 + 0.24 * r(k, 9)));
            if right {
                place = place.facing_right();
            }
            stamp(s, wall, figure, place, ink);
        }
        y += 1.1 * size;
    }
}

fn ring(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, r: f32) {
    let run: Vec<Vec2> = (0..=12)
        .map(|i| at + Vec2::from_angle(TAU * i as f32 / 12.0) * r)
        .collect();
    line(s, wall, ink, &run, 0.3 * r);
}

/// The figure of every panel on the Zuo and Ming: seen from the front, elbows out and hands
/// up, knees out and half squatting.
const SQUAT: Figure = Figure {
    fills: &[
        &[
            [0.08, 0.84],
            [0.08, 0.96],
            [0.0, 1.0],
            [-0.08, 0.96],
            [-0.08, 0.84],
            [0.0, 0.78],
        ],
        &[[0.13, 0.76], [-0.13, 0.76], [-0.07, 0.36], [0.07, 0.36]],
    ],
    lines: &[
        (0.075, &[[0.08, 0.72], [0.33, 0.64], [0.36, 0.92]]),
        (0.075, &[[-0.08, 0.72], [-0.33, 0.64], [-0.36, 0.92]]),
        (0.085, &[[0.02, 0.40], [0.29, 0.31], [0.25, 0.0]]),
        (0.085, &[[-0.02, 0.40], [-0.29, 0.31], [-0.25, 0.0]]),
    ],
};

/// The smaller figures that file along in profile, facing left.
const PROFILE: Figure = Figure {
    fills: &[
        &[
            [0.06, 0.84],
            [0.05, 0.96],
            [-0.03, 1.0],
            [-0.11, 0.94],
            [-0.09, 0.84],
            [-0.01, 0.78],
        ],
        &[[0.10, 0.76], [-0.07, 0.76], [0.02, 0.36], [0.16, 0.36]],
    ],
    lines: &[
        (0.07, &[[-0.02, 0.72], [-0.20, 0.60], [-0.30, 0.86]]),
        (0.085, &[[0.09, 0.40], [-0.15, 0.31], [-0.06, 0.0]]),
        (0.085, &[[0.10, 0.40], [0.06, 0.20], [0.22, 0.0]]),
    ],
};

/// A leader: the same pose, larger, with a horned headdress and a sword at the waist.
const LEADER: Figure = Figure {
    fills: &[
        &[
            [0.08, 0.82],
            [0.09, 0.93],
            [0.0, 0.97],
            [-0.09, 0.93],
            [-0.08, 0.82],
            [0.0, 0.76],
        ],
        &[
            [0.16, 0.76],
            [0.0, 0.79],
            [-0.16, 0.76],
            [-0.10, 0.55],
            [-0.08, 0.36],
            [0.08, 0.36],
            [0.10, 0.55],
        ],
    ],
    lines: &[
        (0.07, &[[0.10, 0.73], [0.35, 0.64], [0.38, 0.94]]),
        (0.07, &[[-0.10, 0.73], [-0.35, 0.64], [-0.38, 0.94]]),
        (0.085, &[[0.02, 0.40], [0.31, 0.32], [0.27, 0.0]]),
        (0.085, &[[-0.02, 0.40], [-0.31, 0.32], [-0.27, 0.0]]),
        (0.035, &[[0.04, 0.93], [0.10, 1.04], [0.20, 1.08]]),
        (0.035, &[[-0.04, 0.93], [-0.10, 1.04], [-0.20, 1.08]]),
        (0.035, &[[-0.34, 0.45], [0.0, 0.48], [0.34, 0.53]]),
    ],
};

/// The dog under each leader's feet.
const DOG: Figure = Figure {
    fills: &[&[
        [-0.62, 0.72],
        [-0.36, 0.86],
        [0.42, 0.78],
        [0.46, 0.52],
        [-0.34, 0.52],
    ]],
    lines: &[
        (0.12, &[[-0.30, 0.60], [-0.36, 0.0]]),
        (0.12, &[[0.38, 0.60], [0.42, 0.0]]),
        (0.09, &[[0.40, 0.72], [0.62, 0.95], [0.80, 0.90]]),
        (0.09, &[[-0.38, 0.80], [-0.34, 1.0]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&SQUAT, &PROFILE, &LEADER, &DOG];
