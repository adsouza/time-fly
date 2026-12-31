//! Riverbank State Park in Harlem, on the roof of the North River sewage plant: the platform going
//! up in the Hudson in the 1970s, the plant behind its concrete arches, the park of 1993 with its
//! halls, fields and pools, and the Totally Kid Carousel, whose beasts local children drew.
//!
//! Laid out from OpenStreetMap's outlines, the laser survey of 2013 to 2014 and an aerial photograph
//! of 2025. Local `+x` runs uptown along the river (bearing 26.8°) and `+z` inland; heights are over
//! the water. [`roof_park`] holds the roof's outline and height, which the streets read too.
mod carousel;
mod courts;
mod critters;
mod gardens;
mod halls;
mod people;
mod plant;
mod platform;
#[cfg(test)]
mod tests;
mod track;

use super::*;
use timefly_core::landmarks::roof_park::{self, COURTS_M, LAWN_M, NORTH, SOUTH};
use timefly_landmarks_kit::parts::{triangulate, within};

/// How far under the water the plant's walls and piles go down (m).
const BED_M: f32 = -8.;
const CONCRETE: Colour = [188, 180, 164];
const PAVING: Colour = [186, 160, 142];
const RUST: Colour = [128, 78, 54];
const TIMBERS: Colour = [104, 90, 76];
const RED_STEEL: Colour = [176, 60, 48];
const PANEL: Colour = [226, 226, 218];
/// The pale green of the halls' and the carousel's roofs.
const MINT: Colour = [176, 208, 194];
const CHALK: Colour = [238, 236, 228];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != roof_park::PARK {
        return None;
    }
    match s.phase? {
        "platform" => platform::draw(s),
        "works" => {
            plant::draw(s);
            roof(s, CONCRETE, LAWN_M, &[]);
            halls::frames(s);
        }
        phase @ ("park" | "carousel") => {
            plant::draw(s);
            park(s, phase == "carousel");
        }
        _ => return None,
    }
    s.m.batch_flat_parts();
    s.m.tell_colours_apart();
    Some(())
}

fn park(s: &mut Site, ride: bool) {
    sheet(s, PAVING, &SOUTH.map(Vec2::from), COURTS_M + 0.04);
    roof(s, PAVING, LAWN_M + 0.04, &[gardens::pool_deck()]);
    halls::draw(s);
    track::draw(s);
    courts::draw(s);
    gardens::draw(s);
    if ride {
        carousel::draw(s);
    }
    people::draw(s);
}

/// The roof over the plant at `y`, but for its `holes`.
fn roof(s: &mut Site, c: Colour, y: f32, holes: &[Vec<Vec2>]) {
    let mut rings = vec![NORTH.map(Vec2::from).to_vec()];
    rings.extend_from_slice(holes);
    let part = s.m.part(c);
    for quad in ny_pools::basins::bands(&rings) {
        face(part, &quad.map(|p| point(p, y)), Vec3::Y);
    }
}

fn area(ring: &[Vec2]) -> f32 {
    let next = ring.iter().cycle().skip(1);
    ring.iter().zip(next).map(|(a, b)| a.perp_dot(*b)).sum()
}

/// A level sheet of `c` over a ring of corners.
fn sheet(s: &mut Site, c: Colour, ring: &[Vec2], y: f32) {
    let part = s.m.part(c);
    for t in triangulate(ring) {
        face(part, &t.map(|i| point(ring[i], y)), Vec3::Y);
    }
}

/// [`sheet`] over the box `[x0, x1, z0, z1]`.
fn mat(s: &mut Site, c: Colour, [x0, x1, z0, z1]: [f32; 4], y: f32) {
    let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(Vec2::from);
    sheet(s, c, &ring, y);
}

/// A painted line from `a` to `b`, `w` wide.
fn line(s: &mut Site, c: Colour, [a, b]: [[f32; 2]; 2], w: f32, y: f32) {
    let [a, b] = [Vec2::from(a), Vec2::from(b)];
    let side = (b - a).normalize().perp() * 0.5 * w;
    sheet(s, c, &[a - side, b - side, b + side, a + side], y);
}

/// The outline of an oval about `at` with these half sizes.
fn oval(at: [f32; 2], half: [f32; 2], n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|k| Vec2::from(at) + radial(k, n) * Vec2::from(half))
        .collect()
}

/// A number from 0 to 1 that depends only on `i`.
fn chance(i: usize) -> f32 {
    (i as f32 * 0.618_034 + 0.13 * (i % 7) as f32).fract()
}
