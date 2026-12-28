//! Ordinary city buildings drawn from their own survey (`data/landmarks/city_buildings.json`).
//!
//! The mapped footprints ([`crate::settlement::city::skyline`]) give a building its plan and the
//! height of each part, and its wall comes from the city's mix. A building whose looks are far from
//! that mix (a brick apartment tower with balconies among the glass) gets a model of its own here
//! instead. It stands on its footprint as a landmark does, so the mapped building gives way.
//!
//! They are not named landmarks: rank 0 ([`GENERIC_RANK`]), group [`GROUP`], and they don't
//! caption.

use super::table::{self, Entry, GENERIC_RANK};
use std::sync::LazyLock;

/// The landmark group the buildings draw in.
pub const GROUP: &str = "city-buildings";

/// The shipped table's text.
pub fn shipped_text() -> &'static str {
    include_str!("../../../../data/landmarks/city_buildings.json")
}

static SHIPPED: LazyLock<table::Table> = LazyLock::new(|| {
    table::Table::parse_generic(shipped_text()).expect("the shipped city buildings validate")
});

/// The shipped city buildings, as landmark entries.
pub fn shipped() -> &'static table::Table {
    &SHIPPED
}

/// Whether `entry` is one of the city buildings.
pub fn is_city_building(entry: &Entry) -> bool {
    entry.rank == GENERIC_RANK && entry.group == GROUP
}

#[cfg(test)]
#[path = "city_buildings_tests.rs"]
mod tests;
