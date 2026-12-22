//! The salt mine of Wieliczka by Kraków, entered as its visitors do: down the Daniłowicz Shaft,
//! dug from 1635 to 1640, to the first level 64 m under the town.
//!
//! By the shaft's foot lie an old chamber held up by timber cribs and St Anthony's Chapel, carved
//! from 1690 to 1710. A gallery leads on through the chamber where Copernicus now stands in salt
//! and down long stairs to a balcony over St Kinga's Chapel, 101 m under the ground: 54.5 m long,
//! 17 m wide and 12 m high, begun in 1896, with a floor, an altar, reliefs and chandeliers all of
//! salt. Past its altar the way goes down to the Michałowice Chamber, 36 m high with its timber
//! frames, and to a brine lake.
//!
//! The halls have their published sizes and depths. The way between them is straightened: the
//! mine has 245 km of galleries.
use super::super::beckon::WayIn;
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::{block, lathe};
use super::*;
use crate::geometry::Builder;

pub(super) const ID: &str = "wieliczka-salt-mine";

/// Half the shaft's width: more than life, so that the camera has room behind the fly.
const SHAFT_M: f32 = 4.5;
/// The house over the shaft: its inner plan, walls and eaves, and half the width and the height
/// of its gateway.
const HOUSE_X: [f32; 2] = [-7.0, 15.0];
/// How far the step before its gate stands out, short of the path that passes there.
const STEP_M: f32 = 1.0;
const HOUSE_Z: f32 = 8.0;
const WALL_M: f32 = 0.8;
const EAVES_M: f32 = 9.0;
const GATE_M: f32 = 2.6;
const GATE_TOP_M: f32 = 5.6;
const FLOOR_M: f32 = kit::FLOOR_Y;

/// The first level, the balcony over St Kinga's Chapel, the chapel's floor, that of the
/// Michałowice Chamber and the lake.
const LEVEL_M: f32 = -64.0;
const BALCONY_M: f32 = -95.0;
const CHAPEL_M: f32 = -101.0;
const DEEP_M: f32 = -109.0;
const LAKE_M: f32 = -110.0;

/// St Kinga's Chapel along the way, half its width, and its height.
const CHAPEL_X: [f32; 2] = [124.0, 178.5];
const CHAPEL_HALF_M: f32 = 8.5;
const CHAPEL_HEIGHT_M: f32 = 12.0;

/// The rock: grey-green salt, with paler beds.
const SALT: [Colour; 4] = [[70, 86, 84], [80, 98, 95], [92, 112, 107], [116, 136, 128]];
const TRODDEN: Colour = [82, 85, 80];
/// The chapel's floor, carved as if it were laid in tiles.
const TILES: [Colour; 2] = [[98, 104, 95], [66, 70, 66]];
/// Carved salt, and the clear salt of the chandeliers.
const CARVED: Colour = [176, 178, 166];
const CLEAR: Colour = [206, 212, 204];
/// The crystals in the shade of the others.
const DIM: Colour = [150, 162, 158];
const PLINTH: Colour = [134, 138, 127];
/// Whitewashed cribs, and the bare timber of props, rails and boats.
const LIMED: Colour = [156, 151, 138];
const TIMBER: Colour = [126, 94, 62];
const DARK_TIMBER: Colour = [88, 64, 44];
const PLANKS: Colour = [118, 90, 64];
const SHINGLES: Colour = [84, 72, 62];
const ROOF_TILES: Colour = [142, 72, 54];
const STEEL: Colour = [70, 84, 80];
const FLAGS: Colour = [148, 142, 131];
/// How much brighter the mine's lamps burn than a building's, on rock this dark.
const SHINE: f32 = 2.2;
/// The light of the galleries, whiter than a candle so that the salt keeps its green.
const LAMPLIGHT: Vec3 = Vec3::new(1.0, 0.86, 0.66);
const CANDLES: Vec3 = Vec3::new(1.0, 0.74, 0.44);
const BRINE: Vec3 = Vec3::new(0.30, 0.85, 0.62);

/// How far the mine has grown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 1640: the shaft, and the chamber by its foot.
    Shaft,
    /// 1698: St Anthony's Chapel.
    Anthony,
    /// 1803: the way down to the Michałowice Chamber.
    Chambers,
    /// 1896: St Kinga's Chapel, and boats on the lake.
    Kinga,
    /// 1973: Copernicus.
    Copernicus,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "shaft" => Self::Shaft,
            "anthony" => Self::Anthony,
            "chambers" => Self::Chambers,
            "kinga" => Self::Kinga,
            "copernicus" => Self::Copernicus,
            _ => return None,
        })
    }
}

fn shaft() -> Hall {
    Hall::level(
        [-SHAFT_M, SHAFT_M],
        [-SHAFT_M, SHAFT_M],
        LEVEL_M,
        7.0 - LEVEL_M,
    )
}

/// The inside of the house over the shaft, and the way in through its gate.
fn porch() -> Hall {
    Hall::level(
        [HOUSE_X[0] - STEP_M, HOUSE_X[1] - WALL_M],
        [WALL_M - HOUSE_Z, HOUSE_Z - WALL_M],
        FLOOR_M,
        EAVES_M - FLOOR_M - 0.3,
    )
}

