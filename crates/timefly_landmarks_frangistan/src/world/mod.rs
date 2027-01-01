//! World-site landmark builders (frangistan).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, masonry, point, prism, prism_colliders, radial,
    wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, east_asia, facade, falls, france_range, greek as greek_kit, historic as historic_kit,
    italy as italy_kit, japan_roof, jordan, levant as levant_kit, maya, mining, parks, persia,
    rain_forest as rain_forest_kit, stations,
};

mod adria;
mod albion;
mod alps;
mod athos;
mod azulejo;
mod blue_lagoon;
mod castile;
mod chianti;
mod cueva;
mod danube;
mod elbe;
mod fern;
mod france;
mod gorhams;
mod greek;
mod hansa;
mod italy;
mod klint;
mod knossos;
mod lowlands;
mod mezzo;
mod mills;
mod moravia;
mod mycenae;
mod norden;
mod olive;
mod pannonia;
mod pomor;
mod portico;
mod rhine;
mod romans;
mod rumelia;
mod rus;
mod scree;
mod sund;
mod svea;
mod tatra;
mod vistula;

timefly_landmarks_kit::own_site!();

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    knossos::build(s, id)
        .or_else(|| mycenae::build(s, id))
        .or_else(|| blue_lagoon::build(s, id))
        .or_else(|| {
            if id == "gorhams-cave" {
                gorhams::cave(s);
                Some(())
            } else {
                None
            }
        })
        .or_else(|| greek::build(s, id))
        .or_else(|| france::build(s, id))
        .or_else(|| lowlands::build(s, id))
        .or_else(|| rhine::build(s, id))
        .or_else(|| hansa::build(s, id))
        .or_else(|| elbe::build(s, id))
        .or_else(|| danube::build(s, id))
        .or_else(|| alps::build(s, id))
        .or_else(|| moravia::build(s, id))
        .or_else(|| vistula::build(s, id))
        .or_else(|| tatra::build(s, id))
        .or_else(|| pannonia::build(s, id))
        .or_else(|| athos::build(s, id))
        .or_else(|| adria::build(s, id))
        .or_else(|| rus::build(s, id))
        .or_else(|| pomor::build(s, id))
        .or_else(|| sund::build(s, id))
        .or_else(|| svea::build(s, id))
        .or_else(|| norden::build(s, id))
        .or_else(|| albion::build(s, id))
        .or_else(|| mills::build(s, id))
        .or_else(|| portico::build(s, id))
        .or_else(|| chianti::build(s, id))
        .or_else(|| mezzo::build(s, id))
        .or_else(|| castile::build(s, id))
        .or_else(|| olive::build(s, id))
        .or_else(|| cueva::build(s, id))
        .or_else(|| azulejo::build(s, id))
        .or_else(|| klint::build(s, id))
        .or_else(|| scree::build(s, id))
        .or_else(|| fern::build(s, id))
        .or_else(|| italy::build(s, id))
        .or_else(|| romans::build(s, id))
        .or_else(|| rumelia::build(s, id))
}

pub fn build_fallback(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site::new(lod, phase, id.starts_with("crossing-"));
    if build_fallback_0(&mut s, id, ends).is_some() {
        return Some(s.0.m);
    }
    None
}

#[cfg(test)]
pub fn build(id: &str, phase: Option<&str>, ends: Option<[f32; 2]>, lod: Lod) -> Option<Model> {
    build_fallback(id, phase, ends, lod)
}

#[allow(dead_code)]
#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(super) fn at_lod(id: &str, year: i32, lod: Lod) -> Model {
        world_site(id, year, lod, super::build)
    }

    pub(super) fn at(id: &str, year: i32) -> Model {
        at_lod(id, year, Lod::Full)
    }

    pub(super) use timefly_landmarks_kit::test_models::occupied;
    use timefly_landmarks_kit::test_models::world_site;
}
