//! Places people came to and asked for something: an answer, a name, a fish, or to be let in. Nigeria, South Africa and Tanzania.
use super::congo::ape;
use super::grassland::beasts::{Beast, beast};
use super::grassland::{LOW, OAK, THATCH, ease, hut, tent};
use super::lofty::{bush, wood};
use super::moons::{folk, odd, tone};
use super::rift::{canoe, cow, ground, mix, slow, thorn};
use super::*;

mod forests;
mod oracles;
mod walls;
mod waters;

const DARK: Colour = [50, 42, 38];
const MUD: Colour = [176, 126, 88];
const IRON: Colour = [182, 186, 184];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "arochukwu-long-juju" => oracles::juju(s),
        "ogbunike" => oracles::ogbunike(s),
        "alok-monoliths" => oracles::alok(s),
        "oldonyo-murwak" => oracles::murwak(s),
        "kano-walls" => walls::kano(s),
        "surame" => walls::surame(s),
        "umgungundlovu" => walls::dingane(s),
        "phoenix-settlement" => waters::phoenix(s),
        "lake-chad" => waters::chad(s),
        "gombe" => waters::gombe(s),
        "cross-river-gorillas" => forests::gorillas(s),
        "gashaka-gumti" => forests::gashaka(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// What's left of a house: four bits of wall with no lid.
fn shell(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    for d in [-0.5, 0.5] {
        s.broken(c, [x, z + d * w, l, 0.5], lo, h);
        s.broken(c, [x + d * l, z, 0.5, w], lo, h);
    }
}

/// A house with a door on its `+z` side and a roof with a ridge, `[x, z, l, w]`, `h` up to the eaves.
fn house(s: &mut Site, [wall, roof]: [Colour; 2], [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    s.block(wall, [x, z, l, w], lo - 0.8, lo + h);
    s.ridged(roof, [x, z, l + 1.4, w + 1.4], lo + h - 0.1, 0.34 * w);
    s.patch(
        DARK,
        Vec3::new(x, lo, z + 0.5 * w + 0.03),
        Vec2::Y,
        [-0.5, 0.5],
        [0., 0.72 * h],
    );
}
