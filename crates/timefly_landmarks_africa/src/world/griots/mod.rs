//! Mostly Mali: two big mosques, two churches, two forts, a very important hut, and four places with something living in.
use super::coast::baobab;
use super::congo::ape;
use super::lofty::bush;
use super::mudworks::{MUD, TIN, mudhouse, ribbed, spike};
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird, croc, elephant, hippo},
        ease, hut, tent,
    },
    gulfs::camel,
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod churches;
mod forts;
mod mosques;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "komoguel-mosque" => mosques::komoguel(s),
        "sikasso-tata" => forts::sikasso(s),
        "bafing-makana" => wild::bafing(s),
        "lac-magui" => wild::magui(s),
        "gourma-elephants" => wild::gourma(s),
        "lake-debo" => wild::debo(s),
        "bamako-cathedral" => churches::bamako(s),
        "mandiakuy-church" => churches::mandiakuy(s),
        "kamablon" => forts::kamablon(s),
        "gao-mosque" => mosques::gao(s),
        "azougui" => forts::azougui(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
