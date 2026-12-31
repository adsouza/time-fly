//! Headless tests of the settlement streaming and drawing (M5 plan Task 12, Step 2): tiles fill
//! nearest first, the two tiers share their band on the region camera's layer, the caps hold and
//! warn once, leaving the region despawns every building, and a stale placement is dropped.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::region::biome::{BiomeClass, vegetation_era};
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::settlement::bce_age;
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::continent::Continent;

use super::material::SettlementMaterial;
use super::pools::CapState;
use super::tiles::{Band, SettlementTileKey, TileLayout, needed_settlement_tiles, tier_ranges};
use super::*;
use crate::scene::BUILDING_BLOCK_RANGE_M;
use crate::scene::PlantView;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::BoxObstacles;

mod billboards;
mod pillars;

/// Mohenjo-daro, at the centre of the test region.
fn mohenjo_daro() -> RenderDir {
    geo_to_render(latlon_to_geo(27.32917, 68.13889))
}

/// A flat hot plain 60 m up round Mohenjo-daro in 2260 BCE, no water, no ice.
fn plain() -> Arc<RegionGrid> {
    plain_round(mohenjo_daro())
}

/// [`plain`] round another place.
fn plain_round(centre: RenderDir) -> Arc<RegionGrid> {
    let age = bce_age(2260.0);
    let era = vegetation_era(age) as u8;
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            size_m,
            vec![60.0; n],
            vec![[BiomeClass::HotDesert as u8, era, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, Continent::Eurasia as u8, 60, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 129,
            apron_res: 65,
            ..RegionSpec::new(centre, age, 1)
        },
        inner: field(129, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

/// The [`SettlementsReady`] messages seen.
#[derive(Resource, Default)]
struct Ready(Vec<SettlementsReady>);

fn collect(mut read: MessageReader<SettlementsReady>, mut ready: ResMut<Ready>) {
    ready.0.extend(read.read().copied());
}

/// A headless app with the settlement systems and `settings`.
fn app(settings: SettlementSettings) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<SettlementMaterial>()
        .init_resource::<Ready>()
        .add_systems(Last, collect);
    add_headless_settlement_systems(&mut app);
    let mut settings = settings;
    settings.block_crowds = false;
    app.insert_resource(settings);
    app
}

/// Placement on the main thread, unbounded (each frame places every tile it needs).
fn unbounded() -> SettlementSettings {
    SettlementSettings {
        budgeted: Some(Duration::from_secs(600)),
        ..default()
    }
}

fn look_from(app: &mut App, grid: &Arc<RegionGrid>, x: f64, z: f64) {
    app.insert_resource(PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(x, 110.0, z),
        heading: DVec2::new(0.0, 1.0),
    });
}

/// Updates until the needed tiles are all shown (at most `frames`), returning the keys shown in
/// the order they were installed.
fn settle(app: &mut App, frames: usize) -> Vec<SettlementTileKey> {
    let mut order: Vec<SettlementTileKey> = Vec::new();
    for _ in 0..frames {
        app.update();
        let tiles = app.world().resource::<SettlementTiles>();
        let mut new: Vec<SettlementTileKey> = tiles
            .shown()
            .map(|(k, _)| *k)
            .filter(|k| !order.contains(k))
            .collect();
        new.sort();
        order.extend(new);
        if !app.world().resource::<Ready>().0.is_empty() {
            return order;
        }
    }
    panic!("the settlement tiles did not settle within {frames} frames");
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

#[test]
fn surveyed_roads_follow_curvature_after_the_camera_flies_in() {
    let mut app = app(unbounded());
    let grid = plain();
    app.init_asset::<StandardMaterial>()
        .init_asset::<crate::landmarks::surface::SurfaceMaterial>()
        .add_systems(PostUpdate, survey::draw.after(SettlementTileSystems));
    let centre = survey::CHUNK_M / 2.;
    look_from(&mut app, &grid, centre + 3000., centre);
    settle(&mut app, 60);
    {
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        let tile = tiles
            .shown
            .get_mut(&SettlementTileKey { ix: 0, iz: 0 })
            .unwrap();
        let layout = Arc::make_mut(&mut tile.layout);
        Arc::make_mut(&mut layout.survey.chunks).insert((0, 0), default());
    }
    app.update();
    let world = app.world_mut();
    let chunk = world
        .query_filtered::<Entity, With<survey::SurveyChunk>>()
        .single(world)
        .unwrap();
    // At 3 km the drop exceeds the road's 23 cm surface offset.
    assert!(world.get::<Transform>(chunk).unwrap().translation.y < -0.23);
    for distance in [0., 1800., 400.] {
        look_from(&mut app, &grid, centre + distance, centre);
        app.update();
        let y = app.world().get::<Transform>(chunk).unwrap().translation.y;
        assert_eq!(y, -timefly_core::terrain::curvature_drop_m(distance) as f32);
    }
}

#[test]
fn tiles_fill_nearest_first_and_report_once() {
    let grid = plain();
    let mut app = app(unbounded());
    // Exercise the normal geographic pack lookup in a populated region with no OHM
    // building evidence for this year. Its Indus layouts still fill and reserve the tile.
    app.init_asset::<survey::Pack>()
        .init_asset_loader::<survey::Loader>();
    look_from(&mut app, &grid, 0.0, 0.0);
    let order = settle(&mut app, 60);
    assert!(
        app.world()
            .resource::<SettlementTiles>()
            .shown()
            .all(|(_, tile)| tile.layout.survey.ground.is_empty())
    );
    let camera = DVec2::ZERO;
    let needed = needed_settlement_tiles(camera, f64::from(BUILDING_BLOCK_RANGE_M));
    assert_eq!(order.len(), needed.len());
    // Two a frame, nearest first: no tile shown before a nearer one.
    let d: Vec<f64> = order.iter().map(|k| k.distance_m(camera)).collect();
    for pair in d.windows(2) {
        assert!(pair[0] <= pair[1] + 1e-9, "{d:?}");
    }
    let ready = app.world().resource::<Ready>().0.clone();
    assert_eq!(ready.len(), 1, "{ready:?}");
    let tiles = app.world().resource::<SettlementTiles>();
    let buildings: usize = tiles.shown().map(|(_, t)| t.layout.buildings.len()).sum();
    let colliders: usize = tiles
        .shown()
        .flat_map(|(_, t)| t.layout.buildings.iter())
        .map(|b| b.obstacles().count())
        .sum();
    assert_eq!(ready[0].buildings as usize, buildings);
    // Mohenjo-daro stands here, so there are buildings, each a collider (a courtyard house four,
    // one per wing round its courtyard), drawn in the tiers whose reach it is in.
    assert!(buildings > 1_000, "{buildings}");
    app.update();
    let (full, block) = drawn_in_tiers(&app, DVec3::new(0.0, 110.0, 0.0));
    assert!(full > 0 && block > 0 && full + block < 2 * buildings);
    assert_eq!(count::<SettlementBuilding>(&mut app), full + block);
    assert!(colliders > buildings, "no courtyard houses: {colliders}");
    assert_eq!(app.world().resource::<BoxObstacles>().len(), colliders);
    // Settled: more frames change nothing and report nothing more.
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(app.world().resource::<Ready>().0.len(), 1);
}

/// The town's ambient murmur waits for this (`crate::audio::beds`): a tile draws once it is shown
/// and has spawned a building, and only for the grid it was placed from.
#[test]
fn a_tile_draws_once_its_buildings_spawn() {
    let grid = plain();
    let here = SettlementTileKey::containing(DVec2::ZERO);
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    assert!(
        !app.world()
            .resource::<SettlementTiles>()
            .drawing(&grid, here)
    );
    settle(&mut app, 60);
    app.update();
    let tiles = app.world().resource::<SettlementTiles>();
    let shown = tiles.shown().find(|(k, _)| **k == here).map(|(_, t)| t);
    assert!(shown.is_some_and(|t| !t.layout.buildings.is_empty()));
    assert!(tiles.drawing(&grid, here));
    // Another grid's (the next region's, or the next era's) town is not drawn yet.
    assert!(!tiles.drawing(&plain(), here));
    // Far beyond the tiles placed.
    assert!(!tiles.drawing(&grid, SettlementTileKey { ix: 50, iz: 50 }));
    use crate::scene::DrawnSettlements;
    let drawn = app.world().resource::<DrawnSettlements>();
    assert!(drawn.contains(&grid, DVec2::ZERO));
    assert!(!drawn.contains(&plain(), DVec2::ZERO));
    // Wait until the caps have finished spawning, then a stationary view needs no publication.
    for _ in 0..60 {
        app.update();
    }
    let published = |app: &App| {
        app.world()
            .resource_ref::<DrawnSettlements>()
            .last_changed()
    };
    let before = published(&app);
    app.update();
    assert_eq!(published(&app), before);
    for (_, tile) in app.world().resource::<SettlementTiles>().shown() {
        assert_eq!(
            tile.occupied_slots,
            tile.full.iter().chain(&tile.block).flatten().count()
        );
    }
    app.world_mut().remove_resource::<PlantView>();
    app.update();
    assert!(
        !app.world()
            .resource::<DrawnSettlements>()
            .contains(&grid, DVec2::ZERO)
    );
}

/// How many buildings of the shown tiles are within the full tier's reach and the block tier's,
/// seen from `camera`.
fn drawn_in_tiers(app: &App, camera: DVec3) -> (usize, usize) {
    let (mut full, mut block) = (0, 0);
    for (_, t) in app.world().resource::<SettlementTiles>().shown() {
        for b in &t.layout.buildings {
            let c = b.building.footprint.centre;
            let d = DVec3::new(c[0], f64::from(b.ground_m), c[1]).distance(camera) as f32;
            full += usize::from(d < BUILDING_FULL_RANGE_M + TIER_BAND_M / 2.0);
            block += usize::from(
                d > BUILDING_FULL_RANGE_M - TIER_BAND_M / 2.0 && d < BUILDING_BLOCK_RANGE_M,
            );
        }
    }
    (full, block)
}

/// M5 Task 15 (the journey bench's memory): a building has an entity in a tier only while it is
/// in that tier's reach (plus `SLOT_KEEP_M`), so moving away despawns the near buildings' full
/// meshes, and coming back spawns them again.
#[test]
fn only_buildings_in_a_tiers_reach_have_entities() {
    use super::pools::SLOT_KEEP_M;
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    app.update();
    let full_reach = BUILDING_FULL_RANGE_M + TIER_BAND_M / 2.0;
    let check = |app: &mut App, camera: DVec3| {
        let tiles = app.world().resource::<SettlementTiles>();
        let (mut spawned, mut missing) = (0, 0);
        for (_, t) in tiles.shown() {
            for (k, b) in t.layout.buildings.iter().enumerate() {
                let c = b.building.footprint.centre;
                let d = DVec3::new(c[0], f64::from(b.ground_m), c[1]).distance(camera) as f32;
                if let Some(e) = t.full[k] {
                    spawned += 1;
                    assert!(d < full_reach + SLOT_KEEP_M, "a full mesh {d} m away");
                    assert!(app.world().get_entity(e).is_ok());
                } else if d < full_reach {
                    missing += 1;
                }
            }
        }
        assert_eq!(missing, 0, "buildings in the full reach without their mesh");
        spawned
    };
    let near = check(&mut app, DVec3::new(0.0, 110.0, 0.0));
    assert!(near > 0);
    // 2 km east: none of the centre's full meshes are left.
    look_from(&mut app, &grid, 2_000.0, 0.0);
    for _ in 0..3 {
        app.update();
    }
    check(&mut app, DVec3::new(2_000.0, 110.0, 0.0));
    let world = app.world_mut();
    let fulls = world
        .query::<&SettlementBuilding>()
        .iter(world)
        .filter(|b| !b.block)
        .count();
    let tiles = app.world().resource::<SettlementTiles>();
    let listed: usize = tiles
        .shown()
        .map(|(_, t)| t.full.iter().flatten().count())
        .sum();
    assert_eq!(
        fulls, listed,
        "a despawned mesh is still listed, or the reverse"
    );
    // Back at the centre: the same full meshes again.
    look_from(&mut app, &grid, 0.0, 0.0);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(check(&mut app, DVec3::new(0.0, 110.0, 0.0)), near);
}

#[test]
fn the_tiers_share_their_band() {
    let (full, block) = tier_ranges(Band::Any);
    // The full tier fades out exactly where the block tier fades in, over a band (the dither).
    assert_eq!(full.end_margin, block.start_margin);
    let band = full.end_margin.clone();
    assert!(band.start < BUILDING_FULL_RANGE_M && band.end > BUILDING_FULL_RANGE_M);
    assert!((band.end - band.start - TIER_BAND_M).abs() < 1e-6);
    assert_eq!(full.start_margin, 0.0..0.0);
    assert_eq!(block.end_margin.end, BUILDING_BLOCK_RANGE_M);

    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    let world = app.world_mut();
    let mut q = world.query::<(
        &SettlementBuilding,
        &VisibilityRange,
        Has<NotShadowCaster>,
        Option<&RenderLayers>,
    )>();
    let (mut fulls, mut blocks) = (0, 0);
    for (b, range, unshadowed, layers) in q.iter(world) {
        // The region camera draws the terrain layer only: on the default layer nothing shows.
        assert_eq!(layers, Some(&RenderLayers::layer(TERRAIN_LAYER)));
        if b.block {
            blocks += 1;
            assert!(*range == block);
            assert!(unshadowed, "blocks cast no shadows (R8)");
        } else {
            fulls += 1;
            assert!(*range == full);
            assert!(!unshadowed);
        }
    }
    assert!(fulls > 0);
    assert!(blocks > 0);
}

/// The settlement tiles round `camera` at Mohenjo-daro in the order they would be placed.
fn placing_order(camera: DVec2) -> Vec<SettlementTileKey> {
    use super::stepped::{StepClock, Stepped, Wanted, reaches_trees};
    use super::tiles::{SettlementSource, TileJob, wanted_detail};
    let source = SettlementSource::of(plain(), LodSettings::region(), default(), None);
    let mut tiles: Vec<Wanted> = needed_settlement_tiles(camera, f64::from(BUILDING_BLOCK_RANGE_M))
        .into_iter()
        .map(|(k, d)| (k, d, wanted_detail(d)))
        .collect();
    let mut near = tiles.clone();
    near.retain(|(_, d, _)| reaches_trees(*d));
    let mut stepped = Stepped::default();
    let mut clock = StepClock::new(Duration::from_secs(600), Duration::ZERO);
    assert!(
        stepped.look_through(&near, &source, &mut clock, |(k, _, detail)| {
            Some(TileJob::with_detail(&source, k, detail))
        })
    );
    stepped.order(&mut tiles, camera);
    tiles.into_iter().map(|(k, ..)| k).collect()
}

#[test]
fn a_town_comes_first_only_near_its_houses() {
    let town = SettlementTileKey { ix: 0, iz: 0 };
    assert_eq!(placing_order(DVec2::splat(200.0))[0], town);
    // Over its tile's far corner the ground without a town comes first: trees wait for it.
    let camera = DVec2::splat(3_500.0);
    let order = placing_order(camera);
    let before = order.iter().position(|k| *k == town).unwrap();
    assert!(before > 0);
    let far = |k: &SettlementTileKey| k.distance_m(camera);
    assert!(order[..before].is_sorted_by(|a, b| far(a) <= far(b)));
    assert!(
        order[..before]
            .iter()
            .all(|k| super::stepped::reaches_trees(far(k)))
    );
}

#[test]
fn trees_wait_only_until_the_towns_near_them_stand() {
    let grid = plain();
    let mut app = app(SettlementSettings {
        budgeted: Some(Duration::ZERO),
        ..default()
    });
    look_from(&mut app, &grid, 0.0, 0.0);
    app.update();
    let needed = needed_settlement_tiles(DVec2::ZERO, f64::from(BUILDING_BLOCK_RANGE_M));
    let held_up = |app: &App| super::tiles::holds_plants_up(app.world().resource(), &needed);
    assert!(held_up(&app));
    // The towns too far off to reach a tree in sight hold nothing up.
    let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
    let generation = tiles.generation;
    let (near, far): (Vec<_>, Vec<_>) = needed.iter().partition(|(_, d)| *d < 3_500.0);
    assert!(!far.is_empty());
    for (key, _) in near {
        tiles.ready.push((generation, key, TileLayout::default()));
    }
    for _ in 0..200 {
        app.update();
    }
    assert!(!held_up(&app));
}

#[test]
fn caps_hold_and_warn_once() {
    let grid = plain();
    let mut app = app(SettlementSettings {
        full_cap: 300,
        block_cap: 500,
        ..unbounded()
    });
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    app.update();
    let reach_full = BUILDING_FULL_RANGE_M + TIER_BAND_M / 2.0;
    let near_block = BUILDING_FULL_RANGE_M - TIER_BAND_M / 2.0;
    let check = |app: &mut App, camera: DVec3| {
        let tiles = app.world().resource::<SettlementTiles>();
        let mut within: Vec<(Option<Entity>, bool)> = Vec::new();
        for (_, t) in tiles.shown() {
            for (k, b) in t.layout.buildings.iter().enumerate() {
                let c = b.building.footprint.centre;
                let d = DVec3::new(c[0], f64::from(b.ground_m), c[1]).distance(camera) as f32;
                if d < reach_full {
                    within.push((t.full[k], false));
                }
                if d < BUILDING_BLOCK_RANGE_M && d > near_block {
                    within.push((t.block[k], true));
                }
            }
        }
        let shown = |block: bool| {
            within
                .iter()
                .filter(|(e, b)| {
                    *b == block
                        && e.is_some_and(|e| {
                            app.world().get::<Visibility>(e) == Some(&Visibility::Inherited)
                        })
                })
                .count()
        };
        let (full_in, block_in) = (
            within.iter().filter(|w| !w.1).count(),
            within.iter().filter(|w| w.1).count(),
        );
        assert!(full_in > 300 && block_in > 500, "{full_in} {block_in}");
        // Exactly the cap within each tier's reach shows; the rest (the farthest) are hidden.
        assert_eq!(shown(false), 300);
        assert_eq!(shown(true), 500);
    };
    check(&mut app, DVec3::new(0.0, 110.0, 0.0));
    assert_eq!(app.world().resource::<CapState>().warnings, 1);
    // Moving re-applies the caps without warning again.
    look_from(&mut app, &grid, 40.0, 0.0);
    app.update();
    app.update();
    check(&mut app, DVec3::new(40.0, 110.0, 0.0));
    assert_eq!(app.world().resource::<CapState>().warnings, 1);
}

/// The caps rank every building drawn, so they rank again only when a tile joins or leaves or
/// the camera moves: not on every frame the streaming systems look at the tiles (each frame they
/// run), which on the web's millisecond placement re-ranked a whole region thousands of times
/// while it streamed in (`world_consistency`'s farmland world took minutes).
#[test]
fn caps_rank_again_only_when_the_tiles_or_the_camera_change() {
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    // Every wanted building spawned: the caps' last pass left nothing pending.
    for _ in 0..10 {
        app.update();
    }
    let passes = app.world().resource::<CapState>().passes;
    assert!(passes > 0);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<CapState>().passes,
        passes,
        "a still camera"
    );
    look_from(&mut app, &grid, super::pools::CAP_REFRESH_M + 1.0, 0.0);
    app.update();
    assert!(
        app.world().resource::<CapState>().passes > passes,
        "a camera moved past the refresh distance"
    );
}

#[test]
fn a_street_block_is_drawn_in_full_only_near_the_camera() {
    use super::pools::{SLOT_KEEP_M, SettlementAssets, StreetBlock};
    use super::tiles::STREET_BLOCK_DETAIL_M;
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    app.update();
    let skyline = super::meshes::Skyline::Low;
    let [near, distant] =
        app.world().resource::<SettlementAssets>().street_blocks[skyline as usize].clone();
    let x = STREET_BLOCK_DETAIL_M + 20.0;
    let block = StreetBlock::new(skyline, Vec3::new(x, 110.0, 0.0));
    let block = app.world_mut().spawn((block, Mesh3d(distant.clone()))).id();
    let mut from = |camera_x: f32| {
        look_from(&mut app, &grid, f64::from(camera_x), 0.0);
        app.update();
        app.world().get::<Mesh3d>(block).expect("a mesh").0.clone()
    };
    assert_eq!(from(0.0), distant);
    assert_eq!(from(100.0), near);
    // It keeps its detail a little past the range it gained it at.
    assert_eq!(from(20.0 - 0.5 * SLOT_KEEP_M), near);
    assert_eq!(from(-2.0 * SLOT_KEEP_M), distant);
}

#[test]
fn leaving_the_region_despawns_every_building() {
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    assert!(count::<SettlementBuilding>(&mut app) > 0);
    app.world_mut().remove_resource::<PlantView>();
    app.update();
    app.update();
    assert_eq!(count::<SettlementBuilding>(&mut app), 0);
    assert_eq!(count::<SettlementTileEntity>(&mut app), 0);
    assert!(app.world().resource::<BoxObstacles>().is_empty());
    assert_eq!(app.world().resource::<SettlementTiles>().shown().count(), 0);
}

#[test]
fn a_new_era_clears_the_old_buildings() {
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    let before = app.world().resource::<SettlementTiles>().generation;
    // Another grid (a snapshot change swaps it): every old tile goes, a new generation starts.
    let other = plain();
    look_from(&mut app, &other, 0.0, 0.0);
    app.update();
    let tiles = app.world().resource::<SettlementTiles>();
    assert!(tiles.generation > before);
    assert!(
        tiles.shown().count() <= 2,
        "only the new grid's first installs"
    );
}

/// The plant tiles that the same settlement tiles reach share one reservation field, built once,
/// until one of those tiles changes (checkpoint B: building it for every plant tile stalled
/// Paris in 1929 for 372 ms).
#[test]
fn plant_tiles_reached_by_the_same_settlement_tiles_share_their_field() {
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    let rect = |x: f64| timefly_core::vegetation::lattice::TileRect {
        min_m: [x, 0.0],
        size_m: 16.0,
    };
    let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
    let a = tiles.field_for(rect(0.0), &grid).flatten();
    let b = tiles.field_for(rect(16.0), &grid).flatten();
    let (Some(a), Some(b)) = (a, b) else {
        panic!("Mohenjo-daro's tiles carry sites");
    };
    assert!(Arc::ptr_eq(&a, &b), "built once");
    tiles.forget_fields_reading(SettlementTileKey { ix: 0, iz: 0 });
    let c = tiles.field_for(rect(0.0), &grid).flatten().unwrap();
    assert!(
        !Arc::ptr_eq(&a, &c),
        "built again once a tile it reads changes"
    );
    assert_eq!(a.buildings().len(), c.buildings().len(), "the same field");
}

/// Plants keep off only the settlements of their own grid: while the settlements are placed
/// from another grid (after a date jump they wait for the new one), a plant tile waits rather
/// than being placed with no reservation (the Fiji render's trees stood among the houses).
#[test]
fn plants_wait_for_their_own_grids_settlements() {
    let grid = plain();
    let mut app = app(unbounded());
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 50);
    let rect = timefly_core::vegetation::lattice::TileRect {
        min_m: [0.0, 0.0],
        size_m: 256.0,
    };
    let tiles = app.world().resource::<SettlementTiles>();
    assert!(tiles.field_for(rect, &grid).is_some(), "its own grid's");
    let other = plain();
    assert!(!Arc::ptr_eq(&grid, &other));
    assert!(tiles.field_for(rect, &other).is_none(), "another grid's");
    // Nothing placed yet: wait.
    assert!(
        SettlementTiles::default().field_for(rect, &grid).is_none(),
        "before any settlement is placed"
    );
    // `placed_for` (the distant crowns' cheap check) agrees with `field_for`.
    assert!(tiles.placed_for(rect, &grid));
    assert!(!tiles.placed_for(rect, &other));
    assert!(!SettlementTiles::default().placed_for(rect, &grid));
}

