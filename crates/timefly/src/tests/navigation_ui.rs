//! Cross-plugin navigation + UI notice / plants / bench tests moved from
//! `timefly_shell::navigation::tests`.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use timefly_core::cube::{CubeFace, texel_center_dir};
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::{
    CLOUD_TOP_KM, DIVE_ALTITUDE_KM, EXPECTED_GEN_S_NATIVE, EXPECTED_GEN_S_WEB,
};
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::hop::{EDGE_M, should_preload};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::geodynamics::{
    CrustModel, FootprintEntry, PlateFootprints, PlateId, PlateIndex, RotationTable,
};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::surface::{FrameMeta, FrameSource, Timeline};

use crate::bench::region::path::{BenchPath, SCRIPT_SECS};
use crate::data::{BakeRevision, GlobeData};
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::fly_camera::{FlyCameraPlugin, FlyState};
use crate::globe_flight::{GlobeFlightPlugin, GlobeFlightState};
use crate::navigation::*;
use crate::plants::PlantTiles;
use crate::region::{
    ActiveRegion, PendingRegion, RegionEntered, RegionGenerated, RegionLeaveRequested,
    RegionOutcome, RegionPlugin, RegionPreloadCancelRequested, RegionRequested, RegionResult,
    RegionSnapshotChanged, RegionState, RequestId, RequestPurpose,
};
use crate::scene::obstacles::NearObstacles;
use crate::time::{GlobeTime, TimePlugin};
use crate::ui::notices::{
    DescendingCaption, FallbackNotice, NavNoticeUiPlugin, ReconstructLine, ReconstructLineText,
};

const STEP: Duration = Duration::from_millis(100);
const ON_PLATE: DVec3 = DVec3::new(-1.0, 0.0, 0.0);
const HOP_GROUND_M: f32 = 500.0;
const HOP_AGL_M: f32 = 1_500.0;

fn alps() -> RenderDir {
    RenderDir(geo_to_render(latlon_to_geo(46.5, 10.0)).0.normalize())
}

fn rot_y(deg: f32) -> [f32; 4] {
    let q = Quat::from_rotation_y(deg.to_radians());
    let q = if q.w < 0.0 { -q } else { q };
    q.to_array()
}

fn crust() -> CrustModel {
    let times = [0.0, 4.47, 100.0, 300.0];
    let plate_101 = [rot_y(0.0), rot_y(4.0), rot_y(90.0), rot_y(90.0)];
    let mut quats = Vec::new();
    for q in plate_101 {
        quats.push(rot_y(0.0));
        quats.push(q);
    }
    let rotations = RotationTable {
        plate_ids: vec![PlateId(202), PlateId(101)],
        times_myr: times.to_vec(),
        quats,
        valid: vec![true; times.len() * 2],
    };
    let n = 16;
    let mut offsets = vec![0];
    let mut entries = Vec::new();
    for face in CubeFace::ALL {
        for row in 0..n {
            for col in 0..n {
                let d = texel_center_dir(face, col, row, n).0;
                if d.z > 0.3 {
                    entries.push(FootprintEntry {
                        plate_index: PlateIndex(0),
                        younger_myr: 0.0,
                        older_myr: 540.0,
                    });
                }
                if d.x < -0.3 {
                    entries.push(FootprintEntry {
                        plate_index: PlateIndex(1),
                        younger_myr: 0.0,
                        older_myr: 200.0,
                    });
                }
                offsets.push(entries.len() as u32);
            }
        }
    }
    let footprints = PlateFootprints {
        cube_size: n,
        offsets,
        entries,
    };
    CrustModel::new(rotations, footprints).unwrap()
}

fn timeline() -> Timeline {
    let meta = |age_myr: f64, image_slot| FrameMeta {
        age_myr,
        source: match age_myr {
            a if a < 0.03 => FrameSource::Ice6g,
            a if a < 1.0 => FrameSource::PaleoDem {
                source_rotation_age_myr: 0.0,
            },
            a => FrameSource::PaleoDem {
                source_rotation_age_myr: a,
            },
        },
        image_slot,
    };
    Timeline::new(
        vec![
            meta(0.0, 0),
            meta(0.026076, 1),
            meta(0.03, 2),
            meta(100.0, 3),
        ],
        vec![(0.0, 0.0)],
    )
    .unwrap()
}

