//! (`scene` builds a headless app with a terrain scene for other modules' tests.)

use std::collections::BTreeSet;

use bevy::asset::AssetPlugin;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{Field, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::{curvature_drop_m, morph_vertex, select_patches};

use super::*;
use crate::scene::{GlobeCamera, TerrainSun};
use material::patch_instances;

/// Heights that vary on every axis: a tilted plane plus ripples, about −500 to 2,500 m.
fn field(res: u32, size_m: f64) -> Field {
    let mut elevation_m = Vec::new();
    for row in 0..res {
        for col in 0..res {
            let (x, z) = (f64::from(col), f64::from(row));
            elevation_m.push((1000.0 + 40.0 * x - 25.0 * z + 300.0 * (x * 0.7).sin()) as f32);
        }
    }
    Field::dry(
        res,
        size_m,
        elevation_m,
        vec![[0, 0, 0, 0]; (res * res) as usize],
    )
}

fn grid() -> Arc<RegionGrid> {
    let center = geo_to_render(latlon_to_geo(46.5, 10.0));
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 33,
            apron_res: 17,
            ..RegionSpec::new(center, YearsBp(0.0), 1)
        },
        inner: field(33, REGION_SIZE_M),
        apron: field(17, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

#[test]
fn survey_geometry_bypasses_the_patch_buffer_in_both_terrain_passes() {
    let shared = include_str!("../../../timefly/assets/shaders/terrain_cdlod.wesl");
    assert!(shared.contains(&format!(
        "const SURVEY_SHORE_TAG: u32 = {SURVEY_SHORE_TAG:#x}u;"
    )));
    for shader in [
        include_str!("../../../timefly/assets/shaders/ground.wesl"),
        include_str!("../../../timefly/assets/shaders/terrain_prepass.wesl"),
    ] {
        let (bank, _) = shader.split_once("terrain_patch(tag)").unwrap();
        assert!(bank.contains("if tag == SURVEY_SHORE_TAG"));
        assert!(bank.contains("get_world_from_local(in.instance_index)"));
    }
}

#[test]
fn pool_grows_in_chunks_and_never_shrinks() {
    assert_eq!(pool_len(0, 0), 0);
    assert_eq!(pool_len(0, 1), PATCH_POOL_CHUNK);
    assert_eq!(pool_len(0, PATCH_POOL_CHUNK), PATCH_POOL_CHUNK);
    assert_eq!(pool_len(0, PATCH_POOL_CHUNK + 1), 2 * PATCH_POOL_CHUNK);
    // Fewer patches never shrink the pool.
    assert_eq!(pool_len(5 * PATCH_POOL_CHUNK, 3), 5 * PATCH_POOL_CHUNK);
    // The ceiling holds.
    assert_eq!(pool_len(0, MAX_TERRAIN_PATCHES + 500), MAX_TERRAIN_PATCHES);
    assert_eq!(pool_len(MAX_TERRAIN_PATCHES, 10), MAX_TERRAIN_PATCHES);
    assert_eq!(MAX_TERRAIN_PATCHES % PATCH_POOL_CHUNK, 0);
}

/// A camera 2 m over a 5,000 m plateau selects the finest level, within the budget; the same
/// camera measured from sea level (M3's metric) would not.
#[test]
fn low_flight_over_a_plateau_selects_the_finest_level() {
    let settings = LodSettings::region();
    let camera = DVec3::new(31_234.5, 5_002.0, -12_345.25);
    let patches = select_patches(camera, 5_000.0, &settings);
    assert!(patches.iter().any(|p| p.lod == 0), "no LOD 0 patch");
    assert!(
        patches.len() <= MAX_TERRAIN_PATCHES,
        "{} patches",
        patches.len()
    );
    let from_sea_level = select_patches(camera, 0.0, &settings);
    assert!(from_sea_level.iter().all(|p| p.lod > 0));
    let plan = plan_patches(
        camera,
        5_000.0,
        &RenderOrigin::default(),
        &settings,
        [4_000.0, 6_000.0],
        0,
    );
    assert_eq!(plan.instances, patch_instances(&patches, &settings));
    assert_eq!(plan.dropped, 0);
}

/// Every camera the fly can reach over the region (±150 km; from half a metre above the
/// ground, M4's clearance, to 50 km), over sea-level ground and a 5,000 m plateau, selects at
/// most [`MAX_TERRAIN_PATCHES`], so no frame drops a patch. A quarter of the positions sit on
/// the coarse levels' corners, where a selection splits the most nodes.
#[test]
fn the_patch_budget_holds_over_a_sweep() {
    let settings = LodSettings::region();
    let mut rng = 0x7F1E_0002_u64;
    let mut unit = move || {
        // SplitMix64.
        rng = rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut worst = (0usize, DVec3::ZERO, 0.0);
    for ground in [0.0, 5_000.0] {
        for height in [0.5, 2.0, 20.0, 300.0, 2_000.0, 50_000.0] {
            let (mut fewest, mut most) = (usize::MAX, 0);
            for k in 0..200 {
                let mut at = || (unit() * 2.0 - 1.0) * 150_000.0;
                let (mut x, mut z) = (at(), at());
                if k % 4 == 0 {
                    let corner = settings.patch_size_m(9 + k % 3);
                    x = (x / corner).round() * corner + unit() - 0.5;
                    z = (z / corner).round() * corner + unit() - 0.5;
                }
                let camera = DVec3::new(x, ground + height, z);
                let n = select_patches(camera, ground, &settings).len();
                (fewest, most) = (fewest.min(n), most.max(n));
                if n > worst.0 {
                    worst = (n, camera, ground);
                }
            }
            println!("{height} m above ground at {ground} m: {fewest}..{most} patches");
        }
    }
    println!(
        "worst selection: {} patches at {} over ground at {} m",
        worst.0, worst.1, worst.2
    );
    assert!(worst.0 <= MAX_TERRAIN_PATCHES, "{worst:?}");
    // The ceiling is not wildly oversized either: within two chunks of the worst case.
    assert!(
        MAX_TERRAIN_PATCHES < worst.0 + 2 * PATCH_POOL_CHUNK,
        "{worst:?}"
    );
}

#[test]
fn plan_packs_the_selection_with_bounds() {
    let settings = LodSettings::region();
    let range = [-500.0, 2_500.0];
    let camera = DVec3::new(12_000.0, 1_500.0, -40_000.0);
    let origin = RenderOrigin::default();
    let plan = plan_patches(camera, 300.0, &origin, &settings, range, 0);
    let patches = select_patches(camera, 300.0, &settings);
    assert_eq!(plan.instances, patch_instances(&patches, &settings));
    assert_eq!(plan.bounds.len(), patches.len());
    assert_eq!(plan.pool_len, pool_len(0, patches.len()));
    assert_eq!(plan.dropped, 0);
    // An oversized pool is kept.
    let kept = plan_patches(
        camera,
        300.0,
        &origin,
        &settings,
        range,
        MAX_TERRAIN_PATCHES,
    );
    assert_eq!(kept.pool_len, MAX_TERRAIN_PATCHES);
}

#[test]
fn bounds_hold_every_displaced_vertex() {
    let settings = LodSettings::region();
    let range = [-500.0f32, 2_500.0f32];
    for (camera, ground) in [
        (DVec3::new(0.0, 150.0, 0.0), 0.0),
        (DVec3::new(1_234.5, 2_002.0, -987.25), 2_000.0),
        (DVec3::new(140_000.0, 8_000.0, -90_000.0), 0.0),
        (DVec3::new(-73_210.0, 60_000.0, 41_007.0), 0.0),
    ] {
        // Bounds and vertices both in render space, from the centre and from an origin
        // recentred on the camera.
        let mut near = RenderOrigin::default();
        near.recentre(camera.xz());
        for origin in [RenderOrigin::default(), near] {
            let cells = origin.cells(&settings);
            let render = origin.to_render(camera);
            for patch in select_patches(camera, ground, &settings) {
                let aabb = patch_bounds(&patch, range, camera, &origin);
                let (lo, hi) = (aabb.min(), aabb.max());
                let n = settings.patch_quads;
                for (i, j) in [(0, 0), (n, n), (1, n - 1), (n - 1, 1), (n / 2, n / 2 + 1)] {
                    let [x, z] = morph_vertex(
                        [i, j],
                        &patch,
                        render.to_array(),
                        ground as f32,
                        cells,
                        &settings,
                    );
                    let d = Vec2::new(x - render.x, z - render.z).length();
                    let drop = curvature_drop_m(f64::from(d)) as f32;
                    // The detail relief (M4 Task 5) reaches up to its amplitude above and
                    // below the fields' heights.
                    let relief = timefly_core::terrain::detail::DETAIL_MAX_AMPLITUDE_M;
                    for h in [range[0] - relief, range[1] + relief] {
                        let p = Vec3::new(x, h - drop, z);
                        let inside = p.cmpge(Vec3::from(lo) - 1e-3).all()
                            && p.cmple(Vec3::from(hi) + 1e-3).all();
                        assert!(inside, "{p} outside {lo:?}..{hi:?} for {patch:?}");
                    }
                }
            }
        }
    }
}

/// The terrain selects and morphs by the camera's height above the drawn ground: LOD 0's
/// triangles with their detail relief (M4 Task 5), the ground collision uses, not the bare
/// bilinear heights.
#[test]
fn the_ground_under_the_camera_is_the_drawn_ground() {
    let mut g = (*grid()).clone();
    for f in [&mut g.inner, &mut g.apron] {
        for e in f.ecology_mut().iter_mut() {
            *e = [0, 0, 255, 255];
        }
    }
    let settings = LodSettings::region();
    let mut moved = 0.0f64;
    for k in 0..40 {
        let camera = DVec3::new(
            123.4 + 97.0 * f64::from(k),
            300.0,
            -55.5 + 41.0 * f64::from(k),
        );
        let drawn = timefly_core::terrain::drawn_ground_m(&g, &settings, camera.x, camera.z, 0);
        assert_eq!(ground_under_m(&g, camera), f64::from(drawn));
        moved = moved.max(
            (f64::from(drawn)
                - f64::from(timefly_core::terrain::blended_height_m(
                    &g, camera.x, camera.z,
                )))
            .abs(),
        );
    }
    assert!(
        moved > 0.3,
        "the relief never moved the ground under the camera ({moved} m)"
    );
}

#[test]
fn grid_mesh_splits_quads_on_the_rising_diagonal() {
    let mesh = grid_mesh(4);
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|a| a.as_float3())
        .unwrap();
    assert_eq!(positions.len(), 25);
    assert_eq!(positions[0], [0.0, 0.0, 0.0]);
    assert_eq!(positions[24], [1.0, 0.0, 1.0]);
    // Index (i, j) sits at (i, 0, j) / quads; i runs fastest.
    assert_eq!(positions[1 + 5 * 3], [0.25, 0.0, 0.75]);
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("u32 indices");
    };
    assert_eq!(indices.len(), 4 * 4 * 6);
    let grid = |v: u32| {
        let p = positions[v as usize];
        ((p[0] * 4.0) as i32, (p[2] * 4.0) as i32)
    };
    for tri in indices.chunks(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|v| Vec3::from(positions[v as usize]));
        // Faces +y (front faces wind counter-clockwise seen from above).
        assert!((b - a).cross(c - a).y > 0.0, "{tri:?}");
        // Each triangle holds its quad's (i, j)–(i+1, j+1) diagonal.
        let corners: Vec<(i32, i32)> = tri.iter().map(|&v| grid(v)).collect();
        let (i0, j0) = (
            corners.iter().map(|c| c.0).min().unwrap(),
            corners.iter().map(|c| c.1).min().unwrap(),
        );
        assert!(corners.contains(&(i0, j0)) && corners.contains(&(i0 + 1, j0 + 1)));
    }
}

#[test]
fn debug_camera_looks_north_and_down_from_above_the_centre() {
    let grid = grid();
    let ground = timefly_core::terrain::blended_height_m(&grid, 0.0, 0.0);
    assert!(ground > 0.0);
    let t = view::debug_camera_transform(&grid);
    assert_eq!(t.translation, Vec3::new(0.0, ground + 8_000.0, 0.0));
    let forward = t.forward().as_vec3();
    assert!(forward.z < 0.0 && forward.x.abs() < 1e-6, "{forward}");
    assert!(
        (forward.y.asin().to_degrees() + 20.0).abs() < 1e-4,
        "{forward}"
    );
}

// ---------------------------------------------------------------------------------------------
// The pool in a headless app (no renderer)

fn pool_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<TerrainMaterial>();
    add_terrain_systems(&mut app);
    // The globe camera, as GlobePlugin spawns it.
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

fn patch_entities(app: &mut App) -> BTreeSet<Entity> {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<TerrainPatch>>()
        .iter(world)
        .collect()
}

fn shown_slots(app: &mut App) -> BTreeSet<u32> {
    let world = app.world_mut();
    world
        .query::<(&TerrainPatch, &Visibility)>()
        .iter(world)
        .filter(|(_, v)| **v != Visibility::Hidden)
        .map(|(p, _)| p.slot)
        .collect()
}

fn set_camera(app: &mut App, at: Vec3) {
    let world = app.world_mut();
    let mut q = world.query_filtered::<&mut Transform, With<RegionCamera>>();
    q.single_mut(world).expect("one region camera").translation = at;
}

fn cameras(app: &mut App) -> (bool, bool, bool, bool) {
    let world = app.world_mut();
    let mut g = world.query_filtered::<(&Camera, Has<IsDefaultUiCamera>), With<GlobeCamera>>();
    let (gc, gu) = g.single(world).map(|(c, u)| (c.is_active, u)).unwrap();
    let mut r = world.query_filtered::<(&Camera, Has<IsDefaultUiCamera>), With<RegionCamera>>();
    let (rc, ru) = r
        .single(world)
        .map(|(c, u)| (c.is_active, u))
        .unwrap_or((false, false));
    (gc, gu, rc, ru)
}

