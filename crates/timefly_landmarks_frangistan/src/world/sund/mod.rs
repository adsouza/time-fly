//! Round the Baltic's end and over to Greenland: two brick towns and a bridge, a church with a radio works
//! in it, five castle hills, the kings' church and their castle by the Sound, a ring fort, two mounds with a
//! ship of stones, a hunting lodge, a farmers' church by a fjord and a summer camp of caribou hunters.
use super::BRICK;
use super::france::church::{Church, Look};
use super::france::fronts::{cross, tone};
use super::france::{COPPER, DARK, FLAGS, GOLD, LOW, OAK, facing};
use super::hansa::{COBBLES, PANE, PLASTER, SAND, TILES};
use super::lowlands::tree;
use super::moravia::standing;
use super::rus::{EARTH, GRASS, LEAD, LOG, SHAKES, SIDES, STONE, WHITE, log_box, logs};
use crate::world::facade::bays;

use super::*;

mod aasivissuit;
mod eremitage;
mod hvalsey;
mod jelling;
mod kaunas;
mod kernave;
mod kronborg;
mod kuldiga;
mod riga;
mod roskilde;
mod trelleborg;
mod vilnius;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "riga-blackheads" => riga::house(s),
        "kuldiga-bridge" => kuldiga::bridge(s),
        "vilnius-st-anne" => vilnius::church(s),
        "kaunas-resurrection" => kaunas::church(s),
        "kernave-mounds" => kernave::hills(s),
        "roskilde-cathedral" => roskilde::cathedral(s),
        "kronborg" => kronborg::castle(s),
        "jelling-mounds" => jelling::mounds(s),
        "trelleborg-fort" => trelleborg::fort(s),
        "eremitage-lodge" => eremitage::lodge(s),
        "hvalsey-church" => hvalsey::church(s),
        "aasivissuit-camp" => aasivissuit::camp(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Windows round the four sides of a box, with `trim` round each when it is given: the feet of the rows, and
/// how wide and high a window is and how far it stands from the next.
pub(super) fn glaze(
    s: &mut Site,
    trim: Option<Colour>,
    [x, z, l, w]: [f32; 4],
    feet: &[f32],
    [wide, high, gap]: [f32; 3],
) {
    if !s.near() {
        return;
    }
    for v in SIDES {
        let (half, long) = if v.x != 0. {
            (0.5 * l, w)
        } else {
            (0.5 * w, l)
        };
        for t in bays(long, (long / gap).max(1.) as usize) {
            let p = Vec2::new(x, z) + half * v + t * v.perp();
            for &y in feet {
                if let Some(c) = trim {
                    s.square_pane(c, point(p, y - 0.2), v, [wide + 0.5, high + 0.4]);
                }
                s.square_pane(PANE, point(p + 0.05 * v, y), v, [wide, high]);
            }
        }
    }
}

/// A gable that goes up in `n` steps, over a wall `2 * half` wide whose face stands at `p` and looks along
/// `out`: `[lo, hi]` its foot and its top.
pub(super) fn steps_up(
    s: &mut Site,
    [c, cap]: [Colour; 2],
    [p, out]: [Vec2; 2],
    half: f32,
    [lo, hi]: [f32; 2],
    n: usize,
) {
    s.placed(p, facing(out), |s| {
        let rise = (hi - lo) / n as f32;
        for i in 0..n {
            let w = 2. * half * (1. - i as f32 / n as f32).max(0.12);
            let y = lo + rise * i as f32;
            s.block(c, [0., -0.4, w, 0.8], y - 0.1, y + rise);
            if s.near() {
                for side in [-1., 1.] {
                    let x = side * (0.5 * w - 0.45);
                    s.block(cap, [x, -0.4, 1., 1.], y + rise - 0.05, y + rise + 0.2);
                }
            }
        }
    });
}

/// People standing about: where, and how tall each is.
pub(super) fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [168, 74, 58],
        [72, 98, 136],
        [204, 170, 92],
        [98, 118, 80],
        [132, 96, 118],
    ];
    if !s.near() {
        return;
    }
    for (i, &p) in all.iter().enumerate() {
        s.figure(COATS[i % 5], p.into(), lo, [1.7, 1.6, 1.75, 1.2][i % 4]);
    }
}
