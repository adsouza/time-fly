//! The Mosque–Cathedral of Córdoba hollow up close (issue 821): the doors from the Court of
//! the Oranges open into the prayer hall's forest of columns, each row carrying its two tiers
//! of arches, the lower horseshoes in alternating red brick and white stone, under the flat
//! timber ceilings of the nineteen aisles running south to the mihrab. From the 1607 stage
//! the cathedral rises through the middle of the hall: its nave and transept, open to the
//! hall through their doors, under barrel vaults, with the high altarpiece at the south end
//! and the choir stalls in the nave.
//!
//! Model space as [`super::mosques::cordoba`]: the hall's aisles run along `z`, the qibla
//! (south) wall at `z = -87`, the courtyard to the north beyond `z = 35`.

use super::super::doors::OAK;
use super::super::interiors::{self as kit, Shell};
use super::mosques::SAND;
use super::*;

/// The hall: its outer walls' faces (`x` both sides, `z` south and north), wall thickness,
/// floor (the platform's top) and ceiling.
const HALL_X: f32 = 64.0;
const HALL_Z: [f32; 2] = [-87.0, 35.0];
const WALL_M: f32 = 1.2;
const FLOOR_M: f32 = 0.9;
const CEILING: [f32; 2] = [12.0, 12.6];
/// The arcade rows run along `z` between the aisles, `AISLE_M` apart.
pub(super) const AISLE_M: f32 = 6.7;
const ROWS: i32 = 9;
/// The columns' spacing along a row and their size.
const BAY_M: f32 = 3.2;
const PIER_M: f32 = 0.55;
/// The lower arches' crowns and their band's top; the upper arches' crowns.
const LOWER_ARCH_M: f32 = 6.2;
const LOWER_BAND_M: f32 = 6.9;
const UPPER_ARCH_M: f32 = 10.0;
/// The aisles with doors from the courtyard, and the side doors (along `z`).
const NORTH_DOORS: [i32; 5] = [-6, -3, 0, 3, 6];
const SIDE_DOORS: [f32; 2] = [-50.0, -10.0];
const DOOR_M: f32 = 7.0;
/// The cathedral: nave half width (outer), its ends, the transept's half length and span.
const NAVE_X: f32 = 13.0;
const NAVE_Z: [f32; 2] = [-68.0, 14.0];
const TRANSEPT_X: f32 = 33.0;
const TRANSEPT_Z: [f32; 2] = [-38.0, -16.0];
const NAVE_TOP_M: f32 = 28.0;
const TRANSEPT_TOP_M: f32 = 29.0;
const CHURCH_WALL_M: f32 = 1.2;

const STONE_WHITE: Colour = [228, 214, 186];
const VOUSSOIR_RED: Colour = [168, 72, 52];
const COLUMN: Colour = [150, 132, 110];
const CEILING_WOOD: Colour = [120, 82, 50];
const MIHRAB_GOLD: Colour = [206, 168, 82];
const CHURCH_STONE: Colour = [236, 230, 216];
const RETABLO: Colour = [184, 140, 70];
const STALLS: Colour = [92, 60, 38];

/// Whether `(x, z)` lies inside the cathedral's nave or transept (by its outer walls).
pub(super) fn in_church(x: f32, z: f32) -> bool {
    (x.abs() < NAVE_X && (NAVE_Z[0]..NAVE_Z[1]).contains(&z))
        || (x.abs() < TRANSEPT_X && (TRANSEPT_Z[0]..TRANSEPT_Z[1]).contains(&z))
}

/// The `z` spans along the aisle at `x` the hall's gabled roofs cover (outside the church).
pub(super) fn roof_spans(x: f32, church: bool) -> Vec<[f32; 2]> {
    let [z0, z1] = HALL_Z;
    if !church {
        return vec![[z0, z1]];
    }
    let half = AISLE_M / 2.0;
    let near = |reach: f32| x.abs() - half < reach;
    if near(NAVE_X) {
        vec![[z0, NAVE_Z[0]], [NAVE_Z[1], z1]]
    } else if near(TRANSEPT_X) {
        vec![[z0, TRANSEPT_Z[0]], [TRANSEPT_Z[1], z1]]
    } else {
        vec![[z0, z1]]
    }
}

