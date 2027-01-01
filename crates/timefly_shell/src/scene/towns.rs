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

/// Whether early frames in a region are still installing or spawning nearby buildings.
/// Surfaced on WebGL2 as a non-blocking status notice so players know brief construction work is
/// temporary rather than normal steady-state performance.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildingConstruction {
    pub active: bool,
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
