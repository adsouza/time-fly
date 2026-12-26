//! Syria, Iraq and Lebanon: Palmyra, Bosra, Aleppo, Saint Simeon, Hatra, Ashur, Erbil, Byblos,
//! Anjar, the Cedars of God, the fair at Tripoli and Beaufort Castle. The Roman parts use the kit
//! in [`greek`](super::greek), the mud-brick ones that in [`persia`](super::persia).
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::Temple;
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{ASHLAR, BRONZE, CLAY_TILE, EARTH, MARBLE, PATCH, RUBBLE, SCRUB, TIMBER, WORN};
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

mod aleppo;
mod anjar;
mod ashur;
mod beaufort;
mod bosra;
mod byblos;
mod cedars;
mod erbil;
mod hatra;
mod palmyra;
mod simeon;
#[cfg(test)]
mod tests;
mod tripoli;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "palmyra-bel-temple" => palmyra::bel(s),
        "palmyra-arch" => palmyra::street(s),
        "palmyra-theatre" => palmyra::theatre(s),
        "bosra-theatre" => bosra::theatre(s),
        "aleppo-citadel" => aleppo::citadel(s),
        "aleppo-great-mosque" => aleppo::mosque(s),
        "saint-simeon" => simeon::church(s),
        "hatra-great-temple" => hatra::sanctuary(s),
        "ashur-ziggurat" => ashur::ziggurat(s),
        "erbil-citadel" => erbil::citadel(s),
        "byblos-castle" => byblos::castle(s),
        "byblos-obelisk-temple" => byblos::obelisks(s),
        "anjar" => anjar::city(s),
        "cedars-of-god" => cedars::grove(s),
        "tripoli-fair" => tripoli::fair(s),
        "beaufort-castle" => beaufort::castle(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The honey-coloured limestone of the desert cities.
pub(super) const HONEY: Colour = [216, 188, 142];
pub(super) const HONEY_WORN: Colour = [192, 162, 118];

/// How far out from the origin `outline` lies toward `way`.
pub(super) fn reach(outline: &[Vec2], way: Vec2) -> f32 {
    let mut far = 0_f32;
    for (i, &a) in outline.iter().enumerate() {
        let edge = outline[(i + 1) % outline.len()] - a;
        let across = way.perp_dot(edge);
        if across.abs() < 1e-6 {
            continue;
        }
        let (along, out) = (a.perp_dot(way) / across, a.perp_dot(edge) / across);
        if (0. ..=1.).contains(&along) && out > 0. {
            far = far.max(out);
        }
    }
    far
}

impl Site<'_> {
    /// A hill with a flat top, from the outline of its `foot` on the ground up to that of its
    /// `top`, `h` high. Both go round the origin.
    pub(super) fn hill(&mut self, c: Colour, cap: Colour, foot: &[Vec2], top: &[Vec2], h: f32) {
        let n = self.steps(72, 36, 18);
        let ring = |line: &[Vec2], y: f32| -> Vec<Vec3> {
            (0..n)
                .map(|i| {
                    let way = radial(i, n);
                    point(way * reach(line, way), y)
                })
                .collect()
        };
        let (low, high) = (ring(foot, 0.), ring(top, h));
        for i in 0..n {
            let j = (i + 1) % n;
            let out = low[i] + Vec3::Y * 3.;
            face(self.m.part(c), &[low[i], low[j], high[j], high[i]], out);
            face(self.m.part(cap), &[Vec3::Y * h, high[i], high[j]], Vec3::Y);
        }
        let half = foot.iter().fold(Vec2::ZERO, |m, p| m.max(p.abs()));
        self.heap(half, 9., |p| {
            let way = p.normalize_or(Vec2::X);
            let (a, b, r) = (reach(foot, way), reach(top, way), p.length());
            h * ((a - r) / (a - b).max(0.1)).clamp(0., 1.)
        });
    }
}
