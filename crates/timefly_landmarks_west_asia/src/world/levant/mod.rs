//! Syria, Lebanon, Palestine and Israel: Palmyra, Bosra, Aleppo, Saint Simeon, Byblos, Anjar,
//! the Cedars of God, the fair at Tripoli, Masada, Acre, Avdat, Megiddo, the bell caves of
//! Bet Guvrin, the tombs of Bet She'arim, the caves of Mount Carmel, Bethlehem, Hebron, Sebastia,
//! Saint Hilarion, Battir and Dizengoff Square. The Roman parts use the kit in
//! [`greek`](super::greek), the mud-brick ones that in [`persia`](super::persia).
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{PLAIN, Temple};
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{ASHLAR, BRONZE, CLAY_TILE, EARTH, MARBLE, PATCH, RUBBLE, SCRUB, TIMBER, WORN};
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

pub(super) mod acre;
mod aleppo;
mod anjar;
mod avdat;
mod battir;
mod bosra;
mod byblos;
mod carmel;
mod cedars;
mod dizengoff;
mod guvrin;
mod hebron;
mod hilarion;
#[cfg(test)]
mod levant_extra_tests;
mod masada;
mod megiddo;
pub(super) mod nativity;
mod palmyra;
mod sebastia;
mod shearim;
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
        "byblos-castle" => byblos::castle(s),
        "byblos-obelisk-temple" => byblos::obelisks(s),
        "anjar" => anjar::city(s),
        "cedars-of-god" => cedars::grove(s),
        "tripoli-fair" => tripoli::fair(s),
        "masada" => masada::rock(s),
        "acre-hospitaller-fortress" => acre::fortress(s),
        "acre-jazzar-mosque" => acre::mosque(s),
        "avdat" => avdat::town(s),
        "megiddo" => megiddo::mound(s),
        "bet-guvrin-bell-caves" => guvrin::bells(s),
        "bet-shearim" => shearim::tombs(s),
        "carmel-caves" => carmel::cliff(s),
        "church-of-the-nativity" => nativity::church(s),
        "hebron-ibrahimi-mosque" => hebron::enclosure(s),
        "sebastia" => sebastia::hill(s),
        "saint-hilarion" => hilarion::monastery(s),
        "battir" => battir::terraces(s),
        "dizengoff-square" => dizengoff::square(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// `outline` moved out from the origin by `d` on every side.
fn wider(outline: &[Vec2], d: f32) -> Vec<Vec2> {
    outline.iter().map(|p| *p + p.normalize() * d).collect()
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
