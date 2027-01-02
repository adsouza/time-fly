//! Ponds, mostly, and who comes to them. And some rocks with drawings on, and a very long dinosaur. Niger and Burkina Faso.
use super::congo::ape;
use super::lofty::bush;
use super::mudworks::{MUD, TIN, mudhouse};
use super::oases::{DARK, WHITE};
use super::saltroad::palaces::pattern;
use super::*;
use super::{
    grassland::{
        LOW, OAK,
        beasts::{Beast, LION, beast, bird, elephant, hippo},
        ease, hut, tent,
    },
    gulfs::camel,
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod ponds;
mod river;
mod stones;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "tamazalak" => river::tamazalak(s),
        "mare-ounsolo" => ponds::ounsolo(s),
        "nguigmi-shore" => ponds::nguigmi(s),
        "ayorou-islands" => river::ayorou(s),
        "mekrou" => stones::mekrou(s),
        "tagalagal" => stones::tagalagal(s),
        "jobaria-dig" => stones::jobaria(s),
        "madarounfa-tombs" => ponds::madarounfa(s),
        "bourzanga" => stones::bourzanga(s),
        "pobe-mengao" => stones::pobe(s),
        "dramandougou" => stones::dramandougou(s),
        "mare-aux-hippopotames" => ponds::hippos(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Whether `p` is well inside an oval, so nobody's stood on the edge of the world.
fn inside(p: Vec2, half: [f32; 2], share: f32) -> bool {
    (p / Vec2::from(half)).length() < share
}
