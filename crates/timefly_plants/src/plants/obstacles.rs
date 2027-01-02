//! Gathers [`NearObstacles`] and [`NearTreeTops`] (types in [`crate::scene::obstacles`], whose
//! docs give the rules): the trunks and boulders of the placed plant tiles, the region's rapids
//! rocks ([`crate::boulders`]), the voxel tier's rock ([`RockObstacles`]), and what the other
//! features publish there (boxes, survey roads, moving bodies, aircraft, landmarks).

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};
use timefly_core::vegetation::place::{Plant, class_tile_m};

use crate::application::flight::FlyEye;
use crate::boulders::RegionBoulders;
use crate::fly_camera::FlySystems;
use crate::landmarks::{ParkTreeInstance, ParkTrees};
use crate::plants::tiles::{PlacedTile, PlantTiles};
use crate::scatter::ScatterInstance;
use crate::scene::obstacles::{
    BOULDER_COLLIDER_SHARE, BUTTRESS_REACH_M, BoxObstacles, MAX_OBSTACLES, MovingObstacles,
    NearObstacles, NearTreeTops, OBSTACLE_REACH_M, OBSTACLE_REBUILD_M, ObstacleSystems,
    SubwayObstacles, SurveyObstacles, TreeTop, Underground, buttress_obstacles, mobile,
    plant_obstacle, tree_top, with_moving,
};
use crate::voxel::RockObstacles;

/// When [`NearObstacles`] was last built: where the fly was, what the tiles near it were, the
/// fixed obstacles it found then, and whether moving ones were added since.
#[derive(Resource, Clone, Debug, Default)]
struct ObstacleBuild {
    at: Option<DVec3>,
    fingerprint: u64,
    fixed: Vec<Obstacle>,
    had_moving: bool,
    landmarks_rev: u64,
}

/// The tops of the trees within [`OBSTACLE_REACH_M`] of `fly` (along the ground) among the
/// shown tiles of `tiles`, under each class's cap distance `cap_m`, nearest first.
pub fn near_tree_tops<'a>(
    tiles: impl Iterator<Item = &'a PlacedTile>,
    cap_m: impl Fn(SizeClass) -> f32,
    park: &[Plant],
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
    let tops = park.iter().filter_map(tree_top);
    found.extend(tops.map(|t| ((t.xz - at).length(), t)));
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, t)| t).collect()
}

/// The trees of the parks drawn in full ([`ParkTrees`]) within [`OBSTACLE_REACH_M`] of `fly`
/// (along the ground), as the plants they are drawn as ([`crate::plants::park`]).
fn near_park_trees<'a>(parks: impl Iterator<Item = &'a ParkTrees>, fly: DVec3) -> Vec<Plant> {
    let mut found = Vec::new();
    for park in parks {
        let at = (fly - park.anchor).xz();
        let near =
            |t: &&ParkTreeInstance| (t.offset_m.xz().as_dvec2() - at).length() <= OBSTACLE_REACH_M;
        found.extend(park.instances.iter().filter(near).map(|t| Plant {
            kind: PlantKind::BroadleafTree,
            local_m: park.anchor + t.offset_m.as_dvec3(),
            height_m: t.height_m,
            yaw: 0.0,
            seed: t.seed,
            biome: BiomeClass::TemperateBroadleaf,
            era: VegetationEra::Modern,
        }));
    }
    found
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
                if d <= BUTTRESS_REACH_M {
                    found.extend(buttress_obstacles(p).map(|o| (d, o)));
                }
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
        if let Some(d) = o.ground_distance_within(at, OBSTACLE_REACH_M) {
            found.push((d, *o));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(MAX_OBSTACLES);
    found.into_iter().map(|(_, o)| o).collect()
}

struct FingerprintInputs {
    grid: Option<*const ()>,
    rocks: Option<*const ()>,
    boxes: [Option<*const ()>; 2],
    landmarks_rev: (u64, usize),
}

/// What the tiles near `at` are: each shown tile within reach's key and placement order, the
/// grid, the rapids' rocks, the boxes (by pointer), and the landmarks' change revision.
fn fingerprint<'a>(
    tiles: impl Iterator<Item = &'a PlacedTile>,
    inputs: FingerprintInputs,
    roads: &Query<(Entity, &SurveyObstacles)>,
    parks: &Query<(Entity, &ParkTrees)>,
    at: DVec2,
) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    inputs.grid.hash(&mut h);
    inputs.rocks.hash(&mut h);
    inputs.boxes.hash(&mut h);
    inputs.landmarks_rev.hash(&mut h);
    for (entity, chunk) in roads {
        if chunk.near(at) {
            entity.hash(&mut h);
        }
    }
    for (entity, _) in parks {
        entity.hash(&mut h);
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
    Option<Res<'w, crate::scene::obstacles::AirportObstacles>>,
    Option<Res<'w, RockObstacles>>,
    Option<Res<'w, crate::scene::obstacles::LandmarkObstacles>>,
    Option<Res<'w, BoxObstacles>>,
    Option<Res<'w, SubwayObstacles>>,
    Option<Res<'w, Underground>>,
);

