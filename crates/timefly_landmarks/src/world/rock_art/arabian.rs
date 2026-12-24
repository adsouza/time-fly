//! Rocks carved in Arabia: the foot of Jabal Umm Sinman at Jubbah, where a lake once drew hunters
//! and herds, and the cliff over the wells of Hima on the old road from Yemen.
use super::beasts::{CAMEL, CATTLE, HORSE, IBEX, ORANT, OSTRICH, ridden};
use super::figures::{Figure, Ink, Wall, draw, engrave, line, pose};
use super::rock::{Rock, boulder, chance, corner, noise};
use super::*;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "hima-petroglyphs" => hima(s),
        "jubbah-petroglyphs" => jubbah(s),
        _ => return None,
    }
    Some(())
}

const VARNISH: [Colour; 3] = [[112, 82, 64], [130, 96, 72], [148, 112, 82]];
const BROWN: [Colour; 3] = [[158, 118, 82], [180, 138, 96], [198, 158, 112]];
const GOLD: [Colour; 3] = [[146, 106, 74], [168, 124, 84], [186, 142, 98]];
/// The front wall of both rocks.
const FACE: f32 = 7.;

/// The groove's colour: pale when cut, darker with each age it has lain in the sun.
fn ink(s: &Site, age: f32, layer: usize) -> Ink {
    let worn = if s.phase == Some("worn") {
        age
    } else {
        0.3 * age
    };
    Ink(blend([232, 198, 152], VARNISH[1], worn), layer)
}

/// A cliff of sandstone with a flat face, `high`, and fallen blocks at its foot.
fn cliff(s: &mut Site, high: f32, seed: u32, palettes: &[[Colour; 3]; 2]) -> Wall {
    let section = |x: f32| {
        let crest = high + 1.9 * noise(Vec2::new(x / 6., 0.), seed);
        let bank = 1.5 + 0.5 * noise(Vec2::new(x / 4., 3.), seed);
        vec![
            corner(FACE + 4.5, 0., 3, 0.5, 1),
            corner(FACE, bank, 5, 0., 0),
            corner(FACE, 7., 5, 0.7, 1),
            corner(FACE - 2.6, crest, 4, 0.8, 1),
            corner(-6., crest - 1.4, 3, 1., 1),
            corner(-13., 0., 1, 0., 1),
        ]
    };
    Rock {
        half_m: 27.,
        ends_m: 7.,
        step_m: 1.,
        beds_m: Vec2::new(8., 1.7),
        palettes,
        seed,
        section: &section,
    }
    .build(s);
    for i in 0..7_u32 {
        let x = -19. + 38. * chance(i as usize, seed);
        let r = 0.7 + 1.3 * chance(i as usize, seed + 1);
        let z = 11.4 + 2.6 * chance(i as usize, seed + 2);
        let at = Vec3::new(x, 0., z);
        boulder(
            s,
            palettes[1],
            at,
            Vec3::new(1.2 * r, 0.8 * r, r),
            seed * 7 + i,
        );
    }
    Wall::over(0., Vec2::new(FACE, 0.), Vec2::new(FACE, 1.))
}

/// A tall man in a robe with a headdress, as the herders of Jubbah cut their chiefs.
const CHIEF: Figure = Figure {
    fills: &[
        &[
            [-0.12, 0.72],
            [0.12, 0.72],
            [0.08, 0.46],
            [0.17, 0.02],
            [-0.17, 0.02],
            [-0.08, 0.46],
        ],
        &[[-0.06, 0.76], [0.06, 0.76], [0.07, 0.9], [-0.07, 0.9]],
    ],
    lines: &[
        (0.05, &[[-0.11, 0.69], [-0.23, 0.54], [-0.14, 0.42]]),
        (0.05, &[[0.11, 0.69], [0.24, 0.58], [0.26, 0.4]]),
        (0.03, &[[0.26, 0.84], [0.26, 0.16]]),
        (0.03, &[[-0.05, 0.9], [-0.12, 1.]]),
        (0.03, &[[0., 0.9], [0., 1.02]]),
        (0.03, &[[0.05, 0.9], [0.12, 1.]]),
    ],
};

