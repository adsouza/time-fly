//! The Hall of Supreme Harmony, the greatest of the Forbidden City's: seventy-two pillars in six
//! rows under a double-eaved hipped roof. Within, in the middle, six pillars gilded with dragons
//! stand about the Dragon Throne on its platform, under a sunk ceiling where a coiled dragon
//! holds a cluster of mirrored balls.
//!
//! In the hall's own frame `x` runs from the front (south) to the back and `z` along it, with
//! the middle of the front wall's foot line at the origin; `y` is the palace's.

use std::f32::consts::PI;

use crate::prelude::*;

use super::imperial::{MARBLE, RED, Roof, YELLOW, corners, grow, hexa, roof};
use super::interiors::{column, deco_box, polygon, solid_box, wall};
use super::models::{Lod, Model};
use super::ornament::{Faces, Panel, Quarter, lining};
use super::parts::{face, lathe_sides};

type Colour = [u8; 3];
const LACQUER: Colour = [140, 34, 28];
const GOLD: Colour = [212, 164, 62];
const OLD_GOLD: Colour = [168, 120, 44];
const SCALE: Colour = [134, 78, 34];
const AZURE: Colour = [42, 78, 128];
const JADE: Colour = [48, 112, 92];
const INK: Colour = [30, 40, 58];
const BRICK: Colour = [92, 90, 86];
const BRICK_DARK: Colour = [80, 78, 76];
const CARPET: Colour = [164, 54, 40];
const PAPER: Colour = [232, 206, 150];
const SILVER: Colour = [206, 214, 218];
const CLOISONNE: Colour = [46, 108, 140];

/// The hall's depth and half its length.
const DEPTH: f32 = 36.6;
const HALF: f32 = 31.75;
/// The terrace's top, the floor, the lower eaves, where their skirt meets the upper walls, the
/// upper eaves and the ridge.
const TERRACE: f32 = 8.13;
const FLOOR: f32 = 8.3;
const SKIRT: f32 = 18.63;
const SKIRT_TOP: f32 = 21.63;
const EAVES: f32 = 27.13;
const RIDGE: f32 = 35.05;
/// The ceilings: of the aisles under the lower eaves, and of the hall.
const LOW: f32 = 18.0;
const HIGH: f32 = 22.3;
/// The pillars' six rows, from the front, and their lines on one side of the middle.
const ROWS: [f32; 6] = [1.2, 5.6, 13.0, 24.0, 31.2, 35.7];
const LINES: [f32; 6] = [4.22, 9.78, 15.34, 20.9, 26.46, 30.6];
const PILLAR: f32 = 0.53;
/// The upper storey's walls stand this far in from the lower ones' faces.
const SET_IN: f32 = 3.2;
/// The front wall and the solid ones behind and at the ends.
const FRONT: [f32; 2] = [5.3, 5.9];
const THICK: f32 = 1.4;
/// Half a doorway and its head.
const DOOR: [f32; 2] = [1.6, 13.6];
/// The sunk ceiling: its middle, half its side and its crown.
const CAISSON: [f32; 3] = [23.0, 3.1, 25.2];
/// The throne's platform: front, back, half its width and its top.
const DAIS: [f32; 4] = [18.6, 28.4, 3.5, 10.3];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn full(lod: Lod) -> bool {
    lod == Lod::Full
}

/// The hall near enough to enter.
pub(super) fn hall(lod: Lod) -> Model {
    let mut m = Model::default();
    walls(&mut m);
    roofs(&mut m);
    front(&mut m, lod);
    pillars(&mut m, lod);
    ceilings(&mut m, lod);
    caisson(&mut m, lod);
    floor(&mut m, lod);
    dais(&mut m);
    throne(&mut m);
    vessels(&mut m, lod);
    doors_and_lamps(&mut m);
    m
}

fn walls(m: &mut Model) {
    let inner = HALF - THICK;
    let y = [TERRACE, SKIRT];
    let back = [DEPTH - THICK, DEPTH];
    wall(
        m,
        RED,
        false,
        [-HALF, HALF],
        back,
        y,
        &[[-DOOR[0], DOOR[0], DOOR[1]]],
    );
    for z in [[-HALF, -inner], [inner, HALF]] {
        // The veranda's ends stay open.
        wall(m, RED, true, [FRONT[0], back[0]], z, y, &[]);
    }
    let doorways =
        [-LINES[1] + 2.78, 0., LINES[1] - 2.78].map(|z| [z - DOOR[0], z + DOOR[0], DOOR[1]]);
    wall(m, LACQUER, false, [-inner, inner], FRONT, y, &doorways);
    // The upper storey, over the skirt, down to the hall's ceiling.
    let (x0, x1, z) = (SET_IN, DEPTH - SET_IN, HALF - SET_IN);
    let y = [SKIRT, EAVES];
    for x in [[x0, x0 + 0.8], [x1 - 0.8, x1]] {
        wall(m, RED, false, [-z, z], x, y, &[]);
    }
    for z in [[-z, 0.8 - z], [z - 0.8, z]] {
        wall(m, RED, true, [x0 + 0.8, x1 - 0.8], z, y, &[]);
    }
    solid_box(m, BRICK, v(0., TERRACE - 0.1, -HALF), v(DEPTH, FLOOR, HALF));
}

