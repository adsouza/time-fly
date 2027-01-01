//! Hungary, Transylvania and Ljubljana: a village of white porches, cellars with grass on their heads, a
//! palace in the shape of a horseshoe, churches with walls round them or pictures all over them, and three
//! bridges where one would have done.
use super::alps::ringed;
use super::danube::panes;
use super::elbe::WATER;
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::{PANE, TILES};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;

mod biertan;
mod column;
mod esterhaza;
mod hercegkut;
mod holloko;
mod hortobagy;
mod hurezi;
mod pannonhalma;
mod rosia;
mod sighisoara;
mod tromostovje;
mod voronet;

const COBBLES: Colour = [150, 142, 130];
const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
const LIME: Colour = [238, 234, 222];
const SHINGLES: Colour = [112, 98, 84];
const GRASS: Colour = [112, 142, 78];
const TIMBER: Colour = [112, 82, 58];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "holloko-village" => holloko::village(s),
        "pannonhalma-archabbey" => pannonhalma::abbey(s),
        "hercegkut-cellars" => hercegkut::cellars(s),
        "esterhaza-palace" => esterhaza::palace(s),
        "hortobagy-bridge" => hortobagy::bridge(s),
        "biertan-church" => biertan::church(s),
        "sighisoara-clock-tower" => sighisoara::tower(s),
        "voronet-church" => voronet::church(s),
        "hurezi-monastery" => hurezi::monastery(s),
        "endless-column" => column::column(s),
        "rosia-montana-mine" => rosia::mine(s),
        "ljubljana-triple-bridge" => tromostovje::bridges(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A long house with a gable at both ends: walls to `eaves`, then a roof that hangs over them by `over`.
fn long_house(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    [x, z, l, w]: [f32; 4],
    [lo, eaves, rise]: [f32; 3],
    over: f32,
) {
    s.block(wall, [x, z, l, w], lo, eaves);
    s.ridged(
        roof,
        [x, z, l + 2. * over, w + 2. * over],
        eaves - 0.1,
        rise,
    );
}

/// A square tower with a pointed roof and one opening high on each side.
fn watch_tower(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    [x, z, l, w]: [f32; 4],
    [lo, eaves, top]: [f32; 3],
) {
    s.block(wall, [x, z, l, w], lo, eaves);
    s.taper(roof, [x, z, l + 1.2, w + 1.2], eaves - 0.1, top, [0.3, 0.3]);
    for v in SIDES {
        let half = 0.5 * if v.x == 0. { w } else { l };
        let at = Vec2::new(x, z) + v * (half + 0.05);
        s.square_pane(DARK, point(at, eaves - 2.2), v, [1.2, 1.2]);
    }
}
