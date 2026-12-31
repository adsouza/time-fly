//! World-site landmark builders (art).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, masonry, point, prism, prism_colliders, radial,
    wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, east_asia, facade, falls, france_range, greek, historic as historic_kit, italy,
    japan_roof, jordan, levant as levant_kit, maya, mining, parks as parks_kit, persia,
    rain_forest as rain_forest_kit, stations,
};

mod architecture;
mod climbing_fish;
mod parks;
mod river_run;
mod rock_art;
mod theme_parks;
mod vessel;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "cctv-headquarters" => architecture::cctv_headquarters(s),
        "tjibaou-centre" => architecture::tjibaou_centre(s),
        "mac-niteroi" => architecture::mac_niteroi(s),
        "guggenheim-bilbao" => architecture::guggenheim_bilbao(s),
        "zeitz-mocaa" => architecture::zeitz_mocaa(s),
        "habitat-67" => architecture::habitat_67(s),
        "fallingwater" => architecture::fallingwater(s),
        "heydar-aliyev-centre" => architecture::heydar_aliyev_centre(s),
        "louvre-abu-dhabi" => architecture::louvre_abu_dhabi(s),
        "qatar-national-museum" => architecture::qatar_national_museum(s),
        "twa-flight-center" => architecture::twa_flight_center(s),
        "casa-mila" => architecture::casa_mila(s),
        "masp" => architecture::masp(s),
        "dhaka-parliament" => architecture::dhaka_parliament(s),
        "bibliotheca-alexandrina" => architecture::bibliotheca_alexandrina(s),
        "elbphilharmonie" => architecture::elbphilharmonie(s),
        _ => return false,
    }
    true
}

fn build_direct_1(s: &mut Site, id: &str) -> bool {
    match id {
        "gardens-by-the-bay" => parks::gardens_by_the_bay(s),
        "park-guell" => parks::park_guell(s),
        "high-line" => parks::high_line(s),
        "ibirapuera" => parks::ibirapuera(s),
        "chapultepec" => parks::chapultepec(s),
        "kirstenbosch" => parks::kirstenbosch(s),
        "al-azhar" => parks::al_azhar(s),
        "kenrokuen" => parks::kenrokuen(s),
        "butchart" => parks::butchart(s),
        "summer-palace" => parks::summer_palace(s),
        "la-villette" => parks::la_villette(s),
        "keukenhof" => parks::keukenhof(s),
        "sydney-garden" => parks::sydney_garden(s),
        "majorelle" => parks::majorelle(s),
        "cosmic-speculation" => parks::cosmic_speculation(s),
        "parque-amor" => parks::parque_amor(s),
        _ => return false,
    }
    true
}

fn build_direct_2(s: &mut Site, id: &str) -> bool {
    match id {
        "disneyland-matterhorn" => theme_parks::disneyland_matterhorn(s),
        "epcot-sphere" => theme_parks::epcot_sphere(s),
        "islands-coaster" => theme_parks::islands_coaster(s),
        "disneysea-volcano" => theme_parks::disneysea_volcano(s),
        "efteling-entrance" => theme_parks::efteling_entrance(s),
        "tivoli-flyer" => theme_parks::tivoli_flyer(s),
        "ferrari-world" => theme_parks::ferrari_world(s),
        "lotte-adventure" => theme_parks::lotte_adventure(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    vessel::build(s, id)
        .or_else(|| rock_art::build(s, id))
        .or_else(|| climbing_fish::build(s, id))
        .or_else(|| river_run::build(s, id))
}

pub fn build_direct(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site::new(lod, phase, id.starts_with("crossing-"));
    let _ = ends;
    if build_direct_0(&mut s, id) || build_direct_1(&mut s, id) || build_direct_2(&mut s, id) {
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
