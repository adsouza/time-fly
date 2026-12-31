//! Two hotels that a railway put up at the end of the world, in case anybody wanted to come and look.
use super::andean::sash;
use super::boreal::fir;
use super::spray::{odd, shore};
use super::virreinal::{LIME, OAK, PANE, folk, pane, tone};
use super::*;

mod chateau;
mod prince;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chateau-lake-louise" => chateau::hotel(s),
        "prince-of-wales-hotel" => prince::hotel(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