/// The foot of the shaft.
fn landing() -> Hall {
    Hall::level([-9.0, 12.0], [-7.0, 7.0], LEVEL_M, 8.0)
}

/// The old chamber held up by cribs.
fn cribs_chamber() -> Hall {
    Hall::level([-9.0, 11.0], [-31.0, -11.0], LEVEL_M, 12.0)
}

/// St Anthony's Chapel, 19.1 m by 7.6 m and 5.8 m high.
fn anthony() -> Hall {
    Hall::level([-3.8, 3.8], [10.0, 29.1], LEVEL_M, 5.8)
}

fn copernicus() -> Hall {
    Hall::level([38.0, 62.0], [-8.0, 8.0], LEVEL_M, 14.0)
}

/// The long stairs down to the chapel's balcony.
fn stairs() -> Hall {
    Hall {
        fall: (LEVEL_M - BALCONY_M) / 60.0,
        ..Hall::level([60.0, 120.0], [-3.0, 3.0], LEVEL_M, 6.0)
    }
}

fn chapel() -> Hall {
    Hall::level(
        CHAPEL_X,
        [-CHAPEL_HALF_M, CHAPEL_HALF_M],
        CHAPEL_M,
        CHAPEL_HEIGHT_M,
    )
}

/// The way out beside the altar.
fn sacristy() -> Hall {
    Hall {
        fall: (CHAPEL_M - DEEP_M) / 20.0,
        ..Hall::level([177.0, 197.0], [3.6, 7.6], CHAPEL_M, 5.0)
    }
}

/// The Michałowice Chamber, 28 m by 18 m and 36 m high.
fn michalowice() -> Hall {
    Hall::level([195.0, 223.0], [-5.0, 13.0], DEEP_M, 36.0)
}

/// The lake, so still that it shows the roof.
fn lake() -> Hall {
    Hall {
        roof: Roof::Mirrored,
        ..Hall::level([248.0, 286.0], [-7.0, 15.0], LAKE_M, 10.0)
    }
}

fn mine(age: Age) -> Mine {
    let mut halls = vec![
        shaft(),
        landing(),
        Hall::level([-2.5, 2.5], [-12.0, -6.0], LEVEL_M, 5.0),
        cribs_chamber(),
    ];
    if age >= Age::Anthony {
        halls.push(Hall::level([-1.8, 1.8], [6.0, 11.0], LEVEL_M, 4.0));
        halls.push(anthony());
    }
    if age >= Age::Chambers {
        halls.extend([
            Hall::level([11.0, 40.0], [-2.5, 2.5], LEVEL_M, 5.0),
            copernicus(),
            stairs(),
            Hall::level(
                [118.0, 126.0],
                [-CHAPEL_HALF_M, CHAPEL_HALF_M],
                BALCONY_M,
                6.0,
            ),
            chapel(),
            sacristy(),
            michalowice(),
        ]);
    }
    if age >= Age::Kinga {
        halls.push(Hall::level([221.0, 250.0], [2.0, 7.0], DEEP_M, 5.0));
        halls.push(lake());
    }
    Mine {
        halls,
        porch: porch(),
        sky: 0.4,
    }
}

/// Where the shaft opens in the ground, under its house.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, -3.0, 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(-SHAFT_M - 0.4), at(SHAFT_M + 0.4)],
        half_width_m: SHAFT_M + 0.4,
        height_m: 6.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    house(s, age);
    if !s.full() {
        return Some(());
    }
    s.m.ways_in.push(WayIn {
        at: Vec2::new(HOUSE_X[0], 0.0),
        inward: Vec2::X,
        y: [FLOOR_M, GATE_TOP_M],
    });
    s.m.dusk = Some(Dusk {
        mouth: Vec3::ZERO,
        inward: Vec3::NEG_Y,
        fade_m: 9.0,
    });
    let mine = mine(age);
    let paint = Paint {
        tone: |p, n| tone(age, p, n),
        bed,
        ends: [-0.25, 0.28, 0.66],
        water: Some(LAKE_M),
    };
    mine.carve(&mut s.m, -10.0, &paint);
    mine.collide(&mut s.m);
    shaft_timbers(s);
    old_chamber(s);
    if age >= Age::Anthony {
        anthony_chapel(s);
    }
    if age >= Age::Chambers {
        flight(s, &stairs(), 150);
        flight(s, &sacristy(), 40);
        balcony(s);
        great_frames(s);
    }
    if age >= Age::Kinga {
        kinga_chapel(s);
        boats(s);
    }
    if age >= Age::Copernicus {
        astronomer(s);
    }
    lamps(s, age);
    Some(())
}