/// The skirt of tiles over the lower eaves, the great hipped roof and the ridge's two dragons.
fn roofs(m: &mut Model) {
    let rect = [0., -HALF, DEPTH, HALF];
    let upper = grow(rect, -SET_IN);
    let (lo, hi) = (
        corners(grow(rect, 3.2), SKIRT),
        corners(grow(upper, 0.2), SKIRT),
    );
    let up = Vec3::Y * (SKIRT_TOP - SKIRT);
    for k in 0..4 {
        let j = (k + 1) % 4;
        let head = [hi[k], hi[j], hi[j], hi[k]].map(|p| p + up);
        hexa(m.part(YELLOW), [lo[k], lo[j], hi[j], hi[k]], head);
        let (a, b) = (
            lo[k].min(lo[j]).min(hi[k]).min(hi[j]),
            lo[k].max(lo[j]).max(hi[k]).max(hi[j]),
        );
        m.collide(0.5 * (a + b) + Vec3::Y * 0.6, b - a + Vec3::Y * 1.2);
    }
    let eaves = grow(upper, 1.4);
    roof(m.part(YELLOW), eaves, EAVES, RIDGE, Roof::Hip);
    let steps = 5;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let r = grow(eaves, -0.5 * (eaves[2] - eaves[0]) * t);
        let y = [t, t + 1. / steps as f32].map(|t| EAVES + (RIDGE - EAVES) * t);
        m.collide(
            v(0.5 * (r[0] + r[2]), 0.5 * (y[0] + y[1]), 0.),
            v(r[2] - r[0], y[1] - y[0], r[3] - r[1]),
        );
    }
    let mid = 0.5 * DEPTH;
    for s in [-1.0f32, 1.] {
        let z = s * 13.6;
        let (lo, hi) = (
            v(mid - 0.4, RIDGE - 1.2, z - 0.9),
            v(mid + 0.4, RIDGE - 0.05, z + 0.9),
        );
        deco_box(m, YELLOW, lo, hi);
    }
    // The brackets under both eaves, painted green and blue, over red and gilded beams.
    for (r, y) in [(rect, SKIRT), (upper, EAVES)] {
        for (at, out, half) in [
            (v(r[0], y, 0.), Vec3::NEG_X, r[3]),
            (v(r[2], y, 0.), Vec3::X, r[3]),
            (v(mid, y, r[1]), Vec3::NEG_Z, 0.5 * (r[2] - r[0])),
            (v(mid, y, r[3]), Vec3::Z, 0.5 * (r[2] - r[0])),
        ] {
            let p = Panel::wall(at, out);
            p.tiles(
                m,
                [v2(-half, -1.1), v2(half, -0.05)],
                1.05,
                &|k, _, q| match (k % 2, q) {
                    (_, Quarter::Head) => GOLD,
                    (0, _) => AZURE,
                    _ => JADE,
                },
            );
        }
    }
    // The name over the middle door.
    let p = Panel::wall(v(SET_IN, 0., 0.), Vec3::NEG_X);
    for (w, y, lift, c) in [
        (1.5, [21.9, 26.0], 0.25, GOLD),
        (1.15, [22.25, 25.65], 0.28, AZURE),
    ] {
        p.fill(m, c, lift, v2(-w, y[0]), v2(w, y[1]));
    }
    for y in [24.7, 23.6, 22.5] {
        p.fill(m, GOLD, 0.3, v2(-0.45, y + 0.36), v2(0.45, y + 0.46));
        p.fill(m, GOLD, 0.3, v2(-0.06, y), v2(0.06, y + 0.8));
        p.fill(m, GOLD, 0.3, v2(-0.35, y + 0.05), v2(0.35, y + 0.13));
    }
}

/// The lattice doors and windows of the front, from without and within.
fn front(m: &mut Model, lod: Lod) {
    for (x, out) in [(FRONT[0], Vec3::NEG_X), (FRONT[1], Vec3::X)] {
        let p = Panel::wall(v(x, 0., 0.), out);
        for i in 0..11 {
            let bay = |k: usize| if k <= 5 { -LINES[5 - k] } else { LINES[k - 6] };
            let (a, b) = (bay(i) + PILLAR, bay(i + 1) - PILLAR);
            let door = [3, 4, 5, 6, 7].contains(&i) && (4..=6).contains(&i);
            // A transom over every bay, and leaves beside the open doors.
            let mid = 0.5 * (a + b);
            leaves(m, &p, [a, b], [DOOR[1] + 0.3, 16.6], lod);
            if door {
                for [a, b] in [[a, mid - DOOR[0] - 0.1], [mid + DOOR[0] + 0.1, b]] {
                    if b - a > 0.5 {
                        leaves(m, &p, [a, b], [FLOOR + 0.2, DOOR[1]], lod);
                    }
                }
            } else {
                leaves(m, &p, [a, b], [FLOOR + 0.2, DOOR[1]], lod);
            }
        }
    }
}

