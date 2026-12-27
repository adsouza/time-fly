//! Jordan and the Shrine of the Báb: Quseir Amra, Um er-Rasas, Umm al-Jimal, the Baptism Site,
//! As-Salt, Wadi Rum, Aqaba's reef and the Shrine of the Báb.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::spread;
use super::greek::{CLAY_TILE, EARTH, GILT, MARBLE, PATCH, TIMBER};
use super::levant_kit::acre::palm;
use super::levant_kit::nativity::pitched;
use super::persia::LEAF;
use super::*;

mod amra;
mod aqaba;
mod bab;
mod bethany;
mod jimal;
mod rasas;
mod rum;
mod salt;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "quseir-amra" => amra::bath(s),
        "um-er-rasas" => rasas::tower(s),
        "umm-al-jimal" => jimal::barracks(s),
        "bethany-beyond-the-jordan" => bethany::pool(s),
        "as-salt" => salt::house(s),
        "wadi-rum" => rum::bridge(s),
        "aqaba-reef" => aqaba::reef(s),
        "shrine-of-the-bab" => bab::shrine(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall with no doorway in it, for [`Site::room`].
const NONE: [f32; 2] = [0., 0.];

impl Site<'_> {}
