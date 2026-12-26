//! The Sedlec Ossuary: the cemetery Church of All Saints at Sedlec, by Kutná Hora, and the
//! charnel house under it, which the fly may enter.
//!
//! Two chapels stand one over the other. The lower, half under the churchyard, is a square of
//! nine vaulted bays on four piers; it holds the bones of some 40,000 people. The upper stands
//! on its roof. The stages: the chapels (about 1400), the bones stacked in pyramids (by
//! tradition from 1511), Jan Santini Aichel's west front, porch and stucco (1703–1710), and
//! František Rint's garlands, chandelier and coat of arms, all of bone (1870).
//!
//! Local `+x` points east, from the porch to the altar, and `+z` south; `y` runs up from the pit
//! the ground is cut to for the lower chapel's floor.
use super::*;
use crate::interiors as kit;

mod bones;
mod hall;
mod outside;
mod rint;
#[cfg(test)]
mod tests;

const ID: &str = "sedlec-ossuary";

/// The lower chapel's floor, the churchyard (as deep as the entry's `cut_m` cuts), the porch's
/// floor, and the terrace over the lower chapel that the upper one stands on.
const FLOOR: f32 = kit::FLOOR_Y;
const YARD: f32 = 3.;
const PORCH: f32 = 3.5;
const TERRACE: f32 = 7.6;
/// Half the lower chapel inside and out.
const IN: f32 = 10.3;
const OUT: f32 = 11.9;
/// The piers stand this far off the axes, and they and the arches between them are this wide.
const PIER: f32 = 3.35;
const BAND: f32 = 1.1;
/// The three bays each way, between the arches.
const BAYS: [[f32; 2]; 3] = [[-IN, -3.9], [-2.8, 2.8], [3.9, IN]];
/// Where the vault springs, its crown, how far the arches hang under it, and its masonry's top.
const SPRING: f32 = FLOOR + 2.4;
const CROWN: f32 = FLOOR + 6.;
const DROP: f32 = 0.35;
const LID: f32 = CROWN + 0.25;
/// The porch: its west face, half its width, its walls, and its ceiling.
const PORCH_X: f32 = -19.5;
const PORCH_Z: f32 = 3.4;
const PORCH_WALL: f32 = 0.5;
const PORCH_TOP: f32 = 7.5;
/// The entrance: half its width, and its head.
const DOOR: [f32; 2] = [0.8, PORCH + 2.4];
/// The arch from the porch to the lower chapel: half its width, its springing, its crown.
const ARCH: [f32; 3] = [2.2, 4.1, 6.5];
/// The stairs down through it: their head, their foot and their steps.
const STAIRS: [f32; 2] = [-11.95, -7.1];
const STEPS: usize = 16;

const PLASTER: Colour = [200, 195, 182];
const STUCCO: Colour = [212, 202, 180];
const RUBBLE: Colour = [176, 162, 136];
const ASHLAR: Colour = [146, 131, 106];
const LIMEWASH: Colour = [228, 224, 214];
const SLATE: Colour = [70, 76, 84];
const COPPER: Colour = [52, 50, 50];
const OAK: Colour = [66, 46, 32];
const IRON: Colour = [38, 36, 36];
const FLAG: Colour = [128, 116, 104];
const RED_TILE: Colour = [140, 82, 62];
const GREY_TILE: Colour = [104, 102, 98];
const MARBLE: Colour = [72, 80, 88];
const GILT: Colour = [186, 146, 66];
const PANE: Colour = [156, 168, 166];
/// The upper chapel's windows, dark from outside.
const LEADED: Colour = [44, 50, 56];