/// A row of leaves between `a` and `b`: gilded lattice over paper, and a carved panel below.
fn leaves(m: &mut Model, p: &Panel, [a, b]: [f32; 2], [y0, y1]: [f32; 2], lod: Lod) {
    let n = ((b - a) / 1.2).round().max(1.) as usize;
    let wide = (b - a) / n as f32;
    let tall = y1 - y0 > 3.5;
    let sill = if tall { y0 + 1.7 } else { y0 + 0.12 };
    for i in 0..n {
        let x = [a + wide * i as f32 + 0.1, a + wide * (i + 1) as f32 - 0.1];
        let pane = [
            v2(x[0], sill),
            v2(x[1], sill),
            v2(x[1], y1 - 0.12),
            v2(x[0], y1 - 0.12),
        ];
        let out = p.right.cross(p.up);
        face(
            m.glass_part(PAPER),
            &pane.map(|q| p.point(q) + out * 0.03),
            out,
        );
        if tall {
            p.fill(m, GOLD, 0.04, v2(x[0], y0 + 0.1), v2(x[1], sill - 0.2));
            p.fill(
                m,
                LACQUER,
                0.05,
                v2(x[0] + 0.08, y0 + 0.18),
                v2(x[1] - 0.08, sill - 0.28),
            );
            p.star(
                m,
                GOLD,
                0.06,
                v2(0.5 * (x[0] + x[1]), 0.5 * (y0 + sill) - 0.05),
                [0.16, 0.32],
                6,
            );
        }
        if lod != Lod::Full {
            continue;
        }
        let rows = ((y1 - sill) / 0.62) as usize;
        for k in 1..=rows {
            let y = sill + (y1 - 0.12 - sill) * k as f32 / (rows + 1) as f32;
            p.fill(m, LACQUER, 0.05, v2(x[0], y - 0.03), v2(x[1], y + 0.03));
        }
        for u in [0.33, 0.67] {
            let u = x[0] + (x[1] - x[0]) * u;
            p.fill(
                m,
                LACQUER,
                0.05,
                v2(u - 0.025, sill),
                v2(u + 0.025, y1 - 0.12),
            );
        }
    }
}

/// Whether the pillar in row `r` on line `l` is one of the six gilded ones.
fn gilded(r: usize, l: usize) -> bool {
    l == 0 && (2..=4).contains(&r)
}

fn pillars(m: &mut Model, lod: Lod) {
    let n = if full(lod) { 14 } else { 8 };
    for (r, x) in ROWS.into_iter().enumerate() {
        for (l, z) in LINES.into_iter().enumerate() {
            for z in [-z, z] {
                let inside = (2..=4).contains(&r) && l < 5;
                let top = if inside { HIGH } else { LOW };
                let c = v2(x, z);
                let coat = if gilded(r, l) { GOLD } else { LACQUER };
                column(m, coat, c, PILLAR, [FLOOR, top], n);
                let base = [(0.85, FLOOR), (0.75, FLOOR + 0.18), (0.55, FLOOR + 0.25)];
                lathe_sides(m.part(BRICK_DARK), c, &base, n, 0.);
                if gilded(r, l) {
                    dragon(m, c, lod);
                } else {
                    // The beam's painted sleeve.
                    let y = top - 2.4;
                    let band = [(PILLAR + 0.02, y), (PILLAR + 0.02, y + 0.9)];
                    lathe_sides(m.part(JADE), c, &band, n, 0.);
                }
            }
        }
    }
}

/// A dragon in relief wound up a gilded pillar over waves.
fn dragon(m: &mut Model, c: Vec2, lod: Lod) {
    let cells = if full(lod) { [4, 72] } else { [3, 30] };
    let coil = |u: f32, w: f32| {
        let turn = 2. * PI * (2.6 * w + 0.5 * (u - 0.5) * 0.16);
        // A belly that swells and thins toward the tail.
        let half = 0.55 * (PI * (0.08 + 0.84 * w)).sin();
        let bulge = 0.10 * (PI * u).sin();
        let d = Vec2::from_angle(turn) * (PILLAR + 0.02 + bulge);
        v(
            c.x + d.x,
            FLOOR + 1.9 + 10.2 * w + half * (2. * u - 1.),
            c.y + d.y,
        )
    };
    let part = |k: usize, of: usize| k as f32 / of as f32;
    for j in 0..cells[1] {
        for i in 0..cells[0] {
            let p = |a: usize, b: usize| coil(part(i + a, cells[0]), part(j + b, cells[1]));
            let quad = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
            let mid = 0.25 * quad.iter().sum::<Vec3>();
            let out = v(mid.x - c.x, 0., mid.z - c.y);
            let tint = if j.is_multiple_of(2) { SCALE } else { OLD_GOLD };
            face(m.part(tint), &[quad[0], quad[1], quad[2]], out);
            face(m.part(tint), &[quad[0], quad[2], quad[3]], out);
        }
    }
    let waves = |u: f32, w: f32| {
        let d = Vec2::from_angle(2. * PI * u) * (PILLAR + 0.03);
        v(c.x + d.x, FLOOR + 0.3 + 1.3 * w, c.y + d.y)
    };
    let axis = v(c.x, FLOOR + 1., c.y);
    lining(
        m,
        [10, 2],
        &waves,
        Faces::Away(axis),
        &|k, _, q| match (k % 2, q) {
            (_, Quarter::Head) => GOLD,
            (0, _) => AZURE,
            _ => JADE,
        },
    );
}

