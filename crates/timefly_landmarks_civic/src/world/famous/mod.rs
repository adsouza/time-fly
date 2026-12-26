//! Famous buildings each worked up on its own: real outlines (OpenStreetMap, ODbL, by way of
//! Overture Maps), published heights, and the features people know them by. [`facade`] is what
//! they share.
use super::*;

mod beit_al_ajaib;
mod belem;
mod biodome;
mod buckingham;
mod facade;
mod hanoi;
mod long_bien;
mod pisa;
mod santa_justa;
mod sforza;
mod tower_of_london;
mod white_house;

use facade::{Head, Opening, Wall, bays, column};

pub(super) fn build(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    match id {
        "beit-al-ajaib" => beit_al_ajaib::beit_al_ajaib(s),
        "montreal-biodome-de-montreal" => biodome::biodome(s),
        "lisbon-belem-tower" => belem::belem_tower(s),
        "lisbon-elevador-de-santa-justa" => santa_justa::santa_justa(s),
        "long-bien-bridge" => long_bien::long_bien(s, ends),
        "milan-sforza-castle" => sforza::sforza_castle(s),
        "one-pillar-pagoda" => hanoi::one_pillar(s),
        "pisa-campo-dei-miracoli" => pisa::campo_dei_miracoli(s),
        "st-josephs-cathedral-hanoi" => hanoi::st_josephs(s),
        "london-buckingham-palace" => buckingham::buckingham_palace(s),
        "london-tower-of-london" => tower_of_london::tower_of_london(s),
        "washingtondc-white-house" => white_house::white_house(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
