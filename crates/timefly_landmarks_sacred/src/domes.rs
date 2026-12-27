//! Domed buildings raised from their surveyed parts: Hagia Sophia and St Paul's Cathedral.

pub use timefly_landmarks_kit::surveyed_parts::{
    BRICK, Era, FAR_MIN_HEIGHT_M, FAR_MIN_M2, Feature, Finish, GILT, LEAD, Part, Roof, SITES,
    STONE, Site, Span, Walls, part,
};

use crate::models::{Lod, Model};
use timefly_core::landmarks::params::sites::SiteYear;

/// Params: `site`, `year` (the stage's own: which parts stand and the walls' colour).
pub fn surveyed_parts(st: &SiteYear, lod: Lod) -> Option<Model> {
    let site = Site::named(&st.site)?;
    surveyed(&st.site, site.at(st.year), lod)
}

/// The surveyed site `name` in `era`.
pub(super) fn surveyed(name: &str, era: Era, lod: Lod) -> Option<Model> {
    if name == "hagia-sophia" {
        return super::hagia_sophia::build(era, lod);
    }
    let walls = era.walls();
    let mut m = Model::default();
    let hollow = lod != Lod::Far && era.has(Feature::WrenInterior);
    if hollow {
        super::st_pauls::build(&mut m, era, walls, lod);
    }
    for (i, p) in era.parts() {
        if hollow && super::st_pauls::replaces(i) {
            continue;
        }
        if lod == Lod::Far && p.area() < FAR_MIN_M2 && (p.top_m - p.base_m) < FAR_MIN_HEIGHT_M {
            continue;
        }
        let colour = match p.finish {
            Finish::Walls => walls,
            Finish::Lead => LEAD,
            Finish::Stone => STONE,
            Finish::Brick => BRICK,
            Finish::Gilt => GILT,
        };
        part(&mut m, p, colour, lod);
    }
    (!m.colliders.is_empty()).then_some(m)
}

#[cfg(test)]
#[path = "domes_tests.rs"]
mod tests;
