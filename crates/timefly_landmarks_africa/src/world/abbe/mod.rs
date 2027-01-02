//! Stone chimneys, a mountain that grows at night, and the very first bit of the Nile.
use super::congo::forest;
use super::lofty::{bush, wood};
use super::oases::{DARK, WHITE};
use super::*;
use super::{
    grassland::{
        LOW, THATCH,
        beasts::{Beast, KOB, beast, bird, croc, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod dry;
mod stones;
mod wet;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "day-forest" => dry::day(s),
        "assamo-beira" => dry::assamo(s),
        "djalelo-gerenuk" => dry::djalelo(s),
        "lake-abbe" => dry::abbe(s),
        "nile-spring-gasumo" => dry::gasumo(s),
        "river-number-two" => wet::number_two(s),
        "black-river-gorges" => wet::gorges(s),
        "rusizi-delta" => wet::rusizi(s),
        "old-fourah-bay-college" => stones::college(s),
        "old-kings-yard" => stones::gate(s),
        "bunce-island" => stones::bunce(s),
        "thaba-bosiu" => stones::thaba(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
