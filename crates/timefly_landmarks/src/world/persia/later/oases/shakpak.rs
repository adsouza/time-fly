//! Shakpak-Ata, a mosque cut into the white rock above the Caspian: a cross of four rooms round a
//! hall with a column in each corner, lit from a hole in the roof. A fly can go in.
//!
//! `+z` looks west, out of the door and down the dry valley.
use super::*;
use crate::sculpt::{carve, melt, surface};

const ROCK: Colour = [214, 202, 176];
const SHADE: Colour = [182, 168, 142];
const DEEP: Colour = [132, 118, 98];
const HALF: Vec2 = Vec2::new(36., 27.);
/// The floor inside, and the middle of the cross.
const FLOOR: f32 = 2.4;
const MID: Vec2 = Vec2::new(0., -4.);
const FACE: f32 = 9.;

/// How far `p` is outside a box about `c`, `half` each way.
fn out_of(p: Vec3, c: Vec3, half: Vec3) -> f32 {
    ((p - c).abs() - half).max_element()
}

/// A room with a round vault: `half` across (`x` or, if `along`, `z`), from `lo` to `hi` on the
/// other axis.
fn vault(p: Vec3, half: f32, [lo, hi]: [f32; 2], along: bool, high: f32) -> f32 {
    let (u, v) = if along {
        (p.z - MID.y, p.x)
    } else {
        (p.x - MID.x, p.z)
    };
    let spring = FLOOR + high - half;
    let over = Vec2::new(u, (p.y - spring).max(0.)).length() - half;
    over.max(FLOOR - p.y).max(lo - v).max(v - hi)
}

/// The distance to the rock, below 0 inside.
fn rock(p: Vec3) -> f32 {
    let ragged = 0.9 * (p.x * 0.17 + 1.2 * (p.y * 0.21).sin()).sin()
        + 0.4 * (p.y * 0.9 + p.x * 0.4).sin()
        + 0.25 * (p.x * 0.9 - p.z * 0.6).sin();
    // Flat by the door, where the masons dressed it.
    let calm = ((p.x.abs() - 5.) / 5.).clamp(0., 1.);
    let front = p.z - FACE - ragged * calm + 0.1 * p.y;
    let ridge = 12.6 - 0.006 * p.x * p.x - 0.22 * (-6. - p.z).max(0.) + 0.7 * (p.x * 0.31).sin();
    let mut d = -melt(-front, -(p.y - ridge) * 0.9, 2.);
    // The scree below the door.
    let slope = p.y - (2.2 - 0.13 * (p.z - FACE)).clamp(0.7, 2.3);
    d = melt(d, slope, 0.8);
    let edge = ((p.xz() / (HALF - 1.5)).length() - 1.) * 20.;
    d = -melt(-d, -edge, 2.);
    let hall = out_of(
        p,
        Vec3::new(MID.x, FLOOR + 2.7, MID.y),
        Vec3::new(3.1, 2.7, 3.1),
    );
    let lamp = (p.xz() - MID).length() - 0.9;
    let rooms = [
        hall,
        lamp.max(FLOOR + 1. - p.y),
        vault(p, 1.9, [MID.y, MID.y + 8.4], false, 4.3),
        vault(p, 1.9, [MID.y - 9., MID.y], false, 4.3),
        vault(p, 1.8, [-9., 9.], true, 4.1),
        // The deep arch over the door.
        vault(p, 2.7, [FACE - 3.2, FACE + 8.], false, 5.2),
        // The way out.
        vault(p, 1.3, [MID.y, FACE + 4.], false, 3.4),
    ];
    let hollow = rooms.into_iter().fold(f32::MAX, f32::min);
    carve(d, hollow, 0.12)
}

pub(super) fn mosque(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.55,
        Lod::Mid => 1.1,
        Lod::Far => 2.6,
    };
    let lo = Vec3::new(-HALF.x, -1.5, -HALF.y);
    let hi = Vec3::new(HALF.x, 15., HALF.y);
    let skin = surface(rock, lo, hi, cell);
    for (tone, c) in skin
        .by_openness(rock, 2.2)
        .into_iter()
        .zip([DEEP, SHADE, ROCK])
    {
        for t in tone {
            s.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
        }
    }
    s.solid_rock(HALF, 14., 1.2, rock);
    // A column in each corner of the hall, no two alike.
    for (i, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
        .into_iter()
        .enumerate()
    {
        let p = MID + Vec2::new(x, z) * 2.55;
        let waist = 0.36 + 0.06 * i as f32;
        let line = [
            (0.62, FLOOR - 0.1),
            (0.6, FLOOR + 0.5),
            (waist, FLOOR + 0.8),
            (waist, FLOOR + 3.4),
            (0.62, FLOOR + 4.1),
            (0.66, FLOOR + 5.5),
        ];
        s.post(SHADE, p, &line, [8, 6, 12, 10][i].min(s.steps(12, 6, 5)));
    }
    for i in 0..s.steps(6, 4, 2) {
        let n = s.steps(6, 4, 2) as f32;
        let z = 19. - 9. * (i as f32 + 0.5) / n;
        let y = 0.7 + (FLOOR - 0.7) * (i as f32 + 1.) / n;
        s.block(SHADE, [0., z, 2.6, 9. / n + 0.1], 0., y.max(LOW));
    }
    if s.phase == Some("now") {
        s.block(
            [142, 48, 44],
            [MID.x, MID.y, 2.6, 3.8],
            FLOOR - 0.1,
            FLOOR + 0.05,
        );
        s.block(
            [54, 76, 112],
            [MID.x, MID.y - 5.4, 2.4, 3.],
            FLOOR - 0.1,
            FLOOR + 0.05,
        );
    }
    // Graves of the people who wished to lie near it.
    for i in 0..s.steps(14, 9, 4) {
        let x = -26. + 52. * spread(i * 7);
        let p = Vec2::new(x, 16. + 4.4 * spread(i * 3));
        if x.abs() < 4. || (p / (HALF - 3.)).length() > 0.9 {
            continue;
        }
        let h = 1.4 + 0.9 * spread(i * 5);
        s.block(SHADE, [p.x, p.y, 1.1, 2.], 0., 1.1);
        s.taper(ROCK, [p.x, p.y - 0.8, 0.5, 0.3], 0., 1. + h, [0.34, 0.26]);
    }
}
