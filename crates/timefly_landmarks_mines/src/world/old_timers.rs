//! The Old Timers Mine of Coober Pedy, dug for opal by hand from 1916, filled in again by its
//! miners and found in 1968 when a home was dug out beside it. It opened to visitors in 1987.
//!
//! Drives cross on two levels in the banded sandstone, under the shafts the miners came down by,
//! along seams where the opal shows. Beside them lies a home dug out of the rock, as many in the
//! town still are.
//!
//! Local `+x` points into the low hill. No plan of the mine was found: the drives are wider and
//! higher than the miners' own, so that the camera has room, and their places are the builder's.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::lathe;
use super::mining::{FRONT_X, START_X, Yard, figure, flight, hang, porch, shut};
use super::*;

pub(super) const ID: &str = "old-timers-mine";

const HALF_M: f32 = 2.4;
const HEIGHT_M: f32 = 4.4;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The two levels' floors, and where the way in reaches the upper one.
const UPPER_M: f32 = -10.0;
const LOWER_M: f32 = -19.0;
const DOWN_X: f32 = 72.0;
/// Where drives cross the main one, and how far they reach to each side.
const CROSS_X: [f32; 3] = [84.0, 108.0, 134.0];
const REACH_M: [[f32; 2]; 3] = [[-26.0, 20.0], [-34.0, 14.0], [-22.0, 30.0]];
const END_X: f32 = 152.0;
/// The middle of each shaft, all in the drives' line.
const SHAFTS: [[f32; 2]; 4] = [[84.0, -22.0], [108.0, 0.0], [134.0, 25.0], [148.0, 0.0]];
const SHAFT_R: f32 = 0.9;

/// Sandstone in pale and red beds.
pub(super) const SANDSTONE: [Colour; 4] = [
    [176, 106, 78],
    [204, 142, 104],
    [226, 178, 140],
    [238, 208, 180],
];
/// The rock cut back and dressed round a way in.
pub(super) const CUT: Colour = [200, 139, 102];
/// The low hill over it, weathered.
pub(super) const BANK: Colour = [222, 174, 137];
pub(super) const DUST: Colour = [190, 146, 112];
pub(super) const GIBBERS: Colour = [176, 122, 88];
const TIN: Colour = [186, 190, 188];
const RUST: Colour = [142, 88, 58];
const WOOD: Colour = [120, 92, 66];
const PIT: Colour = [58, 40, 34];
const POTCH: Colour = [214, 220, 222];
/// The fire in the opal.
const OPAL: [Colour; 3] = [[64, 170, 214], [84, 206, 134], [216, 96, 150]];
const LINEN: Colour = [226, 222, 208];
const RUG: Colour = [150, 60, 54];
const PAINT: Colour = [94, 132, 128];
const LIGHTBULB: Colour = [255, 240, 206];

const SHINE: f32 = 2.0;
const CANDLE: Vec3 = Vec3::new(1.0, 0.70, 0.38);
const BULB: Vec3 = Vec3::new(1.0, 0.87, 0.68);
const DAYLIGHT: Vec3 = Vec3::new(0.86, 0.94, 1.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1916: miners at work by candles.
    Works,
    /// 1987: a museum with the home beside it.
    Museum,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "works" => Self::Works,
            "museum" => Self::Museum,
            _ => return None,
        })
    }
}