#[test]
fn stationary_patch_pool_updates_only_changed_inputs() {
    let mut app = pool_app();
    enter(&mut app, &grid());
    app.update();
    set_camera(&mut app, Vec3::new(0.0, 3_000.0, 0.0));
    app.update();
    app.update();

    let scene = app.world().resource::<TerrainScene>();
    let handle = scene.buffer.clone();
    let selected = scene.patch_cache.plan.instances.len();
    let buffer_bytes = |app: &App| {
        app.world()
            .resource::<Assets<ShaderBuffer>>()
            .get(&handle)
            .unwrap()
            .cast_slice::<u8>()
            .unwrap()
            .to_vec()
    };
    let mut cursor = app
        .world()
        .resource::<Messages<AssetEvent<ShaderBuffer>>>()
        .get_cursor_current();
    let initial = buffer_bytes(&app);
    let entities = patch_entities(&mut app);
    app.update();
    app.update();
    assert!(
        cursor
            .read(app.world().resource::<Messages<AssetEvent<ShaderBuffer>>>())
            .next()
            .is_none()
    );

    app.world_mut().resource_mut::<TerrainSettings>().wireframe = true;
    app.update();
    let wireframe = buffer_bytes(&app);
    assert_ne!(
        &initial[..TERRAIN_PARAMS_BYTES],
        &wireframe[..TERRAIN_PARAMS_BYTES]
    );
    assert_eq!(
        &initial[TERRAIN_PARAMS_BYTES..],
        &wireframe[TERRAIN_PARAMS_BYTES..]
    );

    app.world_mut().resource_mut::<TerrainSettings>().visible = false;
    app.update();
    assert!(shown_slots(&mut app).is_empty());
    assert_eq!(buffer_bytes(&app), wireframe);
    app.world_mut().resource_mut::<TerrainSettings>().visible = true;
    app.update();
    assert_eq!(shown_slots(&mut app).len(), selected);

    // At altitude the pool keeps its entities but the unused buffer slots are cleared.
    set_camera(&mut app, Vec3::new(0.0, 500_000.0, 0.0));
    app.update();
    let remaining = shown_slots(&mut app).len();
    assert!(remaining < selected);
    assert_eq!(patch_entities(&mut app), entities);
    let bytes = buffer_bytes(&app);
    let first_spare = TERRAIN_PARAMS_BYTES + remaining * material::PATCH_INSTANCE_BYTES;
    assert!(bytes[first_spare..].iter().all(|&byte| byte == 0));
}

/// Only the shown patches that a railway's cutting or a mine's mouth touches draw with the mesh
/// whose pipeline may discard; the rest draw solid ground.
#[test]
fn only_patches_with_holes_draw_the_holed_mesh() {
    use bevy::math::DVec2;
    let grid = grid();
    let mut app = pool_app();
    enter(&mut app, &grid);
    app.update();
    set_camera(&mut app, Vec3::new(0.0, 100.0, 0.0));
    app.update();
    // The slots shown with the holed mesh, checked against the areas.
    let open = |app: &mut App, areas: &[HoleArea]| -> usize {
        let world = app.world_mut();
        let drawn: Vec<(u32, AssetId<Mesh>)> = world
            .query::<(&TerrainPatch, &Mesh3d)>()
            .iter(world)
            .map(|(p, m)| (p.slot, m.0.id()))
            .collect();
        let scene = world.resource::<TerrainScene>();
        let selected = &scene.patch_cache.selected;
        let mut open = 0;
        for (slot, mesh) in drawn {
            let Some(patch) = selected.get(slot as usize) else {
                continue;
            };
            let hole = holes::has_hole(patch, areas);
            let want = if hole { &scene.mesh } else { &scene.solid_mesh };
            assert_eq!(mesh, want.id(), "slot {slot}: {patch:?}");
            open += usize::from(hole);
        }
        open
    };
    assert_eq!(open(&mut app, &[]), 0);

    // A cutting published while the camera stands still.
    let cut = [DVec2::new(200.0, 200.0), DVec2::new(328.0, 328.0)];
    let buffer = app
        .world_mut()
        .resource_mut::<Assets<ShaderBuffer>>()
        .add(material::no_rail_cuts());
    let drawn_grid = app.world().resource::<TerrainScene>().grid.clone();
    app.world_mut()
        .resource_mut::<TerrainRailCuts>()
        .set(&drawn_grid, buffer, vec![cut]);
    app.update();
    let low = open(&mut app, &[cut]);
    assert!(low > 0);

    // The camera moves, and the slots go to other patches.
    set_camera(&mut app, Vec3::new(9_000.0, 2_000.0, -4_000.0));
    app.update();
    assert!(open(&mut app, &[cut]) > 0);

    // Two mines' mouths as well, then neither.
    let mouths = [
        Vec4::new(-60.0, 0.0, 10.0, 3.0),
        Vec4::new(-40.0, 0.0, 10.0, 5.0),
        Vec4::new(8_000.0, 0.0, -4_000.0, 3.0),
        Vec4::new(8_000.0, 0.0, -4_020.0, 5.0),
    ];
    app.world_mut()
        .resource_mut::<TerrainScene>()
        .paint
        .look
        .mouths = mouths;
    app.update();
    let areas = [vec![cut], holes::mouth_areas(&mouths)].concat();
    assert_eq!(areas.len(), 3);
    assert!(open(&mut app, &areas) > 1);
    app.world_mut().resource_mut::<TerrainRailCuts>().clear();
    app.world_mut()
        .resource_mut::<TerrainScene>()
        .paint
        .look
        .mouths = default();
    app.update();
    assert_eq!(open(&mut app, &[]), 0);
}

#[test]
fn patch_pool_reuses_entities() {
    let grid = grid();
    let mut app = pool_app();
    enter(&mut app, &grid);
    app.update();
    let settings = LodSettings::region();
    let mut seen = patch_entities(&mut app);
    assert!(!seen.is_empty());
    // Fly a path: low over the centre, out to a corner, up to the ceiling and back down.
    let path: Vec<Vec3> = (0..=60)
        .map(|k| {
            let t = k as f32 / 60.0;
            let alt = 150.0 + 59_850.0 * (std::f32::consts::PI * t).sin();
            Vec3::new(140_000.0 * t, alt, -140_000.0 * t * (1.0 - t) * 4.0)
        })
        .collect();
    let mut largest = 0;
    for at in path {
        set_camera(&mut app, at);
        app.update();
        let now = patch_entities(&mut app);
        assert!(now.len() <= MAX_TERRAIN_PATCHES, "{} at {at}", now.len());
        assert!(
            now.is_superset(&seen),
            "a patch entity was despawned at {at}"
        );
        assert_eq!(now.len() % PATCH_POOL_CHUNK, 0);
        // The terrain selects by the camera's height above the ground under it.
        let ground = timefly_core::terrain::blended_height_m(&grid, at.x.into(), at.z.into());
        let selected = select_patches(at.as_dvec3(), ground.into(), &settings).len();
        let want: BTreeSet<u32> = (0..selected as u32).collect();
        assert_eq!(shown_slots(&mut app), want, "at {at}");
        largest = largest.max(now.len());
        seen = now;
    }
    // Slots and tags agree and are unique.
    let world = app.world_mut();
    let tags: BTreeSet<(u32, u32)> = world
        .query::<(&TerrainPatch, &MeshTag)>()
        .iter(world)
        .map(|(p, t)| (p.slot, t.value))
        .collect();
    assert_eq!(tags.len(), seen.len());
    assert!(tags.iter().all(|(s, t)| s == t));
    assert_eq!(largest, seen.len());

    // The buffer holds this frame's camera and patches.
    let scene = app.world().resource::<TerrainScene>();
    let buffer = app
        .world()
        .resource::<Assets<ShaderBuffer>>()
        .get(&scene.buffer)
        .unwrap();
    let bytes = buffer.cast_slice::<u8>().unwrap();
    let params: TerrainParams =
        bytemuck::pod_read_unaligned(&bytes[..material::TERRAIN_PARAMS_BYTES]);
    let last = Vec3::new(140_000.0, 150.0, 0.0);
    assert!(
        Vec3::from_slice(&params.camera).distance(last) < 1.0,
        "{params:?}"
    );
    // ...and the ground under the camera, the morph's vertical term (M4 Task 2).
    let ground = timefly_core::terrain::blended_height_m(&grid, 140_000.0, 0.0);
    assert!(ground > 150.0, "the path's last point is above the ground");
    assert_eq!(params.origin[2], ground, "{params:?}");
    assert_eq!(
        bytes.len(),
        material::TERRAIN_PARAMS_BYTES
            + (MAX_TERRAIN_PATCHES
                + super::clearings::CLEARING_SLOTS
                + super::marks::MARK_SLOTS
                + super::golf::GOLF_SLOTS)
                * material::PATCH_INSTANCE_BYTES
    );
}

#[test]
fn the_region_camera_takes_over_while_the_terrain_is_shown() {
    let grid = grid();
    let mut app = pool_app();
    app.update();
    assert_eq!(cameras(&mut app), (true, true, false, false));
    enter(&mut app, &grid);
    app.update();
    app.update();
    assert_eq!(cameras(&mut app), (false, false, true, true));
    // The region camera has no clusters (ruling R28; the pool app has no observer to add it).
    let world = app.world_mut();
    let region_camera = world.resource::<TerrainScene>().camera;
    assert!(matches!(
        world.get::<bevy::light::cluster::ClusterConfig>(region_camera),
        Some(bevy::light::cluster::ClusterConfig::None)
    ));
    // Hidden: the globe comes back and every patch hides.
    app.world_mut().resource_mut::<TerrainSettings>().visible = false;
    app.update();
    assert_eq!(cameras(&mut app), (true, true, false, false));
    assert!(shown_slots(&mut app).is_empty());
    app.world_mut().resource_mut::<TerrainSettings>().visible = true;
    app.update();
    assert_eq!(cameras(&mut app), (false, false, true, true));
}

/// Review Focus 5: leaving a region despawns the pool and the view and frees every texture,
/// buffer, mesh and material.
#[test]
fn leaving_frees_the_terrain() {
    let grid = grid();
    let mut app = pool_app();
    enter(&mut app, &grid);
    for _ in 0..3 {
        app.update();
    }
    assert!(!patch_entities(&mut app).is_empty());
    // Six field textures (heights, surfaces, ecology), the land use, two water textures, the
    // wet bank's stand-in for the water and the palette.
    assert_eq!(app.world().resource::<Assets<Image>>().len(), 11);
    // A replaced region (a snapshot change) swaps the eight field textures.
    let replaced = Arc::new((*grid).clone());
    enter(&mut app, &replaced);
    app.update();
    app.update();
    assert_eq!(app.world().resource::<Assets<Image>>().len(), 11);
    assert!(Arc::ptr_eq(
        &app.world().resource::<TerrainScene>().grid,
        &replaced
    ));

    app.world_mut().remove_resource::<ActiveRegion>();
    // Freeing cascades over a few frames: the entities' material handles, then the material,
    // then the textures it held.
    for _ in 0..4 {
        app.update();
    }
    assert!(app.world().get_resource::<TerrainScene>().is_none());
    assert!(patch_entities(&mut app).is_empty());
    assert_eq!(cameras(&mut app), (true, true, false, false));
    let world = app.world_mut();
    assert_eq!(world.query::<&TerrainSun>().iter(world).count(), 0);
    assert_eq!(world.resource::<Assets<Image>>().len(), 0);
    assert_eq!(world.resource::<Assets<ShaderBuffer>>().len(), 0);
    assert_eq!(world.resource::<Assets<Mesh>>().len(), 0);
    assert_eq!(world.resource::<Assets<TerrainMaterial>>().len(), 0);
    drop(grid);
    assert_eq!(
        Arc::strong_count(&replaced),
        1,
        "the scene still holds the grid"
    );
}

#[test]
fn every_region_look_keeps_the_dune_switch() {
    assert!(TerrainOptions::default().dunes);
    let grid = grid();
    let mut deep = (*grid).clone();
    deep.spec.snapshot = YearsBp(540.0e6);
    for g in [&*grid, &deep] {
        assert_eq!(look_for(g, TerrainOptions { dunes: false }).wind.w, 0.0);
        assert_eq!(look_for(g, TerrainOptions::default()).wind.w, 1.0);
    }
}

/// The paint lines no river of Iceland's with trees (`look.sky_horizon.w`), as the plants do not,
/// from its birch age on; elsewhere it does.
#[test]
fn only_icelands_rivers_have_bare_banks() {
    let mut g = (*grid()).clone();
    let mut bare = |lat, lon, age| {
        g.spec.center = timefly_core::geo::geo_to_render(latlon_to_geo(lat, lon));
        g.spec.snapshot = YearsBp(age);
        look_for(&g, TerrainOptions::default()).sky_horizon.w
    };
    assert_eq!(bare(65.65, -19.45, 0.0), 1.0);
    assert_eq!(bare(65.65, -19.45, 5.0e6), 0.0);
    assert_eq!(bare(57.0, -4.0, 0.0), 0.0);
}

#[test]
fn the_scene_takes_the_dune_switch_from_the_options() {
    let grid = grid();
    let mut app = pool_app();
    app.insert_resource(TerrainOptions { dunes: false });
    enter(&mut app, &grid);
    for _ in 0..3 {
        app.update();
    }
    let look = |app: &App| {
        let world = app.world();
        let scene = world.resource::<TerrainScene>();
        world
            .resource::<Assets<TerrainMaterial>>()
            .get(&scene.material)
            .unwrap()
            .extension
            .look
    };
    assert_eq!(look(&app).wind.w, 0.0);
    // A snapshot change rebuilds the look; the switch survives it.
    let mut deep = (*grid).clone();
    deep.spec.snapshot = YearsBp(540.0e6);
    enter(&mut app, &Arc::new(deep));
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(look(&app).wind.w, 0.0);
}

/// A field with water on every texel: a level above the ground on even columns (a lake or a
/// river), below it on odd ones (dry), and river texels whose four values differ everywhere.
fn wet_field(res: u32, size_m: f64) -> Field {
    use timefly_core::region::grid::encode_river;
    let mut f = field(res, size_m);
    for i in 0..(res * res) as usize {
        let (row, col) = (i as u32 / res, i as u32 % res);
        let h = f.elevation_m()[i];
        f.water_level_m_mut()[i] = if col % 2 == 0 {
            h + 3.25 + row as f32
        } else {
            h - 64.0
        };
        // Distinct values within f16's range and precision.
        let k = (i % 97) as f32;
        f.river_mut()[i] = encode_river(
            12.5 - 1.5 * k,
            0.25 + 0.125 * k,
            -0.75 + 0.0625 * k,
            -40.0 + 2.5 * k,
        );
    }
    f
}

