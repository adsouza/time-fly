//! Cerro Azul in the Serranía de La Lindosa, Colombia: sandstone walls over the forest, their
//! pale feet covered with thousands of small red animals, people, hands and signs.
use super::beasts::{DEER, TURTLE};
use super::figures::{Figure, Ink, Wall, draw, line, pose, stamp};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const SANDSTONE: [Colour; 3] = [[120, 104, 88], [150, 130, 106], [180, 158, 130]];
const PALE: [Colour; 3] = [[212, 186, 146], [220, 195, 156], [227, 204, 167]];
const FOREST: [Colour; 3] = [[58, 84, 40], [74, 100, 48], [104, 112, 72]];
const OCHRE: Colour = [160, 58, 34];

/// The painted walls, each flat: from and to (x), and how far back it stands.
const PANELS: [[f32; 3]; 3] = [[-78.0, -30.0, 0.9], [-26.0, 34.0, 0.0], [38.0, 80.0, 1.1]];
/// The foot and head of the painted walls, `(z, y)`: they lean out over a dry strip of ground.
const FOOT: Vec2 = Vec2::new(21.0, 2.6);
const HEAD: Vec2 = Vec2::new(23.0, 13.6);

pub(super) fn cerro_azul(s: &mut Site) {
    let backs: Vec<[f32; 2]> = PANELS
        .iter()
        .flat_map(|[from, to, back]| [[*from, *back], [*to, *back]])
        .collect();
    let section = |x: f32| {
        let back = along(&backs, x);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let past = x.abs() - 86.0 - 3.0 * wave(5.0, 1);
        let (bare, look) = if past > 0.0 { (1.2, 0) } else { (0.0, 1) };
        let crest = 50.0 + 6.0 * wave(29.0, 6) + 3.0 * wave(8.0, 7);
        let brow = 2.4 + 1.4 * wave(8.0, 2);
        vec![
            corner(FOOT.x + 9.0 + 1.6 * wave(7.0, 3), 0.0, 3, 0.7, 2),
            corner(FOOT.x + 1.2 - back, FOOT.y - 0.4, 1, 0.1, 0),
            corner(FOOT.x - back, FOOT.y, 8, bare, look),
            corner(HEAD.x - back, HEAD.y, 2, 0.4, 0),
            corner(HEAD.x + brow, HEAD.y + 1.0 + brow, 7, 1.6, 0),
            corner(HEAD.x + 0.5, 0.78 * crest, 3, 1.4, 0),
            corner(HEAD.x - 5.0, crest, 6, 1.8, 2),
            corner(-10.0, crest + 3.0, 6, 2.6, 2),
            corner(-34.0, 0.62 * crest, 4, 2.4, 0),
            corner(-48.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 106.0,
        ends_m: 24.0,
        step_m: 2.0,
        beds_m: Vec2::new(6.0, 12.0),
        palettes: &[SANDSTONE, PALE, FOREST],
        seed: 89,
        section: &section,
    }
    .build(s);
    for (i, [x, r]) in [[-58.0, 2.6], [-12.0, 1.8], [25.0, 2.2], [66.0, 3.0]]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(x, 0.0, 33.0);
        boulder(s, SANDSTONE, at, Vec3::new(r, r * 0.8, r), 190 + i as u32);
    }
    if !s.full() {
        return;
    }
    let faded = match s.phase {
        Some("worn") => 0.3,
        Some("fresh") => 0.1,
        _ => 0.0,
    };
    let ink = Ink(blend(OCHRE, PALE[1], faded), 0);
    for (i, panel) in PANELS.iter().enumerate() {
        if i == 1 || s.phase != Some("begun") {
            paint(s, panel, 500 + 20 * i as u32, ink);
        }
    }
}

/// How wide and high (m) a patch of wall each larger figure has with the small ones round it.
const PATCH: Vec2 = Vec2::new(3.4, 2.6);

fn paint(s: &mut Site, &[from, to, back]: &[f32; 3], seed: u32, ink: Ink) {
    let set = Vec2::X * back;
    let wall = &Wall::over((from + to) / 2.0, FOOT - set, HEAD - set);
    let half = (to - from) / 2.0 - 1.6;
    let columns = (2.0 * half / PATCH.x).floor();
    let wide = 2.0 * half / columns;
    for column in 0..columns as usize {
        for row in 0..4_usize {
            let k = column * 4 + row;
            // The wall is fullest where a person reaches, or a ladder does.
            if chance(k, seed) < 0.05 + 0.1 * row as f32 {
                continue;
            }
            let shift = 0.5 * wide * (row % 2) as f32;
            if column as f32 * wide + shift + wide > 2.0 * half {
                continue;
            }
            let x = -half + wide * column as f32 + shift;
            let y = 0.35 + PATCH.y * row as f32 + 0.3 * chance(k, seed + 1);
            patch(s, wall, Vec2::new(x, y), 1000 * seed + k as u32, ink);
        }
    }
}

/// One larger figure or sign, and small ones scattered beside and over it.
fn patch(s: &mut Site, wall: &Wall, at: Vec2, seed: u32, ink: Ink) {
    let r = |k: usize| chance(k, seed);
    let both = [Some(ink), Some(ink)];
    let size = 1.0 + 0.7 * r(0);
    let great = pose(at.x + 0.3 + 0.8 * r(1), at.y + 0.1, size);
    match (r(2) * 8.0) as usize {
        0 | 1 => draw(s, wall, &DEER, great, both),
        2 => draw(s, wall, &TAPIR, great, both),
        3 => draw(s, wall, &TAPIR, great.facing_right(), both),
        4 => draw(s, wall, &MONKEY, great, both),
        5 => draw(s, wall, &CAIMAN, great.turned(0.5 - r(3)), both),
        6 => chain(s, wall, great.at, ink),
        _ => sign(s, wall, great.at, ink, r(3)),
    }
    for i in 0..9 {
        let q = |salt: usize| r(10 + 7 * i + salt);
        let on = Vec2::new(
            PATCH.x * (i % 3) as f32 / 3.0,
            PATCH.y * (i / 3) as f32 / 3.0,
        );
        let place = at + on + 0.5 * Vec2::new(q(0), q(1));
        let size = 0.34 + 0.34 * q(2);
        // The middle of the patch belongs to its larger figure.
        if i == 4 || q(3) < 0.18 {
            continue;
        }
        let mut small = pose(place.x, place.y, size);
        if q(4) < 0.5 {
            small = small.facing_right();
        }
        match (q(5) * 9.0) as usize {
            0..=2 => stamp(s, wall, &DANCER, small, ink),
            3 => stamp(s, wall, &DEER, small, ink),
            4 => stamp(s, wall, &MONKEY, small, ink),
            5 => stamp(s, wall, &TURTLE, small, ink),
            6 => stamp(s, wall, &BAT, small, ink),
            7 => stamp(s, wall, &PALM, pose(place.x, place.y, 0.24), ink),
            _ => stamp(s, wall, &TAPIR, small, ink),
        }
    }
}

/// People hand in hand.
fn chain(s: &mut Site, wall: &Wall, at: Vec2, ink: Ink) {
    for i in 0..5 {
        stamp(
            s,
            wall,
            &DANCER,
            pose(at.x + 0.42 * i as f32, at.y, 0.72),
            ink,
        );
    }
}

/// A zigzag band, a grid, or a snake.
fn sign(s: &mut Site, wall: &Wall, at: Vec2, ink: Ink, which: f32) {
    let zigzag = |y: f32, step: f32, high: f32| -> Vec<Vec2> {
        (0..=10)
            .map(|i| at + Vec2::new(step * i as f32, y + high * (i % 2) as f32))
            .collect()
    };
    if which < 0.4 {
        for y in [0.2, 0.45, 0.7] {
            line(s, wall, ink, &zigzag(y, 0.17, 0.2), 0.05);
        }
    } else if which < 0.7 {
        for i in 0..6 {
            let t = 0.24 * i as f32;
            let up = [[t, 0.0], [t, 1.2]].map(|p| at + Vec2::from(p));
            let along = [[0.0, t], [1.2, t]].map(|p| at + Vec2::from(p));
            line(s, wall, ink, &up, 0.04);
            line(s, wall, ink, &along, 0.04);
        }
    } else {
        let body = super::figures::rounded(&zigzag(0.4, 0.22, 0.32), false, 3);
        line(s, wall, ink, &body, 0.09);
    }
}

const TAPIR: Figure = Figure {
    fills: &[&[
        [-0.02, 0.34],
        [0.02, 0.46],
        [0.10, 0.55],
        [0.17, 0.59],
        [0.20, 0.66],
        [0.25, 0.60],
        [0.42, 0.62],
        [0.70, 0.64],
        [0.90, 0.54],
        [0.95, 0.38],
        [0.89, 0.24],
        [0.90, 0.0],
        [0.83, 0.0],
        [0.79, 0.24],
        [0.60, 0.29],
        [0.40, 0.26],
        [0.36, 0.0],
        [0.29, 0.0],
        [0.28, 0.28],
        [0.20, 0.42],
        [0.10, 0.44],
        [0.04, 0.38],
    ]],
    lines: &[
        (0.05, &[[0.44, 0.28], [0.46, 0.0]]),
        (0.05, &[[0.74, 0.28], [0.72, 0.0]]),
    ],
};
const MONKEY: Figure = Figure {
    fills: &[
        &[
            [0.02, 0.62],
            [0.08, 0.74],
            [0.20, 0.74],
            [0.22, 0.62],
            [0.12, 0.54],
        ],
        &[[0.16, 0.60], [0.60, 0.52], [0.66, 0.40], [0.20, 0.42]],
    ],
    lines: &[
        (0.05, &[[0.20, 0.46], [0.10, 0.22], [0.16, 0.0]]),
        (0.05, &[[0.26, 0.46], [0.30, 0.22], [0.26, 0.0]]),
        (0.05, &[[0.60, 0.46], [0.54, 0.22], [0.60, 0.0]]),
        (0.05, &[[0.64, 0.46], [0.72, 0.22], [0.70, 0.0]]),
        (
            0.04,
            &[
                [0.62, 0.48],
                [0.86, 0.56],
                [0.94, 0.78],
                [0.80, 0.90],
                [0.72, 0.78],
            ],
        ),
    ],
};
/// A caiman from above.
const CAIMAN: Figure = Figure {
    fills: &[&[
        [0.0, 0.50],
        [0.16, 0.56],
        [0.26, 0.55],
        [0.42, 0.61],
        [0.62, 0.58],
        [1.05, 0.50],
        [0.62, 0.42],
        [0.42, 0.39],
        [0.26, 0.45],
        [0.16, 0.44],
    ]],
    lines: &[
        (0.05, &[[0.34, 0.58], [0.30, 0.74], [0.22, 0.76]]),
        (0.05, &[[0.34, 0.42], [0.30, 0.26], [0.22, 0.24]]),
        (0.05, &[[0.58, 0.58], [0.64, 0.74], [0.56, 0.78]]),
        (0.05, &[[0.58, 0.42], [0.64, 0.26], [0.56, 0.22]]),
    ],
};
pub(super) const DANCER: Figure = Figure {
    fills: &[
        &[[-0.08, 0.90], [0.0, 1.0], [0.08, 0.90], [0.0, 0.80]],
        &[[-0.09, 0.78], [0.09, 0.78], [0.06, 0.40], [-0.06, 0.40]],
    ],
    lines: &[
        (0.07, &[[0.06, 0.74], [0.26, 0.66], [0.32, 0.88]]),
        (0.07, &[[-0.06, 0.74], [-0.26, 0.66], [-0.32, 0.50]]),
        (0.08, &[[0.02, 0.42], [0.16, 0.22], [0.14, 0.0]]),
        (0.08, &[[-0.02, 0.42], [-0.16, 0.22], [-0.14, 0.0]]),
    ],
};
const BAT: Figure = Figure {
    fills: &[&[
        [0.0, 0.62],
        [0.08, 0.50],
        [0.30, 0.66],
        [0.56, 0.52],
        [0.40, 0.44],
        [0.30, 0.30],
        [0.12, 0.30],
        [0.0, 0.10],
        [-0.12, 0.30],
        [-0.30, 0.30],
        [-0.40, 0.44],
        [-0.56, 0.52],
        [-0.30, 0.66],
        [-0.08, 0.50],
    ]],
    lines: &[],
};
/// A hand pressed to the wall, wet with paint.
const PALM: Figure = Figure {
    fills: &[&[[-0.22, 0.06], [0.20, 0.06], [0.26, 0.48], [-0.24, 0.48]]],
    lines: &[
        (0.12, &[[-0.18, 0.44], [-0.28, 0.86]]),
        (0.12, &[[-0.05, 0.44], [-0.08, 0.98]]),
        (0.12, &[[0.08, 0.44], [0.10, 0.98]]),
        (0.12, &[[0.20, 0.44], [0.28, 0.84]]),
        (0.12, &[[0.18, 0.18], [0.46, 0.46]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&TAPIR, &MONKEY, &CAIMAN, &DANCER, &BAT, &PALM];
