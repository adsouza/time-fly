//! The Holy Land: Masada, Acre, Avdat, Megiddo, the bell caves of Bet Guvrin, the tombs of
//! Bet She'arim, the caves of Mount Carmel, Bethlehem, Hebron, Sebastia and Saint Hilarion.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{PLAIN, Temple};
use super::greek::{ASHLAR, CLAY_TILE, EARTH, MARBLE, PATCH, SCRUB, TIMBER};
use super::levant::{HONEY_WORN, reach};
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

pub(super) mod acre;
mod avdat;
mod carmel;
mod guvrin;
mod hebron;
mod hilarion;
mod masada;
mod megiddo;
pub(super) mod nativity;
mod sebastia;
mod shearim;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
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
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// `outline` moved out from the origin by `d` on every side.
fn wider(outline: &[Vec2], d: f32) -> Vec<Vec2> {
    outline.iter().map(|p| *p + p.normalize() * d).collect()
}

impl Site<'_> {}
