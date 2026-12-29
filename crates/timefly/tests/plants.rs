//! Headless tests of the plant tile streaming (M4 Task 9) through the public API: a synthetic
//! region grid, the plants' systems without the renderer or the terrain, and the view written
//! by the test.

use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;
use bevy::math::Vec4;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly::plants::thinning::{class_end_m, plant_fade};
use timefly::plants::tiles::{PlantAssets, PlantTiles, PoolKey, TileKey, needed_tiles};
use timefly::plants::{PlantMaterial, PlantSettings, PlantSurface, add_headless_plant_systems};
use timefly::region::GenMode;
use timefly::scatter::{ScatterMaterial, ScatterSet};
use timefly::scene::NO_CAP_M;
use timefly::scene::PlantLod;
use timefly::scene::PlantTier;
use timefly::scene::PlantView;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::kinds::SizeClass;

/// Flat rainforest 300 m up: inner 257 texels, apron 129.
fn rainforest() -> Arc<RegionGrid> {
    flat_region(
        BiomeClass::TropicalRainforest,
        Continent::Americas,
        40,
        (-3.5, -62.0),
    )
}

/// Flat rough hot desert 300 m up (roughness 1: the densest boulder fields, 40 per hectare).
fn outcrops() -> Arc<RegionGrid> {
    flat_region(
        BiomeClass::HotDesert,
        Continent::Americas,
        255,
        (32.0, -112.5),
    )
}

/// Flat `biome` 300 m up on `continent`, the roughness byte `roughness`, at `(lat, lon)`.
fn flat_region(
    biome: BiomeClass,
    continent: Continent,
    roughness: u8,
    (lat, lon): (f64, f64),
) -> Arc<RegionGrid> {
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            size_m,
            vec![300.0; n],
            vec![[biome as u8, VegetationEra::Modern as u8, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, continent as u8, roughness, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(0.0), 1)
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

fn plant_app(settings: PlantSettings) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<PlantMaterial>()
        .init_asset::<ScatterMaterial>();
    add_headless_plant_systems(&mut app);
    app.insert_resource(settings);
    app
}

fn view(grid: &Arc<RegionGrid>, x: f64, z: f64, agl_m: f64, heading: DVec2) -> PlantView {
    PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(x, 300.0 + agl_m, z),
        heading,
    }
}

const SETTLE_TIMEOUT: Duration = Duration::from_secs(60);

fn settle(app: &mut App) {
    let deadline = Instant::now() + SETTLE_TIMEOUT;
    loop {
        app.update();
        let tiles = app.world().resource::<PlantTiles>();
        if tiles.settled() {
            return;
        }
        let in_flight = tiles.in_flight();
        assert!(
            Instant::now() < deadline,
            "not settled within {SETTLE_TIMEOUT:?} ({in_flight} in flight, {} placed)",
            tiles.placed().count()
        );
        std::thread::sleep(Duration::from_millis(if in_flight > 0 { 5 } else { 1 }));
    }
}

/// Placed one tile a frame at most (a placement budget of a nanosecond steps a few cells of the
/// nearest tile per frame), tiles are placed in priority order: nearest first, ahead of the
/// heading counted 1.5 times nearer.
#[test]
fn tiles_fill_nearest_first() {
    let mut app = plant_app(PlantSettings {
        tier: PlantTier::Native,
        mode: GenMode::Budgeted {
            budget: Duration::from_nanos(1),
        },
        caps: PlantTier::Native.caps(),
        crowds: false,
    });
    let grid = rainforest();
    let heading = DVec2::new(1.0, 0.0);
    let v = view(&grid, 40.0, -20.0, 3.0, heading);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    // Only the ground plants' few tiles, for speed: the order rule is the same for every class.
    let mut placed: Vec<(u64, TileKey, f64)> = Vec::new();
    for _ in 0..20_000 {
        app.update();
        let tiles = app.world().resource::<PlantTiles>();
        placed = tiles
            .placed()
            .filter(|t| t.key.class == SizeClass::Ground)
            .map(|t| (t.order, t.key, t.priority_m))
            .collect();
        let ground = needed_tiles(SizeClass::Ground, 35.0, camera, 300.0, heading).len();
        if placed.len() == ground {
            break;
        }
    }
    placed.sort_by_key(|p| p.0);
    let want: Vec<TileKey> = needed_tiles(SizeClass::Ground, 35.0, camera, 300.0, heading)
        .iter()
        .map(|t| t.key)
        .collect();
    let got: Vec<TileKey> = placed.iter().map(|p| p.1).collect();
    assert_eq!(got, want, "placed in priority order");
    assert!(want.len() > 12, "{} tiles", want.len());
    // The nearest tile holds the camera, and a tile ahead comes before one as near behind.
    assert_eq!((got[0].ix, got[0].iz), (2, -2));
    let at = |ix: i64, iz: i64| got.iter().position(|k| (k.ix, k.iz) == (ix, iz)).unwrap();
    assert!(at(4, -2) < at(0, -2), "east (ahead) before west (behind)");
}

