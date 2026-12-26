//! Pusharo in Manú: a wall of rock over a river in the rain forest, pecked for thirty metres with
//! faces shaped like hearts, spirals, suns and long winding lines.
use super::figures::{Ink, Wall, dab, line, ring, rounded};
use super::rock::{Rock, along, boulder, corner, noise};
use super::*;

const SANDSTONE: [Colour; 3] = [[142, 122, 98], [158, 136, 108], [128, 114, 94]];
const PANEL: [Colour; 3] = [[168, 144, 112], [174, 150, 118], [162, 138, 108]];
const FOREST: [Colour; 3] = [[58, 92, 44], [74, 108, 52], [48, 80, 42]];
const PECKED: Colour = [98, 76, 58];

const FOOT: Vec2 = Vec2::new(7.0, 0.9);
const HEAD: Vec2 = Vec2::new(6.4, 7.4);

pub(super) fn wall(s: &mut Site) {
    let section = |x: f32| {
        let out = along(&[[-20.0, 1.8], [-16.5, 0.0], [16.5, 0.0], [20.0, 1.6]], x);
        let rough = if out > 0.01 { 0.5 } else { 0.0 };
        let look = usize::from(out < 1.0);
        let wave = |long: f32, seed| noise(Vec2::new(x / long, 0.0), seed);
        let crest = 22.0 + 2.0 * wave(12.0, 3) + 0.8 * wave(4.0, 4);
        vec![
            corner(FOOT.x + 2.6 + 0.6 * wave(4.0, 5), 0.0, 1, 0.2, 0),
            corner(FOOT.x + out, FOOT.y, 6, rough, look),
            corner(HEAD.x + out, HEAD.y, 7, 0.6, 0),
            corner(HEAD.x - 1.2, 0.8 * crest, 3, 0.8, 2),
            corner(HEAD.x - 5.0, crest, 4, 1.2, 2),
            corner(-10.0, crest + 0.6, 6, 1.4, 2),
            corner(-28.0, 0.0, 1, 0.0, 2),
        ]
    };
    Rock {
        half_m: 32.0,
        ends_m: 9.0,
        step_m: 1.0,
        beds_m: Vec2::new(9.0, 1.4),
        palettes: &[SANDSTONE, PANEL, FOREST],
        seed: 402,
        section: &section,
    }
    .build(s);
    for (i, [x, z, r]) in [
        [-19.0, 12.0, 1.3],
        [13.0, 12.6, 1.0],
        [22.0, 11.6, 1.7],
        [-6.0, 13.4, 0.8],
    ]
    .into_iter()
    .enumerate()
    {
        boulder(
            s,
            SANDSTONE,
            Vec3::new(x, 0.0, z),
            Vec3::new(r, 0.6 * r, r),
            60 + i as u32,
        );
    }
    if s.full() {
        let dulled = if s.phase == Some("fresh") { 0.0 } else { 0.3 };
        carvings(s, Ink(blend(PECKED, PANEL[1], dulled), 0));
    }
}

fn carvings(s: &mut Site, ink: Ink) {
    let wall = &Wall::over(0.0, FOOT, HEAD);
    for [x, y, size] in [
        [-13.2, 2.4, 0.9],
        [-11.0, 1.2, 0.7],
        [-9.4, 2.9, 1.0],
        [-5.6, 1.4, 0.8],
        [-3.0, 3.0, 0.9],
        [1.2, 1.3, 1.1],
        [3.8, 3.1, 0.8],
        [7.2, 1.6, 0.9],
        [10.6, 2.9, 1.0],
        [13.4, 1.4, 0.7],
    ] {
        heart(s, wall, ink, Vec2::new(x, y), size);
    }
    for [x, y, r, way] in [
        [-14.8, 1.0, 0.5, 1.0],
        [-7.4, 3.6, 0.6, -1.0],
        [-0.8, 1.1, 0.55, 1.0],
        [5.5, 1.0, 0.5, -1.0],
        [8.8, 4.2, 0.6, 1.0],
        [14.9, 3.4, 0.5, -1.0],
    ] {
        spiral(s, wall, ink, Vec2::new(x, y), r, way);
    }
    for [x, y] in [[-12.2, 4.6], [0.6, 4.6], [12.4, 4.5]] {
        sun(s, wall, ink, Vec2::new(x, y), 0.42);
    }
    // Long lines that wind and turn at right angles under and between the faces.
    for (k, [a, b, y]) in [
        [-10.4, -5.8, 0.45],
        [-4.4, 0.2, 4.0],
        [2.2, 6.4, 4.5],
        [6.2, 12.4, 0.5],
        [-9.0, -4.8, 4.7],
    ]
    .into_iter()
    .enumerate()
    {
        let n = 11;
        let points: Vec<_> = (0..2 * n)
            .map(|i| {
                let x = a + (b - a) * (i / 2) as f32 / (n - 1) as f32;
                let up = if (i + 1) / 2 % 2 == 0 { 0.0 } else { 0.42 };
                Vec2::new(x, y + up)
            })
            .collect();
        let points = if k % 2 == 0 {
            points
        } else {
            rounded(&points, false, 3)
        };
        line(s, wall, ink, &points, 0.055);
    }
    for i in 0..26_u32 {
        let p = Vec2::new(
            noise(Vec2::new(i as f32, 0.3), 8) * 15.5,
            2.9 + 2.6 * noise(Vec2::new(0.6, i as f32), 9),
        );
        dab(s, wall, ink, p, 0.07, i);
    }
}

/// A face: an outline like a heart, two eyes, and a mouth.
fn heart(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, size: f32) {
    let half = [
        [0.0, 0.62],
        [0.22, 0.86],
        [0.46, 0.74],
        [0.48, 0.42],
        [0.26, 0.12],
        [0.0, 0.0],
    ];
    let mut all: Vec<Vec2> = half.iter().map(|p| Vec2::from(*p)).collect();
    all.extend(half[1..5].iter().rev().map(|p| Vec2::new(-p[0], p[1])));
    let mut round = rounded(&all, true, 4);
    round.push(round[0]);
    let round: Vec<_> = round.into_iter().map(|p| at + p * size).collect();
    line(s, wall, ink, &round, 0.06);
    for side in [-1.0, 1.0] {
        ring(
            s,
            wall,
            ink,
            at + Vec2::new(0.2 * side, 0.52) * size,
            0.07 * size,
            0.04,
        );
    }
    let mouth = [Vec2::new(-0.12, 0.26), Vec2::new(0.12, 0.26)].map(|p| at + p * size);
    line(s, wall, ink, &mouth, 0.05);
}

fn spiral(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, r: f32, way: f32) {
    let n = 40;
    let points: Vec<_> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            at + Vec2::from_angle(way * 3.0 * TAU * t) * r * (0.08 + 0.92 * t)
        })
        .collect();
    line(s, wall, ink, &points, 0.05);
}

fn sun(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, r: f32) {
    ring(s, wall, ink, at, 0.55 * r, 0.05);
    dab(s, wall, ink, at, 0.16 * r, 3);
    for i in 0..12 {
        let way = Vec2::from_angle(TAU * i as f32 / 12.0);
        line(s, wall, ink, &[at + way * 0.7 * r, at + way * r], 0.045);
    }
}
