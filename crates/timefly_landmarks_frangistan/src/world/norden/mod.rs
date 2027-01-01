//! Norway, Finland and Iceland: merchants' houses on a wharf, a church of posts, a copper town, a power
//! station, pictures on rocks, houses for ducks, two churches, a cardboard mill, heaps of stones, a hospital
//! made of air and light, and a parliament with no building.
use super::france::fronts::tone;
use super::france::{COPPER, DARK, FLAGS, GOLD, OAK, facing};
use super::hansa::{PANE, PLASTER, TILES};
use super::lowlands::tree;
use super::rus::{GRASS, LOG, SHAKES, SIDES, STONE, WHITE};
use super::sund::{folk, glaze};
use super::svea::{FALU, chimney, cottage, pine, sheep};

use super::*;

mod alta;
mod bryggen;
mod paimio;
mod petajavesi;
mod rauma;
mod roros;
mod sammal;
mod thingvellir;
mod urnes;
mod vega;
mod vemork;
mod verla;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bryggen" => bryggen::wharf(s),
        "urnes-stave-church" => urnes::church(s),
        "roros-church" => roros::town(s),
        "vemork" => vemork::plant(s),
        "alta-rock-art" => alta::rocks(s),
        "vega-eider-houses" => vega::village(s),
        "rauma-holy-cross" => rauma::church(s),
        "petajavesi-old-church" => petajavesi::church(s),
        "verla-mill" => verla::mill(s),
        "sammallahdenmaki" => sammal::cairns(s),
        "paimio-sanatorium" => paimio::hospital(s),
        "thingvellir" => thingvellir::assembly(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
