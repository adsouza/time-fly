//! The Dudley Observatory's first building, on the hill north of Albany: dedicated in August
//! 1856, left for a new one in 1893. The Scheutz difference engine stands in a computing room.
//!
//! `+x` looks east and `+z` south, as the instruments need: the building is a cross about the
//! round tower over its hall. The east and west arms hold the meridian circle and the transit,
//! the south arm is the porch, and the north arm has the library and the two computing rooms.
//!
//! Its plan and most of its measures are in the account of the dedication
//! (<https://www.gutenberg.org/ebooks/16227>); its look is that of the engravings and
//! photographs listed with the landmark's sources.
mod fronts;
mod rooms;
#[cfg(test)]
mod tests;

use super::*;
use crate::interiors::{deck, deco_box, solid_box, wall};
use crate::ornament::Panel;
use crate::world::facade::{Head, Opening, Wall};

/// Buff brick between brownstone corners and mouldings, over a basement of rough freestone.
const BUFF: Colour = [221, 204, 168];
const BROWNSTONE: Colour = [134, 98, 78];
const FREESTONE: Colour = [168, 146, 124];
const TIN: Colour = [118, 124, 122];
const SHUTTER: Colour = [72, 66, 58];
const OAK: Colour = [104, 68, 42];
const PLASTER: Colour = [232, 224, 206];

/// The main floor, over a basement six feet high, the rooms' ceilings, the eaves and the
/// parapet's top.
const FLOOR: f32 = 2.1;
const CEILING: f32 = 7.1;
const EAVES: f32 = 7.9;
const PARAPET: f32 = 8.6;
/// Half the hall, 28 feet square.
const HALL: f32 = 4.27;
const WALL: f32 = 0.5;
/// Half an instrument room from north to south (24 feet), its outer end, and its middle.
const WING: f32 = 3.66;
const WING_END: f32 = HALL + WALL + 6.7;
const WING_X: f32 = HALL + WALL + 3.35;
/// The bays for the collimators: how far they stand out (six and a half feet), and their head.
const BAY: f32 = 1.98;
const BAY_TOP: f32 = 6.4;
/// Half the north arm (27 feet), and along it the backs of the stair hall, the library and the
/// computing rooms.
const NORTH: f32 = 4.1;
const STAIRS: f32 = -7.3;
const LIBRARY: f32 = -14.7;
const NORTH_END: f32 = -22.1;
const THIN: f32 = 0.4;
/// Half the wall between the computing rooms.
const BETWEEN: f32 = 0.25;
/// The front of the porch and half its width.
const PORCH: f32 = 7.4;
const PORCH_HALF: f32 = 3.9;
/// Half the front doorway and its head; the ways west and east of the middle up the north arm.
const DOOR: [f32; 2] = [0.95, 5.1];
const WEST: [f32; 3] = [-2.9, -1.6, 4.7];
const EAST: [f32; 3] = [1.6, 2.9, 4.7];
/// The ways from the hall to the instrument rooms.
const SIDE: [f32; 3] = [-0.8, 0.8, 4.7];

/// How far south of its lawn's middle the hall's middle is.
pub(super) const SOUTH_OF_MIDDLE: f32 = 6.;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub(super) fn observatory(s: &mut Site) {
    masses(s);
    fronts::draw(s);
    if s.near() {
        walls(&mut s.m);
        rooms::draw(s);
    }
}

/// The arms and the hall as `[x, z, width, depth]`, over all.
fn arms() -> [[f32; 4]; 4] {
    let wing = WING_END + WALL - HALL;
    let x = HALL + wing / 2.;
    let deep = 2. * (WING + WALL);
    let north = WALL - NORTH_END - HALL;
    [
        [0., 0., 2. * (HALL + WALL), 2. * (HALL + WALL)],
        [x, 0., wing, deep],
        [-x, 0., wing, deep],
        [0., -HALL - north / 2., 2. * (NORTH + WALL), north],
    ]
}

