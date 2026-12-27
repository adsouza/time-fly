//! Qasr al-Farid, the Lonely Castle: the largest tomb of the Nabataeans at Hegra, cut from the top
//! down into a rock that stands by itself on the sand. The masons never finished its foot.
//!
//! `+z` looks out of the door.
use super::*;
use crate::sculpt::{carve, melt, surface};

const ROCK: Colour = [204, 162, 114];
const SHADE: Colour = [178, 136, 94];
const DEEP: Colour = [140, 102, 70];
const HALF: Vec2 = Vec2::new(21., 17.);
/// The dressed front, half its width and its height.
const FACE: f32 = 9.;
const WIDE: f32 = 6.9;
const TOP: f32 = 15.6;

/// The distance to the rock, below 0 inside.
fn rock(p: Vec3) -> f32 {
    let rough = 0.7 * (p.x * 0.32 + p.y * 0.2).sin()
        + 0.5 * (p.y * 0.55 - p.z * 0.3).sin()
        + 0.25 * (p.x * 0.8 + p.z * 0.9 + p.y).sin();
    // Narrower at the foot, where the wind and sand have worn it.
    let y = (p.y / 17.).clamp(0., 1.2);
    let girth = 0.93 + 0.12 * (PI * y).sin() - 0.34 * (y - 0.72).max(0.);
    let round = ((p.xz() / Vec2::new(15.5, 12.4)).length() - girth) * 12.;
    let crown = p.y - 17.4 + 0.022 * p.x * p.x + 0.018 * p.z * p.z;
    let mut d = -melt(-round, -crown, 3.) + rough;
    let skirt = p.y - (1.3 - 0.4 * round.max(0.));
    d = melt(d, skirt, 1.6);
    // The flat front: everything before it is quarried away above the rough foot.
    let ahead = (FACE - p.z).max(p.x.abs() - WIDE - 0.1).max(1.4 - p.y);
    d = carve(d, ahead, 0.15);
    let room = ((p - Vec3::new(0., 3.6, 2.)).abs() - Vec3::new(3.4, 1.9, 5.)).max_element();
    let door = ((p - Vec3::new(0., 3.4, 8.)).abs() - Vec3::new(0.95, 1.7, 4.)).max_element();
    d = carve(d, room.min(door), 0.1);
    let edge = ((p.xz() / (HALF - 1.)).length() - 1.) * 15.;
    -melt(-d, -edge, 1.5)
}

pub(super) fn tomb(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.42,
        Lod::Mid => 0.8,
        Lod::Far => 1.8,
    };
    let lo = Vec3::new(-HALF.x, -1.5, -HALF.y);
    let hi = Vec3::new(HALF.x, 19., HALF.y);
    let skin = surface(rock, lo, hi, cell);
    for (tone, c) in skin
        .by_openness(rock, 2.)
        .into_iter()
        .zip([DEEP, SHADE, ROCK])
    {
        for t in tone {
            s.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
        }
    }
    s.solid_rock(HALF, 18., 1.1, rock);
    front(s);
}

/// Four pilasters under a double cornice, and on top two flights of five steps.
fn front(s: &mut Site) {
    // The front is a slab a little proud of the rock, with the door left open.
    let c = [214, 172, 122];
    let z = FACE + 0.02;
    for side in [-1., 1.] {
        s.block(
            c,
            [side * 0.5 * (WIDE + 0.95), z, WIDE - 0.95, 0.3],
            2.4,
            5.1,
        );
        // Unfinished blocks at the foot.
        s.taper(SHADE, [side * 4.2, z + 0.5, 4.6, 1.4], 0.8, 2.6, [4.2, 0.5]);
    }
    s.block(c, [0., z, 2. * WIDE, 0.3], 5.1, TOP - 3.6);
    let line = |s: &mut Site, y: f32, h: f32, more: f32| {
        s.block(
            c,
            [0., z + 0.5 * more, 2. * WIDE + more, 0.3 + more],
            y,
            y + h,
        );
    };
    for (i, x) in [-6.2, -2.2, 2.2, 6.2].into_iter().enumerate() {
        // The pilasters fade out where the work stopped.
        let foot = [2.5, 3.2, 3.6, 2.9][i];
        s.block(c, [x, z + 0.25, 1.15, 0.36], foot, 9.4);
        s.taper(c, [x, z + 0.3, 1.2, 0.44], 9.4, 10.2, [1.9, 0.8]);
    }
    line(s, 10.2, 0.5, 0.3);
    line(s, 10.9, 0.35, 0.5);
    line(s, 11.9, 0.55, 0.7);
    // The two half crow-steps.
    for side in [-1., 1.] {
        for k in 0..5 {
            let wide = WIDE - 0.35 - 1.24 * k as f32;
            let x = side * (WIDE - 0.5 * wide);
            let y = TOP - 3.2 + 0.72 * k as f32;
            s.block(c, [x, z - 0.2, wide, 0.9], y, y + 0.73);
        }
    }
    // The doorway: pilasters, a frieze and a low gable.
    for side in [-1., 1.] {
        s.block(c, [side * 1.4, z + 0.3, 0.45, 0.4], 2., 5.2);
    }
    s.block(c, [0., z + 0.32, 3.6, 0.46], 5.2, 5.7);
    let gable = [Vec2::new(-1.9, 0.), Vec2::new(1.9, 0.), Vec2::new(0., 1.)];
    s.relief(c, Vec3::new(0., 5.7, z + 0.15), Vec2::Y, &gable, 0.4);
}
