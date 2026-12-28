//! Tiny wildlife resource/component types shared between `timefly_underwater` and
//! `timefly::wildlife` so `timefly_underwater` does not depend on `timefly`.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use std::sync::Weak;
use timefly_core::fauna::haulouts::{HAULOUTS, HauledOut};
use timefly_core::fauna::paddocks::Penned;
use timefly_core::fauna::swimmers::Swimmer;
use timefly_core::region::grid::RegionGrid;
use timefly_core::shore_walk::ShoreWalk;

/// The colonies' spots, the paddocks' herds and the haulouts in the current region (region-local m), worked out once
/// per region: the colonies and herds at once, the haulouts one a frame, as each may search a long shore.
#[derive(Resource, Default)]
pub struct Colonies {
    pub grid: Option<Weak<RegionGrid>>,
    pub spots: Vec<DVec3>,
    pub penned: Vec<Penned>,
    pub haulouts: Vec<HauledOut>,
    /// How many of [`HAULOUTS`] have been looked for.
    pub looked_for: usize,
}

impl Colonies {
    /// The spot of a colony inside the square `half` metres either side of `centre`, if any.
    pub fn in_tile(&self, centre: DVec2, half: f64) -> Option<DVec3> {
        self.spots
            .iter()
            .copied()
            .find(|s| (s.xz() - centre).abs().max_element() <= half)
    }

    /// The paddocks' animals inside the same square.
    pub fn penned_in_tile(&self, centre: DVec2, half: f64) -> Vec<Penned> {
        self.penned
            .iter()
            .copied()
            .filter(|p| (p.at.xz() - centre).abs().max_element() < half)
            .collect()
    }

    /// The leaders of the haulouts' groups inside the same square.
    pub fn hauled_out_in_tile(&self, centre: DVec2, half: f64) -> Vec<DVec3> {
        self.haulouts
            .iter()
            .flat_map(|h| &h.groups)
            .copied()
            .filter(|s| (s.xz() - centre).abs().max_element() < half)
            .collect()
    }

    /// Whether every haulout has been looked for in the region.
    pub fn settled(&self) -> bool {
        self.looked_for >= HAULOUTS.len()
    }
}

/// An animal on its walk in and out of the water.
#[derive(Component, Clone, Debug)]
pub struct Walker {
    pub kind: Swimmer,
    pub walk: ShoreWalk,
    pub seed: u32,
    /// Its size, over its kind's.
    pub scale: f32,
}
