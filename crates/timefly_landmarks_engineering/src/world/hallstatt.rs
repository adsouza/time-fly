//! The salt mine over Hallstatt in Upper Austria, the oldest one still worked, entered by a level
//! gallery at 928 m in the high valley over the lake.
//!
//! In the early Iron Age its miners followed the salt into the mountain by level adits and hewed
//! halls up to 170 m long, 27 m wide and 20 m high, cutting the salt out in great hearts. The
//! Christina Gallery was begun in 1719: from its chambers the miners went down to deeper levels on
//! timber slides, the longest 65 m, to chambers flooded to leach the salt. Visitors have come since
//! 1926, and since 2015 see the staircase that Bronze Age miners left, over 8 m long.
//!
//! Local `+x` points along the gallery, into the mountain. The mine has 12 levels and 24 km of
//! galleries, of which one way down is drawn.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::super::parts::block;
use super::mining::{
    FRONT_X, START_X, Yard, arch, crystal, flight, hang, in_water, porch, rails, shut,
};
use super::*;

pub(super) const ID: &str = "hallstatt-salt-mine";

const HALF_M: f32 = 2.5;
const HEIGHT_M: f32 = 4.8;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The mapped railways of the mine near its mouth, as [`super::super::replaces_track`] knows them:
/// two lines under the mountain, which the map gives no depth, and the sidings where the yard is.
pub(super) const TRACKS: [[[i32; 2]; 2]; 7] = [
    [[1363132, 4756493], [1363742, 4756345]],
    [[1363143, 4756466], [1363539, 4756371]],
    [[1363539, 4756371], [1363554, 4756359]],
    [[1363554, 4756359], [1363557, 4756352]],
    [[1363556, 4756341], [1363574, 4756336]],
    [[1363557, 4756352], [1363574, 4756336]],
    [[1363574, 4756336], [1363594, 4756322]],
];
/// Where the first adit reaches its hall, and the hall's end.
const ADIT_X: f32 = 90.0;
const HEARTS_X: f32 = 260.0;
/// The chamber at the gallery's end, the landing between the slides, the lake and the chamber
/// of the staircase.
const STORE_X: [f32; 2] = [150.0, 168.0];
const LANDING_X: [f32; 2] = [199.0, 217.0];
const LAKE_X: [f32; 2] = [269.0, 329.0];
const STAIR_X: [f32; 2] = [341.0, 367.0];
/// The floors of the landing and by the lake, and the brine's level.
const LANDING_M: f32 = -22.0;
const DEEP_M: f32 = -60.0;
const BRINE_M: f32 = DEEP_M - 1.0;

/// Red and grey clay full of salt, with veins of clear salt.
const SALT: [Colour; 4] = [
    [92, 72, 68],
    [128, 94, 84],
    [164, 126, 112],
    [204, 184, 172],
];
const TRODDEN: Colour = [100, 86, 80];
const WASTE: Colour = [112, 90, 80];
const GROOVE: Colour = [74, 54, 50];
const CUT: Colour = [214, 176, 158];
const LIMESTONE: Colour = [168, 166, 158];
/// The bare slope that the first miners cut into.
const SCREE: Colour = [138, 130, 114];
const FLAGS: Colour = [150, 148, 140];
const TURF: Colour = [88, 112, 66];
const LOGS: Colour = [112, 84, 56];
const DARK_LOGS: Colour = [78, 58, 42];
const PLANKS: Colour = [150, 116, 78];
/// The slides' beams, polished by leather breeches.
const POLISHED: Colour = [206, 164, 106];
const SHINGLES: Colour = [92, 80, 70];
const HIDE: Colour = [126, 92, 62];
const OLD_WOOD: Colour = [98, 72, 48];
const STEEL: Colour = [96, 104, 108];
const CLEAR: Colour = [238, 206, 190];

