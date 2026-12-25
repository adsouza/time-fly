use std::collections::{HashMap, HashSet};

use crate::scene::{PLANT_FADE_SHARE, full_mesh_range_m};
use timefly_core::terrain::blended_height_m;

use bevy::asset::AssetPlugin;
use bevy::render::storage::ShaderBuffer;
use timefly_core::deep_time::YearsBp;
use timefly_core::fauna::ranges::PerchedAnimal;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::region::biome::{BiomeClass, VegetationEra, vegetation_era};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{Field, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::place::place_tile;

use super::*;
use crate::plants::material::add_plant_material_systems;
use crate::region::ActiveRegion;
use crate::render_origin::RENDER_ORIGIN_STEP_M;
use crate::scatter::{ScatterMaterial, ScatterSlot, add_scatter_systems};
use crate::scene::GlobeCamera;
use crate::scene::plant_tag_parts;
use crate::scene::{PlantTileSystems, PlantView, canopy_floor_range, plant_range};
use crate::terrain::add_terrain_systems;
use crate::terrain::material::TerrainMaterial;
use timefly_core::vegetation::kinds::PlantKind;

/// A region of `biome` at `centre` and `age`: gentle ground about 300 m up, the ecology bytes
/// `[0, continent, 60, 255]`. Inner 257 texels, apron 129.
fn region(centre: RenderDir, age: YearsBp, biome: BiomeClass) -> Arc<RegionGrid> {
    region_with(centre, age, biome, 60)
}

/// [`region`] with the roughness byte `roughness`.
fn region_with(
    centre: RenderDir,
    age: YearsBp,
    biome: BiomeClass,
    roughness: u8,
) -> Arc<RegionGrid> {
    let era = vegetation_era(age);
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let elevation = (0..n)
            .map(|k| {
                let (r, c) = ((k / res as usize) as f32, (k % res as usize) as f32);
                300.0 + 20.0 * (c * 0.3).sin() * (r * 0.2).cos()
            })
            .collect();
        let mut f = Field::dry(
            res,
            size_m,
            elevation,
            vec![[biome as u8, era as u8, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, Continent::Eurasia as u8, roughness, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(centre, age, 1)
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

pub(in crate::plants) fn finland(age: YearsBp, biome: BiomeClass) -> Arc<RegionGrid> {
    region(geo_to_render(latlon_to_geo(62.0, 27.0)), age, biome)
}

/// A headless app with the terrain scene (from [`ActiveRegion`]), the scatter and plant pools
/// and the plants' streaming, placing in `mode`.
/// Plants as an entity each, whose pools these tests look into; `crowds` tests the drawing in crowds.
pub(in crate::plants) fn plant_app(mode: GenMode) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<TerrainMaterial>()
        .init_asset::<ScatterMaterial>()
        .init_asset::<PlantMaterial>();
    add_terrain_systems(&mut app);
    add_scatter_systems(&mut app);
    add_plant_material_systems(&mut app);
    add_plant_tile_systems(&mut app);
    app.add_systems(PostUpdate, sync_plant_view.before(PlantTileSystems));
    app.insert_resource(PlantSettings {
        mode,
        crowds: false,
        ..default()
    });
    app.world_mut()
        .spawn((GlobeCamera, Camera::default(), IsDefaultUiCamera));
    app
}

pub(in crate::plants) fn enter(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(ActiveRegion {
        grid: grid.clone(),
        frame: RegionFrame {
            center: grid.spec.center,
        },
    });
}

/// Puts the region camera `agl_m` over the ground at region-local `(x, z)`, looking along
/// `heading` (a unit `(x, z)`), once the scene has spawned it.
pub(in crate::plants) fn place_camera(app: &mut App, x: f64, z: f64, agl_m: f64, heading: DVec2) {
    for _ in 0..4 {
        if app.world().contains_resource::<TerrainScene>() {
            break;
        }
        app.update();
    }
    let grid = app.world().resource::<TerrainScene>().grid.clone();
    let y = f64::from(blended_height_m(&grid, x, z)) + agl_m;
    let origin = *app.world().resource::<RenderOrigin>();
    let at = origin.to_render(DVec3::new(x, y, z));
    let look = at + Vec3::new(heading.x as f32, 0.0, heading.y as f32);
    let world = app.world_mut();
    let mut q = world.query_filtered::<&mut Transform, With<RegionCamera>>();
    for mut t in q.iter_mut(world) {
        *t = Transform::from_translation(at).looking_at(look, Vec3::Y);
    }
}

/// A pool's dither level is what Bevy's shader makes of the same range: through both bands, whole
/// between them, and nothing outside, where Bevy draws no entity.
#[test]
fn a_pools_fade_is_bevys() {
    let range = ScatterRange::Dithered {
        start_m: 40.0,
        end_m: 100.0,
        margin_m: 16.0,
    };
    let key = PoolKey {
        kind: PlantKind::BroadleafTree,
        lod: PlantLod::Low,
        surface: PlantSurface::Foliage,
    };
    let material = TypeId::of::<PlantMaterial>();
    let pool = PlacedPool::new(key, material, Arc::from([]), Vec::new(), range, false);
    let levels = [
        31.9, 32.0, 36.0, 40.0, 47.9, 48.0, 91.9, 92.0, 100.0, 107.9, 108.0,
    ]
    .map(|m| pool.dither_level(m, false));
    let (none, whole) = (None, Some(0));
    assert_eq!(
        levels,
        [
            none,
            Some(-16),
            Some(-12),
            Some(-8),
            whole,
            whole,
            whole,
            whole,
            Some(8),
            Some(16),
            none
        ]
    );
    // The nearest LOD's range starts at the camera, without a band.
    let near = ScatterRange::Dithered {
        start_m: 0.0,
        end_m: 40.0,
        margin_m: 16.0,
    };
    let pool = PlacedPool::new(key, material, Arc::from([]), Vec::new(), near, false);
    assert_eq!(pool.dither_level(0.0, false), whole);
    assert_eq!(pool.dither_level(44.0, false), Some(12));
    assert_eq!(pool.dither_level(44.0, true), whole);
}

/// Updates until the tiles settle, returning the frames it took: at most `frames`, or longer
/// while the placement tasks (wall-time jobs on the shared pool, which other tests load) have
/// had under [`SETTLE_WALL_S`] (Task 11: one more system per frame tipped four of these over
/// a bare frame count under the parallel test run).
pub(in crate::plants) fn settle(app: &mut App, frames: usize) -> usize {
    let start = std::time::Instant::now();
    let mut frame = 0;
    loop {
        frame += 1;
        app.update();
        if app.world().resource::<PlantTiles>().settled() {
            return frame;
        }
        if frame >= frames && start.elapsed().as_secs_f64() > SETTLE_WALL_S {
            panic!("the plant tiles did not settle within {frame} frames");
        }
        // Native tasks run on the pool's threads: give them a moment.
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// [`settle`]'s wall-time allowance (s).
const SETTLE_WALL_S: f64 = 30.0;

/// Every placed tile holds exactly what placement gives for it on `grid`.
fn assert_tiles_from(app: &App, grid: &RegionGrid) {
    let tiles = app.world().resource::<PlantTiles>();
    let field = PlantField::new(grid, LodSettings::region());
    assert!(tiles.placed().count() > 0);
    for t in tiles.placed() {
        let want = place_tile(&field, t.key.class, t.key.rect());
        assert_eq!(&*t.plants, &want[..], "{:?}", t.key);
    }
}

/// The tags of every instance drawn by a pool under a placed tile.
fn drawn_tags(app: &mut App) -> Vec<u32> {
    let tiles: HashSet<Entity> = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .map(|t| t.entity)
        .collect();
    let world = app.world_mut();
    let mut q = world.query::<(&ScatterSet, &ChildOf)>();
    q.iter(world)
        .filter(|(s, parent)| s.kind == ScatterKind::Plants && tiles.contains(&parent.parent()))
        .flat_map(|(s, _)| s.instances.iter().map(|i| i.tag).collect::<Vec<_>>())
        .collect()
}

#[test]
fn a_high_camera_over_a_valley_still_needs_the_adjacent_ledge() {
    let mut grid = region(
        geo_to_render(latlon_to_geo(0.0, 0.0)),
        YearsBp(0.0),
        BiomeClass::Steppe,
    );
    let terrain = Arc::get_mut(&mut grid).unwrap();
    terrain.apron.size_m = 51_200.0;
    let field = &mut terrain.inner;
    field.size_m = 25_600.0;
    field.elevation_m_mut().fill(0.0);
    let camera = DVec3::new(0.0, 1000.0, 0.0);
    let n = field.res() as usize;
    field.elevation_m_mut()[n / 2 * n + n / 2 + 1] = 1000.0;
    assert_eq!(blended_height_m(&grid, 0.0, 0.0), 0.0);
    assert_eq!(blended_height_m(&grid, 100.0, 0.0), 1000.0);
    let tiles = needed_on_terrain(
        &grid,
        SizeClass::Shrub,
        250.0,
        camera,
        DVec2::X,
        DVec2::ZERO,
    );
    let ix = (100.0 / class_tile_m(SizeClass::Shrub)).floor() as i64;
    assert!(tiles.iter().any(|t| t.key.ix == ix && t.key.iz == 0));
    assert!(
        needed_on_terrain(
            &grid,
            SizeClass::Shrub,
            250.0,
            camera + DVec3::X * 2000.0,
            DVec2::X,
            DVec2::ZERO,
        )
        .is_empty()
    );
}

/// [`rect_segment_distance`] against a brute-force sampling of the segment and the square's
/// boundary.
#[test]
fn rect_segment_distance_matches_sampling() {
    let (min, max) = (DVec2::new(10.0, -5.0), DVec2::new(74.0, 59.0));
    let brute = |a: DVec2, b: DVec2| {
        let mut best = f64::INFINITY;
        for i in 0..=2_000 {
            let p = a.lerp(b, f64::from(i) / 2_000.0);
            best = best.min(p.distance(p.clamp(min, max)));
        }
        best
    };
    let mut rng = 0x2545_F491u64;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % 4_000) as f64 / 10.0 - 160.0
    };
    let mut crossing = 0;
    for _ in 0..2_000 {
        let (a, b) = (DVec2::new(next(), next()), DVec2::new(next(), next()));
        let d = rect_segment_distance(min, max, a, b);
        let want = brute(a, b);
        // The sampling overestimates by at most half a sample step.
        assert!(
            d <= want + 1e-9 && want - d < 0.5 * a.distance(b) / 2_000.0 + 1e-9,
            "{a} {b}: {d} vs {want}"
        );
        crossing += usize::from(d == 0.0);
    }
    assert!(crossing > 100, "{crossing} crossing segments");
    // A point segment is the point's distance; a segment through the square is 0.
    let p = DVec2::new(-20.0, 70.0);
    assert_eq!(
        rect_segment_distance(min, max, p, p),
        p.distance(DVec2::new(10.0, 59.0))
    );
    assert_eq!(
        rect_segment_distance(min, max, DVec2::new(0.0, 20.0), DVec2::new(100.0, 20.0)),
        0.0
    );
}

/// With a lead (the camera's path over the next [`PLACEMENT_LEAD_S`]), the tiles on the path
/// rank with the one the camera is in, ahead of nearer tiles beside it: the fix for trees
/// popping in beside a fast fly (2026-12-01).
#[test]
fn a_lead_ranks_the_tiles_on_the_path_first() {
    let camera = DVec3::new(100.0, 302.0, -50.0);
    let east = DVec2::X;
    let lead = DVec2::new(600.0, 0.0);
    let tiles = needed_tiles_led(SizeClass::Tree, 700.0, camera, 300.0, east, lead);
    let on_path: Vec<&NeededTile> = tiles.iter().filter(|t| t.priority_m == 0.0).collect();
    // The camera's tile (ix 0) and the tiles the next 600 m cross (to x = 700: ix 2).
    let keys: HashSet<(i64, i64)> = on_path.iter().map(|t| (t.key.ix, t.key.iz)).collect();
    assert_eq!(keys, HashSet::from([(0, -1), (1, -1), (2, -1)]));
    // They lead, nearest first.
    for (i, t) in on_path.iter().enumerate() {
        assert!(std::ptr::eq(*t, &tiles[i]));
    }
    // A tile 412 m along the path ranks before one 50 m beside it, though farther now.
    let at = |ix, iz| {
        tiles
            .iter()
            .position(|t| (t.key.ix, t.key.iz) == (ix, iz))
            .unwrap()
    };
    assert!(tiles[at(2, -1)].near_m > tiles[at(0, 0)].near_m);
    assert!(at(2, -1) < at(0, 0));
    // No lead: the plain ranking.
    assert_eq!(
        needed_tiles_led(SizeClass::Tree, 700.0, camera, 300.0, east, DVec2::ZERO),
        needed_tiles(SizeClass::Tree, 700.0, camera, 300.0, east)
    );
}

/// The camera's velocity, as the lead reads it: smoothed toward the steady speed, from rest
/// again after a jump.
#[test]
fn the_lead_follows_the_cameras_velocity() {
    let mut tiles = PlantTiles::default();
    let dt = 1.0 / 60.0;
    // 3 s: twelve smoothing times, 50 e^-12 m/s short.
    for i in 0..=180 {
        tiles.track_camera(DVec3::new(50.0 * f64::from(i) * dt, 300.0, 0.0), dt);
    }
    assert!(
        (tiles.velocity() - DVec2::new(50.0, 0.0)).length() < 0.01,
        "{}",
        tiles.velocity()
    );
    // A hop or a teleport is not a speed.
    tiles.track_camera(DVec3::new(10_000.0, 300.0, 0.0), dt);
    assert_eq!(tiles.velocity(), DVec2::ZERO);
    // A frame with no time (the first update) changes nothing.
    tiles.track_camera(DVec3::new(10_050.0, 300.0, 0.0), 0.0);
    assert_eq!(tiles.velocity(), DVec2::ZERO);
}

/// The trees a tree tile draws now as `(tile, seed)`: in a pool's set, inside that pool's LOD
/// range (3D) and with their thinning and cap fade above 0.
fn drawn_trees(tiles: &PlantTiles, camera: DVec3, thin: Vec4) -> HashSet<(TileKey, u32)> {
    let mut out = HashSet::new();
    for t in tiles
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Tree)
    {
        let r = t.key.rect();
        let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
        for pool in &t.pools {
            for i in pool.set.iter() {
                let at = anchor + i.translation.as_dvec3();
                let d3 = at.distance(camera) as f32;
                let along = DVec2::new(at.x - camera.x, at.z - camera.z).length() as f32;
                let seed = i.tag & 0xFF_FFFF;
                if d3 >= pool.lod_m[0]
                    && d3 <= pool.lod_m[1]
                    && crate::plants::thinning::plant_fade(seed, along, thin) > 0.0
                {
                    out.insert((t.key, seed));
                }
            }
        }
    }
    out
}

/// Trees popping in beside a fast, low fly on the web (2026-12-01). The low-flight bench's
/// descent (300 m to 2 m over 15 s at the boosted cruise for its height: 960 m/s at the top)
/// over boreal forest, with the web's tier placed time-boxed at a fixed amount of work a frame
/// ([`PlantTiles::work_box`]: a slow web placement, the same on every runner). Within
/// [`CLEAR_M`] ahead (3D), no tree is missing while it should show (its fade above one half:
/// a hole) and none starts drawing while it should already have shown from the previous
/// frame's camera (a pop). Ranked by their centre's distance from the camera, the tiles the
/// fly was about to reach waited behind the small tiles around it: thousands of holes and
/// hundreds of pops within 100 m.
#[test]
fn a_fast_low_fly_meets_no_missing_or_late_trees() {
    use crate::bench::region::LowPath;
    use crate::bench::region::path::SEGMENT_SECS;
    use crate::plants::thinning::thin_look;
    use bevy::time::TimeUpdateStrategy;
    const CLEAR_M: f64 = 150.0;
    const WORK_CELLS: usize = 800;
    let mode = GenMode::Budgeted {
        budget: web_plant_budget(),
    };
    let mut app = plant_app(mode);
    app.insert_resource(PlantSettings {
        tier: PlantTier::Web,
        mode,
        caps: PlantTier::Web.caps(),
        crowds: false,
    });
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
        16_667,
    )));
    let grid = finland(YearsBp(0.0), BiomeClass::Boreal);
    enter(&mut app, &grid);
    let path = LowPath::plan();
    let surface = |x: f64, z: f64| f64::from(blended_height_m(&grid, x, z));
    let pose = |app: &mut App, t: f32| {
        let fly = path.at(t, surface);
        let heading = DVec2::new(-f64::from(fly.yaw.sin()), -f64::from(fly.yaw.cos()));
        let origin = *app.world().resource::<RenderOrigin>();
        let at = origin.to_render(fly.pos_m);
        let look = at + Vec3::new(heading.x as f32, 0.0, heading.y as f32);
        let world = app.world_mut();
        let mut q = world.query_filtered::<&mut Transform, With<RegionCamera>>();
        for mut tr in q.iter_mut(world) {
            *tr = Transform::from_translation(at).looking_at(look, Vec3::Y);
        }
        heading
    };
    place_camera(&mut app, 0.0, 0.0, 300.0, DVec2::NEG_Y);
    pose(&mut app, 0.0);
    settle(&mut app, 20_000);
    app.world_mut()
        .resource_mut::<PlantTiles>()
        .record_placement_times();
    app.world_mut().resource_mut::<PlantTiles>().work_box = Some(WORK_CELLS);
    let field = PlantField::new(&grid, LodSettings::region());
    let start = thin_start_m(PlantTier::Web, SizeClass::Tree);
    let end = crate::plants::thinning::class_end_m(PlantTier::Web, SizeClass::Tree);
    let thin = |tiles: &PlantTiles| thin_look(start, tiles.cap_m(SizeClass::Tree));
    let mut camera = app.world().resource::<PlantView>().camera_local_m;
    let mut thin_before = thin(app.world().resource::<PlantTiles>());
    let mut before = drawn_trees(app.world().resource::<PlantTiles>(), camera, thin_before);
    let settled_trees = before.len();
    let placed_at_start = app
        .world()
        .resource::<PlantTiles>()
        .tile_place_ms(SizeClass::Tree)
        .len();
    let mut full: HashMap<TileKey, Vec<Plant>> = HashMap::new();
    let (mut holes, mut pops, mut checked) = (Vec::new(), Vec::new(), 0usize);
    let frames = (SEGMENT_SECS * 60.0) as u32;
    for frame in 1..=frames {
        let prev = camera;
        let heading = pose(&mut app, frame as f32 / 60.0);
        app.update();
        camera = app.world().resource::<PlantView>().camera_local_m;
        let tiles = app.world().resource::<PlantTiles>();
        let thin_now = thin(tiles);
        let now = drawn_trees(tiles, camera, thin_now);
        let ahead = |p: DVec3| {
            let to = DVec2::new(p.x - camera.x, p.z - camera.z);
            (p - camera).length() < CLEAR_M && to.dot(heading) > 0.5 * to.length()
        };
        // Pops: drawn now, not before, though clearly showing from the last camera (its fade
        // above a half, in the solid part of a LOD range: not a dither band).
        for &(key, seed) in now.difference(&before) {
            let tile = tiles.placed().find(|t| t.key == key).unwrap();
            let p = tile
                .plants
                .iter()
                .find(|p| p.seed & 0xFF_FFFF == seed)
                .unwrap();
            let then = p.local_m - prev;
            let along = DVec2::new(then.x, then.z).length() as f32;
            let d3 = then.length() as f32;
            let margin = PLANT_FADE_SHARE * full_mesh_range_m(SizeClass::Tree).unwrap();
            let solid = tile.pools.iter().any(|pool| {
                let lo = if pool.lod_m[0] > 0.0 {
                    pool.lod_m[0] + margin
                } else {
                    0.0
                };
                d3 > lo && d3 < pool.lod_m[1] - margin
            });
            if solid
                && along < 0.85 * end
                && crate::plants::thinning::plant_fade(seed, along, thin_before) > 0.5
                && ahead(p.local_m)
            {
                pops.push(((p.local_m - camera).length(), frame));
            }
        }
        // Holes, every sixth frame: trees of the needed tiles within reach ahead that should
        // show and don't.
        if frame % 6 == 0 {
            for t in needed_tiles(
                SizeClass::Tree,
                f64::from(end),
                camera,
                surface(camera.x, camera.z),
                heading,
            ) {
                if t.near_m > CLEAR_M {
                    continue;
                }
                let plants = full
                    .entry(t.key)
                    .or_insert_with(|| place_tile(&field, SizeClass::Tree, t.key.rect()));
                for p in plants.iter() {
                    let along =
                        DVec2::new(p.local_m.x - camera.x, p.local_m.z - camera.z).length() as f32;
                    let seed = p.seed & 0xFF_FFFF;
                    if ahead(p.local_m)
                        && crate::plants::thinning::plant_fade(seed, along, thin_now) > 0.5
                    {
                        checked += 1;
                        if !now.contains(&(t.key, seed)) {
                            holes.push(((p.local_m - camera).length(), frame));
                        }
                    }
                }
            }
        }
        before = now;
        thin_before = thin_now;
    }
    let placed = app
        .world()
        .resource::<PlantTiles>()
        .tile_place_ms(SizeClass::Tree)
        .len()
        - placed_at_start;
    let nearest = |v: &[(f64, u32)]| v.iter().map(|h| h.0).fold(f64::INFINITY, f64::min);
    println!(
        "{settled_trees} trees drawn when settled, {placed} tree tiles placed in flight, {checked} \
         checks; {} holes (nearest {:.0} m), {} pops (nearest {:.0} m) within {CLEAR_M} m ahead",
        holes.len(),
        nearest(&holes),
        pops.len(),
        nearest(&pops)
    );
    // Not vacuous: a forest, the flight outruns what was placed at the start, and trees ahead
    // were checked all the way down.
    assert!(settled_trees > 1_000, "{settled_trees} trees drawn");
    assert!(placed >= 20, "{placed} tree tiles placed in flight");
    assert!(checked > 10_000, "{checked} checks");
    assert!(
        holes.is_empty(),
        "{} holes, the first {:?}",
        holes.len(),
        holes.first()
    );
    assert!(
        pops.is_empty(),
        "{} pops, the first {:?}",
        pops.len(),
        pops.first()
    );
}

