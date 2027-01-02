//! Drums, a stone with two men's names on it, and some grass that nobody's finished counting.
use super::congo::{ape, forest, giant};
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, KOB, beast, bird, croc, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};
use crate::world::falls::Fall;

mod coast;
mod hills;
mod kings;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "gishora-drums" => kings::gishora(s),
        "mpotsa-grove" => kings::mpotsa(s),
        "livingstone-stanley-rock" => kings::rock(s),
        "deim-zubeir" => kings::trench(s),
        "nyakazu-fault" => hills::nyakazu(s),
        "karera-falls" => hills::karera(s),
        "kibira-forest" => hills::kibira(s),
        "ruvubu-river" => hills::ruvubu(s),
        "lake-rwihinda" => hills::rwihinda(s),
        "bushbushle" => coast::bushbushle(s),
        "hobyo-dunes" => coast::hobyo(s),
        "mogadishu-lighthouse" => coast::lighthouse(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
