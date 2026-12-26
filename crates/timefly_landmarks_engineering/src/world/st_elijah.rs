//! The Serbian Orthodox church of St Elijah at Coober Pedy, dug out of the sandstone by opal
//! miners from February to August 1993: 30 m long, 5.3 m wide and 7 m high, its floor up to 17 m
//! under the ground, with reliefs of saints in its walls, a glass iconostasis and stained glass in
//! its ceiling. The community's hall beside it was dug the year before.
//!
//! Local `+x` points down the way in and along the nave to the altar.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint};
use super::super::models::Dusk;
use super::super::parts::{block, lathe};
use super::mining::{FRONT_X, START_X, Yard, figure, hang, porch, shut};
use super::old_timers::{BANK, CUT, DUST, GIBBERS, SANDSTONE, bed, tone};
use super::*;

pub(super) const ID: &str = "st-elijah-coober-pedy";

const HALF_M: f32 = 2.4;
const HEIGHT_M: f32 = 4.4;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The nave: its ends, half width, floor and height, and the gallery's floor at its near end.
const NAVE_X: [f32; 2] = [88.0, 118.0];
const NAVE_HALF_M: f32 = 2.65;
const NAVE_M: f32 = -16.0;
const NAVE_HEIGHT_M: f32 = 7.0;
const GALLERY_M: f32 = NAVE_M + 3.0;
/// How far the gallery stands out into the nave, and where the iconostasis stands.
const GALLERY_X: f32 = 91.0;
const SCREEN_X: f32 = 110.0;

const CARVED: Colour = [232, 192, 156];
const SHADE: Colour = [168, 104, 78];
const LIME: Colour = [238, 230, 214];
const WOOD: Colour = [112, 72, 46];
const GOLD: Colour = [206, 164, 74];
const STEEL: Colour = [92, 90, 86];
const RUG: Colour = [138, 36, 42];
/// Panes, as lit.
const GLASS: [Colour; 5] = [
    [58, 112, 196],
    [214, 70, 58],
    [240, 196, 84],
    [70, 158, 104],
    [150, 92, 180],
];

const SHINE: f32 = 1.4;
const WARM: Vec3 = Vec3::new(1.0, 0.82, 0.58);
const CANDLES: Vec3 = Vec3::new(1.0, 0.72, 0.42);
const HEAVEN: Vec3 = Vec3::new(0.80, 0.90, 1.0);