/// Coffers over the whole hall, green and blue with gilded roundels, between painted beams.
fn ceilings(m: &mut Model, lod: Lod) {
    let (x0, x1) = (FRONT[1], ROWS[4] + 0.6);
    let z = LINES[4] + 0.6;
    let [cx, half, _] = CAISSON;
    let c = v2(cx, 0.);
    // The hall's ceiling, whole but for the caisson, up to the roof.
    for (lo, hi) in [
        (v2(x0, -z), v2(cx - half, z)),
        (v2(cx + half, -z), v2(x1, z)),
        (v2(cx - half, -z), v2(cx + half, -half)),
        (v2(cx - half, half), v2(cx + half, z)),
    ] {
        solid_box(m, LACQUER, v(lo.x, HIGH, lo.y), v(hi.x, HIGH + 0.5, hi.y));
        coffers(m, HIGH, [lo, hi], lod);
    }
    // The aisles' ceilings, under the skirt; walls fall from the high one to them.
    let edge = HALF - 0.2;
    for (lo, hi) in [
        (v2(0.2, -edge), v2(FRONT[1], edge)),
        (v2(x1, -edge), v2(DEPTH - 0.2, edge)),
        (v2(x0, -edge), v2(x1, -z)),
        (v2(x0, z), v2(x1, edge)),
    ] {
        solid_box(m, LACQUER, v(lo.x, LOW, lo.y), v(hi.x, SKIRT + 0.1, hi.y));
        coffers(m, LOW, [lo, hi], lod);
    }
    let y = [LOW, HIGH + 0.5];
    wall(m, LACQUER, false, [-z, z], [x0 - 0.6, x0], y, &[]);
    wall(m, LACQUER, false, [-z, z], [x1, x1 + 0.6], y, &[]);
    for z in [[-z - 0.6, -z], [z, z + 0.6]] {
        wall(m, LACQUER, true, [x0, x1], z, y, &[]);
    }
    beams(m, c, z);
}

fn coffers(m: &mut Model, y: f32, [lo, hi]: [Vec2; 2], lod: Lod) {
    let mid = 0.5 * (lo + hi);
    let p = Panel::ceiling(v(mid.x, y, mid.y), Vec3::X);
    // On this panel `right` runs along the hall.
    let half = 0.5 * v2(hi.y - lo.y, hi.x - lo.x);
    let cell = if full(lod) { 1.35 } else { 2.7 };
    p.fill(m, JADE, 0.02, -half, half);
    let n = (2. * half / cell).round().max(Vec2::ONE);
    let step = 2. * half / n;
    for i in 0..n.x as usize {
        for j in 0..n.y as usize {
            let c = -half + step * (v2(i as f32, j as f32) + 0.5);
            let d = step * 0.4;
            p.fill(m, AZURE, 0.04, c - d, c + d);
            if full(lod) {
                let r = 0.3 * step.min_element();
                let ring: Vec<Vec2> = polygon(c, 6, r * 0.87, 0.);
                p.paint(m, GOLD, 0.06, &ring);
            }
        }
    }
}

/// Painted beams from pillar to pillar.
fn beams(m: &mut Model, c: Vec2, z: f32) {
    let mut beam = |on_z: bool, at: f32, [a, b]: [f32; 2], y: f32| {
        for (y0, y1, half, colour) in [
            (y, y + 0.35, 0.32, JADE),
            (y + 0.35, y + 0.95, 0.36, AZURE),
            (y + 0.95, y + 1.05, 0.38, GOLD),
        ] {
            let (lo, hi) = if on_z {
                (v(at - half, y0, a), v(at + half, y1, b))
            } else {
                (v(a, y0, at - half), v(b, y1, at + half))
            };
            deco_box(m, colour, lo, hi);
        }
    };
    for x in [ROWS[2], ROWS[3], ROWS[4]] {
        beam(true, x, [-z, -c.y - LINES[0]], HIGH - 1.6);
        beam(true, x, [c.y + LINES[0], z], HIGH - 1.6);
    }
    beam(true, ROWS[2], [-LINES[0], LINES[0]], HIGH - 1.6);
    beam(true, ROWS[4], [-LINES[0], LINES[0]], HIGH - 1.6);
    for l in &LINES[..5] {
        for z in [-l, *l] {
            beam(false, z, [FRONT[1], ROWS[4]], HIGH - 1.6);
            beam(false, z, [ROWS[0], FRONT[0]], LOW - 1.3);
        }
    }
    beam(true, ROWS[0], [-LINES[5], LINES[5]], LOW - 1.3);
}

