//! Thin facade dispatching world-site landmark builders across the fourteen regional and thematic crates.
//!
//! Site-specific geometry lives in the six thematic crates (`timefly_landmarks_{castles,mines,
//! sacred,art,engineering,civic}`) and eight regional crates (`timefly_landmarks_{frangistan,
//! west_asia,central_asia,africa,south_asia,east_asia,southeast_asia,americas}`), sharing types
//! and helpers via `timefly_landmarks_kit`.

use super::models::{Lod, Model};
use timefly_core::landmarks::params::monuments::Monastery;

use timefly_landmarks_africa::world as africa;
use timefly_landmarks_americas::world as americas;
use timefly_landmarks_art::world as art;
use timefly_landmarks_castles::world as castles;
use timefly_landmarks_central_asia::world as central_asia;
use timefly_landmarks_civic::world as civic;
use timefly_landmarks_east_asia::world as east_asia;
use timefly_landmarks_engineering::world as engineering;
use timefly_landmarks_frangistan::world as frangistan;
use timefly_landmarks_mines::world as mines;
use timefly_landmarks_sacred::world as sacred;
use timefly_landmarks_south_asia::world as south_asia;
use timefly_landmarks_southeast_asia::world as southeast_asia;
use timefly_landmarks_west_asia::world as west_asia;

#[cfg(test)]
mod montreal_bridge_tests;
#[cfg(test)]
mod tests;

/// Build a world site by id, checking direct builders before fallbacks to preserve precedence.
pub(super) fn build(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    castles::build_direct(id, phase, ends, lod)
        .or_else(|| engineering::build_direct(id, phase, ends, lod))
        .or_else(|| sacred::build_direct(id, phase, ends, lod))
        .or_else(|| art::build_direct(id, phase, ends, lod))
        .or_else(|| civic::build_direct(id, phase, ends, lod))
        .or_else(|| west_asia::build_direct(id, phase, ends, lod))
        .or_else(|| central_asia::build_direct(id, phase, ends, lod))
        .or_else(|| south_asia::build_direct(id, phase, ends, lod))
        .or_else(|| southeast_asia::build_direct(id, phase, ends, lod))
        .or_else(|| castles::build_fallback(id, phase, ends, lod))
        .or_else(|| mines::build_fallback(id, phase, ends, lod))
        .or_else(|| sacred::build_fallback(id, phase, ends, lod))
        .or_else(|| civic::build_fallback(id, phase, ends, lod))
        .or_else(|| east_asia::build_fallback(id, phase, ends, lod))
        .or_else(|| west_asia::build_fallback(id, phase, ends, lod))
        .or_else(|| central_asia::build_fallback(id, phase, ends, lod))
        .or_else(|| africa::build_fallback(id, phase, ends, lod))
        .or_else(|| americas::build_fallback(id, phase, ends, lod))
        .or_else(|| south_asia::build_fallback(id, phase, ends, lod))
        .or_else(|| southeast_asia::build_fallback(id, phase, ends, lod))
        .or_else(|| frangistan::build_fallback(id, phase, ends, lod))
        .or_else(|| art::build_fallback(id, phase, ends, lod))
        .or_else(|| engineering::build_fallback(id, phase, ends, lod))
}

/// A generic Cistercian abbey (`timefly_landmarks_sacred::world::monastery`).
pub(super) fn abbey(p: &Monastery, lod: Lod) -> Option<Model> {
    sacred::abbey(p, lod)
}

/// The mouth of the mine or the tomb at `site` in model space, if it is one.
pub(super) fn mouth(site: &str) -> Option<super::Mouth> {
    mines::mouth(site).or_else(|| africa::mouth(site))
}

/// Whether `site` is a mine with a way in.
pub(super) fn is_mine(site: &str) -> bool {
    mines::mouth(site).is_some()
}

/// Whether the mapped railway edge from `a` to `b` (latitude, longitude) lies in a mine, across its
/// yard or on a mountain railway's model, which have their own rails.
pub(super) fn replaces_track(a: [f64; 2], b: [f64; 2]) -> bool {
    let mut key = [a, b].map(|p| [p[1], p[0]].map(|v| (v * 1e5).round() as i32));
    key.sort_unstable();
    mines::replaces_track(key) || engineering::replaces_track(key)
}