fn bore() -> Hall {
    Hall {
        fall: (FLOOR_M - UPPER_M) / (DOWN_X - START_X),
        ..Hall::level([START_X, DOWN_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn drive() -> Hall {
    Hall::level([DOWN_X - 1.0, END_X], [-HALF_M, HALF_M], UPPER_M, HEIGHT_M)
}

fn crossing(i: usize) -> Hall {
    let x = CROSS_X[i];
    Hall::level([x - 2.2, x + 2.2], REACH_M[i], UPPER_M, HEIGHT_M)
}

/// The way down to the lower level, and the hollow dug there along the seam.
fn winze() -> Hall {
    Hall {
        fall: (UPPER_M - LOWER_M) / 20.0,
        ..Hall::level([110.0, 130.0], [-31.0, -26.6], UPPER_M, HEIGHT_M)
    }
}

fn hollow() -> Hall {
    Hall::level([129.0, 158.0], [-37.0, -22.0], LOWER_M, 6.4)
}

/// The rooms of the home: one to live in, one to sleep in and the way to them.
fn home() -> [Hall; 3] {
    let room = |x: [f32; 2], z: [f32; 2]| Hall::level(x, z, UPPER_M, 4.2);
    [
        room([85.0, 97.0], [13.0, 21.0]),
        room([100.0, 109.0], [15.0, 24.0]),
        room([96.0, 101.0], [16.0, 20.0]),
    ]
}

fn mine(age: Age) -> Mine {
    let mut halls = vec![bore(), drive()];
    halls.extend((0..3).map(crossing));
    halls.extend([winze(), hollow()]);
    if age >= Age::Museum {
        halls.extend(home());
    }
    Mine {
        halls,
        porch: porch(&bore()),
        sky: f32::INFINITY,
    }
}

/// Where the way in comes out into the yard.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, bore().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(58.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    yard(s, age);
    if !s.full() {
        shut(s, PIT, &bore());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(WOOD, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine(age);
    let paint = Paint {
        tone,
        bed,
        ends: [-0.34, 0.06, 0.42],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    shafts(s);
    seams(s);
    flight(s, &winze(), 44);
    miners(s);
    if age >= Age::Museum {
        dugout(s);
    }
    lamps(s, age);
    Some(())
}

pub(super) fn tone(_: Vec3, n: Vec3) -> Tone {
    if n.y > 0.8 {
        Tone::Plain(DUST)
    } else {
        Tone::Beds(SANDSTONE)
    }
}

/// Which bed `p` lies in: they lie all but level here.
pub(super) fn bed(p: Vec3) -> f32 {
    let warp = noise(p * Vec3::new(0.08, 0.16, 0.08));
    0.5 * (2.3 * p.y + 2.4 * warp).sin() + 0.45 * noise(p * Vec3::new(0.12, 0.9, 0.12))
}

/// The yard before the hill, its heaps of spoil, and the blower that sucks rubble from a shaft.
fn yard(s: &mut Site, age: Age) {
    let yard = Yard {
        stone: CUT,
        paved: GIBBERS,
        trodden: DUST,
        bank: BANK,
        bore: bore(),
        head: 6.8,
        hill: [3.0, 0.0],
        far: 60.0,
        walls: [1.6, 0.7, 5.9],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    let x = FRONT_X - 0.2;
    for side in [-1., 1.] {
        s.block(WOOD, [x, side * (HALF_M + 0.2), 0.5, 0.4], 0.2, top + 0.2);
    }
    s.block(WOOD, [x, 0., 0.6, 6.4], top + 0.1, top + 0.55);
    // The white cones of spoil that stand all over the field.
    for (x, z, r) in [(-14., -9., 2.6), (-7., -10.4, 2.0), (2., -9.6, 2.9)] {
        let f = FLOOR_M;
        lathe(
            s.m.round_part(SANDSTONE[3]),
            Vec2::new(x, z),
            &[(r, f - 0.1), (0.3 * r, f + 0.62 * r), (0., f + 0.68 * r)],
            12,
            0.,
        );
        s.m.collide(
            Vec3::new(x, f + 0.25 * r, z),
            Vec3::new(1.2 * r, 0.5 * r, 1.2 * r),
        );
    }
    if age < Age::Museum {
        // A windlass over a trial shaft.
        for side in [-1., 1.] {
            let part = s.m.part(WOOD);
            let z = 9. + 1.1 * side;
            for dx in [-0.6, 0.6] {
                part.prism(Vec3::new(4. + dx, 0.2, z), Vec3::new(4., 1.7, z), 0.07);
            }
        }
        let part = s.m.part(WOOD);
        part.prism(Vec3::new(4., 1.6, 7.6), Vec3::new(4., 1.6, 10.4), 0.13);
        s.block(PIT, [4., 9., 1.0, 1.0], 0.2, 0.36);
        return;
    }
    s.block(TIN, [x - 1.1, 0., 2.4, 8.4], top + 0.6, top + 0.72);
    // The blower: a drum high on a lorry, with its pipe.
    let (x, z) = (-6., 9.4);
    for dx in [-2.3, 1.4, 2.3] {
        for side in [-0.9, 0.9] {
            let at = |out: f32| Vec3::new(x + dx, 0.75, z + side + out);
            s.m.part(PIT).prism(at(-0.14), at(0.14), 0.45);
        }
    }
    s.block(RUST, [x, z, 6.4, 1.7], 0.9, 1.2);
    s.block(PAINT, [x - 2.5, z, 1.5, 2.0], 1.2, 2.7);
    s.block(RUST, [x + 1., z, 2.2, 1.4], 1.2, 2.1);
    let part = s.m.part(RUST);
    for (dx, dz) in [(0., -0.7), (0., 0.7), (2.2, -0.7), (2.2, 0.7)] {
        part.prism(
            Vec3::new(x + dx, 1.2, z + dz),
            Vec3::new(x + 1.1, 4.2, z),
            0.08,
        );
    }
    s.turn(
        RUST,
        [x + 1.1, z],
        &[(0.75, 4.1), (0.75, 5.4), (0.3, 5.7), (0., 5.7)],
    );
    let part = s.m.part(TIN);
    let bend = Vec3::new(x + 5.2, 4.6, z);
    part.prism(Vec3::new(x + 1.4, 4.9, z), bend, 0.22);
    part.prism(bend, Vec3::new(x + 5.6, 0.3, z), 0.22);
    s.m.collide(Vec3::new(x, 1.9, z), Vec3::new(7., 3.4, 2.2));
}

/// The shafts in the roof, each with its ladder, its rope and the day at its head.
fn shafts(s: &mut Site) {
    let roof = UPPER_M + HEIGHT_M;
    for (i, at) in SHAFTS.map(Vec2::from).into_iter().enumerate() {
        // A round of dark rock that hangs a little out of the roof, seen from under it.
        for k in 0..12 {
            let (a, b) = (radial(k, 12), radial(k + 1, 12));
            let ring = |d: Vec2, r: f32, y: f32| point(at + d * r, y);
            let (low, high) = (roof - 0.12, roof + 0.05);
            s.m.part(PIT).add(
                &[
                    ring(a, SHAFT_R, low),
                    ring(b, SHAFT_R, low),
                    ring(b, 0.45, high - 0.1),
                    ring(a, 0.45, high - 0.1),
                ],
                &[[0, 1, 2], [0, 2, 3]],
            );
            s.m.part(LIGHTBULB).add(
                &[
                    ring(a, 0.45, high - 0.1),
                    ring(b, 0.45, high - 0.1),
                    point(at, high - 0.1),
                ],
                &[[0, 1, 2]],
            );
            let part = s.m.part(SANDSTONE[2]);
            part.prism(
                ring(a, SHAFT_R + 0.1, low + 0.02),
                ring(b, SHAFT_R + 0.1, low + 0.02),
                0.12,
            );
        }
        let part = s.m.part(WOOD);
        if i % 2 == 0 {
            for z in [-0.22, 0.22] {
                part.prism(
                    point(at + Vec2::new(0.6, z), UPPER_M),
                    point(at + Vec2::new(0.6, z), roof),
                    0.04,
                );
            }
            for k in 0..11 {
                let y = UPPER_M + 0.3 + 0.37 * k as f32;
                part.prism(
                    point(at + Vec2::new(0.6, -0.22), y),
                    point(at + Vec2::new(0.6, 0.22), y),
                    0.03,
                );
            }
        } else {
            // The bucket on its rope, clear of the way.
            let at = at + Vec2::new(0., 0.4);
            wire(part, point(at, roof), point(at, roof - 1.2), 0.02);
            lathe(
                s.m.part(TIN),
                at,
                &[(0.2, roof - 1.65), (0.26, roof - 1.2)],
                10,
                0.,
            );
        }
    }
}

/// The opal along the walls: thin pale seams with fire in them.
fn seams(s: &mut Site) {
    let mut runs: Vec<(Vec3, Vec3)> = Vec::new();
    for (i, x) in CROSS_X.into_iter().enumerate() {
        let [z0, z1] = REACH_M[i];
        for (a, b) in [(z0 + 1., -3.4), (3.4, z1.min(12.) - 0.6)] {
            for side in [-1., 1.] {
                // The way down opens in the second drive's far wall.
                if i == 1 && side > 0. && a < 0. {
                    continue;
                }
                let at = |z: f32| Vec3::new(x + side * 2.12, UPPER_M + 1.5 + 0.2 * side, z);
                runs.push((at(a), at(b)));
            }
        }
    }
    let h = hollow();
    for (z, y) in [(h.lo.z + 0.08, 2.0), (h.hi.z - 0.08, 2.6)] {
        let at = |x: f32| Vec3::new(x, LOWER_M + y, z);
        runs.push((at(h.lo.x + 2.), at(h.hi.x - 2.)));
    }
    for (a, b) in runs {
        let n = (a.distance(b) / 0.8).ceil() as usize;
        let at = |i: usize| {
            let p = a.lerp(b, i as f32 / n as f32);
            p + Vec3::Y * 0.18 * noise(p * 0.9)
        };
        for i in 0..n {
            // Seams come and go.
            let here = noise(at(i) * 0.35 + 4.1);
            if here < -0.25 {
                continue;
            }
            let fire = here > 0.12;
            let colour = if fire { OPAL[i % 3] } else { POTCH };
            s.m.part(colour)
                .prism(at(i), at(i + 1), if fire { 0.09 } else { 0.06 });
        }
    }
}

/// Picks, buckets and miners at the ends of the drives.
fn miners(s: &mut Site) {
    for (x, z, f) in [
        (84., -24.4, UPPER_M),
        (108.4, -32.4, UPPER_M),
        (150., 1., UPPER_M),
        (155., -29., LOWER_M),
    ] {
        figure(s, SANDSTONE[0], Vec3::new(x, f, z), 1.7);
        s.m.collide(Vec3::new(x, f + 0.9, z), Vec3::new(0.7, 1.8, 0.7));
        let part = s.m.part(WOOD);
        let hand = Vec3::new(x - 0.5, f, z + 0.5);
        part.prism(hand, hand + Vec3::new(-0.2, 0.95, 0.1), 0.03);
        s.taper(
            TIN,
            [x + 0.7, z + 0.7, 0.3, 0.3],
            f - 0.05,
            f + 0.35,
            [0.4, 0.4],
        );
        s.taper(
            SANDSTONE[3],
            [x - 0.9, z - 0.6, 1.3, 1.1],
            f - 0.1,
            f + 0.5,
            [0.3, 0.3],
        );
    }
}

/// The home beside the mine as it was in the twenties.
fn dugout(s: &mut Site) {
    let f = UPPER_M;
    let [live, sleep, _] = home();
    let c = 0.5 * (live.lo + live.hi);
    s.block(RUG, [c.x, c.z, 5., 3.4], f - 0.05, f + 0.05);
    s.block(WOOD, [c.x, c.z, 1.8, 1.0], f + 0.7, f + 0.78);
    for (dx, dz) in [(-0.8, -0.4), (0.8, -0.4), (0.8, 0.4), (-0.8, 0.4)] {
        s.block(WOOD, [c.x + dx, c.z + dz, 0.08, 0.08], f, f + 0.7);
    }
    for dx in [-1.5, 1.5] {
        s.block(PAINT, [c.x + dx, c.z, 0.5, 0.5], f, f + 0.45);
        s.block(PAINT, [c.x + 1.17 * dx, c.z, 0.08, 0.5], f + 0.45, f + 0.95);
    }
    s.m.collide(Vec3::new(c.x, f + 0.45, c.z), Vec3::new(3.8, 0.9, 1.2));
    // A dresser and a stove along the far wall.
    let z = live.hi.z - 0.6;
    s.block(PAINT, [c.x - 3., z, 1.8, 0.6], f - 0.05, f + 1.0);
    s.block(WOOD, [c.x - 3., z + 0.1, 1.8, 0.35], f + 1.0, f + 1.9);
    s.block(PIT, [c.x + 3., z, 1.1, 0.7], f - 0.05, f + 0.9);
    let at = |y: f32| Vec3::new(c.x + 3., y, z + 0.1);
    s.m.part(PIT).prism(at(f + 0.9), at(f + 4.1), 0.09);
    for dx in [-3., 3.] {
        s.m.collide(Vec3::new(c.x + dx, f + 0.9, z), Vec3::new(1.9, 1.9, 0.8));
    }
    let c = 0.5 * (sleep.lo + sleep.hi);
    s.block(WOOD, [c.x + 1.6, c.z + 1.6, 2.1, 1.5], f, f + 0.4);
    s.block(LINEN, [c.x + 1.6, c.z + 1.6, 2.0, 1.4], f + 0.4, f + 0.62);
    s.block(RUG, [c.x + 1.2, c.z + 1.6, 1.3, 1.44], f + 0.5, f + 0.66);
    s.m.collide(
        Vec3::new(c.x + 1.6, f + 0.35, c.z + 1.6),
        Vec3::new(2.2, 0.7, 1.6),
    );
    s.block(WOOD, [c.x - 3.4, c.z + 2., 0.8, 1.6], f - 0.05, f + 1.9);
    s.m.collide(
        Vec3::new(c.x - 3.4, f + 0.95, c.z + 2.),
        Vec3::new(0.9, 1.9, 1.7),
    );
}

/// Candles in the miners' day and bulbs since, with the day in the shafts.
fn lamps(s: &mut Site, age: Age) {
    let tint = if age >= Age::Museum { BULB } else { CANDLE };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let run = bore();
    for x in [32., 48., 64.] {
        lamp(&run, tint, Vec3::new(x, run.floor(x) + 3.5, 0.), 6.);
    }
    let y = UPPER_M + 3.5;
    for x in [78., 96., 121.] {
        lamp(&drive(), tint, Vec3::new(x, y, 0.), 7.);
    }
    for (i, x) in CROSS_X.into_iter().enumerate() {
        let [z0, z1] = REACH_M[i];
        for z in [0.62 * z0, 0.62 * z1] {
            lamp(&crossing(i), tint, Vec3::new(x, y, z), 7.);
        }
    }
    for ([x, z], h) in SHAFTS
        .into_iter()
        .zip([crossing(0), drive(), crossing(2), drive()])
    {
        lamp(&h, DAYLIGHT, Vec3::new(x, UPPER_M + 3.2, z), 5.5);
    }
    let way = winze();
    lamp(
        &way,
        tint,
        Vec3::new(120., way.floor(120.) + 3.5, -28.8),
        6.5,
    );
    for x in [136., 151.] {
        lamp(&hollow(), tint, Vec3::new(x, LOWER_M + 4.6, -29.5), 8.);
    }
    if age >= Age::Museum {
        let [live, sleep, door] = home();
        for (h, reach) in [(live, 8.), (sleep, 7.), (door, 4.)] {
            let c = 0.5 * (h.lo + h.hi);
            lamp(&h, BULB, c.with_y(UPPER_M + 3.2), reach);
        }
    }
    if age >= Age::Museum {
        let [live, ..] = home();
        let c = 0.5 * (live.lo + live.hi);
        // A bulb under a shade, on a cord from the roof.
        let shade = [(0.2, UPPER_M + 3.1), (0.05, UPPER_M + 3.4)];
        lathe(s.m.part(LINEN), c.xz(), &shade, 8, 0.);
        let at = |y: f32| Vec3::new(c.x, UPPER_M + y, c.z);
        wire(s.m.part(PIT), at(3.35), at(4.4), 0.012);
        s.m.part(LIGHTBULB).prism(at(3.0), at(3.12), 0.05);
    }
}

#[cfg(test)]
#[path = "old_timers_tests.rs"]
mod tests;