/// The sunk ceiling over the throne: a square well, an octagon in it and a round one in that,
/// where the dragon lies coiled over the Xuanyuan mirror.
fn caisson(m: &mut Model, lod: Lod) {
    let [cx, half, top] = CAISSON;
    let c = v2(cx, 0.);
    let at = v(cx, 0., 0.);
    for (a, b) in [
        (v2(-1., 0.), v2(0., 1.)),
        (v2(1., 0.), v2(0., 1.)),
        (v2(0., -1.), v2(1., 0.)),
        (v2(0., 1.), v2(1., 0.)),
    ] {
        let (lo, hi) = (a * half - b * half, a * (half + 0.4) + b * half);
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        solid_box(
            m,
            OLD_GOLD,
            at + v(lo.x, HIGH - 0.2, lo.y),
            at + v(hi.x, top, hi.y),
        );
    }
    let lid = Panel::ceiling(v(cx, top, 0.), Vec3::X);
    solid_box(
        m,
        OLD_GOLD,
        v(cx - half, top, -half),
        v(cx + half, top + 0.4, half),
    );
    lid.tiles(
        m,
        [Vec2::splat(-half), Vec2::splat(half)],
        0.8,
        &|k, j, q| match ((k + j) % 2, q) {
            (0, Quarter::Foot | Quarter::Head) => GOLD,
            (0, _) => JADE,
            _ => OLD_GOLD,
        },
    );
    // The octagon and the round well, each hung a little lower than the one within it.
    let n = if full(lod) { 32 } else { 16 };
    let mut ring =
        |r: [f32; 2], y: [f32; 2], sides: usize, phase: f32, colour: Colour, rim: Colour| {
            let profile = [(r[0], y[1]), (r[0], y[0]), (r[1], y[0]), (r[1], y[1])];
            lathe_sides(m.part(colour), c, &profile[..2], sides, phase);
            lathe_sides(
                m.part(rim),
                c,
                &[profile[1], profile[2]].map(|p| (p.0, p.1)),
                sides,
                phase,
            );
        };
    ring([2.75, 3.05], [top - 1.3, top], 8, PI / 8., GOLD, AZURE);
    ring([2.0, 2.3], [top - 0.7, top], n, 0., YELLOW, GOLD);
    lid.paint(m, INK, 0.1, &polygon(Vec2::ZERO, 16, 1.95, 0.));
    // The dragon, three turns of it, down to the head at the middle.
    let turns = if full(lod) { 72 } else { 30 };
    let coil = |k: usize| {
        let w = k as f32 / turns as f32;
        let d = Vec2::from_angle(2. * PI * 2.6 * w) * (1.65 * (1. - w) + 0.12);
        v(cx + d.x, top - 0.3 - 0.55 * w, d.y)
    };
    for k in 0..turns {
        let (a, b) = (coil(k), coil(k + 1));
        let r = 0.09 + 0.12 * (PI * k as f32 / turns as f32).sin();
        let (lo, hi) = (a.min(b) - Vec3::splat(r), a.max(b) + Vec3::splat(r));
        deco_box(m, if k.is_multiple_of(2) { GOLD } else { YELLOW }, lo, hi);
    }
    let y = top - 1.3;
    deco_box(m, GOLD, v(cx - 0.3, y, -0.25), v(cx + 0.3, y + 0.55, 0.25));
    deco_box(
        m,
        OLD_GOLD,
        v(cx - 0.02, y - 1.1, -0.02),
        v(cx + 0.02, y, 0.02),
    );
    let ball = |m: &mut Model, d: Vec2, y: f32, r: f32| {
        let k = r * std::f32::consts::FRAC_1_SQRT_2;
        let profile = [(0., y - r), (k, y - k), (r, y), (k, y + k), (0., y + r)];
        lathe_sides(m.round_part(SILVER), c + d, &profile, 10, 0.);
    };
    ball(m, Vec2::ZERO, y - 1.4, 0.36);
    for i in 0..6 {
        ball(
            m,
            Vec2::from_angle(PI / 3. * i as f32) * 0.52,
            y - 1.15,
            0.16,
        );
    }
    m.collide(v(cx, y - 1., 0.), v(1.3, 1.9, 1.3));
}

