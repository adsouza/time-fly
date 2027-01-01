//! Poland: a church with two unequal towers, a castle that was put back together, town halls with teeth, the
//! biggest concrete dome of its day, a church built without a nail of iron allowed near its walls, mines for
//! silver and for striped flint, and a town that was brand new in 1936.
use super::alps::ringed;
use super::danube::{panes, timbers};
use super::elbe::smoke;
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::{PANE, SAND, TILES};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;
use std::f32::consts::FRAC_PI_2;

mod birkenau;
mod gdynia;
mod kalwaria;
mod krakow;
mod krzemionki;
mod swidnica;
mod tarnowskie;
mod torun;
mod warsaw;
mod wroclaw;
mod zamosc;

const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "krakow-st-mary" => krakow::church(s),
        "warsaw-royal-castle" => warsaw::castle(s),
        "torun-town-hall" => torun::hall(s),
        "zamosc-town-hall" => zamosc::hall(s),
        "wroclaw-centennial-hall" => wroclaw::hall(s),
        "swidnica-church-of-peace" => swidnica::church(s),
        "kalwaria-zebrzydowska" => kalwaria::monastery(s),
        "birkenau-memorial" => birkenau::memorial(s),
        "tarnowskie-gory-silver-mine" => tarnowskie::mine(s),
        "krzemionki-flint-mines" => krzemionki::mines(s),
        "gdynia-zus-building" => gdynia::office(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Square windows in rows on all four sides of the block `[x, z, l, w]`, `gap` metres apart.
fn windows_round(s: &mut Site, [x, z, l, w]: [f32; 4], rows: &[[f32; 2]], [gap, wide]: [f32; 2]) {
    let o = Vec2::new(x, z);
    for v in SIDES {
        let [far, long] = if v.x == 0. { [w, l] } else { [l, w] };
        let mid = o + v * (0.5 * far + 0.05);
        let half = v.perp() * 0.5 * (long - 1.);
        let n = ((long - 1.) / gap).round().max(1.) as usize;
        panes(s, [mid - half, mid + half], v, rows, n, wide);
    }
}