/// The Great Wall's verge carries no field paint near the camera (Tony, 2026-12-08: field
/// colours and lanes ran on under the wall), as far each side as the crops keep off; a wall
/// past [`tiles::WALL_VERGE_RANGE_M`] hands the paint nothing.
#[test]
fn the_walls_verge_is_cleared_of_fields_near_the_camera() {
    use crate::terrain::clearings::{CLEARING_RECT0, cleared_at, land_slots_with};
    use timefly_core::landmarks::lines::{Build, Condition, Era, Look, Piece};
    use timefly_core::works::{WALL_RESERVE_M, Work, Works};
    let piece = |x0: f64| Piece {
        section: 0,
        era: Era::Ming,
        build: Build::Masonry,
        look: Look {
            era: Era::Ming,
            condition: Condition::Standing,
            towers: true,
            caption: String::new(),
        },
        points: vec![
            DVec2::new(x0, 0.0),
            DVec2::new(x0 + 100.0, 1.0),
            DVec2::new(x0 + 200.0, 0.0),
        ],
        start_m: 0.0,
        before: None,
        after: None,
        inside: None,
    };
    let works = Works::of([Work::Wall(piece(0.0)), Work::Wall(piece(20_000.0))]);
    // Where the paint lays no field (the plain's desert), there is no verge to clear.
    let bare = plain();
    assert!(tiles::wall_verges(&works, &bare, [0.0, 0.0]).is_empty());
    let mut farmed = (*bare).clone();
    for l in farmed.inner.landuse_mut().iter_mut() {
        *l = [120, 20, 0, 60];
    }
    let rects = tiles::wall_verges(&works, &farmed, [0.0, 0.0]);
    assert_eq!(
        rects.len(),
        1,
        "one straight run, and nothing from the far piece"
    );
    let slots = land_slots_with(&rects, 0, rects.len(), &[], [0.0, 0.0]);
    // Marked as a verge: the paint drops the fields and keeps the land's own cover there (a
    // village's grass or bare ground read as a pale halo beside the Han wall).
    assert_eq!(slots[CLEARING_RECT0].cells[3], 2);
    for x in [0.0, 50.0, 100.0, 150.0, 200.0] {
        for z in [
            -(WALL_RESERVE_M as f32) + 2.0,
            0.0,
            WALL_RESERVE_M as f32 - 2.0,
        ] {
            assert_eq!(cleared_at(&slots, x, z), 1.0, "({x}, {z})");
        }
    }
    assert_eq!(cleared_at(&slots, 100.0, 30.0), 0.0);
    assert_eq!(cleared_at(&slots, 260.0, 0.0), 0.0);
}