/// The polished "golden bricks", a red carpet to the throne, and marble at the door.
fn floor(m: &mut Model, lod: Lod) {
    let p = Panel::floor(v(0.5 * DEPTH, FLOOR, 0.), Vec3::X);
    let (a, b) = (
        v2(-HALF + THICK, FRONT[1] - 0.5 * DEPTH),
        v2(HALF - THICK, 0.5 * DEPTH - THICK),
    );
    let cell = if full(lod) { 1.28 } else { 3.2 };
    let n = ((b - a) / cell).round();
    let step = (b - a) / n;
    for i in 0..n.x as usize {
        for j in 0..n.y as usize {
            if (i + j).is_multiple_of(2) {
                let c = a + step * v2(i as f32, j as f32);
                p.fill(m, BRICK_DARK, 0.02, c, c + step);
            }
        }
    }
    let x = |x: f32| x - 0.5 * DEPTH;
    p.fill(
        m,
        CARPET,
        0.04,
        v2(-1.5, x(FRONT[1] + 0.4)),
        v2(1.5, x(DAIS[0] - 2.)),
    );
    for s in [-1.0f32, 1.] {
        let (a, b) = (s * 1.25, s * 1.35);
        p.fill(
            m,
            GOLD,
            0.05,
            v2(a.min(b), x(FRONT[1] + 0.4)),
            v2(a.max(b), x(DAIS[0] - 2.)),
        );
    }
    p.fill(m, MARBLE, 0.02, v2(-HALF, x(0.)), v2(HALF, x(FRONT[0])));
}

/// The throne's platform, up seven steps in front and at both sides.
fn dais(m: &mut Model) {
    let [x0, x1, half, top] = DAIS;
    let waist = 0.5 * (FLOOR + top);
    solid_box(m, OLD_GOLD, v(x0, FLOOR, -half), v(x1, top, half));
    for (y0, y1, out, c) in [
        (FLOOR, FLOOR + 0.3, 0.25, GOLD),
        (waist - 0.25, waist + 0.25, 0.06, LACQUER),
        (top - 0.35, top - 0.1, 0.15, GOLD),
        (top - 0.1, top, 0.25, LACQUER),
    ] {
        deco_box(
            m,
            c,
            v(x0 - out, y0, -half - out),
            v(x1 + out, y1, half + out),
        );
    }
    let up = Panel::floor(v(0.5 * (x0 + x1), top, 0.), Vec3::X);
    up.fill(
        m,
        CARPET,
        0.03,
        v2(-half, -0.5 * (x1 - x0)),
        v2(half, 0.5 * (x1 - x0)),
    );
    up.fill(
        m,
        GOLD,
        0.04,
        v2(-half + 0.3, 0.3 - 0.5 * (x1 - x0)),
        v2(half - 0.3, 0.5 - 0.5 * (x1 - x0)),
    );
    for i in 0..7 {
        let y = FLOOR + (top - FLOOR) * (i + 1) as f32 / 8.;
        let from = x0 - 0.3 * (7 - i) as f32;
        for (z, wide, c) in [
            (0., 1.15, CARPET),
            (-2.45, 0.7, OLD_GOLD),
            (2.45, 0.7, OLD_GOLD),
        ] {
            solid_box(m, c, v(from, FLOOR, z - wide), v(from + 0.3, y, z + wide));
        }
    }
    // Gilded rails along the edges.
    for s in [-1.0f32, 1.] {
        let (a, b) = (s * half, s * (half - 0.15));
        solid_box(m, GOLD, v(x0, top, a.min(b)), v(x1, top + 0.9, a.max(b)));
        for x in [x0, x0 + 2.4, x0 + 4.8, x0 + 7.2, x1 - 0.2] {
            let z = s * (half - 0.08);
            deco_box(
                m,
                OLD_GOLD,
                v(x - 0.05, top, z - 0.14),
                v(x + 0.25, top + 1.25, z + 0.14),
            );
        }
    }
}

