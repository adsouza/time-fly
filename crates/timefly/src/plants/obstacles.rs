//! What the fly collides with low down (M4 design §5.5, plan Task 11): [`NearObstacles`], the
//! trunks and boulders drawn near it, gathered from the placed plant tiles
//! ([`crate::plants::tiles`]) and the region's rapids rocks ([`crate::boulders`]), and the
//! buildings and hulls drawn near it ([`BoxObstacles`], M5 Task 11), as boxes, and the voxel
//! tier's rock drawn near it ([`RockObstacles`], voxel plan Task 4), as signed distances.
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
mod path;
pub(crate) use path::FlightPath;

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::vegetation::kinds::{PlantKind, SizeClass, plant_variant};
use timefly_core::vegetation::place::{Plant, class_tile_m};

use crate::boulders::RegionBoulders;
use crate::fly_camera::{FlyState, FlySystems};
use crate::plants::tiles::{PlacedTile, PlantTiles};
use crate::scatter::ScatterInstance;
use crate::voxel::RockObstacles;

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
    obstacles: Vec<Obstacle>,
    lo: DVec2,
    hi: DVec2,
    top_m: f64,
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

    fn near(&self, at: DVec2) -> bool {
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

/// When [`NearObstacles`] was last built: where the fly was, what the tiles near it were, the
/// fixed obstacles it found then, and whether moving ones were added since.
#[derive(Resource, Clone, Debug, Default)]
struct ObstacleBuild {
    at: Option<DVec3>,
    fingerprint: u64,
    fixed: Vec<Obstacle>,
    had_moving: bool,
}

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

/// The tops of the trees within [`OBSTACLE_REACH_M`] of `fly` (along the ground) among the
/// shown tiles of `tiles`, under each class's cap distance `cap_m`, nearest first.
pub fn near_tree_tops<'a>(
    tiles: impl Iterator<Item = &'a PlacedTile>,
    cap_m: impl Fn(SizeClass) -> f32,
    fly: DVec3,
) -> Vec<TreeTop> {
    let at = fly.xz();
    let mut found: Vec<(f64, TreeTop)> = Vec::new();
    for tile in tiles.filter(|t| t.shown && t.key.class == SizeClass::Tree && tile_near(t, at)) {
        let cap = f64::from(cap_m(tile.key.class));
        for p in tile.plants.iter() {
            let d = (p.local_m.xz() - at).length();
            if d <= OBSTACLE_REACH_M
                && d < cap
                && let Some(t) = tree_top(p)
            {
                found.push((d, t));
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, t)| t).collect()
}

/// A rapids rock's obstacle: its drawn instance (centre and radius, region-local).
pub fn rock_obstacle(rock: &ScatterInstance) -> Obstacle {
    Obstacle::Sphere {
        centre_m: rock.translation.as_dvec3(),
        radius_m: rock.scale * BOULDER_COLLIDER_SHARE,
    }
}

/// Whether `tile` may hold an obstacle within [`OBSTACLE_REACH_M`] of `at`.
fn tile_near(tile: &PlacedTile, at: DVec2) -> bool {
    let half = class_tile_m(tile.key.class) / 2.0;
    let d = (tile.key.centre() - at).abs() - DVec2::splat(half);
    d.max(DVec2::ZERO).length() <= OBSTACLE_REACH_M
}

/// The obstacles within [`OBSTACLE_REACH_M`] of `fly` (along the ground) among the shown
/// tiles of `tiles` (under each class's cap distance `cap_m`), the rapids `rocks` and the
/// buildings and hulls `boxes`, nearest first, at most [`MAX_OBSTACLES`].
pub fn near_obstacles<'a, 'b>(
    tiles: impl Iterator<Item = &'a PlacedTile>,
    cap_m: impl Fn(SizeClass) -> f32,
    rocks: &[ScatterInstance],
    boxes: impl IntoIterator<Item = &'b Obstacle>,
    fly: DVec3,
) -> Vec<Obstacle> {
    let at = fly.xz();
    let mut found: Vec<(f64, Obstacle)> = Vec::new();
    for tile in tiles.filter(|t| t.shown && tile_near(t, at)) {
        let cap = f64::from(cap_m(tile.key.class));
        for p in tile.plants.iter() {
            let d = (p.local_m.xz() - at).length();
            if d <= OBSTACLE_REACH_M
                && d < cap
                && let Some(o) = plant_obstacle(p)
            {
                found.push((d, o));
            }
        }
    }
    for rock in rocks {
        let o = rock_obstacle(rock);
        let d = (o.xz() - at).length();
        if d <= OBSTACLE_REACH_M {
            found.push((d, o));
        }
    }
    for o in boxes {
        let d = o.ground_distance_m(at);
        if d <= OBSTACLE_REACH_M {
            found.push((d, *o));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(MAX_OBSTACLES);
    found.into_iter().map(|(_, o)| o).collect()
}

/// What the tiles near `at` are: each shown tile within reach's key and placement order, the
/// grid, the rapids' rocks and the boxes (by pointer).
fn fingerprint<'a>(
    tiles: impl Iterator<Item = &'a PlacedTile>,
    grid: Option<*const ()>,
    rocks: Option<*const ()>,
    boxes: [Option<*const ()>; 2],
    roads: &Query<(Entity, &SurveyObstacles)>,
    at: DVec2,
) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    grid.hash(&mut h);
    rocks.hash(&mut h);
    boxes.hash(&mut h);
    for (entity, chunk) in roads {
        if chunk.near(at) {
            entity.hash(&mut h);
        }
    }
    let mut near: Vec<(u64, i64, i64, u8)> = tiles
        .filter(|t| t.shown && tile_near(t, at))
        .map(|t| (t.order, t.key.ix, t.key.iz, t.key.class as u8))
        .collect();
    near.sort_unstable();
    near.hash(&mut h);
    h.finish()
}

/// The obstacles other systems publish: moving hulls, airport aircraft, voxel rock and
/// landmarks and settlement buildings.
type OtherObstacles<'w> = (
    Res<'w, mobile::Mobile>,
    Option<Res<'w, MovingObstacles>>,
    Option<Res<'w, crate::airports::AirportObstacles>>,
    Option<Res<'w, RockObstacles>>,
    Option<Res<'w, crate::landmarks::LandmarkObstacles>>,
    Option<Res<'w, BoxObstacles>>,
);

