//! West Africa's coast and its rivers: a house and a fort where people were sold across the sea, a
//! Portuguese fortress, a governor's palace and a plantation's hospital; rings of stone, hills of
//! shells and a village on a hill; a goddess's grove, and two strongholds of dry stone.
use super::*;
use crate::castles::segment;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::caucasus::Lie;
use crate::world::masonry::maghreb::{WAYS, hillside};
use crate::world::masonry::rumelia::hip;
use crate::world::masonry::savanna::{hut, mudwall, thatch};
pub(super) use timefly_landmarks_kit::world::masonry::coast::baobab;
pub(super) use timefly_landmarks_kit::world::masonry::coast::palm;

mod agua_ize;
mod bassam;
mod cidade;
mod dgb;
mod dioron;
mod goree;
mod goree_plan;
mod iwol;
mod iwol_plan;
mod kulumbimbi;
mod kunta;
mod osun;
mod sukur;
mod wassu;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "kulumbimbi" => kulumbimbi::cathedral(s),
        "goree-island" => goree::island(s),
        "kunta-kinteh-island" => kunta::island(s),
        "cidade-velha-fort" => cidade::fort(s),
        "grand-bassam-palace" => bassam::palace(s),
        "agua-ize-hospital" => agua_ize::hospital(s),
        "wassu-stone-circles" => wassu::circles(s),
        "iwol-village" => iwol::village(s),
        "dioron-boumak" => dioron::mound(s),
        "osun-osogbo-grove" => osun::shrines(s),
        "sukur-hidi-palace" => sukur::palace(s),
        "diy-gid-biy" => dgb::ruins(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const ROOFTILE: Colour = [168, 92, 66];
const WHITEWASH: Colour = [232, 226, 212];
const WOOD: Colour = [98, 72, 52];
const STRAW: Colour = [172, 146, 92];
const STRAW_DARK: Colour = [134, 112, 74];
const SHADE: Colour = [48, 40, 36];

/// A closed line about the origin, `half` wide each way and lumpy by the share `lump`.
fn oval(half: Vec2, n: usize, lump: f32, seed: usize) -> Vec<Vec2> {
    let line = |i: usize| radial(i, n) * half * (1. - lump * spread(seed * 17 + i * 5));
    (0..n).map(line).collect()
}

/// How far inside `outline` the point `p` lies, negative outside.
fn inside(outline: &[Vec2], p: Vec2) -> f32 {
    let (mut near, mut odd) = (f32::MAX, false);
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let way = b - a;
        let t = ((p - a).dot(way) / way.length_squared().max(0.01)).clamp(0., 1.);
        near = near.min(p.distance(a + way * t));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    if odd { near } else { -near }
}

/// A table of points in tenths of a metre.
fn metres<const N: usize>(rows: &[[i16; 2]; N]) -> Vec<Vec2> {
    rows.iter()
        .map(|r| 0.1 * Vec2::new(f32::from(r[0]), f32::from(r[1])))
        .collect()
}
