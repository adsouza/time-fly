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
//!
//! A `narrow_island` also carries what stands on it: the core knows its shore, so mapped
//! buildings are kept on it and stand on its ground ([`island_ground_m`]). Ellis Island's halls
//! stood in the harbour at every stop from 1900, with one or two humps of land or none among them
//! (Tony, 2026-12-23). Such an island is kept out of the terrain
//! ([`crate::hydrology::made_land`], made in 9999), so no hump comes up through it.

use super::Placed;
use super::params::Params;
use super::table::{self, Entry, GENERIC_RANK, GroundKind};
use bevy_math::DVec2;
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

/// Whether `placed` is an island that carries the buildings mapped on it.
pub fn is_island(placed: &Placed) -> bool {
    matches!(placed.stage.params, Params::NarrowIsland(_))
}

/// The height (m above the sea) of the island `placed` at region-local `p`: `None` off its shore,
/// or for any other landmark.
pub fn island_ground_m(placed: &Placed, p: DVec2) -> Option<f32> {
    let Params::NarrowIsland(island) = &placed.stage.params else {
        return None;
    };
    let d = p - placed.centre;
    let (x, z) = (d.dot(placed.axis), d.dot(placed.axis.perp()));
    let shore = &island.shore_m;
    let mut inside = false;
    for (i, a) in shore.iter().enumerate() {
        let b = shore[(i + 1) % shore.len()];
        let ([ax, az], [bx, bz]) = (a.map(f64::from), b.map(f64::from));
        if (az > z) != (bz > z) && x < ax + (bx - ax) * (z - az) / (bz - az) {
            inside = !inside;
        }
    }
    inside.then(|| placed.ground().1.unwrap_or(0.) as f32 + island.height_m)
}

#[cfg(test)]
#[path = "narrow_land_tests.rs"]
mod tests;