/// A water texel's words as WGSL reads them: `[W, W − h]` from `bitcast<f32>` and
/// `[ribbon, offset, flow_x, flow_z]` from `unpack2x16float`.
fn decode_water_texel(data: &[u8], index: usize) -> ([f32; 2], [f32; 4]) {
    use timefly_core::region::grid::decode_river;
    let at = index * material::WATER_TEXEL_BYTES;
    let word = |k: usize| u32::from_le_bytes(data[at + 4 * k..at + 4 * k + 4].try_into().unwrap());
    let half = |w: u32| [(w & 0xFFFF) as u16, (w >> 16) as u16];
    let [ribbon, offset] = half(word(2));
    let [flow_x, flow_z] = half(word(3));
    let [ribbon, flow_x, flow_z, offset] = decode_river([ribbon, flow_x, flow_z, offset]);
    (
        [f32::from_bits(word(0)), f32::from_bits(word(1))],
        [ribbon, offset, flow_x, flow_z],
    )
}

#[test]
fn the_water_texture_holds_level_thickness_ribbon_and_flow() {
    use timefly_core::region::grid::decode_river;
    let f = wet_field(5, 1_000.0);
    let image = material::water_image(&f);
    assert_eq!(
        image.texture_descriptor.format,
        bevy::render::render_resource::TextureFormat::Rgba32Uint
    );
    assert_eq!(image.size(), UVec2::new(5, 5));
    assert_eq!(image.asset_usage, RenderAssetUsages::RENDER_WORLD);
    let data = image.data.as_ref().unwrap();
    assert_eq!(data.len(), 25 * material::WATER_TEXEL_BYTES);
    for i in 0..25 {
        let ([level, thickness], [ribbon, offset, flow_x, flow_z]) = decode_water_texel(data, i);
        let w = f.water_level_m()[i];
        let [want_ribbon, east, north, want_offset] = decode_river(f.river()[i]);
        assert_eq!(level.to_bits(), w.to_bits(), "texel {i}");
        assert_eq!(thickness, w - f.elevation_m()[i], "texel {i}");
        assert_eq!((ribbon, offset), (want_ribbon, want_offset), "texel {i}");
        // Region +z points south: flow_z is minus the north flow.
        assert_eq!((flow_x, flow_z), (east, -north), "texel {i}");
    }
    // Texel (col 3, row 2) is index 2 × 5 + 3, as in the height texture; it is dry.
    let ([level, thickness], _) = decode_water_texel(data, 13);
    assert_eq!(level, f.elevation_m()[13] - 64.0);
    assert_eq!(thickness, -64.0);
    // A lake texel stands above its ground.
    assert!(decode_water_texel(data, 12).0[1] > 0.0);
}

/// The texture carries everything `blended_water` reads: a reader that interpolates the decoded
/// texels as the shader will (the half-width `ribbon + |offset|` and the offset, then
/// `half-width − |offset|`) gets the core's sample, inside the inner field. The thickness is over
/// the texels' own ground: the shader lays the rivers' banks on it (`banked_water`).
#[test]
fn the_water_texture_rebuilds_blended_water() {
    use timefly_core::terrain::{BLEND_APRON_TEXELS, blended_water, lit_height_m};
    // An apron fine enough (9.4 km) that the blend toward it starts 112.5 km out.
    let mut grid = (*grid()).clone();
    grid.spec.apron_res = 257;
    grid.inner = wet_field(33, REGION_SIZE_M);
    grid.apron = wet_field(257, APRON_SIZE_M);
    let image = material::water_image(&grid.inner);
    let data = image.data.as_ref().unwrap();
    let f = &grid.inner;
    let e0 = f.size_m / 2.0 - BLEND_APRON_TEXELS * grid.apron.spacing_m();
    let mut checked = 0;
    for (x, z) in [
        (0.0, 0.0),
        (1_234.5, -6_789.0),
        (-50_000.3, 20_000.7),
        (e0 - 1.0, -e0 + 1.0),
        (4_687.5, 9_375.0),
    ] {
        let (u, v) = (
            (x + f.size_m / 2.0) / f.spacing_m(),
            (z + f.size_m / 2.0) / f.spacing_m(),
        );
        let (c0, r0) = (u.floor(), v.floor());
        let (fu, fv) = ((u - c0) as f32, (v - r0) as f32);
        let texel = |r: f64, c: f64| decode_water_texel(data, (r as usize) * 33 + c as usize);
        let lerp2 = |q: &dyn Fn(([f32; 2], [f32; 4])) -> f32| {
            let top = q(texel(r0, c0)) + (q(texel(r0, c0 + 1.0)) - q(texel(r0, c0))) * fu;
            let bottom = q(texel(r0 + 1.0, c0))
                + (q(texel(r0 + 1.0, c0 + 1.0)) - q(texel(r0 + 1.0, c0))) * fu;
            top + (bottom - top) * fv
        };
        let level = lerp2(&|t| t.0[0]);
        let thickness = lerp2(&|t| t.0[1]);
        let hw = lerp2(&|t| t.1[0] + t.1[1].abs());
        let offset = lerp2(&|t| t.1[1]);
        let flow = [lerp2(&|t| t.1[2]), lerp2(&|t| t.1[3])];
        let want = blended_water(&grid, x, z);
        assert_eq!(level, want.level_m, "({x}, {z})");
        let bare = want.level_m - lit_height_m(&grid, x, z);
        assert!(
            (thickness - bare).abs() <= 1e-3,
            "({x}, {z}): {thickness} vs {bare} of {want:?}"
        );
        assert_eq!(hw - offset.abs(), want.ribbon_m, "({x}, {z})");
        assert_eq!(flow, [want.flow[0], -want.flow[1]], "({x}, {z})");
        checked += 1;
    }
    assert_eq!(checked, 5);
}

/// What one upload costs: the nine field textures' bytes, as `field_texture_bytes` reports them
/// (and the scene logs at `debug`). At the standard resolutions that is 28 B a texel over
/// 1,025² + 513² texels, 35.1 MiB, of which the water is 20.0 MiB and the ecology (M4 Task 3)
/// 5.0 MiB (M3: 10.0 MiB in all), plus the heights' river-floor mips: 436,906 texels, 1.7 MiB,
/// and the land use (M5 Task 9), both fields side by side: 1,538 share columns plus 385 packed
/// deposit columns plus 769 packed forest columns (kind and cover, two texels to one). The inner
/// heights carry what the rivers' banks need (`BankTap`), 12 B more a texel and mip texel: 16 MiB.
#[test]
fn the_field_textures_cost_28_bytes_a_texel() {
    use timefly_core::region::{APRON_RES, REGION_RES};
    let grid = grid();
    let mut images = Assets::<Image>::default();
    let fields = upload_fields(&grid, &mut images);
    let uploaded: usize = [
        &fields.inner_height,
        &fields.apron_height,
        &fields.inner_surface,
        &fields.apron_surface,
        &fields.inner_ecology,
        &fields.apron_ecology,
        &fields.landuse,
        &fields.inner_water,
        &fields.apron_water,
    ]
    .iter()
    .map(|h| images.get(*h).unwrap().data.as_ref().unwrap().len())
    .sum();
    assert_eq!(uploaded, field_texture_bytes(&grid));
    // River-floor mips: 16² + 8² + 4² + 2² + 1 for 33 texels, 8² + 4² + 2² + 1 for 17.
    assert_eq!(
        uploaded,
        (33 * 33 + 17 * 17) * 28
            + (341 + 85) * 4
            + 341 * material::WATER_TEXEL_BYTES
            + (33 * 33 + 341) * (material::BANKED_HEIGHT_TEXEL_BYTES - 4)
            + (33 + 17 + 13 + 25) * 33 * 4
    );
    assert_eq!(
        ((REGION_RES + APRON_RES + 385 + 769) * REGION_RES * 4) as usize,
        11_037_200
    );
    let texels = (REGION_RES as usize).pow(2) + (APRON_RES as usize).pow(2);
    assert_eq!(texels, 1_313_794);
    assert_eq!(texels * material::WATER_TEXEL_BYTES, 21_020_704);
    assert_eq!(texels * 28, 36_786_232);
    let floors = |res: u32| {
        (1..=res.ilog2())
            .map(|j| ((res >> j) as usize).pow(2))
            .sum::<usize>()
    };
    assert_eq!(floors(REGION_RES) + floors(APRON_RES), 349_525 + 87_381);
}

/// The ecology textures (M4 Task 3) carry the grid's ecology bytes and bind at 107 and 108 for
/// the main pass and the prepass (one bind group serves both), on entry and after a replace.
#[test]
fn the_ecology_textures_bind_for_terrain_and_prepass() {
    let decl = |name: &str, binding: u32| {
        format!(
            "@group(constants::MATERIAL_BIND_GROUP) @binding({binding}) var {name}: texture_2d<f32>;"
        )
    };
    for (shader, src) in [
        (
            "terrain.wesl",
            include_str!("../../../timefly/assets/shaders/terrain.wesl"),
        ),
        (
            "ground.wesl",
            include_str!("../../../timefly/assets/shaders/ground.wesl"),
        ),
        (
            "terrain_prepass.wesl",
            include_str!("../../../timefly/assets/shaders/terrain_prepass.wesl"),
        ),
    ] {
        for (name, binding) in [("inner_ecology", 107), ("apron_ecology", 108)] {
            assert!(src.contains(&decl(name, binding)), "{shader}: {name}");
        }
    }
    let marked = |lift: f32| {
        let mut g = wet_grid(lift);
        for f in [&mut g.inner, &mut g.apron] {
            for (i, e) in f.ecology_mut().iter_mut().enumerate() {
                *e = [(i % 251) as u8, 3, (i % 7) as u8, lift as u8];
            }
        }
        g
    };
    let mut app = pool_app();
    let check = |app: &App, grid: &RegionGrid| {
        let world = app.world();
        let s = world.resource::<TerrainScene>();
        let m = world
            .resource::<Assets<TerrainMaterial>>()
            .get(&s.material)
            .unwrap();
        assert_eq!(m.extension.inner_ecology, s.inner_ecology);
        assert_eq!(m.extension.apron_ecology, s.apron_ecology);
        let images = world.resource::<Assets<Image>>();
        for (handle, field) in [
            (&s.inner_ecology, &grid.inner),
            (&s.apron_ecology, &grid.apron),
        ] {
            let image = images.get(handle).unwrap();
            let format = bevy::render::render_resource::TextureFormat::Rgba8Unorm;
            assert_eq!(image.texture_descriptor.format, format);
            let want: Vec<u8> = field.ecology().iter().flatten().copied().collect();
            assert_eq!(image.data.as_deref(), Some(&want[..]));
        }
    };
    enter_owned(&mut app, marked(10.0));
    for _ in 0..3 {
        app.update();
    }
    check(&app, &marked(10.0));
    enter_owned(&mut app, marked(200.0));
    for _ in 0..5 {
        app.update();
    }
    check(&app, &marked(200.0));
}

/// Water-fit Task 5: the water is drawn only within a river's own width, and the ground beside
/// it is painted as wet bank: darker and glossier, by the distance from the water's edge read
/// from the river's ribbon exactly as the water rebuilds it (`inner_field_water` over the inner water,
/// binding 113), faded on steep ground and under snow. Never from the coarse vertices' river
/// floors (`river_drop`): they lower every quad a river crosses, and from a few km up the wet
/// bank followed those quads in stair-stepped dark bands (bench shots of 2026-12-04). The paint
/// itself still reads the ground's own height, so the bank keeps the colours of the land around
/// it.
#[test]
fn the_bank_beside_a_river_is_painted_wet_along_its_ribbon() {
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    for line in [
        "@group(constants::MATERIAL_BIND_GROUP) @binding(113) var inner_water: texture_2d<u32>;",
        "const WET_BANK_REACH_M = vec2<f32>(1.5, 6.0);",
        "if inner > 0.0 && textureDimensions(inner_water).x == u32(params.inner.z) {",
        "out.water = inner_field_water(inner_water, params, field_spot(params.inner, origin, render_xz));",
        "let ribbon = w.z - abs(w.w);",
        // A stream's bank is as much narrower as the stream (2026-12-16, the Morocco render).
        "let share = clamp(w.z / WET_BANK_FULL_HALF_WIDTH_M, WET_BANK_MIN_SHARE, 1.0);",
        "let reach = mix(WET_BANK_REACH_M * share, CANAL_BANK_REACH_M, canal_share);",
        "let bank = 1.0 - smoothstep(reach.x, reach.y, -ribbon);",
        "let wet_bank = wet_bank_at(river)",
        "* (1.0 - smoothstep(WET_BANK_SLOPE.x, WET_BANK_SLOPE.y, slope)) * (1.0 - painted.snow);",
        "albedo *= 1.0 - WET_BANK_DARKEN * wet_bank;",
        "roughness = mix(roughness, WET_BANK_ROUGHNESS, wet_bank);",
        // The ground's own height, not a vertex's with the river floors' lowering.
        "let heights = ground_heights(params, xz);",
        "let height = heights.height;",
    ] {
        assert!(src.contains(line), "terrain.wesl lacks {line:?}");
    }
    let fragment = &src[src.find("fn fragment(").unwrap()..];
    assert!(
        !fragment.contains("smoothstep(WET_BANK_DROP_M"),
        "the wet bank must not follow the coarse river floors"
    );
    let water = include_str!("../../../timefly/assets/shaders/water.wesl");
    assert!(water.contains("w.ribbon + 0.5 * bank_pixel_m < 0.0"));
    // A canal's tap is known by its speed (2026-12-08: the river's 250 m wet bank laid a dark
    // band along the Grand Canal): a band round `CANAL_FLOW_MPS` that no river's speed reaches.
    let cdlod = include_str!("../../../timefly/assets/shaders/terrain_cdlod.wesl");
    let band = cdlod
        .lines()
        .find_map(|l| l.strip_prefix("const CANAL_TAP_SPEED_MPS: vec2<f32> = vec2<f32>("))
        .and_then(|l| l.strip_suffix(");"))
        .expect("terrain_cdlod.wesl's CANAL_TAP_SPEED_MPS");
    let [lo, hi] = [0, 1].map(|k| band.split(", ").nth(k).unwrap().parse::<f64>().unwrap());
    let canal = timefly_core::landmarks::canals::CANAL_FLOW_MPS;
    assert!(lo < canal && canal < hi, "{lo}..{hi} misses {canal}");
    assert!(hi < timefly_core::hydrology::params::LOWLAND_SPEED_MS[0]);
    // The stand-in is smaller than any field, so the shader paints no wet bank with it.
    let image = material::no_water_image();
    assert_eq!((image.width(), image.height()), (1, 1));
    let words: &[u32] = bytemuck::cast_slice(image.data.as_deref().unwrap());
    assert_eq!(
        words[2] & 0xFFFF,
        u32::from(timefly_core::region::grid::RIVER_NONE[0])
    );
}

