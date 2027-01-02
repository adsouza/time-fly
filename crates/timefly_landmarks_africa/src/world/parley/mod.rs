//! Places for talking in, and places for hiding in, and a wood with a hole in it that's full of elephants. Burkina Faso, Benin and Cameroon.
use std::f32::consts::FRAC_PI_2;

use super::congo::ape;
use super::lofty::{bush, wood};
use super::mudworks::{MUD, TIN, mudhouse, ribbed, spike};
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, LION, beast, bird, elephant},
        ease, hut, tent,
    },
    moons::{folk, odd, tone},
    rift::{canoe, ground, mix, slow},
};

mod halls;
mod houses;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "maison-du-peuple" => halls::people(s),
        "ouahabou-mosque" => halls::ouahabou(s),
        "barani-mosque" => halls::barani(s),
        "porto-novo-mosque" => halls::porto_novo(s),
        "door-of-no-return" => halls::door(s),
        "koumi" => houses::koumi(s),
        "taneka-beri" => houses::taneka(s),
        "agongointo" => houses::agongointo(s),
        "aguegues" => houses::aguegues(s),
        "nki-bai" => wild::nki(s),
        "bouba-njida" => wild::bouba(s),
        "campo-turtles" => wild::campo(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Whether `p` is well inside an oval.
fn inside(p: Vec2, half: [f32; 2], share: f32) -> bool {
    (p / Vec2::from(half)).length() < share
}

/// Red ground, which is what there is here, with some green in it.
fn red(p: Vec2, green: f32) -> Colour {
    let soil = mix([206, 142, 98], [182, 118, 80], 0.5 + 0.8 * slow(p, 0.06));
    mix(soil, [122, 142, 74], green * ease(-0.2, 0.6, slow(p, 0.05)))
}
