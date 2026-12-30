//! Cross-plugin settlement, plants, bench, and wildlife tests moved from
//! `timefly_settlement_scene::settlement::tests` and `timefly_plants::plants::tiles::tests`.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use timefly_core::deep_time::YearsBp;
use timefly_core::fauna::ranges::PerchedAnimal;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::hydrology::LatticeSizes;
use timefly_core::region::biome::{BiomeClass, vegetation_era};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::settlement::bce_age;
use timefly_core::terrain::{LodSettings, blended_height_m, drawn_ground_m};
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::vegetation::place::{Plant, PlantField, class_tile_m, place_tile};
use timefly_worldgen::run::GenInputs;

use crate::plants::material::add_plant_material_systems;
use crate::plants::thinning::thin_start_m;
use crate::plants::tiles::{
    PlantAssets, PlantTiles, TileKey, add_plant_tile_systems, needed_tiles, sync_plant_view,
    web_plant_budget,
};
use crate::plants::{PlantMaterial, PlantSettings};
use crate::region::{ActiveRegion, GenMode, RegionSnapshotChanged};
use crate::render_origin::RenderOrigin;
use crate::scatter::{ScatterMaterial, add_scatter_systems};
use crate::scene::{
    GlobeCamera, PLANT_FADE_SHARE, PlantTier, PlantTileSystems, PlantView, RegionCamera,
    full_mesh_range_m,
};
use crate::settlement::material::SettlementMaterial;
use crate::settlement::tiles::SettlementTileKey;
use crate::settlement::{
    SettlementSettings, SettlementTileSystems, SettlementTiles, SettlementsReady,
    add_headless_settlement_systems, roads, survey,
};
use crate::terrain::material::TerrainMaterial;
use crate::terrain::{TerrainScene, add_terrain_systems};

fn mohenjo_daro() -> RenderDir {
    geo_to_render(latlon_to_geo(27.32917, 68.13889))
}

