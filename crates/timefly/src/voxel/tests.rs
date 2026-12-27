use bevy::math::DVec2;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::region::grid::Field;
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::LodSettings;
use timefly_core::voxel::RockKind;

use super::*;
use crate::fly_camera::{FLY_RADIUS_M, FlyInput, FlyState, fly_step};

/// A steep, rocky Mediterranean slope (0.8, falling to the east), dry: overhangs and ledges.
fn steep_grid() -> Arc<RegionGrid> {
    let field = |res: u32, size_m: f64| {
        let step = size_m / f64::from(res - 1);
        let mut elevation = Vec::new();
        for _row in 0..res {
            for col in 0..res {
                let x = -size_m / 2.0 + f64::from(col) * step;
                elevation.push((3_000.0 - 0.8 * x.clamp(-3_000.0, 3_000.0)) as f32);
            }
        }
        let n = elevation.len();
        let era = VegetationEra::Modern as u8;
        let mut f = Field::dry(
            res,
            size_m,
            elevation,
            vec![[BiomeClass::Mediterranean as u8, era, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, 0, 150, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 513,
            apron_res: 65,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(43.0, 5.0)), YearsBp(0.0), 3)
        },
        inner: field(513, REGION_SIZE_M),
        apron: field(65, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<ScatterMaterial>();
    crate::scatter::add_scatter_systems(&mut app);
    add_rock_systems(&mut app);
    app.insert_resource(RockSettings {
        mode: GenMode::Budgeted {
            budget: Duration::from_millis(40),
        },
    });
    app
}

fn view(grid: &Arc<RegionGrid>, x: f64, z: f64, agl_m: f64) -> PlantView {
    let ground = f64::from(blended_height_m(grid, x, z));
    PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(x, ground + agl_m, z),
        heading: DVec2::Y,
    }
}

fn settle(app: &mut App) {
    for _ in 0..400 {
        app.update();
        if app.world().resource::<RockTiles>().settled()
            && app.world().resource::<RockStats>().tiles > 0
        {
            break;
        }
    }
    app.update();
}

fn rock_entities(app: &mut App) -> usize {
    let mut q = app
        .world_mut()
        .query::<(&Name, &Mesh3d, &MeshTag, &ChildOf)>();
    q.iter(app.world())
        .filter(|(n, ..)| n.as_str() == "Rock feature")
        .count()
}

#[test]
fn rock_streams_round_a_low_camera_and_clears_from_high_up() {
    let grid = steep_grid();
    let mut app = app();
    app.insert_resource(view(&grid, 1_000.0, 500.0, 30.0));
    settle(&mut app);
    let stats = app.world().resource::<RockStats>().clone();
    assert!(stats.tiles >= 12, "{} tiles", stats.tiles);
    assert!(stats.features >= 10, "{} features", stats.features);
    assert_eq!(rock_entities(&mut app), stats.features);
    let obstacles = app.world().resource::<RockObstacles>().0.clone();
    assert_eq!(obstacles.len(), stats.features);
    // Every shown feature stands within reach of the camera and is a slope feature here.
    for o in obstacles.iter() {
        let Obstacle::Rock(f) = o else {
            panic!("{o:?}")
        };
        assert!(matches!(f.kind, RockKind::Overhang | RockKind::Ledges));
        let d = (f.seat_m.xz() - DVec2::new(1_000.0, 500.0)).length();
        assert!(d <= ROCK_KEEP_M + ROCK_TILE_M * 1.5, "feature {d} m off");
    }
    // Climbing out of the window clears it.
    app.insert_resource(view(&grid, 1_000.0, 500.0, ROCK_MAX_AGL_M + 50.0));
    app.update();
    app.update();
    assert_eq!(app.world().resource::<RockStats>().tiles, 0);
    assert!(app.world().resource::<RockObstacles>().0.is_empty());
    app.update();
    assert_eq!(rock_entities(&mut app), 0);
    // Back down, then no region: cleared again.
    app.insert_resource(view(&grid, 1_000.0, 500.0, 30.0));
    settle(&mut app);
    assert!(app.world().resource::<RockStats>().tiles > 0);
    // A replacement grid initially has no finished placements. Its first
    // frame must still withdraw the old grid's collision surface.
    let rebuilt = Arc::new((*grid).clone());
    app.insert_resource(view(&rebuilt, 1_000.0, 500.0, 30.0));
    app.update();
    assert!(app.world().resource::<RockObstacles>().0.is_empty());
    assert_eq!(app.world().resource::<RockStats>().tiles, 0);
    settle(&mut app);
    assert!(app.world().resource::<RockStats>().tiles > 0);
    app.world_mut().remove_resource::<PlantView>();
    app.update();
    app.update();
    assert_eq!(rock_entities(&mut app), 0);
    assert!(app.world().resource::<RockObstacles>().0.is_empty());
}

#[test]
fn needed_tiles_are_within_reach_nearest_first_and_none_from_high_up() {
    let camera = DVec3::new(70.0, 400.0, -20.0);
    let tiles = needed_rock_tiles(camera, 300.0, ROCK_WINDOW_M);
    assert_eq!(tiles[0], (0, -1));
    let mut last = 0.0;
    for &(ix, iz) in &tiles {
        let d = rock_tile_distance_m(ix, iz, camera.x, camera.z);
        assert!(d <= ROCK_WINDOW_M && d >= last);
        last = d;
    }
    assert!(needed_rock_tiles(camera, 300.0 - ROCK_MAX_AGL_M, ROCK_WINDOW_M).is_empty());
}

fn stack(water_m: Option<f32>) -> RockFeature {
    RockFeature {
        kind: RockKind::SeaStack,
        seat_m: DVec3::new(10.0, -6.0, 20.0),
        yaw: 0.4,
        dims: [4.0, 2.8, 22.0, 0.85, 0.0, 0.0, 0.0, 0.0, 0.0],
        foot_m: 1.0,
        seed: 0x00AB_CDEF,
        biome: BiomeClass::Mediterranean,
        era: VegetationEra::Modern,
        water_m,
    }
}

#[test]
fn a_feature_draws_in_unit_scale_and_its_tag_holds_its_waterline_or_its_look() {
    let f = stack(Some(0.0));
    let mesh = timefly_core::voxel::mesh::mesh(&f);
    let drawn = rock_mesh(&f, &mesh);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(ps)) =
        drawn.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions")
    };
    assert!(ps.iter().flatten().all(|c| c.abs() <= 1.0 + 1e-5));
    // The waterline, 6 m up a mesh drawn at its scale, is where the shader's height share is.
    let (wet, tag) = rock_tag(&f);
    assert!(wet);
    let share = ScatterInstance {
        translation: Vec3::ZERO,
        scale: 1.0,
        yaw: 0.0,
        tag,
    }
    .wet();
    let want = (6.0 / rock_scale(&f) + 1.0) / 2.0;
    assert!((share - want).abs() < 1.0 / 255.0, "{share} {want}");
    let (dry, tag) = rock_tag(&stack(None));
    assert!(!dry);
    assert_eq!(
        tag,
        plant_tag(BiomeClass::Mediterranean, VegetationEra::Modern, 0xAB_CDEF)
    );
    // Placed under its anchor, the mesh's origin is its seat.
    let t = rock_transform(&f, DVec3::new(0.0, 0.0, 0.0));
    assert_eq!(t.translation, Vec3::new(10.0, -6.0, 20.0));
}

