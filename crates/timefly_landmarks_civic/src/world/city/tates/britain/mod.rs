//! Tate Britain on Millbank (Sidney Smith, opened in 1897 as the National Gallery of British
//! Art), its sculpture galleries of 1937 and Stirling's Clore Gallery of 1987.
//!
//! `+x` looks north-east down Millbank and `+z` across the road to the Thames. The fly comes up
//! the steps, between the columns and through a vestibule into the rotunda. From there a vaulted
//! hall of sculpture runs to the back, with four rooms of pictures along each side of it.
//!
//! The outline is OpenStreetMap's. Every height and the rooms' sizes are estimates.
mod front;
mod rooms;
mod rotunda;
#[cfg(test)]
mod tests;

use super::*;

const PORTLAND: Colour = [208, 202, 186];
const BASEMENT: Colour = [184, 178, 162];
const SHADE: Colour = [160, 154, 140];
const LEAD: Colour = [116, 124, 128];
const PANE: Colour = [48, 56, 62];
const LAWN: Colour = [104, 132, 76];
const PATH: Colour = [168, 160, 146];
const PLASTER: Colour = [176, 170, 154];
const MARBLE: Colour = [196, 192, 182];
const DOOR: Colour = [84, 60, 40];
const SKYLIGHT: Colour = [208, 216, 216];

/// The middle of the front, and half its length.
const MID: f32 = -27.2;
const HALF: f32 = 42.5;
/// The front, and the back since 1937 and before.
const FRONT: f32 = 54.;
const BACK: f32 = -63.5;
const OLD_BACK: f32 = -21.6;
/// The street and the main floor over the basement.
const STREET: f32 = 0.6;
const LEVEL: f32 = 4.2;
/// The roofs of the galleries, the cornice's foot and the parapet's top.
const EAVES: f32 = 14.5;
const PARAPET: f32 = 17.;
/// Half the middle strip: the rotunda's square, the vestibule and the sculpture hall.
const SQUARE: f32 = 10.5;
/// The rotunda's middle and half its width; the head of the ways out of it.
const ROTUNDA_Z: f32 = 34.1;
const ROTUNDA: f32 = 8.;
const ARCH_TOP: f32 = LEVEL + 5.;
/// The sculpture hall: half its width, its walls' outer faces, and where it ends.
const NAVE: f32 = 5.4;
const NAVE_WALL: f32 = 6.6;
const NAVE_END: f32 = -44.2;
/// How far out the picture rooms' wings go, and where they are parted along the hall.
const ROOMS_OUT: f32 = 26.5;
const PARTS: [f32; 5] = [SQUARE_FRONT, SQUARE_BACK, 1., OLD_BACK, NAVE_END];
const SQUARE_FRONT: f32 = ROTUNDA_Z + SQUARE;
const SQUARE_BACK: f32 = ROTUNDA_Z - SQUARE;

/// How much of the gallery stands.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Age {
    /// The front half, as it was at the turn of the century.
    First,
    /// The whole block, with the sculpture hall that Duveen gave.
    Duveen,
    /// The Clore Gallery too.
    Clore,
}

pub(super) fn draw(s: &mut Site) {
    let age = match s.phase {
        Some("first") => Age::First,
        Some("duveen") => Age::Duveen,
        _ => Age::Clore,
    };
    grounds(s, age);
    masses(s, age);
    front::draw(s, age);
    if s.near() {
        rotunda::draw(s);
        rooms::draw(s, age);
    } else {
        s.dome_on(
            LEAD,
            [MID, ROTUNDA_Z],
            rotunda::DRUM_TOP,
            ROTUNDA + 0.8,
            rotunda::RISE,
        );
    }
    if age == Age::Clore {
        clore(s);
    }
}

/// Lawns on Millbank, with a path up to the steps.
fn grounds(s: &mut Site, age: Age) {
    s.block(PATH, [0., 0., 142., 140.], -1., STREET);
    let y = [STREET - 0.1, STREET + 0.06];
    let [a, b] = [MID - 16., MID + 16.];
    s.block(LAWN, rect([-70., a, FRONT + 4., 69.]), y[0], y[1]);
    let end = if age == Age::Clore { 44. } else { 69. };
    s.block(LAWN, rect([b, end, FRONT + 4., 69.]), y[0], y[1]);
    if age == Age::First {
        s.block(LAWN, rect([-70., 69., -69., OLD_BACK - 5.]), y[0], y[1]);
    }
    if age != Age::Clore {
        s.block(LAWN, rect([20., 69., -20., 50.]), y[0], y[1]);
    }
    trees(
        s,
        &[[-64., 63.], [-52., 65.], [4., 63.], [16., 65.], [30., 62.]],
        10.,
    );
}

