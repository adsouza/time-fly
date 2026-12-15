//! What the fly collides with low down (M4 design §5.5, plan Task 11): the obstacle types the
//! features publish and the fly reads. [`NearObstacles`] holds the trunks and boulders drawn
//! near the fly, which the plants gather from their placed tiles and the region's rapids rocks
//! (`crate::plants::obstacles`); [`BoxObstacles`] and [`SurveyObstacles`] the buildings and
//! roads near it (M5 Task 11), as boxes; [`MovingObstacles`] and [`mobile::Body`] the hulls,
//! cars and animals that move. Here so that the settlements, ships, railways and wildlife
//! publish obstacles without importing the plants (review 3, F5).
//!
//! **Only what is drawn and placed.** A tile still being placed, or placed but hidden (no
//! longer needed, waiting in the cache), contributes nothing; nor does a plant past its class's
//! cap distance. Within [`OBSTACLE_REACH_M`] of the fly nothing is thinned (thinning starts at
//! 82–111 m) and every kind draws its full mesh, so every trunk and boulder there is drawn.
//!
//! **Which plants** ([`plant_obstacle`]): the tree class's trunks, and the two shrub-class
//! kinds with a solid body, cycads (a woody trunk) and cacti (a solid column or barrel), as
//! upright capsules. Leafy shrubs, ferns, seed ferns and succulents are foliage, and the ground
//! class (grass, moss, mushrooms, early stalks, mats) lies under the fly's 0.5 m clearance:
//! neither has a collider (design §5.5, "leaves, fronds and grass have no collider"). Each
//! trunk's radius and height are shares of the plant's height read from its mesh's layout
//! ([`trunk_shares`]), so the fly stops at the bark it sees. Boulders, the fields' and the
//! rapids', are spheres of [`BOULDER_COLLIDER_SHARE`] of their drawn radius (their meshes span
//! ±1 radius in height and up to 1.25 across).
//!
//! **Rebuilt** when the fly has moved [`OBSTACLE_REBUILD_M`] since the last build or the tiles
//! near it (or the region's rocks) change, keeping those within [`OBSTACLE_REACH_M`] of the fly,
//! nearest first, at most [`MAX_OBSTACLES`] across every kind. A trunk or boulder is as far as
//! its centre, a box as its footprint's nearest point (a long wall's middle may be far while its
//! end is beside the fly). Rebuilt within 5 m, a list out to 50 m holds every obstacle within
//! 45 m of the fly, far more than a step reaches.

pub(crate) mod mobile;

use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::vegetation::kinds::{PlantKind, SizeClass, plant_variant};
use timefly_core::vegetation::place::Plant;

/// Obstacles are kept within this far of the fly, along the ground (m).
pub const OBSTACLE_REACH_M: f64 = 50.0;
/// At most this many, the nearest.
pub const MAX_OBSTACLES: usize = 512;
/// The list is rebuilt once the fly has moved this far (m, in 3D) since the last build.
pub const OBSTACLE_REBUILD_M: f64 = 5.0;
/// A boulder's collision sphere, as a share of its drawn radius (module docs).
pub const BOULDER_COLLIDER_SHARE: f32 = 1.15;

/// A tree near the fly, for what keeps clear of crowns rather than trunks (the low-flight
/// bench's treetop run): where it stands (region-local `x, z`), its top (m, region-local `y`)
/// and how far its crown reaches from its trunk (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TreeTop {
    pub xz: DVec2,
    pub top_m: f64,
    pub crown_m: f64,
}

/// A tree's crown reaches about this share of its height from its trunk (the broadleaf's lobes
/// sit up to about 0.24 out and 0.2 across; conifers and palms reach less).
pub const CROWN_REACH_SHARE: f64 = 0.3;

/// The tops of the trees drawn within [`OBSTACLE_REACH_M`] of the fly, rebuilt with
/// [`NearObstacles`] (nearest first).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct NearTreeTops(pub Vec<TreeTop>);

/// The trunks, boulders, buildings and hulls near the fly (module docs), nearest first.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct NearObstacles(pub Vec<Obstacle>);

/// The drawn buildings of the region, as [`Obstacle::OrientedBox`]es (region-local), for
/// [`NearObstacles`] to take the nearest of: one chunk per settlement tile, made once when the
/// tile is drawn, so a change of tiles copies only the chunks' pointers. The settlement drawing
/// replaces the list when its tiles change; the list is compared by pointer.
#[derive(Resource, Clone, Debug, Default)]
pub struct BoxObstacles(pub Arc<Vec<Arc<[Obstacle]>>>);

/// Lives on the survey mesh entity so a hidden or unloaded chunk cannot
/// leave a solid building or deck behind. Positions are already in region metres.
#[derive(Component)]
pub(crate) struct SurveyObstacles {
    pub(crate) obstacles: Vec<Obstacle>,
    /// The chunk's bounds along the ground, padded by [`OBSTACLE_REACH_M`] and each
    /// obstacle's extent (region-local `(x, z)`).
    pub(crate) lo: DVec2,
    pub(crate) hi: DVec2,
    /// The highest top among its obstacles (m).
    pub(crate) top_m: f64,
}

impl SurveyObstacles {
    pub(crate) fn new(obstacles: Vec<Obstacle>) -> Self {
        let mut lo = DVec2::splat(f64::INFINITY);
        let mut hi = DVec2::splat(f64::NEG_INFINITY);
        for o in &obstacles {
            let reach = OBSTACLE_REACH_M + o.extent_m();
            lo = lo.min(o.xz() - reach);
            hi = hi.max(o.xz() + reach);
        }
        let top_m = obstacles
            .iter()
            .map(Obstacle::top_m)
            .fold(f64::NEG_INFINITY, f64::max);
        Self {
            obstacles,
            lo,
            hi,
            top_m,
        }
    }

