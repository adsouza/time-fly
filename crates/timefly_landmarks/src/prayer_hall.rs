//! The Hall of Prayer for Good Harvests at the Temple of Heaven, on its three terraces: three
//! round roofs one over another, each on the ring of pillars that carries it. Four gilded
//! dragon-well pillars stand for the seasons, twelve red ones round them for the months and
//! twelve in the wall for the hours of the day, and the ceilings step up with them to a gilded
//! caisson over the round dragon-and-phoenix stone in the middle of the floor.
//!
//! In the hall's frame: `-x` south, where its three doors stand; `+x` the emperor's throne.

use std::f32::consts::{FRAC_PI_4, TAU};

use crate::prelude::*;

use super::castles::Colour;
use super::doors::Door;
use super::interiors::{Shell, drum, solid_box};
use super::models::{Lod, Model};
use super::ornament::{Faces, Panel, Quarter, lining};
use super::parts::{lathe_sides, shell_collide_round};

const RED: Colour = [157, 65, 45];
const LACQUER: Colour = [172, 48, 38];
const GOLD: Colour = [226, 176, 72];
const GREEN: Colour = [48, 116, 92];
const BLUE: Colour = [40, 84, 150];
const PAPER: Colour = [232, 210, 160];
const MARBLE: Colour = [226, 222, 208];
const PAVING: Colour = [112, 112, 108];
const PAVING_DARK: Colour = [92, 94, 92];

/// The terrace's top and the floor on it.
const TERRACE_M: f32 = 5.4;
const FLOOR_M: f32 = 5.55;
/// Sides of the wall, one between each two of its pillars; and the first corner's bearing, so
/// that a side faces south.
const BAYS: usize = 24;
const BAY: f32 = TAU / BAYS as f32;
const PHASE: f32 = -0.5 * BAY;
/// The three bays with doors, each clear of the inner pillars, and the doorways' half width and
/// head.
const DOORS: [usize; 3] = [10, 12, 14];
const DOOR_HALF_M: f32 = 1.15;
const DOOR_TOP_M: f32 = 10.6;
/// Each tier: its wall's outer radius, foot and head, and the top of its roof.
const TIERS: [[f32; 4]; 3] = [
    [12.1, 5.4, 12.4, 17.4],
    [9.5, 17.4, 20.9, 25.9],
    [6.9, 25.9, 29.4, 36.9],
];
/// How thick the walls are, and the ceiling of the ring inside each.
const WALL_M: f32 = 0.45;
const CEILING_M: [f32; 3] = [13.0, 21.5, 29.9];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The point at `turn` (radians) round the hall.
fn round(turn: f32, r: f32, y: f32) -> Vec3 {
    v(r * turn.cos(), y, r * turn.sin())
}

/// The hall near enough to enter, under roofs of `tiles` from the lowest up.
pub(super) fn hall(tiles: [Colour; 3], lod: Lod) -> Model {
    let mut m = Model::default();
    let n = if lod == Lod::Full { 48 } else { 24 };
    for (i, colour) in tiles.into_iter().enumerate() {
        walls(&mut m, i);
        roof(&mut m, i, colour, n);
        ceiling(&mut m, i, lod);
    }
    caisson(&mut m, lod);
    pillars(&mut m, lod);
    floor(&mut m, lod);
    throne(&mut m);
    if lod == Lod::Full {
        lattices(&mut m);
    }
    doors_and_lamps(&mut m);
    m
}

fn walls(m: &mut Model, i: usize) {
    let [r, foot, head, _] = TIERS[i];
    let shell = Shell {
        outer: RED,
        inner: LACQUER,
        edge: GOLD,
    };
    let open = DOORS.map(|bay| [bay as f32, DOOR_TOP_M]);
    let open: &[[f32; 2]] = if i == 0 { &open } else { &[] };
    // An upper wall comes down through the roof below it to the ceiling inside.
    let foot = if i == 0 {
        foot
    } else {
        CEILING_M[i - 1] - 0.25
    };
    let top = CEILING_M[i].max(head);
    drum(
        m,
        shell,
        Vec2::ZERO,
        BAYS,
        PHASE,
        [r - WALL_M, r],
        [foot, top],
        open,
    );
    // Painted tie-beams and gilded edging under the eaves.
    for (colour, out, y) in [
        ([54, 108, 104], 0.12, [head - 1.1, head - 0.4]),
        ([204, 163, 78], 0.17, [head - 0.42, head - 0.24]),
    ] {
        let r = (r + out) / (0.5 * BAY).cos();
        let ring = [(r - 0.1, y[0]), (r, y[0]), (r, y[1]), (r - 0.1, y[1])];
        lathe_sides(m.part(colour), Vec2::ZERO, &ring, BAYS, PHASE);
    }
}