/// The terrain paints every shown site's clearing without fields or forest (the bug shot of
/// 2026-12-05: two Fenland villages stood on ploughed strips and forest floor): the clearings
/// it is handed are the shown tiles' own, every building stands on fully cleared paint, and
/// leaving the region hands it none.
#[test]
fn the_terrain_paints_every_sites_clearing() {
    use crate::terrain::clearings::{TerrainClearings, cleared_at, land_slots_outlined};
    let grid = plain();
    let mut app = app(unbounded());
    app.init_resource::<TerrainClearings>();
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);
    app.update();
    let world = app.world();
    let clearings = world.resource::<TerrainClearings>();
    let tiles = world.resource::<SettlementTiles>();
    let sites: usize = tiles
        .shown()
        .map(|(_, t)| t.field.painted_clearings().count())
        .sum();
    assert!(sites > 0);
    // Before them comes the ground of the landmarks here (Moenjodaro's citadel).
    assert_eq!(clearings.rects.len(), clearings.wandering + sites);
    for (_, t) in tiles.shown() {
        for r in t.field.painted_clearings() {
            assert!(clearings.rects.contains(r), "{r:?}");
        }
    }
    let version = clearings.version;
    assert!(version > 0);
    // Each village's clearing is its outline round its houses.
    assert!(clearings.outlines.iter().flatten().count() > 0);
    let slots = land_slots_outlined(
        &clearings.rects,
        &clearings.outlines,
        clearings.wandering,
        clearings.grounds,
        clearings.verges,
        &clearings.paved,
        clearings.rings,
        &clearings.farms,
        clearings.centre_m,
    );
    assert_eq!(
        clearings.farms.len(),
        tiles
            .shown()
            .map(|(_, t)| t.field.farms().len())
            .sum::<usize>()
    );
    let mut seen = 0;
    for (_, t) in tiles.shown() {
        for b in t.field.buildings() {
            let [x, z] = b.footprint.centre;
            if x.hypot(z) > 10_000.0 {
                continue;
            }
            for [cx, cz] in b.footprint.corners() {
                assert_eq!(
                    cleared_at(&slots, cx as f32, cz as f32),
                    1.0,
                    "({cx}, {cz})"
                );
            }
            seen += 1;
        }
    }
    assert!(seen > 1_000, "{seen}");
    // Settled: further frames hand over nothing new.
    app.update();
    assert_eq!(app.world().resource::<TerrainClearings>().version, version);
    // No region: no clearings.
    app.world_mut().remove_resource::<PlantView>();
    app.update();
    assert!(app.world().resource::<TerrainClearings>().rects.is_empty());
}

#[test]
fn a_stale_result_is_dropped() {
    let grid = plain();
    // A zero budget places nothing, so only the results pushed here arrive.
    let mut app = app(SettlementSettings {
        budgeted: Some(Duration::ZERO),
        ..default()
    });
    look_from(&mut app, &grid, 0.0, 0.0);
    app.update();
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let generation = app.world().resource::<SettlementTiles>().generation;
    assert!(generation > 0);
    {
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles
            .ready
            .push((generation - 1, key, TileLayout::default()));
    }
    app.update();
    let tiles = app.world().resource::<SettlementTiles>();
    assert_eq!(tiles.shown().count(), 0, "the stale result was drawn");
    assert!(tiles.ready.is_empty());
    // The current generation's result is drawn.
    app.world_mut()
        .resource_mut::<SettlementTiles>()
        .ready
        .push((generation, key, TileLayout::default()));
    app.update();
    let tiles = app.world().resource::<SettlementTiles>();
    assert!(tiles.shown().any(|(k, _)| *k == key));
}

/// A raised building stands on its platform: the platform's mesh and collider run from the
/// platform's base up to the building's, a margin wider than the footprint, and a building on
/// the ground has neither.
#[test]
fn raised_buildings_stand_on_their_platforms() {
    use timefly_core::flight::obstacles::Obstacle;
    use timefly_core::settlement::{Building, KitId, OrientedRect};

    use super::meshes::building_transform;
    use super::pools::platform_transform;
    use super::tiles::{PLATFORM_MARGIN_M, PlacedBuilding};

    let building = Building {
        footprint: OrientedRect {
            centre: [30.0, -40.0],
            half: [5.0, 4.0],
            yaw: 0.3,
        },
        height_m: 6.0,
        form: timefly_core::settlement::layout::FORM_HOUSE,
        material: timefly_core::settlement::MaterialId(0),
    };
    let raised = PlacedBuilding {
        building,
        ground_m: 65.0,
        seed: 7,
        kit: KitId(0),
        mesh: 1,
        platform_base_m: Some(62.5),
        platform: super::tiles::PlatformFace::Walls,
        temperate: true,
        band: Band::Any,
        block_offset: [0.0; 3],
        chimney: None,
    };
    let world = building_transform(&building, raised.ground_m)
        * platform_transform(&raised).expect("a platform");
    let lo = world.transform_point(Vec3::new(-0.5, 0.0, -0.5));
    let hi = world.transform_point(Vec3::new(0.5, 1.0, 0.5));
    assert!(
        (lo.y - 62.5).abs() < 1e-4 && (hi.y - 65.0).abs() < 1e-4,
        "{lo} {hi}"
    );
    let width = (world.transform_point(Vec3::X) - world.transform_point(Vec3::ZERO)).length();
    assert!(
        (width - (10.0 + 2.0 * PLATFORM_MARGIN_M as f32)).abs() < 1e-4,
        "{width}"
    );
    let obstacles: Vec<Obstacle> = raised.obstacles().collect();
    assert_eq!(obstacles.len(), 2);
    let Obstacle::OrientedBox {
        centre_m, half_m, ..
    } = obstacles[1]
    else {
        panic!("{obstacles:?}");
    };
    assert!((centre_m.y - 63.75).abs() < 1e-4 && (half_m.y - 1.25).abs() < 1e-4);
    assert!((half_m.x - (5.0 + PLATFORM_MARGIN_M as f32)).abs() < 1e-4);
    let ground = PlacedBuilding {
        platform_base_m: None,
        ..raised
    };
    assert!(platform_transform(&ground).is_none());
    assert_eq!(ground.obstacles().count(), 1);
}

/// A Tairona house stands on its own terrace: level a little over the highest ground under the
/// house, walled down to below the lowest under the terrace's edge.
#[test]
fn tairona_houses_stand_on_their_terraces() {
    use timefly_core::settlement::{Building, OrientedRect};

    use super::tiles::{BUILDING_EMBED_M, PLATFORM_MARGIN_M, TERRACE_MIN_M, terrace_levels};

    let house = Building {
        footprint: OrientedRect {
            centre: [100.0, 0.0],
            half: [4.0, 4.0],
            yaw: 0.0,
        },
        height_m: 5.0,
        form: timefly_core::settlement::layout::FORM_HOUSE,
        material: timefly_core::settlement::layout::MATERIAL_MUD_BRICK,
    };
    // A slope of one in five down to the west.
    let slope = |[x, _]: [f64; 2]| (0.2 * x) as f32;
    let (top, foot) = terrace_levels(&house, slope);
    assert!((top - (0.2 * 104.0 + TERRACE_MIN_M)).abs() < 1e-4, "{top}");
    let edge = 0.2 * (96.0 - PLATFORM_MARGIN_M as f32);
    assert!((foot.expect("a terrace") - (edge - BUILDING_EMBED_M)).abs() < 1e-4);
    // On the flat, still a low terrace.
    let (top, foot) = terrace_levels(&house, |_| 10.0);
    assert!((top - (10.0 + TERRACE_MIN_M)).abs() < 1e-6);
    assert!((foot.expect("a terrace") - (10.0 - BUILDING_EMBED_M)).abs() < 1e-6);
}

/// A courtyard house's colliders are its four wings of rooms, as drawn: every point of the
/// mesh's annulus is inside one and the courtyard is in none, at any turn and either shape.
#[test]
fn a_courtyard_houses_colliders_leave_its_courtyard_open() {
    use super::meshes::carthage_court;
    for mesh in [0, carthage_court(false, true), carthage_court(true, false)] {
        check_courtyard_wings(mesh);
    }
}

