//! The Jesuit missions, and the towns on the River Plate and south of Rio.
use super::andean::sash;
use super::antillas::{TILES, palm};
use super::brasil::plain_church;
use super::virreinal::{LIME, OAK, PANE, PAVING, SIDES, cross, folk, pane, tone};
use super::*;

mod atlantida;
mod colonia;
mod concepcion;
mod cordoba;
mod esma;
mod fray_bentos;
mod paraty;
mod sao_miguel;
mod trinidad;

/// The stone the missions are made of. It goes from pink to orange when the sun gets low.
const SAND: Colour = [190, 122, 88];
const BRICK: Colour = [176, 98, 72];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sao-miguel-missoes" => sao_miguel::church(s),
        "trinidad-parana" => trinidad::church(s),
        "concepcion-chiquitos" => concepcion::church(s),
        "cordoba-compania" => cordoba::church(s),
        "colonia-porton" => colonia::gate(s),
        "fray-bentos-anglo" => fray_bentos::works(s),
        "atlantida-cristo-obrero" => atlantida::church(s),
        "museo-esma" => esma::building(s),
        "paraty-santa-rita" => paraty::church(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A round arch in a wall, drawn on: a stone edge and dark inside.
fn arch(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    s.light(c, at, out, [w + 0.9, h + 0.5], false);
    s.light(DARK, at + point(0.06 * out, 0.), out, [w, h], false);
}
