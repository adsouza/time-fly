//! World-site landmark builders (africa).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::greek::order::spread;
pub use timefly_landmarks_kit::world::greek::{EARTH, RUBBLE, SCRUB, TIMBER};
pub use timefly_landmarks_kit::world::masonry::{
    BUFF, COBALT, CREAM, FIRED, FLAGS, Iwan, LOW, NIGHT, TURQUOISE, WORN, facing, pointed,
};
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, masonry, point, prism, prism_colliders, radial,
    wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, east_asia, facade, falls, france_range, greek, historic as historic_kit, italy,
    japan_roof, jordan, levant as levant_kit, maya, mining, parks, persia,
    rain_forest as rain_forest_kit, stations,
};

mod abbe;
mod abu_qir;
mod alexandria;
mod amarna;
mod assal;
mod bangombe;
mod barotse;
mod bouar;
mod bushveld;
mod cairo;
mod callers;
mod catherine;
mod classical_africa;
mod coast;
mod congo;
mod deffufa;
mod deriba;
mod echoes;
mod gishora;
mod granary;
mod grassland;
mod griots;
mod gulfs;
mod historic;
mod horn;
mod lekhubu;
mod limpopo;
mod linyanti;
mod lofty;
mod lume;
mod maghreb;
mod mares;
mod medieval;
mod mesas;
mod mirages;
mod moons;
mod mudworks;
mod oases;
mod parley;
mod pylons;
mod ramparts;
mod rift;
mod royal_tombs;
mod saltroad;
mod sands;
mod savanna;
mod stelae;
mod stopovers;
mod tazunu;
mod thebes;
mod tides;
mod ylang;
mod zanj;

timefly_landmarks_kit::own_site!();

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    if id == "saint-catherines-monastery" {
        catherine::monastery(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    cairo::build(s, id)
        .or_else(|| alexandria::build(s, id))
        .or_else(|| abu_qir::build(s, id))
        .or_else(|| thebes::build(s, id))
        .or_else(|| royal_tombs::build(s, id))
        .or_else(|| amarna::build(s, id))
        .or_else(|| classical_africa::build(s, id))
        .or_else(|| historic::build(s, id))
        .or_else(|| medieval::build(s, id))
        .or_else(|| horn::build(s, id))
        .or_else(|| moons::build(s, id))
        .or_else(|| sands::build(s, id))
        .or_else(|| grassland::build(s, id))
        .or_else(|| rift::build(s, id))
        .or_else(|| lofty::build(s, id))
        .or_else(|| callers::build(s, id))
        .or_else(|| stopovers::build(s, id))
        .or_else(|| oases::build(s, id))
        .or_else(|| mirages::build(s, id))
        .or_else(|| mesas::build(s, id))
        .or_else(|| echoes::build(s, id))
        .or_else(|| ramparts::build(s, id))
        .or_else(|| mudworks::build(s, id))
        .or_else(|| griots::build(s, id))
        .or_else(|| saltroad::build(s, id))
        .or_else(|| mares::build(s, id))
        .or_else(|| parley::build(s, id))
        .or_else(|| tazunu::build(s, id))
        .or_else(|| deffufa::build(s, id))
        .or_else(|| deriba::build(s, id))
        .or_else(|| bangombe::build(s, id))
        .or_else(|| linyanti::build(s, id))
        .or_else(|| barotse::build(s, id))
        .or_else(|| lekhubu::build(s, id))
        .or_else(|| ylang::build(s, id))
        .or_else(|| lume::build(s, id))
        .or_else(|| granary::build(s, id))
        .or_else(|| assal::build(s, id))
        .or_else(|| abbe::build(s, id))
        .or_else(|| gishora::build(s, id))
        .or_else(|| bouar::build(s, id))
        .or_else(|| pylons::build(s, id))
        .or_else(|| gulfs::build(s, id))
        .or_else(|| stelae::build(s, id))
        .or_else(|| congo::build(s, id))
        .or_else(|| bushveld::build(s, id))
        .or_else(|| tides::build(s, id))
        .or_else(|| limpopo::build(s, id))
        .or_else(|| maghreb::build(s, id))
        .or_else(|| savanna::build(s, id))
        .or_else(|| zanj::build(s, id))
        .or_else(|| coast::build(s, id))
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

/// The mouth of the tomb at `site` in model space, if it is one.
pub fn mouth(site: &str) -> Option<crate::Mouth> {
    royal_tombs::mouth(site)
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
