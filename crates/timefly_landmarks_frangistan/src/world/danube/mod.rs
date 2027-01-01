//! Southern Germany and its western edge: the bishops' and margraves' palaces of Franconia, the old bridges
//! and towers of the Danube's towns, a church in a meadow, a giant over Kassel and an ironworks on the Saar.
use super::elbe::{WATER, WHITE, burnt, smoke};
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK, SLATE};
use super::france_range::{Range, Top, Walls};
use super::hansa::{COBBLES, PANE, PLASTER, SAND, TILES};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;

mod augsburg;
mod bamberg;
mod bayreuth;
mod hercules;
mod regensburg;
mod voelklingen;
mod wies;
mod wuerzburg;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "wuerzburg-residence" => wuerzburg::residence(s),
        "bamberg-old-town-hall" => bamberg::hall(s),
        "regensburg-stone-bridge" => regensburg::bridge(s),
        "bayreuth-opera" => bayreuth::opera(s),
        "wieskirche" => wies::church(s),
        "augsburg-water-towers" => augsburg::towers(s),
        "wilhelmshoehe-hercules" => hercules::giant(s),
        "voelklingen-ironworks" => voelklingen::works(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Straight windows on a flat wall from `a` to `b`, `n` of them on each floor in `rows` (sill, height).
pub(super) fn panes(
    s: &mut Site,
    [a, b]: [Vec2; 2],
    out: Vec2,
    rows: &[[f32; 2]],
    n: usize,
    wide: f32,
) {
    if !s.near() {
        return;
    }
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        for [y, high] in rows {
            s.square_pane(PANE, point(p, *y), out, [wide, *high]);
        }
    }
}

/// Dark timbers over a wall from `a` to `b`: posts, rails and slanted braces.
pub(super) fn timbers(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    [lo, hi]: [f32; 2],
    n: usize,
) {
    if !s.near() {
        return;
    }
    let long = a.distance(b);
    let way = (b - a) / long;
    let off = out * 0.04;
    for y in [lo, 0.5 * (lo + hi), hi - 0.24] {
        s.square_pane(c, point(0.5 * (a + b) + off, y), out, [long, 0.24]);
    }
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32) + off;
        s.square_pane(c, point(p, lo), out, [0.26, hi - lo]);
        if i < n && i % 2 == 0 {
            let q = p + way * long / n as f32;
            s.beam(c, point(p, lo), point(q, 0.5 * (lo + hi)), 0.1);
        }
    }
}