/// The land use (M5 Task 9) binds at 112 for the fragment only, both fields side by side: the
/// inner field's bytes from column 0, the apron's from column `inner.res`, on entry and after a
/// replace.
#[test]
fn the_landuse_texture_packs_both_fields_and_binds() {
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    assert!(src.contains(
        "@group(constants::MATERIAL_BIND_GROUP) @binding(112) var landuse: texture_2d<f32>;"
    ));
    let marked = |lift: f32| {
        let mut g = wet_grid(lift);
        for (k, f) in [&mut g.inner, &mut g.apron].into_iter().enumerate() {
            for (i, e) in f.landuse_mut().iter_mut().enumerate() {
                *e = [(i % 251) as u8, k as u8, (i % 7) as u8, lift as u8];
            }
            for (i, e) in f.forest_mut().iter_mut().enumerate() {
                *e = [lift as u8, (i % 13) as u8, k as u8, 2 | (i % 2) as u8];
            }
        }
        g
    };
    let check = |app: &App, grid: &RegionGrid| {
        let world = app.world();
        let s = world.resource::<TerrainScene>();
        assert_eq!(s.paint.landuse, s.landuse);
        let image = world.resource::<Assets<Image>>().get(&s.landuse).unwrap();
        let (ri, ra) = (grid.inner.res(), grid.apron.res());
        let shares = ri + ra;
        let forest0 = shares + shares.div_ceil(4);
        let width = forest0 + shares.div_ceil(2);
        assert_eq!((image.width(), image.height()), (width, ri.max(ra)));
        let data = image.data.as_deref().unwrap();
        let texel = |x: u32, y: u32| {
            let at = ((y * width + x) * 4) as usize;
            [data[at], data[at + 1], data[at + 2], data[at + 3]]
        };
        for (field, x0) in [(&grid.inner, 0), (&grid.apron, ri)] {
            let res = field.res();
            for (y, x) in [(0, 0), (res - 1, res - 1), (res / 2, 3)] {
                let i = (y * res + x) as usize;
                assert_eq!(texel(x0 + x, y), field.landuse()[i]);
                let byte = x0 + x;
                assert_eq!(
                    texel(shares + byte / 4, y)[(byte % 4) as usize],
                    field.volcanic()[i].0
                );
                let pair = (2 * (byte % 2)) as usize;
                let forest = texel(forest0 + byte / 2, y);
                assert_eq!(
                    [forest[pair], forest[pair + 1]],
                    [
                        material::forest_kind_byte(field.forest()[i]),
                        material::forest_cover_byte(field.forest()[i])
                    ]
                );
            }
        }
        // Below the apron's rows, its columns are zero.
        assert_eq!(texel(ri, ra), [0; 4]);
    };
    let mut app = pool_app();
    enter_owned(&mut app, marked(10.0));
    for _ in 0..3 {
        app.update();
    }
    check(&app, &marked(10.0));
    enter_owned(&mut app, marked(200.0));
    for _ in 0..5 {
        app.update();
    }
    check(&app, &marked(200.0));
}

/// A grid for the swap tests: [`wet_field`]s raised by `lift_m`, so two of them tell apart.
fn wet_grid(lift_m: f32) -> RegionGrid {
    let mut grid = (*grid()).clone();
    grid.inner = wet_field(33, REGION_SIZE_M);
    grid.apron = wet_field(17, APRON_SIZE_M);
    for f in [&mut grid.inner, &mut grid.apron] {
        f.elevation_m_mut().iter_mut().for_each(|h| *h += lift_m);
        f.water_level_m_mut().iter_mut().for_each(|w| *w += lift_m);
    }
    grid
}

/// Enters `grid` as the region job does: the region holds the only reference.
fn enter_owned(app: &mut App, grid: RegionGrid) {
    let frame = RegionFrame {
        center: grid.spec.center,
    };
    app.insert_resource(ActiveRegion {
        grid: Arc::new(grid),
        frame,
    });
}

/// The first texel of an `R32Float` or an `Rgba32Uint` image, as f32 (the height, the level).
fn first_f32(app: &App, id: AssetId<Image>) -> f32 {
    let image = app.world().resource::<Assets<Image>>().get(id).unwrap();
    f32::from_le_bytes(image.data.as_ref().unwrap()[..4].try_into().unwrap())
}

/// The hop's memory (follow-up): once the fields are on the GPU, the active grid lets its river
/// texels go (8 B a texel, 10 MiB at full size). The flight floor keeps the packed footprint.
#[test]
fn the_active_grid_frees_its_rivers_once_uploaded() {
    for replaced in [false, true] {
        let mut app = pool_app();
        if replaced {
            enter_owned(&mut app, wet_grid(0.0));
            for _ in 0..3 {
                app.update();
            }
        }
        let grid = wet_grid(500.0);
        let (full, river) = (grid.bytes(), grid.inner.river().to_vec());
        let wet_texels: usize = [&grid.inner, &grid.apron]
            .iter()
            .map(|f| (0..f.river().len()).filter(|&i| f.is_river(i)).count())
            .sum();
        // Each occupied texel keeps its geometry, each mask word its rank.
        let freed = (33 * 33 + 17 * 17) * 8
            - 4 * wet_texels
            - 12 * ((33 * 33usize).div_ceil(64) + (17 * 17usize).div_ceil(64));
        enter_owned(&mut app, grid);
        for _ in 0..3 {
            app.update();
        }
        let world = app.world();
        let region = world.resource::<ActiveRegion>();
        let scene = world.resource::<TerrainScene>();
        assert!(
            Arc::ptr_eq(&region.grid, &scene.grid),
            "replaced {replaced}"
        );
        assert!(region.grid.inner.river().is_empty() && region.grid.apron.river().is_empty());
        assert_eq!(full - region.grid.bytes(), freed, "replaced {replaced}");
        // The water texture still carries them.
        let image = world
            .resource::<Assets<Image>>()
            .get(&scene.inner_water)
            .unwrap();
        let data = image.data.as_ref().unwrap();
        for i in [0, 17, 500, 1088] {
            let [ribbon, east, north, offset] = timefly_core::region::grid::decode_river(river[i]);
            let (_, [r, o, x, z]) = decode_water_texel(data, i);
            assert_eq!([r, o, x, z], [ribbon, offset, east, -north], "texel {i}");
        }
    }
}

/// The hop's memory (third and fourth stages, the owner's rulings of 2026-11-25): a replace
/// spreads its uploads over four frames. The swap frame removes the old water (the render world
/// frees it a frame later); the next makes the new water, when the old is gone; the third
/// uploads nothing, so the water's staging drains; the fourth replaces the heights, surface
/// codes and ecology. Navigation keeps the cloud opaque for the frames that end incomplete (`holds_cloud`):
/// the swap frame and [`REPLACE_EXTRA_HELD_FRAMES`] more.
#[test]
fn a_replace_frees_the_old_water_before_making_the_new() {
    use crate::water::{RegionWater, WaterMaterial, add_water_systems};
    assert_eq!(
        REPLACE_EXTRA_HELD_FRAMES, 2,
        "the owner's rulings: two more frames in cloud"
    );
    let mut app = pool_app();
    app.init_asset::<crate::sky::SkyMaterial>()
        .init_asset::<WaterMaterial>();
    crate::sky::add_sky_systems(&mut app);
    add_water_systems(&mut app);
    enter_owned(&mut app, wet_grid(0.0));
    for _ in 0..3 {
        app.update();
    }
    let old = {
        let s = app.world().resource::<TerrainScene>();
        assert_eq!(
            (s.steps_remaining(), s.fields_pending(), s.holds_cloud()),
            (0, false, false)
        );
        [
            s.inner_height.id(),
            s.apron_height.id(),
            s.inner_surface.id(),
            s.apron_surface.id(),
            s.inner_ecology.id(),
            s.apron_ecology.id(),
            s.inner_water.id(),
            s.apron_water.id(),
        ]
    };
    let (old_h, new_h, new_w) = (
        first_f32(&app, old[0]),
        wet_grid(500.0).inner.elevation_m()[0],
        wet_grid(500.0).inner.water_level_m()[0],
    );
    enter_owned(&mut app, wet_grid(500.0));
    // The swap frame: the old water is gone and the new one not made yet; the old heights.
    app.update();
    {
        let s = app.world().resource::<TerrainScene>();
        assert_eq!(
            (s.steps_remaining(), s.fields_pending(), s.holds_cloud()),
            (3, true, true)
        );
        let images = app.world().resource::<Assets<Image>>();
        assert!(images.get(&s.inner_water).is_none() && images.get(&s.apron_water).is_none());
        assert!(
            images.get(old[6]).is_none() && images.get(old[7]).is_none(),
            "old water kept"
        );
        assert_eq!(s.inner_height.id(), old[0]);
        assert_eq!(first_f32(&app, s.inner_height.id()), old_h);
        assert!(Arc::ptr_eq(
            &s.grid,
            &app.world().resource::<ActiveRegion>().grid
        ));
        assert!(
            s.grid.inner.river().is_empty(),
            "the rivers freed on the swap frame"
        );
        assert_eq!(images.len(), 9, "no water set at all (the stand-in aside)");
        // The terrain's wet bank reads the stand-in, never the freed water.
        assert_eq!(s.paint.inner_water, s.no_water);
        assert!(images.get(&s.no_water).is_some());
    }
    // The next frame: the new water, still the old heights; then a frame that uploads nothing.
    for (k, left) in [(1, 2), (2, 1)] {
        app.update();
        let s = app.world().resource::<TerrainScene>();
        assert_eq!(
            (s.steps_remaining(), s.fields_pending(), s.holds_cloud()),
            (left, true, left > 1),
            "swap + {k}"
        );
        assert_eq!(first_f32(&app, s.inner_water.id()), new_w);
        assert_eq!(first_f32(&app, s.inner_height.id()), old_h);
        assert_eq!(s.inner_height.id(), old[0], "swap + {k}: heights untouched");
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 11);
        assert_eq!(
            s.paint.inner_water, s.no_water,
            "swap + {k}: the old heights' stand-in"
        );
    }
    // The fourth (or once the background height pack finishes): the new heights, surfaces and
    // ecology; the old ones go.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        app.update();
        if !app.world().resource::<TerrainScene>().fields_pending() {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the staged replace never finished"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let world = app.world();
    let s = world.resource::<TerrainScene>();
    assert_eq!(
        (s.steps_remaining(), s.fields_pending(), s.holds_cloud()),
        (0, false, false)
    );
    assert_eq!(first_f32(&app, s.inner_height.id()), new_h);
    let m = world
        .resource::<Assets<TerrainMaterial>>()
        .get(&s.material)
        .unwrap();
    assert_eq!(m.extension.inner_height, s.inner_height);
    assert_eq!(s.paint.inner_height, s.inner_height);
    assert_eq!(s.paint.apron_surface, s.apron_surface);
    assert_eq!(m.extension.inner_ecology, s.inner_ecology);
    assert_eq!(m.extension.apron_ecology, s.apron_ecology);
    assert_eq!(
        s.paint.inner_water, s.inner_water,
        "the wet bank reads the new water"
    );
    assert_eq!(s.height_range_m, height_range_m(&s.grid));
    // The water binds the new water (it reads no heights).
    let water = world.resource::<RegionWater>();
    let wm = world
        .resource::<Assets<WaterMaterial>>()
        .get(&water.drawn.as_ref().unwrap().material)
        .unwrap();
    assert_eq!(wm.extension.inner_water, s.inner_water);
    assert_eq!(wm.extension.apron_water, s.apron_water);
    let images = world.resource::<Assets<Image>>();
    assert!(
        old[..6].iter().all(|&id| images.get(id).is_none()),
        "old fields kept"
    );
    assert_eq!(images.len(), 11);
}