/// Rebuilds [`NearObstacles`] when the fly has moved [`OBSTACLE_REBUILD_M`] or the tiles near it
/// changed (module docs); empties it with no fly or no tiles.
fn update_near_obstacles(
    fly: Option<Res<FlyState>>,
    tiles: Option<Res<PlantTiles>>,
    rocks: Option<Res<RegionBoulders>>,
    roads: Query<(Entity, &SurveyObstacles)>,
    (mobile, moving, aviation, voxel, landmarks, boxes): OtherObstacles,
    mut build: ResMut<ObstacleBuild>,
    (mut near, mut tops): (ResMut<NearObstacles>, ResMut<NearTreeTops>),
) {
    let (Some(fly), Some(tiles)) = (fly, tiles) else {
        if !near.0.is_empty() {
            near.0.clear();
        }
        if !tops.0.is_empty() {
            tops.0.clear();
        }
        *build = ObstacleBuild::default();
        return;
    };
    let p = fly.pos_m;
    let rock_set: &[ScatterInstance] = rocks.as_deref().map_or(&[], |r| &r.rocks);
    let voxel_set: &[Obstacle] = voxel.as_deref().map_or(&[], |v| &v.0);
    let print = fingerprint(
        tiles.placed(),
        tiles.grid().map(|g| Arc::as_ptr(g).cast::<()>()),
        rocks.as_deref().map(|r| Arc::as_ptr(&r.rocks).cast::<()>()),
        [
            boxes.as_deref().map(|b| Arc::as_ptr(&b.0).cast::<()>()),
            voxel.as_deref().map(|v| Arc::as_ptr(&v.0).cast::<()>()),
        ],
        &roads,
        p.xz(),
    );
    let moving_set: &[Obstacle] = moving.as_deref().map_or(&[], |m| &m.0);
    let mut combined;
    let air = aviation.as_deref().map_or(&[][..], |a| &a.0[..]);
    let built = landmarks.as_deref().map_or(&[][..], |l| &l.0[..]);
    let moving_set = if mobile.0.is_empty() && air.is_empty() && built.is_empty() {
        moving_set
    } else {
        combined = moving_set.to_vec();
        combined.extend_from_slice(&mobile.0);
        combined.extend_from_slice(air);
        combined.extend_from_slice(built);
        &combined[..]
    };
    let moved = build
        .at
        .is_none_or(|at| (p - at).length() > OBSTACLE_REBUILD_M);
    if moved || print != build.fingerprint {
        // The settlement chunks and the rock, read in place (no copy of either list).
        let box_set = boxes
            .as_deref()
            .into_iter()
            .flat_map(|b| b.iter())
            .chain(voxel_set)
            .chain(
                roads
                    .iter()
                    .filter(|(_, road)| road.near(p.xz()))
                    .flat_map(|(_, road)| &road.obstacles),
            );
        build.fixed = near_obstacles(tiles.placed(), |c| tiles.cap_m(c), rock_set, box_set, p);
        let found = near_tree_tops(tiles.placed(), |c| tiles.cap_m(c), p);
        if tops.0 != found {
            tops.0 = found;
        }
        build.at = Some(p);
        build.fingerprint = print;
    } else if moving_set.is_empty() && !build.had_moving {
        return;
    }
    // Moving hulls are taken every frame, from where they are now.
    let list = with_moving(&build.fixed, moving_set, p);
    build.had_moving = !moving_set.is_empty();
    if near.0 != list {
        near.0 = list;
    }
}