#[test]
fn the_fly_flown_into_rock_bounces_and_never_ends_inside_it() {
    let f = stack(None);
    let rock = [Obstacle::Rock(f)];
    let floor = |_: f64, _: f64| -6.0;
    let r = f64::from(FLY_RADIUS_M);
    for k in 0..24 {
        let heading = std::f32::consts::TAU * k as f32 / 24.0;
        // Start 25 m out on that heading at 5 m up, flying straight at the stack's axis.
        let dir = Vec3::new(heading.sin(), 0.0, heading.cos());
        let start = f.seat_m + (dir * 25.0).as_dvec3() + DVec3::new(0.0, 11.0, 0.0);
        let mut state = FlyState {
            pos_m: start,
            // Yaw 0 looks down -z, so facing back along `dir` toward the axis is yaw = atan2(x, z).
            yaw: dir.x.atan2(dir.z),
            ..FlyState::default()
        };
        let mut bounced = false;
        for _ in 0..240 {
            let before = state.since_bounce_s;
            state = fly_step(
                state,
                FlyInput {
                    move_local: Vec3::new(0.0, 0.0, -1.0),
                    scroll_climb: 0.0,
                    scroll_forward: 0.0,
                    look_delta: Vec2::ZERO,
                    turn: 0.0,
                    min_descent_mps: 0.0,
                    dt_s: 1.0 / 30.0,
                    confined: false,
                    indoors: false,
                    keep_tilt: false,
                },
                floor,
                &rock,
            );
            bounced |= state.since_bounce_s < before;
            assert!(
                f.distance_m(state.pos_m) > 0.0 && !rock[0].holds(state.pos_m, r),
                "heading {k}: in the rock at {}",
                state.pos_m
            );
        }
        assert!(bounced, "heading {k}: never bounced");
    }
}

#[test]
fn architecture_rock_placements_skip_waiting_tiles_before_counting_slots() {
    let needed = [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0)];
    let mut keep = needed.to_vec();
    keep.push((7, 0));
    let shown = HashMap::from([((0, 0), ()), ((9, 0), ())]);
    let placing = HashMap::from([((1, 0), ()), ((2, 0), ()), ((3, 0), ()), ((7, 0), ())]);
    let finished = vec![((4, 0), 4), ((8, 0), 8)];
    let plan = rock_plan(&needed, &keep, &shown, &placing, finished, true);
    assert_eq!(plan.install, vec![((4, 0), 4)]);
    assert_eq!(plan.cancel, [(7, 0)]);
    assert_eq!(plan.evict, [(9, 0)]);
    assert_eq!(plan.slots, 1);
    assert_eq!(plan.candidates, [(5, 0), (6, 0)]);
    assert_eq!(
        plan.starts(|k| (k.0 != 5).then_some(k.0)),
        vec![((6, 0), 6)]
    );
    assert_eq!(plan.starts(Some).len(), 1);
    let stepped = rock_plan(&needed, &keep, &shown, &placing, vec![((7, 0), 7)], false);
    assert_eq!(stepped.install, vec![((7, 0), 7)]);
    assert_eq!(stepped.starts(Some).len(), 3);
}

#[test]
fn streaming_grid_waits_for_the_latest_snapshot_and_detects_rebuilds() {
    let grid = steep_grid();
    let mut next = grid.spec;
    next.snapshot = YearsBp(1000.);
    let rebuilt = Arc::new((*grid).clone());
    assert_eq!(
        grid_step(Some(&grid), None, None, &grid),
        GridStep::Continue
    );
    assert_eq!(
        grid_step(Some(&grid), None, None, &rebuilt),
        GridStep::Replace
    );
    assert_eq!(
        grid_step(Some(&grid), None, Some(next), &grid),
        GridStep::Await(next)
    );
    assert_eq!(
        grid_step(None, Some(next), None, &grid),
        GridStep::Await(next)
    );
    assert_eq!(
        grid_step(None, Some(next), Some(grid.spec), &grid),
        GridStep::Replace
    );
}