fn plain() -> Arc<RegionGrid> {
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
            *e = [0, Continent::Eurasia as u8, 0, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 129,
            apron_res: 65,
            ..RegionSpec::new(mohenjo_daro(), age, 1)
        },
        inner: field(129, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

#[derive(Resource, Default)]
struct Ready(Vec<SettlementsReady>);

fn collect(mut read: MessageReader<SettlementsReady>, mut ready: ResMut<Ready>) {
    ready.0.extend(read.read().copied());
}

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

const SETTLE_WALL_S: f64 = 30.0;

fn settle_plants(app: &mut App, frames: usize) -> usize {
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
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

fn shown_layouts(app: &App) -> Vec<String> {
    let mut tiles: Vec<_> = app
        .world()
        .resource::<SettlementTiles>()
        .shown()
        .map(|(k, t)| {
            let l = &t.layout;
            let mut chunks: Vec<_> = l.survey.chunks.iter().collect();
            chunks.sort_by_key(|c| *c.0);
            let text = format!(
                "{:?} {:?} {:?} {chunks:?}",
                l.sites, l.buildings, l.playgrounds
            );
            (*k, text)
        })
        .collect();
    tiles.sort();
    tiles
        .into_iter()
        .map(|(k, t)| format!("{k:?} {t}"))
        .collect()
}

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

fn region(centre: RenderDir, age: YearsBp, biome: BiomeClass) -> Arc<RegionGrid> {
    region_with(centre, age, biome, 60)
}

fn finland(age: YearsBp, biome: BiomeClass) -> Arc<RegionGrid> {
    region_with(geo_to_render(latlon_to_geo(62.0, 27.0)), age, biome, 60)
}

fn plant_app(mode: GenMode) -> App {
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

fn enter(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(ActiveRegion {
        grid: grid.clone(),
        frame: RegionFrame {
            center: grid.spec.center,
        },
    });
}

fn place_camera(app: &mut App, x: f64, z: f64, agl_m: f64, heading: DVec2) {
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

#[cfg(not(target_arch = "wasm32"))]
struct EnginePort(Rc<RefCell<(timefly_worker::Engine, Vec<Vec<u8>>)>>);

#[cfg(not(target_arch = "wasm32"))]
impl crate::region::worker::Port for EnginePort {
    fn post(&mut self, bytes: Vec<u8>) {
        let mut s = self.0.borrow_mut();
        let (engine, out) = &mut *s;
        let replies = engine.receive(&bytes);
        out.extend(replies);
        let replies = engine.run_all();
        out.extend(replies);
    }
    fn take(&mut self) -> Vec<crate::region::worker::Incoming> {
        std::mem::take(&mut self.0.borrow_mut().1)
            .into_iter()
            .map(crate::region::worker::Incoming::Message)
            .collect()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn install_with_region() -> Arc<RegionGrid> {
    use bevy::asset::AssetMetaCheck;
    use bevy::state::app::StatesPlugin;
    use timefly_core::formats::read_tfgrid;
    use timefly_core::region::tiles::TileSet;
    use timefly_worldgen::pass::HydroInputs;
    let tiny_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets");
    let read = |path: &str| read_tfgrid(&std::fs::read(tiny_root.join(path)).unwrap()).unwrap();
    let mut gapp = App::new();
    gapp.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: tiny_root.to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
        ImagePlugin::default(),
        StatesPlugin,
        crate::data::GlobeDataPlugin::default(),
    ));
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        gapp.update();
        match *gapp
            .world()
            .resource::<State<crate::data::GlobeLoadState>>()
            .get()
        {
            crate::data::GlobeLoadState::Ready => break,
            crate::data::GlobeLoadState::Failed => panic!("the tiny bake failed to load"),
            crate::data::GlobeLoadState::Loading => {}
        }
        assert!(std::time::Instant::now() < deadline, "globe still loading");
        std::thread::sleep(Duration::from_millis(1));
    }
    let data = gapp.world().resource::<crate::data::GlobeData>();
    let (timeline, crust) = (data.timeline.clone(), data.crust.clone());
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tiny_root.join("data/globe/manifest.json")).unwrap())
            .unwrap();
    let frames: Vec<_> = manifest["frames"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let file = f["file"].as_str().unwrap();
            Some(Arc::new(read(&format!("data/globe/{file}"))))
        })
        .collect();
    let mut tiles = TileSet::new();
    tiles
        .set_overview(read(crate::region::tiles::OVERVIEW_PATH))
        .unwrap();
    let pass = HydroInputs {
        age: YearsBp(0.0),
        sizes: LatticeSizes {
            recent_n: 16,
            deep_n: 8,
        },
        timeline,
        crust,
        tiles,
        frames,
        climate: None,
        climate_today: None,
        table: crate::hydro::climate::climate_table(),
        ready: None,
    };
    let root = tiny_root.join("data/globe");
    let footprints = std::fs::read(root.join("plates.tfplates")).unwrap();
    let rotations = std::fs::read(root.join("rotations.tfrot")).unwrap();
    let setup = timefly_worldgen::remote::setup_bytes(
        pass.timeline.frames(),
        pass.timeline.sea_level_knots(),
        &footprints,
        &rotations,
        std::iter::empty(),
    );
    let inputs = GenInputs {
        spec: RegionSpec {
            // Salzburg (modern surveyed city, no walls): exercises full survey chunks and
            // procedural buildings across all 40 tiles without Turin's ~740k-building sprawl.
            center: geo_to_render(latlon_to_geo(47.79941, 13.04399)),
            snapshot: YearsBp(0.0),
            seed: 1,
            inner_res: 33,
            apron_res: 17,
            sea_level_anomaly_m: 0.0,
        },
        timeline: pass.timeline.clone(),
        crust: pass.crust.clone(),
        tiles: pass.tiles.clone(),
        frames: pass.frames.clone(),
        fallback: true,
        hydro: None,
        climate: None,
        landuse: None,
    };
    let state = Rc::new(RefCell::new((timefly_worker::Engine::new(), Vec::new())));
    let mut link = crate::region::worker::Link::new(Box::new(EnginePort(state)), setup);
    let id = link
        .submit(&inputs, None, true)
        .expect("the worker takes it");
    let made = link.poll(id).expect("finished in-process").unwrap();
    crate::region::worker::install(link);
    Arc::new(made.run.grid)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_worker_places_the_tiles_the_page_would() {
    use crate::region::worker;
    let grid = install_with_region();
    let app = || {
        let mut settings = unbounded();
        // Only tile layouts are compared below, so skip spawning unused building meshes.
        settings.full_cap = 0;
        settings.block_cap = 0;
        let mut app = app(settings);
        app.edit_schedule(PostUpdate, |s| {
            s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        app
    };
    let mut there = app();
    look_from(&mut there, &grid, 0.0, 0.0);
    let order = settle(&mut there, 400);
    assert_eq!(worker::installed_tiles_placed() as usize, order.len());
    let there = shown_layouts(&there);

    let mut lost = app();
    look_from(&mut lost, &grid, 0.0, 0.0);
    lost.update();
    lost.update();
    worker::uninstall();
    settle(&mut lost, 60);

    let mut here = app();
    look_from(&mut here, &grid, 0.0, 0.0);
    settle(&mut here, 60);
    let here = shown_layouts(&here);
    assert!(here.iter().any(|t| t.contains("PlacedBuilding")));
    assert_eq!(there.len(), here.len());
    for ((a, b), c) in there.iter().zip(&here).zip(shown_layouts(&lost)) {
        assert!(a == b, "the worker's tile differs: {}", &b[..60]);
        assert!(*b == c, "the lost worker's tile differs: {}", &b[..60]);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_region_the_worker_did_not_make_is_settled_by_the_page() {
    use crate::region::worker;
    install_with_region();
    let mut app = app(unbounded());
    app.edit_schedule(PostUpdate, |s| {
        s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
    });
    look_from(&mut app, &plain(), 0.0, 0.0);
    settle(&mut app, 60);
    assert_eq!(worker::installed_tiles_placed(), 0);
    worker::uninstall();
}

#[test]
fn flyover_obstacles_arrive_and_leave_with_the_drawn_chunk() {
    use crate::fly_camera::FlyState;
    use crate::plants::PlantTiles;
    use crate::plants::obstacles;
    use crate::scene::obstacles::{NearObstacles, SurveyObstacles};
    let mut app = app(unbounded());
    app.init_asset::<StandardMaterial>()
        .init_asset::<crate::landmarks::surface::SurfaceMaterial>()
        .init_resource::<PlantTiles>()
        .insert_resource(FlyState {
            pos_m: DVec3::new(211., 62., 200.),
            ..default()
        })
        .add_systems(
            PostUpdate,
            (survey::draw, roads::columns::refresh)
                .chain()
                .after(SettlementTileSystems),
        );
    obstacles::add_obstacle_systems(&mut app);
    let grid = plain();
    look_from(&mut app, &grid, 200., 200.);
    settle(&mut app, 60);
    {
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        let tile = tiles
            .shown
            .get_mut(&SettlementTileKey { ix: 0, iz: 0 })
            .unwrap();
        let layout = Arc::make_mut(&mut tile.layout);
        let chunk = Arc::make_mut(&mut layout.survey.chunks)
            .entry((0, 0))
            .or_default();
        let top = |x, z| Vec3::new(x, 66.63, z);
        chunk.freeways.push(roads::freeway::Span::ordinary(
            [
                top(205., 204.),
                top(215., 204.),
                top(215., 196.),
                top(205., 196.),
            ],
            [90; 3],
            Some(roads::freeway::Column {
                top: top(210., 200.),
                floor: 60.,
                lift: 6.4,
            }),
        ));
    }
    let present = |app: &App| {
        app.world()
            .resource::<NearObstacles>()
            .0
            .iter()
            .any(|o| matches!(o, timefly_core::flight::obstacles::Obstacle::Slab { .. }))
    };
    let pillars = |app: &App| {
        app.world()
            .resource::<NearObstacles>()
            .0
            .iter()
            .filter(|o| {
                matches!(o, timefly_core::flight::obstacles::Obstacle::OrientedBox {centre_m,..}
            if centre_m.x == 210. && centre_m.z == 200.)
            })
            .count()
    };
    let column_mesh = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, (With<SurveyObstacles>, With<Mesh3d>)>()
            .single(world)
            .ok()
    };
    assert!(!present(&app));
    app.update();
    assert_eq!(count::<SurveyObstacles>(&mut app), 2);
    let initial = column_mesh(&mut app).unwrap();
    app.update();
    assert!(present(&app));
    assert_eq!(pillars(&app), 2);

    // The fly stays still while the railway arrives, moves on a rebuild,
    // and disappears. The deck must stay solid through every transition.
    let track = |x| {
        let mut beds = crate::railways::RailBeds::default();
        beds.add(Vec3::new(x, 60., 190.), Vec3::new(x, 60., 210.));
        beds
    };
    let rail = app.world_mut().spawn(track(210.)).id();
    app.update();
    assert!(app.world().get_entity(initial).is_err());
    assert!(column_mesh(&mut app).is_none());
    app.update();
    assert!(present(&app));
    assert_eq!(pillars(&app), 0);
    app.world_mut().despawn(rail);
    let clear = app.world_mut().spawn(track(250.)).id();
    app.update();
    let restored = column_mesh(&mut app).unwrap();
    app.update();
    assert!(present(&app));
    assert_eq!(pillars(&app), 2);
    app.world_mut().despawn(clear);
    app.update();
    assert_eq!(column_mesh(&mut app), Some(restored));
    look_from(&mut app, &grid, 3800., 200.);
    app.update();
    assert_eq!(count::<SurveyObstacles>(&mut app), 0);
    app.update();
    assert!(!present(&app));
}

#[test]
fn street_trees_grow_among_the_plants_and_go_with_their_streets() {
    use crate::settlement::StreetTree;
    use timefly_core::settlement::city::street_trees::{Guard, StreetTreeKind};
    use timefly_core::vegetation::kinds::PlantKind;
    use timefly_settlement::reach::TileDetail;
    use timefly_settlement::street_detail::Piece;

    let mut app = plant_app(GenMode::Budgeted {
        budget: Duration::from_secs(600),
    });
    app.init_asset::<SettlementMaterial>()
        .init_resource::<Ready>()
        .add_systems(Last, collect);
    add_headless_settlement_systems(&mut app);
    let mut settings = unbounded();
    settings.block_crowds = false;
    app.insert_resource(settings);
    let grid = finland(YearsBp(0.0), BiomeClass::Boreal);
    enter(&mut app, &grid);
    place_camera(&mut app, 200.0, 200.0, 60.0, DVec2::Y);
    settle(&mut app, 60);
    settle_plants(&mut app, 200);

    // The trees of every plant tile, by kind.
    let trees = |app: &App| {
        let mut natural = 0;
        let mut street = Vec::new();
        let tiles = app.world().resource::<PlantTiles>();
        for t in tiles.placed().filter(|t| t.key.class == SizeClass::Tree) {
            assert_eq!(t.reach.len(), t.plants.len());
            for p in t.plants.iter() {
                match p.kind {
                    PlantKind::Palm => street.push(*p),
                    _ => natural += 1,
                }
            }
        }
        (natural, street)
    };
    // The settlement tile under the fly laid again, as its streets' packs arrive or go.
    let detail = |app: &mut App, detail: TileDetail| {
        let again = app.world_mut().spawn_empty().id();
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let tile = tiles.shown.get_mut(&key).unwrap();
        tile.entity = again;
        let survey = &mut Arc::make_mut(&mut tile.layout).survey;
        survey.detail = detail;
        // Two plant tiles' worth of a street, in palms that no Finnish wood has.
        let chunks = Arc::make_mut(&mut survey.chunks);
        let street = &mut chunks.entry((0, 0)).or_default().street;
        street.clear();
        street.extend((0..20).map(|k| {
            Piece::StreetTree(StreetTree {
                at: Vec3::new(150.0 + 11.0 * k as f32, 300.0, 200.0),
                facing: 0.0,
                kind: StreetTreeKind::Palm,
                height: 9.0,
                seed: 7919 * k,
                guard: Guard::Hoops,
                biome: BiomeClass::TemperateBroadleaf,
            })
        }));
    };
    let (natural, street) = trees(&app);
    assert!(natural > 100 && street.is_empty());

    detail(&mut app, TileDetail::Street);
    app.update();
    settle_plants(&mut app, 200);
    let (still, street) = trees(&app);
    assert_eq!(still, natural);
    assert_eq!(street.len(), 20);
    for p in &street {
        assert!(crate::plants::thinning::thin_unit(p.seed) <= 0.01);
        assert!((299.8..300.0).contains(&p.local_m.y));
    }

    detail(&mut app, TileDetail::Far);
    app.update();
    settle_plants(&mut app, 200);
    assert_eq!(trees(&app), (natural, Vec::new()));
}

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
    settle_plants(&mut app, 20_000);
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
    // On a busy machine it would walk off its mark before it is looked for.
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(1),
    ));
    place_camera(&mut app, spot.x, spot.z, 50., DVec2::Y);
    settle_plants(&mut app, 400);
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
fn wildlife_dinosaurs_walk_hunt_and_feed_on_the_drawn_ground() {
    use crate::wildlife;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    // Open country, where there is room to hunt.
    let grid = finland(YearsBp::from_myr(150.), BiomeClass::Steppe);
    enter(&mut app, &grid);
    place_camera(&mut app, 1000., 2000., 10., DVec2::Y);
    settle_plants(&mut app, 400);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(200),
    ));
    let mut parties = app
        .world_mut()
        .query_filtered::<(Entity, &Name, &Transform), With<wildlife::roaming::Roaming>>();
    let mut places = |app: &App| -> Vec<(Entity, bool, DVec3)> {
        let origin = *app.world().resource::<RenderOrigin>();
        parties
            .iter(app.world())
            .map(|(id, name, t)| (id, name.as_str() == "Hunt", origin.to_local(t.translation)))
            .collect()
    };
    app.update();
    let before = places(&app);
    assert!(before.iter().any(|(_, hunt, _)| *hunt), "a hunt");
    assert!(before.iter().any(|(_, hunt, _)| !hunt), "one on its own");
    let feasts = app.world_mut().query::<&Name>();
    assert!(
        { feasts }
            .iter(app.world())
            .any(|n| n.as_str() == "Allosaur feast"),
        "a kill"
    );
    let mut steps = Vec::new();
    for _ in 0..200 {
        app.update();
        let falls = app.world().resource::<Messages<crate::audio::Footfall>>();
        steps.extend(falls.iter_current_update_messages().copied());
    }
    // Each step is heard from the ground, close to one of those that walk, and with its weight.
    assert!(steps.iter().any(|s| s.load_kg > 1_000.), "nobody treads");
    let after = places(&app);
    let party = |at: DVec3| {
        let ends = before.iter().chain(&after);
        ends.map(|(_, _, p)| p.distance(at))
            .fold(f64::MAX, f64::min)
    };
    assert!(steps.iter().all(|s| party(s.at_m) < 60.));
    let walked = |(id, hunt, at): &&(Entity, bool, DVec3)| {
        let now = after.iter().find(|(other, ..)| other == id);
        !hunt && now.is_some_and(|(_, _, now)| now.distance(*at) > 2.)
    };
    assert!(before.iter().filter(walked).count() > 0, "none walked");
    let view = app.world().resource::<PlantView>();
    for (_, _, at) in &after {
        let ground = drawn_ground_m(&view.grid, &view.settings, at.x, at.z, 0);
        assert!((at.y - f64::from(ground)).abs() < 0.5, "{at} over {ground}");
    }
    for at in steps.iter().map(|s| s.at_m) {
        let ground = drawn_ground_m(&view.grid, &view.settings, at.x, at.z, 0);
        assert!(
            (at.y - f64::from(ground)).abs() < 0.05,
            "{at} over {ground}"
        );
    }
}

#[test]
fn wildlife_horses_roam_iceland_as_a_marked_herd() {
    use crate::wildlife;
    use timefly_core::fauna::modern::Animal;
    use timefly_core::fauna::{Creature, sightings::Sight};
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    let skagafjordur = geo_to_render(latlon_to_geo(65.6, -19.4));
    let grid = region_with(skagafjordur, YearsBp(0.), BiomeClass::Tundra, 60);
    enter(&mut app, &grid);
    place_camera(&mut app, 1000., 2000., 200., DVec2::Y);
    for _ in 0..60 {
        app.update();
    }
    let horse = Sight::Land(Creature::Living(Animal::IcelandicHorse));
    let eye = DVec2::new(1000., 2000.);
    let sightings = app.world().resource::<wildlife::sightings::Sightings>();
    let spot = (sightings.all().filter(|s| s.sight == horse))
        .map(|s| s.at.xz())
        .min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)))
        .expect("a herd is marked");
    place_camera(&mut app, spot.x, spot.y, 10., DVec2::Y);
    settle_plants(&mut app, 400);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(200),
    ));
    let mut herds = app.world_mut().query::<&wildlife::roaming::Roaming>();
    let mut stand = |app: &App| -> Vec<(usize, DVec3, f32)> {
        let mut found = herds.iter(app.world()).filter_map(|r| r.herd_at(spot));
        found.next().expect("the herd is at its mark")
    };
    let before = stand(&app);
    assert!(before.len() >= 9, "{} horses", before.len());
    let coats: HashSet<_> = before.iter().map(|(kind, ..)| *kind).collect();
    assert!(coats.len() > 2, "all alike");
    for _ in 0..1000 {
        app.update();
    }
    let after = stand(&app);
    let moved = before.iter().zip(&after);
    let moved = moved.filter(|((_, a, _), (_, b, _))| a.distance(*b) > 6.);
    assert!(2 * moved.count() > before.len(), "the herd stays put");
    let view = app.world().resource::<PlantView>();
    for (_, at, _) in &after {
        let ground = drawn_ground_m(&view.grid, &view.settings, at.x, at.z, 0);
        assert!((at.y - f64::from(ground)).abs() < 0.4, "{at} over {ground}");
    }
}

