//! The parts of Spain that are holes, and the parts that are islands. A ceiling with cows on, a railway that
//! went through somebody's grandfather, a dance, a calendar you stand inside, a church tower, a wall round a
//! hill, a tower for looking at pirates out of, and where the last Neanderthal lived. It had a sea view.
use super::castile::climb;
use super::france::fronts::tone;
use super::france::{COPPER, DARK, FLAGS, OAK};
use super::lowlands::tree;
use super::mezzo::dome;
use super::olive::palm;
use super::portico::{TILE, WHITE, along, house, odd};
use super::sund::folk;
use super::*;

mod holes;
mod isles;

const LIME: Colour = [206, 196, 176];
const OCHRE: Colour = [168, 74, 46];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "altamira-cave" => holes::altamira(s),
        "atapuerca-cutting" => holes::atapuerca(s),
        "cogul-dancers" => holes::cogul(s),
        "risco-caido" => holes::caido(s),
        "gorhams-cave" => holes::gorham(s),
        "la-laguna-concepcion" => isles::laguna(s),
        "ibiza-dalt-vila" => isles::ibiza(s),
        "torre-des-verger" => isles::verger(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A long lump of rock standing on `[x, z, l, w]`, in `n` pieces with a different idea each.
fn cliff(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2], n: usize) {
    let d = l / n as f32;
    for i in 0..n {
        let at = x - 0.5 * l + d * (i as f32 + 0.5);
        let up = hi - 0.1 * (hi - lo) * odd(i + 5);
        let out = 0.12 * w * odd(i + 17);
        s.block(
            tone(c, (18. * odd(i + 3)) as i32 - 9),
            [at, z, d + 0.02, w - out],
            lo,
            up,
        );
    }
}

/// Somebody's fire, and it's always in the way.
fn fire(s: &mut Site, p: Vec2, y: f32) {
    for k in 0..s.steps(6, 4, 3) {
        s.boulder(
            [112, 106, 98],
            p + 0.6 * Vec2::from_angle(TAU * k as f32 / 6.),
            y,
            0.2,
        );
    }
    s.post(
        [238, 136, 48],
        p,
        &[(0.4, y), (0.24, y + 0.6), (0., y + 1.1)],
        6,
    );
}
