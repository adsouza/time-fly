//! What the polar night shows: where it is dark ([`polar`]), where the auroras stand
//! ([`aurora`]) and the stars of the date ([`stars`]).
//!
//! The rest of the game's regions are always in daylight; those beyond the polar circles are
//! always in night (the owner's ruling, 2026-12-28), so the auroras and the stars show there.

pub mod aurora;
pub mod polar;
pub mod stars;