fn globe_data() -> GlobeData {
    GlobeData {
        revision: BakeRevision {
            manifest_version: 1,
            manifest_sha256: String::new(),
        },
        cube_size: 16,
        timeline: Arc::new(timeline()),
        images: Vec::new(),
        frame_paths: Vec::new(),
        crust: Arc::new(crust()),
        attribution: Vec::new(),
    }
}

fn flat(res: u32, size_m: f64, h: f32) -> Field {
    Field::dry(
        res,
        size_m,
        vec![h; (res * res) as usize],
        vec![[0, 0, 0, 0]; (res * res) as usize],
    )
}

fn grid(center: RenderDir, snapshot: YearsBp, ground_m: f32) -> Arc<RegionGrid> {
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 9,
            apron_res: 9,
            ..RegionSpec::new(center, snapshot, 1)
        },
        inner: flat(9, REGION_SIZE_M, ground_m),
        apron: flat(9, APRON_SIZE_M, ground_m),
        boulders: Vec::new(),
    })
}

fn boreal() -> Arc<RegionGrid> {
    use timefly_core::region::biome::{BiomeClass, VegetationEra};
    use timefly_core::vegetation::continent::Continent;
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            size_m,
            vec![300.0; n],
            vec![[BiomeClass::Boreal as u8, VegetationEra::Modern as u8, 0, 0]; n],
        );
        for e in f.ecology_mut().iter_mut() {
            *e = [0, Continent::Eurasia as u8, 0, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(62.0, 27.0)), YearsBp(0.0), 1)
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

fn bench_grounds() -> Vec<Box<dyn Fn(f32, f32) -> f32>> {
    let mut grounds: Vec<Box<dyn Fn(f32, f32) -> f32>> = vec![Box::new(|x, z| {
        2_500.0 + 1_800.0 * (x / 11_000.0).sin() * (z / 13_000.0).cos()
    })];
    for k in 0..16 {
        let a = k as f32 * std::f32::consts::TAU / 16.0;
        let dir = Vec2::new(a.sin(), -a.cos());
        let near = (4..=30).map(|r| r as f32 * 5_000.0);
        for r in near.chain([200_000.0, 400_000.0]) {
            grounds.push(Box::new(move |x, z| (r - Vec2::new(x, z).dot(dir)) / 50.0));
        }
    }
    grounds
}

fn nav_app(region_plugin: bool) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin));
    if region_plugin {
        app.add_plugins((AssetPlugin::default(), RegionPlugin));
    } else {
        app.add_logged_state::<RegionState>()
            .add_domain_event::<RegionRequested>()
            .add_domain_event::<RegionEntered>()
            .add_domain_event::<RegionLeaveRequested>()
            .add_domain_event::<RegionSnapshotChanged>()
            .add_domain_event::<RegionGenerated>()
            .add_domain_event::<crate::region::RegionPreloadCancelRequested>()
            .add_domain_event::<crate::region::RegionSwapRequested>()
            .add_domain_event::<crate::region::RegionPreloadFailed>()
            .add_domain_event::<crate::region::RegionJobProgress>()
            .init_resource::<crate::region::PendingRegion>()
            .init_resource::<crate::region::ShownBiomes>()
            .add_systems(
                Update,
                crate::region::swap_region.in_set(crate::region::RegionSwapSystems),
            );
    }
    app.init_resource::<ButtonInput<KeyCode>>()
        .add_plugins((TimePlugin, RegionNavigationPlugin))
        .add_plugins(NavNoticeUiPlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
        .insert_resource(globe_data());
    app.update();
    app
}

fn phase(app: &App) -> NavPhase {
    app.world().resource::<Navigation>().phase
}

fn swapped(p: &NavPhase) -> bool {
    matches!(p, NavPhase::Hopping { swapped: true, .. })
}

fn enter(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(ActiveRegion {
        grid: grid.clone(),
        frame: RegionFrame {
            center: grid.spec.center,
        },
    });
    app.world_mut()
        .resource_mut::<NextState<RegionState>>()
        .set(RegionState::InRegion);
    app.world_mut().write_message(RegionEntered {
        spec: grid.spec,
        fallback: false,
    });
    for _ in 0..40 {
        app.update();
        if phase(app) == NavPhase::Flying {
            app.update();
            return;
        }
    }
    panic!("never flying: {:?}", phase(app));
}