/// The rock's look at `p`, facing `n`, or its picture's in the lake.
fn tone(age: Age, p: Vec3, n: Vec3) -> Tone {
    if p.y < LAKE_M - 0.01 && p.x > lake().lo.x {
        let dim = |v: u8, share: f32| (f32::from(v) * share) as u8;
        return Tone::Beds(SALT.map(|[r, g, b]| [dim(r, 0.36), dim(g, 0.60), dim(b, 0.54)]));
    }
    if n.y > 0.8 {
        let hall = chapel();
        if age >= Age::Kinga && p.x > hall.lo.x && p.x < hall.hi.x && p.y < CHAPEL_M + 0.5 {
            let square = (0.5 * p.x).floor() + (0.5 * p.z).floor();
            return Tone::Plain(TILES[square.rem_euclid(2.0) as usize]);
        }
        return Tone::Plain(TRODDEN);
    }
    Tone::Beds(SALT)
}

/// Which of the thick folded beds of green salt `p` lies in.
fn bed(mut p: Vec3) -> f32 {
    if p.x > lake().lo.x {
        p.y = LAKE_M + (p.y - LAKE_M).abs();
    }
    let bend = 2.2 * noise(p * Vec3::new(0.06, 0.08, 0.06));
    noise(Vec3::new(p.x * 0.03, p.y * 0.4 + 0.7 * bend, p.z * 0.03))
}

/// The house over the shaft: a boarded shed under shingles, and from the 1890s brick under a
/// steel headframe.
fn house(s: &mut Site, age: Age) {
    let brick = age >= Age::Kinga;
    let [x0, x1] = HOUSE_X;
    let middle = 0.5 * (x0 + x1);
    let long = x1 - x0;
    let (colour, finish) = if brick {
        (BRICK, Finish::Brick)
    } else {
        (PLANKS, Finish::Timber)
    };
    let roof = if brick { ROOF_TILES } else { SHINGLES };
    if s.near() {
        s.with_finish(finish, |s| {
            let gate = [[-GATE_M, GATE_M, GATE_TOP_M]];
            let y = [-1.0, EAVES_M];
            let ends = [[x0, x0 + WALL_M], [x1 - WALL_M, x1]];
            for (i, across) in ends.into_iter().enumerate() {
                let openings: &[[f32; 3]] = if i == 0 { &gate } else { &[] };
                kit::wall(
                    &mut s.m,
                    colour,
                    false,
                    [-HOUSE_Z, HOUSE_Z],
                    across,
                    y,
                    openings,
                );
            }
            for side in [-1.0, 1.0] {
                let (a, b) = (side * HOUSE_Z, side * (HOUSE_Z - WALL_M));
                let along = [x0 + WALL_M, x1 - WALL_M];
                kit::wall(&mut s.m, colour, true, along, [a.min(b), a.max(b)], y, &[]);
            }
        });
    } else {
        s.block(colour, [middle, 0., long, 2. * HOUSE_Z], -1., EAVES_M);
    }
    s.taper(
        roof,
        [middle, 0., long + 1.4, 2. * HOUSE_Z + 1.4],
        EAVES_M - 0.3,
        EAVES_M + if brick { 3.6 } else { 7.0 },
        if brick { [0.55, 0.45] } else { [0.6, 0.08] },
    );
    if s.near() {
        windows(s, brick);
        shaft_head(s);
    }
    if brick {
        headframe(s);
    }
}

/// Windows down both long sides, and boards or brick piers between them.
fn windows(s: &mut Site, brick: bool) {
    let [x0, x1] = HOUSE_X;
    for side in [-1., 1.] {
        for i in 0..4 {
            let x = x0 + 3.2 + 5.2 * i as f32;
            let z = side * (HOUSE_Z + 0.02);
            if brick {
                s.block(GLASS, [x, z, 1.5, 0.12], 2.6, 6.4);
                s.block(FLAGS, [x, z, 2.0, 0.3], 2.2, 2.6);
                s.block(FLAGS, [x, z, 2.0, 0.3], 6.4, 6.9);
            } else {
                s.block(DARK_TIMBER, [x, z, 0.35, 0.3], -1., EAVES_M - 0.3);
            }
        }
    }
    let gate = if brick { FLAGS } else { DARK_TIMBER };
    let x = x0 - 0.1;
    for side in [-1., 1.] {
        s.block(gate, [x, side * (GATE_M + 0.25), 0.5, 0.5], -1., GATE_TOP_M);
    }
    let lintel = [x, 0., 0.5, 2. * GATE_M + 1.6];
    s.block(gate, lintel, GATE_TOP_M, GATE_TOP_M + 0.6);
    debug_assert!(x1 > SHAFT_M + WALL_M);
}

/// The floor round the shaft's mouth, and the step before the gate.
fn shaft_head(s: &mut Site) {
    let [x0, x1] = HOUSE_X;
    let mut slab = |x: [f32; 2], z: [f32; 2]| {
        let lo = Vec3::new(x[0], -1., z[0]);
        kit::solid_box(&mut s.m, FLAGS, lo, Vec3::new(x[1], FLOOR_M, z[1]));
    };
    slab([x0 - STEP_M, -SHAFT_M], [-HOUSE_Z + 0.2, HOUSE_Z - 0.2]);
    slab([SHAFT_M, x1 - 0.2], [-HOUSE_Z + 0.2, HOUSE_Z - 0.2]);
    slab([-SHAFT_M, SHAFT_M], [-HOUSE_Z + 0.2, -SHAFT_M]);
    slab([-SHAFT_M, SHAFT_M], [SHAFT_M, HOUSE_Z - 0.2]);
}

