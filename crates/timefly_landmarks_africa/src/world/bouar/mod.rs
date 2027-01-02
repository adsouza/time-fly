//! Right in the middle of Africa, and then a bit by the sea. There's stones, and a train that forgot where it was going.
use super::congo::{ape, forest, giant};
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, KOB, beast, bird, croc, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow},
};
use crate::world::falls::Fall;

mod stones;
mod towns;
mod trees;
mod wet;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bouar-megaliths" => stones::bouar(s),
        "lengo-engravings" => stones::lengo(s),
        "bangui-iron" => stones::iron(s),
        "ndele-tata" => stones::tata(s),
        "zinga-railway" => towns::zinga(s),
        "bangui-cathedral" => towns::cathedral(s),
        "providence-island" => towns::providence(s),
        "mbaere-bodingue" => trees::mbaere(s),
        "aka-camp" => trees::aka(s),
        "gola-forest" => trees::gola(s),
        "sudd" => wet::sudd(s),
        "mbi-falls" => wet::mbi(s),
        "blue-lake-nimba" => wet::blue(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
