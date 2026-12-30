//! Casa Loma (E. J. Lennox, 1911 to 1914), the castle that Sir Henry Pellatt built on the
//! escarpment over Toronto.
//!
//! `+x` runs east along the front and `+z` south, over the terrace to the city. The fly comes in
//! from the north, under the carriage porch and through the foot of the square tower, into the
//! great hall, which is open to its roof. From there an oak corridor runs east to the
//! conservatory, with the library and the dining room on its sunny side and the study on the other.
//!
//! The outline, the towers' places and most heights are OpenStreetMap's. The order of the rooms is
//! that of the city's heritage report; their sizes, and what stands in them, are estimates from
//! photographs.
mod dress;
mod hall;
mod palm;
mod rooms;
#[cfg(test)]
mod tests;
mod towers;
mod walls;

use super::super::galleries::*;
use super::*;
use crate::interiors::{deco_box, solid_box};
use dress::*;
// Its own, not the galleries'.
use dress::{daylight, lamp};

/// Credit Valley sandstone, the cast stone round the windows and on the battlements, red tiles.
const SANDSTONE: Colour = [142, 138, 130];
const CAST: Colour = [206, 200, 184];
const TILES: Colour = [158, 72, 56];
/// Leaded glass from outside, and from inside by day.
const LEADED: Colour = [44, 52, 58];
const DAY: Colour = [214, 224, 224];
const LEAD: Colour = [72, 74, 76];
const PAVING: Colour = [172, 164, 150];
const LAWN: Colour = [104, 136, 74];
const HEDGE: Colour = [62, 92, 50];
/// Inside: plaster, the dark timber of the hall, oak and mahogany.
const PLASTER: Colour = [224, 216, 198];
/// Mouldings and window frames indoors, smooth where [`CAST`] is weathered.
const TRIM: Colour = [212, 205, 190];
const TIMBER: Colour = [66, 48, 36];
const OAK: Colour = [122, 82, 50];
const OAK_LIGHT: Colour = [146, 102, 64];
const MAHOGANY: Colour = [100, 48, 34];
const MAHOGANY_LIGHT: Colour = [124, 62, 44];
const BOARDS: Colour = [134, 98, 64];
const GILT: Colour = [196, 154, 78];
const IRON: Colour = [54, 54, 58];
const SOOT: Colour = [30, 27, 26];
const CRIMSON: Colour = [138, 34, 40];

/// The ground before the doors, the terrace, the main floor, and its ceilings.
const GROUND: f32 = 0.6;
const TERRACE: f32 = 0.95;
const FLOOR: f32 = 1.1;
const CEILING: f32 = 5.3;
/// The foot of the main roofs and the ridge of the great hall's.
const EAVES: f32 = 10.9;
const RIDGE: f32 = 18.;
/// The main range from north to south, and its ridge.
const RANGE_Z: [f32; 2] = [-4.2, 15.4];
const MID_Z: f32 = 5.6;
/// The great hall between its partitions.
const HALL_X: [f32; 2] = [-18.5, -5.9];
const HALL_Z: [f32; 2] = [-3.6, 14.8];
/// The corridor to the conservatory.
const ALLEY_Z: [f32; 2] = [3.2, 6.7];
/// The ways from room to room: from, to and their head.
const ALLEY_WAY: &[[f32; 3]] = &[[ALLEY_Z[0], ALLEY_Z[1], 4.6]];
const OAK_WAY: &[[f32; 3]] = &[[4.8, 6.6, 4.]];
const PORCH_WAY: &[[f32; 3]] = &[[-10.5, -7.3, 4.4]];

pub(super) fn draw(s: &mut Site) {
    grounds(s);
    walls::draw(s);
    towers::draw(s);
    palm::draw(s);
    if s.near() {
        hall::draw(s);
        rooms::draw(s);
    }
    s.m.finish_matte(|c| match c {
        SANDSTONE | CAST => Finish::Stone,
        TILES => Finish::RoofTile,
        BOARDS => Finish::Planking,
        _ => Finish::Matte,
    });
}

/// The carriage drive with its fountain, and the terrace over the city.
fn grounds(s: &mut Site) {
    mass(s, PAVING, [-24., 8., -30.8, -7.], [-1., GROUND]);
    mass(s, PAVING, [-31.8, 24., 15.4, 28.4], [-1., TERRACE]);
    for at in [
        [-37.8, -24., -30.8, -16.],
        [21.4, 37.8, -30.8, -3.4],
        [24.6, 37.8, 13.4, 30.8],
        [-37.8, -32.4, 16., 30.8],
    ] {
        mass(s, LAWN, at, [0., GROUND + 0.02]);
    }
    if !s.near() {
        return;
    }
    fountain(s, v(-8.9, GROUND, -26.4));
    for [x0, x1] in [[-23., -14.5], [-3.4, 3.]] {
        mass(s, HEDGE, [x0, x1, -30.4, -29.3], [GROUND, 1.6]);
    }
    balustrade(s, [-31.6, 28.2], [-6., 28.2]);
    balustrade(s, [-2., 28.2], [23.8, 28.2]);
    balustrade(s, [23.8, 28.2], [23.8, 23.4]);
    balustrade(s, [-31.6, 25.4], [-31.6, 28.2]);
    trees(
        s,
        &[
            [-33., -26.],
            [-27.5, -20.5],
            [26., -27.],
            [33.5, -22.],
            [27., -9.],
            [33.5, 19.],
            [28., 26.5],
            [-35., 21.],
        ],
        9.,
    );
}

/// Three basins of water, one over the other.
fn fountain(s: &mut Site, at: Vec3) {
    let c = [at.x, at.z];
    for (r, y) in [(3.9, 0.55), (1.9, 1.3), (0.9, 1.9)] {
        s.turn(SANDSTONE, c, &[(r, at.y - 0.3), (r, at.y + y)]);
        let ring: Vec<Vec3> = (0..20)
            .map(|k| point(v2(at.x, at.z) + radial(k, 20) * (r - 0.3), at.y + y + 0.02))
            .collect();
        face(s.m.part(WATER), &ring, Vec3::Y);
    }
    s.roundel(
        CAST,
        c,
        &[(0.3, at.y + 1.9), (0.1, at.y + 2.5), (0., at.y + 2.6)],
    );
}