/// The steel frame over the house that carries the winding wheels, 24 m high.
fn headframe(s: &mut Site) {
    let top = 22.;
    let leg = |sx: f32, sz: f32, y: f32| {
        let t = (y - EAVES_M) / (top - EAVES_M);
        Vec3::new(sx * (3.4 - 1.2 * t), y, sz * (3.4 - 1.2 * t))
    };
    let foot = EAVES_M + 1.;
    for (sx, sz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        s.rod(STEEL, leg(sx, sz, foot), leg(sx, sz, top), 0.2);
    }
    if s.near() {
        for i in 0..4 {
            let (y0, y1) = (foot + 3. * i as f32, foot + 3. * (i + 1) as f32);
            for (a, b) in [
                ((-1., -1.), (1., -1.)),
                ((1., -1.), (1., 1.)),
                ((1., 1.), (-1., 1.)),
                ((-1., 1.), (-1., -1.)),
            ] {
                s.rod(STEEL, leg(a.0, a.1, y1), leg(b.0, b.1, y1), 0.1);
                s.rod(STEEL, leg(a.0, a.1, y0), leg(b.0, b.1, y1), 0.08);
            }
        }
        // The backstays toward the winding house.
        for side in [-1., 1.] {
            let from = Vec3::new(2.2, top, side * 2.2);
            s.rod(STEEL, from, Vec3::new(9.4, EAVES_M, side * 5.), 0.2);
        }
    }
    for side in [-1., 1.] {
        wheel(s, Vec3::new(0., top + 1.5, side * 1.1));
    }
    s.block(STEEL, [0., 0., 5.6, 5.6], top - 0.1, top + 0.25);
}

/// A winding wheel in the plane of `x` and `y`.
fn wheel(s: &mut Site, at: Vec3) {
    let n = s.steps(16, 8, 6);
    let rim = |i: usize| {
        let d = radial(i, n) * 1.35;
        at + Vec3::new(d.x, d.y, 0.)
    };
    for i in 0..n {
        s.rod(STEEL, rim(i), rim(i + 1), 0.09);
        if i % 2 == 0 {
            s.rod(STEEL, at, rim(i), 0.05);
        }
    }
}

/// The shaft's timber lining: a frame every 4 m, corner posts, and the guides of the cage.
fn shaft_timbers(s: &mut Site) {
    let (z, head) = (SHAFT_M - 0.12, 0.4);
    let foot = LEVEL_M + 8.;
    let part = s.m.part(TIMBER);
    let mut beam = |a: Vec3, b: Vec3, r: f32| {
        block(part, a.min(b) - Vec3::splat(r), a.max(b) + Vec3::splat(r));
    };
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)];
    for (i, a) in corners.into_iter().enumerate() {
        let b = corners[(i + 1) % 4];
        let at = |c: (f32, f32), y: f32| Vec3::new(c.0 * z, y, c.1 * z);
        beam(at(a, foot), at(a, head), 0.16);
        for k in 0..15 {
            let y = -1.2 - 4. * k as f32;
            if y > foot {
                beam(at(a, y), at(b, y), 0.14);
            }
        }
    }
    for side in [-1., 1.] {
        let at = |y: f32| Vec3::new(0., y, side * z);
        beam(at(foot), at(head), 0.1);
    }
}

/// A crib: logs stacked crosswise from `foot` to `head`, `half` wide each way.
fn crib(s: &mut Site, colour: Colour, at: Vec2, half: f32, [foot, head]: [f32; 2]) {
    let log = (0.16 * half + 0.16).min(0.5);
    let n = ((head - foot) / log).ceil() as usize;
    let part = s.m.part(colour);
    for i in 0..n {
        let y = foot + log * i as f32;
        for side in [-1., 1.] {
            let off = side * (half - 0.5 * log);
            let (c, l) = if i % 2 == 0 {
                (Vec2::new(0., off), Vec2::new(half, 0.46 * log))
            } else {
                (Vec2::new(off, 0.), Vec2::new(0.46 * log, half))
            };
            let c = at + c;
            block(part, point(c - l, y), point(c + l, y + log));
        }
    }
    s.m.collide(
        point(at, 0.5 * (foot + head)),
        Vec3::new(2. * half, head - foot, 2. * half),
    );
}