#[test]
fn needed_tiles_are_nearest_first_and_favour_the_heading() {
    let camera = DVec3::new(100.0, 302.0, -50.0);
    let east = DVec2::X;
    let tiles = needed_tiles(SizeClass::Shrub, 250.0, camera, 300.0, east);
    assert!(!tiles.is_empty());
    for w in tiles.windows(2) {
        assert!(w[0].priority_m <= w[1].priority_m);
    }
    // Every tile within the range plus a tile is listed; none farther.
    let reach = (314.0f64.powi(2) - 4.0).sqrt();
    for t in &tiles {
        let r = t.key.rect();
        let near = DVec2::new(
            camera.x.clamp(r.min_m[0], r.min_m[0] + 64.0),
            camera.z.clamp(r.min_m[1], r.min_m[1] + 64.0),
        );
        assert!(near.distance(DVec2::new(camera.x, camera.z)) <= reach);
        // Standing still, a tile's priority is its nearest point's distance.
        assert_eq!(t.near_m, near.distance(DVec2::new(camera.x, camera.z)));
        let ahead = (t.key.centre().x - camera.x) > 0.0;
        let want = if ahead {
            t.near_m / AHEAD_PRIORITY
        } else {
            t.near_m
        };
        assert!((t.priority_m - want).abs() < 1e-9, "{t:?}");
    }
    let all: HashSet<(i64, i64)> = tiles.iter().map(|t| (t.key.ix, t.key.iz)).collect();
    assert!(all.contains(&(5, 0)) && !all.contains(&(7, 0)), "east edge");
    // A tile ahead up to 1.45 times as far as one behind still comes first.
    let is_ahead = |t: &NeededTile| t.key.centre().x > camera.x;
    let mut pairs = 0;
    for (i, a) in tiles.iter().enumerate() {
        for (j, b) in tiles.iter().enumerate() {
            if is_ahead(a) && !is_ahead(b) && (1.2..1.45).contains(&(a.near_m / b.near_m)) {
                assert!(i < j, "{a:?} vs {b:?}");
                pairs += 1;
            }
        }
    }
    assert!(pairs > 10, "{pairs} pairs");
    // Too high up for the class: nothing.
    assert!(
        needed_tiles(
            SizeClass::Shrub,
            250.0,
            camera + DVec3::Y * 400.0,
            300.0,
            east
        )
        .is_empty()
    );
    assert!(
        !needed_tiles(
            SizeClass::Tree,
            1_200.0,
            camera + DVec3::Y * 400.0,
            300.0,
            east
        )
        .is_empty()
    );
}