const SHINE: f32 = 2.4;
const TAPERS: Vec3 = Vec3::new(1.0, 0.66, 0.34);
const WARM: Vec3 = Vec3::new(1.0, 0.84, 0.62);
const VIOLET: Vec3 = Vec3::new(0.66, 0.50, 1.0);
const TEAL: Vec3 = Vec3::new(0.30, 0.86, 0.84);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Age {
    /// 850 BCE: the adit and the hall of the hearts.
    Hearts,
    /// 1719: the Christina Gallery and the way down to the brine.
    Works,
    /// 1926: open to visitors.
    Visits,
    /// 2015: the Bronze Age staircase on show.
    Staircase,
}

impl Age {
    fn of(phase: &str) -> Option<Self> {
        Some(match phase {
            "hearts" => Self::Hearts,
            "works" => Self::Works,
            "visits" => Self::Visits,
            "staircase" => Self::Staircase,
            _ => return None,
        })
    }
}

/// The gallery, or the adit before it: level, so that the water runs out.
fn bore(x1: f32) -> Hall {
    Hall::level([START_X, x1], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
}

/// A steep way down between the halls that end at `x[0]` and start at `x[1]`.
fn incline(x: [f32; 2], [from, to]: [f32; 2]) -> Hall {
    Hall {
        fall: (from - to) / (x[1] - x[0]),
        ..Hall::level(x, [-2.8, 2.8], from, HEIGHT_M)
    }
}

/// The first slide, and the second, 65 m long.
fn slides() -> [Hall; 2] {
    [
        incline([STORE_X[1], LANDING_X[0]], [FLOOR_M, LANDING_M]),
        incline([LANDING_X[1], LAKE_X[0]], [LANDING_M, DEEP_M]),
    ]
}

fn lake() -> Hall {
    Hall {
        roof: Roof::Mirrored,
        ..Hall::level(LAKE_X, [-10.0, 10.0], BRINE_M, 9.0)
    }
}

/// The Iron Age hall in stretches of its own width and height, as the salt ran.
fn hearts() -> [Hall; 5] {
    let hall = |x: [f32; 2], z: [f32; 2], h: f32| Hall::level(x, z, FLOOR_M, h);
    [
        hall([ADIT_X - 1.0, 122.0], [-5.0, 4.0], 9.0),
        hall([121.0, 170.0], [-12.5, 14.5], 20.0),
        hall([169.0, 212.0], [-7.0, 8.0], 15.0),
        hall([211.0, 242.0], [-11.0, 9.0], 18.0),
        hall([241.0, HEARTS_X], [-2.5, 2.5], 7.0),
    ]
}

fn mine(age: Age) -> Mine {
    let halls = if age == Age::Hearts {
        std::iter::once(bore(ADIT_X)).chain(hearts()).collect()
    } else {
        // Each way runs a little into the halls at its ends, but for the slides' steep floors.
        let level =
            |x: [f32; 2], half: f32, floor: f32, h: f32| Hall::level(x, [-half, half], floor, h);
        let mut halls = vec![
            bore(STORE_X[0] + 1.0),
            level(STORE_X, 8.0, FLOOR_M, 7.5),
            level(LANDING_X, 7.5, LANDING_M, 8.0),
            lake(),
        ];
        halls.extend(slides());
        if age >= Age::Staircase {
            halls.push(level(
                [LAKE_X[1] - 1.0, STAIR_X[0] + 1.0],
                HALF_M,
                DEEP_M,
                HEIGHT_M,
            ));
            halls.push(level(STAIR_X, 8.0, DEEP_M, 11.0));
        }
        halls
    };
    Mine {
        halls,
        porch: porch(&bore(ADIT_X)),
        sky: f32::INFINITY,
    }
}

/// Where the gallery comes out into the yard.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, FLOOR_M, 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(70.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let age = Age::of(s.phase?)?;
    portal(s, age);
    if !s.full() {
        shut(s, STEEL, &bore(ADIT_X));
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(DARK_LOGS, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine(age);
    let wet = age > Age::Hearts;
    let paint = Paint {
        tone: |p: Vec3, n: Vec3| tone(p, n, wet),
        bed: |p: Vec3| bed(p, wet),
        ends: [-0.20, 0.16, 0.50],
        water: wet.then_some(BRINE_M),
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    if age == Age::Hearts {
        iron_age(s);
        return Some(());
    }
    gallery(s);
    slide_ways(s, age);
    dock(s, age);
    if age >= Age::Visits {
        specimens(s);
    }
    if age >= Age::Staircase {
        staircase(s);
    }
    lamps(s, age);
    Some(())
}

/// Whether `p` lies in the brine's chamber.
fn over_brine(p: Vec3) -> bool {
    (LAKE_X[0] - 0.5..LAKE_X[1] + 0.5).contains(&p.x)
}

fn tone(p: Vec3, n: Vec3, wet: bool) -> Tone {
    let brine = wet && over_brine(p);
    if brine && p.y < BRINE_M - 0.01 {
        return Tone::Beds(SALT.map(in_water));
    }
    if n.y > 0.8 && !(brine && p.y < DEEP_M - 0.5) {
        Tone::Plain(TRODDEN)
    } else {
        Tone::Beds(SALT)
    }
}

/// Which bed `p` lies in: lumps of clay and salt kneaded together by the mountain.
fn bed(mut p: Vec3, wet: bool) -> f32 {
    if wet && over_brine(p) {
        p.y = BRINE_M + (p.y - BRINE_M).abs();
    }
    let fold = noise(p * 0.07);
    let tilt = 0.5 * p.y + 0.22 * p.x + 3.0 * fold;
    0.34 * tilt.sin() + 0.5 * noise(p * Vec3::new(0.21, 0.34, 0.21) + 2.0 * fold)
}

/// The level cut into the steep meadow, and the way in: a frame of logs, or a stone front with a
/// gabled hood.
fn portal(s: &mut Site, age: Age) {
    let old = age == Age::Hearts;
    let yard = Yard {
        stone: if old { SCREE } else { LIMESTONE },
        paved: if old { WASTE } else { FLAGS },
        trodden: TRODDEN,
        bank: TURF,
        bore: bore(ADIT_X),
        head: 9.2,
        hill: [8.0, 0.19],
        far: 34.0,
        walls: [1.6, 1.3, 8.2],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    let x = FRONT_X - 0.3;
    if old {
        for z in [-HALF_M - 0.4, HALF_M + 0.4] {
            let part = s.m.part(LOGS);
            part.prism(Vec3::new(x, -0.3, z), Vec3::new(x, top + 0.9, z), 0.36);
        }
        let part = s.m.part(LOGS);
        for y in [top + 0.35, top + 1.05] {
            part.prism(Vec3::new(x, y, -4.2), Vec3::new(x, y, 4.2), 0.34);
        }
        // Baskets of salt by the way in.
        for i in 0..5 {
            let at = [8. + 1.7 * i as f32, 6.4 + 0.5 * (i % 2) as f32];
            s.taper(
                HIDE,
                [at[0], at[1], 0.8, 0.8],
                FLOOR_M - 0.1,
                1.3,
                [1.1, 1.1],
            );
            s.taper(CLEAR, [at[0], at[1], 0.9, 0.9], 1.25, 1.6, [0.3, 0.3]);
        }
        return;
    }
    for side in [-1., 1.] {
        s.block(LOGS, [x - 1.2, side * 3.2, 0.4, 0.4], 0.2, top + 0.6);
        s.block(PLANKS, [x + 0.05, side * 2.95, 0.5, 0.6], 0.2, top + 0.6);
    }
    s.block(PLANKS, [x - 0.5, 0., 2.0, 7.0], top + 0.3, top + 0.7);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(
            SHINGLES,
            [x - 0.6, 0., 3.0, 8.4],
            top + 0.7,
            top + 3.0,
            [2.8, 0.3],
        );
    });
    // The miners' train waits beside the rails.
    rails(s, [-21.5, START_X], 0., |_| FLOOR_M);
    rails(s, [-21.5, 12.], 5.2, |_| FLOOR_M);
    let y = FLOOR_M + 0.14;
    for i in 0..5 {
        let x = -14. + 3.6 * i as f32;
        s.block(STEEL, [x, 5.2, 3.0, 0.7], y + 0.1, y + 0.4);
        if age >= Age::Visits {
            // A long bench that its riders straddle.
            s.taper(PLANKS, [x, 5.2, 3.0, 0.7], y + 0.4, y + 0.95, [3.0, 0.45]);
        } else {
            s.taper(LOGS, [x, 5.2, 1.7, 0.9], y + 0.4, y + 1.3, [2.2, 1.2]);
        }
    }
}

/// The gallery's sets of timbers and its rails.
fn gallery(s: &mut Site) {
    rails(s, [START_X, STORE_X[1] - 2.], 0., |_| FLOOR_M);
    let part = s.m.part(LOGS);
    let mut x = START_X + 2.4;
    while x < STORE_X[0] - 1. {
        arch(part, [x, FLOOR_M], [HALF_M, HEIGHT_M], 0.17, &[-1., 1.]);
        x += 3.6;
    }
    for x in [STORE_X[0] + 5., STORE_X[0] + 13.] {
        arch(part, [x, FLOOR_M], [8., 7.5], 0.24, &[-1., 1.]);
    }
}

/// The slides, two polished beams each, beside their stairs.
fn slide_ways(s: &mut Site, age: Age) {
    for way in slides() {
        let mut steps = way;
        (steps.lo.z, steps.hi.z) = (0.7, 2.2);
        let n = (way.hi.x - way.lo.x) / 0.5;
        flight(s, &steps, n as usize);
        let at = |x: f32, z: f32, up: f32| Vec3::new(x, way.floor(x) + up, z);
        let part = s.m.part(LOGS);
        for i in 0..=10 {
            let x = way.lo.x + 0.4 + (way.hi.x - way.lo.x - 0.8) * i as f32 / 10.;
            part.prism(at(x, -2.1, 0.12), at(x, -0.1, 0.12), 0.12);
        }
        // Beyond the end the riders slow down on the level.
        let end = Vec3::new(way.hi.x + 3.2, way.floor(way.hi.x) + 0.42, 0.);
        let part = s.m.part(POLISHED);
        for z in [-1.45, -0.75] {
            part.prism(at(way.lo.x, z, 0.38), at(way.hi.x, z, 0.42), 0.17);
            part.prism(at(way.hi.x, z, 0.42), end + Vec3::Z * z, 0.17);
        }
        let part = s.m.part(if age >= Age::Visits { STEEL } else { LOGS });
        part.prism(at(way.lo.x, 0.4, 1.1), at(way.hi.x, 0.4, 1.1), 0.05);
    }
}

/// The planks round the brine, the props over it and a raft.
fn dock(s: &mut Site, age: Age) {
    let (foot, head) = (BRINE_M, DEEP_M);
    let mut deck = |plan: [f32; 4]| {
        s.block(PLANKS, plan, head - 0.25, head);
        let [x, z, l, w] = plan;
        s.m.collide(Vec3::new(x, head - 0.5, z), Vec3::new(l, 1., w));
        s.block(
            in_water(PLANKS),
            plan,
            2. * foot - head,
            2. * foot - head + 0.25,
        );
    };
    let [x0, x1] = LAKE_X;
    deck([x0 + 1.5, 0., 3.4, 19.4]);
    deck([0.5 * (x0 + x1) + 1.6, 8.4, x1 - x0 - 3.2, 2.6]);
    deck([x1 - 1.4, 0., 3.2, 14.2]);
    for i in 0..7 {
        let x = x0 + 6. + 8. * i as f32;
        for (colour, y0, y1) in [
            (LOGS, foot - 0.02, foot + 8.8),
            (in_water(LOGS), foot - 8.8, foot - 0.03),
        ] {
            let part = s.m.part(colour);
            for z in [-9.2, 7.] {
                part.prism(Vec3::new(x, y0, z), Vec3::new(x, y1, z), 0.2);
            }
        }
        let y = foot + 8.6;
        let part = s.m.part(LOGS);
        part.prism(Vec3::new(x, y, -9.6), Vec3::new(x, y, 9.6), 0.2);
    }
    let raft = [x0 + 34., -3.5, 4.4, 2.4];
    s.block(LOGS, raft, foot, foot + 0.4);
    s.block(in_water(LOGS), raft, foot - 0.4, foot);
    if age < Age::Visits {
        return;
    }
    let part = s.m.part(STEEL);
    let y = head + 1.;
    part.prism(Vec3::new(x0 + 3.2, y, 7.), Vec3::new(x1 - 3., y, 7.), 0.05);
    part.prism(
        Vec3::new(x0 + 3.2, y, -9.4),
        Vec3::new(x0 + 3.2, y, 7.),
        0.05,
    );
}

/// Pieces of coloured salt on show at the gallery's end.
fn specimens(s: &mut Site) {
    for i in 0..8 {
        let x = STORE_X[0] + 3.4 + 3.6 * (i / 2) as f32;
        let z = if i % 2 == 0 { -6.3 } else { 6.3 };
        s.block(PLANKS, [x, z, 1.3, 1.3], FLOOR_M - 0.1, FLOOR_M + 0.9);
        let part = s.m.part(CLEAR);
        for k in 0..3 {
            let d = radial(k, 3) * 0.3;
            let half = 0.55 + 0.12 * ((i + k) % 3) as f32;
            crystal(
                part,
                Vec3::new(x + d.x, FLOOR_M + 0.8 + half, z + d.y),
                half,
            );
        }
        s.m.collide(Vec3::new(x, FLOOR_M + 1.1, z), Vec3::new(1.4, 2.2, 1.4));
    }
}

/// The staircase of the Bronze Age miners on its heap of waste behind glass, before the benches.
fn staircase(s: &mut Site) {
    let f = DEEP_M;
    let c = Vec3::new(STAIR_X[0] + 15., f, -4.6);
    s.taper(WASTE, [c.x, c.z, 12., 5.4], f - 0.1, f + 1.2, [10.6, 4.0]);
    // Over 8 m long and 1.2 m wide, at the slope of the shaft it stood in.
    let (run, rise) = (7.2, 3.8);
    let at = |t: f32, z: f32| c + Vec3::new(run * (t - 0.5), 1.1 + rise * t, z);
    let part = s.m.part(OLD_WOOD);
    for z in [-0.66, 0.66] {
        part.prism(at(0., z), at(1., z), 0.16);
        part.prism(at(1., z) - Vec3::Y * (rise + 0.2), at(1., z), 0.12);
        part.prism(at(0.5, z) - Vec3::Y * (0.5 * rise + 0.2), at(0.5, z), 0.1);
    }
    for i in 0..22 {
        let p = at((i as f32 + 0.5) / 22., 0.) + Vec3::Y * 0.12;
        block(
            part,
            p - Vec3::new(0.14, 0.04, 0.6),
            p + Vec3::new(0.14, 0.03, 0.6),
        );
    }
    let half = Vec3::new(5.6, 0., 2.4);
    let part = s.m.part(STEEL);
    let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
        .map(|[x, z]| c + Vec3::new(x * half.x, 0., z * half.z));
    for (i, a) in corners.into_iter().enumerate() {
        part.prism(a, a + Vec3::Y * 6.2, 0.07);
        let b = corners[(i + 1) % 4];
        part.prism(a + Vec3::Y * 6.2, b + Vec3::Y * 6.2, 0.07);
    }
    s.m.collide(c + Vec3::Y * 3.1, Vec3::new(11.4, 6.2, 5.));
    for i in 0..3 {
        let z = 1.6 + 2. * i as f32;
        s.block(PLANKS, [c.x, z, 8., 0.5], f - 0.1, f + 0.5);
    }
}

/// The Iron Age hall: hearts cut in its walls, heaps of what the miners left, a stair of round
/// logs, and bundles of burning tapers.
fn iron_age(s: &mut Site) {
    let halls = hearts();
    for (h, step) in halls.iter().take(4).zip([7., 6., 7., 6.]) {
        let tall = h.hi.y - h.lo.y;
        let mut x = h.lo.x + 4.;
        let mut i = 0;
        while x < h.hi.x - 3. {
            for side in [-1., 1.] {
                let z = if side > 0. { h.hi.z } else { h.lo.z };
                for level in 0..(tall / 5.5) as usize {
                    let y = h.lo.y + 2.4 + 4.6 * level as f32;
                    let big = 1.0 + 0.35 * noise(Vec3::new(x * 0.7, y, side));
                    heart(s, Vec3::new(x, y, z), side, big, (i + level) % 3);
                }
                i += 1;
            }
            x += step;
        }
    }
    let f = FLOOR_M;
    for (x, z, r) in [
        (108., -3., 1.6),
        (132., 9., 4.2),
        (149., -9., 3.6),
        (163., 10., 3.8),
        (184., -4.6, 2.2),
        (203., 5.4, 2.4),
        (221., -7.6, 3.4),
        (235., 5.6, 3.0),
    ] {
        s.taper(
            WASTE,
            [x, z, 2. * r, 1.7 * r],
            f - 0.1,
            f + 0.4 * r,
            [r, 0.8 * r],
        );
        let part = s.m.part(LOGS);
        for k in 0..5 {
            let d = radial(k, 5) * 0.8 * r;
            let p = Vec3::new(x + d.x, f + 0.24 * r, z + 0.7 * d.y);
            part.prism(p, p + Vec3::new(0.9, 0.35, 0.5 * d.y), 0.07);
        }
        s.m.collide(
            Vec3::new(x, f + 0.2 * r, z),
            Vec3::new(1.6 * r, 0.4 * r, 1.3 * r),
        );
    }
    // Round logs up to a higher working at the hall's far end.
    let foot = Vec3::new(228., f, 0.);
    let part = s.m.part(LOGS);
    for z in [-1.5, 1.5] {
        let foot = foot + Vec3::new(0., 0., 6. * 0. + z - 7.6);
        part.prism(foot, foot + Vec3::new(9., 7., 0.), 0.2);
    }
    for i in 0..18 {
        let p = foot + Vec3::new(0.25 + 0.5 * i as f32, 0.4 + 0.389 * i as f32, -7.6);
        part.prism(p - Vec3::Z * 1.7, p + Vec3::Z * 1.7, 0.16);
    }
    for (i, h) in halls.iter().enumerate() {
        let n = ((h.hi.x - h.lo.x) / 15.).ceil() as usize;
        for k in 0..n {
            let x = h.lo.x + (h.hi.x - h.lo.x) * (k as f32 + 0.5) / n as f32;
            let side = if (i + k) % 2 == 0 { 1. } else { -1. };
            let z = if side > 0. { h.hi.z } else { h.lo.z } - 1.1 * side;
            tapers(s, Vec3::new(x, f + 2.6, z), side);
            let tall = h.hi.y - h.lo.y;
            let at = Vec3::new(x, f + 3.4 + 0.12 * tall, z - 0.6 * side);
            hang(s, h, TAPERS * SHINE, at, 7. + 0.35 * tall);
        }
    }
    for x in [32., 52., 72.] {
        tapers(s, Vec3::new(x, f + 2.6, 2.1), 1.);
        let at = Vec3::new(x, f + 3.2, 1.2);
        hang(s, &bore(ADIT_X), TAPERS * SHINE, at, 7.);
    }
}

/// A bundle of tapers burning on the wall toward `side`.
fn tapers(s: &mut Site, at: Vec3, side: f32) {
    let foot = at + Vec3::new(0., -0.5, 0.5 * side);
    s.m.part(LOGS).prism(foot, at, 0.09);
    crystal(s.m.part(FLAME), at + Vec3::Y * 0.3, 0.42);
}
const FLAME: Colour = [255, 214, 130];

/// A heart cut in the wall toward `side`, `big` metres to its half width: its grooves alone, or
/// with one or both halves broken out.
fn heart(s: &mut Site, at: Vec3, side: f32, big: f32, halves: usize) {
    // From the notch round the right lobe to the point.
    let rim = [
        (0., 0.55),
        (0.22, 0.86),
        (0.56, 0.98),
        (0.88, 0.78),
        (1., 0.42),
        (0.86, -0.02),
        (0.5, -0.58),
        (0., -1.12),
    ];
    let z = at.z - 0.06 * side;
    let point = |(x, y): (f32, f32), flip: f32| Vec3::new(at.x + flip * big * x, at.y + big * y, z);
    for (k, flip) in [-1., 1.].into_iter().enumerate() {
        let part = s.m.part(GROOVE);
        for w in rim.windows(2) {
            part.prism(point(w[0], flip), point(w[1], flip), 0.07);
        }
        if k < halves {
            let ring: Vec<Vec3> = rim.iter().map(|&p| point(p, flip)).collect();
            let middle = point((0., 0.), flip);
            let part = s.m.part(CUT);
            for w in ring.windows(2) {
                let mut corners = [middle, w[0], w[1]];
                let n = (corners[1] - middle).cross(corners[2] - middle);
                if n.z * side > 0. {
                    corners.swap(1, 2);
                }
                part.add(&corners, &[[0, 1, 2]]);
            }
        }
    }
    let part = s.m.part(GROOVE);
    part.prism(point((0., 0.55), 1.), point((0., -1.12), 1.), 0.06);
}

fn lamps(s: &mut Site, age: Age) {
    let show = age >= Age::Visits;
    let tint = |modern: Vec3| if show { modern } else { TAPERS };
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let f = FLOOR_M;
    let run = bore(STORE_X[0] + 1.);
    for i in 0..5 {
        let x = 34. + 26. * i as f32;
        lamp(&run, tint(WARM), Vec3::new(x, f + 3.9, 0.), 7.);
    }
    let level =
        |x: [f32; 2], half: f32, floor: f32, h: f32| Hall::level(x, [-half, half], floor, h);
    let store = level(STORE_X, 8., f, 7.5);
    for (x, z) in [(154., -4.), (164., 4.)] {
        lamp(&store, tint(WARM), Vec3::new(x, f + 5.2, z), 8.);
    }
    for (way, n) in slides().into_iter().zip([3, 5]) {
        for i in 0..n {
            let x = way.lo.x + (way.hi.x - way.lo.x) * (i as f32 + 0.5) / n as f32;
            lamp(&way, tint(WARM), Vec3::new(x, way.floor(x) + 3.8, 0.), 7.);
        }
    }
    let landing = level(LANDING_X, 7.5, LANDING_M, 8.);
    for (x, z) in [(204., 4.), (212., -4.)] {
        lamp(&landing, tint(WARM), Vec3::new(x, LANDING_M + 5.4, z), 8.);
    }
    let brine = lake();
    for i in 0..4 {
        let x = LAKE_X[0] + 8. + 15. * i as f32;
        let colour = [TEAL, VIOLET, TEAL, WARM][i];
        let (up, z) = (5.4, if i % 2 == 0 { -5. } else { 2. });
        for y in [BRINE_M + up, BRINE_M - up] {
            lamp(&brine, tint(colour), Vec3::new(x, y, z), 11.);
        }
    }
    if age >= Age::Staircase {
        let way = level([LAKE_X[1] - 1., STAIR_X[0] + 1.], HALF_M, DEEP_M, HEIGHT_M);
        lamp(&way, WARM, Vec3::new(335., DEEP_M + 3.8, 0.), 6.);
        let hall = level(STAIR_X, 8., DEEP_M, 11.);
        lamp(&hall, WARM, Vec3::new(350., DEEP_M + 7.6, -1.), 10.);
        lamp(&hall, WARM, Vec3::new(360., DEEP_M + 7.6, -1.), 10.);
        lamp(&hall, VIOLET, Vec3::new(355., DEEP_M + 4., 5.), 9.);
    }
}

#[cfg(test)]
#[path = "hallstatt_tests.rs"]
mod tests;