#[test]
fn wildlife_pythons_slither_over_the_drawn_ground() {
    use crate::scene::obstacles::mobile::Body;
    use crate::wildlife;
    use bevy::mesh::skinning::SkinnedMesh;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    let siam = geo_to_render(latlon_to_geo(16., 99.));
    let grid = region_with(siam, YearsBp(0.), BiomeClass::MonsoonSavanna, 60);
    enter(&mut app, &grid);
    place_camera(&mut app, 2200., 2000., 10., DVec2::Y);
    settle_plants(&mut app, 400);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(200),
    ));
    let mut skins = app.world_mut().query::<(Entity, &SkinnedMesh)>();
    let mut bodies = |app: &App| -> Vec<(Entity, Vec<DVec3>)> {
        let world = app.world();
        let origin = *world.resource::<RenderOrigin>();
        let at = |id: &Entity| origin.to_local(world.get::<Transform>(*id).unwrap().translation);
        skins
            .iter(world)
            .map(|(id, skin)| (id, skin.joints.iter().map(at).collect()))
            .collect()
    };
    app.update();
    let before = bodies(&app);
    assert!(!before.is_empty(), "no python");
    for _ in 0..300 {
        app.update();
    }
    let after = bodies(&app);
    let view = app.world().resource::<PlantView>();
    let mut slithered = 0;
    for (id, body) in &after {
        assert_eq!(body.len(), timefly_wildlife::snakes::JOINTS);
        for at in body {
            let ground = drawn_ground_m(&view.grid, &view.settings, at.x, at.z, 0);
            let over = at.y - f64::from(ground);
            assert!(
                (0. ..0.8).contains(&over),
                "{at} is {over} m over the ground"
            );
        }
        // It bends, and no part of it is torn from the next.
        for next in body.windows(2) {
            assert!(next[0].distance(next[1]) < 0.3, "{next:?}");
        }
        let start = before.iter().find(|(other, _)| other == id);
        slithered += usize::from(start.is_some_and(|(_, then)| then[0].distance(body[0]) > 2.));
        // What the fly bumps into is where the joints are, not where the skin is made.
        assert!(app.world().get::<Body>(*id).is_none());
        let joints = &app.world().get::<SkinnedMesh>(*id).unwrap().joints;
        let solid = |id: &&Entity| app.world().get::<Body>(**id).is_some();
        assert!(joints.iter().filter(solid).count() >= joints.len() / 2);
    }
    assert!(slithered > 0, "none of {} slithered", after.len());
}