/// The swap frame binds no water (Task 7's stages), so the water draws nothing until the new
/// water is made (Task 8). Its material must go entirely, not be rebound: a material whose bind
/// group can't be built keeps its old one in the render world (`RetryNextUpdate`), holding the
/// old water's texture views, until the material asset is unused. So on the swap frame the water
/// entity is despawned, its patches with it, and the material removed with every handle to it;
/// the frame after, a new material binds the new water. The patches draw the terrain's mesh.
#[test]
fn the_sea_draws_nothing_while_its_water_is_missing() {
    use crate::water::{RegionWater, WaterMaterial, add_water_systems};
    let mut app = pool_app();
    app.init_asset::<crate::sky::SkyMaterial>()
        .init_asset::<WaterMaterial>();
    crate::sky::add_sky_systems(&mut app);
    add_water_systems(&mut app);
    enter_owned(&mut app, wet_grid(0.0));
    for _ in 0..3 {
        app.update();
    }
    // The drawn water: its patches' (entity, material, mesh) and how many, its entity, material
    // id, the material's water textures, and the terrain's mesh.
    let sea = |app: &mut App| {
        let world = app.world_mut();
        let patches: Vec<_> = world
            .query::<(&ChildOf, &MeshMaterial3d<WaterMaterial>, &Mesh3d)>()
            .iter(world)
            .map(|(e, m, mesh)| (e.parent(), m.0.id(), mesh.0.id()))
            .collect();
        let drawn = (
            patches.iter().copied().collect::<BTreeSet<_>>(),
            patches.len(),
        );
        let materials = world.resource::<Assets<WaterMaterial>>();
        let water = world.resource::<RegionWater>();
        let bound = water.drawn.as_ref().map(|d| {
            let m = materials.get(&d.material).unwrap();
            let shoals = materials.get(&d.shoals).unwrap();
            assert_eq!(shoals.extension.inner_water, m.extension.inner_water);
            assert_eq!(shoals.extension.apron_water, m.extension.apron_water);
            (
                d.entity,
                d.materials().map(Handle::id),
                m.extension.inner_water.id(),
                m.extension.apron_water.id(),
            )
        });
        let mesh = world.resource::<TerrainScene>().mesh.id();
        (drawn, materials.len(), bound, mesh)
    };
    let scene_water = |app: &App| {
        let s = app.world().resource::<TerrainScene>();
        (s.inner_water.id(), s.apron_water.id())
    };
    let old = scene_water(&app);
    let (drawn, count, bound, mesh) = sea(&mut app);
    let (entity, old_material, inner, apron) = bound.expect("the water drawn");
    assert_eq!(
        drawn.0,
        BTreeSet::from(old_material.map(|m| (entity, m, mesh)))
    );
    assert!(drawn.1 > 0);
    assert_eq!((count, inner, apron), (2, old.0, old.1));
    enter_owned(&mut app, wet_grid(500.0));
    // The swap frame: no water entity, no material asset, no handle to the old one.
    app.update();
    let (drawn, count, bound, kept_mesh) = sea(&mut app);
    assert_eq!(
        drawn.1, 0,
        "the water is drawn on the swap frame: {drawn:?}"
    );
    assert_eq!(count, 0, "the old water's material is still an asset");
    assert!(bound.is_none());
    assert_eq!(kept_mesh, mesh, "the terrain's mesh is rebuilt");
    assert!(app.world().get_entity(entity).is_err());
    // The next frame: a new material over the new water.
    app.update();
    let new = scene_water(&app);
    assert_ne!(new, old);
    let (drawn, count, bound, _) = sea(&mut app);
    let (entity, material, inner, apron) = bound.expect("the new water drawn");
    assert_ne!(material, old_material);
    assert_eq!(drawn.0, BTreeSet::from(material.map(|m| (entity, m, mesh))));
    assert!(drawn.1 > 0);
    assert_eq!((count, inner, apron), (2, new.0, new.1));
    // And it stays bound, the same material, through the heights' frames.
    for _ in 0..3 {
        app.update();
        let (_, count, again, _) = sea(&mut app);
        assert_eq!((count, again), (2, Some((entity, material, new.0, new.1))));
    }
}

/// The owner's bouncing rivers (2026-12-01): the water rides the terrain's patches, so its
/// vertices are the terrain's, anchored to the world. One water patch per pool slot draws that
/// slot (its `MeshTag`) with the terrain's grid mesh, shown and hidden with the terrain's patch,
/// its bounds the terrain patch's raised to hold the sea's surface. They are children of the
/// drawn water's entity, so a swap that despawns it takes them all.
#[test]
fn the_water_draws_on_every_terrain_patch() {
    use crate::water::{RegionWater, WATER_TOP_M, WaterMaterial, WaterPatch, add_water_systems};
    use bevy::mesh::MeshTag;
    use std::collections::BTreeMap;
    let mut app = pool_app();
    app.init_asset::<WaterMaterial>();
    add_water_systems(&mut app);
    // A sea floor 3 km down: the terrain's bounds stop under the sea's surface.
    enter_owned(&mut app, wet_grid(-3_000.0));
    app.update();
    set_camera(&mut app, Vec3::new(0.0, 20_000.0, 0.0));
    for _ in 0..3 {
        app.update();
    }
    let check = |app: &mut App| -> (usize, usize) {
        let world = app.world_mut();
        let grid_mesh = world.resource::<TerrainScene>().mesh.id();
        let terrain: BTreeMap<u32, (Visibility, Aabb)> = world
            .query::<(&TerrainPatch, &Visibility, &Aabb)>()
            .iter(world)
            .map(|(p, v, a)| (p.slot, (*v, *a)))
            .collect();
        let drawn = world
            .resource::<RegionWater>()
            .drawn
            .as_ref()
            .expect("drawn");
        let (parent, materials) = (drawn.entity, drawn.materials().map(Handle::id));
        let mut water: BTreeMap<(u32, bool), (Visibility, Aabb)> = BTreeMap::new();
        for (patch, tag, v, a, mesh, m, child_of) in world
            .query::<(
                &WaterPatch,
                &MeshTag,
                &Visibility,
                &Aabb,
                &Mesh3d,
                &MeshMaterial3d<WaterMaterial>,
                &ChildOf,
            )>()
            .iter(world)
        {
            let slot = patch.slot;
            let (tv, ta) = terrain[&slot];
            assert_eq!(tag.value, slot);
            assert_eq!(
                mesh.0.id(),
                grid_mesh,
                "slot {slot}: not the terrain's mesh"
            );
            let material = materials[usize::from(patch.shoals)];
            assert_eq!((m.0.id(), child_of.parent()), (material, parent));
            assert_eq!(*v, tv, "slot {slot}");
            let (lo, hi) = (Vec3::from(a.min()), Vec3::from(a.max()));
            assert!(lo.cmple(ta.min().into()).all() && hi.cmpge(ta.max().into()).all());
            assert_eq!(hi.y, (ta.max().y).max(WATER_TOP_M), "slot {slot}");
            let key = (slot, patch.shoals);
            assert!(water.insert(key, (*v, *a)).is_none(), "slot {slot} twice");
        }
        // Each slot's solid water, and its see-through shallows.
        assert_eq!(water.len(), 2 * terrain.len());
        let shown = water
            .values()
            .filter(|(v, _)| *v != Visibility::Hidden)
            .count();
        (water.len(), shown)
    };
    let (high, shown_high) = check(&mut app);
    assert!(shown_high > 0);
    // Down low the selection grows the pool; the water follows the new slots.
    set_camera(&mut app, Vec3::new(0.0, 50.0, 0.0));
    app.update();
    let (low, shown_low) = check(&mut app);
    assert!(low > high && shown_low > shown_high, "{low} {high}");
    // Hidden with the terrain.
    app.world_mut().resource_mut::<TerrainSettings>().visible = false;
    app.update();
    assert_eq!(check(&mut app).1, 0);
}

/// Dry patches hide both water passes; deep-ocean patches hide the blended shoals pass.
#[test]
fn dry_and_deep_water_patches_are_culled() {
    use crate::water::{RegionWater, WaterMaterial, WaterPatch, add_water_systems};
    let run = |elev: f32, water_level: f32| -> (usize, usize) {
        let mut app = pool_app();
        app.init_asset::<WaterMaterial>();
        add_water_systems(&mut app);
        let mut g = (*grid()).clone();
        for f in [&mut g.inner, &mut g.apron] {
            f.elevation_m_mut().fill(elev);
            f.water_level_m_mut().fill(water_level);
            f.river_mut().fill(timefly_core::region::grid::RIVER_NONE);
        }
        enter_owned(&mut app, g);
        app.update();
        set_camera(&mut app, Vec3::new(0.0, 20_000.0, 0.0));
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        assert!(world.resource::<RegionWater>().drawn.is_some());
        let (mut solid, mut shoals) = (0usize, 0usize);
        for (patch, v) in world.query::<(&WaterPatch, &Visibility)>().iter(world) {
            if *v != Visibility::Hidden {
                if patch.shoals {
                    shoals += 1;
                } else {
                    solid += 1;
                }
            }
        }
        (solid, shoals)
    };
    assert_eq!(run(200.0, 200.0 - 64.0), (0, 0), "dry land draws no water");
    let (deep_solid, deep_shoals) = run(-3_000.0, 0.0);
    assert!(
        deep_solid > 0 && deep_shoals == 0,
        "deep ocean skips shoals: {deep_solid} {deep_shoals}"
    );
    let (shallow_solid, shallow_shoals) = run(-0.2, 0.0);
    assert!(
        shallow_solid > 0 && shallow_shoals > 0,
        "shallow water draws both: {shallow_solid} {shallow_shoals}"
    );
}

/// A region all river, 6 m to its bank and 1 m deep, flowing at `mps`.
fn river_grid(mps: f32) -> RegionGrid {
    let mut grid = wet_grid(0.0);
    for f in [&mut grid.inner, &mut grid.apron] {
        let level: Vec<f32> = f.elevation_m().iter().map(|h| h + 1.0).collect();
        f.water_level_m_mut().copy_from_slice(&level);
        f.river_mut()
            .fill(timefly_core::region::grid::encode_river(6.0, mps, 0.0, 0.0));
    }
    grid
}

/// An app in a region of brisk river, and its level at the middle (m).
fn river_app() -> (App, f32) {
    let mut app = pool_app();
    app.init_asset::<crate::water::WaterMaterial>();
    crate::water::add_water_systems(&mut app);
    enter_owned(&mut app, river_grid(1.6));
    for _ in 0..3 {
        app.update();
    }
    let grid = &app.world().resource::<TerrainScene>().grid;
    let level = timefly_core::terrain::blended_water(grid, 0.0, 0.0).level_m;
    (app, level)
}

/// How many parts of the moving water there are and what size the water's look says they are.
fn stream_stage(app: &mut App) -> (usize, Vec2) {
    use crate::water::{RegionWater, WaterMaterial, stream::StreamPart};
    let world = app.world_mut();
    let drawn = world.resource::<RegionWater>().drawn.as_ref().unwrap();
    let (entity, materials) = (drawn.entity, drawn.materials().map(Clone::clone));
    let parts = world
        .query_filtered::<(&ChildOf, &MeshMaterial3d<WaterMaterial>), With<StreamPart>>()
        .iter(world)
        .inspect(|(parent, m)| assert!(parent.parent() == entity && materials.contains(&m.0)))
        .count();
    let look = world.resource::<Assets<WaterMaterial>>();
    let [wind, shoals] = materials.map(|m| look.get(&m).unwrap().extension.look.wind);
    assert_eq!(wind, shoals);
    (parts, Vec2::new(wind.z, wind.w))
}

/// Beside a lively river the moving grid (its solid water and its see-through shallows) and the
/// splashes hang under the drawn water's entity, drawn by its materials, which know their size from the frame they appear. Away from it the
/// materials forget them first, so the patches have the river back before the grid goes: no frame
/// has a hole. A swap that despawns the water takes them too.
#[test]
fn the_moving_water_comes_and_goes_without_a_hole() {
    use crate::water::stream::STAGE;
    let (mut app, level) = river_app();
    set_camera(&mut app, Vec3::new(0.0, level + 500.0, 0.0));
    for _ in 0..8 {
        app.update();
    }
    assert_eq!(
        stream_stage(&mut app),
        (0, Vec2::ZERO),
        "drawn from high up"
    );
    // Down beside the river, both at once.
    set_camera(&mut app, Vec3::new(0.0, level + 2.0, 0.0));
    app.update();
    assert_eq!(stream_stage(&mut app), (3, STAGE.half_m()));
    app.update();
    assert_eq!(stream_stage(&mut app), (3, STAGE.half_m()));
    // Up again: the look first, then the parts.
    set_camera(&mut app, Vec3::new(0.0, level + 500.0, 0.0));
    app.update();
    assert_eq!(stream_stage(&mut app), (3, Vec2::ZERO));
    for _ in 0..8 {
        app.update();
    }
    assert_eq!(stream_stage(&mut app), (0, Vec2::ZERO));
    // A slow river keeps its glassy look, and the old water's parts went with it.
    set_camera(&mut app, Vec3::new(0.0, level + 2.0, 0.0));
    app.update();
    assert_eq!(stream_stage(&mut app).0, 3);
    enter_owned(&mut app, river_grid(0.3));
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(stream_stage(&mut app), (0, Vec2::ZERO));
}

/// Under 24 fps the moving water goes, the look first (under 0: the shader leaves its detail out
/// too), and comes back once there is room. A pinned render scale keeps it, as does an app
/// without the game's frame timer.
#[test]
fn a_low_frame_rate_takes_the_moving_water_away() {
    use crate::water::stream::{STAGE, StreamGuard};
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    let pace = |app: &mut App, ms: u64, frames: usize| {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            ms,
        )));
        for _ in 0..frames {
            app.update();
        }
    };
    let beside = |timer: bool, scale: Option<f32>| {
        let (mut app, level) = river_app();
        app.insert_resource(RenderScale::new(scale));
        if timer {
            app.insert_resource(crate::diagnostics::gpu_time::GpuFrameTime::unavailable());
        }
        set_camera(&mut app, Vec3::new(0.0, level + 2.0, 0.0));
        pace(&mut app, 16, 60);
        assert_eq!(stream_stage(&mut app), (3, STAGE.half_m()));
        pace(&mut app, 100, 40);
        app
    };
    for (timer, scale) in [(false, None), (true, Some(1.0))] {
        let mut app = beside(timer, scale);
        assert_eq!(
            stream_stage(&mut app),
            (3, STAGE.half_m()),
            "{timer} {scale:?}"
        );
    }
    let mut app = beside(true, None);
    let (parts, half) = stream_stage(&mut app);
    assert!(parts == 0 && half.max_element() < 0.0, "{parts} {half}");
    pace(&mut app, 16, 600);
    assert_eq!(stream_stage(&mut app), (3, STAGE.half_m()));
    // The look says so before the parts go.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )));
    while !app.world().resource::<StreamGuard>().is_cut() {
        app.update();
    }
    let (parts, half) = stream_stage(&mut app);
    assert!(parts == 3 && half.max_element() < 0.0, "{parts} {half}");
}

