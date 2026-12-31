//! Ottoman towns and the old Balkans: mosques of domes and of wooden pillars, steep towns of white
//! houses, a castle and a bridge, a field of carved stones, and churches of the Byzantine kind.
use super::*;
use crate::world::anatolia::arch;
use crate::world::greek::order::spread;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::gulf::{each_side, rampart};
use crate::world::masonry::maghreb::{WAYS, hillside};
use crate::world::masonry::{CREAM, FLAGS, LOW, NIGHT, facing};
use timefly_landmarks_kit::world::masonry::rumelia::Look;
use timefly_landmarks_kit::world::masonry::rumelia::apse;
use timefly_landmarks_kit::world::masonry::rumelia::cross;
pub(super) use timefly_landmarks_kit::world::masonry::rumelia::hip;
use timefly_landmarks_kit::world::masonry::rumelia::konak;
use timefly_landmarks_kit::world::masonry::rumelia::lantern;
use timefly_landmarks_kit::world::masonry::rumelia::pencil;
pub(super) use timefly_landmarks_kit::world::masonry::rumelia::saddle;
use timefly_landmarks_kit::world::masonry::rumelia::windows;

mod berat;
mod drina;
mod gjirokastra;
mod gracanica;
mod kaneo;
mod kotor;
mod radimlja;
mod sopocani;
mod studenica;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "mehmed-pasa-bridge" => drina::bridge(s),
        "berat-mangalem" => berat::quarter(s),
        "gjirokastra-castle" => gjirokastra::castle(s),
        "kaneo-church" => kaneo::church(s),
        "radimlja-stecci" => radimlja::field(s),
        "kotor-cathedral" => kotor::cathedral(s),
        "sopocani-monastery" => sopocani::monastery(s),
        "studenica-monastery" => studenica::monastery(s),
        "gracanica-monastery" => gracanica::church(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const CLAY: Colour = [172, 92, 62];
const LEAD: Colour = [128, 138, 144];
const LIME: Colour = [234, 230, 218];
const BEAM: Colour = [104, 76, 52];
const RUBBLE: Colour = [162, 150, 130];
const GRASS: Colour = [118, 128, 72];
const PALE_STONE: Colour = [212, 202, 178];