/// The old chamber: its cribs, a horse whim and rounds of salt ready for the shaft.
fn old_chamber(s: &mut Site) {
    let hall = cribs_chamber();
    let y = [LEVEL_M - 0.1, hall.hi.y + 0.3];
    for x in [-6.6, 8.6] {
        for z in [-28.6, -13.4] {
            crib(s, DARK_TIMBER, Vec2::new(x, z), 1.5, y);
        }
    }
    let whim = Vec2::new(1., -21.);
    let part = s.m.part(TIMBER);
    let axle = |y: f32| point(whim, y);
    part.prism(axle(LEVEL_M - 0.1), axle(hall.hi.y + 0.2), 0.28);
    lathe(
        part,
        whim,
        &[(1.7, LEVEL_M + 5.), (1.7, LEVEL_M + 6.6)],
        16,
        0.,
    );
    for i in 0..4 {
        let arm = radial(i, 4) * 4.4;
        part.prism(axle(LEVEL_M + 1.7), point(whim + arm, LEVEL_M + 1.7), 0.12);
        part.prism(
            axle(LEVEL_M + 4.9),
            point(whim + 0.85 * arm, LEVEL_M + 1.8),
            0.09,
        );
    }
    s.m.collide(axle(LEVEL_M + 6.), Vec3::new(2.6, 12., 2.6));
    let part = s.m.part(SALT[3]);
    for i in 0..5 {
        let x = -7.6 + 1.25 * i as f32;
        let at = |z: f32| Vec3::new(x, LEVEL_M + 0.5, z);
        part.prism(at(-24.), at(-22.4), 0.5);
        if i < 4 {
            let up = Vec3::new(0.62, 0.85, 0.);
            part.prism(at(-24.) + up, at(-22.4) + up, 0.5);
        }
    }
    s.m.collide(
        Vec3::new(-5.1, LEVEL_M + 0.9, -23.2),
        Vec3::new(6., 1.8, 1.6),
    );
}

/// A robed figure of salt `tall` metres high, its foot at `at`.
fn figure(s: &mut Site, colour: Colour, at: Vec3, tall: f32) {
    let y = |t: f32| at.y + t * tall;
    lathe(
        s.m.round_part(colour),
        at.xz(),
        &[
            (0.17 * tall, y(0.)),
            (0.11 * tall, y(0.4)),
            (0.10 * tall, y(0.58)),
            (0.135 * tall, y(0.76)),
            (0.10 * tall, y(0.815)),
            (0.035 * tall, y(0.835)),
            (0.062 * tall, y(0.885)),
            (0.062 * tall, y(0.95)),
            (0., y(1.)),
        ],
        9,
        0.,
    );
}

/// St Anthony's Chapel: its altar at the far end, twisted columns, and saints worn round by the
/// damp air of the shaft.
fn anthony_chapel(s: &mut Site) {
    let hall = anthony();
    let f = LEVEL_M;
    let z = hall.hi.z;
    s.block(PLINTH, [0., z - 1.8, 5.6, 3.4], f - 0.2, f + 0.35);
    s.block(CARVED, [0., z - 1.0, 2.6, 1.2], f + 0.35, f + 1.4);
    for side in [-1., 1.] {
        for (x, z) in [(1.75, z - 0.7), (3.3, z - 8.5)] {
            let c = Vec2::new(side * x, z);
            let part = s.m.round_part(CARVED);
            // A twisted column: rings that swing round its axis as they climb.
            for i in 0..12 {
                let t = i as f32 * 1.1;
                let swing = c + Vec2::from_angle(side * t) * 0.07;
                let y = f + 0.35 * (i as f32 + 1.);
                lathe(part, swing, &[(0.22, y - 0.03), (0.22, y + 0.36)], 10, 0.);
            }
            for (r, y) in [(0.38, [f - 0.1, f + 0.4]), (0.36, [f + 4.5, f + 4.9])] {
                lathe(part, c, &[(r, y[0]), (r, y[1])], 10, 0.);
            }
        }
        figure(s, CARVED, Vec3::new(side * 2.7, f + 0.35, z - 2.6), 1.7);
        figure(s, CARVED, Vec3::new(side * 3.1, f, hall.lo.z + 2.2), 1.8);
    }
    s.block(CARVED, [0., z - 0.7, 4.6, 0.6], f + 4.6, f + 5.0);
    figure(s, CARVED, Vec3::new(0., f + 1.4, z - 0.8), 2.4);
    let part = s.m.part(DARK_TIMBER);
    for row in 0..4 {
        for side in [-1., 1.] {
            let at = Vec3::new(side * 2., f + 0.22, 15.4 + 1.7 * row as f32);
            block(
                part,
                at - Vec3::new(1.1, 0.4, 0.2),
                at + Vec3::new(1.1, 0.24, 0.2),
            );
        }
    }
}

/// Timber treads down a sloping way.
fn flight(s: &mut Site, way: &Hall, n: usize) {
    let part = s.m.part(DARK_TIMBER);
    let run = (way.hi.x - way.lo.x) / n as f32;
    for i in 0..n {
        let x0 = way.lo.x + run * i as f32;
        block(
            part,
            Vec3::new(x0, way.floor(x0) - 1., way.lo.z - 0.3),
            Vec3::new(x0 + run, way.floor(x0 + run) + 0.1, way.hi.z + 0.3),
        );
    }
}

/// The balcony's rail over the chapel, and the stairs down from both its ends.
fn balcony(s: &mut Site) {
    let x = 125.6;
    s.block(CARVED, [x, 0., 0.3, 11.4], BALCONY_M - 0.2, BALCONY_M + 0.9);
    for side in [-1., 1.] {
        for i in 0..18 {
            let step = [126.2 + 0.55 * i as f32, side * 7.35, 0.55, 3.2];
            let head = BALCONY_M - (i + 1) as f32 * (BALCONY_M - CHAPEL_M) / 18.;
            s.block(PLINTH, step, CHAPEL_M - 0.2, head);
        }
    }
}

