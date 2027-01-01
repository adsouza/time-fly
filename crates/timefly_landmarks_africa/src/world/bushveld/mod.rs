//! Down the right-hand side of Africa: a river that stops in a desert, a lake full of fish, some very wet
//! mountains, and an elephant on tiptoe.
use super::congo::{FLOOR, ape, forest, giant};
use super::grassland::beasts::*;
use super::grassland::{LIME, LOW, OAK, ease, ground, hut, tent};
use super::moons::{folk, odd, tone};
use super::*;

mod hills;
mod lemurs;
mod waters;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "okavango-mokoro" => waters::okavango(s),
        "mana-winterthorns" => waters::mana(s),
        "kosi-fish-traps" => waters::kosi(s),
        "cape-maclear" => waters::maclear(s),
        "mulanje-chambe" => hills::chambe(s),
        "bwindi-buhoma" => hills::buhoma(s),
        "nyungwe-canopy-walk" => hills::walkway(s),
        "ranomafana-lemurs" => lemurs::ranomafana(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A long thin boat, with whoever's in it.
fn canoe(s: &mut Site, c: Colour, p: Vec2, turn: f32, who: &[(f32, f32)]) {
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 4.6, 0.6], LOW - 0.2, LOW + 0.34, [6., 0.8]);
        folk(s, who, LOW + 0.1);
    });
}
