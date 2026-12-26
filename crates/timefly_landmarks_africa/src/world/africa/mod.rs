//! Roman and Punic North Africa, and the holy mountain of Kush: Timgad, Djémila, the royal
//! mausoleum near Tipasa, Sabratha, Cyrene, Dougga, Volubilis, Kerkuane, Abu Mena and Gebel Barkal.
use super::anatolia::arch;
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{Ruin, Temple};
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{CLAY_TILE, EARTH, GILT, MARBLE, PATCH, SCRUB, TIMBER, WORN};
use super::persia::{MUD, PLASTER};
use super::*;

mod barkal;
mod cyrene;
mod djemila;
mod dougga;
mod kerkuane;
mod mausoleum;
mod mena;
mod sabratha;
#[cfg(test)]
mod tests;
mod timgad;
mod volubilis;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "timgad-trajan-arch" => timgad::gate(s),
        "djemila-severan-forum" => djemila::forum(s),
        "mauretanian-mausoleum" => mausoleum::tomb(s),
        "sabratha-theatre" => sabratha::theatre(s),
        "cyrene-zeus-temple" => cyrene::temple(s),
        "dougga-capitol" => dougga::capitol(s),
        "volubilis-basilica" => volubilis::centre(s),
        "kerkuane" => kerkuane::town(s),
        "abu-mena" => mena::shrine(s),
        "gebel-barkal" => barkal::mountain(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall with no doorway in it, for [`Site::room`].
const NONE: [f32; 2] = [0., 0.];

impl Site<'_> {}
