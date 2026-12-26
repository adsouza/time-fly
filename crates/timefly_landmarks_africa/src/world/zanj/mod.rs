//! East Africa and its islands: a town the forest took, a homestead in a holy wood, forts of dry stone,
//! the graves of kings, a painted rock, and three places by the Indian Ocean.
use super::*;
use crate::castles::segment;
use crate::world::persia_later::arabia::pane;
use crate::world::persia_later::coast::{baobab, palm};
use crate::world::persia_later::savanna::hut;

mod gedi;
mod ghat;
mod gisozi;
mod kasubi;
mod kaya;
mod kolo;
mod morne;
mod moroni;
mod ohinga;
mod rova;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "gedi-ruins" => gedi::town(s),
        "kaya-kinondo" => kaya::wood(s),
        "thimlich-ohinga" => ohinga::fort(s),
        "kasubi-tombs" => kasubi::hill(s),
        "kigali-genocide-memorial" => gisozi::memorial(s),
        "kolo-rock-shelter" => kolo::shelter(s),
        "moroni-old-friday-mosque" => moroni::mosque(s),
        "ambohimanga-rova" => rova::city(s),
        "aapravasi-ghat" => ghat::depot(s),
        "le-morne-slave-route" => morne::monument(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const CORAL: Colour = [172, 164, 146];
const LIME: Colour = [230, 224, 208];
const BASALT: Colour = [98, 94, 92];
const DUSK: Colour = [40, 36, 34];
const STRAW: Colour = [164, 140, 94];
const OLD_STRAW: Colour = [122, 106, 78];
const POLE: Colour = [108, 82, 58];
const LAWN: Colour = [112, 136, 76];
const MUD: Colour = [150, 106, 74];

/// A wall through `line`'s points, `[east, south]` in metres.
fn wall(s: &mut Site, c: Colour, line: &[[f32; 2]], [lo, hi]: [f32; 2], t: f32) {
    for w in line.windows(2) {
        segment(&mut s.m, c, w[0].into(), w[1].into(), lo, hi, t);
    }
}

/// The same, broken down here and there.
fn worn(s: &mut Site, c: Colour, line: &[[f32; 2]], h: f32, t: f32) {
    for (i, w) in line.windows(2).enumerate() {
        let (a, b): (Vec2, Vec2) = (w[0].into(), w[1].into());
        let n = (a.distance(b) / 3.2).ceil().max(1.) as usize;
        let n = if s.near() { n } else { n.div_ceil(3) };
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            let top = h * (0.45 + 0.55 * spread(7 * i + 3 * k));
            segment(&mut s.m, c, at(k), at(k + 1), 0., top.max(0.62), t);
        }
    }
}

/// A tall forest tree: a bare grey trunk with roots like fins, and a wide crown.
fn giant(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let n = s.steps(8, 6, 4);
    let r = 0.045 * h;
    s.post(
        [134, 122, 104],
        p,
        &[
            (1.5 * r, lo),
            (0.8 * r, lo + 0.12 * h),
            (0.55 * r, lo + 0.66 * h),
        ],
        n,
    );
    let leaf = [[62, 98, 50], [74, 108, 54], [52, 86, 48]][(h * 10.) as usize % 3];
    for i in 0..s.steps(4, 3, 2) {
        let q = p + radial(i, 4) * 0.13 * h;
        let (y, w) = (lo + (0.71 - 0.05 * i as f32) * h, 0.2 * h);
        s.post(
            leaf,
            q,
            &[
                (0.3 * w, y),
                (w, y + 0.12 * h),
                (0.75 * w, y + 0.23 * h),
                (0., y + 0.29 * h),
            ],
            n,
        );
    }
}