/// The Dragon Throne and the seven-leaved screen behind it.
fn throne(m: &mut Model) {
    let top = DAIS[3];
    let x = 24.2;
    solid_box(
        m,
        OLD_GOLD,
        v(x - 0.9, top, -1.2),
        v(x + 0.9, top + 0.25, 1.2),
    );
    solid_box(
        m,
        GOLD,
        v(x - 0.7, top + 0.25, -1.),
        v(x + 0.7, top + 0.85, 1.),
    );
    deco_box(
        m,
        CARPET,
        v(x - 0.6, top + 0.85, -0.85),
        v(x + 0.5, top + 0.95, 0.85),
    );
    solid_box(
        m,
        LACQUER,
        v(x - 1.7, top, -0.5),
        v(x - 1.1, top + 0.3, 0.5),
    );
    // Its round back, five dragons writhing along the top.
    let n = 14;
    let back = |k: usize| {
        let a = PI * (k as f32 / n as f32 - 0.5);
        (
            v2(x + 0.1 + 0.65 * a.cos(), 0.95 * a.sin()),
            0.75 + 0.95 * a.cos(),
        )
    };
    for k in 0..n {
        let ((a, h0), (b, h1)) = (back(k), back(k + 1));
        let y = top + 0.85;
        let h = 0.5 * (h0 + h1);
        let (lo, hi) = (a.min(b) - 0.07, a.max(b) + 0.07);
        let c = if k.is_multiple_of(2) { GOLD } else { YELLOW };
        deco_box(m, c, v(lo.x, y, lo.y), v(hi.x, y + 0.55 * h, hi.y));
        deco_box(
            m,
            OLD_GOLD,
            v(lo.x - 0.04, y + 0.8 * h, lo.y - 0.04),
            v(hi.x + 0.04, y + h, hi.y + 0.04),
        );
    }
    m.collide(v(x + 0.6, top + 1.6, 0.), v(0.5, 1.7, 1.9));
    // The screen's leaves stand higher toward the middle.
    for k in 0..7 {
        let from_mid = (k as f32 - 3.).abs();
        let z = 0.9 * (k as f32 - 3.);
        let front = 26.9 - 0.16 * from_mid * from_mid;
        let head = top + 4.4 - 0.32 * from_mid;
        solid_box(
            m,
            OLD_GOLD,
            v(front, top, z - 0.45),
            v(front + 0.2, head, z + 0.45),
        );
        deco_box(
            m,
            GOLD,
            v(front - 0.06, head - 0.35, z - 0.45),
            v(front + 0.26, head + 0.18, z + 0.45),
        );
        for (x, out) in [(front, Vec3::NEG_X), (front + 0.2, Vec3::X)] {
            let p = Panel::wall(v(x, top, z), out);
            p.fill(m, GOLD, 0.03, v2(-0.36, 0.9), v2(0.36, head - top - 0.5));
            p.tiles(
                m,
                [v2(-0.3, 1.), v2(0.3, head - top - 0.6)],
                0.6,
                &|_, j, q| match (j % 2, q) {
                    (_, Quarter::Foot | Quarter::Head) => YELLOW,
                    (0, _) => OLD_GOLD,
                    _ => GOLD,
                },
            );
        }
    }
}

/// What stands before the throne, in pairs: elephants, cranes, incense towers and burners.
fn vessels(m: &mut Model, lod: Lod) {
    let n = if full(lod) { 10 } else { 6 };
    let top = DAIS[3];
    for s in [-1.0f32, 1.] {
        // An elephant bearing a vase: peace, borne from the four quarters.
        let c = v(23.2, top, s * 2.3);
        let mut part = |colour: Colour, lo: Vec3, hi: Vec3| deco_box(m, colour, c + lo, c + hi);
        part(LACQUER, v(-0.6, 0., -0.35), v(0.6, 0.5, 0.35));
        part(CLOISONNE, v(-0.45, 0.8, -0.26), v(0.45, 1.3, 0.26));
        for x in [-0.42, 0.22] {
            for z in [-0.24, 0.06] {
                part(CLOISONNE, v(x, 0.5, z), v(x + 0.2, 0.85, z + 0.18));
            }
        }
        part(CLOISONNE, v(-0.75, 0.95, -0.18), v(-0.42, 1.35, 0.18));
        part(CLOISONNE, v(-0.88, 0.55, -0.07), v(-0.74, 1.2, 0.07));
        part(GOLD, v(-0.3, 1.3, -0.3), v(0.3, 1.36, 0.3));
        let at = c.xz();
        let vase = [(0.1, 1.36), (0.22, 1.6), (0.1, 1.85), (0.16, 2.)].map(|(r, y)| (r, top + y));
        lathe_sides(m.part(GOLD), at, &vase, n, 0.);
        m.collide(c + v(0., 1., 0.), v(1.4, 2., 0.7));
        // A crane, long life, with a candle in its beak.
        let c = v2(20.6, s * 2.5);
        let stem = |m: &mut Model, colour: Colour, c: Vec2, profile: &[(f32, f32)]| {
            let raised: Vec<(f32, f32)> = profile.iter().map(|&(r, y)| (r, top + y)).collect();
            lathe_sides(m.part(colour), c, &raised, n, 0.);
        };
        stem(
            m,
            CLOISONNE,
            c,
            &[
                (0.3, 0.),
                (0.25, 0.2),
                (0.04, 0.22),
                (0.04, 0.95),
                (0.22, 1.15),
                (0.24, 1.4),
                (0.06, 1.6),
                (0.05, 2.1),
                (0.1, 2.2),
                (0., 2.3),
            ],
        );
        let beak = top + 2.18;
        deco_box(
            m,
            GOLD,
            v(c.x - 0.4, beak, c.y - 0.03),
            v(c.x, beak + 0.06, c.y + 0.03),
        );
        m.collide(v(c.x, top + 1.1, c.y), v(0.5, 2.2, 0.5));
        // An incense tower at the platform's corner.
        let c = v2(19.1, s * 2.9);
        stem(
            m,
            GOLD,
            c,
            &[
                (0.3, 0.),
                (0.3, 0.3),
                (0.17, 0.4),
                (0.17, 1.8),
                (0.32, 1.9),
                (0.2, 2.1),
                (0.2, 2.3),
                (0.3, 2.4),
                (0., 2.8),
            ],
        );
        m.collide(v(c.x, top + 1.4, c.y), v(0.6, 2.8, 0.6));
        // Two burners on the floor before the steps.
        for x in [15.4, 13.9] {
            let c = v2(x, s * 2.6);
            let burner = [
                (0.12, 0.),
                (0.34, 0.5),
                (0.42, 0.8),
                (0.34, 1.1),
                (0.4, 1.15),
                (0.2, 1.4),
                (0., 1.6),
            ];
            let burner = burner.map(|(r, y)| (r, FLOOR + y));
            lathe_sides(m.part(CLOISONNE), c, &burner, n, 0.);
            for (r, y) in [(0.44, 0.76), (0.42, 1.1), (0.1, 1.55)] {
                let rim = [(r, FLOOR + y), (r, FLOOR + y + 0.07)];
                lathe_sides(m.part(GOLD), c, &rim, n, 0.);
            }
            m.collide(v(x, FLOOR + 0.8, c.y), v(0.8, 1.6, 0.8));
        }
    }
}