fn set_time(app: &mut App, years: f64) {
    app.insert_resource(GlobeTime::at(YearsBp(years)));
}

#[derive(Resource)]
struct FakeJob {
    after: u32,
    ground_m: f32,
    water_m: Option<f32>,
    pending: Option<(RegionRequested, u32)>,
}

fn fake_job(
    mut job: ResMut<FakeJob>,
    mut requests: MessageReader<RegionRequested>,
    active: Option<Res<ActiveRegion>>,
    mut commands: Commands,
    mut changed: MessageWriter<RegionSnapshotChanged>,
    mut generated: MessageWriter<RegionGenerated>,
    mut next: ResMut<NextState<RegionState>>,
) {
    if let Some(&r) = requests
        .read()
        .filter(|r| {
            !matches!(
                r.purpose,
                RequestPurpose::Neighbour | RequestPurpose::Approach
            )
        })
        .last()
    {
        job.pending = Some((r, job.after));
        next.set(RegionState::Generating);
    }
    let (ground, water) = (job.ground_m, job.water_m);
    let Some((r, left)) = job.pending.as_mut() else {
        return;
    };
    if *left > 0 {
        *left -= 1;
        return;
    }
    let mut g = grid(r.era_dir, r.snapshot, ground);
    if let (Some(level), Some(g)) = (water, Arc::get_mut(&mut g)) {
        g.inner.water_level_m_mut().fill(level);
        g.apron.water_level_m_mut().fill(level);
    }
    commands.insert_resource(ActiveRegion {
        grid: g.clone(),
        frame: RegionFrame {
            center: g.spec.center,
        },
    });
    generated.write(RegionGenerated {
        spec: g.spec,
        millis: 1,
        tiles_fetched: 0,
        bytes_fetched: 0,
        frames_fetched: 0,
        fallback: false,
        hydro_wait_ms: 0,
        hydrology: false,
        apron_uses_overview: false,
        historical_biomes: false,
        prep_ms: Default::default(),
    });
    changed.write(RegionSnapshotChanged {
        from: active.map_or(YearsBp(0.0), |a| a.grid.spec.snapshot),
        to: r.snapshot,
        spec: g.spec,
    });
    next.set(RegionState::InRegion);
    job.pending = None;
}

#[derive(Clone, Copy)]
struct Drawn {
    phase: NavPhase,
    flight: GlobeFlight,
    density: f32,
    fly: FlyState,
}

#[derive(Resource, Default)]
struct DrawnFrames(Vec<Drawn>);

fn record_drawn(
    nav: Res<Navigation>,
    flight: Res<GlobeFlightState>,
    density: Res<crate::cloud::CloudDensity>,
    fly: Res<FlyState>,
    cameras: Query<&Camera>,
    mut frames: ResMut<DrawnFrames>,
) {
    if cameras.iter().all(|c| !c.is_active) {
        return;
    }
    frames.0.push(Drawn {
        phase: nav.phase,
        flight: flight.0,
        density: density.0,
        fly: *fly,
    });
}

fn worlds_app() -> App {
    let mut app = nav_app(false);
    app.add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<bevy::render::storage::ShaderBuffer>()
        .init_asset::<crate::terrain::material::TerrainMaterial>()
        .init_resource::<ButtonInput<bevy::input::mouse::MouseButton>>()
        .add_plugins((FlyCameraPlugin, GlobeFlightPlugin))
        .init_resource::<DrawnFrames>()
        .insert_resource(FakeJob {
            after: 3,
            ground_m: 500.0,
            water_m: None,
            pending: None,
        })
        .add_systems(Update, fake_job.in_set(crate::region::RegionSystems))
        .add_systems(Last, record_drawn);
    crate::terrain::add_terrain_systems(&mut app);
    app.world_mut().spawn((
        crate::scene::GlobeCamera,
        Camera::default(),
        Projection::Perspective(PerspectiveProjection {
            aspect_ratio: 16.0 / 9.0,
            ..default()
        }),
        Transform::default(),
        IsDefaultUiCamera,
    ));
    app
}

#[derive(Resource)]
struct FakeNeighbours {
    after: u32,
    fail: bool,
    fallback: bool,
    pending: Option<(RegionRequested, RequestId, u32)>,
    made: Vec<std::sync::Weak<RegionGrid>>,
}