fn check_courtyard_wings(mesh: u16) {
    use timefly_core::flight::obstacles::Obstacle;
    use timefly_core::settlement::layout::FORM_COURTYARD_HOUSE;
    use timefly_core::settlement::{Building, KitId, OrientedRect};

    use super::meshes::{building_transform, courtyard_share};
    use super::tiles::PlacedBuilding;

    for (half, yaw) in [([6.0, 6.0], 0.0), ([7.0, 5.0], 0.7), ([5.0, 8.0], -2.4)] {
        let placed = PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [30.0, -40.0],
                    half,
                    yaw,
                },
                height_m: 4.0,
                form: FORM_COURTYARD_HOUSE,
                material: timefly_core::settlement::MaterialId(0),
            },
            ground_m: 60.0,
            seed: 7,
            kit: KitId(0),
            mesh,
            platform_base_m: None,
            platform: super::tiles::PlatformFace::Walls,
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        };
        let boxes: Vec<Obstacle> = placed.obstacles().collect();
        assert_eq!(boxes.len(), 4, "{boxes:?}");
        // The mesh's own frame: the unit footprint, the courtyard open.
        let world = building_transform(&placed.building, placed.ground_m);
        let inner = courtyard_share(mesh).unwrap() / 2.0;
        let n = 40;
        for i in 0..=n {
            for j in 0..=n {
                let (u, w) = (i as f32 / n as f32 - 0.5, j as f32 / n as f32 - 0.5);
                // Keep clear of the edges by a hair, where both answers are right.
                let edge = |a: f32, b: f32| (a.abs() - b).abs() < 0.01;
                if edge(u, 0.5) || edge(w, 0.5) || edge(u, inner) || edge(w, inner) {
                    continue;
                }
                let p = world.transform_point(Vec3::new(u, 0.5, w)).as_dvec3();
                let open = u.abs() < inner && w.abs() < inner;
                let holders = boxes.iter().filter(|b| b.holds(p, 0.0)).count();
                assert_eq!(
                    holders,
                    usize::from(!open),
                    "{half:?} {yaw}: ({u}, {w}) open {open}, in {holders}"
                );
            }
        }
        // The fly, let down from above the courtyard's middle, reaches its floor.
        let ground = 60.3;
        let mut s = crate::fly_camera::FlyState {
            pos_m: DVec3::new(30.0, 75.0, -40.0),
            ..default()
        };
        let down = crate::fly_camera::FlyInput {
            move_local: Vec3::new(0.0, -1.0, 0.0),
            dt_s: 1.0 / 60.0,
            ..default()
        };
        for _ in 0..1_200 {
            s = crate::fly_camera::fly_step(s, down, |_, _| ground, &boxes);
        }
        assert!(
            s.pos_m.y < f64::from(placed.ground_m) + 1.0,
            "{half:?} {yaw}: stopped at {}",
            s.pos_m
        );
    }
}

/// The height of the highest face `mesh` (a unit form) has above its floor over the point (`x`,
/// `z`) of its footprint: a roof there, where a courtyard's open square has none.
fn roof_over(mesh: &Mesh, x: f32, z: f32) -> Option<f32> {
    use bevy::mesh::VertexAttributeValues::Float32x3;
    let Some(Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("a form without positions");
    };
    let indices: Vec<usize> = mesh.indices().expect("an indexed form").iter().collect();
    let over = indices.as_chunks::<3>().0.iter().filter_map(|tri| {
        let [a, b, c] = tri.map(|i| Vec3::from(pos[i]));
        // The side of each edge the point lies on, seen from above.
        let side = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
        let (d0, d1, d2) = (side(a, b), side(b, c), side(c, a));
        let inside = (d0 > 0.0 && d1 > 0.0 && d2 > 0.0) || (d0 < 0.0 && d1 < 0.0 && d2 < 0.0);
        let top = a.y.max(b.y).max(c.y);
        (inside && top > 0.1).then_some(top)
    });
    over.reduce(f32::max)
}

/// A building's colliders follow the mesh it is drawn with, not its role in the layout: a kit
/// that draws the courtyard house's role as a closed hut (the camps' brush hut, pit house and
/// tent, the Arctic's winter house) leaves no shaft down through its roof, and one that draws
/// rooms round a yard (the courtyard house itself, the present-day flats) leaves the yard open.
#[test]
fn a_buildings_colliders_cover_whatever_its_mesh_roofs_over() {
    use std::collections::BTreeSet;

    use timefly_core::flight::obstacles::Obstacle;
    use timefly_core::settlement::layout::FORM_COURTYARD_HOUSE;
    use timefly_core::settlement::{Building, Climate, KitId, OrientedRect};

    use super::kits::shipped_kits;
    use super::meshes::{MESHES, building_transform, form_meshes};
    use super::tiles::PlacedBuilding;

    let forms = form_meshes();
    let drawn: BTreeSet<u16> = shipped_kits()
        .families
        .iter()
        .flat_map(|f| Climate::ALL.map(|c| f.mesh(FORM_COURTYARD_HOUSE, c)))
        .collect();
    // A point of the footprint's middle, off every form's axes, ridges and apex.
    let (u, w) = (0.03, 0.02);
    let (mut roofed, mut open) = (0, 0);
    for mesh in drawn {
        let name = MESHES[usize::from(mesh)];
        let placed = PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [30.0, -40.0],
                    half: [7.4, 7.4],
                    yaw: 0.7,
                },
                height_m: 4.0,
                form: FORM_COURTYARD_HOUSE,
                material: timefly_core::settlement::MaterialId(0),
            },
            ground_m: 60.0,
            seed: 7,
            kit: KitId(0),
            mesh,
            platform_base_m: None,
            platform: super::tiles::PlatformFace::Walls,
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        };
        let boxes: Vec<Obstacle> = placed.obstacles().collect();
        let world = building_transform(&placed.building, placed.ground_m);
        let roof = roof_over(&forms[usize::from(mesh)], u, w);
        let covered = roof.is_some();
        // A kiva before a row of rooms is far lower than they are.
        let up = roof.filter(|r| *r < 0.5).unwrap_or(1.0);
        if covered {
            roofed += 1;
        } else {
            open += 1;
        }
        let middle = world.transform_point(Vec3::new(u, 0.5 * up, w)).as_dvec3();
        assert_eq!(
            boxes.iter().any(|b| b.holds(middle, 0.0)),
            covered,
            "{name}: roofed over its middle {covered}, colliders {boxes:?}"
        );
        // The fly, let down over the middle, lands on a roof and reaches a yard's floor.
        let mut s = crate::fly_camera::FlyState {
            pos_m: DVec3::new(middle.x, 75.0, middle.z),
            ..default()
        };
        let down = crate::fly_camera::FlyInput {
            move_local: Vec3::new(0.0, -1.0, 0.0),
            dt_s: 1.0 / 60.0,
            ..default()
        };
        for _ in 0..1_200 {
            s = crate::fly_camera::fly_step(s, down, |_, _| 60.3, &boxes);
        }
        let top = f64::from(placed.ground_m + placed.building.height_m * up);
        assert_eq!(s.pos_m.y >= top, covered, "{name}: stopped at {}", s.pos_m);
    }
    // Both kinds are drawn today, so neither half of the rule passes for want of a case.
    assert!(roofed >= 3 && open >= 2, "roofed {roofed}, open {open}");
}

/// Harappa's buildings on its citadel stand on the mound's top, the rest on the plain.
/// (Mohenjo-daro's citadel is a landmark's own model.)
#[test]
fn a_citys_citadel_buildings_stand_on_its_mound() {
    use super::tiles::{BUILDING_EMBED_M, SettlementSource, place_settlement_tile};
    use timefly_core::settlement::city::harappan::{MOUND_HEIGHT_M, stands_on};
    use timefly_core::settlement::layout::FORM_MOUND;

    let source = SettlementSource::of(
        plain_round(geo_to_render(latlon_to_geo(30.6311, 72.8639))),
        LodSettings::region(),
        Default::default(),
        None,
    );
    let tile = needed_settlement_tiles(DVec2::ZERO, 2_000.0)
        .into_iter()
        .map(|(key, _)| place_settlement_tile(&source, key))
        .find(|t| t.buildings.iter().any(|b| b.building.form == FORM_MOUND))
        .expect("Harappa's mound");
    let mound = *tile
        .buildings
        .iter()
        .find(|b| b.building.form == FORM_MOUND)
        .unwrap();
    // The plain's drawn ground is within a metre of its 60 m (the LOD's interpolation).
    let plain_m = 60.0 - BUILDING_EMBED_M;
    assert!((mound.ground_m - plain_m).abs() < 1.0, "{}", mound.ground_m);
    let top = mound.ground_m + MOUND_HEIGHT_M;
    let mut on = 0;
    for b in &tile.buildings {
        if stands_on(&mound.building, &b.building) {
            on += 1;
            assert!((b.ground_m - top).abs() < 1e-3, "{b:?}");
            assert!(b.platform_base_m.is_none());
        } else {
            assert!((b.ground_m - plain_m).abs() < 1.0, "{b:?}");
        }
    }
    assert!(on >= 10, "{on}");
}

/// A hall's roof overhangs its walls (the eaves), and the fly flies in under the eaves up to the
/// walls: its colliders are the walls up to the eaves' underside and the roof above it, not one
/// box over the whole footprint (the owner's Chengdu shot, 2026-12-15: the fly stopped in the
/// air short of a house's wall).
#[test]
fn the_fly_reaches_a_halls_walls_under_its_eaves() {
    use super::meshes::{eaves, regional_index};
    use super::tiles::PlacedBuilding;
    use timefly_core::settlement::{
        Building, KitId, MaterialId, OrientedRect, architecture::Design,
    };
    let mut halls = 0;
    for &design in Design::ALL {
        let mesh = regional_index(design);
        let b = PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [7., 9.],
                    half: [9., 6.],
                    yaw: 0.77,
                },
                height_m: 8.,
                form: design.form(),
                material: MaterialId(3),
            },
            ground_m: 50.,
            seed: 1,
            kit: KitId(0),
            mesh,
            platform_base_m: None,
            platform: super::tiles::PlatformFace::Walls,
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        };
        let world = super::meshes::building_transform(&b.building, b.ground_m);
        let blocked = |x, y, z| {
            b.obstacles()
                .any(|o| o.holds(world.transform_point(Vec3::new(x, y, z)).as_dvec3(), 0.))
        };
        let gated = matches!(
            design,
            Design::Torii
                | Design::SplitGate
                | Design::PalaceGate
                | Design::Gatehouse
                | Design::Pylon
                | Design::BallCourt
                | Design::Stockyard
                | Design::Aqueduct
                | Design::Factory
        );
        // Forms open between their parts have a collider per part instead.
        let open = super::meshes::open_solids(mesh).is_some();
        let Some(e) = eaves(mesh).filter(|_| !gated && !open) else {
            continue;
        };
        halls += 1;
        let [wx, wz] = e.walls_half;
        let low = e.underside / 2.;
        // Within the walls and in the roof: solid.
        assert!(blocked(0., low, 0.), "{design:?} {e:?}");
        assert!(blocked(0., (e.underside + 1.) / 2., 0.), "{design:?} {e:?}");
        assert!(blocked(0.49, e.underside + 0.01, 0.49), "{design:?} {e:?}");
        // Under the eaves beside the walls, wherever they stand in: open.
        if wx < 0.48 {
            assert!(!blocked((wx + 0.5) / 2., low, 0.), "{design:?} {e:?}");
        }
        if wz < 0.48 {
            assert!(!blocked(0., low, (wz + 0.5) / 2.), "{design:?} {e:?}");
        }
    }
    // The Chinese house, the Japanese and Korean houses, the halls and the pagodas.
    for design in [
        Design::ChineseHouse,
        Design::Minka,
        Design::Hanok,
        Design::Palace,
        Design::TempleHall,
        Design::Pagoda,
    ] {
        let e = eaves(regional_index(design)).unwrap_or_else(|| panic!("{design:?}"));
        assert!(
            e.walls_half[0] <= 0.41 && e.walls_half[1] <= 0.41,
            "{design:?} {e:?}"
        );
    }
    assert!(halls >= 6, "{halls}");
}

#[test]
fn regional_gates_leave_a_flight_path() {
    use super::tiles::PlacedBuilding;
    use timefly_core::settlement::{
        Building, KitId, MaterialId, OrientedRect, architecture::Design,
    };
    for design in [
        Design::Torii,
        Design::SplitGate,
        Design::PalaceGate,
        Design::Gatehouse,
        Design::Pylon,
        Design::BallCourt,
    ] {
        let b = PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [7., 9.],
                    half: [6., 3.],
                    yaw: 0.77,
                },
                height_m: 8.,
                form: design.form(),
                material: MaterialId(3),
            },
            ground_m: 50.,
            seed: 1,
            kit: KitId(0),
            mesh: super::meshes::regional_index(design),
            platform_base_m: None,
            platform: super::tiles::PlatformFace::Walls,
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        };
        let world = super::meshes::building_transform(&b.building, b.ground_m);
        let blocked = |x, y| {
            b.obstacles()
                .any(|o| o.holds(world.transform_point(Vec3::new(x, y, 0.)).as_dvec3(), 0.))
        };
        assert!(!blocked(0., 0.3), "{design:?}");
        assert!(blocked(0.35, 0.3), "{design:?}");
        assert_eq!(
            blocked(0., 0.9),
            !matches!(design, Design::SplitGate | Design::BallCourt),
            "{design:?}"
        );
    }
}