#[test]
fn plant_ranges_share_their_crossfade_bands() {
    for tier in [PlantTier::Native, PlantTier::Web] {
        for class in STREAMED_CLASSES {
            let lods: Vec<PlantLod> = match (full_mesh_range_m(class), class) {
                (Some(_), SizeClass::Tree) => vec![PlantLod::Full, PlantLod::Mid, PlantLod::Low],
                (Some(_), _) => vec![PlantLod::Full, PlantLod::Low],
                (None, _) => vec![PlantLod::Full],
            };
            let ranges: Vec<_> = lods
                .iter()
                .map(|&l| plant_range(tier, class, l).visibility_range())
                .collect();
            assert_eq!(ranges[0].start_margin, 0.0..0.0, "{tier:?} {class:?}");
            if let [full, low] = &ranges[..] {
                assert_eq!(full.end_margin, low.start_margin, "{tier:?} {class:?}");
            }
            let end = ranges.last().unwrap().end_margin.clone();
            let range = tier.range_m(class);
            assert!(end.start < range && end.end > range, "{tier:?} {class:?}");
        }
    }
    assert_eq!(PlantTier::current(), PlantTier::Native);
    assert_eq!(PlantTier::Native.caps(), [12_000, 12_000, 30_000, 6_000]);
    assert_eq!(PlantTier::Web.caps(), [6_000, 6_000, 12_000, 3_000]);
}

#[test]
fn scaled_plant_ranges_share_crossfade_bands_and_keep_outer_end() {
    use crate::scene::{MODEL_LOD_STEPS, plant_range_scaled};
    for &scale in &MODEL_LOD_STEPS {
        for tier in [PlantTier::Native, PlantTier::Web] {
            for class in STREAMED_CLASSES {
                let lods: Vec<PlantLod> = match (full_mesh_range_m(class), class) {
                    (Some(_), SizeClass::Tree) => {
                        vec![PlantLod::Full, PlantLod::Mid, PlantLod::Low]
                    }
                    (Some(_), _) => vec![PlantLod::Full, PlantLod::Low],
                    (None, _) => vec![PlantLod::Full],
                };
                let ranges: Vec<_> = lods
                    .iter()
                    .map(|&l| plant_range_scaled(tier, class, l, scale).visibility_range())
                    .collect();
                assert_eq!(
                    ranges[0].start_margin,
                    0.0..0.0,
                    "{scale} {tier:?} {class:?}"
                );
                for pair in ranges.windows(2) {
                    assert_eq!(
                        pair[0].end_margin, pair[1].start_margin,
                        "{scale} {tier:?} {class:?}"
                    );
                }
                let end = ranges.last().unwrap().end_margin.clone();
                let range = tier.range_m(class);
                assert!(
                    end.start < range && end.end > range,
                    "{scale} {tier:?} {class:?}"
                );
            }
        }
    }
}

/// A kind's opaque and foliage pools hold its three variants in the same order, so each
/// instance draws the same variant's wood and leaves; an instance whose variant has no mesh of
/// a material is left out of that material's pool.
#[test]
fn a_kinds_pools_draw_the_same_variant_in_both_materials() {
    let mut app = plant_app(GenMode::Parallel);
    let grid = region(
        geo_to_render(latlon_to_geo(-3.5, -62.0)),
        YearsBp(0.0),
        BiomeClass::TropicalRainforest,
    );
    enter(&mut app, &grid);
    place_camera(&mut app, 500.0, 500.0, 5.0, DVec2::X);
    settle(&mut app, 400);
    let tiles = app.world().resource::<PlantTiles>();
    assert!(tiles.placed().count() > 0);
    assert!(
        SizeClass::ALL
            .iter()
            .all(|c| tiles.tile_place_ms(*c).is_empty())
    );
    let built: HashMap<(PlantKind, PlantLod), Vec<_>> = PlantKind::ALL
        .iter()
        .flat_map(|&k| {
            plant_lods(k)
                .iter()
                .map(move |&l| ((k, l), plant_meshes(k, l)))
        })
        .collect();
    let world = app.world_mut();
    let assets = world.resource::<PlantAssets>();
    let mut sets: HashMap<(Entity, PoolKey), Arc<[ScatterInstance]>> = HashMap::new();
    let tiles = world.resource::<PlantTiles>();
    let mut checked = 0;
    for t in tiles.placed().filter(|t| t.key.class != SizeClass::Boulder) {
        for placed in &t.pools {
            let (key, pool) = (placed.key, placed.entity);
            let set = world.get::<ScatterSet>(pool).unwrap();
            let p = world.get::<ScatterPool<PlantMaterial>>(pool).unwrap();
            let (handles, present) = assets.pool_meshes(&key).unwrap();
            assert_eq!(p.meshes(), handles);
            assert_eq!(p.material(), assets.material(t.key.class, key.surface));
            // The set is what the pool drew last (its instances that can show).
            assert_eq!(&set.instances[..], &placed.set[..]);
            let variants = &built[&(key.kind, key.lod)];
            for (v, &has) in present.iter().enumerate() {
                let part = match key.surface {
                    PlantSurface::Solid => &variants[v].opaque,
                    PlantSurface::Foliage => &variants[v].foliage,
                };
                assert_eq!(has, part.is_some());
            }
            for i in set.instances.iter() {
                assert!(present[i.shape(PLANT_VARIANTS)], "{key:?}");
            }
            // Every instance the pool can draw (its set is the prefix thinning leaves).
            sets.insert((t.entity, key), placed.instances.clone());
        }
        // Both materials of a kind and LOD hold every instance whose variant has that part.
        for p in t.plants.iter() {
            for &lod in plant_lods(p.kind) {
                for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                    let key = PoolKey {
                        kind: p.kind,
                        lod,
                        surface,
                    };
                    let Some((_, present)) = assets.pool_meshes(&key) else {
                        continue;
                    };
                    let tag = plant_tag(p.biome, p.era, p.seed);
                    let shape = ScatterInstance {
                        translation: Vec3::ZERO,
                        scale: 1.0,
                        yaw: 0.0,
                        tag,
                    }
                    .shape(PLANT_VARIANTS);
                    let held = sets
                        .get(&(t.entity, key))
                        .is_some_and(|s| s.iter().any(|i| i.tag == tag));
                    assert_eq!(held, present[shape], "{p:?} {key:?}");
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 1_000, "{checked}");
}

/// Review Focus 3: after a snapshot change, once settled, every tile holds the new grid's
/// plants: from 0 to 21 ka (boreal forest to tundra, both the Modern era), no plant keeps the
/// old biome; from 21 ka to 310 Ma, none keeps the old era's byte.
#[test]
fn a_snapshot_change_regrows_every_tile() {
    let mut app = plant_app(GenMode::Parallel);
    let today = finland(YearsBp(0.0), BiomeClass::Boreal);
    enter(&mut app, &today);
    place_camera(&mut app, 1_000.0, 2_000.0, 20.0, DVec2::Y);
    settle(&mut app, 400);
    assert_tiles_from(&app, &today);
    assert!(
        drawn_tags(&mut app)
            .iter()
            .all(|&t| plant_tag_parts(t).unwrap().0 == BiomeClass::Boreal)
    );
    for (from, to) in [
        (
            today.clone(),
            finland(YearsBp(21_000.0), BiomeClass::Tundra),
        ),
        (
            finland(YearsBp(21_000.0), BiomeClass::Tundra),
            finland(YearsBp::from_myr(310.0), BiomeClass::TemperateRainforest),
        ),
    ] {
        if !Arc::ptr_eq(&from, &today) {
            enter(&mut app, &from);
            settle(&mut app, 400);
        }
        enter(&mut app, &to);
        app.world_mut().write_message(RegionSnapshotChanged {
            from: from.spec.snapshot,
            to: to.spec.snapshot,
            spec: to.spec,
        });
        settle(&mut app, 400);
        assert_tiles_from(&app, &to);
        let (biome, era) = (
            BiomeClass::from_u8(to.inner.surface()[0][0]).unwrap(),
            vegetation_era(to.spec.snapshot),
        );
        let tags = drawn_tags(&mut app);
        assert!(!tags.is_empty());
        for t in tags {
            let (b, e, _) = plant_tag_parts(t).unwrap();
            assert_eq!((b, e), (biome, era), "an old plant survived");
        }
        // No pool outside the new tiles holds anything.
        let world = app.world_mut();
        let tile_entities: HashSet<Entity> = world
            .resource::<PlantTiles>()
            .placed()
            .map(|t| t.entity)
            .collect();
        let mut q = world.query::<(&ScatterSet, Option<&ChildOf>)>();
        for (s, parent) in q.iter(world) {
            if s.kind == ScatterKind::Plants && !s.instances.is_empty() {
                assert!(parent.is_some_and(|p| tile_entities.contains(&p.parent())));
            }
        }
    }
    assert_eq!(
        vegetation_era(YearsBp::from_myr(310.0)),
        VegetationEra::FirstForests
    );
}

/// A snapshot change whose message comes before the scene takes the new grid clears the tiles
/// at once and places nothing more until the new grid shows: the old era is never placed
/// again.
#[test]
fn a_snapshot_change_before_its_grid_places_nothing_old() {
    let mut app = plant_app(GenMode::Parallel);
    let today = finland(YearsBp(0.0), BiomeClass::Boreal);
    let ice_age = finland(YearsBp(21_000.0), BiomeClass::Tundra);
    enter(&mut app, &today);
    place_camera(&mut app, 1_000.0, 2_000.0, 20.0, DVec2::Y);
    settle(&mut app, 400);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: today.spec.snapshot,
        to: ice_age.spec.snapshot,
        spec: ice_age.spec,
    });
    for _ in 0..20 {
        app.update();
        std::thread::sleep(Duration::from_millis(1));
        let tiles = app.world().resource::<PlantTiles>();
        assert_eq!(tiles.placed().count() + tiles.in_flight(), 0);
    }
    enter(&mut app, &ice_age);
    settle(&mut app, 400);
    assert_tiles_from(&app, &ice_age);
}

/// A hop (a new grid 300 km east, no snapshot change) clears the old region's tiles on the
/// frame the scene takes the new grid; leaving the region despawns every plant pool.
#[test]
fn a_hop_clears_the_old_region_plants() {
    let mut app = plant_app(GenMode::Parallel);
    let a = finland(YearsBp(0.0), BiomeClass::Boreal);
    let east = RegionFrame {
        center: a.spec.center,
    }
    .local_to_dir(300_000.0, 0.0);
    let b = region(east, YearsBp(0.0), BiomeClass::TemperateBroadleaf);
    enter(&mut app, &a);
    place_camera(&mut app, -3_000.0, 500.0, 10.0, DVec2::X);
    settle(&mut app, 400);
    let old: HashSet<Entity> = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .flat_map(|t| t.pools.iter().map(|p| p.entity).chain([t.entity]))
        .collect();
    assert!(!old.is_empty());
    enter(&mut app, &b);
    for _ in 0..8 {
        app.update();
        let tiles = app.world().resource::<PlantTiles>();
        if tiles.grid().is_some_and(|g| Arc::ptr_eq(g, &b)) {
            break;
        }
    }
    let tiles = app.world().resource::<PlantTiles>();
    assert!(tiles.grid().is_some_and(|g| Arc::ptr_eq(g, &b)));
    assert!(tiles.placed().all(|t| !old.contains(&t.entity)));
    // The old tiles and pools are gone.
    app.update();
    for &e in &old {
        assert!(app.world().get_entity(e).is_err(), "{e:?} survived the hop");
    }
    settle(&mut app, 400);
    assert_tiles_from(&app, &b);
    // Leaving: no view, no tiles, no pools.
    app.world_mut().remove_resource::<ActiveRegion>();
    for _ in 0..4 {
        app.update();
    }
    assert!(!app.world().contains_resource::<PlantView>());
    assert_eq!(app.world().resource::<PlantTiles>().placed().count(), 0);
    let world = app.world_mut();
    let pools = world
        .query::<&ScatterPool<PlantMaterial>>()
        .iter(world)
        .count();
    let slots = world.query::<&ScatterSlot>().iter(world).count();
    assert_eq!((pools, slots), (0, 0));
}