fn fake_neighbours(
    mut job: ResMut<FakeNeighbours>,
    mut requests: MessageReader<RegionRequested>,
    mut cancelled: MessageReader<RegionPreloadCancelRequested>,
    mut pending: ResMut<PendingRegion>,
    mut failed: MessageWriter<RegionOutcome>,
) {
    if cancelled.read().count() > 0 {
        job.pending = None;
        pending.region = None;
    }
    for (r, id) in requests.read_with_id() {
        pending.region = None;
        job.pending =
            (r.purpose == RequestPurpose::Neighbour).then_some((*r, RequestId(id.id), job.after));
    }
    let fail = job.fail;
    let Some((r, id, left)) = job.pending.as_mut() else {
        return;
    };
    if *left > 0 {
        *left -= 1;
        return;
    }
    let (r, id) = (*r, *id);
    job.pending = None;
    if fail {
        failed.write(RegionOutcome {
            id,
            purpose: RequestPurpose::Neighbour,
            result: RegionResult::Failed(crate::region::RegionJobError::GlobeUnavailable),
        });
        return;
    }
    let g = grid(r.era_dir, r.snapshot, HOP_GROUND_M);
    job.made.push(Arc::downgrade(&g));
    pending.region = Some(ActiveRegion {
        frame: RegionFrame {
            center: g.spec.center,
        },
        grid: g,
    });
    pending.fallback = job.fallback;
}

fn hop_app(after: u32, fail: bool, x_m: f32) -> (App, std::sync::Weak<RegionGrid>) {
    let mut app = worlds_app();
    app.insert_resource(FakeNeighbours {
        after,
        fail,
        fallback: false,
        pending: None,
        made: Vec::new(),
    })
    .add_systems(Update, fake_neighbours.in_set(crate::region::RegionSystems));
    let g = grid(alps(), YearsBp(0.0), HOP_GROUND_M);
    let weak = Arc::downgrade(&g);
    enter(&mut app, &g);
    drop(g);
    *app.world_mut().resource_mut::<FlyState>() = FlyState {
        pos_m: DVec3::new(f64::from(x_m), f64::from(HOP_GROUND_M + HOP_AGL_M), 0.0),
        yaw: -std::f32::consts::FRAC_PI_2,
        ..default()
    };
    app.world_mut()
        .resource_mut::<crate::flight_input::Throttles>()
        .set(1.0, 0.0);
    (app, weak)
}

#[path = "navigation_resume.rs"]
mod resume;

#[test]
fn the_captions_are_narrative_and_the_fallback_notice_is_the_ui_font() {
    use crate::scene::fonts::{FontRole, font_of};
    let mut app = nav_app(false);
    app.update();
    let narrative = FontSource::Handle(FontRole::Narrative.handle());
    assert_eq!(font_of(&mut app, CAPTION_TEXT), narrative);
    let world = app.world_mut();
    let line: Vec<FontSource> = world
        .query_filtered::<&TextFont, With<ReconstructLineText>>()
        .iter(world)
        .map(|f| f.font.clone())
        .collect();
    assert_eq!(line, vec![narrative; 2]);
    assert_eq!(
        font_of(&mut app, FALLBACK_NOTICE_TEXT),
        FontSource::Handle(FontRole::Ui.handle())
    );
}

/// The text the line shows, when it does.
fn shown_line(app: &mut App) -> Option<String> {
    let world = app.world_mut();
    let mut nodes = world.query_filtered::<&Node, With<ReconstructLine>>();
    let shown = nodes.single(world).unwrap().display == Display::Flex;
    shown.then(|| {
        let mut phrases = [""; 2];
        for (part, text) in world.query::<(&ReconstructLineText, &Text)>().iter(world) {
            let index = match part {
                ReconstructLineText::Lead => 0,
                ReconstructLineText::Date => 1,
            };
            phrases[index] = &text.0;
        }
        phrases.join(" ")
    })
}

