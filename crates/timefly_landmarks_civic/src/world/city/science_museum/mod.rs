//! The Science Museum in South Kensington: the East Block on Exhibition Road (Sir Richard
//! Allison, opened in 1928), the Centre Block behind it (1963), and the Wellcome Wing at the far
//! end (2000).
//!
//! `+x` looks along the building to Exhibition Road and `+z` to its right, roughly south. The
//! fly comes in from the road into the East Hall, three floors of galleries round a well under a
//! glass vault. At the back of the second floor a passage leads to the mathematics gallery of
//! 2016, where Donkin's difference engine of 1859 is at work.
//!
//! The outline is OpenStreetMap's way 27765411; the look is that of photographs on Wikimedia
//! Commons. The heights, and where the mathematics gallery lies on its floor, are estimates.
mod exhibits;
mod fronts;
mod hall;
#[cfg(test)]
mod tests;
mod winton;

use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::{Head, Opening, Wall};

const PORTLAND: Colour = [214, 207, 190];
const SLATE: Colour = [104, 110, 98];
const CREAM: Colour = [232, 227, 212];
const IRON: Colour = [38, 40, 42];
const OAK: Colour = [168, 126, 82];
const YARD_BRICK: Colour = [168, 132, 98];

/// The ground, first, second and third floors.
const FLOORS: [f32; 4] = [0.6, 6.9, 13.2, 19.5];
/// The ceiling over the third floor, the cornice's top and the parapet's, and the roof's.
const CEILING: f32 = 25.6;
const CORNICE: f32 = 20.2;
const PARAPET: f32 = 21.4;
const ROOF: f32 = 26.6;
/// The middle of the East Block, from north to south.
const MID: f32 = -2.6;
/// The hall: from its back wall to the front one, and its sides.
const HALL_X: [f32; 2] = [84., 139.5];
const HALL_Z: [f32; 2] = [MID - 14., MID + 14.];
/// The face of the front between its two end pavilions, the pavilions', and the back's.
const FACE: f32 = 142.9;
const FRONT: f32 = 143.8;
const BACK: f32 = 80.9;
/// From one of the front's columns to the next, and half the front between the pavilions.
const BAY: f32 = 4.5;
const BETWEEN: f32 = 5.5 * BAY;
/// The block's sides, and the front range's where it reaches further north.
const SIDES: [f32; 2] = [-27.8, 31.3];
const NORTH: f32 = -36.5;
const RANGE: f32 = 130.1;
/// The front doors' middles, half their width, and their head.
const DOORS: [f32; 3] = [MID - BAY, MID, MID + BAY];
const DOOR_HALF: f32 = 1.3;
const DOOR_TOP: f32 = 4.6;
/// The way from the second floor to the mathematics gallery: its sides and its head.
const PASSAGE: [f32; 3] = [6., 9.4, 16.8];
/// The mathematics gallery's walls and its ceiling.
const MATHS_X: [f32; 2] = [49.5, 79.5];
const MATHS_Z: [f32; 2] = [5.4, 30.2];
const MATHS_TOP: f32 = 18.8;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// How much of the museum stands.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// The East Block, before low brick galleries.
    East,
    /// The Centre Block too.
    Centre,
    /// The Wellcome Wing and the mathematics gallery too.
    Now,
}

pub(super) fn museum(s: &mut Site) {
    let age = match s.phase {
        Some("east") => Age::East,
        Some("centre") => Age::Centre,
        _ => Age::Now,
    };
    west(s, age);
    if s.near() {
        shell(s, age);
        hall::draw(s);
        if age == Age::Now {
            winton::draw(s);
        }
    } else {
        s.block(PORTLAND, rect([BACK, FRONT], SIDES), 0., PARAPET);
        s.block(
            PORTLAND,
            rect([RANGE, FRONT], [NORTH, SIDES[1]]),
            0.,
            PARAPET - 0.01,
        );
    }
    fronts::draw(s);
}

/// A rectangle from its ends as `[x, z, width, depth]`.
fn rect(x: [f32; 2], z: [f32; 2]) -> [f32; 4] {
    [
        (x[0] + x[1]) / 2.,
        (z[0] + z[1]) / 2.,
        x[1] - x[0],
        z[1] - z[0],
    ]
}