/// The trees drawn (fade above 0) in the shown tiles, as `(distance, fade)`, and the trees'
/// thinning and cap uniform.
fn drawn_trees(app: &App, camera: DVec3) -> (Vec<(f32, f32)>, Vec4) {
    drawn_plants(app, camera, SizeClass::Tree)
}

fn drawn_plants(app: &App, camera: DVec3, class: SizeClass) -> (Vec<(f32, f32)>, Vec4) {
    let world = app.world();
    let assets = world.resource::<PlantAssets>();
    let thin = world
        .resource::<Assets<PlantMaterial>>()
        .get(assets.material(class, PlantSurface::Foliage))
        .unwrap()
        .extension
        .look
        .thin;
    let tier = world.resource::<PlantSettings>().tier;
    let end = class_end_m(tier, class);
    let mut out = Vec::new();
    for t in world.resource::<PlantTiles>().placed() {
        if t.key.class != class || !t.shown {
            continue;
        }
        for p in t.plants.iter() {
            let d = DVec2::new(p.local_m.x - camera.x, p.local_m.z - camera.z).length() as f32;
            let f = plant_fade(p.seed, d, thin);
            if f > 0.0 && d < end {
                out.push((d, f));
            }
        }
    }
    (out, thin)
}

/// What is submitted for drawing: the instances in `class`'s scatter sets, summed over the
/// placed tiles' pools of each (LOD, surface).
fn submitted(app: &mut App, class: SizeClass) -> Vec<((PlantLod, PlantSurface), usize)> {
    let pools: Vec<(PoolKey, Entity)> = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == class && t.shown)
        .flat_map(|t| t.pools.iter().map(|p| (p.key, p.entity)))
        .collect();
    let mut sums: std::collections::BTreeMap<(u8, u8), usize> = Default::default();
    for (key, e) in pools {
        let n = app
            .world()
            .get::<ScatterSet>(e)
            .map_or(0, |s| s.instances.len());
        *sums.entry((key.lod as u8, key.surface as u8)).or_default() += n;
    }
    sums.into_iter()
        .map(|((l, s), n)| {
            let lod = [PlantLod::Full, PlantLod::Low, PlantLod::Mid][usize::from(l)];
            let surface = [PlantSurface::Solid, PlantSurface::Foliage][usize::from(s)];
            ((lod, surface), n)
        })
        .collect()
}

/// Every (LOD, surface) of `class` submits at most 1.2 times the cap.
fn assert_submitted_within(app: &mut App, class: SizeClass, cap: usize) {
    let sums = submitted(app, class);
    println!("submitted {class:?} instances by (LOD, surface): {sums:?}");
    assert!(!sums.is_empty());
    for (key, n) in sums {
        assert!(
            n as f64 <= 1.2 * cap as f64,
            "{key:?}: {n} instances submitted, cap {cap}"
        );
    }
}

/// Ruling R9-1: thinning keeps the densest forest table (rainforest, 400 trees per hectare)
/// within the native tree cap out to the full 1.2 km range: the cap never binds, every needed
/// tree tile is placed and shown, and far trees are still drawn.
#[test]
fn thinning_keeps_the_densest_forest_within_the_cap() {
    let mut app = plant_app(PlantSettings {
        tier: PlantTier::Native,
        mode: GenMode::Parallel,
        caps: PlantTier::Native.caps(),
        crowds: false,
    });
    let grid = rainforest();
    let v = view(&grid, 10.0, 10.0, 5.0, DVec2::X);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    settle(&mut app);
    let (drawn, thin) = drawn_trees(&app, camera);
    let tiles = app.world().resource::<PlantTiles>();
    let needed = needed_tiles(SizeClass::Tree, 1_200.0, camera, 300.0, DVec2::X).len();
    let placed = tiles
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree && t.shown)
        .count();
    let far = drawn.iter().filter(|(d, _)| *d > 1_000.0).count();
    println!(
        "{} trees drawn of cap {}, {placed} of {needed} tiles, {far} beyond 1 km, start {} m",
        drawn.len(),
        PlantTier::Native.cap(SizeClass::Tree),
        thin.x
    );
    assert!(!tiles.cap_reached(SizeClass::Tree));
    assert_eq!(tiles.cap_m(SizeClass::Tree), NO_CAP_M);
    assert!(drawn.len() <= PlantTier::Native.cap(SizeClass::Tree));
    assert!(drawn.len() > 8_000, "{}", drawn.len());
    assert_eq!(tiles.drawn(SizeClass::Tree), drawn.len());
    assert_eq!(placed, needed);
    assert!(far > 300, "{far} trees beyond 1 km");
    // What is submitted, not only the model of what shows (task review, Important 1).
    assert_submitted_within(
        &mut app,
        SizeClass::Tree,
        PlantTier::Native.cap(SizeClass::Tree),
    );
}