/// How far the building has come.
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
enum Stage {
    Gothic,
    Pyramids,
    Santini,
    Rint,
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != ID {
        return None;
    }
    let stage = match s.phase? {
        "gothic" => Stage::Gothic,
        "pyramids" => Stage::Pyramids,
        "santini" => Stage::Santini,
        "rint" => Stage::Rint,
        _ => return None,
    };
    outside::upper(s, stage);
    if s.near() {
        outside::porch(s, stage);
        hall::shell(s, stage);
        hall::porch(s, stage);
        way_in(s);
    } else {
        s.block(RUBBLE, [0., 0., 2. * OUT, 2. * OUT], -0.5, TERRACE);
        let long = -OUT - PORCH_X;
        let at = [0.5 * (PORCH_X - OUT), 0., long, 2. * PORCH_Z];
        s.block(LIMEWASH, at, 2., 7.9);
        s.taper(SLATE, at, 7.9, 10., [long - 3., 0.3]);
    }
    if s.full() {
        hall::fittings(s, stage);
        bones::pyramids(s, stage);
        if stage == Stage::Rint {
            rint::works(s);
        }
    }
    Some(())
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The entrance's doors, and the lamps of the porch and the lower chapel.
fn way_in(s: &mut Site) {
    let [half, head] = DOOR;
    let plane = [PORCH_X + 0.3, 1.];
    s.m.hang_doors(OAK, false, &[[-half, half, head]], plane, PORCH);
    let door = s.m.doors[0];
    s.m.light_doorway(&door);
    let porch = [
        v(PORCH_X + 0.4, PORCH - 0.1, PORCH_WALL - PORCH_Z - 0.1),
        v(-IN - 0.1, PORCH_TOP + 0.1, PORCH_Z - PORCH_WALL + 0.1),
    ];
    s.m.light(v(-15., 6.2, 0.), 4., porch);
    let hall = [
        v(-IN - 0.1, FLOOR - 0.1, -IN - 0.1),
        v(IN + 0.1, CROWN + 0.1, IN + 0.1),
    ];
    for (x, x_of) in [-7.1, 0., 7.1].into_iter().zip(0..) {
        for (z, z_of) in [-7.1, 0., 7.1].into_iter().zip(0..) {
            // The chandelier's candles in the middle; over the pyramids in the corners.
            let (y, reach) = match (x_of == 1, z_of == 1) {
                (true, true) => (4.7, 5.5),
                (false, false) => (6., 3.2),
                _ => (5., 3.6),
            };
            s.m.light(v(x, y, z), reach, hall);
        }
    }
}

/// An opening through a wall: from and to along it, and its sill and head.
type Hole = [f32; 4];

/// A wall with `holes` in it, as [`kit::wall`] draws one with doorways.
fn pierced(
    m: &mut Model,
    colour: Colour,
    on_x: bool,
    [along, across, y]: [[f32; 2]; 3],
    holes: &[Hole],
) {
    let mut cuts: Vec<f32> = holes.iter().flat_map(|h| [h[2], h[3]]).chain(y).collect();
    cuts.retain(|c| (y[0]..=y[1]).contains(c));
    cuts.sort_by(f32::total_cmp);
    cuts.dedup();
    for w in cuts.windows(2) {
        let mid = 0.5 * (w[0] + w[1]);
        let gaps: Vec<[f32; 3]> = holes
            .iter()
            .filter(|h| h[2] < mid && mid < h[3])
            .map(|h| [h[0], h[1], w[1]])
            .collect();
        kit::wall(m, colour, on_x, along, across, [w[0], w[1]], &gaps);
    }
}

/// A place in a wall: a point off a hole's middle, and how far through the wall it lies.
type At<'a> = &'a dyn Fn(Vec2, f32) -> Vec3;

/// Rounds a square hole of half extents `half` to an oval (or its head alone to an arch, unless
/// `foot`), through the wall from the first depth, in the first colour, to the second.
fn rounded(m: &mut Model, at: At, half: Vec2, foot: bool, through: [(f32, Colour); 2], n: usize) {
    let quarters: &[[f32; 2]] = if foot {
        &[[1., 1.], [-1., 1.], [-1., -1.], [1., -1.]]
    } else {
        &[[1., 1.], [-1., 1.]]
    };
    let [(a, inner), (b, outer)] = through;
    for &q in quarters {
        let corner = half * Vec2::from(q);
        let edge = |k: usize| corner * Vec2::from_angle(0.5 * PI * k as f32 / n as f32);
        for k in 0..n {
            let [p, q] = [edge(k), edge(k + 1)];
            for (w, other, colour) in [(a, b, inner), (b, a, outer)] {
                let out = at(p, w) - at(p, other);
                face(m.part(colour), &[corner, p, q].map(|c| at(c, w)), out);
            }
            let soffit = [at(p, a), at(q, a), at(q, b), at(p, b)];
            let inward = at(Vec2::ZERO, a) - at(0.5 * (p + q), a);
            face(m.part(inner), &soffit, inward);
        }
    }
}