/// A roof round the wall that rises through it: the tiles, and the eaves' underside.
fn roof(m: &mut Model, i: usize, tiles: Colour, n: usize) {
    let [r, _, eaves, top] = TIERS[i];
    let within = TIERS.get(i + 1).map_or(0.35, |t| t[0] - 0.3);
    let run = r + 2.4 - within;
    // Steeper as it climbs, like a tent's side.
    let slope: Vec<(f32, f32)> = [
        (0.0, 0.0),
        (0.03, 0.08),
        (0.3, 0.24),
        (0.62, 0.55),
        (1.0, 1.0),
    ]
    .iter()
    .map(|&(u, w)| (r + 2.4 - run * u, eaves + (top - eaves) * w))
    .collect();
    lathe_sides(m.round_part(tiles), Vec2::ZERO, &slope, n, 0.0);
    let under = [(r - 0.1, eaves), (r + 2.4, eaves)];
    lathe_sides(m.part(GREEN), Vec2::ZERO, &under, n, 0.0);
    for band in slope.windows(2) {
        let [(a, lo), (b, hi)] = [band[0], band[1]];
        for k in 0..16 {
            let turn = [k as f32, k as f32 + 1.0].map(|k| k * TAU / 16.0);
            shell_collide_round(
                m,
                Vec2::ZERO,
                turn,
                ((b - 0.2).max(0.0), a, lo),
                ((b - 0.2).max(0.0), a, hi),
                TAU / n as f32,
            );
        }
    }
    if i == 2 {
        let finial = [(0.8, top), (0.75, top + 0.6), (0.12, top + 1.7)];
        super::castles::round(m, GOLD, Vec2::ZERO, &finial, 12);
    }
}

/// The painted ceiling of the ring inside tier `i`'s wall, up to the next ring of pillars, and
/// the bands of painted beams under it.
fn ceiling(m: &mut Model, i: usize, lod: Lod) {
    let r = TIERS[i][0] - WALL_M + 0.05;
    // Ending within the next tier's wall, not on its face.
    let within = TIERS.get(i + 1).map_or(CAISSON_M, |t| t[0] - WALL_M + 0.08);
    let y = CEILING_M[i];
    let cells = [BAYS, if lod == Lod::Full { 3 } else { 1 }];
    let at = |u: f32, w: f32| round(PHASE + TAU * u, r + (within - r) * w, y);
    lining(m, cells, &at, Faces::Toward(Vec3::ZERO), &coffer);
    for k in 0..16 {
        let turn = [k as f32, k as f32 + 1.0].map(|k| k * TAU / 16.0);
        let ring = |y: f32| (within, r, y);
        shell_collide_round(
            m,
            Vec2::ZERO,
            turn,
            ring(y),
            ring(y + 0.5),
            TAU / BAYS as f32,
        );
    }
    if lod != Lod::Full {
        return;
    }
    let face = r - 0.12;
    let beam = |u: f32, w: f32| round(PHASE + TAU * u, face, y - 1.5 + 1.5 * w);
    lining(m, [2 * BAYS, 2], &beam, Faces::Toward(Vec3::Y * y), &beams);
}

/// A coffer's lozenge of blue on green with gold between.
fn coffer(k: usize, j: usize, q: Quarter) -> Colour {
    match (q, (k + j) % 2) {
        (Quarter::Foot | Quarter::Head, 0) => GREEN,
        (Quarter::Foot | Quarter::Head, _) => BLUE,
        _ => GOLD,
    }
}