#[test]
fn a_snapshot_change_hold_shows_the_new_age() {
    let mut app = nav_app(false);
    // The region is 4 s (40 frames) coming.
    app.insert_resource(FakeJob {
        after: 40,
        ground_m: 900.0,
        water_m: None,
        pending: None,
    })
    .add_systems(Update, fake_job.in_set(crate::region::RegionSystems));
    enter(&mut app, &grid(RenderDir(ON_PLATE), YearsBp(0.0), 500.0));
    set_time(&mut app, 100e6);
    let mut lines = Vec::new();
    for _ in 0..100 {
        app.update();
        let p = phase(&app);
        let notices = app.world().resource::<NavigationNotices>();
        if notices.age.is_some() {
            assert_eq!(
                notices.motion,
                ReconstructionMotion::TimeTravelFrom(YearsBp(0.0))
            );
        }
        lines.push((
            matches!(p, NavPhase::ChangingSnapshot { placed: false, .. }),
            shown_line(&mut app),
        ));
        if p == NavPhase::Flying && lines.iter().any(|(held, _)| *held) && lines.len() > 20 {
            break;
        }
    }
    let want = reconstruct_text(YearsBp(100e6));
    assert!(want.ends_with("100 million years ago\u{2026}"), "{want}");
    let shown: Vec<_> = lines.iter().filter_map(|(_, l)| l.as_ref()).collect();
    assert!(!shown.is_empty(), "never shown: {lines:?}");
    assert!(shown.iter().all(|l| **l == want), "{shown:?}");
    // Never in the first frames of the hold; always gone by the end.
    assert!(lines[..10].iter().all(|(_, l)| l.is_none()), "{lines:?}");
    assert!(lines.last().unwrap().1.is_none(), "{lines:?}");
}

#[test]
fn a_dive_hold_shows_the_line_in_place_of_the_caption() {
    let mut app = worlds_app();
    app.init_resource::<crate::application::simulation::SimulationTrace>();
    app.insert_resource(FakeJob {
        after: 40,
        ground_m: 500.0,
        water_m: None,
        pending: None,
    });
    app.world_mut().resource_mut::<GlobeFlightState>().0 = GlobeFlight {
        dir: ON_PLATE,
        heading: DVec3::Y,
        altitude_km: DIVE_ALTITUDE_KM,
    };
    let caption = |app: &mut App| {
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Node, With<DescendingCaption>>();
        q.single(world).unwrap().display == Display::Flex
    };
    let mut seen = Vec::new();
    for _ in 0..120 {
        app.update();
        let notices = app.world().resource::<NavigationNotices>();
        if notices.age.is_some() {
            assert_eq!(notices.motion, ReconstructionMotion::Dive);
        }
        seen.push((phase(&app), shown_line(&mut app), caption(&mut app)));
        if phase(&app) == NavPhase::Flying {
            break;
        }
    }
    let trace = app
        .world()
        .resource::<crate::application::simulation::SimulationTrace>();
    assert!(!trace.is_empty() && !trace.truncated);
    assert_eq!(trace.first_divergence(), None);
    let want = reconstruct_text(YearsBp(0.0));
    assert!(want.contains("today"));
    assert!(
        seen.iter().any(|(_, l, _)| l.as_deref() == Some(&want)),
        "{seen:?}"
    );
    // One line at a time: the caption never shows with it, and neither shows once flying.
    assert!(
        seen.iter().all(|(_, l, c)| !(l.is_some() && *c)),
        "{seen:?}"
    );
    let (p, l, c) = seen.last().unwrap();
    assert_eq!((*p, l.as_deref(), *c), (NavPhase::Flying, None, false));
}