/// The longest single unit of placement work the web's time box can start just inside its
/// budget and must then finish (ruling M-1), measured here, in the same process and under the
/// same load as the run it bounds: a tile's placer made (its boundary projected), one step of
/// [`CELLS_PER_STEP`] cells, and one placed tile installed (its pools built), over the tiles
/// round the camera of every streamed class. Timed on the thread's CPU clock
/// ([`thread_cpu_time`]), as [`time_box_holds`] times the frames it bounds.
fn longest_place_unit_ms(grid: &Arc<RegionGrid>, camera: DVec3, slowdown: u32) -> f64 {
    use bevy::ecs::system::RunSystemOnce;
    let mode = GenMode::Budgeted {
        budget: web_plant_budget(),
    };
    let mut app = plant_app(mode);
    app.insert_resource(PlantSettings {
        tier: PlantTier::Web,
        mode,
        caps: PlantTier::Web.caps(),
        crowds: false,
    });
    app.update();
    let field = PlantField::new(grid, LodSettings::region());
    let ms = |t: Duration| thread_cpu_time().saturating_sub(t).as_secs_f64() * 1e3;
    let mut longest = 0.0f64;
    for class in STREAMED_CLASSES {
        for (ix, iz) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
            let key = TileKey { class, ix, iz };
            let t = thread_cpu_time();
            let mut placer = slowed(slowdown, || TilePlacer::new(&field, class, key.rect()));
            longest = longest.max(ms(t));
            loop {
                let t = thread_cpu_time();
                let done = slowed(slowdown, || placer.step(&field, CELLS_PER_STEP));
                longest = longest.max(ms(t));
                if done {
                    break;
                }
            }
            let plants = placer.finish();
            let install = app
                .world_mut()
                .run_system_once(
                    move |mut commands: Commands,
                          assets: Res<PlantAssets>,
                          settings: Res<PlantSettings>,
                          mut tiles: ResMut<PlantTiles>| {
                        let t = thread_cpu_time();
                        slowed(slowdown, || {
                            tiles.install(
                                &mut commands,
                                &assets,
                                &settings,
                                key,
                                plants.clone(),
                                camera,
                                1.0,
                            );
                        });
                        ms(t)
                    },
                )
                .expect("the install runs");
            longest = longest.max(install);
        }
    }
    longest
}

/// The time box works (ruling M-3: the mechanism, not the runner's speed): with a budget, a
/// frame spends at most the budget plus the longest single unit of work placing
/// ([`longest_place_unit_ms`]: the box checks the clock between units, so it can overshoot by
/// at most one), however many tiles a dense forest needs; the placement still finishes.
///
/// The budget is the web's [`WEB_PLANT_BUDGET_MS`], or four units where a unit is slower than
/// that allows (CI's `ci-test` profile builds the dependencies unoptimised: a 1.7 ms unit on
/// its 4-vCPU runner), passed through [`GenMode::Budgeted`]; the production budget itself is
/// Task 13's wasm bench. The unit is measured in the same run, under the same load, as the
/// median of three measurements (so one preempted step does not stand for it). Frames and units
/// are timed on the stream thread's CPU clock ([`thread_cpu_time`]), not the wall clock: the
/// box itself stops on the wall clock, so preemption only ends a frame's placing sooner, but on
/// a loaded runner a preempted frame's wall time is the other tests' work, not the
/// placement's. On the wall clock, CI's 4-vCPU check job (the suite's own threads plus the
/// light test binaries beside it) failed with 52 of 229 busy frames over, the bookkeeping that
/// places nothing stalling 6.5 ms against 0.5 ms alone (2026-12-05). Some frames may still
/// pass the bound: on a Mac, units measured on a performance core and run on an efficiency core
/// (the measured unit is bimodal, about 0.3 or 0.6 ms); over 18 parallel runs 0–11 frames of
/// about 270 busy ones did. So up to one busy frame in ten (at least two) may (ruling M-1). A
/// placement with no time box finishes every tile in flight in the frame it meets them, and
/// fails.
#[test]
fn placement_never_blocks_a_frame_on_the_web() {
    time_box_holds(1);
}

/// [`placement_never_blocks_a_frame_on_the_web`] on a runner six times slower (every placer
/// step and install spinning five times its own length again, [`slowed`]): the budget grows to
/// four of its units and the box still holds (ruling M-3; CI's unoptimised `ci-test` profile).
#[test]
fn the_time_box_holds_on_a_slow_runner() {
    time_box_holds(6);
}

/// The time-box check at `slowdown` (see [`placement_never_blocks_a_frame_on_the_web`]).
fn time_box_holds(slowdown: u32) {
    let grid = region(
        geo_to_render(latlon_to_geo(-3.5, -62.0)),
        YearsBp(0.0),
        BiomeClass::TropicalRainforest,
    );
    let camera = DVec3::new(0.0, f64::from(blended_height_m(&grid, 0.0, 0.0)) + 2.0, 0.0);
    let mut units = [0.0f64; 3].map(|_| longest_place_unit_ms(&grid, camera, slowdown));
    units.sort_by(f64::total_cmp);
    let unit = units[1];
    let budget_ms = WEB_PLANT_BUDGET_MS.max(4.0 * unit);
    let mode = GenMode::Budgeted {
        budget: Duration::from_secs_f64(budget_ms / 1e3),
    };
    let mut app = plant_app(mode);
    app.insert_resource(PlantSettings {
        tier: PlantTier::Web,
        mode,
        caps: PlantTier::Web.caps(),
        crowds: false,
    });
    app.world_mut().resource_mut::<PlantTiles>().slowdown = slowdown;
    enter(&mut app, &grid);
    place_camera(&mut app, 0.0, 0.0, 2.0, DVec2::X);
    let bound = budget_ms + unit;
    let (mut worst, mut worst_wall, mut busy, mut frames, mut stream, mut over) =
        (0.0f64, 0.0f64, 0, 0, 0.0f64, 0);
    loop {
        app.update();
        frames += 1;
        let tiles = app.world().resource::<PlantTiles>();
        let place = tiles.place_cpu_ms();
        worst = worst.max(place);
        worst_wall = worst_wall.max(tiles.place_ms());
        over += usize::from(place > bound);
        stream = stream.max(tiles.stream_ms() - tiles.place_ms());
        busy += usize::from(place > 0.5 * budget_ms);
        if tiles.settled() {
            break;
        }
        assert!(frames < 20_000, "not settled");
    }
    println!(
        "slowdown {slowdown}: {frames} frames, {busy} busy, {over} over {bound:.3} ms (a {budget_ms:.3} ms budget and \
         a {unit:.3} ms unit), worst {worst:.3} ms placing ({worst_wall:.3} ms wall), {stream:.3} ms most \
         bookkeeping (wall)"
    );
    // Not vacuous: the work took many frames of the budget.
    assert!(busy > 10, "{busy} busy frames");
    assert_tiles_from(&app, &grid);
    let allowed = (busy / 10).max(2);
    assert!(
        over <= allowed,
        "{over} frames placed for more than {bound:.3} ms (worst {worst:.3} ms); {allowed} allowed"
    );
}

/// A recentre of the render origin moves the tiles' pools (their anchors' place in render
/// space) and nothing else: no tile is placed again, no set replaced, no slot rewritten.
#[test]
fn recentring_moves_tile_anchors_only() {
    let mut app = plant_app(GenMode::Parallel);
    let grid = finland(YearsBp(0.0), BiomeClass::Boreal);
    enter(&mut app, &grid);
    place_camera(&mut app, 9_000.0, 0.0, 10.0, DVec2::X);
    settle(&mut app, 400);
    // Let the pools' slots settle too.
    for _ in 0..4 {
        app.update();
    }
    let snapshot = |app: &mut App| {
        let world = app.world_mut();
        let tiles: Vec<(TileKey, u64, Vec<Entity>)> = {
            let t = world.resource::<PlantTiles>();
            let mut v: Vec<_> = t
                .placed()
                .map(|p| (p.key, p.order, p.pools.iter().map(|x| x.entity).collect()))
                .collect();
            v.sort_by_key(|x| x.1);
            v
        };
        let mut pools: Vec<(Entity, Vec3, *const [ScatterInstance])> = world
            .query::<(Entity, &Transform, &ScatterSet, &ScatterPool<PlantMaterial>)>()
            .iter(world)
            .map(|(e, t, s, _)| (e, t.translation, Arc::as_ptr(&s.instances)))
            .collect();
        pools.sort_by_key(|p| p.0);
        let mut slots: Vec<(Entity, Transform)> = world
            .query::<(Entity, &Transform, &ScatterSlot)>()
            .iter(world)
            .map(|(e, t, _)| (e, *t))
            .collect();
        slots.sort_by_key(|s| s.0);
        (tiles, pools, slots)
    };
    let (tiles, pools, slots) = snapshot(&mut app);
    assert!(!pools.is_empty() && !slots.is_empty());
    // The origin steps east and the camera with it: the same region-local place.
    let step = RENDER_ORIGIN_STEP_M as f32;
    app.world_mut().resource_mut::<RenderOrigin>().origin_m.x += RENDER_ORIGIN_STEP_M;
    {
        let world = app.world_mut();
        let mut q = world.query_filtered::<&mut Transform, With<RegionCamera>>();
        for mut t in q.iter_mut(world) {
            t.translation.x -= step;
        }
    }
    app.update();
    let (tiles2, pools2, slots2) = snapshot(&mut app);
    assert_eq!(tiles, tiles2, "no tile placed again");
    assert_eq!(slots, slots2, "no slot rewritten");
    assert_eq!(pools.len(), pools2.len());
    for ((e, at, set), (e2, at2, set2)) in pools.iter().zip(&pools2) {
        assert_eq!((e, set), (e2, set2));
        assert!(
            ((at.x - step) - at2.x).abs() < 4e-3 && at.z == at2.z,
            "{at} -> {at2}"
        );
    }
}

/// Ruling R5-6: the terrain's canopy floor darkens out to the shrubs' range and fades over
/// their crossfade band, measured from the camera as the plants' ranges are.
#[test]
fn the_canopy_floor_ends_where_the_shrubs_do() {
    let (range, band) = canopy_floor_range(PlantTier::Native);
    assert_eq!((range, band), (250.0, 12.0));
    assert_eq!(canopy_floor_range(PlantTier::Web), (150.0, 12.0));
    let low = plant_range(PlantTier::Native, SizeClass::Shrub, PlantLod::Low).visibility_range();
    assert_eq!(low.end_margin, range - band / 2.0..range + band / 2.0);
    let look = crate::terrain::material::TerrainLook::default();
    assert_eq!(look.plants.xy(), Vec2::new(range, band));
    // The shader's fade is the core twin's, by the camera distance.
    use timefly_core::terrain::detail::canopy_floor_fade;
    assert_eq!(canopy_floor_fade(range - band / 2.0, range, band), 1.0);
    assert_eq!(canopy_floor_fade(range + band / 2.0, range, band), 0.0);
    const TERRAIN_WESL: &str = include_str!("../../../assets/shaders/terrain.wesl");
    for line in [
        "look.plants.x - 0.5 * look.plants.y, look.plants.x + 0.5 * look.plants.y, distance,",
        "let shade = CANOPY_FLOOR_SHADE * cover * forest * fade * canopy;",
        // The distance the texel is seen from: its size, from the camera's height.
        "detail_coarse_weight(lod_quad, quad), away, layer_rock,",
    ] {
        assert!(TERRAIN_WESL.contains(line), "{line}");
    }
    // The shade still applies when adaptive quality skips the close-range noise.
    let (_, without_noise) = TERRAIN_WESL.split_once("if noise_fade <= 0.0 {").unwrap();
    let (without_noise, _) = without_noise.split_once('}').unwrap();
    assert!(without_noise.contains("return CloseRange(vec3<f32>(1.0), shade);"));
    assert!(!TERRAIN_WESL.contains("CANOPY_FLOOR_FOOTPRINT_M"));
}

