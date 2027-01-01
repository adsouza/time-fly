//! Mesopotamia: Babylon, Khorsabad, Mari, Nimrud, Nineveh, Ur, Uruk, Ashur, Erbil, Hatra, and
//! the Mustansiriya Madrasah in Baghdad.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::{CLAY_TILE, EARTH, TIMBER};
use super::levant::{HONEY, HONEY_WORN, reach};
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

mod ashur;
mod babylon;
mod erbil;
mod hanging_gardens;
mod hatra;
mod khorsabad;
mod mari;
mod mustansiriya;
mod nimrud;
mod nineveh;
mod shanidar;
mod ur;
mod uruk;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    ur::build(s, id)
        .or_else(|| uruk::build(s, id))
        .or_else(|| babylon::build(s, id))
        .or_else(|| nineveh::build(s, id))
        .or_else(|| mari::build(s, id))
        .or_else(|| nimrud::build(s, id))
        .or_else(|| khorsabad::build(s, id))
        .or_else(|| {
            match id {
                "babylon-hanging-gardens" => hanging_gardens::build(s),
                "hatra-great-temple" => hatra::sanctuary(s),
                "ashur-ziggurat" => ashur::ziggurat(s),
                "erbil-citadel" => erbil::citadel(s),
                "mustansiriya" => mustansiriya::mustansiriya(s),
                "shanidar-cave" => shanidar::cave(s),
                _ => return None,
            }
            s.m.one_finish_a_colour();
            Some(())
        })
}
