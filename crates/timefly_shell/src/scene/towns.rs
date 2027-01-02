//! What the settlements share with the railways and the ships: the settlement tile grid and a
//! site's reach, the block-draw range, the surveyed shore's step, and the road decks the rail
//! piers keep clear of (review 3, F5). The railways read these without importing the
//! settlements, which read the railways' reservations.

use bevy::prelude::*;

pub use timefly_settlement::reach::{BUILDING_BLOCK_RANGE_M, SETTLEMENT_TILE_M, SITE_REACH_M};

/// The system that draws the surveyed roads' meshes. The road columns and the rail piers
/// order themselves after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoadMeshSystems;

pub(crate) use timefly_settlement::reach::SHORE_HEIGHT_M;

/// The road ribbons actually shown by one survey chunk, in region metres
/// before curvature. The chunk entity owns their lifetime, including unloads.
#[derive(Component)]
pub struct RoadDecks {
    pub bounds: Rect,
    pub faces: Vec<[Vec3; 4]>,
}

impl RoadDecks {
    pub fn new(faces: Vec<[Vec3; 4]>) -> Option<Self> {
        let first = faces.first()?[0].xz();
        let bounds = faces
            .iter()
            .flatten()
            .fold(Rect::from_corners(first, first), |r, p| {
                r.union_point(p.xz())
            });
        Some(Self { bounds, faces })
    }
}

/// Current phase of [`BuildingConstruction`], surfaced on the second line of the WebGL2 status
/// notice so players see steady progress while nearby districts load and spawn.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BuildingConstructionStage {
    /// Waiting for deferred settlement meshes and materials to finish loading.
    LoadingModels,
    /// Downloading building and road survey packs for nearby tiles.
    LoadingSurveys { done: u32, total: u32 },
    /// Placing settlement layouts for tiles in range (worker or main-thread steps).
    PlacingTiles { done: u32, total: u32 },
    /// Installing placed tile layouts into the scene (rate-limited per frame on WebGL2).
    InstallingTiles { done: u32, total: u32 },
    /// Spawning detailed nearby building entities (throttled per frame on WebGL2).
    SpawningBuildings { done: u32, total: u32 },
    /// Populating distant skyline block-tier instances.
    PopulatingSkyline { done: u32, total: u32 },
}

impl BuildingConstructionStage {
    /// Whether `self` and `other` represent the same phase (possibly with updated counts).
    pub const fn same_phase(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::LoadingModels, Self::LoadingModels)
                | (Self::LoadingSurveys { .. }, Self::LoadingSurveys { .. })
                | (Self::PlacingTiles { .. }, Self::PlacingTiles { .. })
                | (Self::InstallingTiles { .. }, Self::InstallingTiles { .. })
                | (
                    Self::SpawningBuildings { .. },
                    Self::SpawningBuildings { .. }
                )
                | (
                    Self::PopulatingSkyline { .. },
                    Self::PopulatingSkyline { .. }
                )
        )
    }
}

/// Whether early frames in a region are still installing or spawning nearby buildings.
/// Surfaced on WebGL2 as a non-blocking status notice so players know brief construction work is
/// temporary rather than normal steady-state performance.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildingConstruction {
    pub active: bool,
    pub stage: Option<BuildingConstructionStage>,
}

/// Snapshot of the buildings visible to other features after settlement streaming.
#[derive(Resource, Default)]
pub struct DrawnSettlements {
    grid: std::sync::Weak<timefly_core::region::grid::RegionGrid>,
    tiles: std::collections::HashSet<timefly_settlement::tiles::SettlementTileKey>,
}

impl DrawnSettlements {
    pub fn publish(
        &mut self,
        grid: Option<&std::sync::Arc<timefly_core::region::grid::RegionGrid>>,
        keys: impl Iterator<Item = timefly_settlement::tiles::SettlementTileKey>,
    ) {
        self.grid = grid.map(std::sync::Arc::downgrade).unwrap_or_default();
        self.tiles.clear();
        self.tiles.extend(keys);
    }

    pub fn contains(
        &self,
        grid: &std::sync::Arc<timefly_core::region::grid::RegionGrid>,
        p: bevy::math::DVec2,
    ) -> bool {
        std::ptr::eq(self.grid.as_ptr(), std::sync::Arc::as_ptr(grid))
            && self
                .tiles
                .contains(&timefly_settlement::tiles::SettlementTileKey::containing(p))
    }
}

/// Name of the closest documented settlement or city under the fly in the region view,
/// published by the settlement streaming pass for the HUD caption (`timefly_ui`).
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct NearbySettlement(pub Option<String>);
