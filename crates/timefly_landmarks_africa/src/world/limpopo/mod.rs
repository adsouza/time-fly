//! Southern Africa: two hills where kings lived, a church in ruins, a prison and a seat of
//! government, the caves of the oldest people, and the camps of herders and hunters.
use super::*;
use crate::castles::segment;
use crate::sculpt::{carve, melt};
use crate::world::persia_later::arabia::pane;
use crate::world::persia_later::coast::baobab;
use crate::world::persia_later::savanna::{hut, thatch};

mod camps;
mod khami;
mod kulumbimbi;
mod mapungubwe;
mod robben;
mod sterkfontein;
mod union;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "mapungubwe-hill" => mapungubwe::hill(s),
        "khami-hill-complex" => khami::hill(s),
        "kulumbimbi" => kulumbimbi::cathedral(s),
        "robben-island-prison" => robben::prison(s),
        "union-buildings" => union::offices(s),
        "sterkfontein-caves" => sterkfontein::cave(s),
        "richtersveld-camp" => camps::mat_houses(s),
        "khomani-camp" => camps::grass_shelters(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const DAGA: Colour = [168, 122, 84];
const STRAW: Colour = [170, 146, 98];
const POLE: Colour = [108, 82, 58];
const DUSK: Colour = [40, 36, 34];
const GRANITE: Colour = [152, 142, 128];
const DOLERITE: Colour = [104, 98, 90];

/// A smooth bump in `[-1, 1]` over the ground.
fn bump(p: Vec2) -> f32 {
    0.5 * (0.13 * p.x + 0.09 * p.y).sin() + 0.5 * (0.17 * p.y - 0.11 * p.x + 1.3).sin()
}

/// A fire inside a ring of stones.
fn hearth(s: &mut Site, p: Vec2, lo: f32) {
    let n = s.steps(8, 6, 4);
    s.post(DUSK, p, &[(0.7, lo), (0.25, lo + 0.22)], n);
    for i in 0..s.steps(8, 5, 0) {
        let q = p + radial(i, 8) * 0.85;
        s.block(GRANITE, [q.x, q.y, 0.3, 0.3], lo, lo + 0.28);
    }
}
