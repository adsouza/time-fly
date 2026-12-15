//! What the settlements share with the railways and the ships: the settlement tile grid and a
//! site's reach, the block-draw range, the surveyed shore's step, and the road decks the rail
//! piers keep clear of (review 3, F5). The railways read these without importing the
//! settlements, which read the railways' reservations.

use bevy::prelude::*;

/// A settlement tile's side (m).
pub const SETTLEMENT_TILE_M: f64 = 4_000.0;

/// A site's buildings and paths stay within this far (m) of its centre: a plant tile waits for
/// every settlement tile within this of it.
pub const SITE_REACH_M: f64 = 2_000.0;

/// Buildings draw as blocks out to this distance (m; plan constants).
pub const BUILDING_BLOCK_RANGE_M: f32 = 12_000.0;

/// The system that draws the surveyed roads' meshes. The road columns and the rail piers
/// order themselves after it.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RoadMeshSystems;

/// Surveyed land ends this far (m) below a deck at the last wet triangle, allowing for
/// water.wesl's distance-dependent depth bias in aerial views.
pub(crate) const SHORE_HEIGHT_M: f32 = 2.;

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
