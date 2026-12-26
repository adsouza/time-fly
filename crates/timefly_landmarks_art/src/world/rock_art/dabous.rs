//! The Dabous giraffes (Aïr, Niger): two animals ground into the slope of a low sandstone
//! outcrop between boulders, the larger about 6 m tall, their coats cut as raised cobbles.
use super::figures::{Ink, Wall, fill, line, rounded};
use super::rock::{Rock, boulder, chance, corner, noise};
use super::*;

const SLOPE: [Colour; 3] = [[98, 91, 88], [103, 96, 92], [109, 101, 96]];
const BOULDER: [Colour; 3] = [[74, 66, 64], [90, 78, 73], [106, 90, 82]];
/// Freshly ground sandstone, and the dark varnish it comes back to.
const GROUND_STONE: Colour = [206, 176, 140];
const VARNISH: Colour = [104, 97, 93];

/// The slope's foot and crest, `(z, y)`.
const FOOT: Vec2 = Vec2::new(5.5, 0.4);
const CREST: Vec2 = Vec2::new(-2.0, 4.1);

fn section(x: f32) -> Vec<rock::Corner> {
    // Flat under the giraffes, broken past them.
    let rough = 0.5 * rock::ease((x.abs() - 5.6) / 2.5);
    let sag = 0.09 * (x.abs() - 5.6).max(0.0);
    let edge = 0.9 * noise(Vec2::new(x / 2.2, 0.0), 12);
    vec![
        corner(FOOT.x + 1.2 + edge, 0.0, 1, 0.1, 0),
        corner(FOOT.x, FOOT.y, 8, rough, 0),
        corner(CREST.x, CREST.y - sag, 3, 0.35, 0),
        corner(CREST.x - 3.0, 3.6 - sag, 4, 0.6, 1),
        corner(-10.0, 0.0, 1, 0.0, 1),
    ]
}

pub(super) fn giraffes(s: &mut Site) {
    Rock {
        half_m: 13.0,
        ends_m: 6.0,
        step_m: 0.8,
        beds_m: Vec2::new(4.0, 1.4),
        palettes: &[SLOPE, BOULDER],
        seed: 23,
        section: &section,
    }
    .build(s);
    for (i, [x, y, z, l, h, w]) in [
        [-7.4, 0.4, 3.4, 2.9, 2.3, 2.6],
        [-6.9, 2.4, -0.6, 2.2, 1.6, 2.0],
        [7.3, 0.2, 4.2, 2.6, 2.1, 2.3],
        [7.0, 2.6, -1.6, 2.4, 1.5, 1.8],
        [1.0, 3.6, -3.6, 1.9, 0.8, 1.2],
        [-10.8, 0.0, 6.3, 1.3, 1.0, 1.2],
        [11.0, 0.0, 6.0, 1.1, 0.9, 1.0],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            BOULDER,
            Vec3::new(x, y, z),
            Vec3::new(l, h, w),
            80 + i as u32,
        );
    }
    if s.full() {
        let wall = Wall::over(0.0, FOOT, CREST);
        // Newly ground lines are pale; the varnish has darkened them since.
        let age = if s.phase == Some("fresh") { 0.0 } else { 0.42 };
        let groove = blend(GROUND_STONE, VARNISH, age);
        giraffe(s, &wall, groove, Vec2::new(-2.6, 0.9), 6.3);
        giraffe(s, &wall, groove, Vec2::new(1.6, 3.2), 3.9);
    }
}

