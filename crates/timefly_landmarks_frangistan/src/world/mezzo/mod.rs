//! The south of Italy: a palace too big to finish walking round, a church with red hats, a cathedral at the
//! top of sixty-two steps and another that sat down, a temple, a town of holes, a castle with eight of
//! everything, and houses you could take apart when the taxman came.
use super::france::fronts::tone;
use super::france::{DARK, OAK, TURF};
use super::lowlands::tree;
use super::portico::{POND, TILE, WHITE, along, house, odd};
use super::rus::SIDES;
use super::sund::{folk, glaze};
use super::*;

mod big;
mod small;

/// The stone of the south, that's been in the sun so long it's gone the colour of biscuit.
const BISCUIT: Colour = [222, 198, 150];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "caserta-palace" => big::caserta(s),
        "noto-cathedral" => big::noto(s),
        "amalfi-cathedral" => big::amalfi(s),
        "paestum-hera" => big::paestum(s),
        "san-giovanni-degli-eremiti" => small::eremiti(s),
        "matera-sassi" => small::matera(s),
        "castel-del-monte" => small::monte(s),
        "alberobello-trulli" => small::trulli(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A round roof: `r` across at `lo`, `tall` high.
pub(super) fn dome(s: &mut Site, c: Colour, p: Vec2, r: f32, lo: f32, tall: f32) {
    let n = s.steps(7, 5, 3);
    let line: Vec<(f32, f32)> = (0..=n)
        .map(|k| {
            let a = 0.5 * PI * k as f32 / n as f32;
            (r * a.cos().max(0.), lo + tall * a.sin())
        })
        .collect();
    s.post(c, p, &line, s.steps(20, 14, 8));
}

/// Steps going up towards -z: `n` of them, from `from` at `lo` to `to` at `hi`.
pub(super) fn climb(
    s: &mut Site,
    c: Colour,
    x: f32,
    wide: f32,
    [from, to]: [f32; 2],
    [lo, hi]: [f32; 2],
    n: usize,
) {
    for k in 0..n {
        let t = k as f32 / n as f32;
        let z = from + (to - from) * t;
        s.block(
            c,
            [x, 0.5 * (z + to), wide, (z - to).abs()],
            lo - 1.,
            lo + (hi - lo) * (k as f32 + 1.) / n as f32,
        );
    }
}
