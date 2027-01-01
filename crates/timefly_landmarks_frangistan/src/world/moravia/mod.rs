//! Bohemia and Moravia: a painted tower, a square of sugar-icing houses, a church shaped like a star, three
//! tents on a miners' cathedral, farms with curly gables, a glass villa and a warehouse that smells of hops.
use super::alps::ringed;
use super::elbe::{WATER, smoke};
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::{PANE, SAND, TILES};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;
use std::f32::consts::FRAC_PI_2;

mod holasovice;
mod kromeriz;
mod krumlov;
mod kutna;
mod lednice;
mod litomysl;
mod olomouc;
mod telc;
mod trebic;
mod tugendhat;
mod zatec;
mod zelena;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "krumlov-castle-tower" => krumlov::castle(s),
        "telc-square" => telc::square(s),
        "zelena-hora-church" => zelena::church(s),
        "kutna-hora-st-barbara" => kutna::church(s),
        "olomouc-trinity-column" => olomouc::column(s),
        "kromeriz-flower-garden" => kromeriz::garden(s),
        "holasovice-village" => holasovice::village(s),
        "litomysl-castle" => litomysl::castle(s),
        "villa-tugendhat" => tugendhat::villa(s),
        "trebic-basilica" => trebic::basilica(s),
        "lednice-minaret" => lednice::minaret(s),
        "zatec-hop-warehouse" => zatec::warehouse(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A gable in curls, `half` as wide as half the wall and `high`, its middle at `x` on a wall that looks
/// along `out`.
fn curly(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [half, high]: [f32; 2]) {
    const EDGE: [[f32; 2]; 10] = [
        [1., 0.],
        [1., 0.14],
        [0.8, 0.2],
        [0.74, 0.36],
        [0.6, 0.46],
        [0.54, 0.62],
        [0.36, 0.7],
        [0.32, 0.84],
        [0.16, 0.96],
        [0., 1.],
    ];
    let right = EDGE.iter().map(|e| Vec2::new(e[0] * half, e[1] * high));
    let left = EDGE[..9].iter().rev();
    let left = left.map(|e| Vec2::new(-e[0] * half, e[1] * high));
    let line: Vec<_> = right.chain(left).collect();
    standing(s, c, at, out, &line, 0.6);
}

/// A relief that has a back as well, for a gable that stands clear of its roof.
pub(super) fn standing(s: &mut Site, c: Colour, at: Vec3, out: Vec2, line: &[Vec2], deep: f32) {
    s.relief(c, at, out, line, deep);
    s.relief(c, at + deep * point(out, 0.), -out, line, deep);
}
