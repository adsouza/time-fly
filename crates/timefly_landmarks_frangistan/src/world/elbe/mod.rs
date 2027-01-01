//! The land between the Harz and the Neisse: Prussian and Saxon palaces and gardens, the churches and
//! castles where Luther worked and hid, Weimar, the Bauhaus and a brick horseshoe in Berlin.
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK, SLATE};
use super::france_range::{Range, Top, Walls};
use super::hansa::{COBBLES, PANE, PLASTER, SAND, TILES, house, tower};
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;

mod bauhaus;
mod erfurt;
mod frohnau;
mod herrnhut;
mod horseshoe;
mod muskau;
mod naumburg;
mod sanssouci;
mod wartburg;
mod weimar;
mod wittenberg;
mod woerlitz;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sanssouci" => sanssouci::palace(s),
        "hufeisensiedlung" => horseshoe::estate(s),
        "goethe-garden-house" => weimar::cottage(s),
        "bauhaus-dessau" => bauhaus::school(s),
        "wittenberg-castle-church" => wittenberg::church(s),
        "wartburg" => wartburg::castle(s),
        "naumburg-cathedral" => naumburg::cathedral(s),
        "erfurt-old-synagogue" => erfurt::synagogue(s),
        "woerlitz-stein" => woerlitz::island(s),
        "muskau-new-castle" => muskau::castle(s),
        "frohnau-hammer" => frohnau::forge(s),
        "herrnhut-church-hall" => herrnhut::hall(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const LAWN: Colour = [112, 142, 78];
pub(super) const WATER: Colour = [84, 110, 118];
pub(super) const WHITE: Colour = [236, 232, 222];
const SOOT: Colour = [74, 66, 60];

/// A box with one row of plain windows on each of its long sides, `n` of them, on each floor in `rows`.
fn windows(s: &mut Site, [x, z, l, w]: [f32; 4], rows: &[[f32; 2]], n: usize, wide: f32) {
    if !s.near() {
        return;
    }
    for side in [-1., 1.] {
        for u in bays(l, n) {
            for [y, high] in rows {
                let at = Vec3::new(x + u, *y, z + side * 0.5 * w);
                s.square_pane(PANE, at, Vec2::new(0., side), [wide, *high]);
            }
        }
    }
}

/// Smoke in round puffs, blown a little to one side.
pub(super) fn smoke(s: &mut Site, c: Colour, at: Vec3, high: f32) {
    let n = s.steps(7, 5, 3);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let r = 0.05 * high + 0.13 * high * t;
        let p = Vec2::new(at.x + 0.3 * high * t * t, at.z);
        let y = at.y + high * t;
        s.post(
            c,
            p,
            &[
                (0., y - r),
                (r, y - 0.2 * r),
                (0.7 * r, y + 0.6 * r),
                (0., y + r),
            ],
            7,
        );
    }
}

/// Broken teeth of wall round `[x, z, l, w]`, over blackened floors: a roofless building seen from above.
pub(super) fn burnt(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], top: f32) {
    s.block(SOOT, [x, z, l - 1.8, w - 1.8], top - 0.4, top + 0.06);
    if !s.near() {
        return;
    }
    let n = ((l / 4.) as usize).max(2);
    for (i, u) in bays(l, n).enumerate() {
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            let h = [0.8, 2.2, 0.5, 1.6, 2.8][(i + 2 * j) % 5];
            let at = [x + u, z + side * 0.5 * (w - 0.9), l / n as f32, 0.9];
            s.block(c, at, top - 0.2, top + h);
        }
    }
}