/// The painted beams: green and blue by turns, edged in gold.
fn beams(k: usize, j: usize, q: Quarter) -> Colour {
    match (q, j) {
        (Quarter::Foot, 0) | (Quarter::Head, 1) => GOLD,
        _ if (k + j).is_multiple_of(2) => BLUE,
        _ => GREEN,
    }
}

/// The caisson's radius, where it opens in the highest ceiling.
const CAISSON_M: f32 = 3.4;

/// The gilded well over the middle of the hall: rings of brackets rising to the dragon.
fn caisson(m: &mut Model, lod: Lod) {
    let y = CEILING_M[2];
    let rows = if lod == Lod::Full { 6 } else { 2 };
    let at = |u: f32, w: f32| {
        let r = CAISSON_M * (1.0 - 0.72 * w);
        round(
            PHASE + TAU * u,
            r,
            y + 2.2 * (1.0 - (1.0 - w).powi(2)).sqrt(),
        )
    };
    lining(
        m,
        [24, rows],
        &at,
        Faces::Toward(Vec3::Y * y),
        &|k, j, q| match q {
            Quarter::Foot | Quarter::Head => GOLD,
            _ if (k + j).is_multiple_of(2) => BLUE,
            _ => GREEN,
        },
    );
    let crown = Panel::ceiling(v(0.0, y + 2.18, 0.0), Vec3::X);
    crown.star(m, GOLD, 0.0, Vec2::ZERO, [0.98, 0.98], 12);
    crown.star(m, LACQUER, 0.03, Vec2::ZERO, [0.35, 0.8], 8);
    m.collide(v(0.0, y + 2.6, 0.0), v(4.4, 0.8, 4.4));
}

/// One pillar with its box, red, standing in a stone base.
fn pillar(m: &mut Model, turn: f32, [ring, r]: [f32; 2], top: f32, n: usize) {
    let c = round(turn, ring, 0.0);
    let c = Vec2::new(c.x, c.z);
    let shaft = [(r, FLOOR_M), (r, top)];
    lathe_sides(m.round_part(LACQUER), c, &shaft, n, 0.0);
    let base = [
        (1.5 * r, FLOOR_M),
        (1.4 * r, FLOOR_M + 0.25),
        (r, FLOOR_M + 0.3),
    ];
    lathe_sides(m.part(MARBLE), c, &base, n, 0.0);
    m.collide(
        v(c.x, 0.5 * (FLOOR_M + top), c.y),
        v(1.8 * r, top - FLOOR_M, 1.8 * r),
    );
}

fn pillars(m: &mut Model, lod: Lod) {
    let n = if lod == Lod::Full { 16 } else { 8 };
    for k in 0..BAYS {
        // In the wall, at every other corner a whole one.
        let turn = PHASE + BAY * k as f32;
        pillar(m, turn, [TIERS[0][0] - WALL_M, 0.34], CEILING_M[0], n / 2);
    }
    for k in 0..12 {
        let turn = BAY + 2.0 * BAY * k as f32;
        pillar(m, turn, [9.0, 0.42], CEILING_M[1], n);
    }
    for k in 0..4 {
        let turn = FRAC_PI_4 + TAU * 0.25 * k as f32;
        pillar(m, turn, [DRAGON_M[0], DRAGON_M[1]], DRAGON_M[2], n);
        if lod == Lod::Full {
            let c = round(turn, DRAGON_M[0], 0.0);
            let at = |u: f32, w: f32| {
                let y = FLOOR_M + 0.7 + (DRAGON_M[2] - FLOOR_M - 1.6) * w;
                c + round(TAU * (u + 0.25 * w), DRAGON_M[1] + 0.03, y)
            };
            gilding(m, &at, c);
        }
    }
    // The round beam the four carry, and the short posts from it to the highest ceiling.
    let y = [DRAGON_M[2], DRAGON_M[2] + 0.9];
    let shell = Shell {
        outer: GREEN,
        inner: BLUE,
        edge: GOLD,
    };
    let ring = [DRAGON_M[0] - 0.4, DRAGON_M[0] + 0.4];
    drum(m, shell, Vec2::ZERO, BAYS, PHASE, ring, y, &[]);
    for k in 0..8 {
        let c = round(0.5 * FRAC_PI_4 + FRAC_PI_4 * k as f32, DRAGON_M[0], 0.0);
        let foot = v(c.x - 0.22, y[1], c.z - 0.22);
        solid_box(m, LACQUER, foot, v(c.x + 0.22, CEILING_M[2], c.z + 0.22));
    }
}

