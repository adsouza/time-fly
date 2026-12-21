//! Painted shelters: the Great God of Sefar in the Tassili, the cattle of Laas Geel and the
//! tall figures of the Lower Pecos.
use super::beasts::{DEER, IBEX};
use super::figures::{Figure, Ink, Wall, dab, draw, fill, line, pose, trace};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

const BLACK: Colour = [42, 34, 34];
const RED: Colour = [156, 50, 34];
const OCHRE: Colour = [206, 146, 56];
const WHITE: Colour = [236, 226, 206];

/// How far the paint has faded toward the wall at this phase.
fn worn(s: &Site, by: f32) -> f32 {
    if s.phase == Some("fresh") { 0.0 } else { by }
}

/// Builds a second rock apart and sets it at `at`, turned by `yaw`.
fn beside(s: &mut Site, at: Vec2, yaw: f32, build: impl FnOnce(&mut Site)) {
    let mut other = Site {
        m: Model::default(),
        lod: s.lod,
        phase: s.phase,
    };
    build(&mut other);
    s.m.extend_placed(other.m, at, yaw);
}

const TASSILI: [Colour; 3] = [[150, 96, 62], [168, 112, 74], [184, 128, 88]];
const TASSILI_WALL: [Colour; 3] = [[190, 146, 106], [198, 153, 112], [204, 160, 118]];
const PATINA: [Colour; 3] = [[84, 62, 52], [112, 80, 62], [136, 98, 72]];

