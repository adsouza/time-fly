//! The lowest lake, the red hill at the corner of the sea, and some cupboards up a cliff.
use super::congo::{ape, forest, giant};
use super::gulfs::camel;
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{KOB, beast, bird, croc, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{ground, mix, slow, thorn},
};

mod cliffs;
mod shores;
mod towns;
mod woods;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "lady-of-mali" => cliffs::lady(s),
        "nok-granaries" => cliffs::nok(s),
        "abourma-engravings" => cliffs::abourma(s),
        "randa-tumuli" => cliffs::randa(s),
        "glidji-stone" => towns::glidji(s),
        "bassar-furnaces" => towns::bassar(s),
        "djibouti-station" => towns::station(s),
        "lake-assal" => shores::assal(s),
        "moucha-mangrove" => shores::moucha(s),
        "ras-siyyan" => shores::siyyan(s),
        "bossou-bridge" => woods::bossou(s),
        "badiar-pool" => woods::badiar(s),
        "fazao-elephants" => woods::fazao(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Lava that's gone cold, and it's in no hurry to be anything else.
const BASALT: Colour = [92, 76, 70];