/// Jubbah: chiefs and long-horned cattle from the time of the lake, ibexes, and later the camels
/// and the letters of the caravans over them.
fn jubbah(s: &mut Site) {
    let wall = cliff(s, 13., 23, &[VARNISH, BROWN]);
    if !s.full() {
        return;
    }
    let old = ink(s, 0.52, 0);
    let both = [Some(old), Some(old)];
    draw(s, &wall, &CHIEF, pose(-1.2, 1.9, 2.5), both);
    draw(s, &wall, &CHIEF, pose(1.1, 2., 1.7), both);
    draw(s, &wall, &CHIEF, pose(-14.4, 2.2, 1.6), both);
    for (i, [x, y, size]) in [
        [-12.4, 2.2, 2.1],
        [-9.4, 3.9, 1.8],
        [-6.2, 2.1, 2.3],
        [3., 2.3, 2.2],
        [6.2, 4., 1.9],
        [9., 2.2, 2.1],
    ]
    .into_iter()
    .enumerate()
    {
        let at = pose(x, y, size);
        let at = if i % 3 == 1 { at.facing_right() } else { at };
        engrave(s, &wall, &CATTLE, at, old, 0.026);
    }
    for [x, y, size] in [
        [-4.4, 4.7, 1.1],
        [-2.8, 5., 1.],
        [2.4, 4.8, 1.2],
        [12.4, 4.4, 1.1],
    ] {
        draw(s, &wall, &IBEX, pose(x, y, size), both);
    }
    if s.phase == Some("herds") {
        return;
    }
    let late = ink(s, 0.34, 1);
    for [x, y, size] in [
        [-13.6, 4.7, 1.3],
        [-7.6, 5.2, 1.2],
        [4.6, 5.4, 1.3],
        [12., 2.4, 1.5],
    ] {
        draw(s, &wall, &CAMEL, pose(x, y, size), [Some(late); 2]);
    }
    letters(s, &wall, late, [-5.8, 6.4], 9);
    letters(s, &wall, late, [8.4, 5.8], 12);
}

/// Hima: riders with lances on horses and camels, ostriches, women with their arms raised, and
/// long lines of writing.
fn hima(s: &mut Site) {
    let wall = cliff(s, 15., 41, &[GOLD, BROWN]);
    if !s.full() {
        return;
    }
    let old = ink(s, 0.5, 0);
    for [x, y, size] in [[-14., 4.6, 1.7], [-3., 4.7, 1.6], [9.4, 4.7, 1.7]] {
        engrave(s, &wall, &CATTLE, pose(x, y, size), old, 0.026);
    }
    for (x, y) in [(-10.4, 4.5), (-9.2, 4.7), (4.2, 4.8), (5.3, 4.6)] {
        draw(s, &wall, &ORANT, pose(x, y, 1.6), [Some(old); 2]);
    }
    if s.phase == Some("herds") {
        return;
    }
    let late = ink(s, 0.3, 1);
    for (i, [x, y, size]) in [
        [-13.8, 2.1, 1.9],
        [-11.2, 2.3, 1.8],
        [-8.4, 2., 2.],
        [3.4, 2.2, 1.9],
        [6., 2., 1.8],
        [8.8, 2.3, 2.],
        [11.6, 2.2, 1.7],
    ]
    .into_iter()
    .enumerate()
    {
        let (beast, seat) = if i % 3 == 0 {
            (&CAMEL, [0.52, 0.86])
        } else {
            (&HORSE, [0.52, 0.66])
        };
        let at = pose(x, y, size);
        // Two bands that ride at each other.
        let at = if i < 3 { at.facing_right() } else { at };
        ridden(s, &wall, beast, seat, at, late);
    }
    for x in [-4.4, -2.9, -1.5, 0.2] {
        let at = pose(x, 2. + 0.4 * (x * 3.).sin(), 1.1);
        draw(s, &wall, &OSTRICH, at, [Some(late); 2]);
    }
    letters(s, &wall, late, [-7.4, 6.5], 20);
    letters(s, &wall, late, [-0.4, 4.1], 14);
    letters(s, &wall, late, [6.6, 6.5], 16);
}

/// `n` letters of the old scripts of Arabia, all straight strokes and small rings.
fn letters(s: &mut Site, wall: &Wall, ink: Ink, [x, y]: [f32; 2], n: usize) {
    const SHAPES: [&[[f32; 2]]; 7] = [
        &[[0., 0.], [0., 1.]],
        &[[0., 0.], [0.25, 0.5], [0., 1.], [0.5, 1.]],
        &[[0., 1.], [0., 0.4], [0.5, 0.4], [0.5, 1.]],
        &[
            [0.25, 0.],
            [0.25, 0.5],
            [0., 0.75],
            [0.25, 1.],
            [0.5, 0.75],
            [0.25, 0.5],
        ],
        &[[0., 0.], [0., 1.], [0.5, 1.], [0.5, 0.]],
        &[[0., 0.2], [0.5, 0.8]],
        &[[0., 0.], [0., 1.], [0.4, 0.75], [0., 0.5]],
    ];
    for i in 0..n {
        let shape = SHAPES[(chance(i, 77) * 6.99) as usize];
        let at = Vec2::new(x + 0.3 * i as f32, y + 0.05 * (i as f32).sin());
        let run: Vec<Vec2> = shape.iter().map(|&p| at + 0.36 * Vec2::from(p)).collect();
        line(s, wall, ink, &run, 0.035);
    }
}

#[cfg(test)]
pub(super) const ALL: &[&Figure] = &[&CHIEF];
