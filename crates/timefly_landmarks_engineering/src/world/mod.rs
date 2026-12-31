//! World-site landmark builders (engineering).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::anatolia::arch;
pub use timefly_landmarks_kit::world::facade::{Head, Opening, Wall, bays, column};
pub use timefly_landmarks_kit::world::france_range::{Range, Top, Walls};
pub use timefly_landmarks_kit::world::greek::order::spread;
pub use timefly_landmarks_kit::world::greek::{EARTH, RUBBLE, SCRUB, TIMBER};
pub use timefly_landmarks_kit::world::masonry::LOW;
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, masonry, point, prism, prism_colliders, radial,
    wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, east_asia, facade, falls, france_range, greek, historic as historic_kit, italy,
    japan_roof, jordan, levant as levant_kit, maya, mining, parks, persia,
    rain_forest as rain_forest_kit, stations as stations_kit,
};

mod arc_et_senans;
mod arromanches;
mod cordouan;
mod crossings;
mod dujiangyan;
mod fonserannes_locks;
mod grand_central;
mod high_level;
mod long_bien;
mod narrow_gauge;
mod oil_rigs;
#[cfg(test)]
mod oil_rigs_tests;
mod santa_justa;
mod shushtar;
mod st_pancras;
mod stations;
mod towers;
mod veresk;

timefly_landmarks_kit::own_site!();

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "sutro-tower" => towers::sutro_tower(s),
        "canton-tower" => towers::canton_tower(s),
        "shukhov" => towers::shukhov(s),
        "berlin-fernsehturm" => towers::berlin_fernsehturm(s),
        "zizkov" => towers::zizkov(s),
        "milad" => towers::milad(s),
        "tashkent-tv" => towers::tashkent_tv(s),
        "lotus-tower" => towers::lotus_tower(s),
        "hillbrow" => towers::hillbrow(s),
        "cairo-tower" => towers::cairo_tower(s),
        "auckland-sky-tower" => towers::auckland_sky_tower(s),
        "telstra-tower" => towers::telstra_tower(s),
        "torre-entel" => towers::torre_entel(s),
        "montjuic-tower" => towers::montjuic_tower(s),
        "n-seoul" => towers::n_seoul(s),
        "riga-tv" => towers::riga_tv(s),
        _ => return false,
    }
    true
}

fn build_direct_1(s: &mut Site, id: &str) -> bool {
    match id {
        "mumbai-terminus" => stations::mumbai_terminus(s),
        "liege-guillemins" => stations::liege_guillemins(s),
        "grand-central" => stations::grand_central(s),
        "antwerpen-centraal" => stations::antwerpen_centraal(s),
        "kanazawa" => stations::kanazawa(s),
        "st-pancras" => stations::st_pancras(s),
        "helsinki" => stations::helsinki(s),
        "flinders-street" => stations::flinders_street(s),
        "dunedin" => stations::dunedin(s),
        "luz" => stations::luz(s),
        "retiro-mitre" => stations::retiro_mitre(s),
        "haydarpasa" => stations::haydarpasa(s),
        "marrakesh" => stations::marrakesh(s),
        "la-union" => stations::la_union(s),
        "tokyo-station" => stations::tokyo_station(s),
        "kuala-lumpur" => stations::kuala_lumpur(s),
        _ => return false,
    }
    true
}

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let hit = match id {
        "lisbon-elevador-de-santa-justa" => {
            santa_justa::santa_justa(s);
            true
        }
        "long-bien-bridge" => {
            long_bien::long_bien(s, ends);
            true
        }
        "edmonton-high-level-bridge" => {
            high_level::bridge(s, ends);
            true
        }
        "arromanches-mulberry" => {
            arromanches::harbour(s);
            true
        }
        "cordouan-lighthouse" => {
            cordouan::light(s);
            true
        }
        "fonserannes-locks" => {
            fonserannes_locks::flight(s);
            true
        }
        "arc-et-senans-saltworks" => {
            arc_et_senans::works(s);
            true
        }
        _ => false,
    };
    if hit {
        s.m.one_finish_a_colour();
        return Some(());
    }
    match id {
        "veresk-bridge" => veresk::bridge(s),
        "shushtar-band-e-kaisar" => shushtar::weir(s),
        "shushtar-water-mills" => shushtar::mills(s),
        "dujiangyan-fish-mouth" => dujiangyan::fish_mouth(s),
        "batasia-loop" => narrow_gauge::batasia(s),
        "kanoh-bridge" => narrow_gauge::kanoh(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub fn build_direct(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site::new(lod, phase, id.starts_with("crossing-"));
    if id.starts_with("crossing-") {
        crossings::build(&mut s, id, ends)?;
        return Some(s.0.m);
    }
    if oil_rigs::build(&mut s, id) {
        return Some(s.0.m);
    }
    if build_direct_0(&mut s, id) || build_direct_1(&mut s, id) {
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

pub fn replaces_track(key: [[i32; 2]; 2]) -> bool {
    narrow_gauge::TRACKS.contains(&key)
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
