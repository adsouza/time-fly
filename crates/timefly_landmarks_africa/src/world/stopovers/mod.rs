//! Places you stopped at on the way to somewhere else, and some people never did get any further. Tanzania and Morocco.
use super::grassland::{LOW, OAK, THATCH, ease, tent};
use super::lofty::{bush, wood};
use super::moons::{folk, odd, tone};
use super::rift::{cow, ground, mix, slow};
use super::*;

mod courts;
mod ruins;
mod woods;

const DARK: Colour = [50, 42, 38];
const GREEN: Colour = [62, 122, 88];
const WHITE: Colour = [238, 234, 222];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "jozani" => woods::jozani(s),
        "amani" => woods::amani(s),
        "tendaguru" => woods::tendaguru(s),
        "taforalt" => woods::taforalt(s),
        "akchour-bridge" => woods::akchour(s),
        "bagamoyo-caravanserai" => courts::serai(s),
        "moulay-idriss" => courts::idriss(s),
        "taza-mosque" => courts::taza(s),
        "tinmal-mosque" => courts::tinmal(s),
        "lixus" => ruins::lixus(s),
        "el-gour" => ruins::gour(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A dark doorway `w` wide and `h` tall on a wall that faces `+z` at `z`.
fn door(s: &mut Site, [x, z]: [f32; 2], lo: f32, [w, h]: [f32; 2]) {
    let u = [-0.5 * w, 0.5 * w];
    s.patch(DARK, Vec3::new(x, lo, z + 0.03), Vec2::Y, u, [0., h]);
}