/// The Serengeti today with its wildlife, a fifth of a second going by each frame.
fn savanna() -> App {
    use crate::wildlife;
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    let serengeti = geo_to_render(latlon_to_geo(-2.3, 34.8));
    let mut grid = region_with(serengeti, YearsBp(0.), BiomeClass::MonsoonSavanna, 60);
    let ground = Arc::get_mut(&mut grid).expect("nothing else holds it");
    for field in [&mut ground.inner, &mut ground.apron] {
        for e in field.ecology_mut() {
            e[1] = Continent::Africa as u8;
        }
    }
    enter(&mut app, &grid);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(200),
    ));
    app
}

#[test]
fn wildlife_camels_march_across_the_dunes() {
    use crate::wildlife;
    use timefly_wildlife::{desert, survey::tile_seed};
    let mut app = plant_app(GenMode::Parallel);
    app.init_asset::<StandardMaterial>()
        .init_asset::<wildlife::coat::CoatMaterial>();
    wildlife::install(&mut app);
    let sahara = geo_to_render(latlon_to_geo(24., 12.));
    let grid = region_with(sahara, YearsBp(0.), BiomeClass::HotDesert, 60);
    enter(&mut app, &grid);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(200),
    ));
    // The nearest tile with a caravan in it.
    let side = class_tile_m(SizeClass::Shrub);
    let tiles = (0..400).flat_map(|ring: i64| (-ring..=ring).map(move |x| (x, ring)));
    let centre = |(x, z): (i64, i64)| (DVec2::new(x as f64, z as f64) + 0.5) * side;
    let spot = tiles
        .filter(|&(x, z)| desert::may_have_caravan(&grid, centre((x, z)), tile_seed(x, z)))
        .map(centre)
        .next()
        .expect("a sand sea");
    place_camera(&mut app, spot.x, spot.y + 30., 10., DVec2::NEG_Y);
    settle_plants(&mut app, 400);
    let mut parties = app.world_mut().query::<&wildlife::roaming::Roaming>();
    let mut caravan = |app: &App| {
        let mut all = parties.iter(app.world()).filter_map(|r| r.herd_at(spot));
        all.next().expect("a caravan")
    };
    let before = caravan(&app);
    assert!((2..=5).contains(&before.len()), "{} camels", before.len());
    for _ in 0..600 {
        app.update();
    }
    for ((kind, was, _), (_, is, _)) in before.iter().zip(caravan(&app)) {
        assert_eq!(*kind, desert::BASE);
        assert!(was.distance(is) > 6., "one stands still");
    }
}

