//! The caves of Mount Carmel in the Valley of the Caves. The cliff looks north-west, along `+z`;
//! from left to right in it are el-Wad, Gamal and Tabun.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [190, 180, 158];
const SHADE: Colour = [152, 142, 122];
/// The hollows of the open cliff, which run across it in a net: a tone near the rock's own.
const FOLD: Colour = [186, 175, 153];
const DEEP: Colour = [94, 86, 74];
const TURF: Colour = [164, 150, 112];
const HALF: Vec2 = Vec2::new(58., 36.);

/// A room of rock at `[x, wide, high]` from the face back to `deep`, its floor at `floor`.
fn hollow(p: Vec3, [x, wide, high]: [f32; 3], [face, deep]: [f32; 2], floor: f32) -> f32 {
    let t = ((face - p.z) / (face - deep)).clamp(-0.4, 1.);
    let narrow = 1. - 0.45 * t.max(0.);
    let q = Vec2::new(
        (p.x - x) / (0.5 * wide * narrow),
        (p.y - floor) / (high * narrow),
    );
    ((q.length() - 1.) * high * 0.7)
        .max(deep - p.z)
        .max(floor - p.y)
}

fn rock(p: Vec3) -> f32 {
    // Broad bays, and beds of rock lying nearly level in them. Waves that cross make a net.
    let ragged = 1.3 * (p.x * 0.13 + 0.5 * (p.y * 0.2 + 0.4).sin()).sin()
        + 0.35 * (p.y * 1.1 + 0.8 * (p.x * 0.07).sin()).sin();
    let front = p.z - 4. - ragged + 0.16 * p.y;
    let ridge = 24. - 0.0045 * p.x * p.x - 0.14 * (0. - p.z).max(0.)
        + 1.2 * (p.x * 0.21 + 1.).sin()
        + 0.7 * (p.x * 0.47 + p.z * 0.23).sin();
    let mut d = -melt(-front, -(p.y - ridge) * 0.8, 3.);
    // The terrace before the caves, falling away to the valley.
    let out = (p.xz() / (HALF - 1.5)).length();
    let step = 3.4 * (1. - ((p.z - 14.) / 18.).clamp(0., 1.).powi(2)).max(0.);
    d = melt(
        d,
        p.y - (0.4 + step) * (1. - 0.9 * out.min(1.1).powi(8)),
        1.6,
    );
    d = -melt(-d, -(out - 1.) * 30., 2.);
    // El-Wad: a wide mouth and a long passage; Gamal: a shallow shelter.
    d = carve(d, hollow(p, [-32., 13., 8.], [6., -26.], 3.4), 0.7);
    d = carve(d, hollow(p, [-8., 9., 6.], [6., -4.], 4.2), 0.7);
    // Tabun, "the oven": a tall hollow open to the sky at the back.
    d = carve(d, hollow(p, [27., 15., 15.], [7., -11.], 2.6), 0.8);
    let shaft = (Vec2::new(p.x - 27., p.z + 6.).length() - 2.6 - 0.2 * ragged).max(4. - p.y);
    carve(d, shaft, 0.8)
}

pub(super) fn cliff(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 1.02,
        Lod::Mid => 1.8,
        Lod::Far => 3.4,
    };
    let (lo, hi) = (point(-HALF, -2.), point(HALF, 29.));
    s.rock_skin(rock, [lo, hi], cell, [DEEP, FOLD, ROCK], Some((0., TURF)));
    s.solid_rock(HALF, 28., 2., rock);
    // Oak and carob scrub along the top.
    for i in 0..s.steps(46, 24, 9) {
        let p = Vec2::new(
            100. * (spread(i * 3 + 2) - 0.5),
            -28. + 24. * spread(i * 7 + 5),
        );
        let ground = |y: f32| rock(point(p, y));
        let Some(y) = (16..56)
            .rev()
            .map(|k| 0.5 * k as f32)
            .find(|&y| ground(y) < 0.)
        else {
            continue;
        };
        let r = 0.8 + 1.3 * spread(i + 30);
        if y < 14. || p.distance(Vec2::new(27., -6.)) < 6. {
            continue;
        }
        let c = if i % 2 == 0 { LEAF } else { SCRUB };
        s.roundel(
            c,
            p.into(),
            &[(0.8 * r, y - 0.4), (r, y + 0.5 * r), (0., y + 1.3 * r)],
        );
    }
    match s.phase {
        Some("fires") => fires(s),
        Some("village") => village(s),
        Some("dug") => dug(s),
        _ => (),
    }
}

