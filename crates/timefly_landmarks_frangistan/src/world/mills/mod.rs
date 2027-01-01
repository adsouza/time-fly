//! Britain and Wales at work: a boat in the sky, the first bridge made of iron, a castle with eight
//! fists, two sorts of hole, three sorts of mill, and a small house with a duck.
use super::albion::{ease, mix};
use super::france::fronts::tone;
use super::france::{DARK, GOLD, LEAD, OAK, SLATE, TURF};
use super::lowlands::tree;
use super::sund::{folk, glaze};
use super::svea::{chimney, sheep};
use super::*;

mod cotton;
mod pits;
mod spans;

/// Yorkshire's stone, that's honey until you light the fires; Wales's, that's rain; and Derbyshire's grit.
const HONEY: Colour = [206, 180, 134];
const WET: Colour = [142, 138, 134];
const GRIT: Colour = [168, 150, 122];
const RIVER: Colour = [82, 104, 98];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "conwy-castle" => spans::conwy(s),
        "pontcysyllte-aqueduct" => spans::aqueduct(s),
        "iron-bridge" => spans::iron(s),
        "big-pit" => pits::big_pit(s),
        "crowns-mine" => pits::crowns(s),
        "salts-mill" => cotton::salts(s),
        "cromford-mill" => cotton::cromford(s),
        "new-lanark" => cotton::lanark(s),
        "hill-top" => cotton::hill_top(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A number between nought and one that's always the same for the same `i`.
fn odd(i: usize) -> f32 {
    ((i as f32 * 12.9898).sin() * 43_758.547).rem_euclid(1.)
}

fn wobble(p: Vec2, a: f32, b: f32) -> f32 {
    (a * p.x + 1.3 * (b * p.y).sin()).sin() * (b * p.y + 1.1 * (a * p.x).cos()).cos()
}

/// Somewhere you go to work: `floors` rows of windows from `lo` up, `tall` metres each, with a roof `rise` high.
/// It hands back the height of the eaves.
fn shed(
    s: &mut Site,
    c: Colour,
    [x, z, l, w]: [f32; 4],
    lo: f32,
    [floors, tall]: [f32; 2],
    rise: f32,
) -> f32 {
    let hi = lo + floors * tall + 0.6;
    s.block(c, [x, z, l, w], lo.min(0.), hi);
    let feet: Vec<_> = (0..floors as usize)
        .map(|i| lo + 0.9 + tall * i as f32)
        .collect();
    glaze(
        s,
        Some(tone(c, 16)),
        [x, z, l, w],
        &feet,
        [1.2, 0.56 * tall, 3.4],
    );
    if rise > 0. {
        let turn = if l >= w { 0. } else { 0.5 * PI };
        s.placed(Vec2::new(x, z), turn, |s| {
            s.ridged(SLATE, [0., 0., l.max(w) + 0.5, l.min(w) + 0.8], hi, rise);
            for e in [-1., 1.] {
                s.gable(
                    c,
                    [0.5 * e * (l.max(w) - 0.7), 0., 0.7, l.min(w)],
                    hi,
                    rise - 0.15,
                );
            }
        });
    }
    hi
}

/// Smoke, going the way the wind goes, which was usually over the houses.
fn smoke(s: &mut Site, p: Vec2, lo: f32, size: f32) {
    for i in 0..5 {
        let k = i as f32;
        let q = p + Vec2::new(1.5 * k + 0.4 * k * k, 0.6 * k) * size;
        s.boulder(
            mix([92, 88, 86], [176, 172, 170], 0.22 * k),
            q,
            lo + (1.3 * k + 0.4) * size,
            (0.8 + 0.34 * k) * size,
        );
    }
}
