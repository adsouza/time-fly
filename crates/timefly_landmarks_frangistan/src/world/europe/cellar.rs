//! Pommery's cellars at Reims: chalk pits that Gallo-Romans dug for building stone, shaped like
//! pyramids so that they would not fall in, joined up from 1868 by long galleries to keep champagne
//! cool, with a stair down to them.
//!
//! Local `+x` points into the hill. The real pits are about 120, dug down from above, under houses the
//! game does not draw. These are eight, and the only way in is the stair.
use super::super::super::interiors as kit;
use super::super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::super::models::Dusk;
use super::super::super::parts::block;
use super::super::mining::{FRONT_X, START_X, Yard, figure, hang, porch, shut};
use super::*;

pub(in crate::world) const ID: &str = "pommery-chalk-cellars";

const HALF_M: f32 = 2.6;
const HEIGHT_M: f32 = 5.;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The cellars' floor, and where the stair gets there: 116 steps in all.
const LEVEL_M: f32 = -30.;
const DOWN_X: f32 = 84.;
const STEPS: usize = 116;
const END_X: f32 = 236.;
/// Pits over the main gallery: where each starts and ends.
const PITS: [[f32; 2]; 4] = [[98., 110.], [132., 146.], [168., 180.], [204., 220.]];
/// Where a gallery crosses the main one, with a pit at each end.
const CROSSINGS: [f32; 2] = [121., 192.];
/// How far off those pits stand, how high a pit is, and half its width at the floor and the top.
const ASIDE_M: f32 = 38.;
const PIT_M: f32 = 25.;
const PIT_HALF_M: [f32; 2] = [8., 1.6];

const CHALK: [Colour; 4] = [
    [206, 204, 194],
    [218, 216, 206],
    [228, 226, 217],
    [238, 236, 228],
];
const TRODDEN: Colour = [184, 180, 168];
const CUT: Colour = [232, 230, 220];
const BRICK: Colour = [168, 92, 76];
const TRIM: Colour = [232, 224, 202];
const SLATE: Colour = [92, 106, 128];
const TURF: Colour = [98, 122, 68];
const GLASS: Colour = [38, 66, 48];
const FOIL: Colour = [206, 172, 92];
const TIMBER: Colour = [142, 106, 72];
const BASKET: Colour = [154, 124, 82];

const DAY: Vec3 = Vec3::new(0.82, 0.92, 1.0);
const OIL: Vec3 = Vec3::new(1.0, 0.62, 0.28);
const BULB: Vec3 = Vec3::new(1.0, 0.84, 0.6);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Age {
    /// Men cut stone here.
    Quarry,
    /// Nobody does.
    Empty,
    /// It is full of bottles.
    Cellar,
}