    /// Whether `at` is within reach of any of the chunk's obstacles (its padded bounds).
    pub(crate) fn near(&self, at: DVec2) -> bool {
        at.cmpge(self.lo).all() && at.cmple(self.hi).all()
    }
}

impl BoxObstacles {
    /// Every box, chunk by chunk.
    pub fn iter(&self) -> impl Iterator<Item = &Obstacle> {
        self.0.iter().flat_map(|c| c.iter())
    }

    /// How many boxes there are.
    pub fn len(&self) -> usize {
        self.0.iter().map(|c| c.len()).sum()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|c| c.is_empty())
    }
}

/// The moving hulls and masts of the region (region-local), rewritten every frame from the
/// boats' poses (`crate::ships`, M5 Task 13): [`NearObstacles`] takes those within reach of the
/// fly every frame, on top of its list of fixed obstacles.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct MovingObstacles(pub Vec<Obstacle>);

/// `fixed` with the `moving` obstacles within [`OBSTACLE_REACH_M`] of `fly`, nearest first, at
/// most [`MAX_OBSTACLES`].
pub fn with_moving(fixed: &[Obstacle], moving: &[Obstacle], fly: DVec3) -> Vec<Obstacle> {
    if moving.is_empty() {
        return fixed.to_vec();
    }
    let at = fly.xz();
    let mut found: Vec<(f64, Obstacle)> = fixed
        .iter()
        .chain(moving)
        .map(|o| {
            // A moving part can finish on the far side of the fly. Keep
            // its swept footprint in the ranking, including at the cap.
            let travel = o.travel_m();
            let d = o.ground_distance_m(at);
            let rank = if travel != DVec3::ZERO
                && d <= travel.xz().length() + f64::from(crate::fly_camera::FLY_RADIUS_M)
                && o.sweep(
                    fly + travel,
                    fly,
                    f64::from(crate::fly_camera::FLY_RADIUS_M),
                )
                .is_some()
            {
                -1.
            } else {
                (d - travel.xz().length()).max(0.)
            };
            (rank, *o)
        })
        .filter(|(d, _)| *d <= OBSTACLE_REACH_M)
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(MAX_OBSTACLES);
    found.into_iter().map(|(_, o)| o).collect()
}

/// A trunk's `(radius, height)` as shares of its plant's height, for `kind`'s mesh `variant`,
/// or `None` for a kind with no collider. From the mesh builders' layouts
/// (`plants::meshes::trees` and `understorey`): the trunk's radius a little above its flare
/// (broadleaf 0.045 at the base tapering to 0.025, conifer 0.032, ...), up to where the crown or
/// the fronds begin (above that is foliage).
pub fn trunk_shares(kind: PlantKind, variant: usize) -> Option<(f32, f32)> {
    use PlantKind::*;
    let v = variant.min(2);
    Some(match kind {
        Acacia => (0.036, 0.39),
        Baobab => ([0.132, 0.16, 0.122][v], 0.56),
        Eucalyptus => (0.026, 0.63),
        // The trunk above the stilt roots, to the fork.
        Mangrove => (0.032, [0.42, 0.38, 0.46][v]),
        BroadleafTree | VineTree => (0.04, [0.42, 0.38, 0.42][v]),
        ConiferTree => (0.026, 0.9),
        Palm => [(0.03, 0.6), (0.034, 0.84), (0.05, 0.6)][v],
        TreeFern => (0.04, [0.72, 0.66, 0.55][v]),
        Ginkgo => (0.032, [0.92, 0.62, 0.7][v]),
        GiantClubmoss => (0.042, [0.9, 0.74, 0.78][v]),
        GiantHorsetail => ([0.03, 0.03, 0.035][v], 0.95),
        Prototaxites => ([0.1, 0.09, 0.11][v], 0.95),
        Cycad => [(0.09, 0.26), (0.07, 0.48), (0.08, 0.1)][v],
        // A saguaro's column, a barrel, an organ pipe's clump of columns.
        Cactus => [(0.075, 0.9), (0.33, 0.75), (0.12, 1.0)][v],
        _ => return None,
    })
}

/// The obstacle `p` is, if any (module docs).
pub fn plant_obstacle(p: &Plant) -> Option<Obstacle> {
    if p.kind == PlantKind::Boulder {
        return Some(Obstacle::Sphere {
            centre_m: p.local_m,
            radius_m: p.height_m * BOULDER_COLLIDER_SHARE,
        });
    }
    let (radius, height) = trunk_shares(p.kind, plant_variant(p.seed))?;
    Some(Obstacle::Capsule {
        base_m: p.local_m,
        height_m: p.height_m * height,
        radius_m: p.height_m * radius,
    })
}

/// `p`'s top, if it is a tree.
pub fn tree_top(p: &Plant) -> Option<TreeTop> {
    (p.kind.class() == SizeClass::Tree).then(|| TreeTop {
        xz: p.local_m.xz(),
        top_m: p.local_m.y + f64::from(p.height_m),
        crown_m: CROWN_REACH_SHARE * f64::from(p.height_m),
    })
}

/// The landmarks' boxes near the fly, merged into its obstacles each frame.
#[derive(Resource, Default)]
pub struct LandmarkObstacles(pub Vec<Obstacle>);

/// The system that rebuilds [`NearObstacles`]: after navigation has placed the fly, before
/// the fly steps.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObstacleSystems;
