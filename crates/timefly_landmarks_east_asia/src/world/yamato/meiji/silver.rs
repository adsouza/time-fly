//! Ryugenji Mabu at Iwami Ginzan, driven from 1715: one of some six hundred holes that let a third
//! of the world's silver out of these hills. The way in is as low as the men who dug it could
//! make it, with a drift to each side wherever they met a vein.
//!
//! Local `+x` points into the hill. The passage is wider here than the real one, so that a fly can
//! turn round in it.
use super::super::super::super::interiors as kit;
use super::super::super::super::mine::{Hall, Mine, Paint, Tone, noise};
use super::super::super::super::models::Dusk;
use super::super::super::mining::{FRONT_X, START_X, Yard, arch, hang, porch, shut};
use super::*;

pub(in crate::world) const ID: &str = "iwami-ryugenji-mabu";

/// Where the old passage ends for visitors, 157 m in.
const END_X: f32 = 177.;
const HALF_M: f32 = 2.;
const HEIGHT_M: f32 = 3.4;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The drifts: where they leave the passage, and how far they go to one side.
const DRIFTS: [[f32; 2]; 11] = [
    [38., 9.],
    [49., -12.],
    [62., 15.],
    [74., -8.],
    [87., -17.],
    [98., 11.],
    [111., 20.],
    [124., -13.],
    [137., 9.],
    [150., -19.],
    [163., 13.],
];
/// The shaft that let the water out, at the end.
const SHAFT_M: f32 = 97.;

const VEINED: [Colour; 4] = [
    [108, 96, 82],
    [138, 124, 104],
    [160, 146, 122],
    [186, 172, 146],
];
const TRODDEN: Colour = [126, 112, 92];
const STONES: Colour = [146, 140, 126];
const SCREE: Colour = [104, 112, 70];
const TIMBERS: Colour = [104, 80, 58];
const OIL: Vec3 = Vec3::new(1.0, 0.62, 0.28);
const BULB: Vec3 = Vec3::new(1.0, 0.86, 0.66);