/// The hollow hall (and from 1607 the cathedral in it).
pub(super) fn build(s: &mut Site) {
    let church = s.phase != Some("mosque");
    hall_walls(&mut s.m);
    arcades(&mut s.0.m, church, s.0.lod);
    ceiling(&mut s.m, church);
    mihrab(&mut s.m);
    if church {
        cathedral(&mut s.m);
    }
    lamps(&mut s.m, church);
}

/// The hall's hanging lamps, and from 1607 the cathedral's.
fn lamps(m: &mut Model, church: bool) {
    let (x, [z0, z1]) = (HALL_X - WALL_M, HALL_Z);
    let hall = [Vec3::new(-x, 0.0, z0), Vec3::new(x, CEILING[0] + 0.1, z1)];
    for z in [z0 + 20.0, z1 - 14.0] {
        for x in [-42.0, 0.0, 42.0] {
            m.light(Vec3::new(x, 8.6, z), 26.0, hall);
        }
    }
    for x in [-48.0, 48.0] {
        m.light(Vec3::new(x, 8.6, -27.0), 26.0, hall);
    }
    if !church {
        return m.light(Vec3::new(0.0, 8.6, -27.0), 26.0, hall);
    }
    let nave = [
        Vec3::new(-NAVE_X, 0.0, NAVE_Z[0]),
        Vec3::new(NAVE_X, NAVE_TOP_M, NAVE_Z[1]),
    ];
    for z in [-54.0, -2.0] {
        m.light(Vec3::new(0.0, 15.0, z), 18.0, nave);
    }
    let transept = [
        Vec3::new(-TRANSEPT_X, 0.0, TRANSEPT_Z[0]),
        Vec3::new(TRANSEPT_X, TRANSEPT_TOP_M, TRANSEPT_Z[1]),
    ];
    m.light(Vec3::new(0.0, 16.0, -27.0), 22.0, transept);
}

fn hall_walls(m: &mut Model) {
    let y = [FLOOR_M, CEILING[1]];
    let [z0, z1] = HALL_Z;
    let side: Vec<[f32; 3]> = SIDE_DOORS
        .iter()
        .map(|&z| [z - 2.0, z + 2.0, DOOR_M])
        .collect();
    for s in [-1.0f32, 1.0] {
        let x = [s * HALL_X, s * (HALL_X - WALL_M)];
        let x = [x[0].min(x[1]), x[0].max(x[1])];
        kit::wall(m, SAND, false, [z0, z1], x, y, &side);
        m.hang_doors(OAK, false, &side, [s * (HALL_X - 0.3), -s], FLOOR_M);
    }
    let doors: Vec<[f32; 3]> = NORTH_DOORS
        .iter()
        .map(|&i| {
            let x = i as f32 * AISLE_M;
            [x - 2.0, x + 2.0, DOOR_M]
        })
        .collect();
    let along = [-HALL_X, HALL_X];
    kit::wall(m, SAND, true, along, [z1 - WALL_M, z1], y, &doors);
    m.hang_doors(OAK, true, &doors, [z1 - 0.3, -1.0], FLOOR_M);
    kit::wall(m, SAND, true, along, [z0, z0 + WALL_M], y, &[]);
}

