//! Cameroon. There's some very tall hats with houses under them, and a tower for lizards, and some stones that nobody's owned up to.
use std::f32::consts::FRAC_PI_2;

use super::lofty::bush;
use super::mudworks::{MUD, TIN, mudhouse};
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, LION, beast, bird, elephant},
        ease, hut,
    },
    moons::{folk, odd, tone},
    pylons::deserts::giraffe,
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod courts;
mod stones;
mod waters;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bafut-palace" => courts::bafut(s),
        "goulfey-tower" => courts::goulfey(s),
        "rey-bouba" => courts::rey(s),
        "bandjoun-case" => courts::bandjoun(s),
        "bidzar" => stones::bidzar(s),
        "djohong-stones" => stones::djohong(s),
        "saa-stones" => stones::saa(s),
        "njock-tunnels" => stones::njock(s),
        "waza" => waters::waza(s),
        "lobe-falls" => waters::lobe(s),
        "shum-laka" => waters::shum(s),
        "darak" => waters::darak(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Whether `p` is well inside an oval.
fn inside(p: Vec2, half: [f32; 2], share: f32) -> bool {
    (p / Vec2::from(half)).length() < share
}

/// Red soil with some grass on it, more where `green` is more.
fn soil(p: Vec2, green: f32) -> Colour {
    let earth = mix([196, 128, 86], [172, 104, 70], 0.5 + 0.8 * slow(p, 0.06));
    mix(earth, [122, 152, 74], green)
}
