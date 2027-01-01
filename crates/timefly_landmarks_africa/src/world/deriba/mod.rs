//! More of Sudan, and a river in Angola. There's a lake in a volcano, and a palace that was nearly all legs, and seven kings in a hole.
use std::f32::consts::FRAC_PI_2;

use super::gulfs::{camel, dhow};
use super::lofty::bush;
use super::mudworks::{MUD, TIN, mudhouse};
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    deffufa::{crumbly, sand, sides},
    grassland::{
        LOW, THATCH,
        beasts::{Beast, LION, beast, bird, croc, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    pylons::deserts::giraffe,
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod heights;
mod plains;
mod temples;
mod walls;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "soleb" => temples::soleb(s),
        "dokki-gel" => temples::dokki(s),
        "sai-island" => temples::sai(s),
        "banganarti" => temples::banganarti(s),
        "al-khandaq" => walls::khandaq(s),
        "gala-abou-ahmed" => walls::gala(s),
        "kwanza" => walls::kwanza(s),
        "deriba" => heights::deriba(s),
        "jebel-al-dair" => heights::dair(s),
        "al-hassania" => plains::hassania(s),
        "dinder" => plains::dinder(s),
        "al-radom" => plains::radom(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
