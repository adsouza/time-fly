//! Game Pass Shelter at Kamberg in the Drakensberg: a long low overhang in the sandstone under
//! the plateau's edge, painted with shaded eland, a dying one held by its tail, and people.
use super::figures::{Figure, Ink, Pose, Wall, draw, fill, line, pose, rounded, stamp};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const SANDSTONE: [Colour; 3] = [[126, 112, 88], [152, 136, 108], [178, 160, 128]];
const WALL: [Colour; 3] = [[182, 172, 166], [191, 181, 174], [199, 189, 181]];
const TURF: [Colour; 3] = [[112, 118, 62], [130, 134, 74], [150, 146, 90]];
const RUST: Colour = [190, 82, 38];
const CREAM: Colour = [232, 218, 194];
const DARK: Colour = [96, 42, 32];

/// The painted wall stands [`DEEP`] behind the krans's face, its foot on a ledge.
const FACE: f32 = 12.0;
const DEEP: f32 = 5.0;
const LEDGE: f32 = 3.4;

pub(super) fn shelter(s: &mut Site) {
    let section = |x: f32| {
        let depth = along(&[[-40.0, 0.3], [-34.0, DEEP], [32.0, DEEP], [40.0, 0.3]], x);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let lip = LEDGE + 4.1 + 0.5 * wave(5.0, 2);
        let crest = 17.0 + 1.6 * wave(11.0, 6);
        vec![
            corner(FACE + 12.0 + 2.0 * wave(9.0, 3), 0.0, 4, 0.6, 2),
            corner(FACE + 1.0, LEDGE - 0.5, 3, 0.1, 0),
            corner(FACE - depth, LEDGE, 3, 0.0, 1),
            corner(FACE - depth, LEDGE + 2.9, 4, 0.25, 0),
            corner(FACE, lip, 6, 0.9, 0),
            corner(FACE - 1.6, 0.86 * crest, 2, 0.5, 0),
            corner(FACE - 4.0, crest, 5, 0.3, 2),
            corner(-12.0, crest + 0.6, 6, 0.6, 2),
            corner(-36.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 50.0,
        ends_m: 11.0,
        step_m: 1.3,
        beds_m: Vec2::new(22.0, 1.1),
        palettes: &[SANDSTONE, WALL, TURF],
        seed: 73,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-26.0, 22.0, 1.9],
        [-9.0, 25.0, 1.3],
        [15.0, 23.5, 2.3],
        [33.0, 21.0, 1.6],
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(x, 0.0, z);
        boulder(s, SANDSTONE, at, Vec3::new(r, r * 0.8, r), 160 + i as u32);
    }
    if s.full() {
        let faded = match s.phase {
            Some("worn") => 0.36,
            Some("fresh") => 0.12,
            _ => 0.0,
        };
        paint(s, [RUST, CREAM, DARK].map(|c| blend(c, WALL[1], faded)));
    }
}

fn paint(s: &mut Site, inks: [Colour; 3]) {
    let foot = Vec2::new(FACE - DEEP, LEDGE);
    let wall = &Wall::over(0.0, foot, foot + Vec2::Y);
    // The dying eland, its head down and hind legs crossed, and the hoofed man at its tail.
    let dying = pose(-0.9, 0.95, 1.5);
    eland(s, wall, dying, true, inks);
    let man = pose(-0.9 + 1.5 * 1.08, 0.78, 1.12);
    let rust = Ink(inks[0], 5);
    draw(s, wall, &HOOFED_MAN, man, [Some(rust), Some(rust)]);
    if s.phase == Some("begun") {
        herd(s, wall, 0..5, inks);
        return;
    }
    herd(s, wall, 0..22, inks);
    // People running in files with their bows, and standing in long cloaks.
    for i in 0..44 {
        let r = |k: usize| chance(i * 5 + k, 91);
        let file = i / 11;
        let from = [-31.0, -17.5, 6.0, 19.5][file];
        let at = Vec2::new(
            from + 0.62 * (i % 11) as f32 + 0.2 * r(0),
            [0.35, 2.05, 0.3, 1.95][file] + 0.16 * r(1),
        );
        let size = 0.40 + 0.14 * r(2);
        let colour = if r(3) < 0.7 { inks[2] } else { inks[0] };
        let mut place = pose(at.x, at.y, size);
        if file % 2 == 1 {
            place = place.facing_right();
        }
        let figure = if r(4) < 0.72 { &ARCHER } else { &CLOAKED };
        stamp(s, wall, figure, place, Ink(colour, 6));
    }
}

/// Eland along the wall, some over others, the earlier ones by the `which` of them drawn.
fn herd(s: &mut Site, wall: &Wall, which: std::ops::Range<usize>, inks: [Colour; 3]) {
    // Five to begin with, spread along the wall, and the rest between them.
    for i in which {
        let r = |k: usize| chance(i * 4 + k, 83);
        let x = match i {
            0..5 => [-24.0, -11.0, 5.0, 14.0, 25.0][i],
            _ => {
                let x = -32.0 + 3.7 * (i - 5) as f32;
                if x > -3.5 && x < 2.5 { x + 5.6 } else { x }
            }
        } + 0.7 * r(0);
        let size = 0.9 + 0.7 * r(1);
        let mut at = pose(x, 0.45 + 1.1 * r(2), size);
        if r(3) < 0.35 {
            at = at.facing_right();
        }
        eland(s, wall, at, false, inks);
    }
}

/// An eland in rust shading into cream: white neck, belly and legs, a dark line down its back.
pub(super) fn eland(
    s: &mut Site,
    wall: &Wall,
    at: Pose,
    dying: bool,
    [rust, cream, dark]: [Colour; 3],
) {
    let (neck, legs) = if dying {
        (&HEAD_DOWN, &LEGS_CROSSED)
    } else {
        (&HEAD_UP, &LEGS)
    };
    let cream = Ink(cream, 1);
    draw(s, wall, legs, at, [Some(cream), Some(cream)]);
    draw(s, wall, neck, at, [Some(cream), Some(Ink(dark, 3))]);
    draw(s, wall, &BODY, at, [Some(Ink(rust, 2)), Some(Ink(dark, 4))]);
    let on = |p: [f32; 2]| {
        let x = if at.right { -p[0] } else { p[0] };
        at.at + Vec2::new(x, p[1]) * at.size
    };
    let belly = [
        [0.83, 0.315],
        [0.72, 0.25],
        [0.55, 0.19],
        [0.47, 0.155],
        [0.60, 0.185],
        [0.76, 0.235],
    ];
    fill(s, wall, Ink(cream.0, 3), &rounded(&belly.map(on), true, 3));
    if dying {
        // The hair standing along its neck.
        for i in 0..9 {
            let t = i as f32 / 8.0;
            let root = Vec2::new(0.08 + 0.26 * t, 0.235 + 0.195 * t);
            let tip = root + Vec2::new(-0.018, 0.035);
            line(
                s,
                wall,
                Ink(cream.0, 0),
                &[root, tip].map(|p| on(p.into())),
                0.012,
            );
        }
    }
}

const BODY: Figure = Figure {
    fills: &[&[
        [0.32, 0.43],
        [0.50, 0.41],
        [0.74, 0.47],
        [0.88, 0.49],
        [0.96, 0.45],
        [0.98, 0.35],
        [0.95, 0.24],
        [0.86, 0.31],
        [0.80, 0.29],
        [0.65, 0.20],
        [0.45, 0.145],
        [0.31, 0.16],
        [0.26, 0.24],
        [0.25, 0.35],
    ]],
    lines: &[
        (
            0.014,
            &[
                [0.26, 0.36],
                [0.33, 0.435],
                [0.50, 0.415],
                [0.74, 0.475],
                [0.88, 0.495],
                [0.965, 0.45],
                [0.985, 0.35],
            ],
        ),
        (0.016, &[[0.975, 0.38], [1.0, 0.24], [0.99, 0.14]]),
    ],
};

const HEAD_DOWN: Figure = Figure {
    fills: &[&[
        [0.29, 0.38],
        [0.17, 0.29],
        [0.07, 0.22],
        [0.02, 0.17],
        [0.01, 0.09],
        [0.02, 0.03],
        [0.05, 0.04],
        [0.06, 0.12],
        [0.16, 0.135],
        [0.25, 0.115],
        [0.33, 0.17],
    ]],
    lines: &[
        (0.014, &[[0.04, 0.19], [0.0, 0.24]]),
        (0.014, &[[0.06, 0.20], [0.05, 0.27]]),
        (0.012, &[[0.29, 0.40], [0.17, 0.31], [0.07, 0.23]]),
    ],
};

const HEAD_UP: Figure = Figure {
    fills: &[&[
        [0.31, 0.41],
        [0.21, 0.47],
        [0.12, 0.56],
        [0.06, 0.57],
        [-0.02, 0.50],
        [-0.02, 0.47],
        [0.06, 0.48],
        [0.11, 0.42],
        [0.13, 0.27],
        [0.22, 0.17],
        [0.32, 0.17],
    ]],
    lines: &[
        (0.014, &[[0.08, 0.56], [0.15, 0.66], [0.22, 0.72]]),
        (0.014, &[[0.10, 0.56], [0.18, 0.64], [0.26, 0.68]]),
        (0.014, &[[0.28, 0.44], [0.19, 0.50], [0.12, 0.57]]),
    ],
};

const LEGS: Figure = Figure {
    fills: &[],
    lines: &[
        (0.045, &[[0.30, 0.19], [0.31, 0.09], [0.30, -0.12]]),
        (0.045, &[[0.41, 0.18], [0.42, 0.08], [0.42, -0.13]]),
        (0.045, &[[0.86, 0.30], [0.90, 0.13], [0.87, -0.12]]),
        (0.045, &[[0.94, 0.28], [0.97, 0.12], [0.95, -0.13]]),
    ],
};

const LEGS_CROSSED: Figure = Figure {
    fills: &[],
    lines: &[
        (0.04, &[[0.28, 0.15], [0.34, 0.06], [0.35, 0.01]]),
        (0.04, &[[0.42, 0.20], [0.44, 0.10], [0.43, 0.01]]),
        (
            0.045,
            &[[0.86, 0.30], [0.95, 0.20], [0.98, 0.12], [0.98, 0.05]],
        ),
        (
            0.04,
            &[[0.95, 0.24], [0.97, 0.16], [0.94, 0.10], [0.94, 0.06]],
        ),
    ],
};

/// Part man, part antelope: an eland's head, crossed legs and hoofs, one hand on the tail.
const HOOFED_MAN: Figure = Figure {
    fills: &[&[
        [-0.09, 0.97],
        [-0.03, 1.0],
        [0.02, 0.96],
        [0.0, 0.84],
        [0.07, 0.80],
        [0.08, 0.66],
        [0.06, 0.52],
        [0.0, 0.52],
        [-0.01, 0.68],
        [-0.05, 0.80],
        [-0.03, 0.91],
    ]],
    lines: &[
        (0.03, &[[-0.02, 0.80], [-0.09, 0.68], [-0.19, 0.76]]),
        (
            0.055,
            &[[0.05, 0.54], [-0.05, 0.28], [-0.04, 0.10], [-0.12, 0.0]],
        ),
        (
            0.055,
            &[[0.03, 0.54], [0.02, 0.28], [-0.09, 0.10], [-0.19, 0.02]],
        ),
        (0.018, &[[0.07, 0.72], [0.16, 0.72], [0.15, 0.30]]),
        (0.015, &[[-0.02, 0.99], [0.06, 1.02]]),
    ],
};

/// A running archer, legs flung wide.
pub(super) const ARCHER: Figure = Figure {
    fills: &[&[[-0.12, 0.90], [-0.06, 0.98], [0.02, 0.93], [-0.03, 0.84]]],
    lines: &[
        (0.08, &[[-0.04, 0.86], [0.06, 0.52]]),
        (0.07, &[[0.05, 0.54], [-0.24, 0.36], [-0.34, 0.08]]),
        (0.07, &[[0.06, 0.54], [0.30, 0.34], [0.56, 0.28]]),
        (0.05, &[[-0.02, 0.76], [-0.22, 0.64], [-0.34, 0.72]]),
        (0.03, &[[-0.26, 0.96], [-0.40, 0.74], [-0.32, 0.50]]),
    ],
};

/// A person standing in a long skin cloak.
const CLOAKED: Figure = Figure {
    fills: &[
        &[[-0.06, 0.92], [0.0, 1.0], [0.07, 0.93], [0.02, 0.84]],
        &[
            [-0.07, 0.82],
            [0.10, 0.84],
            [0.17, 0.40],
            [0.13, 0.14],
            [-0.10, 0.16],
            [-0.12, 0.45],
        ],
    ],
    lines: &[
        (0.06, &[[-0.05, 0.18], [-0.07, 0.0]]),
        (0.06, &[[0.07, 0.18], [0.06, 0.0]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[
    &BODY,
    &HEAD_DOWN,
    &HEAD_UP,
    &LEGS,
    &LEGS_CROSSED,
    &HOOFED_MAN,
    &ARCHER,
    &CLOAKED,
];
