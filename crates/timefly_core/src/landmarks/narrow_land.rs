//! Narrow land (renders, 2026-12-10): ground the region's terrain cannot draw because it is
//! narrower than the terrain's texels (293 m apart across a region). The Afsluitdijk, a dike
//! about 90 m wide across 30 km of water, drew as a line of separate tan dots; Roosevelt
//! Island, 240 m wide in the East River, did not draw at all, its two channels running together
//! under the Queensboro Bridge. The harbour shores ([`crate::hydrology::coastmask`]) hold them
//! as land, but a texel only reads land where its centre falls on it.
//!
//! Each strip is drawn instead as a model standing on the water, from a cited table
//! (`data/landmarks/narrow_land.json`) in the landmark table's own form: a dike as a
//! `causeway` along its crest, a slim island as an `abbey_mount` rock with no buildings. They
//! are not named landmarks: rank 0 ([`GENERIC_RANK`]), group [`GROUP`], and they don't caption.

use super::table::{self, Entry, GENERIC_RANK, GroundKind};
use std::sync::LazyLock;

/// The landmark group the strips draw in.
pub const GROUP: &str = "narrow-land";

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    include_str!("../../../../data/landmarks/narrow_land.json")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    table::Table::parse_generic(shipped_text()).expect("the shipped narrow land table validates")
});

/// The shipped strips of narrow land, as landmark entries.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is a strip of narrow land.
pub fn is_narrow_land(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP && entry.ground.kind == GroundKind::Fixed
}

#[cfg(test)]
#[path = "narrow_land_tests.rs"]
mod tests;