/// Each drawn plant's fade and whether it is held, for the trees and shrubs of the shown tiles
/// within 95% of their class's end: held means in the set of every pool of its kind that can
/// draw it (its variant has that pool's part) and whose LOD range covers its 3D distance.
fn drawn_state(app: &mut App) -> HashMap<u32, (f32, bool)> {
    use crate::plants::thinning::plant_fade;
    let camera = app.world().resource::<PlantView>().camera_local_m;
    let tier = app.world().resource::<PlantSettings>().tier;
    let world = app.world_mut();
    let mut sets: HashMap<Entity, HashSet<u32>> = HashMap::new();
    {
        let mut q = world.query::<(Entity, &ScatterSet)>();
        for (e, s) in q.iter(world) {
            sets.insert(e, s.instances.iter().map(|i| i.tag).collect());
        }
    }
    let assets = world.resource::<PlantAssets>();
    let materials = world.resource::<Assets<PlantMaterial>>();
    let mut out = HashMap::new();
    for t in world.resource::<PlantTiles>().placed().filter(|t| t.shown) {
        let class = t.key.class;
        // Ground plants have one LOD and no thinning; boulders fade by their own rule
        // (`boulder_sets_hold_every_drawn_boulder`).
        if matches!(class, SizeClass::Ground | SizeClass::Boulder) {
            continue;
        }
        let thin = materials
            .get(assets.material(class, PlantSurface::Solid))
            .unwrap()
            .extension
            .look
            .thin;
        let end = crate::plants::thinning::class_end_m(tier, class);
        let parts: Vec<(PoolKey, [f32; 2], HashSet<u32>, Entity)> = t
            .pools
            .iter()
            .map(|p| {
                (
                    p.key,
                    p.lod_m,
                    p.instances.iter().map(|i| i.tag).collect(),
                    p.entity,
                )
            })
            .collect();
        for p in t.plants.iter() {
            let to = p.local_m - camera;
            let d = DVec2::new(to.x, to.z).length() as f32;
            if d > 0.95 * end {
                continue;
            }
            let d3 = to.length() as f32;
            let tag = plant_tag(p.biome, p.era, p.seed);
            let held = parts
                .iter()
                .filter(|(k, [lo, hi], all, _)| {
                    k.kind == p.kind && all.contains(&tag) && d3 > *lo && d3 < *hi
                })
                .all(|(_, _, _, e)| sets.get(e).is_some_and(|s| s.contains(&tag)));
            out.insert(p.seed, (plant_fade(p.seed, d, thin), held));
        }
    }
    out
}

/// Every plant pool's set, as its instances' tags.
fn plant_sets(app: &mut App) -> HashMap<Entity, HashSet<u32>> {
    let world = app.world_mut();
    let mut q = world.query::<(Entity, &ScatterSet, &ScatterPool<PlantMaterial>)>();
    q.iter(world)
        .map(|(e, s, _)| (e, s.instances.iter().map(|i| i.tag).collect()))
        .collect()
}

/// The instances that entered or left a plant pool's set between two frames' [`plant_sets`].
fn membership_changes(
    before: &HashMap<Entity, HashSet<u32>>,
    after: &HashMap<Entity, HashSet<u32>>,
) -> usize {
    let empty = HashSet::new();
    after
        .keys()
        .chain(before.keys())
        .collect::<HashSet<_>>()
        .into_iter()
        .map(|e| {
            let (a, b) = (
                before.get(e).unwrap_or(&empty),
                after.get(e).unwrap_or(&empty),
            );
            a.symmetric_difference(b).count()
        })
        .sum()
}

/// The slots the plant pools visited in the last frame, and the time they took.
fn pool_writes(app: &App) -> (usize, usize, f64) {
    let s = app
        .world()
        .resource::<crate::scatter::ScatterPoolStats<PlantMaterial>>();
    (s.slots_visited, s.slots_changed, s.ms)
}

/// Ruling R9-1: as the camera moves 0.1 m a frame, every plant whose fade is above 0 is in its
/// pool's set, and a plant appears or disappears only inside its dither band (its fade then
/// at most 0.05): no popping, however the prefixes grow and shrink. Placement stays the
/// camera-independent placement.
#[test]
fn instances_fade_continuously_as_the_camera_moves() {
    let mut app = plant_app(GenMode::Parallel);
    let grid = finland(YearsBp(0.0), BiomeClass::Boreal);
    enter(&mut app, &grid);
    place_camera(&mut app, 0.0, 0.0, 30.0, DVec2::X);
    settle(&mut app, 2_000);
    let mut before = drawn_state(&mut app);
    let (mut toggles, mut banded, mut checked) = (0, 0, 0);
    for step in 1..=60 {
        place_camera(&mut app, 0.1 * f64::from(step), 0.0, 30.0, DVec2::X);
        app.update();
        let now = drawn_state(&mut app);
        for (seed, &(fade, held)) in &now {
            checked += 1;
            assert!(
                fade <= 0.0 || held,
                "step {step}: seed {seed:#x} fades {fade} unheld"
            );
            if fade > 0.0 && fade < 1.0 {
                banded += 1;
            }
            if let Some(&(was, was_held)) = before.get(seed) {
                let (shown, was_shown) = (fade > 0.0 && held, was > 0.0 && was_held);
                if shown != was_shown {
                    toggles += 1;
                    assert!(
                        was.max(fade) <= 0.05,
                        "step {step}: seed {seed:#x} popped ({was} -> {fade})"
                    );
                }
            }
        }
        before = now;
    }
    println!("{checked} checks, {banded} in a band, {toggles} toggles");
    assert!(banded > 1_000, "{banded} instances in their dither band");
    assert!(toggles > 0, "nothing crossed its band in 6 m");
    // Farther, in 5 m strides: the pools' prefixes grow ahead of the camera, so every plant
    // that shows is still held (past the prefixes' slack, a tenth of each tile's distance).
    let (mut regrown, mut bookkeeping) = (0, 0.0f64);
    // Task re-review: a set change touches the slots of the instances that changed, not every
    // slot after the first change.
    let mut sets = plant_sets(&mut app);
    let (mut stride_visits, mut stride_changes, mut stride_ms) = (0usize, 0usize, 0.0f64);
    for stride in 1..=40 {
        let x = 6.0 + 5.0 * f64::from(stride);
        place_camera(&mut app, x, 0.0, 30.0, DVec2::X);
        app.update();
        let now = plant_sets(&mut app);
        let changes = membership_changes(&sets, &now);
        let (visited, _, ms) = pool_writes(&app);
        assert!(
            visited <= 2 * changes + 64,
            "stride {stride}: {visited} slots visited for {changes} membership changes"
        );
        (stride_visits, stride_changes) = (stride_visits.max(visited), stride_changes.max(changes));
        stride_ms = stride_ms.max(ms);
        sets = now;
        let tiles = app.world().resource::<PlantTiles>();
        bookkeeping = bookkeeping.max(tiles.stream_ms() - tiles.place_ms());
        for (seed, &(fade, held)) in &drawn_state(&mut app) {
            assert!(
                fade <= 0.0 || held,
                "at {x} m: seed {seed:#x} fades {fade} unheld"
            );
        }
        regrown += app
            .world()
            .resource::<PlantTiles>()
            .placed()
            .flat_map(|t| t.pools.iter())
            .filter(|p| !p.set.is_empty() && p.set.len() < p.instances.len())
            .count();
    }
    // Every stride passes the deadline, so every tile's sets refresh: the bookkeeping's worst
    // frame (native).
    println!("worst bookkeeping with every set refreshed: {bookkeeping:.3} ms");
    assert!(regrown > 0);
    // Cruising at 0.4 m a frame (24 m/s at 60 Hz, the speed 30 m up): the refreshes spread over
    // the frames, and everything that shows stays held.
    let mut cruising = 0.0f64;
    let (mut cruise_visits, mut cruise_changes, mut cruise_ms) = (0usize, 0usize, 0.0f64);
    let mut sets = plant_sets(&mut app);
    for frame in 1..=120 {
        let x = 206.0 + 0.4 * f64::from(frame);
        place_camera(&mut app, x, 0.0, 30.0, DVec2::X);
        app.update();
        let now = plant_sets(&mut app);
        let changes = membership_changes(&sets, &now);
        let (visited, _, ms) = pool_writes(&app);
        assert!(
            visited <= 2 * changes + 64,
            "cruising {frame}: {visited} slots visited for {changes} membership changes"
        );
        if frame > 10 {
            (cruise_visits, cruise_changes) =
                (cruise_visits.max(visited), cruise_changes.max(changes));
            cruise_ms = cruise_ms.max(ms);
        }
        sets = now;
        let tiles = app.world().resource::<PlantTiles>();
        if frame > 10 {
            cruising = cruising.max(tiles.stream_ms() - tiles.place_ms());
        }
        for (seed, &(fade, held)) in &drawn_state(&mut app) {
            assert!(
                fade <= 0.0 || held,
                "cruising {frame}: seed {seed:#x} fades {fade} unheld"
            );
        }
    }
    println!("worst bookkeeping cruising at 0.4 m a frame: {cruising:.3} ms");
    println!(
        "plant pool writes: strides worst {stride_visits} slots ({stride_changes} membership \
         changes), {stride_ms:.3} ms; cruising worst {cruise_visits} slots ({cruise_changes} \
         changes), {cruise_ms:.3} ms"
    );
    assert_tiles_from(&app, &grid);
}

/// A Sonoran outcrop: rough hot desert (roughness 1, 40 boulders per hectare).
fn outcrops() -> Arc<RegionGrid> {
    region_with(
        geo_to_render(latlon_to_geo(32.0, -112.5)),
        YearsBp(0.0),
        BiomeClass::HotDesert,
        255,
    )
}

/// M4 Task 10: boulder tiles stream like the plants' but draw with the scatter material: one
/// `ScatterPool<ScatterMaterial>` per LOD (the fine meshes near, the coarse beyond), every pool
/// sharing the field boulders' material ([`SCATTER_MODE_FIELD`]), its slots on the class's
/// dithered ranges; each instance is its boulder (centre, radius, turn) with the plant tag of
/// its biome and era; and the material binds real (`u_int`) water textures, never the default
/// image.
#[test]
fn boulders_stream_with_the_scatter_material() {
    use crate::scatter::SCATTER_MODE_FIELD;
    use bevy::camera::visibility::VisibilityRange;
    let mut app = plant_app(GenMode::Parallel);
    let grid = outcrops();
    enter(&mut app, &grid);
    place_camera(&mut app, 40.0, -20.0, 2.0, DVec2::X);
    settle(&mut app, 2_000);
    let world = app.world_mut();
    let assets = world.resource::<PlantAssets>();
    let material = assets.boulder_material().clone();
    let look = world
        .resource::<Assets<ScatterMaterial>>()
        .get(&material)
        .unwrap()
        .extension
        .clone();
    assert_eq!(look.look.texel.z, SCATTER_MODE_FIELD);
    for h in [&look.inner_water, &look.apron_water] {
        assert_ne!(h.id(), Handle::<Image>::default().id());
    }
    let (fine, coarse) = (
        assets.boulder_meshes(PlantLod::Full).to_vec(),
        assets.boulder_meshes(PlantLod::Low).to_vec(),
    );
    assert_ne!(fine, coarse);
    let tiles = world.resource::<PlantTiles>();
    let boulder_tiles: Vec<&PlacedTile> = tiles
        .placed()
        .filter(|t| t.key.class == SizeClass::Boulder)
        .collect();
    let needed = needed_tiles(
        SizeClass::Boulder,
        400.0,
        world.resource::<PlantView>().camera_local_m,
        f64::from(blended_height_m(&grid, 40.0, -20.0)),
        DVec2::X,
    )
    .len();
    assert_eq!(boulder_tiles.len(), needed);
    let mut instances = 0;
    let mut slots_checked = 0;
    for t in &boulder_tiles {
        let anchor = DVec3::new(t.key.rect().min_m[0], 0.0, t.key.rect().min_m[1]);
        let by_tag: HashMap<u32, &Plant> = t
            .plants
            .iter()
            .map(|p| (plant_tag(p.biome, p.era, p.seed), p))
            .collect();
        assert_eq!(t.pools.len(), 2 * usize::from(!t.plants.is_empty()));
        for placed in &t.pools {
            assert_eq!(placed.key.kind, PlantKind::Boulder);
            let pool = world
                .get::<ScatterPool<ScatterMaterial>>(placed.entity)
                .expect("a scatter-material pool");
            assert!(
                world
                    .get::<ScatterPool<PlantMaterial>>(placed.entity)
                    .is_none()
            );
            assert_eq!(pool.material(), &material);
            let want = if placed.key.lod == PlantLod::Full {
                &fine
            } else {
                &coarse
            };
            assert_eq!(pool.meshes(), &want[..]);
            let range = plant_range(PlantTier::Native, SizeClass::Boulder, placed.key.lod);
            assert_eq!(pool.range(), range);
            assert_eq!(placed.instances.len(), t.plants.len());
            for i in placed.instances.iter() {
                let p = by_tag[&i.tag];
                assert_eq!(i.translation, (p.local_m - anchor).as_vec3());
                assert_eq!((i.scale, i.yaw), (p.height_m, p.yaw));
                let (biome, era, seed) = plant_tag_parts(i.tag).unwrap();
                assert_eq!((biome, era, seed), (p.biome, p.era, p.seed & 0xFF_FFFF));
            }
            instances += placed.instances.len();
            for &slot in pool.slots().iter().take(3) {
                let r = world.get::<VisibilityRange>(slot).unwrap();
                assert!(r == &range.visibility_range(), "a slot's range");
                slots_checked += 1;
            }
        }
    }
    println!(
        "{} boulder tiles, {instances} instances",
        boulder_tiles.len()
    );
    assert!(instances > 1_000 && slots_checked > 0, "{instances}");
    assert_tiles_from(&app, &grid);
}