/// A snapshot change uploads the new grid's water and drops the old textures.
#[test]
fn a_replaced_region_rebinds_the_water_textures() {
    let mut grid = (*grid()).clone();
    grid.inner = wet_field(33, REGION_SIZE_M);
    grid.apron = wet_field(17, APRON_SIZE_M);
    let grid = Arc::new(grid);
    let mut app = pool_app();
    enter(&mut app, &grid);
    for _ in 0..3 {
        app.update();
    }
    let water = |app: &App| {
        let scene = app.world().resource::<TerrainScene>();
        (scene.inner_water.id(), scene.apron_water.id())
    };
    let level = |app: &App, id: AssetId<Image>| {
        let image = app.world().resource::<Assets<Image>>().get(id).unwrap();
        decode_water_texel(image.data.as_ref().unwrap(), 0).0[0]
    };
    // Ids, not handles: a handle held here would keep the old textures alive.
    let (inner, apron) = water(&app);
    assert_eq!(level(&app, inner), grid.inner.water_level_m()[0]);
    assert_eq!(level(&app, apron), grid.apron.water_level_m()[0]);
    let size = |app: &App, id: AssetId<Image>| {
        app.world()
            .resource::<Assets<Image>>()
            .get(id)
            .unwrap()
            .size()
    };
    assert_eq!(size(&app, inner), UVec2::splat(33));
    assert_eq!(size(&app, apron), UVec2::splat(17));

    // The new snapshot's lake stands 100 m higher.
    let mut replaced = (*grid).clone();
    for f in [&mut replaced.inner, &mut replaced.apron] {
        f.water_level_m_mut().iter_mut().for_each(|w| *w += 100.0);
    }
    let replaced = Arc::new(replaced);
    enter(&mut app, &replaced);
    for _ in 0..3 {
        app.update();
    }
    let (new_inner, new_apron) = water(&app);
    assert_ne!(new_inner, inner);
    assert_ne!(new_apron, apron);
    assert_eq!(level(&app, new_inner), replaced.inner.water_level_m()[0]);
    assert_eq!(level(&app, new_apron), replaced.apron.water_level_m()[0]);
    let images = app.world().resource::<Assets<Image>>();
    assert!(
        images.get(inner).is_none() && images.get(apron).is_none(),
        "old water kept"
    );
    // Six field textures, the land use, two water textures, the stand-in and the palette.
    assert_eq!(images.len(), 11);
}

#[test]
fn sky_and_water_follow_the_scene() {
    use crate::sky::{RegionSky, SkyMaterial, add_sky_systems};
    use crate::water::{RegionWater, WaterMaterial, add_water_systems};
    use bevy::pbr::DistanceFog;

    let grid = grid();
    let mut app = pool_app();
    app.init_asset::<SkyMaterial>()
        .init_asset::<WaterMaterial>();
    add_sky_systems(&mut app);
    add_water_systems(&mut app);
    enter(&mut app, &grid);
    for _ in 0..3 {
        app.update();
    }
    let (dome, sea) = {
        let world = app.world();
        let scene = world.resource::<TerrainScene>();
        let sky = world.resource::<RegionSky>();
        let water = world.resource::<RegionWater>();
        assert!(Arc::ptr_eq(&sky.grid, &grid) && Arc::ptr_eq(&water.grid, &grid));
        // The water reads the terrain's own buffer and the fields' water textures.
        let m = world
            .resource::<Assets<WaterMaterial>>()
            .get(&water.drawn.as_ref().unwrap().material)
            .unwrap();
        assert_eq!(m.extension.patches, table(&scene.buffer));
        assert_eq!(m.extension.inner_water, scene.inner_water);
        assert_eq!(m.extension.apron_water, scene.apron_water);
        // The region camera carries the era's fog and the sky-coloured ambient light.
        let camera = world.entity(scene.camera);
        assert!(camera.contains::<DistanceFog>());
        let (zenith, _, fog) = crate::scene::sky_tint(sky.era, sky.biome);
        assert_eq!(camera.get::<DistanceFog>().unwrap().color, fog);
        assert_eq!(camera.get::<AmbientLight>().unwrap().color, zenith);
        // The terrain's look carries the same zenith as its shadow hue.
        let look = world
            .resource::<Assets<TerrainMaterial>>()
            .get(&scene.material)
            .unwrap()
            .extension
            .look;
        assert_eq!(look, look_for(&grid, TerrainOptions::default()));
        (sky.dome, water.drawn.as_ref().unwrap().entity)
    };

    // A snapshot change: the same sky dome, rebound to the new grid and retinted for its era. The
    // water is rebuilt over the new water textures (its material can't outlive the old ones:
    // `the_sea_draws_nothing_while_its_water_is_missing`).
    let mut deep = (*grid).clone();
    deep.spec.snapshot = YearsBp(540.0e6);
    let deep = Arc::new(deep);
    enter(&mut app, &deep);
    // A replace takes four frames (`a_replace_frees_the_old_water_before_making_the_new`).
    for _ in 0..4 {
        app.update();
    }
    {
        let world = app.world();
        let scene = world.resource::<TerrainScene>();
        let sky = world.resource::<RegionSky>();
        let water = world.resource::<RegionWater>();
        let drawn = water.drawn.as_ref().unwrap();
        assert_eq!(sky.dome, dome);
        assert_ne!(drawn.entity, sea);
        assert_eq!(sky.era, timefly_core::region::biome::VegetationEra::Barren);
        assert!(Arc::ptr_eq(&water.grid, &deep));
        let m = world
            .resource::<Assets<WaterMaterial>>()
            .get(&drawn.material)
            .unwrap();
        assert_eq!(m.extension.inner_water, scene.inner_water);
        assert_eq!(m.extension.look, crate::water::water_look(&deep));
        let fog = world
            .entity(scene.camera)
            .get::<DistanceFog>()
            .unwrap()
            .color;
        assert_eq!(fog, crate::scene::sky_tint(sky.era, sky.biome).2);
        let look = world
            .resource::<Assets<TerrainMaterial>>()
            .get(&scene.material)
            .unwrap()
            .extension
            .look;
        assert_eq!(look, look_for(&deep, TerrainOptions::default()));
    }

    // Leaving: both go, and their assets with them.
    app.world_mut().remove_resource::<ActiveRegion>();
    for _ in 0..4 {
        app.update();
    }
    let world = app.world_mut();
    assert!(world.get_resource::<RegionSky>().is_none());
    assert!(world.get_resource::<RegionWater>().is_none());
    assert!(world.get_entity(dome).is_err() && world.get_entity(sea).is_err());
    assert_eq!(world.resource::<Assets<SkyMaterial>>().len(), 0);
    assert_eq!(world.resource::<Assets<WaterMaterial>>().len(), 0);
    assert_eq!(world.resource::<Assets<Mesh>>().len(), 0);
    assert_eq!(world.resource::<Assets<Image>>().len(), 0);
}

// ---------------------------------------------------------------------------------------------
// Seen from higher up (M3 Task 6)

use crate::fly_camera::{CAMERA_CEILING_M, FLY_CLEARANCE_M, FlyState, region_chase_pose};
use timefly_core::flight::altitudes::REGION_CLOUD_BASE_M;
use view::{FOG_END_M, M2_CEILING_M, REGION_FAR_M, SHADOW_DISTANCE_M, ViewRanges, view_ranges};

const R_M: f64 = timefly_core::region::frame::EARTH_RADIUS_M;

/// The chase camera's eye for a fly at `(x, h, z)` heading `yaw` over sea-level ground.
fn chase_eye(x: f32, h: f32, z: f32, yaw: f32) -> DVec3 {
    let fly = FlyState {
        pos_m: Vec3::new(x, h, z).as_dvec3(),
        yaw,
        pitch: -crate::fly_camera::START_PITCH_DEG.to_radians(),
        ..Default::default()
    };
    region_chase_pose(&fly, |_, _| 0.0).eye
}

/// Distance (m) from `eye` to the sea-level ground at horizontal `(x, z)`, dropped by the
/// curvature measured from the eye (as the terrain and the water draw it).
fn to_ground(eye: DVec3, x: f64, z: f64) -> f64 {
    let s = (x - eye.x).hypot(z - eye.z);
    DVec3::new(x - eye.x, -curvature_drop_m(s) - eye.y, z - eye.z).length()
}

/// The distance the fog reads for a fragment `d` metres away.
fn fog_distance(r: &ViewRanges, d: f64) -> f64 {
    (d - f64::from(r.fog_start_m)).max(0.0) * f64::from(r.fog_scale())
}

#[test]
fn view_ranges_match_m2_below_sixty_km() {
    for h in [
        -500.0,
        0.0,
        150.0,
        8_000.0,
        30_000.0,
        59_999.0,
        M2_CEILING_M,
    ] {
        let r = view_ranges(h);
        assert_eq!(
            r,
            ViewRanges {
                far_m: REGION_FAR_M,
                shadow_m: SHADOW_DISTANCE_M,
                fog_start_m: 0.0,
                fog_end_m: FOG_END_M,
            },
            "{h}"
        );
        assert_eq!(r.fog_scale(), 1.0);
        assert_eq!(r.first_cascade_m(), view::FIRST_CASCADE_M);
    }
    // The fog end is M2's: every era and biome is fully fogged there.
    use crate::terrain::material::{ALL_BIOMES, ALL_ERAS};
    for era in ALL_ERAS {
        for biome in ALL_BIOMES {
            let bevy::pbr::FogFalloff::ExponentialSquared { density } =
                crate::sky::distance_fog(era, biome).falloff
            else {
                panic!("M2's fog is exponential-squared");
            };
            let fog = 1.0 - (-(FOG_END_M * density).powi(2)).exp();
            assert!(fog >= view::FOG_COMPLETE, "{era:?} {biome:?}: {fog}");
        }
    }
}

/// Bevy looks a surface's shadow up from off the surface, which near a camera looking down-sun is
/// before the cascade's start, where nothing casts a shadow. The region's cascades start earlier.
#[test]
fn shadows_reach_the_ground_beside_a_camera_that_looks_down_sun() {
    use bevy::light::cascade::build_directional_light_cascades;
    use bevy::light::{Cascades, DirectionalLight, DirectionalLightShadowMap};

    let mut app = App::new();
    app.init_resource::<DirectionalLightShadowMap>();
    let sunward = crate::scene::REGION_SUN_DIRECTION.normalize();
    let eye = Vec3::new(120.0, 230.0, -75.0);
    let camera = app
        .world_mut()
        .spawn((
            Camera::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: view::REGION_FOV_DEG.to_radians(),
                aspect_ratio: 16.0 / 9.0,
                near: view::REGION_NEAR_M,
                far: REGION_FAR_M,
                ..default()
            }),
            GlobalTransform::from(
                Transform::from_translation(eye).looking_to(-sunward.with_y(0.0), Vec3::Y),
            ),
        ))
        .id();
    let sun = app
        .world_mut()
        .spawn((
            TerrainSun,
            DirectionalLight {
                shadow_maps_enabled: true,
                ..default()
            },
            view::region_cascades(&view_ranges(0.0)),
            Cascades::default(),
            GlobalTransform::from(Transform::default().looking_to(-sunward, Vec3::Y)),
        ))
        .id();
    app.add_systems(
        Update,
        (
            build_directional_light_cascades,
            |mut seen: Local<bool>, mut commands: Commands, suns: Query<&Cascades>| {
                if !std::mem::replace(&mut *seen, true) {
                    let first = suns.single().unwrap().cascades.values().next().unwrap()[0].clone();
                    commands.insert_resource(Built(first));
                }
            },
            view::deepen_cascades,
        )
            .chain(),
    );
    app.update();
    let built = app.world().resource::<Built>().0.clone();
    let deep = app.world().get::<Cascades>(sun).unwrap().cascades[&camera][0].clone();
    // A wall 3 m before the camera, facing the sun, as the shader looks it up.
    let wall = eye - 3.0 * sunward.with_y(0.0).normalize();
    let looked_up = wall + sunward * 1.8 * std::f32::consts::SQRT_2 * built.texel_size;
    let at = |c: &bevy::light::cascade::Cascade, p: Vec3| c.clip_from_world.project_point3(p);
    assert!(
        at(&built, looked_up).z > 1.0,
        "Bevy's own cascade misses it"
    );
    let z = at(&deep, looked_up).z;
    assert!((0.9..1.0).contains(&z), "{z}");
    // Only the depth changes, and the far plane stays.
    let far = eye - 2_000.0 * sunward;
    let (a, b) = (at(&built, far), at(&deep, far));
    assert!((a - b).xy().length() < 1e-6 && b.z < a.z && b.z > 0.0);
    let floor = |c: &bevy::light::cascade::Cascade| {
        c.world_from_cascade
            .transform_point3(Vec3::NEG_Z / c.clip_from_cascade.z_axis.z)
    };
    assert!(at(&deep, floor(&built)).z.abs() < 1e-3);
}

/// The first cascade as Bevy built it.
#[derive(Resource)]
struct Built(bevy::light::cascade::Cascade);