fn stair() -> Hall {
    Hall {
        fall: (FLOOR_M - LEVEL_M) / (DOWN_X - START_X),
        ..Hall::level([START_X, DOWN_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn gallery() -> Hall {
    Hall::level([DOWN_X - 1., END_X], [-HALF_M, HALF_M], LEVEL_M, HEIGHT_M)
}

fn crossing(x: f32) -> Hall {
    Hall::level([x - 2.2, x + 2.2], [-ASIDE_M, ASIDE_M], LEVEL_M, 4.6)
}

fn pit(x: [f32; 2], z: f32) -> Hall {
    let [half, top] = PIT_HALF_M;
    Hall {
        roof: Roof::Leaning(top),
        ..Hall::level(x, [z - half, z + half], LEVEL_M, PIT_M)
    }
}

fn pits() -> Vec<Hall> {
    let aside = CROSSINGS
        .into_iter()
        .flat_map(|x| [-1., 1.].map(|side| pit([x - 7., x + 7.], side * ASIDE_M)));
    PITS.into_iter().map(|x| pit(x, 0.)).chain(aside).collect()
}

fn mine() -> Mine {
    let mut halls = vec![stair(), gallery()];
    halls.extend(CROSSINGS.map(crossing));
    halls.extend(pits());
    Mine {
        halls,
        porch: porch(&stair()),
        sky: f32::INFINITY,
    }
}

/// Where the stair comes up.
pub(in crate::world) fn mouth() -> super::super::super::Mouth {
    let at = |x: f32| Vec3::new(x, stair().floor(x), 0.).as_dvec3();
    super::super::super::Mouth {
        ends: [at(START_X), at(50.)],
        half_width_m: HALF_M + 1.,
        height_m: HEIGHT_M + 1.,
    }
}

pub(in crate::world) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = match s.phase? {
        "quarry" => Age::Quarry,
        "empty" => Age::Empty,
        "cellar" => Age::Cellar,
        _ => return None,
    };
    portal(s, age);
    if !s.full() {
        shut(s, DARK, &stair());
        s.m.one_finish_a_colour();
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(TIMBER, false, &gate, [FRONT_X + 0.4, 1.], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.3, 0.1, 0.42],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1., &paint);
    mine.collide(&mut s.m);
    steps(s);
    match age {
        Age::Quarry => quarry(s),
        Age::Empty => rubble(s),
        Age::Cellar => bottles(s),
    }
    lamps(s, age);
    s.m.one_finish_a_colour();
    Some(())
}

fn tone(_: Vec3, n: Vec3) -> Tone {
    if n.y > 0.8 {
        Tone::Plain(TRODDEN)
    } else {
        Tone::Beds(CHALK)
    }
}

/// Chalk lies in level beds about two metres thick; the picks left rows a hand high.
fn bed(p: Vec3) -> f32 {
    let sway = 0.5 * noise(p * Vec3::new(0.05, 0., 0.05));
    0.5 * (2.4 * (p.y + sway)).sin() + 0.6 * noise(Vec3::new(0.08 * p.x, 0.7 * p.y, 0.08 * p.z))
}

fn portal(s: &mut Site, age: Age) {
    let built = age == Age::Cellar;
    let yard = Yard {
        stone: if built { BRICK } else { CUT },
        paved: if built {
            [170, 164, 150]
        } else {
            [206, 200, 184]
        },
        trodden: TRODDEN,
        bank: TURF,
        bore: stair(),
        head: 8.,
        hill: [3., 0.],
        far: 46.,
        walls: [1.4, 0.8, 6.],
    };
    let near = yard.build(s);
    if built {
        turrets(s);
    }
    if !near {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    if !built {
        // Blocks that wait for a cart.
        for i in 0..8 {
            let (x, z) = (
                -14. + 3.1 * (i / 2) as f32,
                if i % 2 == 0 { -9.6 } else { -7.4 },
            );
            s.block(
                CUT,
                [x, z, 2.4, 1.6],
                FLOOR_M - 0.2,
                FLOOR_M + if i % 3 == 0 { 2. } else { 1. },
            );
        }
        return;
    }
    // The front, as Louise Pommery liked it: like a castle in England.
    let x = FRONT_X - 0.25;
    for side in [-1., 1.] {
        s.block(TRIM, [x, side * 3.1, 0.6, 0.8], 0.6, top + 0.2);
        s.block(TRIM, [x - 0.02, side * 5.9, 0.5, 2.], 2.2, 5.2);
        s.block(DARK, [x - 0.1, side * 5.9, 0.5, 1.4], 2.5, 4.9);
    }
    s.block(TRIM, [x, 0., 0.6, 7.], top + 0.2, top + 0.8);
    s.block(TRIM, [19.4, 0., 3.4, 14.6], 8., 8.4);
    for i in 0..7 {
        s.block(TRIM, [18.1, -6. + 2. * i as f32, 0.8, 1.], 8.4, 9.2);
    }
}

/// A round turret at each end of the front, which shows from far off.
fn turrets(s: &mut Site) {
    let n = s.steps(12, 8, 6);
    for side in [-1., 1.] {
        let p = Vec2::new(18.9, side * 8.6);
        s.post(BRICK, p, &[(1.7, 0.4), (1.7, 10.4)], n);
        s.post(TRIM, p, &[(1.95, 10.4), (1.95, 11.)], n);
        s.with_finish(Finish::RoofTile, |s| {
            s.post(SLATE, p, &[(2.1, 11.), (0., 15.4)], n)
        });
    }
}

/// The stair, in chalk.
fn steps(s: &mut Site) {
    let way = stair();
    let part = s.m.part(CUT);
    let run = (way.hi.x - way.lo.x) / STEPS as f32;
    for i in 2..STEPS {
        let x = way.lo.x + run * i as f32;
        let (lo, hi) = (way.floor(x) - 1., way.floor(x + run) + 0.12);
        block(
            part,
            Vec3::new(x, lo, -HALF_M - 0.3),
            Vec3::new(x + run, hi, HALF_M + 0.3),
        );
    }
}

/// Half cut blocks, a heap of waste, baskets and a ladder in each pit.
fn quarry(s: &mut Site) {
    rubble(s);
    for (i, h) in pits().into_iter().enumerate() {
        let c = 0.5 * (h.lo + h.hi);
        let f = LEVEL_M;
        for k in 0..5 {
            let at = [h.lo.x + 1.7 + 2.1 * k as f32, c.z + 5.4, 1.7, 1.2];
            s.block(CUT, at, f - 0.1, f + 0.9 + 0.9 * ((k + i) % 2) as f32);
        }
        for k in 0..3 {
            let p = Vec2::new(c.x - 2. + 1.6 * k as f32, c.z - 4.6);
            s.post(BASKET, p, &[(0.4, f), (0.62, f + 0.8), (0.4, f + 0.9)], 8);
        }
        // Ropes from the hole in the top.
        s.beam(
            BASKET,
            Vec3::new(c.x + 2.6, f + 1.4, c.z),
            Vec3::new(c.x + 2.6, h.hi.y - 0.2, c.z),
            0.06,
        );
        s.block(CUT, [c.x + 2.6, c.z, 1.1, 0.9], f + 0.7, f + 1.4);
    }
}

/// Waste in the corners.
fn rubble(s: &mut Site) {
    for h in pits() {
        let mid = 0.5 * (h.lo.z + h.hi.z);
        for (x, z, r) in [(h.lo.x + 2.2, mid - 5., 2.), (h.hi.x - 2., mid - 5.4, 1.6)] {
            let heap = [
                (r, LEVEL_M - 0.1),
                (0.6 * r, LEVEL_M + 0.55 * r),
                (0., LEVEL_M + 0.8 * r),
            ];
            s.post(CHALK[1], Vec2::new(x, z), &heap, 7);
        }
    }
}

/// Bottles by the thousand: walls of them lying down along the galleries, racks of them standing on
/// their heads in the pits, and a great cask.
fn bottles(s: &mut Site) {
    let f = LEVEL_M;
    // Between one opening and the next, on both sides.
    for [x0, x1] in [
        [86., 97.],
        [111., 117.5],
        [124.5, 131.],
        [147., 167.],
        [181., 188.5],
        [195.5, 203.],
        [221., 233.],
    ] {
        for side in [-1., 1.] {
            stack(s, [x0, x1], side * (HALF_M - 0.45), side);
        }
    }
    for (i, h) in pits().into_iter().enumerate() {
        let c = 0.5 * (h.lo + h.hi);
        for k in 0..4 {
            let x = h.lo.x + 2. + 2.7 * k as f32;
            for side in [-1., 1.] {
                rack(s, Vec2::new(x, c.z + side * 5.2));
            }
        }
        if i == 3 {
            // Two gods of wine in chalk, from the time of Gustave Navlet's carvings.
            for side in [-1., 1.] {
                let at = Vec3::new(h.hi.x - 1.2, f + 1.2, side * 4.6);
                s.block(CUT, [at.x, at.z, 1.5, 1.5], f - 0.1, f + 1.2);
                figure(s, CUT, at, 3.2);
            }
        }
    }
    // The cask, end on, at the end.
    let part = s.m.part(TIMBER);
    let at = |x: f32| Vec3::new(x, f + 2., 0.);
    part.prism(at(END_X - 3.), at(END_X - 0.4), 1.6);
}

/// A wall of bottles lying on their sides, their necks to the gallery.
fn stack(s: &mut Site, [x0, x1]: [f32; 2], z: f32, side: f32) {
    let f = LEVEL_M;
    s.block(GLASS, [0.5 * (x0 + x1), z, x1 - x0, 0.7], f, f + 1.9);
    let part = s.m.part(FOIL);
    let n = ((x1 - x0) / 0.5) as usize;
    for i in 0..n {
        for k in 0..4 {
            let x = x0 + 0.5 * (i as f32 + if k % 2 == 0 { 0.35 } else { 0.6 });
            let c = Vec3::new(x, f + 0.3 + 0.45 * k as f32, z - side * 0.38);
            let (r, u) = (Vec3::X * 0.08, Vec3::Y * 0.08);
            face(
                part,
                &[c - r - u, c + r - u, c + r + u, c - r + u],
                Vec3::NEG_Z * side,
            );
        }
    }
    for x in [x0, x1] {
        s.block(TIMBER, [x, z, 0.14, 0.8], f, f + 2.1);
    }
}

/// Two boards that lean on each other, full of bottles on their heads.
fn rack(s: &mut Site, p: Vec2) {
    let f = LEVEL_M;
    for side in [-1., 1.] {
        let foot = point(p + Vec2::X * side * 0.7, f);
        let head = point(p + Vec2::X * side * 0.08, f + 1.8);
        let w = Vec3::Z * 1.1;
        let part = s.m.part(TIMBER);
        for (a, b) in [(foot - w, head - w), (foot + w, head + w)] {
            part.prism(a, b, 0.07);
        }
        let part = s.m.part(GLASS);
        for k in 0..5 {
            let t = 0.16 + 0.18 * k as f32;
            let c = foot.lerp(head, t);
            part.prism(c - w, c + w, 0.1);
        }
    }
    s.m.collide(point(p, f + 0.9), Vec3::new(1.4, 1.8, 2.2));
}

/// Daylight through the hole in the top of each pit, and oil lamps or bulbs.
fn lamps(s: &mut Site, age: Age) {
    let (tint, reach) = match age {
        Age::Quarry => (OIL * 1.5, 8.),
        Age::Empty => (OIL * 0.7, 7.),
        Age::Cellar => (BULB * 1.5, 10.),
    };
    for h in pits() {
        let c = 0.5 * (h.lo + h.hi);
        hang(
            s,
            &h,
            DAY * if age == Age::Cellar { 1. } else { 1.5 },
            c.with_y(h.hi.y - 1.6),
            26.,
        );
        if age == Age::Cellar {
            hang(s, &h, tint, c.with_y(LEVEL_M + 6.4), 13.);
        }
    }
    let way = gallery();
    for i in 0..9 {
        let x = 90. + 17.4 * i as f32;
        let mut near = way;
        near.lo.x = (x - 16.).max(way.lo.x);
        near.hi.x = (x + 16.).min(way.hi.x);
        hang(
            s,
            &near,
            tint,
            Vec3::new(x, LEVEL_M + HEIGHT_M - 0.9, 0.),
            reach,
        );
    }
    for x in CROSSINGS {
        for side in [-1., 1.] {
            hang(
                s,
                &crossing(x),
                tint,
                Vec3::new(x, LEVEL_M + 3.6, side * 17.),
                reach + 2.,
            );
        }
    }
    let way = stair();
    for i in 0..4 {
        let x = 32. + 15. * i as f32;
        hang(
            s,
            &way,
            tint,
            Vec3::new(x, way.floor(x) + HEIGHT_M - 1.2, 0.),
            reach + 1.,
        );
    }
}

#[cfg(test)]
#[path = "cellar_tests.rs"]
mod tests;
