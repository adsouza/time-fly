//! World-site landmark builders (castles).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::facade::{Head, Opening, Wall, bays, column};
pub use timefly_landmarks_kit::world::greek::order::spread;
pub use timefly_landmarks_kit::world::greek::{EARTH, RUBBLE, SCRUB, TIMBER};
pub use timefly_landmarks_kit::world::masonry::{LOW, NIGHT};
pub use timefly_landmarks_kit::world::persia::{LEAF, MUD, PLASTER};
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

mod alamut;
mod beaufort;
mod belem;
mod belvedere;
mod forts;
mod france;
mod garrisons;
mod gulf_forts;
mod ireland;
mod japan;
mod korea_forts;
mod rohtas;
mod sforza;
mod shuri;
mod sindhudurg;
mod tower_of_london;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "goryokaku" => forts::goryokaku(s),
        "citadelle-laferriere" => forts::citadelle_laferriere(s),
        "fort-jesus" => forts::fort_jesus(s),
        "mehrangarh" => forts::mehrangarh(s),
        "krak-des-chevaliers" => forts::krak_des_chevaliers(s),
        "suomenlinna" => forts::suomenlinna(s),
        "malbork" => forts::malbork(s),
        "elmina" => forts::elmina(s),
        "san-felipe-barajas" => forts::san_felipe_barajas(s),
        "fort-denison" => forts::fort_denison(s),
        "fort-santiago" => forts::fort_santiago(s),
        "san-marcos" => forts::san_marcos(s),
        "bellver" => forts::bellver(s),
        "fasil-ghebbi" => forts::fasil_ghebbi(s),
        "el-morro" => forts::el_morro(s),
        "santa-teresa" => forts::santa_teresa(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    if id == "alamut-castle" {
        alamut::castle(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    if id == "beaufort-castle" {
        beaufort::castle(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    if id == "shuri-castle" {
        shuri::castle(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    if id == "rohtas-sohail-gate" {
        rohtas::walls(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    if id == "sindhudurg-fort" || id == "sindhudurg" {
        sindhudurg::fort(s);
        s.m.one_finish_a_colour();
        return Some(());
    }
    let hit = match id {
        "lisbon-belem-tower" => {
            belem::belem_tower(s);
            true
        }
        "milan-sforza-castle" => {
            sforza::sforza_castle(s);
            true
        }
        "london-tower-of-london" => {
            tower_of_london::tower_of_london(s);
            true
        }
        "hwaseong-janganmun" => {
            korea_forts::north_gate(s);
            true
        }
        "namhansanseong-sueojangdae" => {
            korea_forts::command_post(s);
            true
        }
        _ => false,
    };
    if hit {
        s.m.one_finish_a_colour();
        return Some(());
    }
    japan::build(s, id)
        .or_else(|| france::build(s, id))
        .or_else(|| gulf_forts::build(s, id))
        .or_else(|| garrisons::build(s, id))
        .or_else(|| ireland::build(s, id))
        .or_else(|| belvedere::build(s, id))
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