#[test]
fn wildlife_zebras_graze_and_walk_as_a_herd() {
    use crate::wildlife;
    use timefly_wildlife::zebras::ZEBRA;
    let mut app = savanna();
    let mut parties = app.world_mut().query::<&wildlife::roaming::Roaming>();
    let mut herds = |app: &App| -> Vec<Vec<(usize, DVec3, f32)>> {
        let all = parties.iter(app.world()).filter_map(|r| r.herd());
        all.filter(|h| h[0].0 == ZEBRA).collect()
    };
    let mut before = Vec::new();
    for place in 0..12 {
        place_camera(
            &mut app,
            1000. + 250. * f64::from(place),
            2000.,
            10.,
            DVec2::Y,
        );
        settle_plants(&mut app, 400);
        before = herds(&app);
        if !before.is_empty() {
            break;
        }
    }
    assert!(!before.is_empty(), "no zebras walk");
    for herd in &before {
        assert!((2..=12).contains(&herd.len()), "{} zebras", herd.len());
        assert!(herd.iter().all(|(kind, ..)| *kind == ZEBRA));
    }
    for _ in 0..1000 {
        app.update();
    }
    let after = herds(&app);
    let far = |(a, b): &(&Vec<_>, &Vec<_>)| {
        let went = |((_, a, _), (_, b, _)): (&(_, DVec3, _), &(_, DVec3, _))| a.distance(*b);
        a.iter().zip(b.iter()).map(went).fold(0., f64::max) > 6.
    };
    let walked = before.iter().zip(&after).filter(far).count();
    assert!(
        2 * walked > before.len(),
        "{walked} of {} walk",
        before.len()
    );
}

