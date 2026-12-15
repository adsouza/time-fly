//! What the settlements share with the railways and the ships: the settlement tile grid and a
//! site's reach, the block-draw range, the surveyed shore's step, and the road decks the rail
//! piers keep clear of (review 3, F5). The railways read these without importing the
//! settlements, which read the railways' reservations.

use bevy::prelude::*;

pub use timefly_settlement::reach::{BUILDING_BLOCK_RANGE_M, SETTLEMENT_TILE_M, SITE_REACH_M};

/// The system that draws the surveyed roads' meshes. The road columns and the rail piers
/// order themselves after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RoadMeshSystems;

pub(crate) use timefly_settlement::reach::SHORE_HEIGHT_M;

/// The road ribbons actually shown by one survey chunk, in region metres
/// before curvature. The chunk entity owns their lifetime, including unloads.
#[derive(Component)]
pub(crate) struct RoadDecks {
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
