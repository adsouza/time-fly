//! The flint mines of Spiennes: shafts straight down through the chalk to the bed of the biggest
//! flints, and low rooms round the foot of each, dug with picks of flint and antler from about 4300 BC.
//!
//! Local `+x` points into the hill. Miners climbed down ropes; the slope is the game's own, so that the
//! fly can get in. The dome that covers some of the shafts today stands beside the yard.
use super::super::interiors as kit;
use super::super::mine::{Hall, Mine, Paint, Roof, Tone, noise};
use super::super::models::Dusk;
use super::mining::{FRONT_X, START_X, Yard, hang, porch, shut};
use super::*;

pub(in crate::world) const ID: &str = "spiennes-flint-mines";

const TURF: Colour = [112, 134, 78];
const LEAD: Colour = [124, 130, 136];
const PANE: Colour = [62, 70, 82];
const HALF_M: f32 = 2.4;
const HEIGHT_M: f32 = 3.8;
const FLOOR_M: f32 = kit::FLOOR_Y;
/// The floor under the big flints, and where the slope gets there.
const LEVEL_M: f32 = -13.;
const DOWN_X: f32 = 65.;
const END_X: f32 = 128.;
/// Where a gallery crosses the main one, with the foot of a shaft at each end.
const CROSSINGS: [f32; 3] = [76., 96., 116.];
const ASIDE_M: f32 = 17.;
/// How high a shaft goes, and half its width at the foot and at the top.
const SHAFT_M: f32 = 12.;
const SHAFT_HALF_M: [f32; 2] = [3.4, 0.9];

const CHALK: [Colour; 4] = [
    [204, 202, 192],
    [216, 214, 204],
    [226, 224, 215],
    [236, 234, 226],
];
const TRODDEN: Colour = [190, 186, 174];
const CUT: Colour = [230, 228, 218];
const FLINT: Colour = [58, 60, 66];
const ANTLER: Colour = [186, 164, 128];
const BASKET: Colour = [154, 124, 82];
const TIMBER: Colour = [130, 98, 68];
const HIDE: Colour = [150, 118, 86];
const SHELL: Colour = [96, 88, 78];

const DAY: Vec3 = Vec3::new(0.82, 0.92, 1.0);
const TALLOW: Vec3 = Vec3::new(1.0, 0.62, 0.28);
const BULB: Vec3 = Vec3::new(1.0, 0.86, 0.66);

fn slope() -> Hall {
    Hall {
        fall: (FLOOR_M - LEVEL_M) / (DOWN_X - START_X),
        ..Hall::level([START_X, DOWN_X], [-HALF_M, HALF_M], FLOOR_M, HEIGHT_M)
    }
}

fn gallery() -> Hall {
    Hall::level([DOWN_X - 1., END_X], [-HALF_M, HALF_M], LEVEL_M, HEIGHT_M)
}

fn crossing(x: f32) -> Hall {
    Hall::level([x - 2., x + 2.], [-ASIDE_M, ASIDE_M], LEVEL_M, 3.4)
}

fn shafts() -> Vec<Hall> {
    let [half, top] = SHAFT_HALF_M;
    CROSSINGS
        .into_iter()
        .flat_map(|x| [-1., 1.].map(|side| (x, side * ASIDE_M)))
        .map(|(x, z)| Hall {
            roof: Roof::Leaning(top),
            ..Hall::level([x - half, x + half], [z - half, z + half], LEVEL_M, SHAFT_M)
        })
        .collect()
}

fn mine() -> Mine {
    let mut halls = vec![slope(), gallery()];
    halls.extend(CROSSINGS.map(crossing));
    halls.extend(shafts());
    Mine {
        halls,
        porch: porch(&slope()),
        sky: f32::INFINITY,
    }
}

/// Where the slope comes up.
pub(in crate::world) fn mouth() -> crate::Mouth {
    let at = |x: f32| Vec3::new(x, slope().floor(x), 0.).as_dvec3();
    crate::Mouth {
        ends: [at(START_X), at(46.)],
        half_width_m: HALF_M + 1.,
        height_m: HEIGHT_M + 1.,
    }
}

