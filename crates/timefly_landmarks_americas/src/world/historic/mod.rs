//! Dated monuments and residential ensembles of historic towns in the Americas.
use super::*;
use timefly_landmarks_kit::world::historic::{GOLD, LIME, SAND, SHADE, WOOD, court, dome, hip};

mod andes;
mod maya;
mod mexico;
mod pueblos;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ollanta-temple-hill" => andes::ollanta_temple_hill(s),
        "ollanta-kancha" => andes::ollanta_kancha(s),
        "qorikancha" => andes::qorikancha(s),
        "cusco-cathedral" => andes::cusco_cathedral(s),
        "taos-north" => pueblos::taos_north(s),
        "taos-south" => pueblos::taos_south(s),
        "acoma-rows" => pueblos::acoma_rows(s),
        "san-estevan" => pueblos::san_estevan(s),
        "uxmal-magician" => maya::uxmal_magician(s),
        "uxmal-governor" => maya::uxmal_governor(s),
        "palenque-palace" => maya::palenque_palace(s),
        "palenque-cross" => maya::palenque_cross(s),
        "chan-chan-bandelier" => andes::chan_chan_bandelier(s),
        "spruce-tree-house" => pueblos::spruce_tree_house(s),
        "tetitla" => mexico::tetitla(s),
        "atetelco" => mexico::atetelco(s),
        "tikal-central-acropolis" => maya::tikal_central_acropolis(s),
        "tikal-group-g" => maya::tikal_group_g(s),
        _ => return None,
    }
    Some(())
}
