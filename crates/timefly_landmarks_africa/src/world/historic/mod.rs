//! Dated monuments and residential ensembles of historic towns in Africa.
use super::*;
use timefly_landmarks_kit::world::historic::{LIME, SAND, SHADE, WOOD, court, dome, gallery, hip};

mod africa;
mod maghreb;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "uqba-mosque" => maghreb::uqba_mosque(s),
        "aghlabid-basins" => maghreb::aghlabid_basins(s),
        "ghadames-roofs" => maghreb::ghadames_roofs(s),
        "al-qarawiyyin" => maghreb::al_qarawiyyin(s),
        "chouara" => maghreb::chouara(s),
        "djenne-market" => africa::djenne_market(s),
        "zanzibar-old-fort" => africa::zanzibar_old_fort(s),
        "harar-jugol" => africa::harar_jugol(s),
        "baluarte-chapel" => africa::baluarte_chapel(s),
        "sao-sebastiao" => africa::sao_sebastiao(s),
        "saint-louis-cathedral" => africa::saint_louis_cathedral(s),
        "pont-faidherbe" => africa::pont_faidherbe(s),
        "lamu-fort" => africa::lamu_fort(s),
        "lamu-waterfront" => africa::lamu_waterfront(s),
        _ => return None,
    }
    Some(())
}