/// Where the cap still binds (a cap of 1,500 trees, about 110 m in rainforest: inside the full
/// meshes' range, so only the cap bounds their sets), it fades the farthest instances out by
/// distance: no drawn tree at or beyond the cap distance, at most the cap drawn, every needed
/// tile within it shown (no tile hidden), and the edge a circle: trees drawn near it in every
/// direction. One warning however long the camera stays.
#[test]
fn the_cap_fades_the_farthest_instances() {
    let mut caps = PlantTier::Native.caps();
    caps[SizeClass::Tree as usize] = 1_500;
    let mut app = plant_app(PlantSettings {
        tier: PlantTier::Native,
        mode: GenMode::Parallel,
        caps,
        crowds: false,
    });
    let grid = rainforest();
    let v = view(&grid, 10.0, 10.0, 5.0, DVec2::X);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    settle(&mut app);
    let warnings = app.world().resource::<PlantTiles>().cap_warnings();
    for _ in 0..10 {
        app.update();
    }
    let (drawn, thin) = drawn_trees(&app, camera);
    let tiles = app.world().resource::<PlantTiles>();
    let cap_m = tiles.cap_m(SizeClass::Tree);
    println!("{} trees drawn, cap distance {cap_m:.1} m", drawn.len());
    assert_eq!(thin.z, cap_m);
    assert!(tiles.cap_reached(SizeClass::Tree) && cap_m < NO_CAP_M);
    assert!(
        drawn.len() <= 1_500 && drawn.len() > 1_000,
        "{}",
        drawn.len()
    );
    assert!(drawn.iter().all(|(d, _)| *d < cap_m));
    // No tile is hidden for the cap: every placed tree tile the camera needs is shown.
    assert!(
        tiles
            .placed()
            .filter(|t| t.key.class == SizeClass::Tree)
            .all(|t| t.shown)
    );
    // A circle: in each of 8 directions, a tree drawn beyond 85% of the cap distance.
    let world = app.world();
    let mut sectors = [false; 8];
    for t in world.resource::<PlantTiles>().placed() {
        if t.key.class != SizeClass::Tree {
            continue;
        }
        for p in t.plants.iter() {
            let to = DVec2::new(p.local_m.x - camera.x, p.local_m.z - camera.z);
            let d = to.length() as f32;
            if plant_fade(p.seed, d, thin) > 0.0 && d > 0.85 * cap_m {
                let a = to.y.atan2(to.x) + std::f64::consts::PI;
                sectors[((a / std::f64::consts::TAU * 8.0) as usize).min(7)] = true;
            }
        }
    }
    assert_eq!(sectors, [true; 8]);
    assert_eq!(warnings, tiles.cap_warnings());
    assert_eq!(warnings, 1);
    // What is submitted: the sets drop the instances beyond the cap distance too...
    assert_submitted_within(&mut app, SizeClass::Tree, 1_500);
    // ...and never one that shows: every drawn tree is in the set of each pool of its kind
    // that can draw it at its distance.
    let held = drawn_trees_unheld(&mut app, camera, thin);
    assert_eq!(held, 0, "{held} drawn trees missing from their pools' sets");
}

