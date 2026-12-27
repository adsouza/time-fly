//! Gulf and Omani forts: Bahla, Qal'at al-Bahrain, Bu Mahir, and Al Zubarah.
use super::masonry::FLAGS;
use super::*;
use timefly_landmarks_kit::world::levant::acre::palm;
use timefly_landmarks_kit::world::masonry::arabia::{DUST, pane, ring, worn_wall};
use timefly_landmarks_kit::world::masonry::gulf::{drum, each_side, rampart};

mod bahla;
mod forts;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bahla-fort" => bahla::fort(s),
        "qalat-al-bahrain" => forts::bahrain(s),
        "bu-mahir-fort" => forts::bu_mahir(s),
        "al-zubarah-fort" => forts::zubarah(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
