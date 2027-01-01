//! The thin bit between the two big Americas, and the islands next to it. It's all got something growing on it.
use super::antillas::{THATCH, hut};
use super::corals::{FLOOR, LEAF, LOW, SOOT, along, bird, canoe, cottage, glider, ground, launch};
use super::selva::{beast, jungle, mix};
use super::spray::odd;
use super::virreinal::{LIME, OAK, PANE, folk, pane, tone};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;

mod clearings;
mod heights;
mod waters;

const RUST: Colour = [142, 82, 56];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chirripo-crestones" => heights::crestones(s),
        "boiling-lake" => heights::kettle(s),
        "nanny-town" => heights::nanny(s),
        "rio-platano-carvings" => waters::carvings(s),
        "tilupo-falls" => waters::tilupo(s),
        "humboldt-snails" => waters::snails(s),
        "cabo-cruz-light" => waters::light(s),
        "santa-rosa-casona" => clearings::casona(s),
        "cana-gold-mine" => clearings::cana(s),
        "monarch-firs" => clearings::monarchs(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// One wave of `x` and one of `z`, for making things not flat.
fn wobble(p: Vec2, x: f32, z: f32) -> f32 {
    (x * p.x).sin() * (z * p.y).cos()
}

/// A tent, for people who mean to go home again.
fn tent(s: &mut Site, c: Colour, [x, z]: [f32; 2], lo: f32) {
    s.ridged(c, [x, z, 3.4, 2.8], lo - 0.1, 1.9);
}
