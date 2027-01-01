//! Austria, Switzerland and the Alps: an archbishop's fortress, an empress's yellow palace, abbeys over a
//! river and in high valleys, a railway bent over a gorge, and a village on legs in Lake Constance.
use super::danube::{panes, timbers};
use super::elbe::{WATER, smoke};
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK, SLATE};
use super::france_range::{Range, Top, Walls};
use super::hansa::{PANE, PLASTER, SAND, TILES, tower};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;

mod bellinzona;
mod berne;
mod chaux;
mod gall;
mod graz;
mod lavaux;
mod melk;
mod muestair;
mod piles;
mod salzburg;
mod schoenbrunn;
mod semmering;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "hohensalzburg" => salzburg::fortress(s),
        "schoenbrunn" => schoenbrunn::palace(s),
        "graz-clock-tower" => graz::clock(s),
        "melk-abbey" => melk::abbey(s),
        "kalte-rinne-viaduct" => semmering::viaduct(s),
        "berne-minster" => berne::minster(s),
        "st-gall-abbey" => gall::church(s),
        "bellinzona-castelgrande" => bellinzona::castle(s),
        "muestair-convent" => muestair::convent(s),
        "chaux-de-fonds-fountain" => chaux::fountain(s),
        "lavaux-marsens-tower" => lavaux::vineyard(s),
        "unteruhldingen-pile-dwellings" => piles::village(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall from point to point round a yard, `y` from its foot to its top, with teeth when they're asked for.
pub(super) fn ringed(s: &mut Site, c: Colour, line: &[Vec2], y: [f32; 2], thick: f32, teeth: bool) {
    for i in 0..line.len() {
        let [a, b] = [line[i], line[(i + 1) % line.len()]];
        s.strip(c, [a, b], y, thick);
        if teeth {
            s.merlons(c, [a, b], y[1], 2.4, [1.2, 1.1, 0.6]);
        }
    }
}
