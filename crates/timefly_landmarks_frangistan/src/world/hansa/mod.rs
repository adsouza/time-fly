//! The north German plain and the hills south of it: brick towns that traded over the Baltic, churches of
//! the Saxon emperors, a castle on an island, a mine and two buildings that began something new.
use super::france::church::{Church, Look};
use super::france::fronts::cross;
use super::france::{COPPER, DARK, FLAGS, GOLD, LEAD, LOW, OAK, SLATE, TURF, facing};
use super::france_range::{Range, Top, Walls};
use super::lowlands::tree;
use crate::world::facade::{Head, bays};

use super::*;

mod bremen;
mod chilehaus;
mod corvey;
mod fagus;
mod hedeby;
mod hildesheim;
mod holstentor;
mod quedlinburg;
mod rammelsberg;
mod schwerin;
mod stralsund;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bremen-town-hall" => bremen::hall(s),
        "luebeck-holstentor" => holstentor::gate(s),
        "stralsund-town-hall" => stralsund::market(s),
        "hildesheim-st-michael" => hildesheim::church(s),
        "chilehaus" => chilehaus::ship(s),
        "schwerin-castle" => schwerin::castle(s),
        "hedeby" => hedeby::town(s),
        "corvey-westwork" => corvey::abbey(s),
        "quedlinburg-castle-church" => quedlinburg::hill(s),
        "rammelsberg-ore-plant" => rammelsberg::plant(s),
        "fagus-factory" => fagus::works(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BRICK: Colour = [156, 82, 64];
const BLACK_BRICK: Colour = [92, 62, 58];
pub(super) const SAND: Colour = [208, 188, 150];
pub(super) const PLASTER: Colour = [232, 224, 206];
pub(super) const TILES: Colour = [160, 84, 62];
pub(super) const PANE: Colour = [66, 74, 86];
pub(super) const COBBLES: Colour = [150, 146, 138];
const CLEAR: [Colour; 2] = [[196, 210, 216], [214, 204, 172]];

/// A gabled house with rows of windows: its plan, the top of its walls and its ridge.
pub(super) fn house(s: &mut Site, walls: Walls, plan: [f32; 4], [eaves, ridge]: [f32; 2]) {
    let rows: Vec<[f32; 2]> = (0..((eaves / 3.7) as usize).max(1))
        .map(|i| [1.4 + 3.6 * i as f32, 1.8])
        .collect();
    Range {
        walls,
        plan,
        foot: 0.,
        eaves,
        ridge,
        top: Top::Gable,
        rows: &rows,
        wide: 1.1,
        bay: 3.8,
        arched: false,
        dormers: false,
        chimneys: 1,
    }
    .build(s);
}

/// A square tower at `p`, `half` out, up to `wall`, under a roof of four slopes up to `tip`.
pub(super) fn tower(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    p: Vec2,
    half: f32,
    [top, tip]: [f32; 2],
) {
    let w = 2. * half;
    s.block(wall, [p.x, p.y, w, w], 0., top);
    s.taper(roof, [p.x, p.y, w + 0.7, w + 0.7], top, tip, [0.1, 0.1]);
}