/// The basement and the roofs; far off, all between them too.
fn masses(s: &mut Site) {
    for (k, arm) in arms().into_iter().enumerate() {
        let [x, z, w, d] = arm;
        // Each a little lower than the last, so that no two tops share a plane.
        let sink = 0.004 * k as f32;
        s.block(FREESTONE, [x, z, w + 0.2, d + 0.2], 0., FLOOR - 0.02 - sink);
        if s.near() {
            let inner = [x, z, w - 0.1, d - 0.1];
            s.block(PLASTER, inner, CEILING + sink, EAVES - 0.4);
        } else {
            s.block(BUFF, arm, FLOOR - 0.1, EAVES - 0.4);
        }
        let eave = [x, z, w + 0.7, d + 0.7];
        s.block(BROWNSTONE, eave, EAVES - 0.4, EAVES - sink);
        s.block(BUFF, [x, z, w - 0.1, d - 0.1], EAVES - 0.1, PARAPET - sink);
        s.roofing([x, z, w - 0.1, d - 0.1], PARAPET - sink);
    }
    for side in [-1., 1.] {
        // The shutter of the slit across an instrument room's roof.
        let d = 2. * (WING + WALL) - 0.3;
        s.block(
            TIN,
            [side * WING_X, 0., 0.9, d],
            PARAPET - 0.1,
            PARAPET + 0.22,
        );
        for way in [-1., 1.] {
            bay(s, side * WING_X, way);
        }
    }
}

/// The half circle from east to west about `x` on the north (`way` -1) or south side of an
/// instrument room.
fn half_round(x: f32, way: f32, r: f32, z: f32, n: usize) -> Vec<Vec2> {
    (0..=n)
        .map(|k| v2(x, way * z) + Vec2::from_angle(PI * k as f32 / n as f32) * v2(r, way * r))
        .collect()
}

/// One of the round bays that stand out from the instrument rooms: a pier for a collimator
/// inside, and a slit up its middle for looking along the meridian.
fn bay(s: &mut Site, x: f32, way: f32) {
    let n = s.steps(12, 8, 4);
    let out = BAY + THIN;
    let skirt = half_round(x, way, out + 0.1, WING, n);
    s.polygon(FREESTONE, &skirt, 0., FLOOR - 0.01);
    let ring = half_round(x, way, out, WING, n);
    if s.near() {
        let inner = half_round(x, way, BAY, WING, n);
        for k in 0..n {
            let piece = [inner[k], ring[k], ring[k + 1], inner[k + 1]];
            s.polygon(BUFF, &piece, FLOOR - 0.1, BAY_TOP);
        }
    } else {
        s.polygon(BUFF, &ring, FLOOR - 0.1, BAY_TOP);
    }
    // The cornice over it, clear of the room behind, and a half cone of tin.
    let eave = half_round(x, way, out + 0.25, WING + 0.1, n);
    deck(&mut s.m, BROWNSTONE, &eave, [BAY_TOP, BAY_TOP + 0.35]);
    let tip = v(x, EAVES - 0.5, way * (WING + WALL));
    for k in 0..n {
        let [a, b] = [eave[k], eave[k + 1]].map(|p| point(p, BAY_TOP + 0.35));
        face(s.m.part(TIN), &[a, b, tip], Vec3::Y);
    }
}

/// The main storey's walls, with the ways between the rooms.
fn walls(m: &mut Model) {
    let y = [FLOOR - 0.05, CEILING + 0.05];
    let outer = HALL + WALL;
    let front = [[-DOOR[0], DOOR[0], DOOR[1]]];
    wall(m, BUFF, true, [-outer, outer], [HALL, outer], y, &front);
    let ways = [WEST, EAST];
    wall(m, BUFF, true, [-outer, outer], [-outer, -HALL], y, &ways);
    for side in [-1.0f32, 1.] {
        let across = |a: f32, b: f32| [(side * a).min(side * b), (side * a).max(side * b)];
        let (hall, end) = (across(HALL, outer), across(WING_END, WING_END + WALL));
        wall(m, BUFF, false, [-HALL, HALL], hall, y, &[SIDE]);
        let gap = [[side * WING_X - BAY, side * WING_X + BAY, BAY_TOP]];
        for z in [[-WING - WALL, -WING], [WING, WING + WALL]] {
            wall(m, BUFF, true, across(outer, WING_END + WALL), z, y, &gap);
        }
        wall(m, BUFF, false, [-WING, WING], end, y, &[]);
        let north = across(NORTH, NORTH + WALL);
        wall(m, BUFF, false, [NORTH_END - WALL, -outer], north, y, &[]);
    }
    let along = [-NORTH, NORTH];
    let back = [NORTH_END - WALL, NORTH_END];
    wall(m, BUFF, true, along, back, y, &[]);
    wall(m, PLASTER, true, along, [STAIRS - THIN, STAIRS], y, &[WEST]);
    let screen = [LIBRARY - THIN, LIBRARY];
    wall(m, PLASTER, true, along, screen, y, &ways);
    let rooms = [NORTH_END, LIBRARY - THIN];
    wall(m, PLASTER, false, rooms, [-BETWEEN, BETWEEN], y, &[]);
}