#[test]
fn wildlife_big_animals_walk_alone_and_in_herds() {
    use crate::wildlife;
    use timefly_wildlife::zebras::ZEBRA;
    let mut app = savanna();
    let mut parties = app
        .world_mut()
        .query::<(Entity, &wildlife::roaming::Roaming)>();
    // Where each walker of the parties there stands, but for the zebras.
    let mut stand = |app: &App| -> HashMap<(Entity, usize), (usize, DVec3)> {
        let of = |(id, r): (Entity, &wildlife::roaming::Roaming)| {
            let all = r.stand().into_iter().enumerate();
            all.map(move |(i, at)| ((id, i), at)).collect::<Vec<_>>()
        };
        let all = parties.iter(app.world()).flat_map(of);
        all.filter(|(_, (kind, _))| *kind != ZEBRA).collect()
    };
    let (mut alone, mut together) = (0, 0);
    let (mut walked, mut all) = (0, 0);
    for place in 0..8 {
        let x = 1000. + 400. * f64::from(place);
        place_camera(&mut app, x, 2400., 10., DVec2::Y);
        settle_plants(&mut app, 400);
        let before = stand(&app);
        for _ in 0..500 {
            app.update();
        }
        let after = stand(&app);
        for (id, (_, at)) in &before {
            let Some((_, now)) = after.get(id) else {
                continue;
            };
            all += 1;
            walked += usize::from(now.distance(*at) > 3.);
            if before.contains_key(&(id.0, 1)) {
                together += 1;
            } else {
                alone += 1;
            }
        }
        if alone > 1 && together > 3 {
            break;
        }
    }
    assert!(
        alone > 0 && together > 1,
        "{alone} alone, {together} in herds"
    );
    assert!(2 * walked > all, "{walked} of {all} walk");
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
    settle_plants(&mut app, 400);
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
    settle_plants(&mut app, 400);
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
    settle_plants(&mut app, 400);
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
    // Its nest is under its feet, high in the same tree.
    let nest = app
        .world()
        .resource::<PlantTiles>()
        .placed()
        .flat_map(|t| t.plants.iter())
        .filter_map(|p| Some((p, perch(p)?)))
        .filter(|(_, perch)| perch.raptor_fork() == Some(fork))
        .find_map(|(p, perch)| crate::wildlife::nests::raptors_nest(p, &perch, &today))
        .expect("a hawk's nest");
    assert!(nest.at.xz().distance(fork.xz()) < 0.5 && nest.at.y < fork.y);
    assert!(nest.at.y > fork.y - 3.0, "{} {}", nest.at, fork);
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
    settle_plants(&mut app, 400);
    app.update();
    let mut q = app
        .world_mut()
        .query::<(&birds::Slot, &Visibility, &Transform)>();
    assert!(q.iter(app.world()).any(|(slot, v, t)| slot.is_nest()
        && *v == Visibility::Inherited
        && t.translation.is_finite()));
    place_camera(&mut app, fork.x, fork.z, 15., DVec2::Y);
    settle_plants(&mut app, 400);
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
        settle_plants(&mut app, 400);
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
    settle_plants(&mut app, 400);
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
    settle_plants(&mut app, 400);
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
    settle_plants(&mut app, 400);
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
    settle_plants(&mut app, 400);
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
