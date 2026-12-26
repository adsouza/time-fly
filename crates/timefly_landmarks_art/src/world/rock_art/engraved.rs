//! Rocks carved in the open: the Côa's schist by the river, the Nile cliffs at Qurta, the
//! camels high on Jebel Misma and the Bronze Age ships of Vitlycke.
use super::beasts::{AUROCHS, CAMEL, DEER, HORSE, IBEX};
use super::figures::{Figure, Ink, Wall, dab, draw, engrave, line, pose, rounded, trace};
use super::rock::{Rock, along, boulder, chance, corner, noise};
use super::*;

/// How dark a groove has come back toward its rock: pale when new.
fn groove(s: &Site, pale: Colour, rock: Colour, worn: f32) -> Colour {
    blend(
        pale,
        rock,
        if s.phase == Some("fresh") { 0.0 } else { worn },
    )
}

const SCHIST: [Colour; 3] = [[142, 118, 104], [158, 131, 112], [174, 145, 118]];
const SCHIST_EDGE: [Colour; 3] = [[124, 106, 96], [148, 122, 104], [180, 142, 104]];

/// The Fariseu rock: a leaning face of schist over the Côa, its animals drawn one over
/// another, the largest an aurochs 3.5 m long.
pub(super) fn coa(s: &mut Site) {
    const FOOT: Vec2 = Vec2::new(4.6, 0.0);
    const HEAD: Vec2 = Vec2::new(3.4, 5.2);
    let section = |x: f32| {
        let crest = 6.4 + 1.6 * noise(Vec2::new(x / 3.2, 0.0), 3) - 0.05 * x.abs();
        let rough = 0.5 * rock::ease((x.abs() - 5.0) / 1.5);
        vec![
            corner(FOOT.x, FOOT.y, 7, rough, 0),
            corner(HEAD.x, HEAD.y, 2, 0.2, 1),
            corner(2.4, crest, 3, 0.5, 1),
            corner(-2.5, crest - 1.0, 3, 0.7, 1),
            corner(-7.5, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 14.0,
        ends_m: 4.5,
        step_m: 0.9,
        beds_m: Vec2::new(2.2, 5.0),
        palettes: &[SCHIST, SCHIST_EDGE],
        seed: 11,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [[-8.5, 6.2, 1.1], [-5.4, 6.6, 0.7], [7.8, 6.0, 1.0]]
        .into_iter()
        .enumerate()
    {
        boulder(
            s,
            SCHIST_EDGE,
            Vec3::new(x, 0.0, z),
            Vec3::new(r * 1.3, r * 0.6, r),
            20 + i as u32,
        );
    }
    if !s.full() {
        return;
    }
    let wall = Wall::over(0.0, FOOT, HEAD);
    let ink = |worn: f32, layer| Ink(groove(s, [240, 218, 186], SCHIST[1], worn), layer);
    let (deep, fine) = (ink(0.18, 1), ink(0.3, 0));
    engrave(s, &wall, &AUROCHS, pose(-2.2, 1.0, 3.5), deep, 0.015);
    for (figure, at) in [
        (&HORSE, pose(-4.4, 2.2, 1.7)),
        (&HORSE, pose(1.4, 2.7, 1.9).facing_right()),
        (&IBEX, pose(1.9, 0.6, 1.2)),
        (&IBEX, pose(-3.6, 0.5, 1.1)),
        (&AUROCHS, pose(-1.4, 2.7, 1.9)),
        (&DEER, pose(3.2, 2.0, 1.1)),
        (&HORSE, pose(-0.6, 0.5, 1.4)),
    ] {
        engrave(s, &wall, figure, at, fine, 0.02);
    }
}

const VARNISHED: [Colour; 3] = [[122, 88, 62], [138, 101, 70], [152, 114, 80]];
const SANDSTONE: [Colour; 3] = [[160, 124, 86], [178, 142, 100], [194, 160, 116]];

/// Qurta's sandstone cliff over the Nile plain: long-horned aurochs hammered and cut into its
/// dark skin, head up, head down and on their sides, with a hippopotamus and women in profile.
pub(super) fn qurta(s: &mut Site) {
    const FACE: f32 = 7.0;
    let section = |x: f32| {
        let crest = 13.5 + 1.8 * noise(Vec2::new(x / 6.0, 0.0), 8);
        let bank = 2.0 + 0.5 * noise(Vec2::new(x / 4.0, 3.0), 8);
        vec![
            corner(FACE + 4.5, 0.0, 3, 0.5, 1),
            corner(FACE, bank, 5, 0.0, 0),
            corner(FACE, 6.2, 5, 0.8, 1),
            corner(FACE - 2.2, crest, 4, 0.7, 1),
            corner(-6.0, crest - 1.0, 3, 0.9, 1),
            corner(-13.0, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 27.0,
        ends_m: 7.0,
        step_m: 1.0,
        beds_m: Vec2::new(12.0, 1.1),
        palettes: &[VARNISHED, SANDSTONE],
        seed: 17,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-15.0, 11.5, 1.5],
        [-6.0, 12.4, 1.0],
        [9.0, 12.0, 1.7],
        [17.0, 11.6, 1.1],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            SANDSTONE,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, r * 0.8, r),
            50 + i as u32,
        );
    }
    if !s.full() {
        return;
    }
    let wall = Wall::over(0.0, Vec2::new(FACE, 0.0), Vec2::new(FACE, 1.0));
    let ink = Ink(groove(s, [226, 192, 146], VARNISHED[1], 0.35), 1);
    for (i, [x, y, size, turn]) in [
        [-14.5, 3.2, 1.8, 0.0],
        [-12.0, 2.9, 1.1, 0.25],
        [-10.2, 3.9, 1.3, -0.2],
        [-8.0, 3.0, 1.6, 0.05],
        [-5.4, 4.0, 1.0, 1.35],
        [-4.2, 3.1, 1.4, 0.0],
        [-1.8, 3.9, 1.2, -0.3],
        [0.4, 2.9, 1.8, 0.05],
        [3.2, 3.8, 1.1, 0.4],
        [4.8, 3.0, 1.3, 0.0],
        [7.2, 4.4, 1.0, -1.2],
        [9.2, 3.1, 1.5, 0.1],
        [11.8, 3.7, 1.2, -0.1],
    ]
    .into_iter()
    .enumerate()
    {
        let at = pose(x, y, size).turned(turn);
        let at = if i % 4 == 2 { at.facing_right() } else { at };
        engrave(s, &wall, &AUROCHS, at, ink, 0.026);
    }
    engrave(s, &wall, &HIPPO, pose(14.0, 3.0, 1.4), ink, 0.02);
    for (i, x) in [-16.0, 6.6, 13.6].into_iter().enumerate() {
        let woman = pose(x, 3.0 + 0.3 * i as f32, 0.7);
        trace(s, &wall, &WOMAN, woman, ink, 0.03);
    }
}

const HIPPO: Figure = Figure {
    fills: &[&[
        [0.0, 0.26],
        [0.03, 0.40],
        [0.14, 0.46],
        [0.22, 0.54],
        [0.45, 0.60],
        [0.75, 0.58],
        [0.95, 0.44],
        [0.97, 0.24],
        [0.92, 0.0],
        [0.80, 0.0],
        [0.78, 0.13],
        [0.55, 0.10],
        [0.38, 0.13],
        [0.36, 0.0],
        [0.25, 0.0],
        [0.24, 0.18],
        [0.10, 0.20],
    ]],
    lines: &[(0.02, &[[0.10, 0.36], [0.13, 0.37]])],
};
/// A woman in profile without head or feet, as at Gönnersdorf far to the north.
const WOMAN: Figure = Figure {
    fills: &[&[
        [0.10, 1.0],
        [0.18, 0.96],
        [0.17, 0.74],
        [0.34, 0.56],
        [0.30, 0.38],
        [0.16, 0.22],
        [0.12, 0.0],
        [0.05, 0.02],
        [0.08, 0.30],
        [0.07, 0.56],
        [0.02, 0.76],
    ]],
    lines: &[],
};

const MISMA: [Colour; 3] = [[126, 84, 58], [142, 97, 66], [158, 112, 76]];
const MISMA_PALE: [Colour; 3] = [[172, 128, 86], [188, 144, 98], [202, 160, 112]];

/// Jebel Misma's cliff over a dried lake: nineteen camels and three wild asses, life size, on
/// the varnished wall 34 to 39 m up, where the carver stood on a narrow ledge.
pub(super) fn misma(s: &mut Site) {
    const FACE: f32 = 9.0;
    let section = |x: f32| {
        let crest = 48.0 + 4.0 * noise(Vec2::new(x / 13.0, 0.0), 21) + 0.04 * x;
        let ledge = 1.1 * rock::ease((20.0 - x.abs()) / 5.0);
        vec![
            corner(FACE + 13.0, 0.0, 5, 1.0, 1),
            corner(FACE + 3.0, 11.0, 8, 1.3, 1),
            corner(FACE + ledge, 33.6, 1, 0.0, 1),
            corner(FACE, 33.8, 4, 0.0, 0),
            corner(FACE, 42.0, 3, 0.8, 0),
            corner(FACE - 3.0, crest, 4, 1.4, 1),
            corner(-12.0, crest - 3.0, 6, 1.8, 1),
            corner(-31.0, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 48.0,
        ends_m: 17.0,
        step_m: 1.8,
        beds_m: Vec2::new(22.0, 3.0),
        palettes: &[MISMA, MISMA_PALE],
        seed: 29,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-26.0, 23.0, 3.2],
        [-9.0, 25.5, 2.4],
        [13.0, 24.5, 3.6],
        [28.0, 22.0, 2.2],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            MISMA,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, r * 0.8, r * 0.9),
            70 + i as u32,
        );
    }
    if !s.full() {
        return;
    }
    let wall = Wall::over(0.0, Vec2::new(FACE, 0.0), Vec2::new(FACE, 1.0));
    let ink = Ink(groove(s, [232, 192, 140], MISMA[1], 0.3), 1);
    // Two rows the length of the wall, no two animals alike.
    for i in 0..19_usize {
        let r = |k: usize| chance(i * 5 + k, 31);
        let (row, column) = (i / 10, i % 10);
        let x = -12.6 + 2.45 * column as f32 + 0.5 * r(0) + 1.1 * row as f32;
        let y = 34.2 + 3.7 * row as f32 + 0.5 * r(1);
        let at = pose(x, y, 1.7 + 0.9 * r(2));
        let at = if i % 6 == 4 {
            pose(x + at.size, y, at.size).facing_right()
        } else {
            at
        };
        engrave(s, &wall, &CAMEL, at, ink, 0.022);
    }
    for (x, y) in [(-14.6, 38.6), (10.6, 37.8), (11.8, 34.4)] {
        engrave(s, &wall, &HORSE, pose(x, y, 1.5), ink, 0.022);
    }
}

const GRANITE: [Colour; 3] = [[142, 132, 128], [152, 141, 136], [161, 149, 143]];
const MOSS: [Colour; 3] = [[96, 104, 76], [118, 118, 92], [134, 128, 112]];
/// The slab's foot and crest, `(z, y)`: 6 m of rock at a gentle tilt.
const SLAB_FOOT: Vec2 = Vec2::new(4.0, 0.75);
const SLAB_CREST: Vec2 = Vec2::new(-2.6, 2.7);

/// The Vitlycke rock: a sheet of granite polished by the ice, 22 m long, covered in ships.
pub(super) fn vitlycke(s: &mut Site) {
    let section = |x: f32| {
        let sag = along(&[[-14.5, 1.0], [-11.2, 0.0], [11.2, 0.0], [14.5, 1.0]], x);
        let edge = 0.5 * noise(Vec2::new(x / 3.0, 0.0), 4);
        vec![
            corner(SLAB_FOOT.x + 1.3 + edge, 0.0, 2, 0.15, 1),
            corner(SLAB_FOOT.x, SLAB_FOOT.y - 0.4 * sag, 5, 0.12 * sag, 0),
            corner(SLAB_CREST.x, SLAB_CREST.y - sag, 3, 0.25, 0),
            corner(-5.5 + edge, 2.8 - sag, 3, 0.4, 1),
            corner(-9.5, 0.0, 1, 0.0, 1),
        ]
    };
    Rock {
        half_m: 16.0,
        ends_m: 4.5,
        step_m: 0.9,
        beds_m: Vec2::new(3.5, 2.5),
        palettes: &[GRANITE, MOSS],
        seed: 37,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [[-13.0, 5.2, 0.8], [13.4, 4.6, 1.0]]
        .into_iter()
        .enumerate()
    {
        boulder(
            s,
            MOSS,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, r * 0.7, r),
            90 + i as u32,
        );
    }
    if s.full() {
        carvings(s);
    }
}

fn carvings(s: &mut Site) {
    let ink = Ink(
        match s.phase {
            Some("fresh") => [220, 210, 198],
            // Filled with red since the twentieth century so that visitors can see them.
            Some("painted") => [172, 40, 30],
            _ => blend([220, 210, 198], GRANITE[1], 0.62),
        },
        1,
    );
    let wall = &Wall::over(0.0, SLAB_FOOT, SLAB_CREST);
    let both = [Some(ink), Some(ink)];
    for (i, [x, y, size]) in [
        [-10.6, 4.9, 2.2],
        [-10.2, 3.2, 1.7],
        [-10.8, 1.6, 2.0],
        [-7.6, 5.3, 1.5],
        [-7.8, 0.6, 1.8],
        [-4.6, 5.2, 2.3],
        [-1.7, 0.7, 1.6],
        [-0.4, 4.9, 1.8],
        [2.6, 5.4, 1.5],
        [1.4, 2.1, 1.9],
        [5.0, 0.7, 2.1],
        [5.4, 4.6, 2.0],
        [8.4, 3.0, 1.9],
        [8.6, 5.3, 1.6],
    ]
    .into_iter()
    .enumerate()
    {
        ship(s, wall, ink, Vec2::new(x, y), size, 5 + (i * 3) % 6);
    }
    // The bridal pair under the raised axe, the man chased by a serpent, and the hunters.
    draw(s, wall, &WARRIOR, pose(-3.6, 1.7, 2.0), both);
    draw(s, wall, &LOVERS, pose(-2.0, 2.2, 1.05), both);
    draw(s, wall, &WARRIOR, pose(4.4, 3.1, 1.1).facing_right(), both);
    draw(s, wall, &WARRIOR, pose(-6.0, 3.3, 1.2), both);
    draw(s, wall, &RUNNER, pose(6.4, 2.7, 0.9), both);
    let serpent: Vec<Vec2> = (0..22)
        .map(|i| {
            let t = i as f32 / 21.0;
            Vec2::new(7.0 + 3.2 * t, 2.5 + 0.18 * (t * 19.0).sin() + 0.15 * t)
        })
        .collect();
    line(s, wall, ink, &rounded(&serpent, false, 2), 0.07);
    for x in [-6.6, -5.4] {
        draw(s, wall, &AUROCHS, pose(x, 2.4, 0.8), both);
    }
    for (i, [x, y]) in [[3.4, 0.8], [3.75, 0.95], [-8.4, 2.3], [-8.1, 2.4]]
        .into_iter()
        .enumerate()
    {
        draw(
            s,
            wall,
            &SOLE,
            pose(x, y, 0.42).turned(0.15 * i as f32),
            both,
        );
    }
    for i in 0..46 {
        let at = Vec2::new(-10.8 + 21.6 * chance(i, 6), 0.4 + 5.6 * chance(i, 7));
        dab(s, wall, ink, at, 0.05, i as u32);
    }
}

/// A ship of the rock carvers: keel and rail joined by ribs, both ends swept up, its crew a
/// row of strokes.
fn ship(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, size: f32, crew: usize) {
    let run = |points: &[[f32; 2]]| -> Vec<Vec2> {
        let p: Vec<Vec2> = points.iter().map(|p| at + Vec2::from(*p) * size).collect();
        rounded(&p, false, 3)
    };
    let width = 0.05;
    line(
        s,
        wall,
        ink,
        &run(&[
            [-0.10, 0.10],
            [0.06, 0.03],
            [0.5, 0.0],
            [0.94, 0.03],
            [1.06, 0.08],
        ]),
        width,
    );
    line(
        s,
        wall,
        ink,
        &run(&[
            [-0.09, 0.34],
            [-0.02, 0.24],
            [0.10, 0.14],
            [0.5, 0.12],
            [0.90, 0.14],
            [1.0, 0.22],
            [1.04, 0.36],
        ]),
        width,
    );
    for i in 0..5 {
        let x = 0.16 + 0.17 * i as f32;
        line(s, wall, ink, &run(&[[x, 0.02], [x, 0.13]]), 0.04);
    }
    for i in 0..crew {
        let x = 0.14 + 0.72 * i as f32 / (crew - 1) as f32;
        line(s, wall, ink, &run(&[[x, 0.12], [x, 0.24]]), 0.04);
        dab(
            s,
            wall,
            ink,
            at + Vec2::new(x, 0.25) * size,
            0.035,
            i as u32,
        );
    }
}

pub(super) const WARRIOR: Figure = Figure {
    fills: &[
        &[[-0.06, 0.94], [0.0, 1.0], [0.06, 0.94], [0.0, 0.86]],
        &[[-0.42, 1.02], [-0.26, 0.98], [-0.26, 0.86], [-0.40, 0.80]],
    ],
    lines: &[
        (0.12, &[[0.0, 0.86], [0.02, 0.66], [0.02, 0.48]]),
        (
            0.09,
            &[
                [0.02, 0.50],
                [-0.10, 0.34],
                [-0.05, 0.18],
                [-0.08, 0.0],
                [-0.16, 0.0],
            ],
        ),
        (
            0.09,
            &[
                [0.02, 0.50],
                [0.14, 0.34],
                [0.10, 0.18],
                [0.14, 0.0],
                [0.06, 0.0],
            ],
        ),
        (0.06, &[[0.0, 0.76], [-0.16, 0.72], [-0.26, 0.86]]),
        (0.05, &[[-0.22, 0.62], [-0.30, 1.04]]),
        (0.06, &[[0.0, 0.76], [0.18, 0.70], [0.22, 0.56]]),
        (0.05, &[[0.06, 0.52], [0.30, 0.44]]),
        (0.05, &[[0.0, 0.52], [-0.16, 0.56]]),
    ],
};
const LOVERS: Figure = Figure {
    fills: &[
        &[[-0.16, 0.94], [-0.10, 1.0], [-0.04, 0.94], [-0.10, 0.87]],
        &[[0.04, 0.92], [0.10, 0.98], [0.16, 0.92], [0.10, 0.85]],
    ],
    lines: &[
        (0.12, &[[-0.10, 0.87], [-0.14, 0.66], [-0.12, 0.46]]),
        (0.12, &[[0.10, 0.85], [0.14, 0.66], [0.12, 0.46]]),
        (0.07, &[[-0.12, 0.74], [0.02, 0.70], [0.13, 0.74]]),
        (0.07, &[[-0.12, 0.50], [0.0, 0.47], [0.12, 0.50]]),
        (0.09, &[[-0.12, 0.48], [-0.18, 0.24], [-0.15, 0.0]]),
        (0.09, &[[0.12, 0.48], [0.18, 0.24], [0.15, 0.0]]),
        (0.06, &[[0.14, 0.86], [0.24, 0.72], [0.22, 0.60]]),
    ],
};
const RUNNER: Figure = Figure {
    fills: &[&[[-0.06, 0.90], [0.0, 0.96], [0.06, 0.90], [0.0, 0.82]]],
    lines: &[
        (0.12, &[[0.0, 0.84], [0.03, 0.62], [0.02, 0.44]]),
        (
            0.09,
            &[[0.02, 0.46], [-0.08, 0.26], [-0.02, 0.0], [-0.10, 0.0]],
        ),
        (
            0.09,
            &[[0.02, 0.46], [0.14, 0.26], [0.22, 0.04], [0.14, 0.02]],
        ),
        (
            0.07,
            &[[0.0, 0.72], [-0.20, 0.74], [-0.26, 0.98], [-0.14, 1.06]],
        ),
        (
            0.07,
            &[[0.0, 0.72], [0.20, 0.76], [0.24, 1.0], [0.12, 1.08]],
        ),
    ],
};
pub(super) const SOLE: Figure = Figure {
    fills: &[&[
        [0.0, 0.0],
        [0.13, 0.10],
        [0.12, 0.34],
        [0.18, 0.66],
        [0.08, 0.98],
        [-0.10, 0.92],
        [-0.13, 0.60],
        [-0.08, 0.32],
        [-0.11, 0.08],
    ]],
    lines: &[],
};

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&HIPPO, &WOMAN, &WARRIOR, &LOVERS, &RUNNER, &SOLE];