/// What stands along the surveyed streets, and the trees of the parks.
type StreetsAndParks<'w, 's> = (
    Query<'w, 's, (Entity, &'static SurveyObstacles)>,
    Query<'w, 's, (Entity, &'static ParkTrees)>,
);

/// Rebuilds [`NearObstacles`] when the fly has moved [`OBSTACLE_REBUILD_M`] or the tiles near it
/// changed (module docs); empties it with no fly or no tiles.
fn update_near_obstacles(
    fly: FlyEye,
    tiles: Option<Res<PlantTiles>>,
    rocks: Option<Res<RegionBoulders>>,
    (roads, parks): StreetsAndParks,
    (mobile, moving, aviation, voxel, landmarks, boxes, subway, underground): OtherObstacles,
    mut build: ResMut<ObstacleBuild>,
    (mut near, mut tops): (ResMut<NearObstacles>, ResMut<NearTreeTops>),
) {
    let fly = fly.spot();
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
    if Underground::holds(underground.as_deref(), p) {
        // The nearest are chosen by their distance along the ground: the wood and the streets on
        // the hill above would take the place of the mine's own walls.
        let built = landmarks.as_deref().map_or(&[][..], |l| &l.0[..]);
        let subway = subway.as_deref();
        let (inside, cars) = (
            SubwayObstacles::of(subway, true),
            SubwayObstacles::cars(subway, true),
        );
        let built = if SubwayObstacles::is_shut_in(subway) {
            cars.to_vec()
        } else {
            [built, inside, cars, &mobile.0].concat()
        };
        near.set_if_neq(NearObstacles(with_moving(&[], &built, p)));
        tops.set_if_neq(NearTreeTops::default());
        *build = ObstacleBuild::default();
        return;
    }
    let rock_set: &[ScatterInstance] = rocks.as_deref().map_or(&[], |r| &r.rocks);
    let voxel_set: &[Obstacle] = voxel.as_deref().map_or(&[], |v| &v.0);
    let built = landmarks.as_deref().map_or(&[][..], |l| &l.0[..]);
    let entrances = SubwayObstacles::of(subway.as_deref(), false);
    if landmarks.as_ref().is_some_and(DetectChanges::is_changed)
        || subway.as_ref().is_some_and(DetectChanges::is_changed)
    {
        build.landmarks_rev = build.landmarks_rev.wrapping_add(1);
    }
    let print = fingerprint(
        tiles.placed(),
        FingerprintInputs {
            grid: tiles.grid().map(|g| Arc::as_ptr(g).cast::<()>()),
            rocks: rocks.as_deref().map(|r| Arc::as_ptr(&r.rocks).cast::<()>()),
            boxes: [
                boxes.as_deref().map(|b| Arc::as_ptr(&b.0).cast::<()>()),
                voxel.as_deref().map(|v| Arc::as_ptr(&v.0).cast::<()>()),
            ],
            landmarks_rev: (build.landmarks_rev, built.len()),
        },
        &roads,
        &parks,
        p.xz(),
    );
    let moving_set: &[Obstacle] = moving.as_deref().map_or(&[], |m| &m.0);
    let mut combined;
    let air = aviation.as_deref().map_or(&[][..], |a| &a.0[..]);
    let moving_set = if mobile.0.is_empty() && air.is_empty() {
        moving_set
    } else {
        combined = moving_set.to_vec();
        combined.extend_from_slice(&mobile.0);
        combined.extend_from_slice(air);
        &combined[..]
    };
    let moved = build
        .at
        .is_none_or(|at| (p - at).length() > OBSTACLE_REBUILD_M);
    if moved || print != build.fingerprint {
        let park = near_park_trees(parks.iter().map(|(_, trees)| trees), p);
        let trunks: Vec<Obstacle> = park.iter().filter_map(plant_obstacle).collect();
        // The settlement chunks, rock, and landmarks, read in place (no copy of either list).
        let box_set = boxes
            .as_deref()
            .into_iter()
            .flat_map(|b| b.iter())
            .chain(voxel_set)
            .chain(built)
            .chain(entrances)
            .chain(&trunks)
            .chain(
                roads
                    .iter()
                    .filter(|(_, road)| road.near(p.xz()))
                    .flat_map(|(_, road)| &road.obstacles),
            );
        build.fixed = near_obstacles(tiles.placed(), |c| tiles.cap_m(c), rock_set, box_set, p);
        let found = near_tree_tops(tiles.placed(), |c| tiles.cap_m(c), &park, p);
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
                .after(crate::navigation::NavigationSystems)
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
    use crate::plants::meshes::plant_meshes;
    use crate::plants::tiles::TileKey;
    use crate::scene::PlantLod;
    use crate::scene::obstacles::CROWN_REACH_SHARE;
    use timefly_core::vegetation::kinds::PlantKind;
    use timefly_core::vegetation::place::Plant;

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
            streets: Default::default(),
            entity: Entity::PLACEHOLDER,
            pools: Vec::new(),
            reach: Vec::new(),
            y_bounds: [0.0, 0.0],
            refreshed_at: DVec3::ZERO,
            refreshed_cap_m: f32::INFINITY,
            refreshed_lod_scale: 1.0,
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
        for kind in [
            GrassTuft,
            Moss,
            Mushroom,
            FlyAgaric,
            EarlyStalk,
            MicrobialMat,
        ] {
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
        let tops = near_tree_tops(tiles.iter(), |_| f32::INFINITY, &[], DVec3::ZERO);
        assert_eq!(tops.len(), 2, "{tops:?}");
        // Nearest first: the conifer, then the broadleaf, its top on its base.
        assert_eq!(tops[0].xz, DVec2::new(3.0, 0.0));
        assert_eq!(tops[1].top_m, 50.0);
        assert_eq!(tops[1].crown_m, CROWN_REACH_SHARE * 40.0);
        // Past the cap, nothing.
        assert!(near_tree_tops(tiles.iter(), |_| 2.0, &[], DVec3::ZERO).is_empty());
        assert!(tree_top(&plant(PlantKind::Moss, 0.0, 0.0, 0.1)).is_none());
    }

    /// A park landmark's trees stop the fly at their trunks, as any wood's do, and the lawns and
    /// water between them are open: until 2026-12-22 one solid box over each wood reached over
    /// the Lake in Central Park.
    #[test]
    fn a_parks_trees_have_trunks_and_tops() {
        let tree = |x: f32, seed| ParkTreeInstance {
            offset_m: Vec3::new(x, 20.0, 0.0),
            height_m: 12.0,
            seed,
        };
        let park = ParkTrees {
            anchor: DVec3::new(1_000.0, 0.0, 50.0),
            instances: vec![tree(3.0, 1), tree(20.0, 2), tree(400.0, 3)],
        };
        let fly = DVec3::new(1_000.0, 25.0, 50.0);
        let near = near_park_trees([&park].into_iter(), fly);
        assert_eq!(near.len(), 2, "{near:?}");
        let trunk = plant_obstacle(&near[0]).unwrap();
        assert_eq!(trunk.xz(), DVec2::new(1_003.0, 50.0));
        assert!(matches!(trunk, Obstacle::Capsule { base_m, .. } if base_m.y == 20.0));
        let tops = near_tree_tops([].into_iter(), |_| 0.0, &near, fly);
        assert_eq!(tops.len(), 2);
        assert_eq!(tops[0].top_m, 32.0);
    }

    /// The planks round a rainforest giant's foot stop the fly where they are drawn, whichever
    /// way the tree is turned, and leave the bays between them open.
    #[test]
    fn a_giants_buttresses_stop_the_fly_where_they_are_drawn() {
        use timefly_core::vegetation::buttress::buttresses;
        use timefly_core::vegetation::kinds::plant_variant;
        const FLY_M: f64 = 0.1;
        for seed in [0u32, 1 << 12, 2 << 12] {
            let tree = Plant {
                yaw: 1.1,
                seed,
                ..plant(PlantKind::ButtressTree, 4.0, -7.0, 40.0)
            };
            let variant = plant_variant(seed);
            let planks: Vec<Obstacle> = buttress_obstacles(&tree).collect();
            assert_eq!(planks.len(), 3 * buttresses(variant).len());
            let stopped = |p: DVec3| planks.iter().any(|o| o.holds(p, FLY_M));
            let turn = Quat::from_rotation_y(tree.yaw);
            let world = |p: Vec3| tree.local_m + (turn * p * tree.height_m).as_dvec3();
            // The drawn mesh's top edges, low on the tree and off its trunk.
            let mesh = plant_meshes(PlantKind::ButtressTree, PlantLod::Full)[variant]
                .opaque
                .clone()
                .unwrap();
            let edges: Vec<Vec3> = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .unwrap()
                .iter()
                .map(|&p| Vec3::from(p))
                .filter(|p| p.xz().length() > 0.045 && (0.005..0.2).contains(&p.y))
                .collect();
            // Two sides and the top's two edges at each of two stations or more a plank.
            assert!(edges.len() >= 8 * buttresses(variant).len());
            for p in edges {
                let inside = world(p - Vec3::Y * (0.3 * p.y));
                assert!(stopped(inside), "variant {variant}: a plank at {p} is open");
            }
            // Halfway round from each plank to the next, a little off the trunk.
            let ways: Vec<f32> = buttresses(variant).iter().map(|b| b.heading).collect();
            for (i, a) in ways.iter().enumerate() {
                let next = ways
                    .get(i + 1)
                    .copied()
                    .unwrap_or(ways[0] + std::f32::consts::TAU);
                let mid = 0.5 * (a + next);
                let bay = Vec3::new(mid.cos() * 0.07, 0.06, mid.sin() * 0.07);
                assert!(!stopped(world(bay)), "variant {variant}: bay {i} is shut");
            }
        }
        let oak = plant(PlantKind::BroadleafTree, 0.0, 0.0, 40.0);
        assert_eq!(buttress_obstacles(&oak).count(), 0);
    }

    /// Only the planks near the fly are listed; a far giant is its trunk alone.
    #[test]
    fn only_near_giants_list_their_buttresses() {
        let giants = vec![
            plant(PlantKind::ButtressTree, 10.0, 0.0, 40.0),
            plant(PlantKind::ButtressTree, 40.0, 0.0, 40.0),
        ];
        let tiles = [tile(SizeClass::Tree, giants.clone(), true)];
        let near = near_obstacles(tiles.iter(), |_| 1e4, &[], [], DVec3::ZERO);
        let planks: Vec<Obstacle> = buttress_obstacles(&giants[0]).collect();
        assert_eq!(near.len(), planks.len() + 2);
        assert!(planks.iter().all(|o| near.contains(o)));
        assert_eq!(near.last().copied(), plant_obstacle(&giants[1]));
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

    #[test]
    fn underground_includes_moving_trains_unless_shut_in() {
        use timefly_core::flight::underground::{Cavity, Room};

        let room = Room {
            ends: [DVec3::new(-20.0, -12.0, 0.0), DVec3::new(20.0, -12.0, 0.0)],
            half_width_m: 6.0,
            height_m: 5.0,
        };
        let train = Obstacle::MovingBox {
            centre_m: DVec3::new(5.0, -10.5, 0.0),
            half_m: Vec3::new(8.0, 1.5, 1.4),
            yaw: 0.0,
            travel_m: Vec3::X * 0.5,
            sample_s: 1.0 / 60.0,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        add_obstacle_systems(&mut app);
        app.init_resource::<PlantTiles>()
            .insert_resource(crate::fly_camera::FlyState {
                pos_m: DVec3::new(0.0, -10.5, 0.0),
                ..default()
            })
            .insert_resource(mobile::Mobile(vec![train]))
            .insert_resource(Underground {
                stations: Cavity(vec![room]),
                ..default()
            })
            .insert_resource(SubwayObstacles {
                shut_in: false,
                ..default()
            });
        app.world_mut()
            .run_system_cached(update_near_obstacles)
            .unwrap();
        assert!(
            app.world().resource::<NearObstacles>().0.contains(&train),
            "moving underground train must collide when not shut in"
        );

        app.world_mut().resource_mut::<SubwayObstacles>().shut_in = true;
        app.world_mut()
            .run_system_cached(update_near_obstacles)
            .unwrap();
        assert!(
            !app.world().resource::<NearObstacles>().0.contains(&train),
            "shut-in rider must not be ejected by moving train body"
        );
    }
}