pub(in crate::world) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let today = match s.phase? {
        "dug" => false,
        "dome" => true,
        _ => return None,
    };
    let yard = Yard {
        stone: if today { FLAGS } else { CUT },
        paved: if today { FLAGS } else { TRODDEN },
        trodden: TRODDEN,
        bank: TURF,
        bore: slope(),
        head: 6.2,
        hill: [3., 0.],
        far: 46.,
        walls: [1., 0.64, 4.],
    };
    yard.build(s);
    if today {
        dome(s);
    } else {
        camp(s);
    }
    if !s.full() {
        shut(s, DARK, &slope());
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
    flints(s);
    if today {
        ladders(s);
    } else {
        diggers_things(s);
    }
    lamps(s, today);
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

/// Level beds of chalk, rough where the picks bit.
fn bed(p: Vec3) -> f32 {
    let sway = 0.4 * noise(p * Vec3::new(0.07, 0., 0.07));
    0.5 * (2.8 * (p.y + sway)).sin() + 0.7 * noise(Vec3::new(0.3 * p.x, 0.9 * p.y, 0.3 * p.z))
}

/// Black lumps in rows along the walls: the biggest at the foot, where the digging stopped.
fn flints(s: &mut Site) {
    let part = s.m.part(FLINT);
    let mut lump = |c: Vec3, r: f32| {
        let half = Vec3::new(1.5 * r, 0.6 * r, 0.5 * r);
        crate::parts::block(part, c - half, c + half);
    };
    let skip = |x: f32, pad: f32| CROSSINGS.iter().any(|c| (x - c).abs() < pad);
    for (y, step, r) in [(0.35, 1.9, 0.34), (1.9, 2.6, 0.17), (3.1, 3.1, 0.12)] {
        let n = ((END_X - DOWN_X - 2.) / step) as usize;
        for i in 0..n {
            let x = DOWN_X + 1. + step * (i as f32 + 0.4 * noise(Vec3::new(i as f32, y, 0.)));
            if skip(x, 3.) {
                continue;
            }
            for side in [-1., 1.] {
                lump(Vec3::new(x, LEVEL_M + y, side * HALF_M), r);
            }
        }
    }
    for h in shafts() {
        let c = 0.5 * (h.lo + h.hi);
        let [half, top] = SHAFT_HALF_M;
        for k in 0..6 {
            let t = (0.3 + 1.9 * k as f32) / SHAFT_M;
            let z = c.z + (half + (top - half) * t) * (c.z.signum());
            for u in [-0.6, 0., 0.6] {
                lump(
                    Vec3::new(
                        c.x + u * (half + (top - half) * t),
                        LEVEL_M + t * SHAFT_M,
                        z,
                    ),
                    0.2,
                );
            }
        }
    }
}

/// A rope down each shaft, a basket at its foot, picks and blocks of flint ready to go up.
fn diggers_things(s: &mut Site) {
    let f = LEVEL_M;
    for (i, h) in shafts().into_iter().enumerate() {
        let c = 0.5 * (h.lo + h.hi);
        let foot = if i % 2 == 0 { f + 0.9 } else { f + 5. };
        s.beam(
            BASKET,
            Vec3::new(c.x, foot, c.z),
            Vec3::new(c.x, h.hi.y - 0.2, c.z),
            0.04,
        );
        s.post(
            BASKET,
            c.xz(),
            &[(0.3, foot - 0.8), (0.46, foot - 0.1), (0.4, foot)],
            8,
        );
        s.post(FLINT, c.xz(), &[(0.34, foot - 0.1), (0., foot + 0.2)], 6);
        for k in 0..4 {
            let p = Vec2::new(c.x - 2.2 + 0.7 * k as f32, c.z + 2.3 * c.z.signum());
            s.block(
                FLINT,
                [p.x, p.y, 0.6, 0.45],
                f - 0.05,
                f + 0.25 + 0.1 * (k % 2) as f32,
            );
        }
        // An antler pick against the wall.
        let a = Vec3::new(c.x + 2.4, f, c.z + 1.6);
        s.rod(ANTLER, a, a + Vec3::new(0.5, 1., 0.), 0.05);
        s.rod(
            ANTLER,
            a + Vec3::new(0.5, 1., 0.),
            a + Vec3::new(0.1, 1.2, 0.2),
            0.04,
        );
        // What they dug out they left behind them.
        s.post(
            CHALK[1],
            Vec2::new(c.x - 2., c.z - 2. * c.z.signum()),
            &[(1.3, f - 0.1), (0.7, f + 0.6), (0., f + 0.9)],
            7,
        );
    }
}

fn ladders(s: &mut Site) {
    for h in shafts() {
        let c = 0.5 * (h.lo + h.hi);
        let (lo, hi) = (LEVEL_M, h.hi.y - 0.2);
        for side in [-0.22, 0.22] {
            s.rod(
                LEAD,
                Vec3::new(c.x + side, lo, c.z),
                Vec3::new(c.x + side, hi, c.z),
                0.03,
            );
        }
        for k in 0..((hi - lo) / 0.4) as usize {
            let y = lo + 0.3 + 0.4 * k as f32;
            s.rod(
                LEAD,
                Vec3::new(c.x - 0.22, y, c.z),
                Vec3::new(c.x + 0.22, y, c.z),
                0.02,
            );
        }
        s.m.collide(
            Vec3::new(c.x, 0.5 * (lo + hi), c.z),
            Vec3::new(0.5, hi - lo, 0.1),
        );
    }
}

fn lamps(s: &mut Site, today: bool) {
    let (tint, reach) = if today {
        (BULB * 1.4, 10.)
    } else {
        (TALLOW * 1.4, 8.)
    };
    for h in shafts() {
        let c = 0.5 * (h.lo + h.hi);
        hang(
            s,
            &h,
            DAY * if today { 0.7 } else { 1.4 },
            c.with_y(h.hi.y - 1.4),
            15.,
        );
    }
    let way = gallery();
    for i in 0..5 {
        let x = 70. + 13. * i as f32;
        let mut near = way;
        near.lo.x = (x - 12.).max(way.lo.x);
        near.hi.x = (x + 12.).min(way.hi.x);
        hang(
            s,
            &near,
            tint,
            Vec3::new(x, LEVEL_M + HEIGHT_M - 0.8, 0.),
            reach,
        );
    }
    for x in CROSSINGS {
        for side in [-1., 1.] {
            hang(
                s,
                &crossing(x),
                tint,
                Vec3::new(x, LEVEL_M + 2.7, side * 8.),
                reach,
            );
        }
    }
    let way = slope();
    for i in 0..3 {
        let x = 30. + 13. * i as f32;
        hang(
            s,
            &way,
            tint,
            Vec3::new(x, way.floor(x) + HEIGHT_M - 1., 0.),
            reach,
        );
    }
}

/// The mouths of more shafts, each with its heap of chalk and a frame to haul from, and shelters where
/// the flints were chipped into axes.
fn camp(s: &mut Site) {
    for (i, [x, z]) in [
        [-14., 24.],
        [2., 30.],
        [16., 22.],
        [-8., -24.],
        [10., -30.],
        [-20., -33.],
        [24., -21.],
        [-24., 36.],
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let n = s.steps(12, 9, 6);
        s.post(CHALK[2], p, &[(2.4, 0.), (1.3, LOW)], n);
        s.post(DARK, p, &[(0.8, LOW - 0.1), (0.8, LOW + 0.06)], n);
        let heap = p + Vec2::new(4., 2.6);
        s.post(
            CHALK[1 + i % 2],
            heap,
            &[(3., 0.), (1.7, 1.1), (0., 1.9)],
            n,
        );
        if s.near() {
            for k in 0..3 {
                let a = TAU * k as f32 / 3.;
                let foot = p + 1.5 * Vec2::from_angle(a);
                s.beam(TIMBER, point(foot, 0.3), point(p, 3.6), 0.07);
            }
            s.rod(BASKET, point(p, 3.4), point(p, 0.6), 0.03);
            for k in 0..5 {
                let q = heap + 3.6 * Vec2::from_angle(1.3 * k as f32);
                s.block(FLINT, [q.x, q.y, 0.7, 0.5], 0., 0.5);
            }
        }
    }
    for [x, z, turn] in [[-22., 25., 0.3], [22., 34., -0.4], [-18., -24., 1.2]] {
        s.placed(Vec2::new(x, z), turn, |s| {
            s.ridged(HIDE, [0., 0., 5., 4.], 0.3, 2.4);
        });
    }
}

/// SILEX'S: a dark dome of wood over the old shafts, with nothing under it but grass and holes.
fn dome(s: &mut Site) {
    let c = Vec2::new(0., 34.);
    let (rows, cols) = (s.steps(8, 6, 4), s.steps(36, 24, 14));
    let at = |u: f32, v: f32, grow: f32| {
        let (sin, cos) = (TAU * v).sin_cos();
        let r = (0.5 * PI * u).cos().max(0.);
        let y = 0.2 + (7.4 + grow) * (0.5 * PI * u).sin();
        Vec3::new(
            c.x + (17. + grow) * r * cos,
            y,
            c.y + (13. + grow) * r * sin,
        )
    };
    s.shell(SHELL, rows, cols, |u, v| at(0.06 + 0.94 * u, v, 0.));
    if s.near() {
        for i in 0..cols {
            let v = i as f32 / cols as f32;
            for k in 0..4 {
                let u = |k: usize| 0.06 + 0.22 * k as f32;
                s.rod(TIMBER, at(u(k), v, 0.12), at(u(k + 1), v, 0.12), 0.09);
            }
        }
    }
    s.block(FLAGS, [0., 20.2, 5., 3.], 0., 3.4);
    s.light(
        PANE,
        Vec3::new(0., 0.4, 18.66),
        Vec2::NEG_Y,
        [3.4, 2.6],
        false,
    );
}

#[cfg(test)]
#[path = "spiennes_tests.rs"]
mod tests;
