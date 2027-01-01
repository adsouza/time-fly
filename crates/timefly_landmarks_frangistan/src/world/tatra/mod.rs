//! The Carpathians: churches built of nothing but wood, a castle as big as a village, a miners' watch tower
//! with four round corners, log houses in ice-cream colours, and a stud farm for the emperor's horses.
use super::alps::ringed;
use super::danube::panes;
use super::elbe::WATER;
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::{PANE, TILES};
use super::lowlands::tree;
use super::moravia::standing;
use crate::world::facade::bays;

use super::*;

mod bardejov;
mod chernivtsi;
mod debno;
mod drohobych;
mod hronsek;
mod kladruby;
mod lviv;
mod spis;
mod stiavnica;
mod surdesti;
mod vlkolinec;

const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
/// Wooden shingles, on roofs and walls alike.
const SHINGLE: Colour = [104, 84, 68];
const LOGS: Colour = [128, 96, 68];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "debno-church" => debno::church(s),
        "drohobych-st-george" => drohobych::church(s),
        "hronsek-church" => hronsek::church(s),
        "surdesti-church" => surdesti::church(s),
        "bardejov-town-hall" => bardejov::hall(s),
        "spis-castle" => spis::castle(s),
        "banska-stiavnica-new-castle" => stiavnica::tower(s),
        "vlkolinec-village" => vlkolinec::village(s),
        "lviv-korniakt-tower" => lviv::church(s),
        "chernivtsi-residence" => chernivtsi::residence(s),
        "kladruby-stud-farm" => kladruby::stud(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The block `[x, z, l, w]` of logs or planks up to `top`, with their joints showing from close by.
fn log_room(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], top: f32) {
    s.block(c, [x, z, l, w], 0., top);
    if !s.near() {
        return;
    }
    let seam = c.map(|v| (f32::from(v) * 0.72) as u8);
    let n = ((top - LOW) / 0.9) as usize;
    for i in 1..=n {
        let y = LOW + 0.9 * i as f32;
        if y < top {
            s.block(seam, [x, z, l + 0.06, w + 0.06], y - 0.05, y + 0.05);
        }
    }
}

/// A roof with a gable at both ends of its longer side.
fn saddle(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    let ends = if l > w { [l, 0.2] } else { [0.2, w] };
    s.taper(c, [x, z, l, w], lo, hi, ends);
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

/// A fence of posts and rails along `line`.
fn fence(s: &mut Site, line: &[Vec2]) {
    if !s.near() {
        return;
    }
    for pair in line.windows(2) {
        let n = (pair[0].distance(pair[1]) / 3.).ceil() as usize;
        for i in 0..=n {
            let p = pair[0].lerp(pair[1], i as f32 / n as f32);
            s.block(OAK, [p.x, p.y, 0.16, 0.16], LOW - 0.1, LOW + 1.3);
        }
        for y in [0.6, 1.1] {
            s.beam(OAK, point(pair[0], LOW + y), point(pair[1], LOW + y), 0.05);
        }
    }
}