/// The timber frames that hold up the Michałowice Chamber, whitewashed so that they show in the
/// dark, and its chandelier.
fn great_frames(s: &mut Site) {
    let hall = michalowice();
    let y = [DEEP_M - 0.1, hall.hi.y + 0.3];
    for (x, z) in [(198.2, 9.8), (219.8, 9.8), (198.2, -1.8), (219.8, -1.8)] {
        crib(s, LIMED, Vec2::new(x, z), 2.1, y);
    }
    // Galleries and struts between the cribs.
    let part = s.m.part(LIMED);
    for k in 0..3 {
        let y = DEEP_M + 11. + 8. * k as f32;
        for z in [-1.8, 9.8] {
            part.prism(Vec3::new(200., y, z), Vec3::new(218., y, z), 0.24);
            for side in [-1., 1.] {
                let foot = Vec3::new(209. + side * 8.8, y - 6., z);
                part.prism(foot, Vec3::new(209. + side * 2.4, y - 0.1, z), 0.2);
            }
        }
        for x in [198.2, 219.8] {
            part.prism(Vec3::new(x, y, 0.2), Vec3::new(x, y, 7.8), 0.24);
        }
    }
    chandelier(s, Vec3::new(209., hall.hi.y, 4.), 12., 2.6);
}

/// A chandelier of salt crystals on a rope `drop` metres long from the roof at `top`, `r` wide:
/// three rings of drops, narrower downward.
fn chandelier(s: &mut Site, top: Vec3, drop: f32, r: f32) {
    let hub = top - Vec3::Y * drop;
    s.m.part(DARK_TIMBER).prism(top + Vec3::Y * 0.4, hub, 0.05);
    let part = s.m.round_part(CLEAR);
    lathe(
        part,
        hub.xz(),
        &[
            (0., hub.y - 0.75 * r),
            (0.16 * r, hub.y - 0.6 * r),
            (0.07 * r, hub.y - 0.2 * r),
            (0.18 * r, hub.y),
            (0., hub.y + 0.25 * r),
        ],
        10,
        0.,
    );
    for (ring, (wide, down)) in [(1.0, 0.0), (0.68, 0.28), (0.38, 0.5)]
        .into_iter()
        .enumerate()
    {
        let n = 16 - 4 * ring;
        for i in 0..n {
            let out = radial(i, n) * wide * r;
            let at = hub + Vec3::new(out.x, -down * r, out.y);
            crystal(s.m.part(if i % 2 == 0 { CLEAR } else { DIM }), at, 0.17 * r);
            let part = s.m.part(DIM);
            let next = radial(i + 1, n) * wide * r;
            let near = hub + Vec3::new(next.x, -down * r, next.y);
            wire(part, at, near, 0.022 * r);
            if i % 4 == 0 {
                wire(part, hub - Vec3::Y * down * r, at, 0.022 * r);
            }
        }
    }
}

/// A cut crystal of salt round `at`, `half` its height.
fn crystal(b: &mut Builder, at: Vec3, half: f32) {
    let ends = [Vec3::NEG_Y, Vec3::Y].map(|d| at + d * half);
    let ring = |k: usize| {
        let d = radial(k, 4) * 0.42 * half;
        at + Vec3::new(d.x, 0.2 * half, d.y)
    };
    for k in 0..4 {
        let (a, c) = (ring(k), ring(k + 1));
        b.add(&[ends[0], a, c], &[[0, 1, 2]]);
        b.add(&[ends[1], c, a], &[[0, 1, 2]]);
    }
}

/// St Kinga's Chapel: the altar with its saints, the pulpit, the reliefs down the walls and the
/// five chandeliers.
fn kinga_chapel(s: &mut Site) {
    let f = CHAPEL_M;
    let end = CHAPEL_X[1];
    // The chancel's steps, rail and high altar, clear of the way out beside it.
    let off = -1.6;
    s.block(PLINTH, [end - 5., off, 10., 9.4], f - 0.2, f + 0.3);
    s.block(PLINTH, [end - 3.6, off, 7.2, 8.2], f + 0.3, f + 0.6);
    for side in [-1., 1.] {
        s.block(
            CARVED,
            [end - 9.4, off + side * 3.2, 0.3, 2.8],
            f + 0.3,
            f + 1.2,
        );
    }
    s.block(CARVED, [end - 3.4, off, 1.2, 3.2], f + 0.6, f + 1.6);
    s.block(PLINTH, [end - 0.4, off, 1.2, 7.4], f + 0.6, f + 2.4);
    for i in [-1., 1.] {
        for z in [1.35, 3.4] {
            let at = Vec2::new(end - 0.7, off + i * z);
            let column = [(0.24, f + 2.4), (0.19, f + 6.6), (0.34, f + 7.)];
            lathe(s.m.round_part(CARVED), at, &column, 12, 0.);
        }
        figure(s, CLEAR, Vec3::new(end - 0.8, f + 2.4, off + i * 2.4), 2.5);
    }
    s.block(CARVED, [end - 0.5, off, 1.1, 7.8], f + 7., f + 7.6);
    figure(s, CLEAR, Vec3::new(end - 0.9, f + 2.4, off), 3.2);
    s.turn(
        CARVED,
        [end - 13., -CHAPEL_HALF_M + 1.3],
        &[
            (0.5, f - 0.1),
            (0.3, f + 0.5),
            (0.35, f + 1.4),
            (1., f + 2.),
            (1.05, f + 3.),
        ],
    );
    for side in [-1., 1.] {
        for i in 0..4 {
            // The way in to the chancel's stairs takes the first length of the wall.
            let x = 141.5 + 7.6 * i as f32;
            if x < end - 14. || side > 0. {
                relief(s, x.min(end - 11.5), side, i);
            }
        }
    }
    for i in 0..5 {
        let at = Vec3::new(132. + 9. * i as f32, f + CHAPEL_HEIGHT_M, 0.);
        chandelier(s, at, 3.6, if i == 2 { 1.7 } else { 1.35 });
    }
}