/// The dragon-well pillars: the ring they stand on, their radius and their top.
const DRAGON_M: [f32; 3] = [4.9, 0.6, 24.6];

/// Gold scrolls winding up a pillar at `c`.
fn gilding(m: &mut Model, at: &dyn Fn(f32, f32) -> Vec3, c: Vec3) {
    let scrolls = |k: usize, j: usize, q: Quarter| match q {
        Quarter::Foot | Quarter::Back if !(k + 2 * j).is_multiple_of(3) => GOLD,
        _ => LACQUER,
    };
    for j in 0..26 {
        let part = |u: f32, w: f32| at(u, (j as f32 + w) / 26.0);
        let axis = c + Vec3::Y * at(0.0, (j as f32 + 0.5) / 26.0).y;
        lining(m, [10, 1], &part, Faces::Away(axis), &|k, _, q| {
            scrolls(k, j, q)
        });
    }
}

/// Rings of dark paving round the dragon-and-phoenix stone.
fn floor(m: &mut Model, lod: Lod) {
    let r = TIERS[0][0] - 0.1;
    let rows = if lod == Lod::Full { 9 } else { 3 };
    let at = |u: f32, w: f32| round(PHASE + TAU * u, 1.0 + (r - 1.0) * w, FLOOR_M);
    lining(
        m,
        [BAYS, rows],
        &at,
        Faces::Toward(Vec3::Y * 50.0),
        &|k, j, _| {
            if (k + j) % 2 == 0 {
                PAVING
            } else {
                PAVING_DARK
            }
        },
    );
    let stone = Panel::floor(v(0.0, FLOOR_M, 0.0), Vec3::X);
    stone.star(m, MARBLE, 0.0, Vec2::ZERO, [1.03, 1.03], 12);
    stone.star(m, [168, 158, 146], 0.02, Vec2::ZERO, [0.4, 0.8], 7);
    for k in 0..8 {
        let turn = FRAC_PI_4 * k as f32;
        let (s, c) = (turn.sin().abs(), turn.cos().abs());
        let size = v(9.0 * c + 9.2 * s, FLOOR_M - TERRACE_M, 9.0 * s + 9.2 * c);
        m.collide(
            v(0.0, 0.5 * (FLOOR_M + TERRACE_M), 0.0),
            size * v(2.4, 1.0, 2.4) * 0.5,
        );
    }
}

/// The throne of the god of heaven under its canopy to the north, before a gilded screen, and
/// the tables for the offerings.
fn throne(m: &mut Model) {
    let y = FLOOR_M;
    solid_box(m, MARBLE, v(5.9, y, -2.2), v(9.0, y + 0.7, 2.2));
    solid_box(m, GOLD, v(7.0, y + 0.7, -0.8), v(8.0, y + 1.5, 0.8));
    solid_box(m, LACQUER, v(8.3, y + 0.7, -1.9), v(8.5, y + 4.2, 1.9));
    let screen = Panel::wall(v(8.3, y + 0.7, 0.0), Vec3::NEG_X);
    let at = |u: f32, w: f32| screen.point(Vec2::new(3.4 * u - 1.7, 0.2 + 3.1 * w));
    let at = |u: f32, w: f32| at(u, w) - Vec3::X * 0.03;
    lining(
        m,
        [6, 5],
        &at,
        Faces::Toward(Vec3::Y * y),
        &|k, j, q| match q {
            Quarter::Foot | Quarter::Head => GOLD,
            _ if (k + j).is_multiple_of(2) => BLUE,
            _ => LACQUER,
        },
    );
    for z in [-3.2, 3.2] {
        let (lo, hi) = (v(3.6, y, z - 1.1), v(4.5, y + 0.9, z + 1.1));
        solid_box(m, LACQUER, lo, hi);
        solid_box(m, GOLD, v(3.5, y + 0.9, z - 1.2), v(4.6, y + 1.0, z + 1.2));
    }
}

