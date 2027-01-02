//! A cupboard with a hundred doors, a cave with everybody in it, some islands, and a hut you've got to stay in for a week.
use super::gulfs::camel;
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{LOW, OAK, THATCH, beasts::bird, ease, hut},
    moons::{folk, odd, tone},
    rift::{cow, ground, mix, slow},
};

mod desert;
mod islands;
mod kings;
mod stores;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ghirza-tombs" => desert::ghirza(s),
        "ptolemais-cisterns" => desert::ptolemais(s),
        "haua-fteah" => desert::haua(s),
        "qasr-al-haj" => stores::haj(s),
        "awjila-mosque" => stores::awjila(s),
        "mariam-square" => stores::mariam(s),
        "venns-town" => islands::venn(s),
        "silhouette-island" => islands::silhouette(s),
        "farenya-house" => islands::farenya(s),
        "baro-pond" => kings::baro(s),
        "niani" => kings::niani(s),
        "fougoumba-hut" => kings::fougoumba(s),
        "bassari-village" => kings::bassari(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const SAND: Colour = [214, 170, 116];
const LIMESTONE: Colour = [206, 182, 142];

/// Sand that's been blown about.
fn sandy(p: Vec2) -> Colour {
    mix(SAND, [188, 142, 98], 0.5 + 0.8 * slow(p, 0.05))
}
