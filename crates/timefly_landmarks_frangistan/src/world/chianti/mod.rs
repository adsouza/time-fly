//! The middle of Italy and the hills on top: towers for showing off, a pope's village, a saint's two
//! churches, a duke with two thin towers, a garden that's all taps, a harbour, a chapel by itself, a very
//! small theatre, a Jerusalem you could walk to, a count's castle, and a wheel under a waterfall.
use super::albion::mix;
use super::france::fronts::tone;
use super::france::{COPPER, DARK, OAK, TURF};
use super::hansa::PANE;
use super::lowlands::tree;
use super::portico::{BRICK, POND, TILE, WHITE, along, house, odd, teeth};
use super::rus::SIDES;
use super::sund::{folk, glaze};
use super::*;

mod hills;
mod waters;

/// The stone round here, that goes gold at about five o'clock.
const TUFA: Colour = [198, 176, 138];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "san-gimignano" => hills::towers(s),
        "pienza" => hills::pienza(s),
        "assisi-san-francesco" => hills::assisi(s),
        "urbino-ducal-palace" => hills::urbino(s),
        "poggio-a-caiano" => hills::poggio(s),
        "vitaleta-chapel" => hills::vitaleta(s),
        "teatro-della-concordia" => hills::concordia(s),
        "varallo-sacro-monte" => hills::varallo(s),
        "grinzane-cavour" => hills::grinzane(s),
        "villa-d-este" => waters::este(s),
        "vernazza" => waters::vernazza(s),
        "molinetto-della-croda" => waters::croda(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A plain square tower with holes in, where the beams for the balconies went.
fn tower(s: &mut Site, c: Colour, p: Vec2, half: f32, hi: f32) {
    s.block(c, [p.x, p.y, 2. * half, 2. * half], 0., hi);
    for (i, v) in SIDES.into_iter().enumerate() {
        let out = p + (half + 0.02) * v;
        s.light(DARK, point(out, 0.7), v, [1.3, 3.2], true);
        if s.near() {
            for k in 1..(hi / 7.) as usize {
                for t in [-0.45, 0.45] {
                    s.square_pane(
                        DARK,
                        point(out + t * half * v.perp(), 7. * k as f32 + (i % 2) as f32),
                        v,
                        [0.4, 0.5],
                    );
                }
            }
        }
        s.light(DARK, point(out, hi - 4.), v, [1., 2.], true);
    }
}