/// The system that rebuilds [`NearObstacles`]: after navigation has placed the fly, before
/// the fly steps.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ObstacleSystems;

/// [`NearObstacles`] and its system: in `Update`, before the fly steps.
pub fn add_obstacle_systems(app: &mut App) {
    app.init_resource::<NearObstacles>()
        .init_resource::<NearTreeTops>()
        .init_resource::<BoxObstacles>()
        .init_resource::<MovingObstacles>()
        .init_resource::<mobile::Mobile>()
        .init_resource::<ObstacleBuild>()
        .configure_sets(
            Update,
            ObstacleSystems
                .after(crate::region::navigate::NavigationSystems)
                .before(FlySystems::Step),
        )
        .add_systems(
            Update,
            (mobile::collect, update_near_obstacles)
                .chain()
                .in_set(ObstacleSystems),
        );
}

#[cfg(test)]
mod tests {
    use bevy::math::DVec3;
    use timefly_core::region::biome::{BiomeClass, VegetationEra};

    use super::*;
    use crate::plants::tiles::TileKey;

    fn plant(kind: PlantKind, x: f64, z: f64, height_m: f32) -> Plant {
        Plant {
            kind,
            local_m: DVec3::new(x, 10.0, z),
            height_m,
            yaw: 0.0,
            seed: 0,
            biome: BiomeClass::Boreal,
            era: VegetationEra::Modern,
        }
    }

    fn tile(class: SizeClass, plants: Vec<Plant>, shown: bool) -> PlacedTile {
        PlacedTile {
            key: TileKey {
                class,
                ix: 0,
                iz: 0,
            },
            plants: plants.into(),
            entity: Entity::PLACEHOLDER,
            pools: Vec::new(),
            reach: Vec::new(),
            refreshed_at: DVec3::ZERO,
            refreshed_cap_m: f32::INFINITY,
            last_needed: 0,
            shown,
            distance_m: 0.0,
            priority_m: 0.0,
            order: 0,
        }
    }

