//! World-site landmark builders (civic).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::facade::{Head, Opening, Wall, bays, column};
pub use timefly_landmarks_kit::world::masonry::LOW;
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, masonry, point, prism, prism_colliders, radial,
    wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, east_asia, facade, falls, france_range, greek, historic as historic_kit, italy,
    japan_roof, jordan, knights, levant as levant_kit, limbs, maya, mining, parks, persia,
    rain_forest as rain_forest_kit, stations,
};
const TURF: Colour = [112, 134, 78];

mod armory;
mod beit_al_ajaib;
mod biodome;
mod buckingham;
mod campuses;
mod central_park;
mod city;
mod colleges;
mod great_court;
mod intrepid;
mod ny_pools;
mod reichstag;
mod riverbank;
mod thiepval;
mod waterloo;
mod white_house;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "oxford-radcliffe" => campuses::oxford_radcliffe(s),
        "virginia-lawn" => campuses::virginia_lawn(s),
        "unam-library" => campuses::unam_library(s),
        "boya-pagoda" => campuses::boya_pagoda(s),
        "cape-town-hall" => campuses::cape_town_hall(s),
        "coimbra-palace" => campuses::coimbra_palace(s),
        "sydney-quad" => campuses::sydney_quad(s),
        "stanford-quad" => campuses::stanford_quad(s),
        "kings-cambridge" => colleges::kings_cambridge(s),
        "princeton-college" => colleges::princeton_college(s),
        "moscow-university" => colleges::moscow_university(s),
        "caracas-aula" => colleges::caracas_aula(s),
        "mumbai-fort" => colleges::mumbai_fort(s),
        "otago-clocktower" => colleges::otago_clocktower(s),
        "curzon-hall" => colleges::curzon_hall(s),
        "glasgow-gilmorehill" => colleges::glasgow_gilmorehill(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    let hit = match id {
        "beit-al-ajaib" => {
            beit_al_ajaib::beit_al_ajaib(s);
            true
        }
        "montreal-biodome-de-montreal" => {
            biodome::biodome(s);
            true
        }
        "london-buckingham-palace" => {
            buckingham::buckingham_palace(s);
            true
        }
        "washingtondc-white-house" => {
            white_house::white_house(s);
            true
        }
        "thiepval-memorial" => {
            thiepval::arch(s);
            true
        }
        _ => false,
    };
    if hit {
        s.m.one_finish_a_colour();
        return Some(());
    }
    waterloo::build(s, id)
        .or_else(|| intrepid::build(s, id))
        .or_else(|| ny_pools::build(s, id))
        .or_else(|| riverbank::build(s, id))
        .or_else(|| central_park::build(&mut s.0, id))
        .or_else(|| city::brick_apartments::build(s, id))
        .or_else(|| city::build(s, id))
}

/// A castle-like armory of the armories' table (`armory`).
pub fn armory(p: &timefly_core::landmarks::params::armory::Armory, lod: Lod) -> Model {
    let mut s = Site::new(lod, None, false);
    armory::draw(&mut s, p);
    s.0.m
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

    pub(super) use timefly_landmarks_kit::test_models::occupied;
    use timefly_landmarks_kit::test_models::world_site;
}
