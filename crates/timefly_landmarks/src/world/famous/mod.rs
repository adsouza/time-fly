//! Famous buildings each worked up on its own: real outlines (OpenStreetMap, ODbL, by way of
//! Overture Maps), published heights, and the features people know them by. [`facade`] is what
//! they share.
use super::*;

mod beit_al_ajaib;
mod belem;
mod buckingham;
mod facade;
mod hanoi;
mod pisa;
mod santa_justa;
mod sforza;
mod tower_of_london;
mod white_house;

use facade::{Head, Opening, Wall, bays, column};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "pisa-campo-dei-miracoli" => pisa::campo_dei_miracoli(s),
        "beit-al-ajaib" => beit_al_ajaib::beit_al_ajaib(s),
        "lisbon-belem-tower" => belem::belem_tower(s),
        "lisbon-elevador-de-santa-justa" => santa_justa::santa_justa(s),
        "long-bien-bridge" => hanoi::long_bien(s),
        "milan-sforza-castle" => sforza::sforza_castle(s),
        "one-pillar-pagoda" => hanoi::one_pillar(s),
        "st-josephs-cathedral-hanoi" => hanoi::st_josephs(s),
        "london-buckingham-palace" => buckingham::buckingham_palace(s),
        "london-tower-of-london" => tower_of_london::tower_of_london(s),
        "washingtondc-white-house" => white_house::white_house(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
