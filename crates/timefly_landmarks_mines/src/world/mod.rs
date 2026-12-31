//! World-site landmark builders (mines).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::east_asia::eased;
pub use timefly_landmarks_kit::world::facade::{Head, Opening, Wall, bays, column};
pub use timefly_landmarks_kit::world::france_range::{Range, Top, Walls};
pub use timefly_landmarks_kit::world::greek::TIMBER;
pub use timefly_landmarks_kit::world::greek::order::spread;
pub use timefly_landmarks_kit::world::masonry::{BUFF, FIRED, FLAGS, LOW, NIGHT};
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

mod falun;
mod gunkanjima;
mod hallstatt;
mod iwami_ginzan;
mod khewra;
mod llechwedd;
mod loos;
mod naica;
mod old_timers;
mod pommery;
mod potosi;
mod qanat;
mod sado;
mod salt_cathedral;
mod sawahlunto;
mod spiennes;
mod st_elijah;
mod turda;
mod wieliczka;
mod zollverein;

timefly_landmarks_kit::own_site!();

fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    match id {
        "loos-slag-heaps" => {
            loos::heaps(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        "hashima-island" => {
            gunkanjima::island(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        "sado-doyu-no-warito" => {
            sado::split(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        "sawahlunto-silos" => {
            sawahlunto::silos(s);
            s.m.one_finish_a_colour();
            return Some(());
        }
        _ => {}
    }
    salt_cathedral::build(s, id)
        .or_else(|| wieliczka::build(s, id))
        .or_else(|| turda::build(s, id))
        .or_else(|| hallstatt::build(s, id))
        .or_else(|| old_timers::build(s, id))
        .or_else(|| st_elijah::build(s, id))
        .or_else(|| naica::build(s, id))
        .or_else(|| llechwedd::build(s, id))
        .or_else(|| potosi::build(s, id))
        .or_else(|| zollverein::build(s, id))
        .or_else(|| falun::build(s, id))
        .or_else(|| khewra::build(s, id))
        .or_else(|| iwami_ginzan::build(s, id))
        .or_else(|| pommery::build(s, id))
        .or_else(|| spiennes::build(s, id))
        .or_else(|| qanat::build(s, id))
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

pub fn mouth(site: &str) -> Option<crate::Mouth> {
    match site {
        salt_cathedral::ID => Some(salt_cathedral::mouth()),
        wieliczka::ID => Some(wieliczka::mouth()),
        turda::ID => Some(turda::mouth()),
        hallstatt::ID => Some(hallstatt::mouth()),
        old_timers::ID => Some(old_timers::mouth()),
        st_elijah::ID => Some(st_elijah::mouth()),
        naica::ID => Some(naica::mouth()),
        llechwedd::ID => Some(llechwedd::mouth()),
        potosi::ID => Some(potosi::mouth()),
        khewra::ID => Some(khewra::mouth()),
        iwami_ginzan::ID => Some(iwami_ginzan::mouth()),
        pommery::ID => Some(pommery::mouth()),
        spiennes::ID => Some(spiennes::mouth()),
        qanat::ID => Some(qanat::mouth()),
        _ => None,
    }
}

pub fn replaces_track(key: [[i32; 2]; 2]) -> bool {
    hallstatt::TRACKS.contains(&key)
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