/// A relief on the chapel's wall: a frame with figures in it, the third on the left the Last
/// Supper with its table.
fn relief(s: &mut Site, x: f32, side: f32, i: usize) {
    let f = CHAPEL_M + 1.7;
    let wall = side * CHAPEL_HALF_M;
    let (half, tall) = (2.5, 2.7);
    let z = wall - side * 0.1;
    s.block(PLINTH, [x, z, 2. * half, 0.3], f, f + tall);
    for up in [-1., 1.] {
        s.block(
            CARVED,
            [x + up * half, z, 0.3, 0.6],
            f - 0.15,
            f + tall + 0.15,
        );
        let y = if up > 0. { f + tall } else { f - 0.15 };
        s.block(CARVED, [x, z, 2. * half, 0.6], y, y + 0.2);
    }
    let supper = side < 0. && i == 2;
    let n = if supper { 13 } else { 3 + i };
    let gap = 2. * (half - 0.4) / n as f32;
    for k in 0..n {
        let at = x + gap * (k as f32 - 0.5 * (n - 1) as f32);
        let tall = if supper {
            1.35
        } else {
            1.7 + 0.25 * ((k * 5 + i) % 3) as f32
        };
        let foot = if supper { f + 0.75 } else { f + 0.05 };
        figure(s, CARVED, Vec3::new(at, foot, wall - side * 0.32), tall);
    }
    if supper {
        s.block(CARVED, [x, wall - side * 0.55, 4.4, 0.35], f + 0.6, f + 1.1);
    }
}

/// The ferry on the lake, and its landing.
fn boats(s: &mut Site) {
    let y = LAKE_M;
    s.block(TIMBER, [249.6, 4.5, 3.2, 5.], y - 0.4, DEEP_M + 0.05);
    for (x, z) in [(256., 8.6), (268., -2.8)] {
        s.block(DARK_TIMBER, [x, z, 5.4, 1.9], y - 0.3, y + 0.35);
        for side in [-1., 1.] {
            s.block(TIMBER, [x, z + side * 0.95, 5.8, 0.16], y - 0.2, y + 0.75);
            s.block(TIMBER, [x + side * 2.8, z, 0.16, 1.9], y - 0.2, y + 0.75);
        }
    }
    // A salt statue at the lake's end.
    s.block(PLINTH, [283.6, 4., 2., 2.], y - 0.4, y + 1.2);
    figure(s, CLEAR, Vec3::new(283.6, y + 1.2, 4.), 3.2);
}

/// Copernicus with his globe, carved in salt for the 500th year since his birth.
fn astronomer(s: &mut Site) {
    let at = Vec3::new(50., LEVEL_M, -5.);
    s.block(PLINTH, [at.x, at.z, 3.6, 2.6], at.y - 0.2, at.y + 1.3);
    let feet = at + Vec3::new(-0.5, 1.3, 0.);
    figure(s, CLEAR, feet, 4.2);
    // He rests one hand on a globe on its stand, and holds a book to his chest.
    let globe = at + Vec3::new(1.05, 3.5, 0.3);
    let part = s.m.part(CLEAR);
    for (side, elbow, hand) in [
        (
            1.,
            Vec3::new(0.95, 2.3, 0.35),
            globe - feet + Vec3::Y * 0.52,
        ),
        (
            -1.,
            Vec3::new(-0.75, 2.1, 0.45),
            Vec3::new(-0.05, 2.45, 0.75),
        ),
    ] {
        let shoulder = feet + Vec3::new(side * 0.45, 3.1, 0.05);
        part.prism(shoulder, feet + elbow, 0.2);
        part.prism(feet + elbow, feet + hand, 0.15);
    }
    let book = feet + Vec3::new(0., 2.6, 0.8);
    let half = Vec3::new(0.32, 0.4, 0.1);
    block(part, book - half, book + half);
    let stand = [
        (0.42, at.y + 1.2),
        (0.14, at.y + 1.5),
        (0.12, at.y + 2.8),
        (0.3, at.y + 2.95),
        (0., at.y + 3.05),
    ];
    lathe(s.m.round_part(CLEAR), globe.xz(), &stand, 12, 0.);
    lathe(
        s.m.round_part(CLEAR),
        globe.xz(),
        &[
            (0., globe.y - 0.5),
            (0.36, globe.y - 0.36),
            (0.5, globe.y),
            (0.36, globe.y + 0.36),
            (0., globe.y + 0.5),
        ],
        14,
        0.,
    );
}