fn tunnel() -> Hall {
    Hall::level([START_X, END_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
}

fn drift([x, reach]: [f32; 2]) -> Hall {
    let z = if reach > 0. {
        [HALF_M - 1., reach]
    } else {
        [reach, 1. - HALF_M]
    };
    Hall::level([x - 1.4, x + 1.4], z, FLOOR_M, HEIGHT_M - 0.3)
}

/// The room over the shaft, and the shaft.
fn chamber() -> [Hall; 2] {
    [
        Hall::level([END_X - 1., END_X + 11.], [-5., 5.], FLOOR_M, 6.),
        Hall::level(
            [END_X + 4., END_X + 9.],
            [-2.4, 2.4],
            FLOOR_M - SHAFT_M,
            SHAFT_M + 1.,
        ),
    ]
}

fn mine() -> Mine {
    let mut halls = vec![tunnel()];
    halls.extend(DRIFTS.map(drift));
    halls.extend(chamber());
    Mine {
        halls,
        porch: porch(&tunnel()),
        sky: f32::INFINITY,
    }
}

/// Where the passage comes out of the hill.
pub(in crate::world) fn mouth() -> super::super::super::super::Mouth {
    let at = |x: f32| Vec3::new(x, FLOOR_M, 0.).as_dvec3();
    super::super::super::super::Mouth {
        ends: [at(START_X), at(58.)],
        half_width_m: HALF_M + 1.,
        height_m: HEIGHT_M + 1.,
    }
}

pub(in crate::world) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let shown = match s.phase? {
        "works" => false,
        "now" => true,
        _ => return None,
    };
    portal(s, shown);
    if !s.full() {
        shut(s, SHADE, &tunnel());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(TIMBERS, false, &gate, [FRONT_X + 0.4, 1.], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 8.,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.34, 0.1, 0.46],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1., &paint);
    mine.collide(&mut s.m);
    timbers(s);
    lamps(s, shown);
    Some(())
}

fn tone(_: Vec3, n: Vec3) -> Tone {
    if n.y > 0.8 {
        Tone::Plain(TRODDEN)
    } else {
        Tone::Beds(VEINED)
    }
}

/// Which band of the rock `p` lies in: the veins stand nearly upright across the passage.
fn bed(p: Vec3) -> f32 {
    let bend = 1.3 * noise(p * Vec3::new(0.07, 0.1, 0.07));
    noise(Vec3::new(
        0.34 * p.x + 0.1 * p.y + bend,
        0.06 * p.y,
        0.05 * p.z,
    ))
}

/// A little yard under the trees, walls of rough stones, and a frame of logs round the hole.
fn portal(s: &mut Site, shown: bool) {
    let yard = Yard {
        stone: STONES,
        paved: [150, 138, 112],
        trodden: TRODDEN,
        bank: SCREE,
        bore: tunnel(),
        head: 6.,
        hill: [5., 0.5],
        far: 44.,
        walls: [1.2, 0.7, 5.2],
    };
    if !yard.build(s) {
        return;
    }
    let part = s.m.part(TIMBERS);
    let x = FRONT_X - 0.4;
    for side in [-1., 1.] {
        let at = |y: f32| Vec3::new(x, y, side * (HALF_M + 0.25));
        part.prism(at(0.3), at(FLOOR_M + HEIGHT_M + 0.2), 0.24);
    }
    let y = FLOOR_M + HEIGHT_M + 0.35;
    part.prism(
        Vec3::new(x, y, -HALF_M - 1.),
        Vec3::new(x, y, HALF_M + 1.),
        0.27,
    );
    if shown {
        // Where you pay.
        s.block(WOOD, [-8., 10., 5., 4.], FLOOR_M - 0.2, FLOOR_M + 2.8);
        s.ridged(TILE, [-8., 10., 6.4, 5.4], FLOOR_M + 2.8, 1.5);
        s.block(SHADE, [-8., 7.98, 3., 0.1], FLOOR_M + 1., FLOOR_M + 2.2);
    } else {
        // A shed for the ore, and baskets of it.
        s.block(WOOD, [-9., 10., 8., 5.], FLOOR_M - 0.2, FLOOR_M + 2.6);
        s.ridged(THATCHED, [-9., 10., 10., 7.], FLOOR_M + 2.6, 3.);
        for i in 0..5 {
            let p = Vec2::new(2. + 1.7 * i as f32, 10.6);
            let ore = [
                (0.5, FLOOR_M - 0.2),
                (0.7, FLOOR_M + 0.6),
                (0., FLOOR_M + 1.),
            ];
            s.post([124, 110, 92], p, &ore, 7);
        }
    }
}

const THATCHED: Colour = [140, 122, 94];

/// Logs that hold the roof up where the rock is bad.
fn timbers(s: &mut Site) {
    let part = s.m.part(TIMBERS);
    for x in [22.6, 25.4, 28.2, 31., 56., 58.6, 105., 131., 156.] {
        arch(part, [x, FLOOR_M], [HALF_M, HEIGHT_M], 0.15, &[-1., 1.]);
    }
    // Planks across part of the shaft, and a rail before it.
    let x = END_X + 3.6;
    s.beam(
        TIMBERS,
        Vec3::new(x, FLOOR_M + 0.9, -4.6),
        Vec3::new(x, FLOOR_M + 0.9, -1.4),
        0.07,
    );
    s.beam(
        TIMBERS,
        Vec3::new(x, FLOOR_M + 0.9, 1.4),
        Vec3::new(x, FLOOR_M + 0.9, 4.6),
        0.07,
    );
}

/// Oil burning in turban shells, or electric bulbs.
fn lamps(s: &mut Site, shown: bool) {
    let (tint, reach) = if shown {
        (BULB * 2., 8.)
    } else {
        (OIL * 1.7, 6.)
    };
    let bore = tunnel();
    for i in 0..11 {
        let x = 30. + 14. * i as f32;
        let mut length = bore;
        length.lo.x = (x - 18.).max(START_X - 6.);
        length.hi.x = (x + 18.).min(END_X);
        let at = Vec3::new(x, FLOOR_M + HEIGHT_M - 0.8, 0.);
        hang(s, &length, tint, at, reach);
    }
    for way in DRIFTS {
        let hall = drift(way);
        let at = Vec3::new(way[0], FLOOR_M + 2.4, 0.72 * way[1]);
        hang(s, &hall, tint, at, 5.);
    }
    let [room, shaft] = chamber();
    hang(s, &room, tint, Vec3::new(END_X + 3., FLOOR_M + 4.4, 0.), 9.);
    for y in [-14., -40., -66., -88.] {
        let at = Vec3::new(END_X + 6.5, FLOOR_M + y, 1.4);
        hang(s, &shaft, tint, at, 12.);
    }
}

#[cfg(test)]
#[path = "silver_tests.rs"]
mod tests;