fn doors_and_lamps(m: &mut Model) {
    let doorways =
        [-LINES[1] + 2.78, 0., LINES[1] - 2.78].map(|z| [z - DOOR[0], z + DOOR[0], DOOR[1]]);
    m.hang_doors(
        LACQUER,
        false,
        &doorways,
        [0.5 * (FRONT[0] + FRONT[1]), 1.],
        FLOOR,
    );
    let back = [-DOOR[0], DOOR[0], DOOR[1]];
    m.hang_doors(LACQUER, false, &[back], [DEPTH - 0.5 * THICK, -1.], FLOOR);
    let inner = HALF - THICK + 0.1;
    let room = [
        v(FRONT[1] - 0.1, FLOOR - 0.5, -inner),
        v(DEPTH - THICK + 0.1, HIGH + 0.2, inner),
    ];
    // Bright about the throne and dimmer toward the ends.
    m.light(v(15.5, 16., 0.), 9., room);
    m.light(
        v(21.5, 19., 0.),
        7.,
        [room[0], room[1].with_y(CAISSON[2] + 0.3)],
    );
    for z in [-1., 1.] {
        m.light(v(18.4, 15., z * 7.), 6.5, room);
        m.light(v(18.4, 15., z * 18.1), 6., room);
        m.light(v(9.3, 14., z * 12.5), 5., room);
        m.light(v(27.6, 14., z * 12.5), 5., room);
        m.light(v(18.4, 14., z * 28.6), 4., room);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    #[test]
    fn a_way_leads_in_to_the_throne_and_round_it_out_at_the_back() {
        let m = hall(Lod::Full);
        let open = |a: Vec3, b: Vec3| assert_eq!(blocked(&m, a, b), None);
        open(v(-6., 11.2, 0.), v(17., 13.2, 0.));
        open(v(17., 13.2, 0.), v(21., 13.2, 0.));
        for z in [-7., 7.] {
            open(v(-6., 11., z), v(33., 11., z));
        }
        open(v(33.4, 11., 7.), v(33.4, 11., 0.));
        open(v(33.4, 11., 0.), v(40., 11., 0.));
        open(v(18., 14., -28.), v(18., 14., 28.));
        open(v(20.6, 15., 0.), v(21., 24.2, 0.));
    }

    #[test]
    fn its_seventy_two_pillars_walls_and_ceilings_are_solid() {
        let m = hall(Lod::Full);
        for x in ROWS {
            for z in LINES {
                for z in [-z, z] {
                    assert!(
                        hits(&m.colliders, v(x, 12., z), 0.1),
                        "no pillar at {x}, {z}"
                    );
                }
            }
        }
        for p in [
            v(18., 22.6, 10.),
            v(CAISSON[0], 25.3, 1.),
            v(3., 18.2, 12.),
            v(33.5, 18.2, 12.),
            v(18., 12., 31.),
            v(36., 12., 12.),
            v(5.6, 12., 15.),
            v(18., 30., 0.),
        ] {
            assert!(hits(&m.colliders, p, 0.2), "{p} is open");
        }
    }

    #[test]
    fn it_keeps_to_the_hall_it_stands_for() {
        let m = hall(Lod::Mid);
        for p in m.triangles().flatten() {
            assert!(
                (-3.3..DEPTH + 3.3).contains(&p.x) && p.z.abs() < HALF + 3.3,
                "{p}"
            );
            assert!((8.0..RIDGE + 1e-3).contains(&p.y), "{p}");
        }
    }
}
