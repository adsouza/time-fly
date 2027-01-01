//! Portugal. They'd got Spain on one side and the sea on the other, so they went and looked at the sea, and
//! it paid for all this. Two monasteries for two battles and a girl, a round church for men on horses, a
//! palace with too many doors, a lot of stairs, a temple that sold chops, a castle, a very long drink of
//! water, a boat with a tail, a church that fell down when they'd nearly mended it, and some walls for grapes.
use super::castile::climb;
use super::france::fronts::tone;
use super::france::{COPPER, DARK, FLAGS, OAK, TURF};
use super::lowlands::tree;
use super::mezzo::dome;
use super::portico::{POND, TILE, WHITE, along, house, odd};
use super::sund::{folk, glaze};
use super::*;

mod abbeys;
mod islands;
mod towns;

/// A tree that's up on something, `high` metres of it. The other sort always start at the bottom.
pub(super) fn aloft(s: &mut Site, p: Vec2, foot: f32, high: f32, i: usize) {
    s.post(
        OAK,
        p,
        &[(0.05 * high, foot - 0.6), (0.03 * high, foot + 0.5 * high)],
        5,
    );
    let green = [[84, 116, 62], [104, 132, 74]][i % 2];
    let line = [(0.1, 0.32), (0.31, 0.5), (0.33, 0.68), (0.2, 0.9), (0., 1.)];
    s.post(
        green,
        p,
        &line.map(|(r, y)| (r * high, foot + y * high)),
        s.steps(8, 7, 5),
    );
}

const GOLD: Colour = [224, 204, 158];
const GRANITE: Colour = [172, 166, 154];
const BASALT: Colour = [62, 60, 62];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "batalha-monastery" => abbeys::batalha(s),
        "tomar-convent-of-christ" => abbeys::tomar(s),
        "alcobaca-monastery" => abbeys::alcobaca(s),
        "mafra-palace" => abbeys::mafra(s),
        "bom-jesus-do-monte" => towns::jesus(s),
        "evora-temple" => towns::evora(s),
        "guimaraes-castle" => towns::guimaraes(s),
        "elvas-amoreira" => towns::elvas(s),
        "douro-rabelo" => islands::rabelo(s),
        "angra-cathedral" => islands::angra(s),
        "pico-vineyards" => islands::pico(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The four ways a square thing can face.
const WAYS: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];

/// A stone spike with a knob on. They couldn't leave a corner alone.
fn spike(s: &mut Site, c: Colour, p: Vec2, lo: f32, h: f32) {
    s.post(
        c,
        p,
        &[
            (0.5, lo),
            (0.46, lo + 0.4 * h),
            (0.7, lo + 0.46 * h),
            (0.06, lo + h),
        ],
        s.steps(8, 6, 4),
    );
}

/// A cork oak with its trousers taken off. They do it every nine years, and it doesn't mind.
fn cork(s: &mut Site, p: Vec2, i: usize) {
    s.post([152, 82, 52], p, &[(0.5, 0.4), (0.4, 2.4)], 7);
    s.boulder([92, 112, 72], p, 3.6, 2.3 + 0.7 * odd(i));
    s.boulder([98, 118, 76], p + Vec2::new(1.6, 0.8), 3.2, 1.6);
}