/// The body and neck, facing left with its head raised, in units of its height.
const COAT: &[[f32; 2]] = &[
    [0.02, 0.985],
    [0.09, 0.985],
    [0.16, 0.92],
    [0.24, 0.82],
    [0.32, 0.72],
    [0.42, 0.655],
    [0.52, 0.60],
    [0.60, 0.53],
    [0.62, 0.46],
    [0.57, 0.38],
    [0.53, 0.30],
    [0.46, 0.295],
    [0.42, 0.31],
    [0.41, 0.40],
    [0.35, 0.44],
    [0.27, 0.45],
    [0.24, 0.40],
    [0.18, 0.40],
    [0.165, 0.50],
    [0.17, 0.60],
    [0.20, 0.68],
    [0.17, 0.76],
    [0.11, 0.86],
    [0.05, 0.93],
    [0.0, 0.94],
];
/// Each leg's two edges down to its hoof.
const LEGS: &[&[[f32; 2]]] = &[
    &[
        [0.18, 0.42],
        [0.15, 0.28],
        [0.11, 0.14],
        [0.07, 0.03],
        [0.02, 0.0],
        [0.09, 0.0],
        [0.12, 0.03],
        [0.16, 0.16],
        [0.20, 0.28],
        [0.22, 0.41],
    ],
    &[
        [0.23, 0.42],
        [0.22, 0.27],
        [0.19, 0.13],
        [0.17, 0.02],
        [0.12, -0.01],
        [0.21, -0.01],
        [0.23, 0.13],
        [0.26, 0.28],
        [0.28, 0.44],
    ],
    &[
        [0.42, 0.32],
        [0.41, 0.20],
        [0.38, 0.10],
        [0.35, 0.0],
        [0.30, -0.03],
        [0.38, -0.03],
        [0.42, 0.10],
        [0.45, 0.20],
        [0.46, 0.30],
    ],
    &[
        [0.49, 0.30],
        [0.47, 0.18],
        [0.44, 0.08],
        [0.42, -0.02],
        [0.37, -0.05],
        [0.46, -0.05],
        [0.49, 0.08],
        [0.52, 0.18],
        [0.53, 0.30],
    ],
    &[
        [0.61, 0.52],
        [0.65, 0.46],
        [0.65, 0.36],
        [0.63, 0.26],
        [0.61, 0.36],
        [0.61, 0.44],
    ],
];

/// One giraffe `size` metres tall with its feet at `at`: its coat a pale ground field with the
/// rock left standing as cobbles, its legs, tail and mane in line.
fn giraffe(s: &mut Site, wall: &Wall, groove: Colour, at: Vec2, size: f32) {
    let place = |points: &[[f32; 2]], closed: bool| -> Vec<Vec2> {
        let p: Vec<Vec2> = points.iter().map(|p| at + Vec2::from(*p) * size).collect();
        rounded(&p, closed, 3)
    };
    let coat = place(COAT, true);
    fill(s, wall, Ink(groove, 0), &coat);
    for leg in LEGS {
        line(s, wall, Ink(groove, 0), &place(leg, false), 0.045);
    }
    cobbles(s, wall, &coat, 0.0215 * size);
    // The mane, a comb of short strokes down the back of the neck.
    for i in 0..26 {
        let t = i as f32 / 25.0;
        let p = at + Vec2::new(0.10 + 0.25 * t, 0.985 - 0.285 * t) * size;
        let tip = p + Vec2::new(0.016, 0.018) * size;
        line(s, wall, Ink(groove, 0), &[p, tip], 0.03);
    }
}

/// The coat's cobbles: a jittered honeycomb of flat stones `r` across, kept clear of the
/// outline, each a shade of the varnish.
fn cobbles(s: &mut Site, wall: &Wall, coat: &[Vec2], r: f32) {
    let lo = coat.iter().fold(Vec2::INFINITY, |a, p| a.min(*p));
    let hi = coat.iter().fold(Vec2::NEG_INFINITY, |a, p| a.max(*p));
    let (dx, dy) = (1.86 * r, 1.58 * r);
    let (cols, rows) = (((hi.x - lo.x) / dx) as usize, ((hi.y - lo.y) / dy) as usize);
    for row in 0..=rows {
        for col in 0..=cols {
            let k = row * 97 + col;
            let shift = 0.5 * (row % 2) as f32;
            let c = lo
                + Vec2::new((col as f32 + shift) * dx, (row as f32 + 0.5) * dy)
                + Vec2::new(chance(k, 1) - 0.5, chance(k, 2) - 0.5) * (0.35 * r);
            let stone: Vec<Vec2> = (0..6)
                .map(|i| {
                    let d = Vec2::from_angle(TAU * (i as f32 + 0.5) / 6.0 + 0.3 * chance(k, 3));
                    c + d * r * (0.82 + 0.2 * chance(k * 6 + i, 4))
                })
                .collect();
            if stone.iter().all(|p| inside(coat, *p)) {
                fill(s, wall, Ink(SLOPE[k % 3], 1), &stone);
            }
        }
    }
}

/// Whether `p` lies inside an outline.
fn inside(outline: &[Vec2], p: Vec2) -> bool {
    (0..outline.len()).fold(false, |odd, i| {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        let crosses =
            (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y);
        odd != crosses
    })
}
