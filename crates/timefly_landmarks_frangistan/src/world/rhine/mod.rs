//! The Rhine and the hills beside it: the churches of emperors, abbeys, a synagogue, castles and spas,
//! and a pit full of fossils.
use super::france::church::{Church, Look};
use super::france::fronts::{corners, cross, shut, tone};
use super::france::{COPPER, DARK, FLAGS, GOLD, LEAD, LOW, OAK, SLATE, TURF, facing};
use super::france_range::{Range, Top, Walls};
use super::lowlands::tree;

use super::*;
use crate::parts::unit;

mod aachen;
mod bruehl;
mod lorsch;
mod marksburg;
mod mathilde;
mod maulbronn;
mod messel;
mod reichenau;
mod speyer;
mod trinkhalle;
mod worms;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "aachen-cathedral" => aachen::cathedral(s),
        "speyer-cathedral" => speyer::cathedral(s),
        "worms-synagogue" => worms::synagogue(s),
        "lorsch-gate-hall" => lorsch::hall(s),
        "marksburg" => marksburg::castle(s),
        "augustusburg-bruehl" => bruehl::palace(s),
        "maulbronn-abbey" => maulbronn::abbey(s),
        "reichenau-st-george" => reichenau::church(s),
        "mathildenhoehe" => mathilde::hill(s),
        "messel-pit" => messel::pit(s),
        "baden-baden-trinkhalle" => trinkhalle::arcade(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The pale sandstone of the upper Rhine, plaster, tiles and panes.
const SAND: Colour = [206, 184, 146];
const PLASTER: Colour = [232, 224, 206];
const TILES: Colour = [160, 88, 66];
const PANE: Colour = [66, 74, 86];
const CLEAR: [Colour; 2] = [[196, 210, 216], [214, 204, 172]];
const GRAVEL: Colour = [204, 192, 164];

/// A gabled house with rows of windows: its plan, the top of its walls and its ridge.
fn house(s: &mut Site, walls: Walls, plan: [f32; 4], [eaves, ridge]: [f32; 2]) {
    let rows: Vec<[f32; 2]> = (0..((eaves / 3.6) as usize).max(1))
        .map(|i| [1.4 + 3.5 * i as f32, 1.7])
        .collect();
    Range {
        walls,
        plan,
        foot: 0.,
        eaves,
        ridge,
        top: Top::Gable,
        rows: &rows,
        wide: 1.,
        bay: 3.4,
        arched: false,
        dormers: false,
        chimneys: 1,
    }
    .build(s);
}

/// Dark beams on a wall that looks along `out`: posts, rails and slanting braces, `long` metres from
/// the middle `at` of its foot and `high` metres up.
fn timbers(s: &mut Site, at: Vec3, out: Vec2, [long, high]: [f32; 2]) {
    if !s.near() {
        return;
    }
    let across = point(out.perp(), 0.);
    let base = at + point(out * 0.05, 0.);
    let p = |u: f32, y: f32| base + across * u + Vec3::Y * y;
    let half = 0.5 * long;
    for y in [0.1, 0.5 * high, high - 0.1] {
        s.rod(OAK, p(-half, y), p(half, y), 0.1);
    }
    let n = (long / 2.2).round().max(1.) as usize;
    for i in 0..=n {
        let u = -half + long * i as f32 / n as f32;
        s.rod(OAK, p(u, 0.), p(u, high), 0.1);
        if s.full() && i < n {
            let v = u + long / n as f32;
            let [a, b] = if i % 2 == 0 { [u, v] } else { [v, u] };
            s.rod(OAK, p(a, 0.1), p(b, 0.5 * high), 0.08);
        }
    }
}