#[test]
fn a_fly_can_pass_above_the_factory_hall_beside_the_chimney() {
    use timefly_core::settlement::{
        Building, KitId, OrientedRect, architecture::Design, layout::MATERIAL_BAKED_BRICK,
    };
    let b = super::tiles::PlacedBuilding {
        building: Building {
            footprint: OrientedRect {
                centre: [7., -9.],
                half: [10., 6.],
                yaw: 0.55,
            },
            height_m: 12.,
            form: Design::Factory.form(),
            material: MATERIAL_BAKED_BRICK,
        },
        ground_m: 50.,
        seed: 0,
        kit: KitId(0),
        mesh: super::meshes::regional_index(Design::Factory),
        platform_base_m: None,
        platform: super::tiles::PlatformFace::Walls,
        temperate: true,
        band: Band::Any,
        block_offset: [0.0; 3],
        chimney: None,
    };
    let world = super::meshes::building_transform(&b.building, b.ground_m);
    let blocked = |p| {
        b.obstacles()
            .any(|o| o.holds(world.transform_point(p).as_dvec3(), 0.))
    };
    assert!(blocked(Vec3::new(0., 0.4, 0.)));
    assert!(!blocked(Vec3::new(0., 0.87, 0.)));
    assert!(blocked(Vec3::new(0.34, 0.87, -0.35)));
}

#[test]
fn regional_mesh_and_finish_indices_round_trip() {
    use super::{
        finishes::Finish,
        meshes::{MESHES, regional_index},
    };
    use timefly_core::settlement::{Climate, architecture::Design};
    let family = &super::kits::shipped_kits().families[0];
    for &design in Design::ALL {
        assert_eq!(Design::from_form(design.form()), Some(design));
        let mesh = regional_index(design);
        assert_eq!(MESHES[usize::from(mesh)], design.name());
        for climate in Climate::ALL {
            assert_eq!(family.mesh(design.form(), climate), mesh);
        }
        if let Some(finish) = Finish::of(design, &family.id) {
            assert_eq!(Finish::ALL[finish as usize], finish);
        }
    }
}

#[test]
fn landmark_pads_clear_the_paint() {
    // A pad's footprint and shoulder carry no field: the rect holds its corners and no more.
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(29.98, 31.13)),
        timefly_core::deep_time::YearsBp(0.0),
        7,
    );
    // The Sphinx's footprint is twice as long as wide and turned east: the rect turns with it.
    for id in ["giza-khufu", "giza-sphinx"] {
        let l = timefly_core::landmarks::for_region(&spec)
            .into_iter()
            .find(|l| l.entry.id == id)
            .expect(id);
        let rect = super::tiles::landmark_clearing(&l);
        let reach = l.half + l.entry.ground.shoulder_m;
        for (along, across, inside) in [
            (reach.x - 1.0, reach.y - 1.0, true),
            (-reach.x + 1.0, 0.0, true),
            (reach.x + 1.0, 0.0, false),
            (0.0, reach.y + 1.0, false),
        ] {
            let p = l.point(along, across);
            let [u, v] = rect.to_local(p.x, p.y);
            let held = u.abs() <= rect.half[0] && v.abs() <= rect.half[1];
            assert_eq!(held, inside, "{id} {along} {across}: {u} {v}");
        }
    }
}

#[test]
fn a_pad_in_a_wild_precinct_leaves_no_pale_frame_round_it() {
    // Las Médulas stood in a frame of cleared grass, as wide as its shoulder, in the dark woods.
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(42.4603, -6.7597)),
        timefly_core::deep_time::YearsBp(0.0),
        7,
    );
    let l = timefly_core::landmarks::for_region(&spec)
        .into_iter()
        .find(|l| l.entry.id == "las-medulas")
        .expect("las-medulas");
    assert!(l.entry.ground.shoulder_m > 0.0);
    let half = super::tiles::landmark_clearing(&l).half;
    let mut got = half.map(f64::from);
    let mut want = [l.clear_half().x, l.clear_half().y];
    got.sort_by(f64::total_cmp);
    want.sort_by(f64::total_cmp);
    for (g, w) in got.into_iter().zip(want) {
        assert!((g - w).abs() < 0.01, "{g} against {w}");
    }
}

#[test]
fn bagan_clears_the_paint_round_its_great_temples_only() {
    // A field of monuments clears a square round each large spot (Ananda's fields reached its
    // walls in the 2026-12-10 renders), and none over the ground between.
    let main = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "bagan")
        .unwrap();
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(main.anchor[0], main.anchor[1])),
        timefly_core::deep_time::YearsBp(0.0),
        7,
    );
    let l = timefly_core::landmarks::for_region(&spec)
        .into_iter()
        .find(|l| l.entry.id == "bagan")
        .expect("bagan");
    let rects = super::tiles::landmark_clearings(&l);
    let spots = l.entry.footprint.spots_m.as_ref().unwrap();
    let big: Vec<_> = spots.iter().filter(|s| s[2] >= 20.0).collect();
    // The lesser monuments' spots are not painted.
    let small = spots.iter().find(|s| {
        s[2] < 10.0
            && big
                .iter()
                .all(|b| (b[0] - s[0]).hypot(b[1] - s[1]) > b[2] + s[2] + 5.0)
    });
    assert!(!big.is_empty() && rects.len() == big.len());
    let held = |p: bevy::math::DVec2| {
        rects.iter().any(|r| {
            let [u, v] = r.to_local(p.x, p.y);
            u.abs() <= r.half[0] && v.abs() <= r.half[1]
        })
    };
    for &&[a, c, r] in &big {
        assert!(held(l.point(a, c)) && held(l.point(a + r - 1.0, c - r + 1.0)));
    }
    let [a, c, _] = *small.expect("a lesser monument apart from the great ones");
    assert!(!held(l.point(a, c)));
}

#[test]
fn the_giza_plateau_carries_no_fields() {
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(29.98, 31.13)),
        timefly_core::deep_time::YearsBp(0.0),
        7,
    );
    let placed = timefly_core::landmarks::for_region(&spec);
    let khufu = placed.iter().find(|l| l.entry.id == "giza-khufu").unwrap();
    let rect = super::tiles::area_clearing(&khufu.precinct.expect("precinct"));
    // The field between Khufu's and Khafre's pyramids in the first renders lies on it.
    let khafre = placed.iter().find(|l| l.entry.id == "giza-khafre").unwrap();
    let between = (khufu.centre + khafre.centre) / 2.0;
    let [u, v] = rect.to_local(between.x, between.y);
    assert!(u.abs() <= rect.half[0] && v.abs() <= rect.half[1]);
    // The farmland two kilometres east, past the Sphinx, does not.
    let east = khufu.centre + DVec2::new(2_000.0, 0.0);
    let [u, v] = rect.to_local(east.x, east.y);
    assert!(u.abs() > rect.half[0] || v.abs() > rect.half[1]);
}

#[test]
fn a_city_districts_houses_hand_over_to_its_block_boxes() {
    let (house_full, house_block) = tier_ranges(Band::CityHouse);
    let (_, mass_block) = tier_ranges(Band::CityBlock);
    let (any_full, any_block) = tier_ranges(Band::Any);
    // A house's full tier is any building's; its block tier ends where the boxes fade in.
    assert!(house_full == any_full);
    assert_eq!(house_block.start_margin, any_block.start_margin);
    assert_eq!(house_block.end_margin, mass_block.start_margin);
    let band = mass_block.start_margin.clone();
    assert!(band.start < super::CITY_NEAR_RANGE_M && band.end > super::CITY_NEAR_RANGE_M);
    // The boxes reach as far as any block.
    assert!(mass_block.end_margin == any_block.end_margin);
    assert!(!Band::CityBlock.full() && Band::CityHouse.full() && Band::Any.full());
}

#[test]
fn scaled_tier_ranges_pull_transitions_inward_and_keep_outer_end() {
    use super::tiles::tier_ranges_scaled;
    for &scale in &crate::scene::MODEL_LOD_STEPS {
        let (house_full, house_block) = tier_ranges_scaled(Band::CityHouse, scale);
        let (_, mass_block) = tier_ranges_scaled(Band::CityBlock, scale);
        let (any_full, any_block) = tier_ranges_scaled(Band::Any, scale);
        assert_eq!(any_full.end_margin, any_block.start_margin);
        assert!(house_full == any_full);
        assert_eq!(house_block.start_margin, any_block.start_margin);
        assert_eq!(house_block.end_margin, mass_block.start_margin);
        assert_eq!(any_block.end_margin.end, BUILDING_BLOCK_RANGE_M);
        assert_eq!(mass_block.end_margin.end, BUILDING_BLOCK_RANGE_M);
        assert!(!any_full.is_abrupt());
        assert!(!any_block.is_abrupt());
        assert!(!house_block.is_abrupt());
        assert!(!mass_block.is_abrupt());
    }
    let (half_full, _) = tier_ranges_scaled(Band::Any, 0.5);
    let (full_full, _) = tier_ranges_scaled(Band::Any, 1.0);
    assert!(half_full.end_margin.end < full_full.end_margin.start);
}

#[test]
fn a_city_districts_landmarks_draw_as_far_as_any_building() {
    use timefly_core::settlement::layout::{
        FORM_HOUSE, FORM_STEPPED, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK,
    };
    use timefly_core::settlement::{Building, OrientedRect};
    let b = |form, material| Building {
        footprint: OrientedRect {
            centre: [0.0, 0.0],
            half: [15.0, 15.0],
            yaw: 0.0,
        },
        height_m: 40.0,
        form,
        material,
    };
    // A ringed city's temple has no block box to stand in for it past the houses' reach.
    assert!(super::tiles::city_landmark(&b(
        FORM_STEPPED,
        MATERIAL_MONUMENT
    )));
    assert!(!super::tiles::city_landmark(&b(
        FORM_HOUSE,
        MATERIAL_MUD_BRICK
    )));
}

#[test]
fn a_city_blocks_box_marks_only_its_top_for_roofs() {
    use bevy::mesh::VertexAttributeValues;
    let mesh = super::meshes::city_block_mesh();
    let (
        Some(VertexAttributeValues::Float32x4(colours)),
        Some(VertexAttributeValues::Float32x3(normals)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_COLOR),
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
    )
    else {
        panic!("no colours or normals");
    };
    let code = super::meshes::Openings::CityBlock as u8 as f32 / 255.0;
    for (c, n) in colours.iter().zip(normals) {
        // Every face is the block tier's; only the top carries the roofs.
        assert_eq!(c[1], 1.0);
        assert_eq!(c[2] == code, n[1] > 0.5, "{c:?} {n:?}");
        if n[1].abs() < 0.5 {
            assert_eq!(c[2], super::meshes::Openings::Windows as u8 as f32 / 255.);
        }
    }
    // The seed packs depth, frontage and fill as `city_roofs` reads them.
    let seed = super::material::city_block_seed(0xFFFF_FFFF, [8.5, 12.0], true, true);
    assert_eq!(seed & 0xFF, 48);
    assert_eq!(seed >> 8 & 0xFF, 34);
    assert_eq!(seed >> 16 & 3, 3);
    let rows = super::material::city_block_seed(0xFFFF_FFFF, [8.5, 12.0], false, false);
    assert_eq!(rows >> 16 & 3, 0);
    assert!(seed < 1 << 24);
}

