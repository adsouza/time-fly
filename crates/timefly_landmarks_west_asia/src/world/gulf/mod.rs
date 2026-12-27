//! The Gulf and Oman: tombs four and five thousand years old, a harbour for frankincense, a
//! water channel, a rock shelter and a waterfall in the desert.
use super::arabia::{DUST, worn_wall};
use super::levant_kit::acre::palm;
use super::masonry::gulf::{GRAVEL, PALE, each_side, rampart};
use super::*;
use crate::world::falls::Fall;

mod dilmun;
mod faya;
mod qalhat;
mod sumhuram;
mod tombs;
mod waters;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "al-ayn-tombs" => tombs::al_ayn(s),
        "sumhuram" => sumhuram::port(s),
        "falaj-daris" => waters::falaj(s),
        "bibi-maryam-mausoleum" => qalhat::tomb(s),
        "aali-royal-mounds" => dilmun::mounds(s),
        "hili-grand-tomb" => tombs::hili(s),
        "faya-rock-shelter" => faya::shelter(s),
        "wadi-wurayah-falls" => waters::wurayah(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