/// Every field boulder whose fade ([`field_fade`], at the camera over the ground the terrain
/// measures from) is above 0 and whose 3D distance its pool's LOD range covers is in that pool's
/// set, as the camera moves at 2 m, 20 m and 150 m: sets change only where nothing shows. And a
/// boulder's fade is 0 at and beyond its reach.
#[test]
fn boulder_sets_hold_every_drawn_boulder() {
    use crate::boulders::field_fade;
    use crate::terrain::ground_under_m;
    let mut app = plant_app(GenMode::Parallel);
    let grid = outcrops();
    enter(&mut app, &grid);
    let (mut checked, mut fading, mut hidden) = (0usize, 0usize, 0usize);
    for agl in [2.0, 20.0, 150.0] {
        place_camera(&mut app, 0.0, 0.0, agl, DVec2::X);
        settle(&mut app, 2_000);
        for step in 0..30 {
            place_camera(
                &mut app,
                1.3 * f64::from(step),
                0.4 * f64::from(step),
                agl,
                DVec2::X,
            );
            app.update();
            let world = app.world_mut();
            let camera = world.resource::<PlantView>().camera_local_m;
            let ground = ground_under_m(&grid, camera) as f32;
            let assets = world.resource::<PlantAssets>();
            let look = world
                .resource::<Assets<ScatterMaterial>>()
                .get(assets.boulder_material())
                .unwrap()
                .extension
                .look;
            for t in world.resource::<PlantTiles>().placed() {
                if t.key.class != SizeClass::Boulder {
                    continue;
                }
                for placed in &t.pools {
                    let set: HashSet<u32> = world
                        .get::<ScatterSet>(placed.entity)
                        .unwrap()
                        .instances
                        .iter()
                        .map(|i| i.tag)
                        .collect();
                    let [lo, hi] = placed.lod_m;
                    for p in t.plants.iter() {
                        let fade = field_fade(
                            &look,
                            p.local_m.as_vec3(),
                            camera.as_vec3(),
                            ground,
                            p.height_m,
                        );
                        let d3 = (p.local_m - camera).length() as f32;
                        let along = (p.local_m - camera).xz().length() as f32;
                        let reach = plant_reach_m(SizeClass::Boulder, p, 0.0);
                        assert!(along < reach || fade == 0.0, "{p:?}: {fade} past its reach");
                        if !(t.shown && fade > 0.0 && d3 > lo && d3 < hi) {
                            hidden += usize::from(fade == 0.0);
                            continue;
                        }
                        checked += 1;
                        fading += usize::from(fade < 1.0);
                        let tag = plant_tag(p.biome, p.era, p.seed);
                        assert!(
                            set.contains(&tag),
                            "{agl} m, step {step}: {p:?} shows unheld"
                        );
                    }
                }
            }
        }
    }
    println!("{checked} drawn boulders held, {fading} of them fading, {hidden} faded out");
    assert!(
        checked > 10_000 && fading > 500 && hidden > 1_000,
        "{checked} {fading} {hidden}"
    );
}

/// M4 Task 10 (Task 9's retarget change, pinned for the field boulders): a field boulder pool
/// is sparse, as the plants' are: a new set, prefix or not, keeps drawing and rewrites only the
/// slots whose instance changed, all in the frame it arrives (a swap-remove: two slots; a
/// removal that shifts every later slot: those slots, still in one frame).
#[test]
fn field_boulder_pools_rewrite_only_changed_slots_and_keep_drawing() {
    use crate::scatter::ScatterPoolStats;
    let mut app = plant_app(GenMode::Parallel);
    let grid = outcrops();
    enter(&mut app, &grid);
    place_camera(&mut app, 0.0, 0.0, 2.0, DVec2::X);
    settle(&mut app, 2_000);
    let pool = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Boulder && t.shown)
        .flat_map(|t| t.pools.iter())
        .max_by_key(|p| p.set.len())
        .filter(|p| p.set.len() >= 20)
        .map(|p| p.entity)
        .expect("a boulder pool drawing 20 or more");
    let drawn = app
        .world()
        .get::<ScatterSet>(pool)
        .unwrap()
        .instances
        .clone();
    let visible = |app: &App| *app.world().get::<Visibility>(pool).unwrap();
    let show = |app: &mut App, v: Vec<ScatterInstance>| {
        app.world_mut().entity_mut(pool).insert(ScatterSet {
            kind: ScatterKind::Boulders,
            instances: v.into(),
        });
        app.update();
    };
    let visited = |app: &App| {
        app.world()
            .resource::<ScatterPoolStats<ScatterMaterial>>()
            .slots_visited
    };
    let mut swapped = drawn.to_vec();
    swapped.swap_remove(10);
    show(&mut app, swapped);
    assert_eq!(visible(&app), Visibility::Inherited);
    assert_eq!(visited(&app), 2, "slot 10 and the last");
    let shifted = drawn[1..].to_vec();
    let n = shifted.len();
    show(&mut app, shifted.clone());
    assert_eq!(visible(&app), Visibility::Inherited);
    // As long as the set it replaces (the swap-removed one): every slot differs, none hides.
    assert_eq!(visited(&app), n, "every slot from the first");
    let p = app
        .world()
        .get::<ScatterPool<ScatterMaterial>>(pool)
        .unwrap();
    assert!(p.settled());
}

/// Evicted pools are reused (review fix, Task 10): as the camera moves on, new tiles take pools
/// from the free list, the plants' and the boulders' alike, and every pool, new or reused, is of
/// its key's material type, with its key's meshes and material: a boulder pool is never handed a
/// plant-material pool, nor the reverse.
#[test]
fn evicted_pools_are_reused_only_for_their_own_key_and_material() {
    let mut app = plant_app(GenMode::Parallel);
    let grid = outcrops();
    enter(&mut app, &grid);
    // Pool entity -> the tile it last served.
    let mut served: HashMap<Entity, TileKey> = HashMap::new();
    let (mut boulder_reuses, mut plant_reuses) = (0, 0);
    for step in 0..5 {
        place_camera(&mut app, 1_500.0 * f64::from(step), 0.0, 2.0, DVec2::X);
        settle(&mut app, 4_000);
        let world = app.world();
        let assets = world.resource::<PlantAssets>();
        for t in world.resource::<PlantTiles>().placed() {
            for p in &t.pools {
                let plant = world.get::<ScatterPool<PlantMaterial>>(p.entity);
                let rock = world.get::<ScatterPool<ScatterMaterial>>(p.entity);
                if p.key.kind == PlantKind::Boulder {
                    assert!(plant.is_none(), "{:?} on a plant-material pool", p.key);
                    let pool = rock.expect("a scatter-material pool");
                    assert_eq!(p.material, std::any::TypeId::of::<ScatterMaterial>());
                    assert_eq!(pool.meshes(), assets.boulder_meshes(p.key.lod));
                    assert_eq!(pool.material(), assets.boulder_material());
                } else {
                    assert!(rock.is_none(), "{:?} on a scatter-material pool", p.key);
                    let pool = plant.expect("a plant-material pool");
                    assert_eq!(p.material, std::any::TypeId::of::<PlantMaterial>());
                    assert_eq!(pool.meshes(), assets.pool_meshes(&p.key).unwrap().0);
                    assert_eq!(pool.material(), assets.material(t.key.class, p.key.surface));
                }
                if let Some(old) = served.insert(p.entity, t.key)
                    && old != t.key
                {
                    if p.key.kind == PlantKind::Boulder {
                        boulder_reuses += 1;
                    } else {
                        plant_reuses += 1;
                    }
                }
            }
        }
    }
    println!("pools reused: {boulder_reuses} boulder, {plant_reuses} plant");
    assert!(
        boulder_reuses > 10 && plant_reuses > 10,
        "{boulder_reuses} {plant_reuses}"
    );
    assert_tiles_from(&app, &grid);
}

#[test]
fn wildlife_descent_to_a_dinosaur_mark_streams_the_full_sized_browser() {
    use crate::wildlife::{self, sightings::Sightings};
    use timefly_core::fauna::{Creature, ancient::Ancient, sightings::Sight};
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    let grid = region_with(
        geo_to_render(latlon_to_geo(45., -105.)),
        YearsBp::from_myr(150.),
        BiomeClass::Tundra,
        0,
    );
    enter(&mut app, &grid);
    place_camera(&mut app, 0., 0., 5000., DVec2::Y);
    for _ in 0..40 {
        app.update();
    }
    let spot = app
        .world()
        .resource::<Sightings>()
        .all()
        .filter(|s| s.sight == Sight::Land(Creature::Ancient(Ancient::Browser)))
        .map(|s| s.at)
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .expect("a sauropod visible from flying height");
    place_camera(&mut app, spot.x, spot.z, 50., DVec2::Y);
    settle(&mut app, 400);
    let mut poses = app
        .world_mut()
        .query_filtered::<&Transform, With<wildlife::Pose>>();
    let target = app.world().resource::<RenderOrigin>().to_render(spot);
    for _ in 0..60 {
        app.update();
        if poses
            .iter(app.world())
            .any(|t| t.translation.distance(target) < 0.1 && t.scale.x == 2.)
        {
            return;
        }
    }
    panic!("no full-size sauropod at {spot:?}");
}

#[test]
fn wildlife_snapshot_21ka() {
    check_wildlife_snapshot(0.021);
}

#[test]
fn wildlife_snapshot_50ka() {
    check_wildlife_snapshot(0.05);
}

#[test]
fn wildlife_snapshot_1ma() {
    check_wildlife_snapshot(1.);
}

#[test]
fn wildlife_snapshot_150ma() {
    check_wildlife_snapshot(150.);
}

#[test]
fn wildlife_snapshot_250ma() {
    check_wildlife_snapshot(250.);
}

#[test]
fn wildlife_snapshot_300ma() {
    check_wildlife_snapshot(300.);
}

#[test]
fn modern_moose_follow_boreal_tiles() {
    check_wildlife_snapshot(0.);
}

fn check_wildlife_snapshot(age: f64) {
    use crate::wildlife;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    let past = finland(
        YearsBp::from_myr(age),
        if age == 0. {
            BiomeClass::Boreal
        } else if age < 2. {
            BiomeClass::Steppe
        } else {
            BiomeClass::TemperateRainforest
        },
    );
    enter(&mut app, &past);
    place_camera(&mut app, 1000., 2000., 10., DVec2::Y);
    settle(&mut app, 400);
    let mut poses = app
        .world_mut()
        .query_filtered::<&ChildOf, With<wildlife::Pose>>();
    let parents: HashSet<_> = poses.iter(app.world()).map(ChildOf::parent).collect();
    assert!(!parents.is_empty(), "no wildlife at {age} Ma");
    let tiles = app.world().resource::<PlantTiles>();
    assert!(parents.iter().all(|id| {
        tiles
            .placed()
            .any(|tile| tile.entity == *id && tile.key.class == SizeClass::Shrub)
    }));
    let today = finland(YearsBp(0.), BiomeClass::TemperateRainforest);
    enter(&mut app, &today);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: past.spec.snapshot,
        to: today.spec.snapshot,
        spec: today.spec,
    });
    settle(&mut app, 400);
    assert_eq!(poses.iter(app.world()).count(), 0);
}

