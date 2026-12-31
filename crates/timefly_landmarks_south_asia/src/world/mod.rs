//! World-site landmark builders (south_asia).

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

mod chitwan;
mod delhi;
mod himal;
mod historic;
mod indus;
mod kaas;
mod konark;
mod lanka;
mod mandirs;
mod rajput;
mod stupas;
mod yogini;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "konark" => konark::konark(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    match id {
        "kaas-plateau" => {
            kaas::flowers(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        "kasara-durbar" => {
            chitwan::lodge(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        "shangchul-mahadev" => {
            chitwan::temple(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        _ => {}
    }
    delhi::build(s, id)
        .or_else(|| yogini::build(s, id))
        .or_else(|| indus::build(s, id))
        .or_else(|| himal::build(s, id))
        .or_else(|| stupas::build(s, id))
        .or_else(|| mandirs::build(s, id))
        .or_else(|| rajput::build(s, id))
        .or_else(|| lanka::build(s, id))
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
