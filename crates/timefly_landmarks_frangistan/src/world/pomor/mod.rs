//! From the White Sea to the Black: a fort of boulders, a church painted by one family, a village church of
//! logs, a devil cut in a rock, a cave with mammoths, two castles, an opera and the first point of a very
//! long line.
use super::BRICK;
use super::france::fronts::cross;
use super::france::{DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::{PANE, TILES};
use super::lowlands::tree;
use super::rus::{
    Cap, EARTH, GRASS, IRON, LEAD, LOG, SHAKES, SIDES, STONE, WHITE, apses, drum, log_box, logs,
    scallops, strips, tent,
};
use crate::world::facade::bays;

use super::*;

mod ferapontov;
mod kapova;
mod mir;
mod nesvizh;
mod odesa;
mod onega;
mod porzhensky;
mod solovki;
mod tartu;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "solovetsky-monastery" => solovki::monastery(s),
        "ferapontov-monastery" => ferapontov::monastery(s),
        "porzhensky-pogost" => porzhensky::pogost(s),
        "besov-nos" => onega::demon(s),
        "shulgan-tash-cave" => kapova::cave(s),
        "mir-castle" => mir::castle(s),
        "nesvizh-castle" => nesvizh::castle(s),
        "odesa-opera" => odesa::opera(s),
        "tartu-observatory" => tartu::observatory(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A flat band `wide` metres across, painted or cut on the ground from `a` to `b`.
fn ribbon(s: &mut Site, c: Colour, [a, b]: [Vec3; 2], wide: f32) {
    let way = (b - a).with_y(0.).normalize_or_zero();
    let [side, on] = [0.5 * wide * way.cross(Vec3::Y), 0.3 * wide * way];
    let line = [a - on - side, a - on + side, b + on + side, b + on - side];
    face(s.m.part(c), &line, Vec3::Y);
}
