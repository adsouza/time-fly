//! The Gulf and Oman: forts of mud and coral, tombs four and five thousand years old, a harbour for
//! frankincense, a water channel, a rock shelter and a waterfall in the desert.
use super::arabia::{DUST, pane, ring, worn_wall};
use super::*;
use crate::world::falls::Fall;
use crate::world::holy_land::acre::palm;

mod bahla;
mod dilmun;
mod faya;
mod forts;
mod qalhat;
mod sumhuram;
mod tombs;
mod waters;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bahla-fort" => bahla::fort(s),
        "al-ayn-tombs" => tombs::al_ayn(s),
        "sumhuram" => sumhuram::port(s),
        "falaj-daris" => waters::falaj(s),
        "bibi-maryam-mausoleum" => qalhat::tomb(s),
        "qalat-al-bahrain" => forts::bahrain(s),
        "bu-mahir-fort" => forts::bu_mahir(s),
        "aali-royal-mounds" => dilmun::mounds(s),
        "al-zubarah-fort" => forts::zubarah(s),
        "hili-grand-tomb" => tombs::hili(s),
        "faya-rock-shelter" => faya::shelter(s),
        "wadi-wurayah-falls" => waters::wurayah(s),
        _ => return None,
    }
    Some(())
}

/// The gravel plains, and the stone of the tombs.
const GRAVEL: Colour = [168, 146, 116];
const PALE: Colour = [204, 186, 152];

/// Calls `f` with each side of the outline and its way out.
pub(super) fn each_side(line: &[Vec2], mut f: impl FnMut(Vec2, Vec2, Vec2)) {
    let turn: f32 = (0..line.len())
        .map(|i| line[i].perp_dot(line[(i + 1) % line.len()]))
        .sum();
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        f(a, b, -(b - a).normalize_or_zero().perp() * turn.signum());
    }
}

/// A wall from `a` to `b` between two heights, `t` thick at the foot and thinner above, with
/// `teeth` along its top.
pub(super) fn rampart(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    [lo, hi]: [f32; 2],
    t: f32,
    teeth: f32,
) {
    let way = b - a;
    s.placed(0.5 * (a + b), way.y.atan2(way.x), |s| {
        let l = way.length() + 0.5 * t;
        s.taper(c, [0., 0., l, t], lo, hi, [l, 0.62 * t]);
        if teeth > 0. && s.near() {
            let n = (l / (2.2 * teeth)) as usize;
            for i in 0..n {
                let x = l * ((i as f32 + 0.5) / n as f32 - 0.5);
                s.taper(c, [x, 0., teeth, 0.4], hi, hi + teeth, [0.5 * teeth, 0.36]);
            }
        }
    });
}

/// A round tower, wider at the foot, with a ring of teeth.
pub(super) fn drum(s: &mut Site, c: Colour, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    let n = s.steps(18, 11, 7);
    let lip = 0.86 * r;
    s.post(
        c,
        p,
        &[(r, lo), (0.83 * r, hi - 1.), (lip, hi - 0.8), (lip, hi)],
        n,
    );
    for i in 0..s.steps(12, 0, 0) {
        let q = p + radial(i, 12) * 0.76 * r;
        s.post(c, q, &[(0.13 * r, hi), (0.05 * r, hi + 0.9)], 4);
    }
}
