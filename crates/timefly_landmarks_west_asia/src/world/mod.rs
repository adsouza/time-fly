//! World-site landmark builders (west_asia).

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
    anatolia as anatolia_kit, east_asia, facade, falls, france_range, greek,
    historic as historic_kit, italy, japan_roof, jordan as jordan_kit, levant as levant_kit, maya,
    mining, parks, persia as persia_kit, rain_forest as rain_forest_kit, stations,
};

mod alborz;
mod anadolu;
mod anatolia;
mod arabia;
mod arwa;
mod barjeel;
mod beylik;
mod catalhoyuk;
mod caucasus;
mod damascus;
mod decapolis;
mod dilmun;
mod esnaf;
mod gulf;
mod hattusa;
mod hejaz;
mod isfahan;
mod jordan;
mod kavir;
mod kilim;
mod levant;
mod magan;
mod mesopotamia;
mod outpost;
mod persia;
mod phoenicia;
mod qamariya;
mod rafidain;
mod simurgh;
mod sycamore;
mod tandir;
mod taurus;
mod wahidi;
mod yazd;
mod zagros;
mod zeytin;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "umayyad" => damascus::umayyad_precinct(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    yazd::build(s, id)
        .or_else(|| damascus::build(s, id))
        .or_else(|| mesopotamia::build(s, id))
        .or_else(|| hattusa::build(s, id))
        .or_else(|| catalhoyuk::build(s, id))
        .or_else(|| isfahan::build(s, id))
        .or_else(|| anatolia::build(s, id))
        .or_else(|| persia::build(s, id))
        .or_else(|| levant::build(s, id))
        .or_else(|| jordan::build(s, id))
        .or_else(|| arabia::build(s, id))
        .or_else(|| gulf::build(s, id))
        .or_else(|| caucasus::build(s, id))
        .or_else(|| dilmun::build(s, id))
        .or_else(|| barjeel::build(s, id))
        .or_else(|| tandir::build(s, id))
        .or_else(|| zeytin::build(s, id))
        .or_else(|| kilim::build(s, id))
        .or_else(|| esnaf::build(s, id))
        .or_else(|| beylik::build(s, id))
        .or_else(|| anadolu::build(s, id))
        .or_else(|| taurus::build(s, id))
        .or_else(|| kavir::build(s, id))
        .or_else(|| alborz::build(s, id))
        .or_else(|| zagros::build(s, id))
        .or_else(|| simurgh::build(s, id))
        .or_else(|| magan::build(s, id))
        .or_else(|| arwa::build(s, id))
        .or_else(|| wahidi::build(s, id))
        .or_else(|| qamariya::build(s, id))
        .or_else(|| sycamore::build(s, id))
        .or_else(|| outpost::build(s, id))
        .or_else(|| phoenicia::build(s, id))
        .or_else(|| decapolis::build(s, id))
        .or_else(|| rafidain::build(s, id))
        .or_else(|| hejaz::build(s, id))
}

pub fn build_direct(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site::new(lod, phase, id.starts_with("crossing-"));
    let _ = ends;
    if build_direct_0(&mut s, id) {
        return Some(s.0.m);
    }
    None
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
    build_direct(id, phase, ends, lod).or_else(|| build_fallback(id, phase, ends, lod))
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
