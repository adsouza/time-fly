//! World-site landmark builders (southeast_asia).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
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

mod angkor;
mod atolls;
mod chill;
mod crags;
mod hanoi;
mod historic;
mod khmer_cham;
mod moana;
mod mossy;
mod nusantara;
mod pines;
mod pyu;
mod rain_forest;
mod siam_viet;
mod summits;
mod windy;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "ta-prohm" => angkor::ta_prohm(s),
        "bayon" => angkor::bayon(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    if id == "sri-ksetra-bawbawgyi" {
        pyu::bawbawgyi(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    hanoi::build(s, id)
        .or_else(|| khmer_cham::build(s, id))
        .or_else(|| siam_viet::build(s, id))
        .or_else(|| nusantara::build(s, id))
        .or_else(|| moana::build(s, id))
        .or_else(|| atolls::build(s, id))
        .or_else(|| chill::build(s, id))
        .or_else(|| mossy::build(s, id))
        .or_else(|| windy::build(s, id))
        .or_else(|| pines::build(s, id))
        .or_else(|| summits::build(s, id))
        .or_else(|| crags::build(s, id))
        .or_else(|| rain_forest::build(s, id))
        .or_else(|| historic::build(s, id))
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
