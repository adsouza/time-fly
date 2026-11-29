//! Headless tests of the plant tile streaming (M4 Task 9) through the public API: a synthetic
//! region grid, the plants' systems without the renderer or the terrain, and the view written
//! by the test.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::math::Vec4;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly::plants::meshes::PlantLod;
use timefly::plants::thinning::{NO_CAP_M, class_end_m, plant_fade};
use timefly::plants::tiles::{PlantAssets, PlantTiles, PlantView, PoolKey, TileKey, needed_tiles};
use timefly::plants::{
    PlantMaterial, PlantSettings, PlantSurface, PlantTier, add_headless_plant_systems,
};
use timefly::region::GenMode;
use timefly::scatter::ScatterSet;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::worldgen::biome::{BiomeClass, VegetationEra};
use timefly_core::worldgen::generate::{Field, RegionGrid, RegionSpec};
use timefly_core::worldgen::{APRON_SIZE_M, REGION_SIZE_M};

/// Flat rainforest 300 m up: inner 257 texels, apron 129.
fn rainforest() -> Arc<RegionGrid> {
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            size_m,
            vec![300.0; n],
            vec![
                [
                    BiomeClass::TropicalRainforest as u8,
                    VegetationEra::Modern as u8,
                    0,
                    0
                ];
                n
            ],
        );
        for e in f.ecology.iter_mut() {
            *e = [0, Continent::Americas as u8, 40, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(-3.5, -62.0)), YearsBp(0.0), 1)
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
        .init_asset::<PlantMaterial>();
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

fn settle(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
        if app.world().resource::<PlantTiles>().settled() {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("not settled within {frames} frames");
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
    let world = app.world();
    let assets = world.resource::<PlantAssets>();
    let thin = world
        .resource::<Assets<PlantMaterial>>()
        .get(assets.material(SizeClass::Tree, PlantSurface::Foliage))
        .unwrap()
        .extension
        .look
        .thin;
    let tier = world.resource::<PlantSettings>().tier;
    let end = class_end_m(tier, SizeClass::Tree);
    let mut out = Vec::new();
    for t in world.resource::<PlantTiles>().placed() {
        if t.key.class != SizeClass::Tree || !t.shown {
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

/// What is submitted for drawing: the instances in the trees' scatter sets, summed over the
/// placed tiles' pools of each (LOD, surface).
fn submitted_trees(app: &mut App) -> Vec<((PlantLod, PlantSurface), usize)> {
    let pools: Vec<(PoolKey, Entity)> = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree && t.shown)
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
            let lod = [PlantLod::Full, PlantLod::Low][usize::from(l)];
            let surface = [PlantSurface::Solid, PlantSurface::Foliage][usize::from(s)];
            ((lod, surface), n)
        })
        .collect()
}

/// Every (LOD, surface) of the trees submits at most 1.2 times the cap.
fn assert_submitted_within(app: &mut App, cap: usize) {
    let sums = submitted_trees(app);
    println!("submitted tree instances by (LOD, surface): {sums:?}");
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
    });
    let grid = rainforest();
    let v = view(&grid, 10.0, 10.0, 5.0, DVec2::X);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    settle(&mut app, 4_000);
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
    assert_submitted_within(&mut app, PlantTier::Native.cap(SizeClass::Tree));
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
    });
    let grid = rainforest();
    let v = view(&grid, 10.0, 10.0, 5.0, DVec2::X);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    settle(&mut app, 2_000);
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
    assert_submitted_within(&mut app, 1_500);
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
    use timefly::plants::plant_tag;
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