    #[test]
    fn trees_cycads_cacti_and_boulders_collide_and_the_rest_do_not() {
        use PlantKind::*;
        for kind in PlantKind::ALL {
            let o = plant_obstacle(&plant(kind, 0.0, 0.0, 10.0));
            let wanted = matches!(kind.class(), SizeClass::Tree | SizeClass::Boulder)
                || matches!(kind, Cycad | Cactus);
            assert_eq!(o.is_some(), wanted, "{kind:?}");
            match (kind, o) {
                (Boulder, Some(Obstacle::Sphere { radius_m, .. })) => {
                    assert_eq!(radius_m, 10.0 * BOULDER_COLLIDER_SHARE);
                }
                (
                    _,
                    Some(Obstacle::Capsule {
                        radius_m,
                        height_m,
                        base_m,
                    }),
                ) => {
                    assert_eq!(base_m, DVec3::new(0.0, 10.0, 0.0));
                    assert!(radius_m > 0.0 && radius_m < 4.0, "{kind:?}: {radius_m}");
                    assert!(height_m > 0.0 && height_m <= 10.0, "{kind:?}: {height_m}");
                }
                (_, None) => {}
                other => panic!("{other:?}"),
            }
        }
        // The ground class never collides, whatever its size.
        for kind in [GrassTuft, Moss, Mushroom, EarlyStalk, MicrobialMat] {
            assert_eq!(kind.class(), SizeClass::Ground);
            assert!(plant_obstacle(&plant(kind, 0.0, 0.0, 2.0)).is_none());
        }
    }

    #[test]
    fn only_trees_shown_within_reach_and_the_cap_give_tops() {
        let trees = vec![
            plant(PlantKind::BroadleafTree, 30.0, 0.0, 40.0),
            plant(PlantKind::ConiferTree, 3.0, 0.0, 20.0),
            plant(PlantKind::BroadleafTree, 60.0, 0.0, 40.0),
        ];
        let shrubs = vec![plant(PlantKind::Shrub, 1.0, 0.0, 3.0)];
        let tiles = [
            tile(SizeClass::Tree, trees.clone(), true),
            tile(SizeClass::Tree, trees, false),
            tile(SizeClass::Shrub, shrubs, true),
        ];
        let tops = near_tree_tops(tiles.iter(), |_| f32::INFINITY, DVec3::ZERO);
        assert_eq!(tops.len(), 2, "{tops:?}");
        // Nearest first: the conifer, then the broadleaf, its top on its base.
        assert_eq!(tops[0].xz, DVec2::new(3.0, 0.0));
        assert_eq!(tops[1].top_m, 50.0);
        assert_eq!(tops[1].crown_m, CROWN_REACH_SHARE * 40.0);
        // Past the cap, nothing.
        assert!(near_tree_tops(tiles.iter(), |_| 2.0, DVec3::ZERO).is_empty());
        assert!(tree_top(&plant(PlantKind::Moss, 0.0, 0.0, 0.1)).is_none());
    }

    #[test]
    fn only_shown_tiles_within_reach_and_the_cap_give_obstacles() {
        let trees = vec![
            plant(PlantKind::ConiferTree, 3.0, 0.0, 20.0),
            plant(PlantKind::ConiferTree, 30.0, 0.0, 20.0),
            plant(PlantKind::ConiferTree, 70.0, 0.0, 20.0),
            plant(PlantKind::Fern, 1.0, 0.0, 1.0),
        ];
        let shown = tile(SizeClass::Tree, trees.clone(), true);
        let hidden = tile(SizeClass::Tree, trees, false);
        let fly = DVec3::new(0.0, 12.0, 0.0);
        let rock = ScatterInstance {
            translation: Vec3::new(-2.0, 10.0, 0.0),
            scale: 0.5,
            yaw: 0.0,
            tag: 0,
        };
        let all = near_obstacles([&shown].into_iter(), |_| f32::INFINITY, &[rock], &[], fly);
        // The rock (2 m), the trunks at 3 and 30 m; not the fern nor the tree 70 m off.
        assert_eq!(all.len(), 3, "{all:?}");
        assert!(matches!(all[0], Obstacle::Sphere { .. }));
        assert_eq!(all[1].xz(), DVec2::new(3.0, 0.0));
        // A hidden tile (cached, not drawn) gives none.
        assert!(near_obstacles([&hidden].into_iter(), |_| f32::INFINITY, &[], &[], fly).is_empty());
        // Nor does a tree past its class's cap distance.
        let capped = near_obstacles([&shown].into_iter(), |_| 10.0, &[], &[], fly);
        assert_eq!(capped.len(), 1, "{capped:?}");
    }