#[test]
fn perched_birds_follow_the_forest_and_clear_on_time_travel() {
    use crate::wildlife::birds;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>();
    birds::install(&mut app);
    let today = finland(YearsBp(0.), BiomeClass::TemperateBroadleaf);
    enter(&mut app, &today);
    place_camera(&mut app, 1000., 2000., 5., DVec2::Y);
    settle(&mut app, 400);
    // Fly to actual perches instead of assuming the starting point is wooded.
    let assets = app.world().resource::<PlantAssets>();
    let meshes = app.world().resource::<Assets<Mesh>>();
    let perch = |p: &Plant| birds::Perch::new(p, &today, assets, meshes);
    let (fork, top) = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree)
        .flat_map(|t| t.plants.iter())
        .filter_map(|p| {
            Some((
                perch(p)?.raptor_fork()?,
                p.local_m.y + f64::from(p.height_m),
            ))
        })
        .min_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()))
        .expect("a treetop raptor");
    assert!((fork.y - top - 0.32).abs() < 0.001);
    let tree = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree)
        .flat_map(|t| t.plants.iter())
        .filter(|p| perch(p).is_some_and(|b| b.has_nest()))
        .min_by_key(|p| p.seed)
        .expect("a tree with a nest")
        .local_m;
    place_camera(&mut app, tree.x, tree.z, 5., DVec2::Y);
    settle(&mut app, 400);
    app.update();
    let mut q = app
        .world_mut()
        .query::<(&birds::Slot, &Visibility, &Transform)>();
    assert!(q.iter(app.world()).any(|(slot, v, t)| slot.is_nest()
        && *v == Visibility::Inherited
        && t.translation.is_finite()));
    place_camera(&mut app, fork.x, fork.z, 15., DVec2::Y);
    settle(&mut app, 400);
    app.update();
    let origin = app.world().resource::<RenderOrigin>();
    assert!(q.iter(app.world()).any(|(slot, v, t)| {
        let at = origin.to_local(t.translation);
        slot.is_raptor_body()
            && *v == Visibility::Inherited
            && at.xz().distance(fork.xz()) < 0.5
            && (at.y - fork.y - 0.05).abs() < 0.001
    }));
    let heads = |world: &mut World| {
        world
            .query::<(&birds::Slot, &Visibility)>()
            .iter(world)
            .filter(|(_, v)| **v == Visibility::Inherited)
            .filter_map(|(slot, _)| slot.raptor_head())
            .collect::<Vec<_>>()
    };
    let finnish = heads(app.world_mut());
    assert!(!finnish.is_empty() && finnish.iter().all(|bald| !bald));

    // 35 Ma is inside the Australian songbird window but too early in Europe.
    // Both the regional exclusion and the older, global exclusion clear the pool.
    let mut from = today.spec.snapshot;
    for age in [35., 150.] {
        let past = finland(YearsBp::from_myr(age), BiomeClass::TemperateBroadleaf);
        enter(&mut app, &past);
        app.world_mut().write_message(RegionSnapshotChanged {
            from,
            to: past.spec.snapshot,
            spec: past.spec,
        });
        settle(&mut app, 400);
        assert!(
            q.iter(app.world())
                .all(|(_, v, _)| *v == Visibility::Hidden)
        );
        from = past.spec.snapshot;
    }

    // Reuse the slots in North America, where the bald eagle takes precedence.
    let america = forest_on(
        Continent::Americas,
        44.,
        -75.,
        BiomeClass::TemperateBroadleaf,
    );
    enter(&mut app, &america);
    app.world_mut().write_message(RegionSnapshotChanged {
        from,
        to: america.spec.snapshot,
        spec: america.spec,
    });
    place_camera(&mut app, 0., 0., 15., DVec2::Y);
    settle(&mut app, 400);
    let world = app.world();
    let fork = world
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree)
        .flat_map(|t| t.plants.iter())
        .find_map(|p| {
            birds::Perch::new(p, &america, world.resource(), world.resource())?.raptor_fork()
        })
        .expect("a North American eagle");
    place_camera(&mut app, fork.x, fork.z, 15., DVec2::Y);
    settle(&mut app, 400);
    app.update();
    let american = heads(app.world_mut());
    assert!(!american.is_empty() && american.iter().all(|bald| *bald));
}

fn forest_on(continent: Continent, lat: f64, lon: f64, biome: BiomeClass) -> Arc<RegionGrid> {
    let mut grid = region(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(0.), biome);
    let g = Arc::get_mut(&mut grid).unwrap();
    for field in [&mut g.inner, &mut g.apron] {
        for texel in field.ecology_mut() {
            texel[timefly_core::region::grid::ECOLOGY_CONTINENT] = continent as u8;
        }
    }
    grid
}

#[test]
fn perched_birds_include_macaws_in_the_amazon() {
    check_perched_animal(
        forest_on(
            Continent::Americas,
            -3.,
            -60.,
            BiomeClass::TropicalRainforest,
        ),
        PerchedAnimal::ScarletMacaw,
    );
}

#[test]
fn perched_birds_include_scops_owls_in_zimbabwe() {
    check_perched_animal(
        forest_on(Continent::Africa, -19., 29., BiomeClass::MonsoonSavanna),
        PerchedAnimal::AfricanScopsOwl,
    );
}

#[test]
fn tree_mammals_appear_on_suitable_hosts() {
    use BiomeClass::*;
    use PerchedAnimal::*;
    for (animal, continent, lat, lon, biome) in [
        (Koala, Continent::Australia, -33., 151., TemperateBroadleaf),
        (
            ThreeToedSloth,
            Continent::Americas,
            -3.,
            -60.,
            TropicalRainforest,
        ),
        (
            CommonMarmoset,
            Continent::Americas,
            -4.,
            -39.,
            MonsoonSavanna,
        ),
        (
            RingTailedLemur,
            Continent::Africa,
            -23.,
            44.,
            MonsoonSavanna,
        ),
    ] {
        check_perched_animal(forest_on(continent, lat, lon, biome), animal);
    }
}

fn check_perched_animal(grid: Arc<RegionGrid>, species: PerchedAnimal) {
    use crate::wildlife::birds;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>();
    birds::install(&mut app);
    enter(&mut app, &grid);
    place_camera(&mut app, 0., 0., 30., DVec2::Y);
    settle(&mut app, 400);
    let world = app.world();
    let fork = world
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree)
        .flat_map(|t| t.plants.iter())
        .find_map(|p| {
            birds::Perch::new(p, &grid, world.resource(), world.resource())?.fork_for(species)
        })
        .unwrap_or_else(|| panic!("missing {species:?} perch"));
    place_camera(&mut app, fork.x, fork.z, 30., DVec2::Y);
    settle(&mut app, 400);
    app.update();
    let mut q = app
        .world_mut()
        .query::<(&birds::Slot, &Visibility, &Transform)>();
    let origin = app.world().resource::<RenderOrigin>();
    assert!(q.iter(app.world()).any(|(slot, visibility, t)| {
        slot.is_body_for(species)
            && *visibility == Visibility::Inherited
            && origin.to_local(t.translation).distance(fork) < 0.5
    }));
}

#[test]
fn beach_scatter_requires_open_sandy_coast() {
    use timefly_core::{region::grid::SURFACE_SHORE, vegetation::place::beach_sand};
    let mut grid = finland(YearsBp(0.), BiomeClass::TemperateBroadleaf);
    let g = Arc::get_mut(&mut grid).unwrap();
    for f in [&mut g.inner, &mut g.apron] {
        f.elevation_m_mut().fill(0.45);
        f.water_level_m_mut().fill(0.);
    }
    assert!(!beach_sand(g, 0., 0.));
    for f in [&mut g.inner, &mut g.apron] {
        for s in f.surface_mut() {
            s[3] = SURFACE_SHORE;
        }
    }
    assert!(beach_sand(g, 0., 0.));
    for f in [&mut g.inner, &mut g.apron] {
        f.water_level_m_mut().fill(1.);
    }
    assert!(!beach_sand(g, 0., 0.));
    for f in [&mut g.inner, &mut g.apron] {
        f.water_level_m_mut().fill(0.);
        for s in f.surface_mut() {
            s[2] = 255;
        }
    }
    assert!(!beach_sand(g, 0., 0.));
}

#[test]
fn coconut_falls_once_from_the_curved_palm_and_bounces_on_sand() {
    use crate::plants::coconuts::Coconut;
    use timefly_core::{
        region::grid::SURFACE_SHORE,
        vegetation::{kinds::PlantKind, place::Plant},
    };
    let mut grid = finland(YearsBp(0.), BiomeClass::MonsoonSavanna);
    let g = Arc::get_mut(&mut grid).unwrap();
    for f in [&mut g.inner, &mut g.apron] {
        f.elevation_m_mut().fill(0.65);
        f.water_level_m_mut().fill(0.);
        for e in f.ecology_mut() {
            e[3] = 0;
        }
    }
    let mut v = PlantView {
        grid,
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(30., 2., 0.),
        heading: DVec2::X,
    };
    let palm = Plant {
        kind: PlantKind::Palm,
        seed: 3,
        yaw: 1.25,
        height_m: 12.,
        local_m: DVec3::new(0., 0.65, 0.),
        biome: BiomeClass::MonsoonSavanna,
        era: VegetationEra::Modern,
    };
    assert!(Coconut::new(&v, &palm).is_none());
    let g = Arc::get_mut(&mut v.grid).unwrap();
    for f in [&mut g.inner, &mut g.apron] {
        for s in f.surface_mut() {
            s[3] = SURFACE_SHORE;
        }
    }
    for seed in [1, 4098, 8193] {
        assert!(Coconut::new(&v, &Plant { seed, ..palm }).is_none());
    }
    // Finland has no coconut palms; Fiji always did, Puerto Rico only after 1550.
    assert!(Coconut::new(&v, &palm).is_none());
    let place = |v: &mut PlantView, lat: f64, lon: f64, age: f64| {
        let g = Arc::get_mut(&mut v.grid).unwrap();
        g.spec.center = geo_to_render(latlon_to_geo(lat, lon));
        g.spec.snapshot = YearsBp(age);
    };
    place(&mut v, 18.2, -66.5, 500.);
    assert!(Coconut::new(&v, &palm).is_none());
    place(&mut v, 18.2, -66.5, 0.);
    assert!(Coconut::new(&v, &palm).is_some());
    place(&mut v, -17.7, 177.4, 500.);
    let mut c = Coconut::new(&v, &palm).unwrap();
    let crown = c.position(&v, 0., 0.);
    assert!(crown.y > 9. && crown.xz().length() > 1.9);
    assert_eq!(c.position(&v, 5., 5.).y, crown.y);
    v.camera_local_m = DVec3::new(0., 2., 0.);
    let release = c.position(&v, 6., 6.);
    assert!((release.y - c.position(&v, 6.5, 6.5).y - 1.22625).abs() < 0.0001);
    let hit = 6. + (2. * (release.y - 0.793) / 9.81).sqrt();
    let impact = c.position(&v, hit, 8.);
    assert!((impact.y - 0.793).abs() < 0.001);
    assert!(c.position(&v, hit + 0.1, 8.).y > impact.y + 0.04);
    let rest = c.position(&v, 12., 12.);
    assert_eq!(release.xz(), rest.xz());
    assert!((rest.y - 0.793).abs() < 0.001);
    assert_eq!(rest, c.position(&v, 90., 90.));
}

#[test]
fn flytraps_snap_for_the_fly_and_clear_on_time_travel() {
    use crate::{
        fly_camera::FlyState,
        plants::flytraps::{self, Rosette},
    };
    use bevy::time::TimeUpdateStrategy;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )));
    flytraps::install(&mut app);
    let centre = geo_to_render(latlon_to_geo(34.23, -77.95));
    let lowland = |age| {
        let mut grid = region(centre, YearsBp(age), BiomeClass::TemperateBroadleaf);
        let g = Arc::get_mut(&mut grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.elevation_m_mut().fill(12.);
            f.water_level_m_mut().fill(0.);
        }
        grid
    };
    let today = lowland(0.);
    enter(&mut app, &today);
    place_camera(&mut app, 0., 0., 2., DVec2::Y);
    settle(&mut app, 400);
    let mut plants = app.world_mut().query::<(Entity, &Rosette)>();
    let (id, plant) = plants.iter(app.world()).next().expect("coastal flytrap");
    let pos_m = plant.at + DVec3::Y * 0.5;
    assert_eq!(plant.closed, [0.; 3]);
    app.insert_resource(FlyState { pos_m, ..default() });
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(app.world().get::<Rosette>(id).unwrap().closed, [1.; 3]);
    let past = lowland(50000.);
    enter(&mut app, &past);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: today.spec.snapshot,
        to: past.spec.snapshot,
        spec: past.spec,
    });
    settle(&mut app, 400);
    assert_eq!(plants.iter(app.world()).count(), 0);
}