/// The lattice doors and transoms between the wall's pillars, papered inside and dark without.
fn lattices(m: &mut Model) {
    for bay in 0..BAYS {
        let turn = BAY * bay as f32;
        let out = round(turn, 1.0, 0.0);
        let doorway = DOORS.contains(&bay);
        let foot = if doorway {
            DOOR_TOP_M + 0.35
        } else {
            FLOOR_M + 1.2
        };
        for (r, way, field, bars) in [
            (TIERS[0][0] - WALL_M, -out, PAPER, LACQUER),
            (TIERS[0][0], out, [80, 72, 64], [156, 94, 65]),
        ] {
            let p = Panel::wall(out * r, way);
            let mut tiers = vec![[foot, 11.2]];
            if !doorway {
                tiers = vec![[foot, 9.6], [9.9, 11.2]];
            }
            for [y0, y1] in tiers {
                p.fill(m, field, 0.02, Vec2::new(-1.05, y0), Vec2::new(1.05, y1));
                for k in -2..=2 {
                    let x = 0.42 * k as f32;
                    p.fill(
                        m,
                        bars,
                        0.04,
                        Vec2::new(x - 0.045, y0),
                        Vec2::new(x + 0.045, y1),
                    );
                }
                let rows = ((y1 - y0) / 0.6).round() as usize;
                for k in 1..rows {
                    let y = y0 + (y1 - y0) * k as f32 / rows as f32;
                    p.fill(
                        m,
                        bars,
                        0.05,
                        Vec2::new(-1.05, y - 0.04),
                        Vec2::new(1.05, y + 0.04),
                    );
                }
            }
        }
    }
}

fn doors_and_lamps(m: &mut Model) {
    let r = TIERS[0][0] - 0.5 * WALL_M;
    for bay in DOORS {
        let at = round(BAY * bay as f32, r, 0.0);
        let door = Door {
            at: Vec2::new(at.x, at.z),
            inward: -Vec2::new(at.x, at.z).normalize(),
            half_m: DOOR_HALF_M,
            y: [FLOOR_M, DOOR_TOP_M],
            colour: LACQUER,
        };
        m.hang_door(door);
        if bay == DOORS[1] {
            m.light_doorway(&door);
        }
    }
    let r = TIERS[0][0] - 0.3;
    let hall = [v(-r, 5.0, -r), v(r, CEILING_M[2] + 2.5, r)];
    m.light(v(0.0, 21.0, 0.0), 9.0, hall);
    m.light(v(0.0, 28.3, 0.0), 4.0, hall);
    for k in 0..6 {
        let turn = TAU / 6.0 * (k as f32 + 0.5);
        m.light(round(turn, 6.9, 10.4), 5.0, hall);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits, top_near};

    #[test]
    fn the_fly_rises_from_the_doors_to_the_caisson() {
        let m = hall([BLUE; 3], Lod::Full);
        let c = &m;
        assert_eq!(blocked(c, v(-16.0, 8.0, 0.0), v(4.5, 8.0, 0.0)), None);
        assert_eq!(blocked(c, v(0.0, 6.0, 0.0), v(0.0, 31.6, 0.0)), None);
        // Up beside the dragon-well pillars into the second tier.
        assert_eq!(blocked(c, v(0.0, 8.0, 7.2), v(0.0, 21.0, 7.2)), None);
        for p in [
            v(0.0, 8.0, 11.9),
            v(0.0, 19.0, 9.3),
            v(0.0, 28.0, 6.7),
            v(0.0, 34.0, 0.0),
            v(10.6, 13.3, 0.0),
        ] {
            assert!(hits(&m.colliders, p, 0.2), "{p} is open");
        }
    }

    #[test]
    fn each_roof_meets_the_wall_that_rises_through_it() {
        let m = hall([BLUE; 3], Lod::Mid);
        for (i, r) in [(0, 9.4), (1, 6.8)] {
            let top = TIERS[i][3];
            let near = top_near(&m, r, 0.0, 0.4);
            assert!(near >= top - 0.2, "tier {i}: {near} under {top}");
        }
        assert!((top_near(&m, 0.0, 0.0, 1.0) - 38.6).abs() < 0.1);
    }
}