/// One of the sandstone pillars that wall Sefar's streets, undercut at its foot.
fn pillar(s: &mut Site, half: f32, high: f32, seed: u32) {
    let section = |x: f32| {
        let crest = high + 1.6 * noise(Vec2::new(x / 3.0, 0.0), seed);
        vec![
            corner(2.2, 0.0, 3, 0.4, 0),
            corner(1.8, 2.4, 1, 0.3, 0),
            corner(3.0, 3.4, 6, 0.8, 0),
            corner(2.0, crest, 3, 0.7, 1),
            corner(-2.0, crest - 0.4, 6, 0.8, 1),
            corner(-3.0, 3.0, 1, 0.3, 0),
            corner(-2.0, 2.0, 2, 0.4, 0),
            corner(-2.4, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: half,
        ends_m: 1.6,
        step_m: 0.9,
        beds_m: Vec2::new(9.0, 1.3),
        palettes: &[TASSILI, PATINA],
        seed,
        section: &section,
    }
    .build(s);
}

/// The shelter of the Great God at Sefar, in a street of sandstone pillars.
pub(super) fn sefar(s: &mut Site) {
    const FACE: f32 = -2.0;
    const DEEP: f32 = 4.0;
    let section = |x: f32| {
        let depth = along(&[[-13.0, 0.3], [-10.0, DEEP], [10.0, DEEP], [13.0, 0.3]], x);
        let lip = 5.6 + 0.4 * noise(Vec2::new(x / 3.0, 0.0), 2);
        let crest = 13.5 + 1.8 * noise(Vec2::new(x / 4.0, 0.0), 6);
        vec![
            corner(FACE - depth, 0.0, 4, 0.0, 1),
            corner(FACE - depth, 4.6, 3, 0.2, 1),
            corner(FACE, lip, 6, 0.9, 0),
            corner(FACE - 1.4, crest, 3, 0.8, 2),
            corner(-13.0, crest - 0.8, 6, 1.0, 2),
            corner(-15.5, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: 17.0,
        ends_m: 3.0,
        step_m: 0.9,
        beds_m: Vec2::new(10.0, 1.4),
        palettes: &[TASSILI, TASSILI_WALL, PATINA],
        seed: 47,
        section: &section,
    }
    .build(s);
    for (i, [x, z, half, high, yaw]) in [
        [-13.0, 9.5, 5.0, 11.0, 0.12],
        [-1.5, 11.0, 4.2, 9.5, -0.1],
        [10.5, 9.8, 5.4, 12.0, 0.08],
        [20.5, 3.5, 4.6, 10.0, 1.45],
        [-21.0, 1.0, 5.2, 12.5, 1.6],
    ]
    .into_iter()
    .enumerate()
    {
        beside(s, Vec2::new(x, z), yaw, |o| {
            pillar(o, half, high, 100 + i as u32)
        });
    }
    if !s.full() {
        return;
    }
    let wall = &Wall::over(
        0.0,
        Vec2::new(FACE - DEEP, 0.0),
        Vec2::new(FACE - DEEP, 1.0),
    );
    let fade = |c, by| blend(c, TASSILI_WALL[1], worn(s, by));
    let (white, red, ochre) = (
        fade(WHITE, 0.35),
        fade([150, 62, 40], 0.3),
        fade(OCHRE, 0.35),
    );
    // The antelope behind, then the god over it, 3.2 m tall, edged in red.
    draw(
        s,
        wall,
        &IBEX,
        pose(1.2, 0.9, 3.4),
        [Some(Ink(ochre, 0)), Some(Ink(red, 1))],
    );
    trace(s, wall, &IBEX, pose(1.2, 0.9, 3.4), Ink(red, 1), 0.014);
    draw(
        s,
        wall,
        &GREAT_GOD,
        pose(-0.6, 0.7, 3.2),
        [Some(Ink(white, 2)), None],
    );
    trace(
        s,
        wall,
        &GREAT_GOD,
        pose(-0.6, 0.7, 3.2),
        Ink(red, 3),
        0.018,
    );
    draw(
        s,
        wall,
        &GREAT_GOD,
        pose(-0.6, 0.7, 3.2),
        [None, Some(Ink(red, 3))],
    );
    // Worshippers with raised arms file in from the left.
    for i in 0..6 {
        let at = pose(-8.2 + 1.05 * i as f32, 0.9 + 0.25 * chance(i, 5), 1.15);
        draw(
            s,
            wall,
            &ROUND_HEAD,
            at,
            [Some(Ink(white, 0)), Some(Ink(white, 0))],
        );
        trace(s, wall, &ROUND_HEAD, at, Ink(red, 1), 0.022);
    }
    for (i, x) in [5.6, 7.0, 8.3].into_iter().enumerate() {
        let at = pose(x, 1.0 + 0.4 * i as f32, 1.0).facing_right();
        draw(
            s,
            wall,
            &ROUND_HEAD,
            at,
            [Some(Ink(red, 0)), Some(Ink(red, 0))],
        );
    }
}

/// The Great God: a huge body with a featureless head between knobbed, lifted arms.
const GREAT_GOD: Figure = Figure {
    fills: &[&[
        [-0.09, 1.0],
        [0.0, 1.03],
        [0.09, 1.0],
        [0.13, 0.90],
        [0.10, 0.80],
        [0.17, 0.75],
        [0.27, 0.77],
        [0.31, 0.88],
        [0.30, 0.98],
        [0.37, 1.0],
        [0.39, 0.86],
        [0.35, 0.69],
        [0.24, 0.62],
        [0.17, 0.55],
        [0.18, 0.42],
        [0.24, 0.28],
        [0.23, 0.12],
        [0.27, 0.0],
        [0.13, 0.0],
        [0.10, 0.16],
        [0.0, 0.26],
        [-0.10, 0.16],
        [-0.13, 0.0],
        [-0.27, 0.0],
        [-0.23, 0.12],
        [-0.24, 0.28],
        [-0.18, 0.42],
        [-0.17, 0.55],
        [-0.24, 0.62],
        [-0.35, 0.69],
        [-0.39, 0.86],
        [-0.37, 1.0],
        [-0.30, 0.98],
        [-0.31, 0.88],
        [-0.27, 0.77],
        [-0.17, 0.75],
        [-0.10, 0.80],
        [-0.13, 0.90],
    ]],
    lines: &[
        (0.02, &[[-0.16, 0.50], [0.0, 0.47], [0.16, 0.50]]),
        (0.02, &[[-0.17, 0.45], [0.0, 0.42], [0.17, 0.45]]),
        (0.02, &[[-0.12, 0.89], [0.0, 0.86], [0.12, 0.89]]),
        (0.03, &[[-0.36, 0.72], [-0.44, 0.66]]),
        (0.03, &[[0.36, 0.72], [0.44, 0.66]]),
    ],
};
const ROUND_HEAD: Figure = Figure {
    fills: &[&[
        [0.0, 1.0],
        [0.10, 0.93],
        [0.09, 0.80],
        [0.12, 0.70],
        [0.10, 0.52],
        [0.14, 0.34],
        [0.10, 0.18],
        [0.14, 0.0],
        [0.04, 0.0],
        [0.0, 0.30],
        [-0.06, 0.16],
        [-0.10, 0.0],
        [-0.19, 0.0],
        [-0.12, 0.20],
        [-0.13, 0.36],
        [-0.09, 0.52],
        [-0.12, 0.70],
        [-0.09, 0.80],
        [-0.10, 0.93],
    ]],
    lines: &[
        (0.06, &[[-0.08, 0.70], [-0.24, 0.72], [-0.32, 0.92]]),
        (0.06, &[[0.0, 0.66], [-0.20, 0.60], [-0.34, 0.74]]),
    ],
};

const HILL: [Colour; 3] = [[140, 106, 84], [158, 122, 96], [174, 138, 110]];
const ALCOVE: [Colour; 3] = [[196, 158, 122], [203, 165, 129], [210, 172, 136]];
const LAAS_BACK: [f32; 2] = [2.0, 3.4];

/// The granite hill of Laas Geel, its painted alcoves open to the east over two dry rivers.
pub(super) fn laas_geel(s: &mut Site) {
    let section = |x: f32| {
        // Three alcoves under one brow.
        let depth = along(
            &[
                [-18.5, 0.2],
                [-16.5, 4.0],
                [-9.0, 4.0],
                [-7.0, 0.5],
                [-5.5, 0.5],
                [-4.0, 5.0],
                [6.0, 5.0],
                [7.5, 0.5],
                [9.0, 0.5],
                [10.5, 4.0],
                [16.5, 4.0],
                [18.5, 0.2],
            ],
            x,
        );
        let brow = 5.0 + 0.5 * noise(Vec2::new(x / 3.5, 0.0), 2);
        let crest = 15.0 - 0.012 * x * x + 1.2 * noise(Vec2::new(x / 6.0, 0.0), 9);
        vec![
            corner(9.0 - depth, 0.0, 1, 0.0, 1),
            corner(9.0 - depth, LAAS_BACK[0] - 1.4, 4, 0.0, 1),
            corner(9.0 - depth, LAAS_BACK[1], 4, 0.15, 1),
            corner(9.0, brow, 5, 0.9, 0),
            corner(5.0, 0.72 * crest, 4, 1.1, 0),
            corner(-3.0, crest, 6, 1.3, 0),
            corner(-20.0, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: 27.0,
        ends_m: 9.0,
        step_m: 1.0,
        beds_m: Vec2::new(5.0, 4.0),
        palettes: &[HILL, ALCOVE],
        seed: 53,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-19.0, 12.0, 2.6],
        [-6.4, 12.8, 1.8],
        [8.4, 12.4, 2.2],
        [20.0, 11.5, 2.8],
        [3.0, 14.5, 1.0],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            HILL,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, r * 0.8, r * 0.9),
            110 + i as u32,
        );
    }
    if !s.full() {
        return;
    }
    for (x, depth, half, count, seed) in [
        (-12.75, 4.0, 3.2, 7, 1),
        (1.0, 5.0, 4.5, 11, 2),
        (13.5, 4.0, 2.6, 6, 3),
    ] {
        let z = 9.0 - depth;
        let wall = Wall::over(x, Vec2::new(z, 0.0), Vec2::new(z, 1.0));
        for i in 0..count {
            let r = |k: usize| chance(i * 5 + k, seed);
            let column = (i / 2) as f32 * (2.0 * half - 0.6) / (count / 2 + 1) as f32;
            let at = Vec2::new(
                0.3 - half + column + 0.3 * r(0),
                0.75 + 1.3 * (i % 2) as f32 + 0.2 * r(1),
            );
            cow(s, &wall, at, 0.95 + 0.25 * r(2), i);
        }
    }
}

/// A cow of Laas Geel: flat back, swollen udder, lyre horns, and a great striped neck band in
/// place of a head, with a small person, arms wide, at her side.
fn cow(s: &mut Site, wall: &Wall, at: Vec2, size: f32, k: usize) {
    let fade = |c, by| blend(c, ALCOVE[1], worn(s, by));
    let (red, white, ochre) = (
        fade([160, 56, 40], 0.22),
        fade(WHITE, 0.25),
        fade(OCHRE, 0.28),
    );
    let body = [red, white, ochre][k % 3];
    let edge = if k.is_multiple_of(3) { white } else { red };
    let here = pose(at.x, at.y, size);
    draw(
        s,
        wall,
        &COW,
        here,
        [Some(Ink(body, 0)), Some(Ink(edge, 1))],
    );
    trace(s, wall, &COW, here, Ink(edge, 1), 0.012);
    let place = |p: [f32; 2]| at + Vec2::from(p) * size;
    for i in 0..6 {
        let x = 0.05 + 0.028 * i as f32;
        let stripe = [[x, 0.30], [x + 0.028, 0.30], [x + 0.028, 0.66], [x, 0.66]].map(place);
        fill(s, wall, Ink([white, red][i % 2], 2), &stripe);
    }
    let person = pose(at.x + 0.62 * size, at.y - 0.05, 0.42 * size);
    if k.is_multiple_of(2) {
        draw(
            s,
            wall,
            &HERDER,
            person,
            [Some(Ink(red, 2)), Some(Ink(red, 2))],
        );
    }
}
const COW: Figure = Figure {
    fills: &[&[
        [0.05, 0.28],
        [0.05, 0.68],
        [0.24, 0.68],
        [0.60, 0.66],
        [0.92, 0.66],
        [0.97, 0.56],
        [0.94, 0.36],
        [0.95, 0.0],
        [0.89, 0.0],
        [0.86, 0.28],
        [0.80, 0.22],
        [0.74, 0.30],
        [0.50, 0.30],
        [0.30, 0.28],
        [0.31, 0.0],
        [0.25, 0.0],
        [0.22, 0.26],
    ]],
    lines: &[
        (
            0.03,
            &[[0.10, 0.68], [0.02, 0.78], [0.02, 0.92], [0.09, 1.0]],
        ),
        (
            0.03,
            &[[0.15, 0.68], [0.23, 0.78], [0.23, 0.92], [0.16, 1.0]],
        ),
        (0.02, &[[0.96, 0.62], [1.03, 0.46], [1.01, 0.24]]),
        (0.05, &[[0.38, 0.30], [0.38, 0.0]]),
        (0.05, &[[0.78, 0.26], [0.79, 0.0]]),
    ],
};
const HERDER: Figure = Figure {
    fills: &[
        &[[-0.06, 0.92], [0.0, 1.0], [0.06, 0.92], [0.0, 0.84]],
        &[
            [-0.16, 0.80],
            [0.16, 0.80],
            [0.13, 0.52],
            [0.16, 0.34],
            [-0.16, 0.34],
            [-0.13, 0.52],
        ],
    ],
    lines: &[
        (0.08, &[[-0.14, 0.76], [-0.34, 0.66], [-0.44, 0.74]]),
        (0.08, &[[0.14, 0.76], [0.34, 0.66], [0.44, 0.74]]),
        (0.09, &[[-0.08, 0.36], [-0.10, 0.0]]),
        (0.09, &[[0.08, 0.36], [0.10, 0.0]]),
    ],
};

const LIMESTONE: [Colour; 3] = [[150, 144, 130], [172, 165, 148], [192, 184, 166]];
const LIME_WALL: [Colour; 3] = [[204, 190, 160], [210, 196, 166], [216, 202, 172]];
const SCRUB_TOP: [Colour; 3] = [[132, 130, 98], [150, 144, 114], [168, 160, 134]];

/// Fate Bell Shelter in Seminole Canyon: 137 m of overhung limestone, its back wall crowded
/// with tall figures in the Pecos River style.
pub(super) fn fate_bell(s: &mut Site) {
    const FACE: f32 = 13.0;
    const DEEP: f32 = 12.0;
    let section = |x: f32| {
        let depth = along(
            &[
                [-68.0, 0.4],
                [-52.0, 7.0],
                [-34.0, DEEP],
                [30.0, DEEP],
                [50.0, 6.0],
                [68.0, 0.4],
            ],
            x,
        );
        let lip = 8.0 + 0.7 * noise(Vec2::new(x / 9.0, 0.0), 2);
        let crest = 18.0 + 1.0 * noise(Vec2::new(x / 16.0, 0.0), 6);
        vec![
            corner(FACE - depth, 0.0, 3, 0.0, 1),
            corner(FACE - depth, 4.6, 4, 0.4, 1),
            corner(FACE, lip, 6, 1.0, 0),
            corner(FACE - 2.5, crest, 4, 0.6, 2),
            corner(-9.0, crest, 5, 0.9, 2),
            corner(-20.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 77.0,
        ends_m: 12.0,
        step_m: 1.7,
        beds_m: Vec2::new(40.0, 1.2),
        palettes: &[LIMESTONE, LIME_WALL, SCRUB_TOP],
        seed: 59,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-40.0, 16.5, 2.4],
        [-14.0, 18.0, 1.7],
        [22.0, 17.0, 2.6],
        [46.0, 16.0, 1.9],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            LIMESTONE,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, r * 0.7, r),
            130 + i as u32,
        );
    }
    if !s.full() {
        return;
    }
    let wall = &Wall::over(
        0.0,
        Vec2::new(FACE - DEEP, 0.0),
        Vec2::new(FACE - DEEP, 1.0),
    );
    let fade = |c, by| blend(c, LIME_WALL[1], worn(s, by));
    let inks = [
        fade(RED, 0.35),
        fade(BLACK, 0.3),
        fade(OCHRE, 0.4),
        fade(WHITE, 0.3),
    ];
    for i in 0..15_usize {
        let r = |k: usize| chance(i * 4 + k, 77);
        let at = Vec2::new(-31.0 + 4.1 * i as f32 + 0.8 * r(0), 0.6 + 0.5 * r(1));
        shaman(s, wall, at, 2.5 + 1.1 * r(2), i, inks);
        if i % 3 == 1 {
            let deer = pose(at.x + 1.5, at.y + 0.4 + r(3), 1.0);
            draw(
                s,
                wall,
                &DEER,
                deer,
                [Some(Ink(inks[0], 0)), Some(Ink(inks[0], 0))],
            );
        }
    }
    let panther = pose(27.0, 1.2, 2.6);
    draw(
        s,
        wall,
        &PANTHER,
        panther,
        [Some(Ink(inks[0], 0)), Some(Ink(inks[0], 0))],
    );
}

/// A tall figure of the Pecos River style: a long, banded, limbless-looking body, arms out
/// with dart thrower and darts, plumes or antlers at the head and tufts at the elbows.
fn shaman(s: &mut Site, wall: &Wall, at: Vec2, size: f32, k: usize, inks: [Colour; 4]) {
    let body = inks[k % 2];
    let trim = inks[(k + 1) % 2];
    let here = pose(at.x, at.y, size);
    draw(
        s,
        wall,
        &SHAMAN,
        here,
        [Some(Ink(body, 1)), Some(Ink(body, 1))],
    );
    trace(s, wall, &SHAMAN, here, Ink(trim, 2), 0.008);
    let place = |x: f32, y: f32| at + Vec2::new(x, y) * size;
    for i in 0..3 {
        let y = 0.36 + 0.13 * i as f32;
        let band = [
            place(-0.075, y),
            place(0.075, y),
            place(0.075, y + 0.045),
            place(-0.075, y + 0.045),
        ];
        fill(s, wall, Ink(inks[2 + (k + i) % 2], 3), &band);
    }
    // Darts in one hand, the thrower in the other.
    for i in 0..3 {
        let x = 0.36 + 0.025 * i as f32;
        line(
            s,
            wall,
            Ink(trim, 0),
            &[place(x, 0.30), place(x + 0.03, 0.95)],
            0.03,
        );
    }
    line(
        s,
        wall,
        Ink(inks[0], 0),
        &[place(-0.37, 0.48), place(-0.40, 0.92)],
        0.05,
    );
    if k.is_multiple_of(4) {
        for side in [-1.0, 1.0] {
            let tine =
                |a: [f32; 2], b: [f32; 2]| [place(side * a[0], a[1]), place(side * b[0], b[1])];
            line(
                s,
                wall,
                Ink(trim, 0),
                &tine([0.03, 0.97], [0.12, 1.14]),
                0.04,
            );
            line(
                s,
                wall,
                Ink(trim, 0),
                &tine([0.08, 1.06], [0.15, 1.05]),
                0.03,
            );
            for d in [[0.12, 1.15], [0.15, 1.06]] {
                dab(
                    s,
                    wall,
                    Ink(inks[0], 1),
                    place(side * d[0], d[1]),
                    0.05,
                    k as u32,
                );
            }
        }
    }
}
const SHAMAN: Figure = Figure {
    fills: &[&[
        [-0.045, 0.98],
        [0.045, 0.98],
        [0.05, 0.88],
        [0.10, 0.82],
        [0.10, 0.55],
        [0.085, 0.25],
        [0.05, 0.10],
        [0.06, 0.0],
        [0.01, 0.0],
        [0.0, 0.12],
        [-0.01, 0.0],
        [-0.06, 0.0],
        [-0.05, 0.10],
        [-0.085, 0.25],
        [-0.10, 0.55],
        [-0.10, 0.82],
        [-0.05, 0.88],
    ]],
    lines: &[
        (0.045, &[[-0.08, 0.80], [-0.24, 0.74], [-0.37, 0.68]]),
        (0.045, &[[0.08, 0.80], [0.24, 0.74], [0.37, 0.68]]),
        (0.012, &[[-0.24, 0.74], [-0.26, 0.60]]),
        (0.012, &[[-0.22, 0.75], [-0.22, 0.61]]),
        (0.012, &[[0.24, 0.74], [0.26, 0.60]]),
        (0.012, &[[0.22, 0.75], [0.22, 0.61]]),
        (0.012, &[[0.0, 0.98], [0.0, 1.10]]),
        (0.012, &[[-0.03, 0.98], [-0.06, 1.09]]),
        (0.012, &[[0.03, 0.98], [0.06, 1.09]]),
    ],
};
const PANTHER: Figure = Figure {
    fills: &[&[
        [0.0, 0.40],
        [0.03, 0.50],
        [0.09, 0.55],
        [0.16, 0.50],
        [0.30, 0.46],
        [0.60, 0.44],
        [0.82, 0.45],
        [0.88, 0.36],
        [0.86, 0.16],
        [0.88, 0.0],
        [0.80, 0.0],
        [0.77, 0.18],
        [0.68, 0.26],
        [0.40, 0.25],
        [0.31, 0.16],
        [0.31, 0.0],
        [0.22, 0.0],
        [0.22, 0.20],
        [0.16, 0.34],
        [0.05, 0.34],
    ]],
    lines: &[
        (
            0.045,
            &[
                [0.84, 0.42],
                [1.0, 0.44],
                [1.12, 0.62],
                [1.06, 0.80],
                [0.92, 0.84],
            ],
        ),
        (0.05, &[[0.34, 0.24], [0.40, 0.0]]),
        (0.05, &[[0.72, 0.24], [0.71, 0.0]]),
    ],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&GREAT_GOD, &ROUND_HEAD, &COW, &HERDER, &SHAMAN, &PANTHER];