#[test]
fn fruit_plants_follow_tropical_ground_tiles() {
    use crate::{
        plants::fruit::{self, FruitPlant},
        scatter::ScatterAnchor,
    };
    use timefly_core::vegetation::cultivated::Fruit;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>();
    fruit::install(&mut app);
    let centre = geo_to_render(latlon_to_geo(14., 101.));
    let past = region(centre, YearsBp(5000.), BiomeClass::MonsoonSavanna);
    enter(&mut app, &past);
    place_camera(&mut app, 0., 0., 2., DVec2::Y);
    settle(&mut app, 400);
    let mut q = app
        .world_mut()
        .query::<(&FruitPlant, &ScatterAnchor, &Transform, &ChildOf)>();
    let tiles = app.world().resource::<PlantTiles>();
    let origin = app.world().resource::<RenderOrigin>();
    let mut parents = HashSet::new();
    for (kind, anchor, transform, parent) in q.iter(app.world()) {
        assert_eq!(kind.0, Fruit::Banana);
        assert_eq!(transform.translation, origin.to_render(anchor.local_m));
        assert!(parents.insert(parent.parent()));
        assert!(
            tiles
                .placed()
                .any(|t| t.entity == parent.parent() && t.key.class == SizeClass::Ground)
        );
    }
    assert!(!parents.is_empty());
    let older = region(centre, YearsBp(50000.), BiomeClass::MonsoonSavanna);
    enter(&mut app, &older);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: past.spec.snapshot,
        to: older.spec.snapshot,
        spec: older.spec,
    });
    settle(&mut app, 400);
    assert_eq!(q.iter(app.world()).count(), 0);
}

#[test]
fn pumpkins_grow_on_cropland_but_not_pasture() {
    use crate::plants::fruit::{self, FruitPlant};
    use timefly_core::vegetation::cultivated::Fruit;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>();
    fruit::install(&mut app);
    let field = |age, crop, pasture| {
        let mut grid = region(
            geo_to_render(latlon_to_geo(40., -85.)),
            YearsBp(age),
            BiomeClass::TemperateBroadleaf,
        );
        let g = Arc::get_mut(&mut grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.elevation_m_mut().fill(110.);
            f.water_level_m_mut().fill(0.);
            f.landuse_mut().fill([crop, pasture, 0, 254]);
        }
        grid
    };
    let crops = field(0., 254, 0);
    enter(&mut app, &crops);
    place_camera(&mut app, 0., 0., 2., DVec2::Y);
    settle(&mut app, 400);
    let mut q = app.world_mut().query::<&FruitPlant>();
    assert!(q.iter(app.world()).any(|fruit| fruit.0 == Fruit::Pumpkin));
    let pasture = field(100., 0, 254);
    enter(&mut app, &pasture);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: crops.spec.snapshot,
        to: pasture.spec.snapshot,
        spec: pasture.spec,
    });
    settle(&mut app, 400);
    assert_eq!(q.iter(app.world()).count(), 0);
}

#[test]
fn pineapples_and_bananas_keep_out_of_fields() {
    use crate::plants::fruit::{self, FruitPlant};
    use timefly_core::vegetation::cultivated::Fruit;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>();
    fruit::install(&mut app);
    // São Tomé in the present, where a pineapple stood among a field's maize (Tony's
    // 2026-12-17 shot).
    let ground = |age, crop| {
        let mut grid = region(
            geo_to_render(latlon_to_geo(1.55, 7.4)),
            YearsBp(age),
            BiomeClass::TropicalRainforest,
        );
        let g = Arc::get_mut(&mut grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.elevation_m_mut().fill(110.);
            f.water_level_m_mut().fill(0.);
            f.landuse_mut().fill([crop, 0, 0, 254]);
        }
        grid
    };
    let open = ground(0., 0);
    enter(&mut app, &open);
    place_camera(&mut app, 0., 0., 2., DVec2::Y);
    settle(&mut app, 400);
    let mut q = app.world_mut().query::<&FruitPlant>();
    assert!(
        q.iter(app.world())
            .any(|fruit| matches!(fruit.0, Fruit::Pineapple | Fruit::Banana))
    );
    let fields = ground(1., 254);
    enter(&mut app, &fields);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: open.spec.snapshot,
        to: fields.spec.snapshot,
        spec: fields.spec,
    });
    settle(&mut app, 400);
    assert_eq!(q.iter(app.world()).count(), 0);
}

#[test]
fn crop_rows_spawn_only_in_low_flight_over_planted_fields() {
    use crate::plants::crops::{self, CropRow};
    let mut app = plant_app(GenMode::Parallel);
    crops::install(&mut app);
    let field = |age, crop, pasture| {
        let mut grid = region(
            geo_to_render(latlon_to_geo(40., -85.)),
            YearsBp(age),
            BiomeClass::TemperateBroadleaf,
        );
        let g = Arc::get_mut(&mut grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.elevation_m_mut().fill(110.);
            f.water_level_m_mut().fill(0.);
            f.landuse_mut().fill([crop, pasture, 0, 254]);
        }
        grid
    };
    let crops = field(0., 254, 0);
    enter(&mut app, &crops);
    let mut q = app.world_mut().query::<(
        &CropRow,
        &bevy::mesh::MeshTag,
        &bevy::camera::visibility::VisibilityRange,
    )>();
    place_camera(&mut app, 0., 0., 100., DVec2::Y);
    settle(&mut app, 400);
    assert_eq!(q.iter(app.world()).count(), 0);
    place_camera(&mut app, 0., 0., 2., DVec2::Y);
    settle(&mut app, 400);
    let rows: Vec<_> = q.iter(app.world()).collect();
    assert!(rows.len() > 10);
    assert!(
        rows.iter()
            .all(|(_, tag, range)| *tag == rows[0].1 && range.end_margin == (12.0..18.0))
    );
    let pasture = field(100., 0, 254);
    enter(&mut app, &pasture);
    app.world_mut().write_message(RegionSnapshotChanged {
        from: crops.spec.snapshot,
        to: pasture.spec.snapshot,
        spec: pasture.spec,
    });
    settle(&mut app, 400);
    assert_eq!(q.iter(app.world()).count(), 0);
}

#[test]
fn only_tiles_inside_their_class_cap_are_placed() {
    let tile = |class: SizeClass, near_m| NeededTile {
        key: TileKey {
            class,
            ix: 0,
            iz: 0,
        },
        distance_m: near_m,
        priority_m: near_m,
        near_m,
    };
    let mut caps = [f32::INFINITY; 4];
    caps[SizeClass::Shrub as usize] = 300.;
    assert!(within_cap(&tile(SizeClass::Shrub, 299.), &caps));
    assert!(!within_cap(&tile(SizeClass::Shrub, 300.), &caps));
    assert!(within_cap(&tile(SizeClass::Tree, 5_000.), &caps));
}

#[test]
fn live_model_lod_scale_drop_refreshes_plant_pool_ranges_and_slots() {
    use crate::scene::{ModelLodScale, plant_range_scaled};
    use bevy::camera::visibility::VisibilityRange;

    let mut app = plant_app(GenMode::Parallel);
    app.insert_resource(ModelLodScale::pinned(1.0));
    let grid = region(
        geo_to_render(latlon_to_geo(-3.5, -62.0)),
        YearsBp(0.0),
        BiomeClass::TropicalRainforest,
    );
    enter(&mut app, &grid);
    place_camera(&mut app, 500.0, 500.0, 5.0, DVec2::X);
    settle(&mut app, 400);

    let full_before = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.shown && t.key.class == SizeClass::Tree)
        .flat_map(|t| &t.pools)
        .find(|p| p.key.lod == PlantLod::Full && !p.instances.is_empty())
        .map(|p| p.lod_m)
        .expect("at least one shown full-LOD tree pool");

    app.insert_resource(ModelLodScale::pinned(0.30));
    app.update();

    let tier = app.world().resource::<PlantSettings>().tier;
    let mut checked_pools = 0usize;
    let mut checked_slots = 0usize;
    let pools_info: Vec<_> = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .filter(|t| t.shown)
        .flat_map(|t| {
            t.pools
                .iter()
                .filter(|p| p.key.kind != PlantKind::Boulder)
                .map(|p| (t.key.class, p.key.lod, p.lod_m, p.entity))
        })
        .collect();
    for (class, lod, lod_m, pool_entity) in pools_info {
        let want = plant_range_scaled(tier, class, lod, 0.30).visibility_range();
        assert_eq!(lod_m, [want.start_margin.start, want.end_margin.end]);
        if lod == PlantLod::Full && class == SizeClass::Tree {
            assert!(lod_m[1] < full_before[1]);
        }
        checked_pools += 1;
        if let Some(pool) = app.world().get::<ScatterPool<PlantMaterial>>(pool_entity) {
            for &slot in pool.slots() {
                if let Some(range) = app.world().get::<VisibilityRange>(slot) {
                    assert!(range == &want, "slot VisibilityRange did not rescale");
                    checked_slots += 1;
                }
            }
        }
    }
    assert!(checked_pools > 0);
    assert!(checked_slots > 0);
}

#[test]
fn architecture_plant_admission_respects_clearance_and_progress() {
    use SizeClass::{Boulder, Tree};
    assert!(!plant_candidate(Tree, false, false));
    assert!(plant_candidate(Boulder, false, false));
    assert!(!plant_candidate(Tree, true, true));
    assert!(plant_candidate(Tree, false, true));
    assert!(plant_admission(0, true));
    assert!(!plant_admission(1, true));
    assert!(!plant_admission(MAX_TILES_IN_FLIGHT, false));
}

/// Without crossfades each tree stands in the set of one level of detail, whose slots need no range.
#[test]
fn sudden_levels_of_detail_share_no_tree() {
    let class = SizeClass::Tree;
    let instances: Arc<[ScatterInstance]> = (0..800)
        .map(|i| ScatterInstance {
            translation: Vec3::new(i as f32, 0.0, 0.0),
            scale: 20.0,
            yaw: 0.0,
            tag: i,
        })
        .collect();
    let mut held = vec![0; instances.len()];
    for lod in [PlantLod::Full, PlantLod::Mid, PlantLod::Low] {
        let key = PoolKey {
            kind: PlantKind::BroadleafTree,
            lod,
            surface: PlantSurface::Solid,
        };
        let mut pool = PlacedPool::new(
            key,
            TypeId::of::<PlantMaterial>(),
            instances.clone(),
            vec![NO_CAP_M; instances.len()],
            plant_range_scaled(PlantTier::Web, class, lod, 1.0),
            true,
        );
        assert!(pool.refresh(Vec3::ZERO, NO_CAP_M, 0.0));
        for i in pool.set.iter() {
            held[i.tag as usize] += 1;
        }
    }
    let end_m = PlantTier::Web.range_m(class) as usize;
    assert!(held[..end_m].iter().all(|&times| times == 1));
    assert!(held[end_m..].iter().all(|&times| times == 0));
}

/// The same share of the time on a slow phone as on a computer, and more while trees are missing.
#[test]
fn a_slow_frame_gives_plants_a_share_of_it() {
    let ms = |ms: f64| Duration::from_secs_f64(ms / 1000.0);
    let paced = |frame, bare| paced_budget(web_plant_budget(), ms(frame), bare).as_secs_f64() * 1e3;
    assert!((paced(8.0, false) - WEB_PLANT_BUDGET_MS).abs() < 1e-6);
    assert!((paced(50.0, false) - 5.0).abs() < 1e-6);
    assert!((paced(50.0, true) - 12.5).abs() < 1e-6);
    // The first frame after a long hold.
    assert!((paced(3_000.0, true) - MOST_PLANT_BUDGET_MS).abs() < 1e-6);
}

#[test]
fn the_ground_is_bare_until_the_plants_in_sight_stand() {
    let mode = GenMode::Budgeted {
        budget: Duration::ZERO,
    };
    let grid = region(
        geo_to_render(latlon_to_geo(-3.5, -62.0)),
        YearsBp(0.0),
        BiomeClass::TropicalRainforest,
    );
    let mut app = plant_app(mode);
    enter(&mut app, &grid);
    place_camera(&mut app, 0.0, 0.0, 2.0, DVec2::X);
    let bare = |app: &App| {
        let settings = app.world().resource::<PlantSettings>();
        let (needed, _) = needed_by_class(app.world().resource(), settings, DVec2::ZERO);
        bare_in_sight(app.world().resource(), settings.tier, &needed)
    };
    app.update();
    app.update();
    assert!(bare(&app));
    app.world_mut().resource_mut::<PlantSettings>().mode = GenMode::Parallel;
    app.world_mut().resource_mut::<PlantTiles>().placing.clear();
    settle(&mut app, 2_000);
    assert!(!bare(&app));
}