/// The arcade rows: columns (square piers here), the lower arches' band in alternating red
/// and white, the upper arches, and the wall over them to the ceiling.
fn arcades(m: &mut Model, church: bool, lod: Lod) {
    let [z0, z1] = [HALL_Z[0] + WALL_M, HALL_Z[1] - WALL_M];
    let bays = ((z1 - z0) / BAY_M).floor() as usize;
    let step = (z1 - z0) / bays as f32;
    let h = PIER_M / 2.0;
    for row in -ROWS..ROWS {
        let x = (row as f32 + 0.5) * AISLE_M;
        // The row's runs between the church's walls.
        let mut runs: Vec<[f32; 2]> = Vec::new();
        let mut start: Option<f32> = None;
        for k in 0..=bays {
            let z = z0 + k as f32 * step;
            let free = !(church && in_church(x, z) || church && in_church(x, z + step));
            match (free && k < bays, start) {
                (true, None) => start = Some(z),
                (false, Some(a)) => {
                    runs.push([a, z]);
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(a) = start {
            runs.push([a, z1]);
        }
        for [a, b] in runs {
            let n = ((b - a) / step).round().max(1.0) as usize;
            for k in 0..=n {
                let z = a + k as f32 * step;
                kit::solid_box(
                    m,
                    COLUMN,
                    Vec3::new(x - h, FLOOR_M, z - h),
                    Vec3::new(x + h, UPPER_ARCH_M, z + h),
                );
            }
            band(m, x, [a, b], n, [LOWER_ARCH_M, LOWER_BAND_M], lod, true);
            band(m, x, [a, b], n, [UPPER_ARCH_M, CEILING[0]], lod, false);
        }
    }
}

/// A band of arch heads along a row from `a` to `b` (`n` bays), alternating red and white
/// voussoirs bay by bay up close (`striped`), as one collider per twelve metres.
fn band(
    m: &mut Model,
    x: f32,
    [a, b]: [f32; 2],
    n: usize,
    [y0, y1]: [f32; 2],
    lod: Lod,
    striped: bool,
) {
    let h = PIER_M / 2.0;
    if striped && lod == Lod::Full {
        let step = (b - a) / n as f32;
        for k in 0..n {
            let colour = if k % 2 == 0 {
                VOUSSOIR_RED
            } else {
                STONE_WHITE
            };
            let (z0, z1) = (a + k as f32 * step, a + (k + 1) as f32 * step);
            kit::deco_box(
                m,
                colour,
                Vec3::new(x - h, y0, z0),
                Vec3::new(x + h, y1, z1),
            );
        }
    } else {
        let colour = if striped { VOUSSOIR_RED } else { STONE_WHITE };
        kit::deco_box(m, colour, Vec3::new(x - h, y0, a), Vec3::new(x + h, y1, b));
    }
    let chunks = ((b - a) / 12.0).ceil().max(1.0) as usize;
    for k in 0..chunks {
        let (z0, z1) = (
            a + (b - a) * k as f32 / chunks as f32,
            a + (b - a) * (k + 1) as f32 / chunks as f32,
        );
        let (lo, hi) = (Vec3::new(x - h, y0, z0), Vec3::new(x + h, y1, z1));
        m.collide((lo + hi) * 0.5, hi - lo);
    }
}

/// The timber ceiling over the hall, round the church from 1607.
fn ceiling(m: &mut Model, church: bool) {
    let rect = |x: [f32; 2], z: [f32; 2]| {
        vec![
            Vec2::new(x[0], z[0]),
            Vec2::new(x[1], z[0]),
            Vec2::new(x[1], z[1]),
            Vec2::new(x[0], z[1]),
        ]
    };
    let [z0, z1] = HALL_Z;
    let all = [-HALL_X, HALL_X];
    if !church {
        kit::deck(m, CEILING_WOOD, &rect(all, [z0, z1]), CEILING);
        return;
    }
    let [n0, n1] = NAVE_Z;
    let [t0, t1] = TRANSEPT_Z;
    kit::deck(m, CEILING_WOOD, &rect(all, [z0, n0]), CEILING);
    kit::deck(m, CEILING_WOOD, &rect(all, [n1, z1]), CEILING);
    for s in [-1.0f32, 1.0] {
        let side = |reach: f32| {
            let x = [s * reach, s * HALL_X];
            [x[0].min(x[1]), x[0].max(x[1])]
        };
        kit::deck(m, CEILING_WOOD, &rect(side(NAVE_X), [n0, t0]), CEILING);
        kit::deck(m, CEILING_WOOD, &rect(side(NAVE_X), [t1, n1]), CEILING);
        kit::deck(m, CEILING_WOOD, &rect(side(TRANSEPT_X), [t0, t1]), CEILING);
    }
}

/// The mihrab's gilded front in the qibla wall, at the end of the hall's middle aisle.
fn mihrab(m: &mut Model) {
    let z = HALL_Z[0] + WALL_M;
    kit::deco_box(
        m,
        MIHRAB_GOLD,
        Vec3::new(-2.4, FLOOR_M, z),
        Vec3::new(2.4, 8.4, z + 0.1),
    );
}

/// The cathedral through the hall: walls with doors to the columns, barrel vaults, the
/// altarpiece and the choir stalls.
fn cathedral(m: &mut Model) {
    let w = CHURCH_WALL_M;
    let [n0, n1] = NAVE_Z;
    let [t0, t1] = TRANSEPT_Z;
    let y = |top: f32| [FLOOR_M, top];
    let doors = [
        [-58.0, -52.0, 8.0],
        [t0 + w, t1 - w, 16.0],
        [-6.0, 0.0, 8.0],
    ];
    for s in [-1.0f32, 1.0] {
        let x = [s * NAVE_X, s * (NAVE_X - w)];
        let x = [x[0].min(x[1]), x[0].max(x[1])];
        kit::wall(m, PALE, false, [n0, n1], x, y(NAVE_TOP_M), &doors);
        let arm = [s * NAVE_X, s * TRANSEPT_X];
        let arm = [arm[0].min(arm[1]), arm[0].max(arm[1])];
        kit::wall(m, PALE, true, arm, [t0, t0 + w], y(TRANSEPT_TOP_M), &[]);
        kit::wall(m, PALE, true, arm, [t1 - w, t1], y(TRANSEPT_TOP_M), &[]);
        let end = [s * TRANSEPT_X, s * (TRANSEPT_X - w)];
        let end = [end[0].min(end[1]), end[0].max(end[1])];
        let door = [[-30.0, -24.0, 8.0]];
        kit::wall(m, PALE, false, [t0, t1], end, y(TRANSEPT_TOP_M), &door);
    }
    let nave = [-NAVE_X, NAVE_X];
    kit::wall(m, PALE, true, nave, [n0, n0 + w], y(NAVE_TOP_M), &[]);
    kit::wall(
        m,
        PALE,
        true,
        nave,
        [n1 - w, n1],
        y(NAVE_TOP_M),
        &[[-3.0, 3.0, 8.0]],
    );
    let vault = Shell {
        outer: PALE,
        inner: CHURCH_STONE,
        edge: PALE,
    };
    let half = NAVE_X - w;
    kit::vault(
        m,
        vault,
        false,
        [n0 + w, n1 - w],
        0.0,
        half,
        0.8,
        NAVE_TOP_M - 0.2 - half,
        0.0,
        10,
    );
    let arm_half = (t1 - t0) / 2.0 - w;
    let spring = TRANSEPT_TOP_M - 1.2 - arm_half;
    let mid = (t0 + t1) / 2.0;
    for s in [-1.0f32, 1.0] {
        let arm = [s * (NAVE_X - w + 0.1), s * (TRANSEPT_X - w)];
        let arm = [arm[0].min(arm[1]), arm[0].max(arm[1])];
        kit::vault(m, vault, true, arm, mid, arm_half, 0.8, spring, 0.0, 10);
    }
    // The high altarpiece at the south end and the choir stalls in the nave's north half.
    kit::solid_box(
        m,
        RETABLO,
        Vec3::new(-5.0, FLOOR_M, n0 + w),
        Vec3::new(5.0, 16.0, n0 + w + 1.0),
    );
    for s in [-1.0f32, 1.0] {
        let x = [s * 5.0, s * 9.5];
        kit::solid_box(
            m,
            STALLS,
            Vec3::new(x[0].min(x[1]), FLOOR_M, -12.0),
            Vec3::new(x[0].max(x[1]), 3.4, 8.0),
        );
    }
}

#[cfg(test)]
#[path = "cordoba_tests.rs"]
mod tests;