/// The ground on the terrace at `(x, z)`.
fn floor(x: f32, z: f32) -> f32 {
    (0..24)
        .rev()
        .map(|k| 0.25 * k as f32)
        .find(|&y| rock(Vec3::new(x, y, z)) < 0.)
        .unwrap_or(0.)
}

fn hearth(s: &mut Site, x: f32, z: f32) {
    let y = floor(x, z);
    for i in 0..8 {
        let p = Vec2::new(x, z) + radial(i, 8) * 0.8;
        s.block(SHADE, [p.x, p.y, 0.34, 0.34], y - 0.2, y + 0.3);
    }
    s.roundel(DARK, [x, z], &[(0.65, y - 0.1), (0.2, y + 0.2)]);
    let flame = [(0.3, y + 0.1), (0.32, y + 0.4), (0., y + 1.1)];
    s.roundel([226, 128, 46], [x, z], &flame);
}

fn fires(s: &mut Site) {
    for (x, z) in [(-32., 1.), (-30., 9.), (27., 3.)] {
        hearth(s, x, z);
    }
    for i in 0..5 {
        let (x, z) = (-36. + 0.2 * i as f32, 8.);
        let y = floor(x, z) + 0.1 + 0.1 * i as f32;
        s.beam(TIMBER, Vec3::new(x, y, z), Vec3::new(x, y, z + 1.7), 0.07);
    }
}

/// The Natufians' round houses on el-Wad's terrace, with stone footings and roofs of brush.
fn village(s: &mut Site) {
    for (i, (x, z)) in [
        (-42., 12.),
        (-34., 15.),
        (-25., 12.),
        (-17., 16.),
        (-29., 21.),
    ]
    .into_iter()
    .enumerate()
    {
        let r = 2.3 + 0.7 * spread(i + 4);
        let y = floor(x, z);
        s.ring(SHADE, Vec2::new(x, z), [r - 0.5, r], y - 0.6, y + 0.7);
        let brush = [(r, y + 0.7), (0.62 * r, y + 2.), (0.12, y + 2.9)];
        s.roundel([164, 138, 88], [x, z], &brush);
        s.block(DARK, [x, z + 0.86 * r, 0.9, 0.5], y + 0.1, y + 1.5);
    }
    for (x, z) in [(-38., 17.), (-21., 11.)] {
        hearth(s, x, z);
    }
    // Mortars cut in the bedrock before the cave.
    for i in 0..4 {
        let (x, z) = (-36. + 2.4 * i as f32, 8.4);
        let y = floor(x, z);
        s.ring(SHADE, Vec2::new(x, z), [0.2, 0.42], y - 0.1, y + 0.22);
    }
}

/// The diggers' steps in Tabun's deep earth, and paths for visitors.
fn dug(s: &mut Site) {
    for i in 0..5 {
        let y = 2.6 + 1.3 * i as f32;
        let z = -2. - 1.9 * i as f32;
        s.block(EARTH, [27., z, 9. - 0.8 * i as f32, 2.], 1., y + 1.1);
    }
    let rail = |s: &mut Site, a: Vec2, b: Vec2| {
        let (ya, yb) = (floor(a.x, a.y), floor(b.x, b.y));
        for (p, y) in [(a, ya), (b, yb)] {
            s.beam(TIMBER, point(p, y - 0.2), point(p, y + 1.1), 0.06);
        }
        s.beam(TIMBER, point(a, ya + 1.05), point(b, yb + 1.05), 0.05);
    };
    for i in 0..12 {
        let x = -40. + 6. * i as f32;
        rail(s, Vec2::new(x, 16.), Vec2::new(x + 6., 16.));
    }
    // The door across el-Wad's passage.
    let y = floor(-32., -8.);
    s.block(METAL, [-32., -8., 7., 0.2], y - 0.2, y + 2.8);
}