/// The block round the rooms, and all of it from afar.
fn masses(s: &mut Site, age: Age) {
    let back = if age == Age::First { OLD_BACK } else { BACK };
    let [x0, x1] = [MID - HALF, MID + HALF];
    let whole = rect([x0, x1, back, FRONT]);
    if s.near() {
        let deep = if age == Age::First {
            OLD_BACK
        } else {
            NAVE_END
        };
        for [a, b, c, d] in [
            [x0, MID - ROOMS_OUT, back, FRONT],
            [MID + ROOMS_OUT, x1, back, FRONT],
            [MID - ROOMS_OUT, MID - SQUARE, SQUARE_FRONT, FRONT],
            [MID + SQUARE, MID + ROOMS_OUT, SQUARE_FRONT, FRONT],
        ] {
            s.block(PORTLAND, rect([a, b, c, d]), 0., EAVES);
        }
        if deep > back {
            let behind = [MID - ROOMS_OUT, MID + ROOMS_OUT, back, deep - 0.05];
            s.block(PORTLAND, rect(behind), 0., EAVES);
        }
    } else {
        s.block(PORTLAND, whole, 0., EAVES);
        let end = if age == Age::First {
            OLD_BACK
        } else {
            NAVE_END - 1.4
        };
        let spine = [MID - NAVE_WALL, MID + NAVE_WALL, end, SQUARE_BACK];
        s.block(LEAD, rect(spine), EAVES, rooms::SPINE);
        s.block(
            PORTLAND,
            [MID, ROTUNDA_Z, 2. * ROTUNDA + 2.4, 2. * ROTUNDA + 2.4],
            EAVES,
            rotunda::DRUM_TOP,
        );
    }
    // The parapet round the roof.
    let [x, z, w, d] = whole;
    for side in [-1., 1.] {
        s.block(
            PORTLAND,
            [x, z + side * (d / 2. - 0.5), w, 1.],
            EAVES,
            PARAPET,
        );
        s.block(
            PORTLAND,
            [x + side * (w / 2. - 0.5), z, 1., d - 2.],
            EAVES,
            PARAPET,
        );
    }
}

/// The Clore Gallery: two low wings round a garden, gridded with stone round panels of stucco,
/// their door in a glass gable with green bars.
fn clore(s: &mut Site) {
    const STUCCO: Colour = [206, 172, 112];
    const GREEN: Colour = [70, 158, 92];
    let top = 12.4;
    let (long, arm) = ([MID + HALF, 69.7, 19., 42.], [46., 69.7, 42., 64.]);
    for at in [long, arm] {
        s.block(STUCCO, rect(at), 0., top);
        s.course(PORTLAND, rect(at), [top - 0.6, top + 0.02], 0.12);
    }
    if !s.near() {
        return;
    }
    let step = 4_f32;
    let sides: [(Wall, f32); 5] = [
        (Wall::new([30.65, 42.], [0., 1.], s.lod), 30.7),
        (Wall::new([46., 53.], [-1., 0.], s.lod), 22.),
        (Wall::new([57.85, 64.], [0., 1.], s.lod), 23.7),
        (Wall::new([69.7, 41.5], [1., 0.], s.lod), 45.),
        (Wall::new([42.5, 19.], [0., -1.], s.lod), 54.),
    ];
    for (side, len) in sides {
        let n = (len / step).round() as usize;
        let part = s.m.part(PORTLAND);
        for k in 0..=n {
            let u = len * (k as f32 / n as f32 - 0.5);
            side.rib(part, [u - 0.3, u + 0.3], [STREET, top - 0.6], 0.1);
        }
        for y in [4.2, 8.] {
            side.rib(part, [-len / 2., len / 2.], [y, y + 0.6], 0.1);
        }
    }
    let door = Wall::new([31., 42.], [0., 1.], s.lod);
    let glass = [[-4.2, 0.6], [4.2, 0.6], [4.2, 5.6], [0., 9.8], [-4.2, 5.6]];
    let pane = glass.map(|[u, y]| door.point(u, y, 0.14));
    face(s.m.part(PANE), &pane, Vec3::Z);
    let bars = s.m.part(GREEN);
    for u in [-4.2, -2.1, 0., 2.1, 4.2f32] {
        let head = 9.8 - u.abs();
        door.rib(bars, [u - 0.1, u + 0.1], [0.6, head], 0.24);
    }
    for y in [3.1, 5.6] {
        door.rib(bars, [-4.2, 4.2], [y - 0.1, y + 0.1], 0.24);
    }
    for side in [-1., 1.] {
        let (a, b) = (door.point(side * 4.2, 5.6, 0.2), door.point(0., 9.8, 0.2));
        crate::parts::wire(bars, a, b, 0.14);
    }
    // The pool and the pergola before it.
    s.block(WATER, [32., 53., 20., 9.], STREET - 0.1, STREET + 0.05);
    for k in 0..6 {
        let x = 23.5 + 3.4 * k as f32;
        s.block(PORTLAND, [x, 47.4, 0.35, 0.35], STREET, 3.4);
    }
    s.block(GREEN, [32., 47.4, 18., 0.5], 3.4, 3.7);
}
