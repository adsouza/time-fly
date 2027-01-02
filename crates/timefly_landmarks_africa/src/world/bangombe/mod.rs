//! Angola, the two Congos' caves, and Gabon. There's a bit of ground that did a nuclear reactor all by itself, two thousand million years ago, and never told anybody.
use std::f32::consts::FRAC_PI_2;

use super::congo::{ape, forest, giant};
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE};
use super::*;
use super::{
    deffufa::sides,
    grassland::{
        LOW, OAK,
        beasts::{Beast, beast, bird, croc, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod hollows;
mod marks;
mod scoops;
mod wilds;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "tchitundu-hulu" => marks::tchitundu(s),
        "cuito-cuanavale" => marks::cuito(s),
        "moulende" => marks::moulende(s),
        "dimba-cave" => hollows::dimba(s),
        "matupi-cave" => hollows::matupi(s),
        "lastoursville-caves" => hollows::pahon(s),
        "bangombe-reactor" => scoops::reactor(s),
        "bateke-plateau" => scoops::bateke(s),
        "upemba" => wilds::upemba(s),
        "lomami" => wilds::lomami(s),
        "moukalaba-doudou" => wilds::moukalaba(s),
        "birougou" => wilds::birougou(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Grass that's been rained on a lot.
fn lush(p: Vec2) -> Colour {
    mix([104, 146, 70], [142, 166, 82], 0.5 + 0.8 * slow(p, 0.05))
}

/// Grass that's waiting to be rained on.
fn dry(p: Vec2) -> Colour {
    mix([186, 178, 104], [162, 166, 92], 0.5 + 0.8 * slow(p, 0.05))
}

/// The floor of a big wood. It's mostly last year's leaves.
fn litter(p: Vec2) -> Colour {
    mix([104, 104, 66], [84, 104, 62], 0.5 + 0.8 * slow(p, 0.06))
}

/// A fire, for sitting round.
fn fire(s: &mut Site, p: Vec2, y: f32) {
    for (r, v, c) in [(0.8, 1.1, [226, 122, 46]), (0.5, 1.8, [246, 192, 76])] {
        s.post(c, p, &[(r, y - 0.2), (0., y + v)], 6);
    }
}