/// How many trees whose fade is above 0 are missing from the set of a pool of their kind that
/// can draw them (their variant has the pool's part, the pool's LOD range covers their 3D
/// distance).
fn drawn_trees_unheld(app: &mut App, camera: DVec3, thin: Vec4) -> usize {
    use std::collections::{HashMap, HashSet};
    use timefly::scene::plant_tag;
    let mut sets: HashMap<Entity, HashSet<u32>> = HashMap::new();
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &ScatterSet)>();
    for (e, s) in q.iter(world) {
        sets.insert(e, s.instances.iter().map(|i| i.tag).collect());
    }
    let mut missing = 0;
    for t in world.resource::<PlantTiles>().placed() {
        if t.key.class != SizeClass::Tree || !t.shown {
            continue;
        }
        for p in t.plants.iter() {
            let to = p.local_m - camera;
            let d = DVec2::new(to.x, to.z).length() as f32;
            if plant_fade(p.seed, d, thin) <= 0.0 {
                continue;
            }
            let d3 = to.length() as f32;
            let tag = plant_tag(p.biome, p.era, p.seed);
            for pool in &t.pools {
                let [lo, hi] = pool.lod_m;
                let can = pool.key.kind == p.kind
                    && d3 > lo
                    && d3 < hi
                    && pool.instances.iter().any(|i| i.tag == tag);
                if can && !sets.get(&pool.entity).is_some_and(|s| s.contains(&tag)) {
                    missing += 1;
                }
            }
        }
    }
    missing
}

/// The boulders drawn (fade above 0) in the shown tiles, as `(distance along the ground, fade)`,
/// and the boulder material's look.
fn drawn_boulders(app: &App, camera: DVec3) -> (Vec<(f32, f32)>, timefly::scatter::ScatterLook) {
    use timefly::boulders::field_fade;
    let world = app.world();
    let assets = world.resource::<PlantAssets>();
    let look = world
        .resource::<Assets<ScatterMaterial>>()
        .get(assets.boulder_material())
        .unwrap()
        .extension
        .look;
    let tiles = world.resource::<PlantTiles>();
    let grid = tiles.grid().unwrap().clone();
    let ground = timefly::terrain::ground_under_m(&grid, camera) as f32;
    let mut out = Vec::new();
    for t in tiles.placed() {
        if t.key.class != SizeClass::Boulder || !t.shown {
            continue;
        }
        for p in t.plants.iter() {
            let f = field_fade(
                &look,
                p.local_m.as_vec3(),
                camera.as_vec3(),
                ground,
                p.height_m,
            );
            if f > 0.0 {
                let d = DVec2::new(p.local_m.x - camera.x, p.local_m.z - camera.z).length();
                out.push((d as f32, f));
            }
        }
    }
    (out, look)
}

/// M4 Task 10: the densest boulder field (40 per hectare) never reaches the boulder cap, natively
/// or on the web: each boulder fades out where the terrain can no longer seat it, so far fewer
/// than the cap are drawn, every needed tile is placed, and what is submitted stays within it.
#[test]
fn the_densest_boulder_field_stays_within_its_cap() {
    for tier in [PlantTier::Native, PlantTier::Web] {
        let mut app = plant_app(PlantSettings {
            tier,
            mode: GenMode::Parallel,
            caps: tier.caps(),
            crowds: false,
        });
        let grid = outcrops();
        let v = view(&grid, 10.0, 10.0, 2.0, DVec2::X);
        let camera = v.camera_local_m;
        app.insert_resource(v);
        settle(&mut app);
        let (drawn, look) = drawn_boulders(&app, camera);
        let cap = tier.cap(SizeClass::Boulder);
        let tiles = app.world().resource::<PlantTiles>();
        let needed = needed_tiles(
            SizeClass::Boulder,
            f64::from(tier.range_m(SizeClass::Boulder)),
            camera,
            300.0,
            DVec2::X,
        )
        .len();
        let placed = tiles
            .placed()
            .filter(|t| t.key.class == SizeClass::Boulder && t.shown)
            .count();
        let far = drawn.iter().filter(|(d, _)| *d > 200.0).count();
        println!(
            "{tier:?}: {} boulders drawn of cap {cap}, {placed} of {needed} tiles, {far} beyond \
             200 m",
            drawn.len()
        );
        assert!(!tiles.cap_reached(SizeClass::Boulder));
        assert_eq!(tiles.cap_m(SizeClass::Boulder), NO_CAP_M);
        assert_eq!(look.field.y, NO_CAP_M);
        assert_eq!(placed, needed);
        assert!(
            drawn.len() > 300 && drawn.len() < cap / 2,
            "{}",
            drawn.len()
        );
        assert!(far > 20, "{far} boulders beyond 200 m");
        assert_submitted_within(&mut app, SizeClass::Boulder, cap);
    }
}

