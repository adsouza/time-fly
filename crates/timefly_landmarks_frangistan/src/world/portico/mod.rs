//! The north of Italy: two towers that lean, one that shines, two castles with their feet wet, a house
//! the same on every side, a round garden, a small blue room, a wall with a dinner on it, a palace for
//! deer, a village that belonged to a cotton mill, and some flats with grass for a hat.
use super::france::church::{Church, Look};
use super::france::fronts::tone;
use super::france::{COPPER, DARK, FLAGS, LEAD, OAK, TURF};
use super::hansa::PANE;
use super::lowlands::tree;
use super::rus::SIDES;
use super::sund::{folk, glaze};
use super::*;

mod courts;
mod rooms;
mod towers;

/// Brick from the Po, that's mud that's been in an oven; roof tiles, that's the same; and Istria's white stone.
pub(super) const BRICK: Colour = [168, 96, 68];
pub(super) const TILE: Colour = [178, 104, 74];
pub(super) const WHITE: Colour = [226, 218, 202];
pub(super) const POND: Colour = [84, 112, 106];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "modena-cathedral" => towers::modena(s),
        "bologna-two-towers" => towers::bologna(s),
        "genoa-lanterna" => towers::lanterna(s),
        "castello-estense" => courts::estense(s),
        "mantua-san-giorgio" => courts::mantua(s),
        "villa-la-rotonda" => courts::rotonda(s),
        "stupinigi" => courts::stupinigi(s),
        "scrovegni-chapel" => rooms::scrovegni(s),
        "padua-botanical-garden" => rooms::garden(s),
        "santa-maria-delle-grazie" => rooms::grazie(s),
        "crespi-dadda" => rooms::crespi(s),
        "ivrea-talponia" => rooms::talponia(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A number between nought and one that's always the same for the same `i`.
pub(super) fn odd(i: usize) -> f32 {
    ((i as f32 * 12.9898).sin() * 43_758.547).rem_euclid(1.)
}

/// `n` places along a wall `long` metres long, evenly.
pub(super) fn along(long: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| ((i as f32 + 0.5) / n as f32 - 0.5) * long)
}

/// A house with a low tiled roof: `rows` are the feet of its windows.
pub(super) fn house(s: &mut Site, c: Colour, plan: [f32; 4], hi: f32, rise: f32, rows: &[f32]) {
    let [x, z, l, w] = plan;
    s.block(c, plan, 0., hi);
    glaze(s, Some(tone(c, 18)), plan, rows, [1.1, 1.9, 3.8]);
    if l >= w {
        s.ridged(TILE, [x, z, l + 0.8, w + 1.], hi, rise);
        for e in [-1., 1.] {
            s.gable(c, [x + 0.5 * e * (l - 0.7), z, 0.7, w], hi, rise - 0.15);
        }
    } else {
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., w + 0.8, l + 1.], hi, rise);
            for e in [-1., 1.] {
                s.gable(c, [0.5 * e * (w - 0.7), 0., 0.7, l], hi, rise - 0.15);
            }
        });
    }
}

/// A row of little arches under the edge of a roof, which is how you can tell where you are.
pub(super) fn teeth(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], y: f32) {
    if s.near() {
        s.merlons(c, [a, b], y, 1.5, [0.7, 0.9, 0.3]);
    }
}
