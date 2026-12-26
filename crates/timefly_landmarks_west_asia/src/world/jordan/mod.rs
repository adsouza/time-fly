//! Jordan, Sinai and the hills between them and the sea: Quseir Amra, Um er-Rasas, Umm al-Jimal,
//! the Baptism Site, As-Salt, Wadi Rum, Aqaba's reef, Saint Catherine's Monastery, Battir, the
//! Shrine of the Báb and Dizengoff Square.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::spread;
use super::greek::{CLAY_TILE, EARTH, GILT, MARBLE, PATCH, TIMBER};
use super::holy_land::acre::palm;
use super::holy_land::nativity::pitched;
use super::levant::HONEY;
use super::persia::{LEAF, MUD, PLASTER};
use super::*;

mod amra;
mod aqaba;
mod bab;
mod battir;
mod bethany;
mod catherine;
mod dizengoff;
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
        "saint-catherines-monastery" => catherine::monastery(s),
        "battir" => battir::terraces(s),
        "shrine-of-the-bab" => bab::shrine(s),
        "dizengoff-square" => dizengoff::square(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall with no doorway in it, for [`Site::room`].
const NONE: [f32; 2] = [0., 0.];

impl Site<'_> {}
