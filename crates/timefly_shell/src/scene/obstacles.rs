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
//! ([`trunk_shares`]), so the fly stops at the bark it sees; the plank-like roots round a
//! rainforest giant's foot are thin plates ([`buttress_obstacles`]) near the fly. Boulders, the fields' and the
//! rapids', are spheres of [`BOULDER_COLLIDER_SHARE`] of their drawn radius (their meshes span
//! ±1 radius in height and up to 1.25 across).
//!
//! **Rebuilt** when the fly has moved [`OBSTACLE_REBUILD_M`] since the last build or the tiles
//! near it (or the region's rocks) change, keeping those within [`OBSTACLE_REACH_M`] of the fly,
//! nearest first, at most [`MAX_OBSTACLES`] across every kind. A trunk or boulder is as far as
//! its centre, a box as its footprint's nearest point (a long wall's middle may be far while its
//! end is beside the fly). Rebuilt within 5 m, a list out to 50 m holds every obstacle within
//! 45 m of the fly, far more than a step reaches.

pub mod mobile;

use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::vegetation::buttress;
pub use timefly_core::vegetation::kinds::trunk_shares;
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

/// The planks of the buttressed trees within this far of the fly collide (m, along the ground to
/// the trunk): the longest plank and the distance the fly covers before the next rebuild, and
/// some to spare, so that a wood's far planks don't crowd nearer things out of the list.
pub const BUTTRESS_REACH_M: f64 = 20.0;
/// Where along a plank its plates bend as it does, and half their thickness as a share of the tree's
/// height (the drawn plank's about halfway out).
const BUTTRESS_KNEE: f32 = 0.45;
const BUTTRESS_HALF_THICK: f32 = 0.0035;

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

/// The drawn buildings of the region, as [`Obstacle::OrientedBox`]es (region-local), for
/// [`NearObstacles`] to take the nearest of: one chunk per settlement tile, made once when the
/// tile is drawn, so a change of tiles copies only the chunks' pointers. The settlement drawing
/// replaces the list when its tiles change; the list is compared by pointer.
#[derive(Resource, Clone, Debug, Default)]
pub struct BoxObstacles(pub Arc<Vec<Arc<[Obstacle]>>>);

/// Lives on the survey mesh entity so a hidden or unloaded chunk cannot
/// leave a solid building or deck behind. Positions are already in region metres.
#[derive(Component)]
pub struct SurveyObstacles {
    pub obstacles: Vec<Obstacle>,
    /// The chunk's bounds along the ground, padded by [`OBSTACLE_REACH_M`] and each
    /// obstacle's extent (region-local `(x, z)`).
    pub(crate) lo: DVec2,
    pub(crate) hi: DVec2,
    /// The highest top among its obstacles (m).
    pub(crate) top_m: f64,
}

impl SurveyObstacles {
    pub fn new(obstacles: Vec<Obstacle>) -> Self {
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
    pub fn near(&self, at: DVec2) -> bool {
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

/// A buttressed tree's planks ([`buttress`]) as thin plates, three to a plank along its hollow top
/// edge, as the drawn tree stands and is turned: the fly stops at them and can slip between
/// them. Nothing for any other plant, whose foot is its trunk ([`plant_obstacle`]).
pub fn buttress_obstacles(p: &Plant) -> impl Iterator<Item = Obstacle> + use<> {
    let planks = if p.kind == PlantKind::ButtressTree {
        buttress::buttresses(plant_variant(p.seed))
    } else {
        &[]
    };
    let (base, height, turn) = (p.local_m, p.height_m, Quat::from_rotation_y(p.yaw));
    planks.iter().flat_map(move |plank| {
        let at = |t: f32, up: f32| {
            let [x, y, z] = plank.edge(t);
            let p = turn * Vec3::new(x, y * up, z) * height;
            (base + p.as_dvec3()).as_vec3()
        };
        let plate = |corners_m| Obstacle::Plate {
            corners_m,
            half_thick_m: BUTTRESS_HALF_THICK * height,
        };
        [
            plate([at(0., 0.), at(0., 1.), at(BUTTRESS_KNEE, 1.)]),
            plate([at(0., 0.), at(BUTTRESS_KNEE, 1.), at(BUTTRESS_KNEE, 0.)]),
            plate([at(BUTTRESS_KNEE, 0.), at(BUTTRESS_KNEE, 1.), at(1., 1.)]),
        ]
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

/// The aircraft and buildings of the airfields near the fly, written by `timefly_transport::airports`.
#[derive(Resource, Default)]
pub struct AirportObstacles(pub Vec<Obstacle>);

/// What the fly meets at and in the subway stations near it, written by `timefly_transport::subway`.
#[derive(Resource, Default)]
pub struct SubwayObstacles {
    /// The street stairs with their railings, and the elevated stations: all there is for a fly
    /// over ground.
    pub street: Vec<Obstacle>,
    /// Everything, for a fly that has gone down.
    pub inside: Vec<Obstacle>,
    /// The walls of the cars that stand by it, and of the one it is in, for the same.
    pub cars: Vec<Obstacle>,
    /// It is in a car whose doors are shut: nothing outside that can touch it, though the car
    /// may go through other stations' rooms on its way.
    pub shut_in: bool,
}

impl SubwayObstacles {
    /// Those for a fly that is `below` the street, or over it.
    pub fn of(this: Option<&Self>, below: bool) -> &[Obstacle] {
        this.map_or(&[], |s| if below { &s.inside } else { &s.street })
    }

    /// Whether the fly is shut in a car ([`Self::shut_in`]).
    pub fn is_shut_in(this: Option<&Self>) -> bool {
        this.is_some_and(|s| s.shut_in)
    }

    /// The cars for a fly that is `below` the street, or in one.
    pub fn cars(this: Option<&Self>, below: bool) -> &[Obstacle] {
        this.filter(|_| below).map_or(&[], |s| &s.cars)
    }
}

pub use crate::application::view::{LandmarkRooms, NearObstacles, ObstacleSystems, Underground};