#[test]
fn brownstone_stoops_leave_the_front_garden_open() {
    use timefly_core::settlement::{
        Building, KitId, OrientedRect, architecture::Design, layout::MATERIAL_BAKED_BRICK,
    };
    let b = super::tiles::PlacedBuilding {
        building: Building {
            footprint: OrientedRect {
                centre: [7., -9.],
                half: [3., 8.],
                yaw: 0.55,
            },
            height_m: 12.,
            form: Design::Brownstone.form(),
            material: MATERIAL_BAKED_BRICK,
        },
        ground_m: 50.,
        seed: 0,
        kit: KitId(0),
        mesh: super::meshes::regional_index(Design::Brownstone),
        platform_base_m: None,
        platform: super::tiles::PlatformFace::Walls,
        temperate: true,
        band: Band::Any,
        block_offset: [0.0; 3],
        chimney: None,
    };
    let world = super::meshes::building_transform(&b.building, b.ground_m);
    let blocked = |p| {
        b.obstacles()
            .any(|o| o.holds(world.transform_point(p).as_dvec3(), 0.))
    };
    assert!(blocked(Vec3::new(0., 0.8, 0.26)));
    assert!(blocked(Vec3::new(-0.33, 0.11, 0.35)));
    assert!(!blocked(Vec3::new(-0.33, 0.32, 0.35)));
    assert!(!blocked(Vec3::new(0.25, 0.11, 0.35)));
}

/// A fly can rest on a marble step and pass over it, along a front that stands near the pavement.
#[test]
fn marble_steps_are_low_and_leave_the_pavement_open() {
    use timefly_core::settlement::{
        Building, KitId, OrientedRect, architecture::Design, layout::MATERIAL_BAKED_BRICK,
    };
    let b = super::tiles::PlacedBuilding {
        building: Building {
            footprint: OrientedRect {
                centre: [7., -9.],
                half: [2.2, 6.],
                yaw: 0.55,
            },
            height_m: 8.,
            form: Design::MarbleRowhouse.form(),
            material: MATERIAL_BAKED_BRICK,
        },
        ground_m: 5.,
        seed: 0,
        kit: KitId(0),
        mesh: super::meshes::regional_index(Design::MarbleRowhouse),
        platform_base_m: None,
        platform: super::tiles::PlatformFace::Walls,
        temperate: true,
        band: Band::Any,
        block_offset: [0.0; 3],
        chimney: None,
    };
    let world = super::meshes::building_transform(&b.building, b.ground_m);
    let blocked = |p| {
        b.obstacles()
            .any(|o| o.holds(world.transform_point(p).as_dvec3(), 0.))
    };
    assert!(blocked(Vec3::new(0., 0.8, 0.39)));
    assert!(blocked(Vec3::new(-0.33, 0.04, 0.45)));
    assert!(!blocked(Vec3::new(-0.33, 0.15, 0.45)));
    assert!(!blocked(Vec3::new(0.25, 0.04, 0.45)));
}

#[test]
fn rotated_stilt_houses_and_aqueducts_leave_the_bays_underneath_open() {
    use timefly_core::settlement::{
        Building, KitId, MaterialId, OrientedRect, architecture::Design,
    };
    for (mesh, form, x, z) in [
        (
            meshes::mesh_index("stilt_house").unwrap() as u16,
            timefly_core::settlement::layout::FORM_HOUSE,
            0.4,
            0.4,
        ),
        (
            meshes::regional_index(Design::Aqueduct),
            Design::Aqueduct.form(),
            0.145,
            0.,
        ),
    ] {
        let b = tiles::PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [78., -13.],
                    half: [8., 4.],
                    yaw: 0.81,
                },
                height_m: 8.,
                form,
                material: MaterialId(3),
            },
            ground_m: 40.,
            seed: 1,
            kit: KitId(0),
            mesh,
            platform_base_m: None,
            platform: super::tiles::PlatformFace::Walls,
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        };
        let world = meshes::building_transform(&b.building, b.ground_m);
        let blocked = |x, y, z| {
            b.obstacles()
                .any(|o| o.holds(world.transform_point(Vec3::new(x, y, z)).as_dvec3(), 0.1))
        };
        for i in -10..=10 {
            assert!(!blocked(0., 0.17, i as f32 / 20.));
        }
        assert!(blocked(x, 0.17, z));
        assert!(blocked(0., 0.82, 0.));
        if mesh == meshes::regional_index(Design::Aqueduct) {
            for x in [-0.29, 0., 0.29] {
                for side in [-1., 1.] {
                    assert!(blocked(x + side * 0.03, 0.655, 0.));
                    assert!(!blocked(x + side * 0.05, 0.535, 0.));
                }
            }
        }
    }
}

/// A flat temperate American region centred on `(lat, lon)` at the Present stop.
fn flat_present(
    lat: f64,
    lon: f64,
) -> (Arc<RegionGrid>, timefly_settlement::tiles::SettlementSource) {
    flat_in(timefly_core::deep_time::PRESENT_YEAR_CE, lat, lon)
}

/// The same in another year.
fn flat_in(
    year: i32,
    lat: f64,
    lon: f64,
) -> (Arc<RegionGrid>, timefly_settlement::tiles::SettlementSource) {
    use timefly_core::deep_time::YearsBp;
    use timefly_settlement::tiles::SettlementSource;
    let age = YearsBp::of_year(year);
    let era = vegetation_era(age) as u8;
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            size_m,
            vec![10.0; n],
            vec![[BiomeClass::TemperateBroadleaf as u8, era, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, Continent::Americas as u8, 10, 255];
        }
        f
    };
    let grid = Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 129,
            apron_res: 65,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), age, 1)
        },
        inner: field(129, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: Vec::new(),
    });
    let source = SettlementSource::of(grid.clone(), LodSettings::region(), default(), None);
    (grid, source)
}

/// The shipped survey frames tile `key` of `source` needs.
fn shipped_inputs(
    source: &timefly_settlement::tiles::SettlementSource,
    key: SettlementTileKey,
) -> timefly_settlement::survey::Inputs {
    use timefly_settlement::survey::{FRAMES_PER_PACK, Inputs, Layer, Pack, needed, neighbourhood};
    let (nlat, nlon, dy, year) = neighbourhood(source, key);
    let assets_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets");
    let mut inputs = Inputs::default();
    let mut packs: std::collections::HashMap<(Layer, usize), Pack> = default();
    for (layer, i) in needed(source, key) {
        // CI's `test (lib)` fetches historical and modern surveys, not OSM packs.
        if matches!(layer, Layer::OsmBuildings | Layer::OsmRoads) {
            continue;
        }
        let bundle = i / FRAMES_PER_PACK;
        let pack = packs.entry((layer, bundle)).or_insert_with(|| {
            let path = assets_dir.join(format!(
                "{}/{bundle}.{}",
                layer.directory(),
                layer.extension()
            ));
            let bytes =
                std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            Pack::parse_named(&bytes, &path.display().to_string()).unwrap()
        });
        timefly_settlement::survey::take_frames(
            &mut inputs,
            layer,
            i,
            pack,
            (nlat, nlon, dy, year),
        );
    }
    inputs
}

/// Venice's real houses stand along its canals and calli, plastered and under tile. Its streets'
/// ground and canals' banks had kept nine in ten of them out, and the rest were brick office
/// blocks on empty paving (Tony's canal shot, 2026-12-23).
#[test]
fn venices_surveyed_houses_stand_by_their_canals() {
    use timefly_core::settlement::{architecture::Design, city::venice};
    use timefly_settlement::tiles::TileJob;
    let (_, source) = flat_present(45.4372, 12.3320);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut job = TileJob::new(&source, key);
    job.inputs = shipped_inputs(&source, key);
    while !job.step(&source) {}
    let layout = job.finish();
    let near = |b: &&super::tiles::PlacedBuilding| {
        let [x, z] = b.building.footprint.centre;
        x.hypot(z) < 300.
    };
    let (mut real, mut plastered) = (0, 0);
    for b in layout.buildings.iter().filter(near) {
        assert_eq!(
            b.band,
            Band::Mapped,
            "a house made up between the real ones"
        );
        let f = &b.building.footprint;
        let axis = DVec2::new(f.yaw.cos(), -f.yaw.sin());
        let (centre, half) = (DVec2::from(f.centre), DVec2::from(f.half));
        assert!(
            !source.works.within_canal(centre, axis, half, 0.0),
            "a house over the water at {centre}"
        );
        // Its churches are of stone.
        if Design::from_form(b.building.form).is_some_and(Design::is_church) {
            continue;
        }
        real += 1;
        plastered += usize::from(source.kits.family(b.kit).id == venice::FAMILY);
    }
    println!("Venice: {plastered} of {real} plastered");
    assert!(real > 40, "{real} houses");
    assert!(plastered * 10 > real * 9, "{plastered} of {real}");
    // Its streets, in the 400 m chunk at the region's middle, have shops and what climbs up the
    // houses, but no pavements.
    let chunk = &layout.survey.chunks[&(0, 0)];
    let on_wall = |p: &_| {
        use timefly_settlement::street_detail::Piece;
        matches!(p, Piece::Shopfront { .. } | Piece::Climber(_))
    };
    assert!(!chunk.roads.is_empty() && chunk.street.iter().all(on_wall));
    let climbers = layout.survey.chunks.values().flat_map(|c| &c.street);
    let climbers = climbers
        .filter(|p| matches!(p, timefly_settlement::street_detail::Piece::Climber(_)))
        .count();
    println!("Venice: {climbers} climbers");
    assert!(climbers > 0, "no rose on any wall");
}

/// Kitchener's middle is laid as its survey stands, on lawns with nothing made up between its
/// real houses; Toronto's stays a paved core (Tony's report, 2026-12-22).
#[test]
fn a_loosely_built_city_centre_is_drawn_as_surveyed() {
    use timefly_core::settlement::SiteOrigin;
    use timefly_core::settlement::architecture::Design;
    use timefly_core::settlement::city::fabric::Surface;
    use timefly_settlement::tiles::{Band, TileJob};

    // What stands on the ground the survey covers: the tile's first 1.6 km each way. The rest of
    // Kitchener's tile lies past the survey's edge, where the city is still made up.
    let lay = |lat: f64, lon: f64| {
        let (_, source) = flat_present(lat, lon);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let basis = source.grid.spec.frame().basis();
        let mut job = TileJob::new(&source, key);
        job.inputs = shipped_inputs(&source, key);
        while !job.step(&source) {}
        let layout = job.finish();
        let surveyed = |x: f64, z: f64| x < 1_600.0 && z < 1_600.0;
        let garden: Vec<bool> = layout
            .sites
            .iter()
            .filter(|(site, _)| {
                let at = basis.dir_to_local(site.centre);
                at.is_some_and(|(x, z)| surveyed(x, z))
            })
            .filter_map(|(site, _)| match site.origin {
                SiteOrigin::Fabric(d) => Some(d.lanes == Surface::Garden),
                _ => None,
            })
            .collect();
        let (mut real, mut made) = (0, 0);
        for b in &layout.buildings {
            let [x, z] = b.building.footprint.centre;
            // A real tower's rooftop tank is no building of its own.
            if surveyed(x, z) && b.building.form != Design::RoofWaterTower.form() {
                *(if b.band == Band::Mapped {
                    &mut real
                } else {
                    &mut made
                }) += 1;
            }
        }
        (garden, real, made)
    };
    let (garden, real, made) = lay(43.4610, -80.5030);
    println!("Kitchener {garden:?} {real} {made}");
    assert!(garden.len() == 4 && garden.iter().all(|&g| g), "{garden:?}");
    assert!(real > 1_000, "{real}");
    assert_eq!(made, 0);
    let (garden, real, made) = lay(43.6500, -79.3820);
    println!("Toronto {garden:?} {real} {made}");
    assert!(garden.contains(&false), "{garden:?}");
    assert!(real > 300, "{real}");
    assert_eq!(made, 0);
}