fn bore() -> Hall {
    let end = NAVE_X[0] + 1.0;
    Hall {
        fall: (FLOOR_M - GALLERY_M) / (end - START_X),
        ..Hall::level([START_X, end], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn nave() -> Hall {
    let z = [-NAVE_HALF_M, NAVE_HALF_M];
    Hall::level(NAVE_X, z, NAVE_M, NAVE_HEIGHT_M)
}

/// The community's hall, and the way to it.
fn hall() -> Hall {
    Hall::level([92.0, 108.0], [7.0, 17.0], NAVE_M, 5.0)
}

fn passage() -> Hall {
    Hall::level([98.0, 102.0], [NAVE_HALF_M - 1.0, 8.0], NAVE_M, 3.8)
}

fn mine() -> Mine {
    Mine {
        halls: vec![bore(), nave(), hall(), passage()],
        porch: porch(&bore()),
        sky: f32::INFINITY,
    }
}

/// Where the way in comes out into the yard.
pub(super) fn mouth() -> super::super::Mouth {
    let at = |x: f32| Vec3::new(x, bore().floor(x), 0.0).as_dvec3();
    super::super::Mouth {
        ends: [at(START_X), at(62.0)],
        half_width_m: HALF_M + 1.0,
        height_m: HEIGHT_M + 1.0,
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    yard(s);
    if !s.full() {
        shut(s, STEEL, &bore());
        return Some(());
    }
    let gate = [[-HALF_M, HALF_M, FLOOR_M + HEIGHT_M]];
    s.m.hang_doors(WOOD, false, &gate, [FRONT_X + 0.4, 1.0], FLOOR_M);
    s.m.dusk = Some(Dusk {
        mouth: Vec3::X * START_X,
        inward: Vec3::X,
        fade_m: 9.0,
    });
    let mine = mine();
    let paint = Paint {
        tone,
        bed,
        ends: [-0.34, 0.06, 0.42],
        water: None,
    };
    mine.carve(&mut s.m, START_X + 1.0, &paint);
    mine.collide(&mut s.m);
    gallery(s);
    saints(s);
    ceiling(s);
    iconostasis(s);
    benches(s);
    lamps(s);
    Some(())
}

/// The yard before the low hill, and the plain front with its cross.
fn yard(s: &mut Site) {
    let yard = Yard {
        stone: CUT,
        paved: GIBBERS,
        trodden: DUST,
        bank: BANK,
        bore: bore(),
        head: 7.4,
        hill: [3.0, 0.0],
        far: 64.0,
        walls: [1.6, 0.7, 5.9],
    };
    if !yard.build(s) {
        return;
    }
    let top = FLOOR_M + HEIGHT_M;
    let x = FRONT_X - 0.2;
    for side in [-1., 1.] {
        s.block(LIME, [x, side * (HALF_M + 0.35), 0.6, 0.7], 0.2, top + 0.1);
    }
    s.block(LIME, [x, 0., 0.6, 6.2], top + 0.1, top + 0.6);
    cross(s, Vec3::new(18.6, 7.3, 0.), 3.0, GOLD);
    // The bell in its frame beside the way in.
    let (c, part) = (Vec2::new(8., -8.), s.m.part(STEEL));
    for (dx, dz) in [(-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9)] {
        part.prism(
            point(c + Vec2::new(dx, dz), 0.2),
            point(c + 0.5 * Vec2::new(dx, dz), 4.2),
            0.08,
        );
    }
    s.block(STEEL, [c.x, c.y, 1.4, 1.4], 4.1, 4.3);
    s.turn(
        GOLD,
        c.into(),
        &[(0.55, 2.9), (0.42, 3.3), (0.26, 3.8), (0., 3.95)],
    );
    s.m.collide(point(c, 2.2), Vec3::new(1.9, 4.2, 1.9));
}

/// A cross with the slanting foot of the Orthodox, `tall` over `foot`, facing the way in.
fn cross(s: &mut Site, foot: Vec3, tall: f32, colour: Colour) {
    let part = s.m.part(colour);
    let r = 0.035 * tall;
    let at = |z: f32, t: f32| foot + Vec3::new(0., t * tall, z * tall);
    part.prism(at(0., 0.), at(0., 1.), r);
    part.prism(at(-0.28, 0.68), at(0.28, 0.68), r);
    part.prism(at(-0.13, 0.86), at(0.13, 0.86), r);
    part.prism(at(-0.17, 0.36), at(0.17, 0.26), r);
}

/// The gallery where the way in comes out over the nave, with the font and the stairs down.
fn gallery(s: &mut Site) {
    let (g, x0, x1) = (GALLERY_M, NAVE_X[0] - 0.4, GALLERY_X);
    let z = 1.5;
    // The rock under it keeps the font; beside it the stairs go down.
    let (lo, hi) = (
        Vec3::new(x0, NAVE_M - 0.2, -NAVE_HALF_M - 0.4),
        Vec3::new(x1, g, z),
    );
    block(s.m.part(SANDSTONE[2]), lo, hi);
    s.m.collide(0.5 * (lo + hi), hi - lo);
    for i in 0..12 {
        let x = x1 + 3.4 - 0.52 * (i + 1) as f32;
        let y = NAVE_M + 0.25 * (i + 1) as f32;
        block(
            s.m.part(CARVED),
            Vec3::new(x, NAVE_M - 0.2, z + 0.04),
            Vec3::new(x + 0.56, y, NAVE_HALF_M + 0.4),
        );
    }
    let part = s.m.part(LIME);
    for i in 0..9 {
        let z = -2.4 + 0.48 * i as f32;
        part.prism(
            Vec3::new(x1 - 0.12, g, z),
            Vec3::new(x1 - 0.12, g + 0.9, z),
            0.05,
        );
    }
    let rail = |z: f32| Vec3::new(x1 - 0.12, g + 0.92, z);
    part.prism(rail(-2.6), rail(z), 0.08);
    let c = Vec2::new(x1 - 1.0, -1.9);
    let font = [
        (0.3, g),
        (0.12, g + 0.3),
        (0.12, g + 0.6),
        (0.38, g + 0.9),
        (0.3, g + 0.9),
    ];
    lathe(s.m.round_part(CARVED), c, &font, 14, 0.);
}

/// The saints cut in the walls between round arches, and the bands the digging machine left.
fn saints(s: &mut Site) {
    let f = NAVE_M;
    for side in [-1., 1.] {
        for i in 0..5 {
            let x = 95.6 + 3.1 * i as f32;
            // The way to the hall opens here.
            if side > 0. && (97.4..102.6).contains(&x) {
                continue;
            }
            let z = side * (NAVE_HALF_M - 0.02);
            let part = s.m.part(SHADE);
            let arch = |k: usize| {
                let turn = PI * k as f32 / 10.;
                Vec3::new(x + 0.95 * turn.cos(), f + 3.3 + 0.95 * turn.sin(), z)
            };
            for k in 0..10 {
                part.prism(arch(k), arch(k + 1), 0.09);
            }
            for dx in [-0.95, 0.95] {
                part.prism(
                    Vec3::new(x + dx, f + 1.3, z),
                    Vec3::new(x + dx, f + 3.3, z),
                    0.09,
                );
            }
            s.block(SHADE, [x, z, 2.2, 0.3], f + 1.1, f + 1.3);
            figure(s, CARVED, Vec3::new(x, f + 1.3, z - 0.05 * side), 2.3);
            // The halo.
            let head = Vec3::new(x, f + 1.3 + 2.1, z);
            for k in 0..14 {
                let on = |k: usize| {
                    let d = radial(k, 14) * 0.44;
                    head + Vec3::new(d.x, d.y, 0.)
                };
                s.m.part(GOLD).prism(on(k), on(k + 1), 0.04);
            }
        }
    }
}

/// Stained glass in the nave's ceiling, a cross in it, with ribs of rock to each side.
fn ceiling(s: &mut Site) {
    let y = NAVE_M + NAVE_HEIGHT_M - 0.06;
    let (x0, n) = (97., 10);
    for i in 0..n {
        for (j, z) in [-0.96, -0.32, 0.32, 0.96].into_iter().enumerate() {
            let x = x0 + 0.7 * i as f32;
            let gold = (j == 1 || j == 2) || i == 6;
            let colour = if gold {
                GLASS[2]
            } else {
                GLASS[[0, 1, 3, 4][(i + 2 * j) % 4]]
            };
            block(
                s.m.part(colour),
                Vec3::new(x + 0.03, y, z - 0.29),
                Vec3::new(x + 0.67, y + 0.3, z + 0.29),
            );
        }
    }
    s.block(LIME, [x0 + 3.5, 0., 7.4, 2.9], y + 0.03, y + 0.3);
    let part = s.m.part(CARVED);
    for i in 0..7 {
        let x = 93.6 + 3.1 * i as f32;
        for side in [-1., 1.] {
            let z = side * (NAVE_HALF_M - 0.05);
            let knee = Vec3::new(x, y - 0.1, 0.62 * z);
            // Its foot stands in the wall.
            part.prism(Vec3::new(x, y - 1.66, 1.12 * z), knee, 0.13);
            part.prism(knee, Vec3::new(x, y, 0.56 * z), 0.13);
        }
    }
}

/// The screen of painted glass before the altar, with its three doors.
fn iconostasis(s: &mut Site) {
    let (f, x) = (NAVE_M, SCREEN_X);
    let top = f + 3.4;
    // The royal doors stand open in the middle, wide enough to pass.
    for side in [-1., 1.] {
        for i in 0..3 {
            let z = side * (1.38 + 0.44 * i as f32);
            s.block(GLASS[(i + 1) % 5], [x, z, 0.08, 0.4], f + 1.0, top - 0.1);
            s.block(WOOD, [x, z, 0.12, 0.42], f - 0.1, f + 1.0);
            s.block(GOLD, [x - 0.02, z, 0.1, 0.3], f + 1.5, f + 2.4);
            s.block(CARVED, [x - 0.07, z, 0.08, 0.13], f + 1.6, f + 2.25);
        }
        s.block(GOLD, [x, side * 1.12, 0.2, 0.1], f - 0.1, top + 0.1);
        let c = Vec3::new(x, 0.5 * (f + top), side * 1.9);
        s.m.collide(c, Vec3::new(0.3, top - f, 1.6));
    }
    s.block(GOLD, [x, 0., 0.24, 5.5], top, top + 0.22);
    cross(s, Vec3::new(x, top + 0.2, 0.), 1.4, GOLD);
    s.block(LIME, [115., 0., 1.4, 1.8], f - 0.1, f + 1.1);
    s.block(RUG, [115., 0., 1.5, 1.2], f + 0.4, f + 1.14);
    s.m.collide(Vec3::new(115., f + 0.6, 0.), Vec3::new(1.6, 1.2, 1.9));
    s.block(RUG, [104., 0., 11.4, 1.4], f - 0.05, f + 0.04);
}

/// The hall's tables, and the candles by the nave's walls.
fn benches(s: &mut Site) {
    let f = NAVE_M;
    for x in [95.5, 104.5] {
        for z in [10.2, 13.8] {
            s.block(WOOD, [x, z, 4., 0.9], f + 0.68, f + 0.76);
            s.block(WOOD, [x, z, 0.2, 0.7], f, f + 0.68);
            for dz in [-0.8, 0.8] {
                s.block(WOOD, [x, z + dz, 3.8, 0.32], f + 0.38, f + 0.44);
                s.block(WOOD, [x, z + dz, 0.2, 0.3], f, f + 0.38);
            }
            s.m.collide(Vec3::new(x, f + 0.4, z), Vec3::new(4., 0.8, 2.));
        }
    }
    for side in [-1., 1.] {
        let c = Vec2::new(108.6, 1.9 * side);
        lathe(
            s.m.part(GOLD),
            c,
            &[(0.2, f), (0.04, f + 0.1), (0.04, f + 1.), (0.3, f + 1.05)],
            10,
            0.,
        );
        for k in 0..5 {
            let at = point(c + radial(k, 5) * 0.2, f + 1.05);
            s.m.part(LIME).prism(at, at + Vec3::Y * 0.3, 0.02);
        }
    }
}

fn lamps(s: &mut Site) {
    let mut lamp = |h: &Hall, tint: Vec3, at: Vec3, reach: f32| hang(s, h, tint * SHINE, at, reach);
    let run = bore();
    for x in [32., 48., 64., 80.] {
        lamp(&run, WARM, Vec3::new(x, run.floor(x) + 3.5, 0.), 6.5);
    }
    let f = NAVE_M;
    for x in [94., 107.] {
        lamp(&nave(), WARM, Vec3::new(x, f + 5., 0.), 7.);
    }
    lamp(&nave(), HEAVEN, Vec3::new(100.5, f + 5.8, 0.), 7.);
    lamp(&nave(), CANDLES, Vec3::new(108., f + 1.6, 0.), 5.);
    lamp(&nave(), WARM, Vec3::new(114.6, f + 4.6, 0.), 6.);
    lamp(&passage(), WARM, Vec3::new(100., f + 3., 5.2), 4.);
    for x in [96., 104.] {
        lamp(&hall(), WARM, Vec3::new(x, f + 3.8, 12.), 7.);
    }
}

#[cfg(test)]
#[path = "st_elijah_tests.rs"]
mod tests;
