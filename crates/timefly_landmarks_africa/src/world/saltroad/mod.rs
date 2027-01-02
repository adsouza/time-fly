//! Two towns that got rich on gold and got lost, some palaces, some jars with people in, and the salt, which is why everybody came. Mauritania and Niger.
use super::lofty::bush;
use super::mudworks::{MUD, mudhouse, spike};
use super::oases::{DARK, WHITE, palm};
use super::pylons::deserts::giraffe;
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird},
        ease, hut, tent,
    },
    gulfs::camel,
    moons::{folk, odd, tone},
    rift::{cow, ground, mix, slow, thorn, thorns},
};

mod gold;
pub(super) mod palaces;
mod ruins;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "kumbi-saleh" => gold::kumbi(s),
        "tegdaoust" => gold::tegdaoust(s),
        "zinder-birni" => palaces::zinder(s),
        "dosso-palace" => palaces::dosso(s),
        "yaama-mosque" => palaces::yaama(s),
        "kalala-salt" => wild::kalala(s),
        "djado" => ruins::djado(s),
        "bura" => ruins::bura(s),
        "lougou" => ruins::lougou(s),
        "koure-giraffes" => wild::koure(s),
        "termit" => wild::termit(s),
        "gadabedji" => wild::gadabedji(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Whether `p` is well inside an oval, so it won't be stood on the edge of the world.
fn inside(p: Vec2, half: [f32; 2], share: f32) -> bool {
    (p / Vec2::from(half)).length() < share
}
