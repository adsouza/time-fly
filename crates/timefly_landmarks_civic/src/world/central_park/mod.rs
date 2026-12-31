//! The sights of Central Park, each a landmark of its own on the park's hills
//! ([`timefly_core::landmarks::park_ground`]).
//!
//! Each is laid out in metres in its own frame from the laser survey of 2013 to 2014, and
//! `landmarks.json` holds its place and bearing.
mod arsenal;
mod bethesda;
mod blockhouse;
mod boathouse;
mod bridges;
mod carousel;
mod carriages;
pub(super) mod figures;
mod gardens;
mod imagine;
mod mall;
mod obelisk;
mod playground;
mod ranges;
mod rink;
mod stalls;
mod statues;
mod stonework;
mod tavern;
#[cfg(test)]
mod tests;
mod theater;
mod village;
mod zoo;

use super::*;
use timefly_landmarks_kit::world::Site;

/// The ground of a landmark on a pad, in its model.
const GRASS: f32 = timefly_landmarks_kit::EMBED_M as f32;
/// Where that ground is paved or planted, which goes over the grass.
const GROUND: f32 = timefly_landmarks_kit::models::GROUND_TOP_M;
/// How high the park's level, that of its waters, is in the model of a landmark whose ground is
/// cut [`CUT_M`] under it.
const LEVEL: f32 = GRASS + CUT_M;
/// The table's `cut_m`.
const CUT_M: f32 = 0.1;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id.strip_prefix("central-park-")? {
        "alice-in-wonderland" => statues::alice(s),
        "arsenal" => arsenal::arsenal(s),
        "balto" => statues::balto(s),
        "bethesda-terrace" => bethesda::terrace(s),
        "blockhouse" => blockhouse::blockhouse(s),
        "bow-bridge" => bridges::bow(s),
        "carousel" => carousel::carousel(s),
        "cleopatras-needle" => obelisk::needle(s),
        "conservatory-garden" => gardens::conservatory(s),
        "delacorte-theater" => theater::delacorte(s),
        "gapstow-bridge" => bridges::gapstow(s),
        "heckscher-playground" => playground::heckscher(s),
        "horse-carriages" => carriages::carriages(s),
        "loeb-boathouse" => about(s, [3.5, -1.5], boathouse::boathouse),
        "naumburg-bandshell" => mall::bandshell(s),
        "seneca-village" => village::seneca_village(s),
        "shakespeare-garden" => gardens::shakespeare(s),
        "strawberry-fields" => imagine::imagine(s),
        "tavern-on-the-green" => tavern::sheepfold(s),
        "the-mall" => mall::mall(s),
        "wollman-rink" => about(s, [-12., 8.], rink::wollman),
        "zoo" => about(s, [0., 5.], zoo::zoo),
        _ => return None,
    }
    s.m.batch_flat_parts();
    s.m.tell_colours_apart();
    Some(())
}

/// Draws with `draw` in a frame whose origin lies at `at` in the landmark's own.
fn about(s: &mut Site, at: [f32; 2], draw: impl FnOnce(&mut Site)) {
    s.placed(Vec2::from(at), 0., draw);
}