#[test]
fn placement_after_a_change_is_clear_of_obstacles() {
    use crate::fly_camera::FLY_RADIUS_M;
    use crate::plants::{PlantMaterial, PlantSettings, add_headless_plant_systems};
    use crate::scatter::ScatterMaterial;
    use crate::scene::PlantView;
    use timefly_core::terrain::LodSettings;
    let grid = boreal();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<PlantMaterial>()
        .init_asset::<ScatterMaterial>();
    add_headless_plant_systems(&mut app);
    add_placement_clearance(&mut app);
    app.insert_resource(PlantSettings::default())
        .insert_resource(ActiveRegion {
            grid: grid.clone(),
            frame: RegionFrame {
                center: grid.spec.center,
            },
        })
        .insert_resource(PlantView {
            grid: grid.clone(),
            settings: LodSettings::region(),
            camera_local_m: DVec3::new(0.0, 304.0, 4.0),
            heading: bevy::math::DVec2::new(0.0, -1.0),
        })
        .insert_resource(FlyState {
            pos_m: DVec3::new(0.0, 302.0, 0.0),
            ..default()
        })
        .init_resource::<GlobeFlightState>();
    // Settle once to find a trunk near the fly (placement is a pure function of the cell, so
    // the same trunks grow after the change).
    let settle = |app: &mut App| {
        for _ in 0..4_000 {
            app.update();
            if app.world().resource::<PlantTiles>().settled() {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("the plant tiles did not settle");
    };
    settle(&mut app);
    let near = app.world().resource::<NearObstacles>().0.clone();
    let trunk = *near
        .iter()
        .find(|o| matches!(o, Obstacle::Capsule { height_m, .. } if *height_m > 4.0))
        .expect("boreal forest grows trunks near the fly");
    // The placement: onto that trunk's axis, 2 m up, with the tiles cleared as a snapshot
    // change clears them (a new grid, the same era's plants).
    let inside = DVec3::new(trunk.xz().x, 302.0, trunk.xz().y);
    let r = f64::from(FLY_RADIUS_M);
    assert!(
        trunk.holds(inside, r),
        "the fixture puts the fly in the trunk"
    );
    let regrown = Arc::new((*grid).clone());
    app.insert_resource(ActiveRegion {
        grid: regrown.clone(),
        frame: RegionFrame {
            center: regrown.spec.center,
        },
    })
    .insert_resource(PlantView {
        grid: regrown.clone(),
        settings: LodSettings::region(),
        camera_local_m: inside + DVec3::new(0.0, 2.0, 4.0),
        heading: bevy::math::DVec2::new(0.0, -1.0),
    });
    app.world_mut().resource_mut::<FlyState>().pos_m = inside;
    app.world_mut().resource_mut::<PlacementClearance>().pending = true;
    // Not lifted before the new tiles settle.
    app.update();
    let tiles = app.world().resource::<PlantTiles>();
    assert!(!tiles.settled() || !tiles.grid().is_some_and(|g| Arc::ptr_eq(g, &regrown)));
    assert_eq!(
        app.world().resource::<FlyState>().pos_m,
        inside,
        "lifted too early"
    );
    settle(&mut app);
    app.update();
    let fly = app.world().resource::<FlyState>().pos_m;
    let near = app.world().resource::<NearObstacles>().0.clone();
    assert!(
        near.contains(&trunk),
        "the regrown tiles hold the same trunk"
    );
    for o in &near {
        assert!(!o.holds(fly, r), "{fly} is inside {o:?}");
    }
    assert!(fly.y > trunk.top_m(), "lifted over the trunk: {fly}");
    assert!(!app.world().resource::<PlacementClearance>().pending);
}

#[test]
fn the_region_bench_path_never_triggers_a_hop() {
    let dt = 1.0 / 60.0;
    for (g, ground) in bench_grounds().iter().enumerate() {
        let surface = |x: f32, z: f32| ground(x, z).max(0.0);
        let path = BenchPath::plan(ground, surface);
        let samples: Vec<_> = (0..=(SCRIPT_SECS / dt) as u32)
            .map(|k| path.at(k as f32 * dt, surface))
            .collect();
        for (k, w) in samples.windows(2).enumerate() {
            let xz = |f: &FlyState| f.pos_m.xz().as_vec2();
            let p = xz(&w[1]);
            let v = (p - xz(&w[0])) / dt;
            // Native and web (minor 2: the web's `?region-bench` must not preload either).
            for gen_s in [EXPECTED_GEN_S_NATIVE, EXPECTED_GEN_S_WEB] {
                assert!(
                    !should_preload(p, v, v.length(), gen_s as f32),
                    "ground {g}, {:.2} s, {gen_s} s generation: at {p} moving {v}",
                    (k + 1) as f32 * dt
                );
            }
        }
    }
}

/// Spec §6 "Holding", in the shell: a hop held at full cover never shows "Descending..." (a
/// hop descends nowhere; the owner, 2026-12-14). Its own line takes the caption's place from
/// `CAPTION_DELAY_S` ([`a_hop_hold_shows_the_line_too`]).
#[test]
fn a_long_hop_hold_shows_no_descending_caption() {
    // 1 km short of the edge, so the hold starts within a second; the neighbour is ready 4 s
    // (40 updates) after it is asked for.
    let (mut app, _) = hop_app(40, false, EDGE_M - 1_000.0);
    let shown = |app: &mut App| {
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Node, With<DescendingCaption>>();
        q.single(world).unwrap().display == Display::Flex
    };
    let mut seen = Vec::new();
    for _ in 0..200 {
        app.update();
        let p = phase(&app);
        seen.push((p.hop_hold_s(), swapped(&p), shown(&mut app)));
        if p == NavPhase::Flying && seen.iter().any(|(_, sw, _)| *sw) {
            break;
        }
    }
    let held: Vec<_> = seen.iter().filter_map(|&(h, _, s)| Some((h?, s))).collect();
    assert!(
        held.iter().any(|&(h, _)| h > 2.0),
        "the hold never lasted: {seen:?}"
    );
    assert!(seen.iter().all(|&(_, _, s)| !s), "{seen:?}");
    assert_eq!(phase(&app), NavPhase::Flying);
}

/// Task 13b: a hop that holds for its neighbour shows the centred line from 1 s into the hold
/// (where "Descending..." would be), and not once the hop has swapped. The date holds through a hop, so the line is the
/// hop's own ("Charting the land ahead…"), never "Reconstructing the world as it was…".
#[test]
fn a_hop_hold_shows_the_line_too() {
    let (mut app, _) = hop_app(40, false, EDGE_M - 1_000.0);
    let mut seen = Vec::new();
    for _ in 0..200 {
        app.update();
        let p = phase(&app);
        let notices = app.world().resource::<NavigationNotices>();
        if notices.age.is_some() {
            assert_eq!(notices.motion, ReconstructionMotion::Hop);
        }
        seen.push((p.hop_hold_s(), swapped(&p), shown_line(&mut app)));
        if p == NavPhase::Flying && seen.iter().any(|(_, sw, _)| *sw) {
            break;
        }
    }
    let want = hop_text();
    assert_eq!(want, "Charting the land ahead\u{2026}");
    assert!(!want.contains("Reconstructing"), "{want}");
    let held: Vec<_> = seen
        .iter()
        .filter_map(|(h, _, l)| Some(((*h)?, l)))
        .collect();
    assert!(held.iter().any(|&(h, _)| h > 2.0), "{seen:?}");
    for (h, l) in held {
        // Exactly at the delay it may go either way (the frame's step lands there).
        if (f64::from(h) - CAPTION_DELAY_S).abs() > 1e-3 {
            let expected = (f64::from(h) > CAPTION_DELAY_S).then_some(&want);
            assert_eq!(l.as_ref(), expected, "held {h} s");
        }
    }
    assert!(
        seen.iter()
            .filter(|(_, sw, _)| *sw)
            .all(|(_, _, l)| l.is_none()),
        "{seen:?}"
    );
}

/// The final review: a neighbour with missing tiles falls back without a word (only timeouts
/// fail a neighbour), and its `RegionGenerated` came at the preload, so the fallback notice
/// never showed after a hop. The swap's `RegionEntered` carries the fallback, and the notice
/// shows once the neighbour is on screen; a neighbour that did not fall back shows none.
#[test]
fn a_fallback_neighbour_shows_the_notice_after_the_swap() {
    for fallback in [true, false] {
        let (mut app, _) = hop_app(5, false, EDGE_M - 10_000.0);
        app.world_mut().resource_mut::<FakeNeighbours>().fallback = fallback;
        let shown = |app: &mut App| {
            let world = app.world_mut();
            let mut q = world.query_filtered::<&Node, With<FallbackNotice>>();
            q.single(world).unwrap().display == Display::Flex
        };
        let mut before_swap = false;
        for _ in 0..600 {
            app.update();
            if swapped(&phase(&app)) {
                break;
            }
            before_swap |= shown(&mut app);
        }
        assert!(swapped(&phase(&app)), "never swapped");
        assert!(!before_swap, "shown before the swap");
        // Within a frame or two of the swap, and for FALLBACK_NOTICE_S.
        let mut frames = Vec::new();
        for _ in 0..((FALLBACK_NOTICE_S + 1.0) / STEP.as_secs_f64()) as usize {
            app.update();
            frames.push(shown(&mut app));
        }
        if fallback {
            assert!(frames[..2].iter().any(|&s| s), "{frames:?}");
            assert!(!frames.last().unwrap(), "{frames:?}");
        } else {
            assert!(frames.iter().all(|&s| !s), "{frames:?}");
        }
    }
}