/// From every reachable chase camera at 60–300 km, looking anywhere from 89° down to 10° up,
/// the view's top edge (the farthest it sees along each azimuth) reaches the apron's edge only
/// where that edge is already past the fog's end.
#[test]
fn the_apron_edge_is_never_visible() {
    let half = APRON_SIZE_M / 2.0;
    let tan_half_v = f64::from((view::REGION_FOV_DEG.to_radians() / 2.0).tan());
    // Wider than any window the game opens.
    let aspect = 2.4;
    let mut edge_in_view = 0;
    for h_km in [60.0f32, 120.0, 240.0, 300.0] {
        let h = h_km * 1000.0;
        let r = view_ranges(h);
        // The fly anywhere in the inner field, and past its soft edge (the spring lets a boosted
        // fly overshoot by tens of kilometres).
        let reach = crate::fly_camera::EDGE_M + 40_000.0;
        for (fx, fz) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 0.5), (0.0, -1.0)] {
            for k in 0..16 {
                let yaw = k as f32 * std::f32::consts::TAU / 16.0;
                let eye = chase_eye(fx * reach, h, fz * reach, yaw);
                let horizon = (2.0 * R_M * eye.y).sqrt();
                for pitch_deg in -89..=10 {
                    let rot = Quat::from_rotation_y(yaw)
                        * Quat::from_rotation_x((pitch_deg as f32).to_radians());
                    let (fwd, up, right) = (
                        (rot * Vec3::NEG_Z).as_dvec3(),
                        (rot * Vec3::Y).as_dvec3(),
                        (rot * Vec3::X).as_dvec3(),
                    );
                    for i in -8..=8 {
                        let x = f64::from(i) / 8.0 * tan_half_v * aspect;
                        let ray = fwd + up * tan_half_v + right * x;
                        let along = ray.xz().length();
                        if along < 1e-9 {
                            continue;
                        }
                        // The ray against the dropped ground y = −s²/2R: a hit, or the horizon.
                        let a = along * along / (2.0 * R_M);
                        let disc = ray.y * ray.y - 4.0 * a * eye.y;
                        let far = if ray.y < 0.0 && disc >= 0.0 {
                            let t = (-ray.y - disc.sqrt()) / (2.0 * a);
                            t * along
                        } else {
                            horizon
                        };
                        // Where the ray's ground track leaves the apron.
                        let u = ray.xz() / along;
                        let exit = |c: f64, d: f64| {
                            if d.abs() < 1e-12 {
                                f64::INFINITY
                            } else {
                                (half * d.signum() - c) / d
                            }
                        };
                        let s_edge = exit(eye.x, u.x).min(exit(eye.z, u.y));
                        if far <= s_edge {
                            continue;
                        }
                        edge_in_view += 1;
                        let at = eye.xz() + u * s_edge;
                        let d = to_ground(eye, at.x, at.y);
                        // A 1% margin for the apron's own relief at its edge.
                        assert!(
                            fog_distance(&r, 0.99 * d) >= f64::from(FOG_END_M),
                            "fly {h_km} km, eye {eye}, yaw {yaw}, pitch {pitch_deg}: the edge \
                             {d:.0} m away, fog {r:?}"
                        );
                    }
                }
            }
        }
    }
    // The hazard is real: from up high, the apron's edge is in view.
    assert!(edge_in_view > 1_000, "{edge_in_view}");
}

/// Higher up, the ground under the fly is seen through no more haze than at M2's ceiling.
#[test]
fn the_ground_under_the_fly_stays_as_clear_as_at_sixty_km() {
    let under = |h: f32| {
        let eye = chase_eye(0.0, h, 0.0, 0.0);
        fog_distance(&view_ranges(h), to_ground(eye, 0.0, 0.0))
    };
    let m2 = under(M2_CEILING_M);
    for h in (60..=300).step_by(10) {
        let h = h as f32 * 1000.0;
        assert!(under(h) <= 1.01 * m2, "{h}: {} vs {m2}", under(h));
    }
}

/// Above M2's ceiling the ranges grow with the height, without jumps; the shadow cascades end
/// in full fog from 120 km, and the far plane holds the apron's far corner from every camera.
#[test]
fn view_ranges_grow_smoothly_and_hide_the_shadow_seam() {
    let mut last = view_ranges(M2_CEILING_M);
    for m in (61..=300).map(|km| km as f32 * 1000.0) {
        let r = view_ranges(m);
        for (now, before, name) in [
            (r.far_m, last.far_m, "far"),
            (r.shadow_m, last.shadow_m, "shadow"),
            (r.fog_start_m, last.fog_start_m, "fog start"),
            (r.fog_end_m, last.fog_end_m, "fog end"),
        ] {
            assert!(now >= before, "{name} shrinks at {m}");
            assert!(
                now - before <= 30_000.0,
                "{name} jumps at {m}: {before} -> {now}"
            );
        }
        if m >= 120_000.0 {
            assert!(r.shadow_m >= r.fog_end_m, "{m}: {r:?}");
        }
        // The far corner from a fly at the opposite corner of the inner field.
        let edge = crate::fly_camera::EDGE_M;
        let dir = Vec2::splat(-1.0).normalize();
        let yaw = dir.x.atan2(dir.y);
        let eye = chase_eye(edge, m, edge, yaw);
        let corner = to_ground(eye, -APRON_SIZE_M / 2.0, -APRON_SIZE_M / 2.0);
        assert!(
            f64::from(r.far_m) >= corner,
            "{m}: far {} < {corner}",
            r.far_m
        );
        last = r;
    }
}

/// The fly's clearance reads `blended_surface_m` (no drop: the drop at zero distance is zero), but
/// the terrain and the water draw the ground dropped by the curvature measured from the chase
/// camera, which sits behind the fly. The two agree to within a centimetre at the clearance and a
/// fraction of a percent of the height above the ground anywhere up to the ceiling.
#[test]
fn clearance_matches_the_drawn_ground_under_the_fly() {
    assert_eq!(curvature_drop_m(0.0), 0.0);
    assert_eq!(CAMERA_CEILING_M, REGION_CLOUD_BASE_M as f32);
    let grid = grid();
    let ground = |x: f64, z: f64| f64::from(timefly_core::terrain::blended_height_m(&grid, x, z));
    let surface_at =
        |x: f64, z: f64| f64::from(timefly_core::terrain::blended_surface_m(&grid, x, z));
    for (x, z) in [(0.0, 0.0), (90_000.0, -40_000.0), (-149_000.0, 149_000.0)] {
        let surface = surface_at(f64::from(x), f64::from(z)) as f32;
        for agl in [FLY_CLEARANCE_M, 1_000.0, 8_000.0, 60_000.0, 150_000.0] {
            let y = (surface + agl).min(CAMERA_CEILING_M);
            for yaw in [0.0f32, 1.0, 2.5, 4.0] {
                let fly = FlyState {
                    pos_m: Vec3::new(x, y, z).as_dvec3(),
                    yaw,
                    pitch: -0.3,
                    ..Default::default()
                };
                let eye = region_chase_pose(&fly, surface_at).eye;
                let offset = (eye.x - f64::from(x)).hypot(eye.z - f64::from(z));
                let clearance = ground(f64::from(x), f64::from(z)) - curvature_drop_m(0.0);
                let drawn = ground(f64::from(x), f64::from(z)) - curvature_drop_m(offset);
                let gap = clearance - drawn;
                let height = f64::from(y) - f64::from(surface);
                assert!(gap >= 0.0, "the drawn ground is above the clearance's");
                let allowed = if agl <= FLY_CLEARANCE_M {
                    0.01
                } else {
                    0.006 * height
                };
                assert!(
                    gap <= allowed,
                    "fly {} {agl} m up: the camera {offset:.0} m behind drops the ground \
                     {gap:.3} m",
                    fly.pos_m
                );
            }
        }
    }
    // The water drops its sea by the same d² / 2R from the same camera as the terrain, at the
    // terrain's own (morphed) vertex.
    let water = include_str!("../../../timefly/assets/shaders/water.wesl");
    assert!(water.contains("let rel = m.xz - params.camera.xz;"));
    assert!(water.contains("let drop = dot(rel, rel) / (2.0 * params.lattice.z);"));
    let params = TerrainParams::new(&grid, &LodSettings::region());
    assert_eq!(f64::from(params.lattice[2]), R_M);
}

/// M4 Task 13c: the region camera runs a depth prepass, and only the plants draw in it: every
/// other material the region camera draws opts out (the terrain still casts shadows through its
/// prepass shader), so the prepass costs only the plants' depth, and the ground and everything
/// else behind the canopy fail the main pass's depth test before shading. The plants draw in the
/// prepass and the main pass as the same entities (one slot entity, one material), so the two
/// passes draw the same instances with the same visibility.
#[test]
fn the_region_camera_prepasses_only_the_plants() {
    use bevy::core_pipeline::prepass::DepthPrepass;
    use bevy::pbr::Material;
    let mut app = pool_app();
    enter(&mut app, &grid());
    app.update();
    let world = app.world_mut();
    let mut q = world.query_filtered::<Has<DepthPrepass>, With<RegionCamera>>();
    assert!(
        q.single(world).expect("one region camera"),
        "no depth prepass"
    );
    // The globe's camera has none.
    let mut g = world.query_filtered::<Has<DepthPrepass>, With<GlobeCamera>>();
    assert!(!g.single(world).unwrap());
    assert!(!<TerrainMaterial as Material>::enable_prepass());
    assert!(<TerrainMaterial as Material>::enable_shadows());
    // Bevy's own material is taken out of it when it is prepared (`scene::DrawnOncePlugin`).
    let mut others = 0;
    for (file, code) in shell_code() {
        for start in ["impl Material for ", "impl MaterialExtension for "] {
            for body in code.split(start).skip(1) {
                let (name, body) = body.split_once(" {").unwrap();
                if ["PlantExtension", "PlainMaterial"].contains(&name) {
                    continue;
                }
                others += 1;
                let body = body.split("\n}").next().unwrap();
                let opts_out = body
                    .split_once("fn enable_prepass() -> bool {")
                    .is_some_and(|(_, answer)| answer.trim_start().starts_with("false"));
                assert!(
                    opts_out,
                    "{name} draws in the region camera's prepass ({})",
                    file.display()
                );
            }
        }
    }
    assert!(others >= 20, "{others} materials");
}

/// The shell's source files with their code, their tests left out.
fn shell_code() -> Vec<(std::path::PathBuf, String)> {
    fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "tests") {
                    continue;
                }
                sources(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("tests.rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for rel in [
        "src",
        "../timefly_materials/src",
        "../timefly_settlement_scene/src",
        "../timefly_ui/src",
        "../timefly_plants/src",
        "../timefly_underwater/src",
        "../timefly_transport/src",
        "../timefly_landforms/src",
        "../timefly_bench/src",
        "../timefly/src",
    ] {
        sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel),
            &mut files,
        );
    }
    files
        .into_iter()
        .map(|file| {
            let text = std::fs::read_to_string(&file).unwrap();
            let code = text.split("#[cfg(test)]\nmod tests {").next().unwrap();
            (file, code.to_owned())
        })
        .collect()
}

/// Each of Bevy's own materials drawn with a fading range takes the mode that would keep a
/// prepass's pixels and the picture's alike ([`crate::scene::FADES`]).
#[test]
fn fading_standard_materials_leave_the_same_pixels_out_of_the_prepass() {
    let mut fading = 0;
    for (file, code) in shell_code() {
        if !code.contains("end_margin: ") || !code.contains("(StandardMaterial {") {
            continue;
        }
        fading += 1;
        assert!(code.contains("scene::FADES"), "{}", file.display());
        for material in code.split("(StandardMaterial {").skip(1) {
            let body = material.split("..default()").next().unwrap();
            assert!(
                body.contains("alpha_mode: "),
                "{}: a fading material without `FADES`",
                file.display()
            );
        }
    }
    assert!(fading >= 8, "{fading} files");
}

// ---------------------------------------------------------------------------------------------
// The dynamic render scale's scaled view (M4 Task 13d)

/// A region entered and shown, its camera drawing into a 1000 × 600 image (as an offscreen tour
/// points it), so the target has a size without a window. Returns the app and that image.
fn scaled_view_app() -> (App, Handle<Image>) {
    use bevy::camera::RenderTarget;
    let mut app = pool_app();
    enter(&mut app, &grid());
    app.update();
    app.update();
    let world = app.world_mut();
    let target = world
        .resource_mut::<Assets<Image>>()
        .add(render_scale_test_image(UVec2::new(1000, 600)));
    let camera = world.resource::<TerrainScene>().camera;
    world
        .entity_mut(camera)
        .insert(RenderTarget::Image(target.clone().into()));
    app.update();
    (app, target)
}

fn render_scale_test_image(size: UVec2) -> Image {
    Image::new_uninit(
        bevy::render::render_resource::Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    )
}

/// The region camera's target image and its size, the stretch camera's target image and
/// whether each carries the UI, and the stretch node's image.
#[derive(Debug, PartialEq)]
struct ScaledState {
    region_image: Option<AssetId<Image>>,
    region_size: Option<UVec2>,
    region_ui: bool,
    stretch: Option<(Option<AssetId<Image>>, bool, bool)>,
    node_image: Option<AssetId<Image>>,
}

fn scaled_state(app: &mut App) -> ScaledState {
    use bevy::camera::RenderTarget;
    use render_scale::{RegionStretchCamera, RegionStretchImage};
    let world = app.world_mut();
    let mut r =
        world.query_filtered::<(&RenderTarget, Has<IsDefaultUiCamera>), With<RegionCamera>>();
    let (target, region_ui) = r.single(world).expect("one region camera");
    let region_image = target.as_image().map(Handle::id);
    let region_size = region_image
        .and_then(|id| world.resource::<Assets<Image>>().get(id))
        .map(Image::size);
    let mut s = world.query_filtered::<(&RenderTarget, &Camera, Has<IsDefaultUiCamera>), With<RegionStretchCamera>>();
    let stretches: Vec<_> = s
        .iter(world)
        .map(|(t, c, ui)| (t.as_image().map(Handle::id), c.is_active, ui))
        .collect();
    assert!(stretches.len() <= 1, "{stretches:?}");
    let mut n = world.query_filtered::<&ImageNode, With<RegionStretchImage>>();
    let nodes: Vec<_> = n.iter(world).map(|i| i.image.id()).collect();
    assert!(nodes.len() <= 1, "{nodes:?}");
    ScaledState {
        region_image,
        region_size,
        region_ui,
        stretch: stretches.first().copied(),
        node_image: nodes.first().copied(),
    }
}

/// The region camera's target follows the scale; the UI stays on a camera drawing to the full
/// target; every change frees the image it replaces, and 1.0 leaves nothing behind.
#[test]
fn the_region_camera_draws_scaled_and_the_ui_stays_at_the_targets_size() {
    use render_scale::RenderScale;
    let (mut app, target) = scaled_view_app();
    let full = scaled_state(&mut app);
    assert_eq!(full.region_image, Some(target.id()));
    assert!(full.region_ui && full.stretch.is_none() && full.node_image.is_none());
    let images = |app: &App| app.world().resource::<Assets<Image>>().len();
    let at_full = images(&app);

    app.insert_resource(RenderScale::new(Some(0.75)));
    app.update();
    let s = scaled_state(&mut app);
    assert_eq!(s.region_size, Some(UVec2::new(750, 450)));
    assert_ne!(s.region_image, Some(target.id()));
    assert!(!s.region_ui, "the UI must not draw at the scaled size");
    assert_eq!(s.stretch, Some((Some(target.id()), true, true)));
    assert_eq!(s.node_image, s.region_image);
    assert_eq!(images(&app), at_full + 1);
    let first = s.region_image.unwrap();
    // Held: nothing changes frame to frame.
    app.update();
    assert_eq!(scaled_state(&mut app), s);

    app.insert_resource(RenderScale::new(Some(0.5)));
    app.update();
    let half = scaled_state(&mut app);
    assert_eq!(half.region_size, Some(UVec2::new(500, 300)));
    assert_eq!(half.node_image, half.region_image);
    assert!(
        app.world().resource::<Assets<Image>>().get(first).is_none(),
        "the old scaled image is freed"
    );
    assert_eq!(images(&app), at_full + 1);

    app.insert_resource(RenderScale::new(Some(1.0)));
    app.update();
    app.update();
    assert_eq!(scaled_state(&mut app), full);
    assert_eq!(images(&app), at_full);
}