/// Where the boulder cap still binds (300), the farthest boulders fade out by distance, in a
/// circle: the material holds the cap distance, no drawn boulder lies at or beyond it, at most
/// the cap are drawn, every needed tile within it is shown, and one warning is logged.
#[test]
fn the_boulder_cap_fades_the_farthest() {
    let mut caps = PlantTier::Native.caps();
    caps[SizeClass::Boulder as usize] = 300;
    let mut app = plant_app(PlantSettings {
        tier: PlantTier::Native,
        mode: GenMode::Parallel,
        caps,
        crowds: false,
    });
    let grid = outcrops();
    let v = view(&grid, 10.0, 10.0, 2.0, DVec2::X);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    settle(&mut app);
    for _ in 0..10 {
        app.update();
    }
    let (drawn, look) = drawn_boulders(&app, camera);
    let tiles = app.world().resource::<PlantTiles>();
    let cap_m = tiles.cap_m(SizeClass::Boulder);
    println!("{} boulders drawn, cap distance {cap_m:.1} m", drawn.len());
    assert!(tiles.cap_reached(SizeClass::Boulder) && cap_m < NO_CAP_M);
    assert_eq!(look.field.y, cap_m);
    assert!(drawn.len() <= 300 && drawn.len() > 200, "{}", drawn.len());
    assert!(drawn.iter().all(|(d, _)| *d < cap_m));
    assert!(
        tiles
            .placed()
            .filter(|t| t.key.class == SizeClass::Boulder)
            .all(|t| t.shown)
    );
    assert_eq!(tiles.cap_warnings(), 1);
    assert_submitted_within(&mut app, SizeClass::Boulder, 300);
}

/// M4 Task 11: the fly collides only with what is placed and drawn. Before the tiles round it
/// are placed it has no obstacles (though the forest grows trees there); once they are, it has
/// their trunks, every one a placed tree's within reach, and no ground plant's.
#[test]
fn an_unplaced_tile_gives_no_obstacles() {
    use timefly::fly_camera::{FlyState, Obstacle};
    use timefly::scene::obstacles::{
        NearObstacles, OBSTACLE_REACH_M, buttress_obstacles, plant_obstacle,
    };
    let mut app = plant_app(PlantSettings::default());
    let grid = rainforest();
    let v = view(&grid, 0.0, 0.0, 3.0, DVec2::new(0.0, -1.0));
    let fly = v.camera_local_m - DVec3::new(0.0, 1.0, 3.0);
    app.insert_resource(v).insert_resource(FlyState {
        pos_m: fly,
        ..default()
    });
    app.update();
    let tiles = app.world().resource::<PlantTiles>();
    assert!(tiles.in_flight() > 0, "tiles are being placed");
    assert_eq!(tiles.placed().count(), 0);
    assert!(app.world().resource::<NearObstacles>().0.is_empty());
    settle(&mut app);
    app.update();
    let near = app.world().resource::<NearObstacles>().0.clone();
    assert!(near.len() > 10, "{} obstacles", near.len());
    let placed: Vec<Obstacle> = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.shown)
        .flat_map(|t| {
            t.plants
                .iter()
                .flat_map(|p| plant_obstacle(p).into_iter().chain(buttress_obstacles(p)))
                .collect::<Vec<_>>()
        })
        .collect();
    for o in &near {
        assert!(placed.contains(o), "{o:?} is no placed plant's");
        assert!((o.xz() - fly.xz()).length() <= OBSTACLE_REACH_M);
    }
    // The ground class (and the foliage shrubs) give none, though they grow here.
    let ground = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Ground)
        .map(|t| t.plants.len())
        .sum::<usize>();
    assert!(ground > 0, "ground plants grow here");
    for t in app.world().resource::<PlantTiles>().placed() {
        if t.key.class == SizeClass::Ground {
            assert!(t.plants.iter().all(|p| plant_obstacle(p).is_none()));
        }
    }
}

#[test]
fn both_tiers_limit_visible_shrubs_and_ground_plants() {
    for tier in [PlantTier::Native, PlantTier::Web] {
        let mut caps = tier.caps();
        caps[SizeClass::Shrub as usize] = 30;
        caps[SizeClass::Ground as usize] = 90;
        let mut app = plant_app(PlantSettings {
            tier,
            mode: GenMode::Parallel,
            caps,
            crowds: false,
        });
        let grid = rainforest();
        let v = view(&grid, 10.0, 10.0, 2.0, DVec2::X);
        let camera = v.camera_local_m;
        app.insert_resource(v);
        settle(&mut app);
        for class in [SizeClass::Shrub, SizeClass::Ground] {
            assert!(
                app.world().resource::<PlantTiles>().cap_reached(class),
                "{tier:?} {class:?}"
            );
            let (drawn, thin) = drawn_plants(&app, camera, class);
            assert_eq!(thin.z, app.world().resource::<PlantTiles>().cap_m(class));
            assert!(
                !drawn.is_empty() && drawn.len() <= caps[class as usize],
                "{tier:?} {class:?} drew {}",
                drawn.len()
            );
        }
    }
}
