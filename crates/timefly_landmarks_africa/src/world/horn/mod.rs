//! Ethiopia and Eritrea: tall stones over graves, a village behind rings of wall, and a cinema; hills
//! where the oldest people were dug up, a fall off the edge of a mountain and a cave high on another.
use super::*;
use crate::castles::segment;
use crate::world::persia_later::arabia::pane;
use crate::world::persia_later::caucasus::Lie;

mod aksum;
mod digs;
mod habera;
mod impero;
mod jinbar;
mod konso;
mod konso_plan;
mod melka;
mod stelae;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "aksum-stelae" => aksum::field(s),
        "tiya-stelae" => stelae::tiya(s),
        "tuto-fela-stelae" => stelae::tuto_fela(s),
        "gamole-konso" => konso::village(s),
        "melka-kunture" => melka::park(s),
        "hadar-lucy" => digs::hadar(s),
        "omo-kibish" => digs::kibish(s),
        "cinema-impero" => impero::cinema(s),
        "jinbar-falls" => jinbar::falls(s),
        "fincha-habera" => habera::shelter(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BASALT: Colour = [104, 100, 98];
const GREY: Colour = [142, 140, 134];
const PALE: Colour = [178, 170, 152];
const EARTH: Colour = [158, 118, 84];
const DARK: Colour = [46, 40, 38];
const THATCH: Colour = [158, 134, 88];
const THATCH_OLD: Colour = [120, 102, 74];
const WOOD: Colour = [104, 78, 56];

/// A canvas tent `[x, z, long, wide]` with its ridge along `x`.
fn tent(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32, c: Colour) {
    s.taper(c, [x, z, l, w], lo, lo + 1.1, [l, 0.86 * w]);
    s.taper(
        c,
        [x, z, l + 0.3, 0.9 * w],
        lo + 1.1,
        lo + 2.4,
        [l + 0.3, 0.05],
    );
    s.panel(
        DARK,
        Vec2::new(x + 0.5 * l + 0.16, z),
        Vec2::X,
        [0.9, 1.7],
        lo,
    );
}