/// Hidden (the globe's view) or left, the region draws unscaled and the stretch goes.
#[test]
fn a_hidden_or_left_region_leaves_no_scaled_view() {
    use render_scale::{RegionStretchCamera, RenderScale};
    let (mut app, _) = scaled_view_app();
    let at_full = app.world().resource::<Assets<Image>>().len();
    app.insert_resource(RenderScale::new(Some(0.75)));
    app.update();
    assert!(scaled_state(&mut app).stretch.is_some());
    app.world_mut().resource_mut::<TerrainSettings>().visible = false;
    app.update();
    app.update();
    let hidden = scaled_state(&mut app);
    assert!(hidden.stretch.is_none() && hidden.node_image.is_none());
    assert_eq!(app.world().resource::<Assets<Image>>().len(), at_full);
    assert_eq!(cameras(&mut app), (true, true, false, false));
    app.world_mut().resource_mut::<TerrainSettings>().visible = true;
    app.update();
    app.update();
    assert!(scaled_state(&mut app).stretch.is_some());
    app.world_mut().remove_resource::<ActiveRegion>();
    for _ in 0..4 {
        app.update();
    }
    let world = app.world_mut();
    let mut q = world.query_filtered::<(), With<RegionStretchCamera>>();
    assert_eq!(q.iter(world).count(), 0);
    // The region's textures and the scaled image are gone; the target went with its camera.
    assert_eq!(world.resource::<Assets<Image>>().len(), 0);
}

/// A fixed scale holds under any load, while a dynamic one, fed the same GPU readings,
/// drops.
#[test]
fn a_fixed_render_scale_holds_under_load() {
    use crate::diagnostics::gpu_time::{GpuBenchmarkScope, GpuFrameMeasured};
    use bevy::time::TimeUpdateStrategy;
    use render_scale::RenderScale;
    let load = |app: &mut App, ms: f32, frames: u32| {
        for frame in 0..frames {
            app.world_mut().write_message(GpuFrameMeasured {
                frame: u64::from(frame),
                scope: GpuBenchmarkScope::Unmeasured,
                ms,
            });
            app.update();
        }
    };
    for pin in [Some(0.75), None] {
        let (mut app, _) = scaled_view_app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(50),
        ))
        // The game's GPU timer (none here: the ladder reads only where it is installed).
        .insert_resource(crate::diagnostics::gpu_time::GpuFrameTime::unavailable());
        app.insert_resource(RenderScale::new(pin));
        app.update();
        let held = scaled_state(&mut app);
        load(&mut app, 60.0, 200);
        let scale = app.world().resource::<RenderScale>().scale();
        if pin.is_none() {
            assert!(scale < 1.0, "the control: a dynamic scale drops");
            assert!(scaled_state(&mut app).stretch.is_some());
            continue;
        }
        assert_eq!(scale, 0.75);
        assert_eq!(scaled_state(&mut app), held);
        load(&mut app, 2.0, 200);
        assert_eq!(app.world().resource::<RenderScale>().scale(), 0.75);
        assert_eq!(scaled_state(&mut app), held);
    }
}

#[test]
fn present_day_cities_paint_their_roofscape_in_the_metro_palette() {
    let at = |lat, lon| geo_to_render(latlon_to_geo(lat, lon));
    let now = YearsBp::of_year(2026);
    assert!(metro_roofscape(at(40.68, -73.94), now), "Brooklyn now");
    assert!(
        metro_roofscape(at(37.34, -121.89), YearsBp::of_year(1991)),
        "San Jose 1991"
    );
    assert!(
        !metro_roofscape(at(40.68, -73.94), YearsBp::of_year(1929)),
        "Brooklyn 1929"
    );
    assert!(
        !metro_roofscape(at(51.51, -0.13), YearsBp::of_year(1776)),
        "London 1776"
    );
}

/// A laid district's paving runs on through the mapped cells near the camera, close-set houses or
/// not: round a street as wide as Broadway few roofs stand near its middle, and its unpaved 12 m
/// cells lay there as green squares among the paved ones (bug shot, 2026-12-27).
#[test]
fn a_districts_paving_runs_on_through_its_mapped_cells() {
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    let mapped = &src[src.find("    if mapped != 0u {").unwrap()..];
    let mapped = &mapped[..mapped.find("let mask = mapped & 65535u;").unwrap()];
    for line in [
        "let compact = select(0.0, district.paved, laid && !over);",
        "let paved = select(compact, 1.0, (mapped & MAPPED_PAVED) != 0u);",
        "substrate = mix(substrate, district_ground, paving);",
    ] {
        assert!(mapped.contains(line), "the mapped cells lack {line:?}");
    }
    assert!(
        src.contains("(near > 0.0 && (laid || (stones && mapped != 0u)))"),
        "the district's ground is worked out wherever the paving shows it"
    );
}

/// Dense urban built shares inside garden-suburb regions taper their far-altitude lawn share
/// so unsurveyed urban gaps read as roofscape rather than blank green lawn from high up.
#[test]
fn dense_suburb_regions_taper_far_lawn_share() {
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    for line in [
        "const SUBURB_DENSE_LAWN_SHARE: f32 = 0.25;",
        "const SUBURB_DENSE_BUILT: vec2<f32> = vec2<f32>(0.55, 0.95);",
        "smoothstep(SUBURB_DENSE_BUILT.x, SUBURB_DENSE_BUILT.y, lu.z)",
        "far_colour = mix(town.rgb, garden_ground, mix(far_lawn, 1.0, band) * garden);",
    ] {
        assert!(src.contains(line), "terrain.wesl lacks {line:?}");
    }
}

/// The terrain closes its mangrove paint by the same curve the plants stand by
/// (`timefly_core::vegetation::mangroves::stand`), so the painted forest and its trees agree.
#[test]
fn mangrove_paint_closes_where_the_trees_do() {
    use timefly_core::vegetation::mangroves::MANGROVE_STAND;
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    let (open, closed) = MANGROVE_STAND;
    let line = format!("const MANGROVE_STAND: vec2<f32> = vec2<f32>({open:?}, {closed:?});");
    assert!(src.contains(&line), "{line}");
    assert!(
        src.contains("let mangrove = smoothstep(MANGROVE_STAND.x, MANGROVE_STAND.y, tints.y);")
    );
}

/// The shader's OWN_NEEDLE table is the needleleaved share of each biome's Modern trees (the
/// core's tree tables, Eurasia's), so the forest map's kind tints a canopy only where it
/// differs from the biome's own mix.
#[test]
fn the_canopy_tint_knows_each_biomes_own_conifers() {
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    let table = timefly_core::region::biome::BiomeClass::ALL
        .iter()
        .map(|&b| format!("{:?}", material::own_needle(b)))
        .collect::<Vec<_>>()
        .join(", ");
    assert!(
        src.contains(&format!("array<f32, 12>(\n    {table}\n);")),
        "OWN_NEEDLE should be {table}"
    );
}

/// The forest map's kind turns the canopy toward the conifers' green as its needleleaved share
/// passes the biome's own, toward the broadleaf green as it falls below, not at all where the
/// kind is unknown or matches, and lighter where the trees are deciduous.
#[test]
fn the_forest_kind_tints_the_canopy() {
    use material::forest_canopy;
    let (canopy, conifer, broad) = (
        Vec3::new(0.2, 0.3, 0.1),
        Vec3::new(0.05, 0.12, 0.06),
        Vec3::new(0.15, 0.3, 0.08),
    );
    let tint = |own: f32, kind: Vec3| forest_canopy(canopy, conifer, broad, own, kind);
    assert_eq!(tint(0.15, Vec3::ZERO), canopy);
    assert!((tint(0.15, Vec3::new(0.15, 0.0, 1.0)) - canopy).length() < 1e-6);
    let pines = tint(0.15, Vec3::new(1.0, 0.0, 1.0));
    assert!(
        (pines - canopy.lerp(conifer, 0.8)).length() < 1e-6,
        "{pines}"
    );
    let birch = tint(0.85, Vec3::new(0.0, 0.0, 1.0));
    assert!((birch - canopy.lerp(broad, 0.8)).length() < 1e-6, "{birch}");
    // Larch: the needles' own pale green, most of the way; a birch wood a little lighter.
    let larch = tint(0.85, Vec3::new(1.0, 1.0, 1.0));
    let needles = Vec3::from(material::LARCH_LINEAR);
    assert!(
        (larch - canopy.lerp(needles, 0.8)).length() < 1e-6,
        "{larch}"
    );
    assert!(larch.length() > tint(0.85, Vec3::new(1.0, 0.0, 1.0)).length());
    let summer = tint(0.85, Vec3::new(0.0, 1.0, 1.0));
    assert!(
        (summer - canopy.lerp(broad * 1.12, 0.8)).length() < 1e-6,
        "{summer}"
    );
    // Half larch, half evergreen: half way from the conifers' green to the needles'.
    let half_larch = tint(0.85, Vec3::new(1.0, 0.5, 1.0));
    let want = canopy.lerp(conifer.lerp(needles, 0.5), 0.8);
    assert!((half_larch - want).length() < 1e-6, "{half_larch}");
    assert_eq!(material::larch_share(0.5, 0.5), 0.0);
    assert_eq!(material::larch_share(1.0, 0.25), 0.25);
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    let [r, g, b] = material::LARCH_LINEAR;
    assert!(src.contains(&format!(
        "const LARCH_LINEAR: vec3<f32> = vec3<f32>({r:?}, {g:?}, {b:?});"
    )));
    assert!(src.contains("return clamp(deciduous - (1.0 - needle), 0.0, needle);"));
    // The packed kind: unknown is 0; known needles and deciduous shares in nibbles.
    use material::forest_kind_byte;
    assert_eq!(forest_kind_byte([255, 255, 255, 1]), 0);
    assert_eq!(forest_kind_byte([0, 0, 0, 2]), 0x01);
    assert_eq!(forest_kind_byte([0, 255, 255, 2]), 0xFF);
    assert_eq!(forest_kind_byte([0, 128, 0, 3]), 0x81);
    // Half known (a forest's edge on open ground): half the tint.
    let half = tint(0.15, Vec3::new(0.5, 0.0, 0.5));
    assert!((half - canopy.lerp(conifer, 0.4)).length() < 1e-6, "{half}");
}

/// Where the forest map holds a closed forest in a biome whose own canopy is thinner, the
/// canopy closes to the map's share in its kind of forest's green; a forest biome keeps its
/// own, as does a texel without the stop's map. The shader's constants follow the core's.
#[test]
fn the_mapped_forest_closes_an_open_biomes_canopy() {
    use material::{forest_cover_byte, mapped_canopy};
    use timefly_core::vegetation::forests::CLOSED_COVER;
    let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
    assert!(src.contains(&format!(
        "const FOREST_CLOSED_COVER: f32 = {:?};",
        CLOSED_COVER as f32
    )));
    assert!(src.contains("const FOREST_RAISE_COVER = vec2<f32>(0.75, 0.85);"));
    assert!(src.contains("let map_canopy = mapped_canopy(surf, forest);"));
    let savanna = Vec3::new(0.4, 0.35, 0.15);
    let greens = [
        Vec3::new(0.02, 0.1, 0.03),
        Vec3::new(0.1, 0.25, 0.05),
        Vec3::new(0.03, 0.08, 0.05),
    ];
    let evergreen = Vec3::new(0.0, 0.0, 1.0);
    let map = |own: f32, kind: Vec3, cover: Vec2| mapped_canopy(savanna, own, greens, kind, cover);
    // No stop's map: the biome's own.
    assert_eq!(map(0.45, evergreen, Vec2::ZERO), (savanna, 0.45));
    // A closed rainforest in a savanna: full cover, mostly the rainforest's green.
    let (colour, cover) = map(0.45, evergreen, Vec2::new(0.9, 1.0));
    assert!((cover - 1.0).abs() < 1e-6, "{cover}");
    assert!(
        (colour - savanna.lerp(greens[0], 0.55)).length() < 1e-6,
        "{colour}"
    );
    // Half the closed share: half-way there, no more than the map holds.
    let (_, half) = map(0.0, evergreen, Vec2::new(0.3, 1.0));
    assert!((half - 0.5).abs() < 1e-6, "{half}");
    // A map thinner than the biome's canopy changes nothing, nor does a forest biome's.
    assert_eq!(map(0.45, evergreen, Vec2::new(0.1, 1.0)), (savanna, 0.45));
    assert_eq!(map(0.85, evergreen, Vec2::new(0.9, 1.0)), (savanna, 0.85));
    // Needles take the conifers' green, deciduous broadleaf the broadleaf green.
    let (pines, _) = map(0.0, Vec3::new(1.0, 0.0, 1.0), Vec2::new(0.9, 1.0));
    assert!((pines - greens[2]).length() < 1e-6, "{pines}");
    let (oaks, _) = map(0.0, Vec3::new(0.0, 1.0, 1.0), Vec2::new(0.9, 1.0));
    assert!((oaks - greens[1]).length() < 1e-6, "{oaks}");
    // The packed cover: 0 without the stop's map, else the cover in 254 steps plus 1.
    assert_eq!(forest_cover_byte([255, 0, 0, 2]), 0);
    assert_eq!(forest_cover_byte([0, 0, 0, 1]), 1);
    assert_eq!(forest_cover_byte([255, 0, 0, 3]), 255);
}