/// What stands behind the East Block.
fn west(s: &mut Site, age: Age) {
    // The Centre Block, open where the mathematics gallery is.
    let (x, z) = ([8.2, BACK], [4.7, 31.1]);
    if age == Age::East {
        sheds(s, [8.2, BACK - 0.5]);
        return;
    }
    let top = 20.;
    if age == Age::Now && s.near() {
        let floor = FLOORS[2];
        s.block(PORTLAND, rect(x, z), 0., floor - 0.02);
        s.block(PORTLAND, rect([x[0], MATHS_X[0]], z), floor - 0.02, top);
        let over = rect([MATHS_X[0], x[1]], z);
        s.block(PORTLAND, over, MATHS_TOP, top);
        let y = [floor - 0.02, MATHS_TOP];
        for across in [[z[0], MATHS_Z[0]], [MATHS_Z[1], z[1]]] {
            wall(&mut s.m, PORTLAND, true, [MATHS_X[0], x[1]], across, y, &[]);
        }
        let way = [MATHS_X[1], x[1]];
        wall(
            &mut s.m,
            winton::PLASTER,
            false,
            MATHS_Z,
            way,
            y,
            &[PASSAGE],
        );
    } else {
        s.block(PORTLAND, rect(x, z), 0., top);
    }
    s.block(PORTLAND, rect([8.2, 28.9], [2.2, 4.8]), 0., top);
    s.roofing(rect(x, z), top);
    fronts::plain(s, rect(x, z), top);
    for x in [24., 38., 52., 66.] {
        s.block(SLATE, [x, 18., 7., 16.], top - 0.1, top + 1.1);
    }
    if age == Age::Centre {
        sheds(s, [-143., 7.5]);
        return;
    }
    // The Wellcome Wing.
    let top = 27.;
    s.block(METAL, rect([-81.9, 8.2], [-0.7, 28.]), 0., top - 2.);
    s.block(METAL, rect([-143.5, -81.9], [-15.3, 28.]), 0., top);
    s.roofing(rect([-81.9, 8.2], [-0.7, 28.]), top - 2.);
    s.roofing(rect([-143.5, -81.9], [-15.3, 28.]), top);
    fronts::blue(s, top);
}

/// Long brick galleries under saw-toothed roofs, from `x[0]` to `x[1]`.
fn sheds(s: &mut Site, x: [f32; 2]) {
    let z = [4.7, 28.];
    s.block(YARD_BRICK, rect(x, z), 0., 6.);
    let n = ((x[1] - x[0]) / 12.).round();
    let step = (x[1] - x[0]) / n;
    for k in 0..n as usize {
        let at = x[0] + step * (k as f32 + 0.5);
        s.range(
            [YARD_BRICK, SLATE],
            [at, (z[0] + z[1]) / 2., step - 0.4, z[1] - z[0]],
            6.,
            2.4,
        );
    }
}

/// The East Block's walls, hollow for the hall and the way through its back wall.
fn shell(s: &mut Site, age: Age) {
    let [north, south] = SIDES;
    let [hx0, hx1] = HALL_X;
    let [hz0, hz1] = HALL_Z;
    let top = PARAPET - 0.02;
    s.block(PORTLAND, rect([BACK, RANGE], [north, hz0 - 0.4]), 0., top);
    s.block(
        PORTLAND,
        rect([RANGE, FACE], [NORTH, hz0 - 0.4]),
        0.,
        PARAPET,
    );
    s.block(
        PORTLAND,
        rect([BACK, FACE], [hz1 + 0.4, south]),
        0.,
        PARAPET,
    );
    for z in pavilions() {
        s.block(PORTLAND, rect([FACE, FRONT], z), 0., PARAPET - 0.01);
    }
    s.block(
        PORTLAND,
        rect([BACK, FACE], [hz0 - 0.4, hz1 + 0.4]),
        0.,
        0.56,
    );
    let m = &mut s.m;
    for z in [[hz0 - 0.4, hz0], [hz1, hz1 + 0.4]] {
        wall(m, CREAM, true, [BACK, FACE], z, [0.4, CEILING], &[]);
    }
    let front = DOORS.map(|z| [z - DOOR_HALF, z + DOOR_HALF, DOOR_TOP]);
    wall(
        m,
        PORTLAND,
        false,
        HALL_Z,
        [hx1, FACE],
        [0.4, PARAPET],
        &front,
    );
    wall(
        m,
        CREAM,
        false,
        HALL_Z,
        [hx1, hx1 + 0.4],
        [PARAPET, CEILING],
        &[],
    );
    // The back wall, storey by storey: only the second floor's has a way through.
    let way = [PASSAGE];
    let gap: &[[f32; 3]] = if age == Age::Now { &way } else { &[] };
    let y = [0.4, FLOORS[2] - 0.02, MATHS_TOP, PARAPET - 0.03, CEILING];
    let thick = [BACK, hx0];
    wall(m, CREAM, false, HALL_Z, thick, [y[0], y[1]], &[]);
    wall(m, CREAM, false, HALL_Z, thick, [y[1], y[2]], gap);
    wall(m, CREAM, false, HALL_Z, thick, [y[2], y[3]], &[]);
    wall(m, CREAM, false, HALL_Z, [hx0 - 0.4, hx0], [y[3], y[4]], &[]);
}

/// The ends of the front's two pavilions.
fn pavilions() -> [[f32; 2]; 2] {
    [[NORTH, MID - BETWEEN], [MID + BETWEEN, SIDES[1]]]
}
