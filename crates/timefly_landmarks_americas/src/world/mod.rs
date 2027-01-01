//! World-site landmark builders (americas).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, masonry, point, prism, prism_colliders, radial,
    wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, east_asia, facade, falls, france_range, greek, historic as historic_kit, italy,
    japan_roof, jordan, levant as levant_kit, maya as maya_kit, mining, parks, persia,
    rain_forest as rain_forest_kit, stations,
};

mod anahuac;
mod andean;
mod andes;
mod antillas;
mod boreal;
mod brasil;
mod caral;
mod carib;
mod corals;
mod fossils;
mod historic;
mod hollows;
mod liana;
mod lima;
mod maya;
mod mexico;
mod plata;
mod rockies;
mod selva;
mod spray;
mod virreinal;

timefly_landmarks_kit::own_site!();

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    caral::build(s, id)
        .or_else(|| lima::build(s, id))
        .or_else(|| mexico::build(s, id))
        .or_else(|| maya::build(s, id))
        .or_else(|| anahuac::build(s, id))
        .or_else(|| andes::build(s, id))
        .or_else(|| virreinal::build(s, id))
        .or_else(|| antillas::build(s, id))
        .or_else(|| carib::build(s, id))
        .or_else(|| andean::build(s, id))
        .or_else(|| brasil::build(s, id))
        .or_else(|| plata::build(s, id))
        .or_else(|| boreal::build(s, id))
        .or_else(|| spray::build(s, id))
        .or_else(|| corals::build(s, id))
        .or_else(|| selva::build(s, id))
        .or_else(|| liana::build(s, id))
        .or_else(|| rockies::build(s, id))
        .or_else(|| hollows::build(s, id))
        .or_else(|| fossils::build(s, id))
        .or_else(|| historic::build(s, id))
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

    use timefly_landmarks_kit::test_models::world_site;
}
