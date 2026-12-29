//! The trees along the cities' streets, drawn, swayed and flown into like every other tree.
//!
//! The settlement tiles place them (`timefly_settlement::street_trees`), often after the
//! plants' own tile is drawn. [`PlantTiles::replant`] draws such a tile again with the street trees
//! over it added to its own, and once more when the settlement tile comes or goes.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::thinning::thin_unit;
use super::tiles::{PlantAssets, PlantSettings, PlantTiles, TileKey};
use crate::scene::PlantView;
use crate::settlement::{SettlementTiles, StreetTree};
use timefly_core::region::biome::{BiomeClass, VegetationEra, vegetation_era};
use timefly_core::settlement::city::street_trees::StreetTreeKind;
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};
use timefly_core::vegetation::mix::GALLERY_BIOME;
use timefly_core::vegetation::place::Plant;

/// The plant tiles drawn again in a frame at most, the nearest first.
const TILES_PER_FRAME: usize = if cfg!(target_arch = "wasm32") { 2 } else { 8 };
/// A street tree's thinning fraction is at most this: a row of trees with some missing would
/// show from afar.
const THIN_LAST: f32 = 0.01;
/// How far (m) a trunk's foot stands in its bed.
const SUNK_M: f64 = 0.08;

/// Where a plant tile's street trees are from.
#[derive(Clone, Debug, Default)]
pub(super) struct Streets {
    /// The entities of the settlement tiles over it with street detail.
    from: Vec<Entity>,
    /// The tile's plants without its street trees, where it has any.
    own: Option<Arc<[Plant]>>,
}

/// The placed tree tiles whose street trees have come or gone, the nearest to `camera` first: at
/// most a frame's worth, each with the settlement tiles over it now.
pub(super) fn stale_tiles(
    tiles: &PlantTiles,
    settlements: &SettlementTiles,
    camera: DVec3,
) -> Vec<(TileKey, Vec<Entity>)> {
    let mut stale: Vec<(f64, TileKey, Vec<Entity>)> = tiles
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree)
        .filter_map(|t| {
            let rect = t.key.rect();
            let over = settlements.streets_over(&rect);
            let from = over.map(|s| s.entity).collect::<Vec<_>>();
            (from != t.streets.from).then(|| (t.nearest_m(camera), t.key, from))
        })
        .collect();
    stale.sort_by(|a, b| a.0.total_cmp(&b.0));
    let nearest = stale.into_iter().take(TILES_PER_FRAME);
    nearest.map(|(_, key, from)| (key, from)).collect()
}

/// The street trees in the plant tile `key`, as plants of `era`.
fn trees_in(settlements: &SettlementTiles, key: TileKey, era: VegetationEra) -> Vec<Plant> {
    let rect = key.rect();
    settlements
        .streets_over(&rect)
        .flat_map(|s| s.street_trees(&rect))
        .map(|t| plant_of(t, era))
        .collect()
}

fn plant_of(t: &StreetTree, era: VegetationEra) -> Plant {
    Plant {
        kind: match t.kind {
            StreetTreeKind::Broadleaf => PlantKind::BroadleafTree,
            StreetTreeKind::Ginkgo => PlantKind::Ginkgo,
            StreetTreeKind::Palm => PlantKind::Palm,
            StreetTreeKind::Eucalyptus => PlantKind::Eucalyptus,
            StreetTreeKind::Cherry => PlantKind::CherryTree,
            StreetTreeKind::Jacaranda => PlantKind::Jacaranda,
        },
        local_m: t.at.as_dvec3() - DVec3::Y * SUNK_M,
        height_m: t.height,
        yaw: (t.seed >> 8) as f32 / (1u32 << 24) as f32 * std::f32::consts::TAU,
        seed: lasting_seed(t.seed),
        biome: match t.biome {
            // Watered, whatever the land round the city wears.
            BiomeClass::HotDesert | BiomeClass::ColdDesert | BiomeClass::Steppe => GALLERY_BIOME,
            b => b,
        },
        era,
    }
}

/// A plant's seed made from `seed` that thinning leaves standing as far as trees are drawn.
fn lasting_seed(seed: u32) -> u32 {
    let step = |k: u32| seed.wrapping_add(k.wrapping_mul(0x9E37_79B1)) & 0xFF_FFFF;
    (0..4096)
        .map(step)
        .find(|&s| thin_unit(s) <= THIN_LAST)
        .unwrap_or(seed & 0xFF_FFFF)
}

impl PlantTiles {
    /// Draws the placed tile `key` again with the street trees over it, which the settlement
    /// tiles `from` hold; where it has none and had none, only notes them.
    pub(super) fn replant(
        &mut self,
        commands: &mut Commands,
        (assets, settings): (&PlantAssets, &PlantSettings),
        (key, from): (TileKey, Vec<Entity>),
        settlements: &SettlementTiles,
        (view, scale): (&PlantView, f32),
    ) {
        let era = vegetation_era(view.grid.spec.snapshot);
        let trees = trees_in(settlements, key, era);
        let Some(tile) = self.placed_mut(&key) else {
            return;
        };
        if trees.is_empty() && tile.streets.own.is_none() {
            tile.streets.from = from;
            return;
        }
        let own = tile
            .streets
            .own
            .take()
            .unwrap_or_else(|| tile.plants.clone());
        let mut plants = own.to_vec();
        let own = (!trees.is_empty()).then_some(own);
        plants.extend(trees);
        self.evict(commands, &[key]);
        let camera = view.camera_local_m;
        self.install(commands, assets, settings, key, plants, camera, scale);
        if let Some(tile) = self.placed_mut(&key) {
            tile.streets = Streets { from, own };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::settlement::city::street_trees::Guard;

    #[test]
    fn a_street_tree_is_a_watered_plant_that_thinning_leaves_standing() {
        for seed in 0..200u32 {
            let tree = StreetTree {
                at: Vec3::new(3.0, 20.0, -4.0),
                facing: 0.0,
                kind: StreetTreeKind::Palm,
                height: 8.0,
                seed: seed.wrapping_mul(0x9E37_79B9),
                guard: Guard::Rails,
                biome: BiomeClass::HotDesert,
            };
            let plant = plant_of(&tree, vegetation_era(YearsBp(0.0)));
            assert_eq!(plant.kind, PlantKind::Palm);
            assert_eq!(plant.biome, GALLERY_BIOME);
            assert!(thin_unit(plant.seed) <= THIN_LAST, "{seed}");
            assert!((0.0..std::f32::consts::TAU).contains(&plant.yaw));
            assert!((19.8..20.0).contains(&plant.local_m.y));
        }
    }
}
