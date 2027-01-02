//! Salt and bones and forts, from Zambia to the sea. Somebody's always left something behind. Not me, I haven't got anything.
use std::f32::consts::FRAC_PI_2;

use super::gulfs::dhow;
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, KOB, beast, bird},
        ease, hut, tent,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};
use crate::world::falls::Fall;

mod diggings;
mod hills;
mod shores;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "luangwa-fossil-beds" => diggings::luangwa(s),
        "sitwe-fossil-beds" => diggings::sitwe(s),
        "kubu-island" => hills::kubu(s),
        "moremi-gorge" => hills::gorge(s),
        "manyikeni" => diggings::manyikeni(s),
        "chibuene" => shores::chibuene(s),
        "ibo-fort" => shores::ibo(s),
        "chinhamapere" => hills::chinhamapere(s),
        "nyika-plateau" => hills::nyika(s),
        "nkhotakota-fig-trees" => shores::figs(s),
        "malape-pillars" => hills::malape(s),
        "lake-chilwa" => shores::chilwa(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BONE: Colour = [232, 222, 200];

/// A board with writing on. I can't read it, it's too big. You have to walk all the way along.
fn notice(s: &mut Site, p: Vec2, y: f32) {
    s.block([226, 216, 196], [p.x, p.y, 2.4, 0.16], y + 0.9, y + 2.1);
    s.block(OAK, [p.x, p.y - 0.1, 0.24, 0.16], y - 0.3, y + 2.);
}