#[test]
fn survey_draw_renders_shipped_buildings_roads_and_elevated_decks() {
    use crate::textures::{TEXTURE_PX, layer_bytes, mip_levels};
    use timefly_settlement::survey::Survey;

    let (lat, lon) = (40.706, -74.004);
    let (grid, source) = flat_present(lat, lon);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut inputs = shipped_inputs(&source, key);
    inputs.roads.collect_landings(&source, key);

    let mut survey = Survey::default();
    let mut placed = Vec::new();
    while inputs.pending() {
        inputs.step(&source, key, &mut survey, &mut placed);
    }
    survey.finish_roof_paint();
    assert!(
        inputs.failures.is_empty(),
        "frame failures: {:?}",
        inputs.failures
    );

    let buildings = survey
        .chunks
        .values()
        .map(|c| c.buildings.len())
        .sum::<usize>();
    let roads = survey.chunks.values().map(|c| c.roads.len()).sum::<usize>();
    let freeways = survey
        .chunks
        .values()
        .map(|c| c.freeways.len())
        .sum::<usize>();
    assert!(
        buildings > 0,
        "expected shipped buildings at ({lat}, {lon})"
    );
    assert!(roads > 0, "expected shipped roads at ({lat}, {lon})");
    assert!(
        freeways > 0,
        "expected shipped elevated roads at ({lat}, {lon})"
    );

    let mut app = app(unbounded());
    app.init_asset::<StandardMaterial>()
        .init_asset::<crate::landmarks::surface::SurfaceMaterial>();
    let rect = key.rect();
    let centre = DVec2::new(
        rect.min_m[0] + rect.size_m / 2.0,
        rect.min_m[1] + rect.size_m / 2.0,
    );
    // Shown out in the Atlantic: placing Manhattan's made-up buildings takes 10 s, and the survey's
    // replace them below.
    let mut empty = (*grid).clone();
    empty.spec.center = geo_to_render(latlon_to_geo(45.0, -35.0));
    look_from(&mut app, &Arc::new(empty), centre.x, centre.y);
    settle(&mut app, 60);
    {
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        let tile = tiles.shown.get_mut(&key).unwrap();
        let layout = Arc::make_mut(&mut tile.layout);
        layout.survey = survey.clone();
    }
    // Register survey::draw after settle() so it cannot cache empty chunk keys
    // before layout.survey is installed.
    app.add_systems(
        PostUpdate,
        (survey::draw, roads::columns::refresh)
            .chain()
            .after(SettlementTileSystems),
    );
    let mut prev = 0;
    let mut stable = 0;
    for _ in 0..200 {
        app.update();
        let now = count::<survey::SurveyChunk>(&mut app);
        if now == prev {
            stable += 1;
            if stable >= 3 {
                break;
            }
        } else {
            prev = now;
            stable = 0;
        }
    }

    let chunk_count = count::<survey::SurveyChunk>(&mut app);
    assert!(chunk_count > 0, "expected spawned SurveyChunk entities");
    assert!(
        count::<roads::columns::Columns>(&mut app) > 0,
        "expected elevated road Columns on SurveyChunk"
    );

    let mut saw_solid_roof = false;
    let mut saw_ground_road = false;
    let mut saw_concrete = false;
    let world = app.world_mut();
    let std_rows: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Entity)> = world
        .query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &ChildOf)>()
        .iter(world)
        .map(|(mesh, mat, parent)| (mesh.0.clone(), mat.0.clone(), parent.parent()))
        .collect();
    let facade_parents: Vec<Entity> = world
        .query::<(&MeshMaterial3d<SettlementMaterial>, &ChildOf)>()
        .iter(world)
        .map(|(_, parent)| parent.parent())
        .collect();
    let std_rows: Vec<(Handle<Mesh>, Handle<StandardMaterial>)> = std_rows
        .into_iter()
        .filter(|(_, _, parent)| world.get::<survey::SurveyChunk>(*parent).is_some())
        .map(|(mesh, mat, _)| (mesh, mat))
        .collect();
    let saw_facades = facade_parents
        .into_iter()
        .any(|parent| world.get::<survey::SurveyChunk>(parent).is_some());
    let materials = world.resource::<Assets<StandardMaterial>>();
    let images = world.resource::<Assets<Image>>();
    let meshes = world.resource::<Assets<Mesh>>();

    for (mesh_handle, mat_handle) in std_rows {
        let mat = materials.get(&mat_handle).expect("StandardMaterial asset");
        if let Some(tex_handle) = &mat.base_color_texture {
            let image = images.get(tex_handle).expect("texture Image asset");
            assert_eq!(image.texture_descriptor.size.width, TEXTURE_PX);
            assert_eq!(image.texture_descriptor.size.height, TEXTURE_PX);
            assert_eq!(image.texture_descriptor.mip_level_count, mip_levels());
            assert_eq!(image.data.as_ref().unwrap().len(), layer_bytes());
            if mat.emissive_texture.as_ref() == Some(tex_handle) {
                saw_concrete = true;
            } else {
                saw_solid_roof = true;
                let mesh = meshes.get(&mesh_handle).expect("solid Mesh asset");
                assert!(
                    mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some(),
                    "solid roof mesh missing UV_0"
                );
            }
        } else if mat.depth_bias >= 1.0 {
            saw_ground_road = true;
        }
    }

    assert!(saw_solid_roof, "expected textured solid roof mesh");
    assert!(
        saw_ground_road,
        "expected ground road material with depth_bias >= 1"
    );
    assert!(
        saw_concrete,
        "expected cast concrete elevated deck material"
    );
    assert!(saw_facades, "expected SurveyWalls facade mesh");
}

#[test]
fn tiles_upgrade_in_place_and_downgrade_past_keep_ranges() {
    use super::tiles::{CHUNK_KEEP_M, CHUNK_LOAD_M, STREET_KEEP_M, TileDetail};
    let mut app = app(unbounded());
    let grid = plain();
    let key = SettlementTileKey { ix: 0, iz: 0 };

    // Start far from tile (0, 0): beyond CHUNK_LOAD_M => Far.
    look_from(&mut app, &grid, -CHUNK_LOAD_M - 100.0, 200.0);
    settle(&mut app, 60);
    let entity = {
        let tiles = app.world().resource::<SettlementTiles>();
        let tile = &tiles.shown[&key];
        assert_eq!(tile.layout.survey.detail, TileDetail::Far);
        assert!(tile.layout.survey.chunks.is_empty());
        tile.entity
    };

    // Move inside CHUNK_LOAD_M (still outside STREET_LOAD_M): upgrades to Chunks in place.
    app.world_mut().resource_mut::<Ready>().0.clear();
    look_from(&mut app, &grid, -CHUNK_LOAD_M + 200.0, 200.0);
    settle(&mut app, 60);
    {
        let tiles = app.world().resource::<SettlementTiles>();
        let tile = &tiles.shown[&key];
        assert_eq!(tile.entity, entity);
        assert_eq!(tile.layout.survey.detail, TileDetail::Chunks);
    }

    // Move close to tile (0, 0): upgrades to Street in place.
    app.world_mut().resource_mut::<Ready>().0.clear();
    look_from(&mut app, &grid, 200.0, 200.0);
    settle(&mut app, 60);
    {
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        let tile = tiles.shown.get_mut(&key).unwrap();
        assert_eq!(tile.entity, entity);
        assert_eq!(tile.layout.survey.detail, TileDetail::Street);
        let layout = Arc::make_mut(&mut tile.layout);
        Arc::make_mut(&mut layout.survey.chunks)
            .entry((0, 0))
            .or_default()
            .street
            .push(timefly_settlement::street_detail::Piece::Paint {
                corners: [
                    Vec3::new(0.0, 0.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    Vec3::new(1.0, 0.0, 1.0),
                    Vec3::new(0.0, 0.0, 1.0),
                ],
                colour: [255, 255, 255],
            });
    }

    // Move past STREET_KEEP_M (inside CHUNK_KEEP_M): drops street pieces only.
    look_from(&mut app, &grid, -STREET_KEEP_M - 100.0, 200.0);
    app.update();
    {
        let tiles = app.world().resource::<SettlementTiles>();
        let tile = &tiles.shown[&key];
        assert_eq!(tile.entity, entity);
        assert_eq!(tile.layout.survey.detail, TileDetail::Chunks);
        assert!(!tile.layout.survey.chunks.is_empty());
        assert!(
            tile.layout
                .survey
                .chunks
                .values()
                .all(|c| c.street.is_empty())
        );
    }

    // Move past CHUNK_KEEP_M: drops all chunks.
    look_from(&mut app, &grid, -CHUNK_KEEP_M - 100.0, 200.0);
    app.update();
    {
        let tiles = app.world().resource::<SettlementTiles>();
        let tile = &tiles.shown[&key];
        assert_eq!(tile.entity, entity);
        assert_eq!(tile.layout.survey.detail, TileDetail::Far);
        assert!(tile.layout.survey.chunks.is_empty());
    }
}

#[test]
fn live_model_lod_scale_drop_updates_settlement_building_ranges_and_tier_counts() {
    use super::tiles::tier_ranges_scaled;
    use crate::scene::ModelLodScale;

    let grid = plain();
    let mut app = app(unbounded());
    app.insert_resource(ModelLodScale::pinned(1.0));
    look_from(&mut app, &grid, 0.0, 0.0);
    settle(&mut app, 60);

    let counts = |app: &mut App| {
        let mut q = app.world_mut().query::<&SettlementBuilding>();
        let (mut full, mut block) = (0usize, 0usize);
        for b in q.iter(app.world()) {
            if b.block {
                block += 1;
            } else {
                full += 1;
            }
        }
        (full, block)
    };
    let (full_before, block_before) = counts(&mut app);
    assert!(full_before > 0);
    assert!(block_before > 0);

    app.insert_resource(ModelLodScale::pinned(0.30));
    app.update();

    let (full_after, block_after) = counts(&mut app);
    assert!(
        full_after < full_before,
        "expected fewer full buildings after LOD drop: {full_after} vs {full_before}"
    );
    assert!(
        block_after >= block_before,
        "expected block tier to cover nearer ring: {block_after} vs {block_before}"
    );

    let (want_full, want_block) = tier_ranges_scaled(Band::Any, 0.30);
    let mut q = app
        .world_mut()
        .query::<(&SettlementBuilding, &VisibilityRange)>();
    for (b, range) in q.iter(app.world()) {
        let expected = if b.block { &want_block } else { &want_full };
        assert!(range == expected, "building range did not rescale");
    }
}

/// Roads of a town with buses as they are drawn on flat ground, and the region's frame.
struct BusRoads {
    town: timefly_core::transport::buses::Town,
    at: [f64; 2],
    surfaces: std::collections::HashMap<(i32, i32), timefly_settlement::roads::surface::Surface>,
    basis: timefly_core::region::frame::FrameBasis,
}

impl BusRoads {
    const WEST_END: [f64; 2] = [51.5155, -0.1417];
    const SADDAR: [f64; 2] = [24.861, 67.018];
    const MIDTOWN: [f64; 2] = [40.757, -73.985];
    /// The tile laid, from the region's middle.
    const SIZE_M: f64 = 1_500.0;

    fn of(year: i32, at: [f64; 2]) -> BusRoads {
        use timefly_settlement::roads::surface::Surface;
        use timefly_settlement::tiles::TileJob;
        let (_, source) = flat_in(year, at[0], at[1]);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        // Begun out in the Atlantic: looking for the city's made-up buildings takes half the time or
        // more, and only the survey's streets matter here.
        let (_, sea) = flat_in(year, 45.0, -35.0);
        let mut job = TileJob::new(&sea, key);
        job.inputs = shipped_inputs(&source, key);
        while !job.step(&source) {}
        let layout = job.finish();
        let chunks = layout.survey.chunks.iter();
        BusRoads {
            town: timefly_core::transport::buses::Town::at(at[0], at[1]).unwrap(),
            at,
            surfaces: chunks.map(|(c, k)| (*c, Surface::new(k))).collect(),
            basis: source.grid.spec.frame().basis(),
        }
    }

    fn about<T>(
        &self,
        at: DVec2,
        look: impl Fn(&timefly_settlement::roads::surface::Surface) -> Option<T>,
    ) -> Option<T> {
        let cell = (at / timefly_settlement::survey::CHUNK_M)
            .floor()
            .as_ivec2();
        let near = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)];
        near.iter()
            .filter_map(|(i, j)| self.surfaces.get(&(cell.x + i, cell.y + j)))
            .find_map(look)
    }

    /// How many points (2 m apart) of its bus lanes have a road drawn under them or a little
    /// aside, how many haven't, and at how many the road's height jumps.
    fn lanes(&self) -> (usize, usize, usize) {
        use timefly_core::transport::buses::drive::{Roads, aside_m};
        let net = self.town.streets();
        let (mut drawn, mut missing, mut steps) = (0, 0, 0);
        for run in net.near(self.at[0], self.at[1], Self::SIZE_M) {
            let mut from = None;
            let path = net.path(run, &self.basis).unwrap();
            for ends in path.windows(2) {
                let (way, length) = (
                    (ends[1] - ends[0]).normalize_or_zero(),
                    ends[0].distance(ends[1]),
                );
                for k in 0..(length / 2.0) as usize {
                    let at = ends[0] + way * (2.0 * k as f64) - way.perp() * 1.7 * net.side();
                    if at.min_element() < 30.0 || at.max_element() > Self::SIZE_M {
                        from = None;
                        continue;
                    }
                    let found = aside_m(at, way, net.side(), self)
                        .and_then(|m| self.height_m(at - way.perp() * m * net.side(), way, from));
                    if let (Some(a), Some(b)) = (from, found) {
                        steps += usize::from((a - b).abs() > 0.5);
                    }
                    drawn += usize::from(found.is_some());
                    missing += usize::from(found.is_none());
                    from = found;
                }
            }
        }
        (drawn, missing, steps)
    }

    /// Drives the vehicles of `year` for three minutes. They keep to the roads drawn and turn no
    /// quicker than a bus, or a car, can. Gives how many times one was looked at.
    fn driven(&self, year: i32) -> f64 {
        use timefly_core::transport::buses::drive::{Fleet, Pose, Roads, World};
        let world = World {
            net: self.town.streets(),
            basis: &self.basis,
            roads: self,
        };
        let mix = self.town.buses(timefly_core::deep_time::CalendarYear(year));
        let mut fleet = Fleet::new(7, mix, self.town.most());
        let mut before = std::collections::HashMap::<u32, Pose>::new();
        let (mut on, mut off, mut quickest) = (0.0, 0.0, [0.0_f64; 2]);
        const DT: f64 = 0.05;
        for _ in 0..(180.0 / DT) as usize {
            fleet.step(DT, DVec2::splat(Self::SIZE_M / 2.0), &world);
            for bus in &fleet.buses {
                let pose = bus.pose();
                let way = pose.ahead.xz().normalize();
                if self.height_m(pose.at.xz(), way, None).is_some() {
                    on += 1.0;
                } else {
                    off += 1.0;
                }
                if let Some(old) = before.insert(bus.id, pose) {
                    let quickest = &mut quickest[usize::from(bus.kind.build().nimble)];
                    *quickest = quickest.max(old.ahead.angle_between(pose.ahead) / DT);
                }
            }
        }
        assert!(off < on * 0.03, "{on} on, {off} off");
        let [bus, car] = quickest;
        assert!(bus < 0.9 && car < 1.4, "{bus}, {car} radians a second");
        on
    }
}

