//! World-site landmark builders (sacred).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::facade::{Head, Opening, Wall, bays, column};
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

mod brasilia_cathedral;
mod churches;
mod cordoba;
mod florence;
mod hanoi_sacred;
mod hassan_ii;
mod lotus;
mod monastery;
mod mosques;
mod pisa;
mod sedlec;
mod shah_mosque;
mod sistine;
mod temples;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "hallgrimskirkja" => churches::hallgrimskirkja(s),
        "las-lajas" => churches::las_lajas(s),
        "kizhi" => churches::kizhi(s),
        "florence-duomo" => churches::florence_duomo(s),
        "yamoussoukro" => churches::yamoussoukro(s),
        "cologne-cathedral" => churches::cologne_cathedral(s),
        "maringa-cathedral" => churches::maringa_cathedral(s),
        "saint-joseph-oratory" => churches::saint_joseph_oratory(s),
        "paoay-church" => churches::paoay_church(s),
        "good-shepherd-tekapo" => churches::good_shepherd_tekapo(s),
        "saint-mary-tokyo" => churches::saint_mary_tokyo(s),
        "saint-mary-sydney" => churches::saint_mary_sydney(s),
        "saint-mary-sf" => churches::saint_mary_sf(s),
        "ronchamp" => churches::ronchamp(s),
        "georgetown-cathedral" => churches::georgetown_cathedral(s),
        "voto-nacional" => churches::voto_nacional(s),
        _ => return false,
    }
    true
}

fn build_direct_1(s: &mut Site, id: &str) -> bool {
    match id {
        "samarra" => mosques::samarra(s),
        "kailasa-ellora" => temples::kailasa_ellora(s),
        "wat-arun" => temples::wat_arun(s),
        "sheikh-zayed" => mosques::sheikh_zayed(s),
        "faisal" => mosques::faisal(s),
        "meenakshi" => temples::meenakshi(s),
        "kinkaku-ji" => temples::kinkaku_ji(s),
        "xian-mosque" => mosques::xian_mosque(s),
        "kiyomizu" => temples::kiyomizu(s),
        "qufu" => temples::qufu(s),
        "omar-ali" => mosques::omar_ali(s),
        "istiqlal" => mosques::istiqlal(s),
        "hanging-temple" => temples::hanging_temple(s),
        "bulguksa" => temples::bulguksa(s),
        "ibn-tulun" => mosques::ibn_tulun(s),
        "touba" => mosques::touba(s),
        _ => return false,
    }
    true
}

fn build_direct_2(s: &mut Site, id: &str) -> bool {
    match id {
        "ulun-danu" => temples::ulun_danu(s),
        "selimiye" => mosques::selimiye(s),
        "philae" | "philae-original" => temples::philae(s),
        "hatshepsut" => temples::hatshepsut(s),
        "cordoba" => mosques::cordoba(s),
        "jama-masjid" => mosques::jama_masjid(s),
        "bacchus" => temples::bacchus(s),
        "inscriptions" => temples::inscriptions(s),
        "west-sumatra" => mosques::west_sumatra(s),
        "bobo-dioulasso" => mosques::bobo_dioulasso(s),
        "paro-taktsang" => temples::paro_taktsang(s),
        "concordia" => temples::concordia(s),
        "shah-isfahan" => shah_mosque::shah_mosque(s),
        "hassan-ii" => hassan_ii::hassan_ii(s),
        "lotus-temple" => lotus::lotus_temple(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    let hit = match id {
        "one-pillar-pagoda" => {
            hanoi_sacred::one_pillar(s);
            true
        }
        "pisa-campo-dei-miracoli" => {
            pisa::campo_dei_miracoli(s);
            true
        }
        "st-josephs-cathedral-hanoi" => {
            hanoi_sacred::st_josephs(s);
            true
        }
        _ => false,
    };
    if hit {
        s.m.one_finish_a_colour();
        return Some(());
    }
    sistine::build(s, id)
        .or_else(|| sedlec::build(s, id))
        .or_else(|| brasilia_cathedral::build(s, id))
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

/// A Cistercian abbey of the monasteries' table (`monastery`).
pub fn abbey(p: &timefly_core::landmarks::params::monuments::Monastery, lod: Lod) -> Option<Model> {
    let mut s = Site::new(lod, None, false);
    monastery::draw(&mut s, p)?;
    Some(s.0.m)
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