/// The mine's lamps: warm throughout, brightest at the chandeliers, and green over the brine.
fn lamps(s: &mut Site, age: Age) {
    let mut hall = |h: Hall, tint: Vec3, at: Vec3, reach: f32| {
        let low = if h.roof == Roof::Mirrored {
            2. * h.lo.y - h.hi.y
        } else {
            h.floor(h.hi.x).min(h.lo.y)
        };
        let room = [h.lo.with_y(low) - 0.4, h.hi + 0.4];
        s.m.light_in(tint * SHINE, at, reach, room);
    };
    let lit = |h: &Hall, y: f32| (0.5 * (h.lo + h.hi)).with_y(h.lo.y + y);
    for i in 0..4 {
        let at = Vec3::new(3.6, -8. - 15. * i as f32, 3.6);
        hall(shaft(), LAMPLIGHT, at, 7.);
    }
    hall(landing(), LAMPLIGHT, Vec3::new(-6., LEVEL_M + 6.4, 0.), 7.);
    hall(landing(), LAMPLIGHT, Vec3::new(9., LEVEL_M + 6.4, 0.), 7.);
    let link = Hall::level([-2.5, 2.5], [-12., -6.], LEVEL_M, 5.);
    hall(link, LAMPLIGHT, lit(&link, 4.2), 3.);
    let old = cribs_chamber();
    hall(old, LAMPLIGHT, Vec3::new(-3., LEVEL_M + 7., -16.), 9.);
    hall(old, LAMPLIGHT, Vec3::new(5., LEVEL_M + 7., -26.), 9.);
    if age >= Age::Anthony {
        let door = Hall::level([-1.8, 1.8], [6., 11.], LEVEL_M, 4.);
        hall(door, LAMPLIGHT, lit(&door, 3.4), 2.5);
        for z in [15., 24.] {
            let at = Vec3::new(0., LEVEL_M + 4.6, z);
            hall(anthony(), CANDLES, at, 5.);
        }
    }
    if age < Age::Chambers {
        return;
    }
    let gallery = Hall::level([11., 40.], [-2.5, 2.5], LEVEL_M, 5.);
    for x in [19., 32.] {
        hall(gallery, LAMPLIGHT, Vec3::new(x, LEVEL_M + 4.2, 0.), 5.);
    }
    for (x, z) in [(44., 5.), (56., 4.)] {
        hall(copernicus(), LAMPLIGHT, Vec3::new(x, LEVEL_M + 8., z), 9.);
    }
    let down = stairs();
    for i in 0..5 {
        let x = 66. + 12. * i as f32;
        let mut length = down;
        length.lo = Vec3::new(x - 9., down.floor(x - 9.), down.lo.z);
        length.hi = Vec3::new(x + 9., length.lo.y + 6., down.hi.z);
        hall(length, LAMPLIGHT, Vec3::new(x, down.floor(x) + 5., 0.), 5.);
    }
    let gallery = Hall::level([118., 126.], [-8.5, 8.5], BALCONY_M, 6.);
    hall(gallery, LAMPLIGHT, lit(&gallery, 4.6), 6.);
    let f = CHAPEL_M;
    if age >= Age::Kinga {
        for i in 0..5 {
            let at = Vec3::new(132. + 9. * i as f32, f + 7.2, 0.);
            hall(chapel(), CANDLES, at, 8.);
        }
        let altar = Vec3::new(CHAPEL_X[1] - 4., f + 4.6, -1.6);
        hall(chapel(), CANDLES, altar, 4.);
    } else {
        for x in [136., 154., 170.] {
            hall(chapel(), LAMPLIGHT, Vec3::new(x, f + 7., 0.), 9.);
        }
    }
    let way = sacristy();
    hall(
        way,
        LAMPLIGHT,
        Vec3::new(187., way.floor(187.) + 4., 5.6),
        6.,
    );
    let deep = michalowice();
    let hub = Vec3::new(209., deep.hi.y - 14.5, 4.);
    hall(deep, CANDLES, hub, 13.);
    for (x, z) in [(202.5, 0.), (215.5, 8.)] {
        hall(deep, LAMPLIGHT, Vec3::new(x, DEEP_M + 9., z), 10.);
    }
    if age >= Age::Kinga {
        let last = Hall::level([221., 250.], [2., 7.], DEEP_M, 5.);
        hall(last, LAMPLIGHT, Vec3::new(236., DEEP_M + 4.2, 4.5), 7.);
        for (x, z) in [(256., 0.), (276., 8.)] {
            for (up, tint) in [(6., LAMPLIGHT), (-6., BRINE)] {
                hall(lake(), tint, Vec3::new(x, LAKE_M + up, z), 9.);
            }
        }
    }
}

#[cfg(test)]
#[path = "wieliczka_tests.rs"]
mod tests;