impl timefly_core::transport::buses::drive::Roads for BusRoads {
    fn height_m(&self, at: DVec2, way: DVec2, from: Option<f64>) -> Option<f64> {
        self.about(at, |s| s.height_m(at, way, from))
    }

    fn runs(&self, at: DVec2, way: DVec2) -> bool {
        self.about(at, |s| s.runs(at, way).then_some(())).is_some()
    }
}

/// London's buses find the road drawn nearly all along the streets they drive, and it carries
/// them smoothly.
#[test]
fn londons_bus_streets_are_drawn_where_the_buses_drive() {
    let (drawn, missing, steps) =
        BusRoads::of(timefly_core::deep_time::PRESENT_YEAR_CE, BusRoads::WEST_END).lanes();
    assert!(drawn > 2_000, "{drawn}");
    assert!(missing * 50 < drawn, "{missing} of {drawn}");
    assert!(steps * 500 < drawn, "{steps} of {drawn}");
}

/// So do Karachi's minibuses. In 1991 a seventh of the streets have no road yet, and the buses leave
/// those alone.
#[test]
fn karachis_bus_streets_are_drawn_where_the_minibuses_drive() {
    for year in [1991, timefly_core::deep_time::PRESENT_YEAR_CE] {
        let (drawn, missing, steps) = BusRoads::of(year, BusRoads::SADDAR).lanes();
        println!("{year}: {drawn} {missing} {steps}");
        assert!(drawn > 2_000, "{year}: {drawn}");
        assert!(missing * 6 < drawn, "{year}: {missing} of {drawn}");
        assert!(steps * 500 < drawn, "{year}: {steps} of {drawn}");
    }
}

/// So do New York's cabs and ambulances, on the right. In 1991 a fifth of the streets have no road.
#[test]
fn new_yorks_streets_are_drawn_where_the_cabs_drive() {
    for year in [1991, timefly_core::deep_time::PRESENT_YEAR_CE] {
        let roads = BusRoads::of(year, BusRoads::MIDTOWN);
        let (drawn, missing, steps) = roads.lanes();
        println!("{year}: {drawn} {missing} {steps}");
        assert!(drawn > 5_000, "{year}: {drawn}");
        assert!(missing * 3 < drawn, "{year}: {missing} of {drawn}");
        assert!(steps * 500 < drawn, "{year}: {steps} of {drawn}");
        let on = roads.driven(year);
        assert!(on > 4_000.0, "{year}: {on}");
    }
}

/// So do those of London's older stops, whose streets ran a few metres aside of today's before they
/// were split in two: a third of the lanes had none under them. The buses keep to them.
#[test]
fn older_buses_keep_to_londons_streets_as_they_ran() {
    let roads = BusRoads::of(1974, BusRoads::WEST_END);
    let (drawn, missing, steps) = roads.lanes();
    assert!(drawn > 5_000, "{drawn}");
    assert!(missing * 10 < drawn, "{missing} of {drawn}");
    assert!(steps * 500 < drawn, "{steps} of {drawn}");
    let on = roads.driven(1974);
    assert!(on > 20_000.0, "{on}");
}

/// The Upper West Side's shops stand along its avenues, as the city records them, and hardly any
/// on the side streets of brownstones (Tony's shot of Broadway, 2026-12-27: "I'd expect far more
/// in Manhattan"). Before, only walls within 7 m of the roadway had any, which few avenues' are.
#[test]
fn manhattans_avenues_are_lined_with_shops() {
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_settlement::street_detail::Piece;
    use timefly_settlement::tiles::TileJob;
    let (_, source) = flat_present(40.80, -73.985);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut job = TileJob::new(&source, key);
    job.inputs = shipped_inputs(&source, key);
    while !job.step(&source) {}
    let layout = job.finish();
    let basis = source.grid.spec.frame().basis();
    let local = |[lat, lon]: [f64; 2]| {
        let (x, z) = basis
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .unwrap();
        DVec2::new(x, z)
    };
    // The length (m) of shopfronts within `half` m of the line from `a` to `b`, by side.
    let fronts = |a, b, half: f64| {
        let (a, b) = (local(a), local(b));
        let (axis, len) = ((b - a).normalize(), a.distance(b));
        let mut sides = [0.0f64; 2];
        for piece in layout.survey.chunks.values().flat_map(|c| &c.street) {
            let Piece::Shopfront { at, width, .. } = piece else {
                continue;
            };
            let p = DVec2::new(f64::from(at.x), f64::from(at.z)) - a;
            let (along, across) = (p.dot(axis), p.dot(axis.perp()));
            if (0.0..len).contains(&along) && across.abs() < half {
                sides[usize::from(across > 0.0)] += f64::from(*width);
            }
        }
        (sides, len)
    };
    for (name, a, b) in [
        (
            "Amsterdam Avenue",
            [40.78057, -73.98021],
            [40.79151, -73.97223],
        ),
        ("Broadway", [40.79274, -73.97318], [40.79848, -73.96900]),
        ("Third Avenue", [40.77234, -73.95872], [40.78264, -73.95120]),
        (
            "Columbus Avenue",
            [40.77810, -73.97829],
            [40.78649, -73.97218],
        ),
    ] {
        let (sides, len) = fronts(a, b, 30.0);
        assert!(
            sides.iter().all(|&m| m > 0.25 * len),
            "{name}: {sides:?} m of {len}"
        );
    }
    let (sides, len) = fronts([40.78804, -73.97179], [40.78876, -73.97350], 20.0);
    // West 88th Street between Columbus and Amsterdam Avenues has brownstones and no shops.
    assert!(sides[0] + sides[1] < 0.1 * len, "{sides:?} m of {len}");
}

/// No house stands on a subway stair: a surveyed one drawn as a rectangle round its bends is cut
/// back from it (Jay Street in Brooklyn had two stairs indoors, 2026-12-28).
#[test]
fn subway_stairs_stay_clear_of_houses() {
    use timefly_core::transport::subway::openings;
    use timefly_settlement::tiles::TileJob;
    let (grid, source) = flat_present(40.6915, -73.9882);
    let key = SettlementTileKey { ix: 0, iz: -1 };
    let mut job = TileJob::new(&source, key);
    job.inputs = shipped_inputs(&source, key);
    while !job.step(&source) {}
    let houses = job.finish().buildings;
    let basis = grid.spec.frame().basis();
    let stairs = openings(&basis, grid.spec.snapshot.year(), DVec2::ZERO, 900.0);
    let stairs: Vec<_> = stairs
        .iter()
        .filter(|s| s.top.x > 30.0 && s.top.y < -30.0)
        .collect();
    assert!(stairs.len() >= 6, "{} stairs", stairs.len());
    let mut near = 0;
    for stair in stairs {
        let middle = stair.top + stair.along * 2.4;
        for b in &houses {
            let f = &b.building.footprint;
            assert!(
                !f.contains(middle.x, middle.y, 0.0),
                "a house over the stair at {middle}"
            );
            near += usize::from(middle.distance(f.centre.into()) < 60.0);
        }
    }
    assert!(near > 20, "{near} houses by the stairs");
}

/// Harlem's blocks are built up at every stop of the last century. Today's streets lie a few
/// metres off the plan's uptown, and three blocks in four fell on one and stood bare in 1950
/// (Tony's report, 2026-12-28).
#[test]
fn harlems_blocks_are_built_up_between_todays_streets() {
    use timefly_settlement::tiles::TileJob;
    let share = |year: i32| {
        // The first kilometre of the tile: central Harlem.
        let (_, source) = flat_in(year, 40.8160, -73.9480);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut job = TileJob::new(&source, key);
        job.inputs = shipped_inputs(&source, key);
        while !job.step(&source) {}
        let layout = job.finish();
        let side = 1_000.0;
        let roofs: f64 = layout
            .buildings
            .iter()
            .map(|b| &b.building.footprint)
            .filter(|f| f.centre.iter().all(|&c| (0.0..side).contains(&c)))
            .map(|f| 4.0 * f.half[0] * f.half[1])
            .sum();
        roofs / (side * side)
    };
    // Side by side: each takes several seconds and needs nothing of the other.
    let [older, newer] = std::thread::scope(|threads| {
        [1950, 1991]
            .map(|year| threads.spawn(move || share(year)))
            .map(|share| share.join().unwrap())
    });
    println!("Harlem: {older:.2} and {newer:.2} under roofs");
    assert!(older > 0.25 && newer > 0.2, "{older:.2} {newer:.2}");
}