    #[test]
    fn the_list_keeps_the_nearest_up_to_the_cap() {
        let trees: Vec<Plant> = (0..2_000)
            .map(|k| {
                let a = k as f64 * 2.399;
                let r = 1.0 + 48.0 * (k as f64 / 2_000.0).sqrt();
                plant(PlantKind::BroadleafTree, r * a.cos(), r * a.sin(), 15.0)
            })
            .collect();
        let t = tile(SizeClass::Tree, trees, true);
        let list = near_obstacles([&t].into_iter(), |_| f32::INFINITY, &[], &[], DVec3::ZERO);
        assert_eq!(list.len(), MAX_OBSTACLES);
        let d: Vec<f64> = list.iter().map(|o| o.xz().length()).collect();
        assert!(d.windows(2).all(|w| w[0] <= w[1]), "nearest first");
        assert!(
            d[MAX_OBSTACLES - 1] < 30.0,
            "the nearest kept: {}",
            d[MAX_OBSTACLES - 1]
        );
    }

    /// M5 Task 11: trunks, boulders and boxes share one list, nearest first by footprint, at most
    /// [`MAX_OBSTACLES`].
    #[test]
    fn the_list_keeps_the_nearest_across_trunks_boulders_and_boxes() {
        let wall = |x: f64, z: f64, half_x: f32| Obstacle::OrientedBox {
            centre_m: DVec3::new(x, 13.0, z),
            half_m: Vec3::new(half_x, 3.0, 0.5),
            yaw: 0.0,
        };
        let trees: Vec<Plant> = (0..400)
            .map(|k| {
                let a = k as f64 * 2.399;
                let r = 1.0 + 48.0 * (k as f64 / 400.0).sqrt();
                plant(PlantKind::BroadleafTree, r * a.cos(), r * a.sin(), 15.0)
            })
            .collect();
        let rocks: Vec<ScatterInstance> = (0..200)
            .map(|k| ScatterInstance {
                translation: Vec3::new(2.0 + 0.24 * k as f32, 10.0, -3.0),
                scale: 0.4,
                yaw: 0.0,
                tag: 0,
            })
            .collect();
        // A long wall whose middle is 45 m off but whose end reaches the fly's side, many short
        // ones, and one beyond reach.
        let mut boxes = vec![wall(45.0, 1.0, 45.5), wall(60.0, 60.0, 2.0)];
        boxes.extend((0..300).map(|k| wall(-5.0 - 0.15 * k as f64, 8.0, 1.0)));
        let t = tile(SizeClass::Tree, trees, true);
        let fly = DVec3::new(0.0, 12.0, 0.0);
        let list = near_obstacles([&t].into_iter(), |_| f32::INFINITY, &rocks, &boxes, fly);
        assert_eq!(list.len(), MAX_OBSTACLES);
        let d: Vec<f64> = list.iter().map(|o| o.ground_distance_m(fly.xz())).collect();
        assert!(d.windows(2).all(|w| w[0] <= w[1]), "nearest first");
        // The long wall's footprint passes 0.5 m from the fly: among the nearest.
        assert_eq!(list[0], boxes[0]);
        // Every kind is kept, and nothing beyond reach.
        assert!(list.iter().any(|o| matches!(o, Obstacle::Capsule { .. })));
        assert!(list.iter().any(|o| matches!(o, Obstacle::Sphere { .. })));
        assert!(
            list.iter()
                .filter(|o| matches!(o, Obstacle::OrientedBox { .. }))
                .count()
                > 100
        );
        assert!(!list.contains(&boxes[1]));
        // The cap mattered: more than it lay within reach, and every box left out is no nearer
        // than the farthest kept.
        let within = boxes
            .iter()
            .filter(|b| b.ground_distance_m(fly.xz()) <= OBSTACLE_REACH_M);
        assert!(400 + 200 + within.clone().count() > MAX_OBSTACLES);
        for b in within.filter(|b| !list.contains(b)) {
            assert!(b.ground_distance_m(fly.xz()) >= d[MAX_OBSTACLES - 1]);
        }
    }
}
