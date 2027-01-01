//! The globe (spec §7.1): a fixed geographic sphere for the recent path, rigid plates
//! (level-of-detail patches) over an ocean shell for deep time, and a crossfade between the two
//! across the bridge.
//!
//! Rendering modes follow the frame selection. `Recent` and `Deep` draw their globe straight
//! into the globe camera's target. During the `Bridge`, two offscreen cameras render the
//! completed recent and deep globes with the same view, and the globe camera shows their linear
//! crossfade; the atmosphere is drawn once, by the globe camera, in every mode.
//!
//! The systems gather → decide → apply: [`globe_view`], [`selection_change`] and
//! [`next_render_status`] are the pure decisions.

mod build;
#[cfg(not(target_arch = "wasm32"))]
pub mod capture;
pub mod clip;
pub mod dive_outline;
pub mod material;
pub mod mesh;
pub mod paint;
pub mod patches;
pub mod political;
pub mod water;

use std::sync::{Arc, Mutex};

use bevy::camera::RenderTarget;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::diagnostic::FrameCount;
use bevy::ecs::world::CommandQueue;
use bevy::light::cluster::ClusterConfig;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_resource::{PipelineCache, TextureFormat};
use bevy::render::storage::ShaderBuffer;
use bevy::render::view::{DebandDither, Tonemapping};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::shader::ShaderCacheError;
use timefly_core::flight::altitudes::GLOBE_MAX_CAMERA_DISTANCE_KM;
use timefly_core::flight::chase::globe_chase_pose;
use timefly_core::globe::{DeepSampling, plate_rotations, source_id_ranks};
use timefly_core::region::coarse::is_present_endpoint;
use timefly_core::surface::{FrameSelection, Timeline};
use tracing::instrument;

use crate::clock::{LoadClock, add_load_clock};
use crate::cloud::{CloudDensity, OPAQUE_FROM};
use crate::data::{GlobeData, GlobeLoadError, GlobeLoadState};
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::diagnostics::{DiagnosticsContext, FirstInteractiveFrame};
use crate::globe_flight::{GlobeFlightState, GlobeLook};
use crate::gpu_table::table;
use crate::night::globe_aurora;
use crate::region::tiles::TileCache;
use crate::scene::CLOUD_LAYER;
use crate::scene::FLY_LAYER;
use crate::scene::fullscreen_triangle;
use crate::terrain::grid_mesh;
use crate::time::GlobeTime;
use material::{
    AtmosphereMaterial, CompositeMaterial, OceanMaterial, PlateMaterial, RecentGlobeMaterial,
    add_globe_shaders, clip_image, list_flags, overview_image, overview_placeholder,
    plate_gpu_data, seam_image, tile_weight_image,
};
use mesh::cube_sphere;
use timefly_core::globe::plate_lod::{
    EraCandidates, EraIndex, FootprintTable, IntervalList, PlateCoverage, footprint_lists,
    seam_weights,
};

use crate::scene::{GlobeCamera, GlobeRenderStatus, GlobeSun, SUN_DIRECTION, edges};
pub use timefly_core::globe::{EARTH_RADIUS_KM, ELEVATION_EXAGGERATION};

/// Render layer of the fixed recent globe.
pub const RECENT_LAYER: usize = 1;
/// Render layer of the plates and the ocean shell.
pub const DEEP_LAYER: usize = 2;
/// Render layer of the bridge crossfade.
pub const COMPOSITE_LAYER: usize = 3;
/// Render layer of the atmosphere (the default layer, seen by every globe camera mode).
pub const ATMOSPHERE_LAYER: usize = 0;

/// Space behind the globe.
pub const SPACE_COLOR: Color = Color::srgb(0.035, 0.04, 0.07);
/// Fallback distance for bridge cameras before syncing to the globe camera.
pub const CAMERA_DISTANCE_KM: f32 = GLOBE_MAX_CAMERA_DISTANCE_KM as f32;

/// Subdivisions of the ocean shell and atmosphere cube-spheres.
const SHELL_SUBDIVISIONS: u32 = 48;
/// Render-world frames with no pending pipeline before the globe counts as interactive.
const CLEAN_FRAMES_FOR_INTERACTIVE: u32 = 3;

/// Which globe the selection shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum GlobeMode {
    Recent,
    Deep,
    Bridge,
}

/// An ICE-6G_C bracket on the fixed recent globe.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RecentSampling {
    /// `[younger, older]` frame indices.
    pub frames: [usize; 2],
    pub older_weight: f64,
}

/// What the globe shows at an age: the decision behind every material and camera update.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GlobeView {
    pub mode: GlobeMode,
    pub recent: Option<RecentSampling>,
    pub deep: Option<DeepSampling>,
    /// The crossfade weight of the deep view (0 recent only, 1 deep only).
    pub deep_weight: f64,
}

impl GlobeView {
    /// Frame indices in use, without repeats, younger first.
    pub fn frames(&self) -> Vec<usize> {
        let mut out: Vec<usize> = Vec::new();
        let recent = self.recent.map(|r| r.frames).unwrap_or_default();
        let deep = self.deep.map(|d| d.endpoints.map(|e| e.frame));
        let all = match self.mode {
            GlobeMode::Recent => recent.to_vec(),
            GlobeMode::Deep => deep.unwrap_or_default().to_vec(),
            GlobeMode::Bridge => [recent[0]]
                .into_iter()
                .chain(deep.unwrap_or_default())
                .collect(),
        };
        for f in all {
            if !out.contains(&f) {
                out.push(f);
            }
        }
        out
    }
}

/// Decides what the globe shows at `age_myr` from the timeline's frame selection.
pub fn globe_view(timeline: &Timeline, age_myr: f64) -> GlobeView {
    match timeline.select_frames(age_myr) {
        FrameSelection::Recent(b) => GlobeView {
            mode: GlobeMode::Recent,
            recent: Some(RecentSampling {
                frames: [b.younger, b.older],
                older_weight: b.older_weight,
            }),
            deep: None,
            deep_weight: 0.0,
        },
        FrameSelection::Deep(d) => GlobeView {
            mode: GlobeMode::Deep,
            recent: None,
            deep: Some(DeepSampling::from_bracket(timeline, age_myr, &d)),
            deep_weight: 1.0,
        },
        FrameSelection::Bridge {
            recent,
            deep,
            deep_weight,
        } => GlobeView {
            mode: GlobeMode::Bridge,
            recent: Some(RecentSampling {
                frames: [recent, recent],
                older_weight: 0.0,
            }),
            deep: Some(DeepSampling::from_bracket(timeline, age_myr, &deep)),
            deep_weight,
        },
    }
}

/// Domain event: the selected frame indices or the bridge state changed.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct FrameSelectionChanged {
    pub mode: GlobeMode,
    pub frames: Vec<usize>,
}

/// The event to emit when the view changes frames or mode; `None` for a weight-only change.
pub fn selection_change(
    previous: Option<&GlobeView>,
    next: &GlobeView,
) -> Option<FrameSelectionChanged> {
    let frames = next.frames();
    let same = previous.is_some_and(|p| p.mode == next.mode && p.frames() == frames);
    (!same).then_some(FrameSelectionChanged {
        mode: next.mode,
        frames,
    })
}

/// What the render world reports about pipeline preparation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderProbeReport {
    /// Render-world frames seen.
    pub frames: u64,
    /// Consecutive frames without a queued or compiling pipeline.
    pub clean_streak: u32,
    /// Pipelines queued, compiling or waiting for shaders in the last frame.
    pub pending: u32,
    /// The first pipeline error (shader or pipeline creation).
    pub error: Option<String>,
}

/// Shared between the main and render worlds.
#[derive(Resource, Clone, Default)]
pub struct RenderProbe(pub Arc<Mutex<RenderProbeReport>>);

impl RenderProbe {
    fn report(&self) -> RenderProbeReport {
        self.0.lock().map(|r| r.clone()).unwrap_or_default()
    }
}

/// Seconds without pipeline progress before GPU preparation counts as failed, on the
/// [`LoadClock`]: a hidden tab or paused page during startup is not a stuck renderer.
pub const GPU_PREPARE_TIMEOUT_SECS: f64 = 30.0;

/// Pipeline preparation progress: the fewest pending pipelines seen and when that last improved.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PrepareProgress {
    pub fewest_pending: Option<u32>,
    pub last_progress_secs: f64,
}

/// Records progress: fewer pending pipelines than ever before (or none) counts.
pub fn track_progress(progress: PrepareProgress, pending: u32, now_secs: f64) -> PrepareProgress {
    if pending == 0
        || progress
            .fewest_pending
            .is_none_or(|fewest| pending < fewest)
    {
        PrepareProgress {
            fewest_pending: Some(pending),
            last_progress_secs: now_secs,
        }
    } else {
        progress
    }
}

/// Decides the next render status. `spawned_at` is the render-probe frame count when the globe
/// was spawned; interactive needs a few render frames since then without pending pipelines.
/// Preparation that makes no progress for [`GPU_PREPARE_TIMEOUT_SECS`] (for example a shader
/// that never loads) fails instead of leaving the loading screen up forever.
pub fn next_render_status(
    current: &GlobeRenderStatus,
    report: &RenderProbeReport,
    spawned_at: u64,
    frame: u32,
    stalled_secs: f64,
) -> GlobeRenderStatus {
    if matches!(
        current,
        GlobeRenderStatus::PreparingGpu | GlobeRenderStatus::Interactive { .. }
    ) && let Some(error) = &report.error
    {
        return GlobeRenderStatus::Failed(format!("globe pipeline failed: {error}"));
    }
    match current {
        GlobeRenderStatus::PreparingGpu => {
            if report.frames > spawned_at + u64::from(CLEAN_FRAMES_FOR_INTERACTIVE)
                && report.clean_streak >= CLEAN_FRAMES_FOR_INTERACTIVE
            {
                GlobeRenderStatus::Interactive { first_frame: frame }
            } else if stalled_secs > GPU_PREPARE_TIMEOUT_SECS {
                GlobeRenderStatus::Failed(format!(
                    "the renderer could not start: {} shader pipelines made no progress for \
                     {GPU_PREPARE_TIMEOUT_SECS:.0} s",
                    report.pending
                ))
            } else {
                current.clone()
            }
        }
        other => other.clone(),
    }
}

/// Switches the globe to the verification view: plates draw their plate index and the
/// ocean shell draws blue (see `material::decode_plate_id`). For headless checks only.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct GlobeDebugView(pub bool);

/// The globe's optional layers near the dive: the era's rivers and lakes ([`water`]) and the
/// handoff paint ([`paint`]), and parts of their cost: the plates' continuous detail
/// (`plate_detail`), the ocean shell's relief on gap land (`gap_relief`) and the rivers among the
/// water (`rivers`). All on in play; the globe bench (`crate::bench::globe`) turns them off in
/// turn to time what each costs.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub struct GlobeFeatures {
    pub water: bool,
    pub paint: bool,
    pub plate_detail: bool,
    pub gap_relief: bool,
    pub rivers: bool,
}

impl Default for GlobeFeatures {
    fn default() -> Self {
        GlobeFeatures {
            water: true,
            paint: true,
            plate_detail: true,
            gap_relief: true,
            rivers: true,
        }
    }
}

impl GlobeFeatures {
    /// The cost probes this turns on, as `GlobeParams::probes` carries them.
    pub fn probe_bits(self) -> u32 {
        let mut bits = 0;
        if !self.plate_detail {
            bits |= material::PROBE_NO_PLATE_DETAIL;
        }
        if !self.gap_relief {
            bits |= material::PROBE_FLAT_GAP_LAND;
        }
        if !self.rivers {
            bits |= material::PROBE_NO_RIVERS;
        }
        bits
    }
}

pub use crate::application::view::{GlobeCameraSync, GlobeExaggeration, GlobeExaggerationSync};

/// An offscreen camera of the bridge, rendering one globe layer.
#[derive(Component)]
pub struct BridgeCamera {
    layer: usize,
}

/// The globe's assets and the last applied view.
#[derive(Resource)]
pub struct GlobeScene {
    plate: Handle<PlateMaterial>,
    ocean: Handle<OceanMaterial>,
    recent: Handle<RecentGlobeMaterial>,
    composite: Handle<CompositeMaterial>,
    atmosphere: Handle<AtmosphereMaterial>,
    plates_buffer: Handle<ShaderBuffer>,
    list_buffer: Handle<ShaderBuffer>,
    lists: Vec<IntervalList>,
    recent_target: Handle<Image>,
    deep_target: Handle<Image>,
    target_size: UVec2,
    sun: Vec3,
    applied_age_myr: Option<f64>,
    applied_debug: bool,
    view: Option<GlobeView>,
    /// The 5′ overview the plate and recent materials sample (a 1 × 1 placeholder until
    /// [`upload_overview`] replaces it).
    overview: Handle<Image>,
    overview_ready: bool,
    /// The tile clipmap's 1′ and 2′ levels and the tiles' weights ([`clip`]).
    clip: [Handle<Image>; 2],
    tile_weights: Handle<Image>,
    /// The recent globe's level-of-detail patches ([`patches`]): their buffer and grid mesh.
    patches: Handle<ShaderBuffer>,
    patch_mesh: Handle<Mesh>,
    /// The plates' patch buffer and where each plate may draw ([`patches::update_plate_patches`]).
    plate_patches: Handle<ShaderBuffer>,
    plate_coverage: PlateCoverage,
    /// Where each plate may lie in era space, and the buffer of its per-age candidates.
    era_index: EraIndex,
    era_plates: Handle<ShaderBuffer>,
    /// Plates in draw order (lowest source ID last).
    plate_order: Vec<timefly_core::geodynamics::PlateIndex>,
    /// The era's rivers and lakes ([`water`]).
    water: water::WaterImages,
    /// The era's region colours for the handoff ([`paint`]).
    paint: paint::PaintImages,
}

impl GlobeScene {
    /// The stop whose handoff paint ([`paint`]) the globe holds, once one is built.
    pub fn paint_stop(&self) -> Option<timefly_core::deep_time::YearsBp> {
        self.paint.stop
    }

    /// The stop whose rivers and lakes ([`water`]) the globe holds, once they are uploaded.
    pub fn water_stop(&self) -> Option<timefly_core::deep_time::YearsBp> {
        self.water.stop
    }
}

/// The plates' footprint data, ready to attach to the scene on the next frame.
#[derive(Resource)]
struct GlobePlateGeometry {
    lists: Vec<IntervalList>,
    table: FootprintTable,
    seams: Vec<f32>,
    coverage: PlateCoverage,
    era_index: EraIndex,
}

/// Scene assets and entities to publish after the graphics status has had a frame to draw.
#[derive(Resource)]
struct PendingGlobeScene(CommandQueue);

/// GPU preparation since the globe spawned: inserted with the [`GlobeScene`] and read by
/// [`track_render_status`] until the globe is interactive or has failed.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
struct GlobePrepare {
    /// The render-probe frame count at the spawn.
    spawned_at: u64,
    /// Wall time for startup logging, independent of the stall timeout.
    started_at: Instant,
    progress: PrepareProgress,
}

/// Spawns and drives the globe once the globe data is ready.
pub struct GlobePlugin;

impl Plugin for GlobePlugin {
    #[tracing::instrument(name = "GlobePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_globe_shaders(&mut app.world_mut().resource_mut::<Assets<Shader>>());
        let probe = RenderProbe::default();
        timefly_materials::globe::register_globe_materials(app);
        app.add_domain_event::<FrameSelectionChanged>()
            .init_resource::<GlobeRenderStatus>()
            .init_resource::<GlobeDebugView>()
            .init_resource::<GlobeFeatures>()
            .init_resource::<GlobeExaggeration>()
            .init_resource::<GlobeFlightState>()
            .init_resource::<paint::SunFollowsDive>()
            .init_resource::<GlobeLook>()
            .init_resource::<clip::GlobeClip>()
            .init_resource::<patches::GlobePatches>()
            .init_resource::<patches::PlatePatches>()
            .init_resource::<patches::PlateSelectionInputs>()
            .init_resource::<crate::region::globe_tiles::GlobeTileWants>()
            .insert_resource(probe.clone())
            .add_systems(Startup, spawn_globe_camera)
            .add_systems(OnEnter(GlobeLoadState::Ready), build_globe_geometry)
            .add_systems(OnEnter(GlobeLoadState::Failed), report_load_failure)
            // Publish after the previous frame drew the graphics status, before asset processing.
            .add_systems(
                First,
                activate_globe.run_if(resource_exists::<PendingGlobeScene>),
            )
            // PreUpdate runs before OnEnter, giving the loading UI a frame between these stages.
            .add_systems(
                PreUpdate,
                assemble_globe.run_if(resource_exists::<GlobePlateGeometry>),
            )
            .add_systems(
                Update,
                (
                    // A region view switches the globe camera off: the globe neither draws nor
                    // follows the time until it is back, then catches up at once.
                    update_globe_view.run_if(globe_camera_active),
                    sync_probes,
                    sync_exaggeration.in_set(GlobeExaggerationSync),
                    upload_overview,
                    sync_detail,
                    water::sync_water.run_if(globe_camera_active),
                    paint::sync_paint.run_if(globe_camera_active),
                    clip::follow_clip,
                    paint::follow_dive_sun,
                    sync_sun,
                    sync_auroras,
                    sync_bridge_cameras.in_set(GlobeCameraSync),
                    patches::update_globe_patches,
                    patches::update_plate_patches,
                    track_render_status,
                )
                    .chain()
                    .run_if(resource_exists::<GlobeScene>),
            );
        add_load_clock(app);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .insert_resource(probe)
                .add_systems(Render, probe_pipelines.in_set(RenderSystems::Cleanup));
        }
    }
}

/// The globe camera's layers when it draws the globe on `layer`: that globe, the atmosphere,
/// the dragonfly and the transition cloud.
pub fn globe_view_layers(layer: usize) -> RenderLayers {
    RenderLayers::from_layers(&[ATMOSPHERE_LAYER, layer, FLY_LAYER, CLOUD_LAYER])
}

/// Whether the globe is on screen: its camera is active (or there is none, in headless runs).
fn globe_camera_active(cameras: Query<&Camera, With<GlobeCamera>>) -> bool {
    cameras.is_empty() || cameras.iter().any(|c| c.is_active)
}

fn spawn_globe_camera(
    mut commands: Commands,
    cameras: Query<(), With<GlobeCamera>>,
    flight: Res<GlobeFlightState>,
    look: Res<GlobeLook>,
) {
    if !cameras.is_empty() {
        return;
    }
    let pose = globe_chase_pose(&flight.0, look.offset_deg);
    commands.spawn((
        Name::new("Globe camera"),
        GlobeCamera,
        Camera3d::default(),
        // No clustered lights in the game; on WebGPU Bevy 0.20 re-creates the cluster buffers
        // every frame and they are never destroyed (ruling R28, `crate::clusters`).
        ClusterConfig::None,
        Camera {
            clear_color: ClearColorConfig::Custom(SPACE_COLOR),
            ..default()
        },
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::from_translation(pose.eye.as_vec3())
            .looking_at(pose.target.as_vec3(), pose.up.as_vec3()),
        globe_view_layers(RECENT_LAYER),
        // The game UI draws over the globe (the bridge cameras render offscreen).
        IsDefaultUiCamera,
        edges(),
    ));
}

/// Whether two projections are the same, so the bridge cameras' projections are written only
/// when the globe camera's changes (a write marks them `Changed` and rebuilds their frusta).
fn same_projection(a: &Projection, b: &Projection) -> bool {
    match (a, b) {
        (Projection::Perspective(a), Projection::Perspective(b)) => {
            a.fov == b.fov && a.aspect_ratio == b.aspect_ratio && a.near == b.near && a.far == b.far
        }
        _ => false,
    }
}

/// An offscreen target for one bridge view, sized like the globe camera's target.
fn bridge_target(size: UVec2) -> Image {
    Image::new_target_texture(
        size.x.max(1),
        size.y.max(1),
        TextureFormat::Rgba8UnormSrgb,
        None,
    )
}

fn build_globe_geometry(
    mut commands: Commands,
    data: Res<GlobeData>,
    mut status: ResMut<GlobeRenderStatus>,
) {
    let started_at = Instant::now();
    let footprints = data.crust.footprints();
    let lists = footprint_lists(footprints);
    let table = FootprintTable::build(footprints, &lists);
    let seams = seam_weights(footprints, &lists);
    let coverage = PlateCoverage::new(footprints, &lists);
    let era_index = EraIndex::new(footprints, &lists);
    info!(
        startup_stage = "plate footprint tables",
        elapsed_ms = started_at.elapsed().as_millis(),
        table_words = table.words.len(),
        interval_lists = lists.lists.len(),
        "plate footprints prepared"
    );
    commands.insert_resource(GlobePlateGeometry {
        lists: lists.lists,
        table,
        seams,
        coverage,
        era_index,
    });
    *status = GlobeRenderStatus::SettingUpScene;
}

#[instrument(level = "debug", skip_all, fields(cube_size = data.cube_size))]
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn assemble_globe(
    mut commands: Commands,
    data: Res<GlobeData>,
    mut geometry: ResMut<GlobePlateGeometry>,
    meshes: Res<Assets<Mesh>>,
    images: Res<Assets<Image>>,
    buffers: Res<Assets<ShaderBuffer>>,
    plates_m: Res<Assets<PlateMaterial>>,
    oceans_m: Res<Assets<OceanMaterial>>,
    recents_m: Res<Assets<RecentGlobeMaterial>>,
    composites_m: Res<Assets<CompositeMaterial>>,
    atmospheres_m: Res<Assets<AtmosphereMaterial>>,
    mut status: ResMut<GlobeRenderStatus>,
) {
    let started_at = Instant::now();
    let mut pending = CommandQueue::default();
    let mut scene = commands.rebound_to(&mut pending);
    let crust = &data.crust;
    let geometry = &mut *geometry;
    let sun = SUN_DIRECTION.normalize();
    let first = data.frame_image(0).clone();
    let view = globe_view(&data.timeline, 0.0);
    let deep = view.deep.unwrap_or_else(|| {
        DeepSampling::single_frame(&data.timeline, data.timeline.bridge_frame_index(), 0.0, 0.0)
    });
    let plates_buffer = queue_scene_asset(
        &mut scene,
        &buffers,
        ShaderBuffer::from(plate_gpu_data(crust, &deep)),
    );
    let ages = [
        deep.age_myr,
        deep.source_ages_myr()[0],
        deep.source_ages_myr()[1],
    ];
    let list_buffer = queue_scene_asset(
        &mut scene,
        &buffers,
        ShaderBuffer::from(list_flags(&geometry.lists, ages)),
    );
    let deep_image = data.frame_image(deep.endpoints[0].frame).clone();
    let overview = queue_scene_asset(&mut scene, &images, overview_placeholder());
    let clip = [(); 2].map(|_| queue_scene_asset(&mut scene, &images, clip_image(&[])));
    let tile_weights = queue_scene_asset(&mut scene, &images, tile_weight_image(&[]));
    let recent_target = queue_scene_asset(&mut scene, &images, bridge_target(UVec2::ONE));
    let deep_target = queue_scene_asset(&mut scene, &images, bridge_target(UVec2::ONE));
    let patch_buffer = queue_scene_asset(&mut scene, &buffers, patches::patch_buffer());
    let plate_patch_buffer = queue_scene_asset(&mut scene, &buffers, patches::plate_patch_buffer());
    let footprint_buffer = queue_scene_asset(
        &mut scene,
        &buffers,
        ShaderBuffer::from(std::mem::take(&mut geometry.table.words)),
    );
    let seams = queue_scene_asset(
        &mut scene,
        &images,
        seam_image(&geometry.seams, crust.footprints().cube_size),
    );
    // Written per age by update_globe_view; until then no era cell lists a plate.
    let era_plates = queue_scene_asset(
        &mut scene,
        &buffers,
        ShaderBuffer::from(EraCandidates::empty().words),
    );
    let water = water::placeholder_images(|image| queue_scene_asset(&mut scene, &images, image));
    let paint =
        paint::PaintImages::placeholder(|image| queue_scene_asset(&mut scene, &images, image));

    // `globe.wesl` has the layers' order.
    #[cfg(feature = "webgl")]
    scene.insert_resource(crate::gpu_table::TableStack(vec![
        plate_patch_buffer.clone(),
        plates_buffer.clone(),
        list_buffer.clone(),
        footprint_buffer.clone(),
        era_plates.clone(),
    ]));
    let plate = queue_scene_asset(
        &mut scene,
        &plates_m,
        PlateMaterial {
            params: material::globe_params_deep(&deep, data.cube_size, sun),
            younger: deep_image.clone(),
            older: deep_image.clone(),
            plates: plates_buffer.clone(),
            list_flags: list_buffer.clone(),
            overview: overview.clone(),
            clip_fine: clip[0].clone(),
            clip_coarse: clip[1].clone(),
            tile_weights: tile_weights.clone(),
            patches: table(&plate_patch_buffer),
            footprints: footprint_buffer,
            seams,
            era_plates: era_plates.clone(),
            lakes: water.lakes.clone(),
            river_index: water.river_index.clone(),
            river_points: water.river_points.clone(),
            paint: paint.cube.clone(),
        },
    );
    let ocean = queue_scene_asset(
        &mut scene,
        &oceans_m,
        OceanMaterial {
            params: material::globe_params_deep(&deep, data.cube_size, sun),
            younger: deep_image.clone(),
            older: deep_image,
            lakes: water.lakes.clone(),
            river_index: water.river_index.clone(),
            river_points: water.river_points.clone(),
            paint: paint.cube.clone(),
        },
    );
    let recent = queue_scene_asset(
        &mut scene,
        &recents_m,
        RecentGlobeMaterial {
            params: material::globe_params_recent(0.0, data.cube_size, sun),
            younger: first.clone(),
            present: first.clone(),
            older: first,
            overview: overview.clone(),
            clip_fine: clip[0].clone(),
            clip_coarse: clip[1].clone(),
            tile_weights: tile_weights.clone(),
            patches: table(&patch_buffer),
            lakes: water.lakes.clone(),
            river_index: water.river_index.clone(),
            river_points: water.river_points.clone(),
            paint: paint.cube.clone(),
        },
    );
    let composite = queue_scene_asset(
        &mut scene,
        &composites_m,
        CompositeMaterial {
            params: material::globe_params_composite(0.0, sun),
            recent_view: recent_target.clone(),
            deep_view: deep_target.clone(),
        },
    );
    let atmosphere = queue_scene_asset(
        &mut scene,
        &atmospheres_m,
        AtmosphereMaterial {
            params: material::globe_params_atmosphere(sun),
            aurora: globe_aurora(timefly_core::deep_time::YearsBp(0.0), sun),
        },
    );

    // The recent globe and the plates are drawn by `patches`' pools, spawned once the camera has
    // a selection.
    let patch_mesh = queue_scene_asset(
        &mut scene,
        &meshes,
        grid_mesh(timefly_core::globe::lod::GLOBE_PATCH_QUADS),
    );
    let shell = queue_scene_asset(
        &mut scene,
        &meshes,
        cube_sphere(SHELL_SUBDIVISIONS).to_mesh(),
    );
    let composite_mesh = queue_scene_asset(&mut scene, &meshes, fullscreen_triangle());
    scene.spawn((
        Name::new("Ocean shell"),
        Mesh3d(shell.clone()),
        MeshMaterial3d(ocean.clone()),
        Transform::IDENTITY,
        NoFrustumCulling,
        RenderLayers::layer(DEEP_LAYER),
    ));
    scene.spawn((
        Name::new("Bridge composite"),
        Mesh3d(composite_mesh),
        MeshMaterial3d(composite.clone()),
        Transform::IDENTITY,
        NoFrustumCulling,
        RenderLayers::layer(COMPOSITE_LAYER),
    ));
    scene.spawn((
        Name::new("Atmosphere"),
        Mesh3d(shell),
        MeshMaterial3d(atmosphere.clone()),
        Transform::IDENTITY,
        NoFrustumCulling,
        RenderLayers::layer(ATMOSPHERE_LAYER),
    ));
    scene.spawn((
        Name::new("Sun"),
        GlobeSun,
        DirectionalLight {
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(sun).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    // The bridge cameras render during warm-up too, so every globe pipeline is compiled before
    // the globe counts as interactive.
    for (order, layer, target) in [
        (-2, RECENT_LAYER, recent_target.clone()),
        (-1, DEEP_LAYER, deep_target.clone()),
    ] {
        scene.spawn((
            Name::new("Bridge camera"),
            BridgeCamera { layer },
            Camera3d::default(),
            // Clustering unused; leaks per-frame buffers on WebGPU (ruling R28).
            ClusterConfig::None,
            Camera {
                order,
                is_active: true,
                clear_color: ClearColorConfig::Custom(SPACE_COLOR),
                ..default()
            },
            RenderTarget::Image(target.into()),
            Tonemapping::None,
            DebandDither::Disabled,
            Transform::from_xyz(0.0, 0.0, CAMERA_DISTANCE_KM).looking_at(Vec3::ZERO, Vec3::Y),
            RenderLayers::layer(layer),
            crate::scene::offscreen_edges(),
        ));
    }
    scene.insert_resource(GlobeScene {
        plate,
        ocean,
        recent,
        composite,
        atmosphere,
        plates_buffer,
        list_buffer,
        lists: std::mem::take(&mut geometry.lists),
        recent_target,
        deep_target,
        target_size: UVec2::ONE,
        sun,
        applied_age_myr: None,
        applied_debug: false,
        view: None,
        overview,
        overview_ready: false,
        clip,
        tile_weights,
        patches: patch_buffer,
        patch_mesh,
        plate_patches: plate_patch_buffer,
        plate_coverage: std::mem::take(&mut geometry.coverage),
        era_index: std::mem::take(&mut geometry.era_index),
        era_plates,
        plate_order: patches::plate_draw_order(&source_id_ranks(crust.rotations())),
        water,
        paint,
    });
    commands.remove_resource::<GlobePlateGeometry>();
    commands.insert_resource(PendingGlobeScene(pending));
    *status = GlobeRenderStatus::WaitingForGraphics;
    info!(
        startup_stage = "scene setup",
        elapsed_ms = started_at.elapsed().as_millis(),
        "globe scene assembled"
    );
}

fn queue_scene_asset<A: Asset>(commands: &mut Commands, assets: &Assets<A>, asset: A) -> Handle<A> {
    let handle = assets.reserve_handle();
    let reserved = handle.clone();
    commands.queue(move |world: &mut World| {
        world
            .resource_mut::<Assets<A>>()
            .insert(reserved.id(), asset)
            .expect("the scene still holds the reserved asset handle");
    });
    handle
}

fn activate_globe(
    mut commands: Commands,
    mut pending: ResMut<PendingGlobeScene>,
    probe: Res<RenderProbe>,
    clock: Res<LoadClock>,
    mut status: ResMut<GlobeRenderStatus>,
) {
    commands.append(&mut pending.0);
    commands.remove_resource::<PendingGlobeScene>();
    commands.insert_resource(GlobePrepare {
        spawned_at: probe.report().frames,
        started_at: Instant::now(),
        progress: PrepareProgress {
            fewest_pending: None,
            last_progress_secs: clock.elapsed_s,
        },
    });
    *status = GlobeRenderStatus::PreparingGpu;
}

fn report_load_failure(error: Option<Res<GlobeLoadError>>, mut status: ResMut<GlobeRenderStatus>) {
    let message = error.map_or_else(
        || "the globe data failed to load".to_string(),
        |e| e.to_string(),
    );
    *status = GlobeRenderStatus::Failed(message);
}

/// The bench's cost probes ([`GlobeFeatures::probe_bits`]) on the plate and ocean materials,
/// touched only when they change (update_globe_view rebuilds the parameters without them).
fn sync_probes(
    features: Res<GlobeFeatures>,
    scene: Res<GlobeScene>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut oceans_m: ResMut<Assets<OceanMaterial>>,
) {
    let bits = features.probe_bits();
    if plates_m
        .get(&scene.plate)
        .is_some_and(|m| m.params.probes() != bits)
        && let Some(mut m) = plates_m.get_mut(&scene.plate)
    {
        m.params = m.params.with_probes(bits);
    }
    if oceans_m
        .get(&scene.ocean)
        .is_some_and(|m| m.params.probes() != bits)
        && let Some(mut m) = oceans_m.get_mut(&scene.ocean)
    {
        m.params = m.params.with_probes(bits);
    }
}

/// Applies the view for the current age; does nothing while the age is unchanged.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn update_globe_view(
    time: Res<GlobeTime>,
    data: Res<GlobeData>,
    mut scene: ResMut<GlobeScene>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut oceans_m: ResMut<Assets<OceanMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
    mut composites_m: ResMut<Assets<CompositeMaterial>>,
    mut atmospheres_m: ResMut<Assets<AtmosphereMaterial>>,
    debug: Res<GlobeDebugView>,
    mut changes: MessageWriter<FrameSelectionChanged>,
    context: Option<ResMut<DiagnosticsContext>>,
    mut plate_inputs: ResMut<patches::PlateSelectionInputs>,
) {
    let age_myr = time.years().myr();
    if scene.applied_age_myr == Some(age_myr)
        && scene.applied_debug == debug.0
        && !data.is_changed()
    {
        return;
    }
    let view = globe_view(&data.timeline, age_myr);
    let sun = scene.sun;
    let dbg = debug.0;
    if let Some(mut m) = atmospheres_m.get_mut(&scene.atmosphere) {
        m.params = m.params.with_debug(dbg);
    }
    if let Some(r) = view.recent {
        apply_recent(&mut recents_m, &scene, &data, r, dbg);
    }
    plate_inputs.view = view.deep.map(|deep| {
        apply_deep(&mut plates_m, &mut oceans_m, &scene, &data, &deep, dbg);
        upload_plates(&mut buffers, &scene, &data, &deep)
    });
    plate_inputs.version += 1;
    if let Some(mut m) = composites_m.get_mut(&scene.composite) {
        m.params = material::globe_params_composite(view.deep_weight, sun).with_debug(dbg);
    }
    note_selection_change(scene.view.as_ref(), &view, context, &mut changes);
    scene.applied_age_myr = Some(age_myr);
    scene.applied_debug = dbg;
    scene.view = Some(view);
}

/// Points the recent globe at the era's two frames `r` (its water and paint stay as their systems
/// last set them).
fn apply_recent(
    recents_m: &mut Assets<RecentGlobeMaterial>,
    scene: &GlobeScene,
    data: &GlobeData,
    r: RecentSampling,
    dbg: bool,
) {
    if let Some(mut m) = recents_m.get_mut(&scene.recent) {
        m.params = material::globe_params_recent(r.older_weight, data.cube_size, scene.sun)
            .with_debug(dbg)
            .keeping_live(&m.params);
        m.younger = data.frame_image(r.frames[0]).clone();
        m.older = data.frame_image(r.frames[1]).clone();
    }
}

/// Points the plate and ocean surfaces at the deep view's two frames.
fn apply_deep(
    plates_m: &mut Assets<PlateMaterial>,
    oceans_m: &mut Assets<OceanMaterial>,
    scene: &GlobeScene,
    data: &GlobeData,
    deep: &DeepSampling,
    dbg: bool,
) {
    let params = material::globe_params_deep(deep, data.cube_size, scene.sun).with_debug(dbg);
    let [young, old] = deep.endpoints.map(|e| data.frame_image(e.frame).clone());
    if let Some(mut m) = plates_m.get_mut(&scene.plate) {
        m.params = params.keeping_live(&m.params);
        m.younger = young.clone();
        m.older = old.clone();
    }
    if let Some(mut m) = oceans_m.get_mut(&scene.ocean) {
        m.params = params.keeping_live(&m.params);
        m.younger = young;
        m.older = old;
    }
}

/// Uploads the deep view's plates, interval flags and era candidates; the plate view the
/// patches select with.
fn upload_plates(
    buffers: &mut Assets<ShaderBuffer>,
    scene: &GlobeScene,
    data: &GlobeData,
    deep: &DeepSampling,
) -> patches::PlateView {
    let [source_young, source_old] = deep.source_ages_myr();
    let flags = list_flags(&scene.lists, [deep.age_myr, source_young, source_old]);
    if let Some(mut b) = buffers.get_mut(&scene.plates_buffer) {
        *b = ShaderBuffer::from(plate_gpu_data(&data.crust, deep));
    }
    if let Some(mut b) = buffers.get_mut(&scene.list_buffer) {
        *b = ShaderBuffer::from(flags);
    }
    let rotations = data.crust.rotations();
    let current = (0..rotations.plate_ids.len() as u32)
        .map(|p| {
            plate_rotations(rotations, timefly_core::geodynamics::PlateIndex(p), deep)
                .current
                .map(Quat::normalize)
        })
        .collect::<Vec<_>>();
    let age = scene.plate_coverage.at_age(&scene.lists, deep.age_myr);
    if let Some(mut b) = buffers.get_mut(&scene.era_plates) {
        *b = ShaderBuffer::from(scene.era_index.candidates(&age, &current).words);
    }
    patches::PlateView {
        order: scene.plate_order.clone(),
        current,
        age,
    }
}

/// Announces a change of the frames in use from `old` to `view`, noting it for diagnostics.
fn note_selection_change(
    old: Option<&GlobeView>,
    view: &GlobeView,
    context: Option<ResMut<DiagnosticsContext>>,
    changes: &mut MessageWriter<FrameSelectionChanged>,
) {
    if let Some(change) = selection_change(old, view) {
        if let Some(mut context) = context {
            context.frame_selection = Some(format!("{:?} {:?}", change.mode, change.frames));
        }
        changes.write(change);
    }
}

/// Copies [`GlobeExaggeration`] into the surfaces' `shape.y`, writing only a material whose
/// value differs (a write re-uploads it).
fn sync_exaggeration(
    exaggeration: Res<GlobeExaggeration>,
    scene: Res<GlobeScene>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut oceans_m: ResMut<Assets<OceanMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
) {
    let e = exaggeration.0;
    if plates_m
        .get(&scene.plate)
        .is_some_and(|m| m.params.shape.y != e)
        && let Some(mut m) = plates_m.get_mut(&scene.plate)
    {
        m.params.shape.y = e;
    }
    if oceans_m
        .get(&scene.ocean)
        .is_some_and(|m| m.params.shape.y != e)
        && let Some(mut m) = oceans_m.get_mut(&scene.ocean)
    {
        m.params.shape.y = e;
    }
    if recents_m
        .get(&scene.recent)
        .is_some_and(|m| m.params.shape.y != e)
        && let Some(mut m) = recents_m.get_mut(&scene.recent)
    {
        m.params.shape.y = e;
    }
}

/// Binds the 5′ overview to the plate and recent materials once the region loader has it
/// (`TileCache`, loaded when the globe is ready), for the globe's continuous detail.
fn upload_overview(
    tiles: Option<Res<TileCache>>,
    mut scene: ResMut<GlobeScene>,
    mut images: ResMut<Assets<Image>>,
) {
    if scene.overview_ready {
        return;
    }
    let Some(grid) = tiles.as_ref().and_then(|t| t.overview()) else {
        return;
    };
    let Some(image) = overview_image(grid) else {
        warn!("the overview is not a 16-bit lat-lon grid; the globe keeps its frames' detail");
        scene.overview_ready = true;
        return;
    };
    if let Some(mut slot) = images.get_mut(&scene.overview) {
        *slot = image;
        scene.overview_ready = true;
        info!(
            width = grid.width,
            height = grid.height,
            "globe detail reads the overview"
        );
    }
}

/// The deep endpoints that read present-day ETOPO, as `GlobeParams.detail.y` bits.
fn etopo_endpoints(timeline: &Timeline, deep: Option<&DeepSampling>) -> u32 {
    deep.map_or(0, |d| {
        (0..2)
            .filter(|&e| is_present_endpoint(timeline, d.endpoints[e].frame))
            .fold(0, |bits, e| bits | (1 << e))
    })
}

/// Copies the continuous detail's inputs into the plate and recent materials, writing only a
/// material whose value differs (the view for the age rebuilds their parameters).
fn sync_detail(
    data: Res<GlobeData>,
    scene: Res<GlobeScene>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
    images: Res<Assets<Image>>,
) {
    // The overview counts once its image is in place (a failed upload leaves the placeholder).
    let ready = scene.overview_ready && images.get(&scene.overview).is_some_and(|i| i.width() > 1);
    let bits = etopo_endpoints(
        &data.timeline,
        scene.view.as_ref().and_then(|v| v.deep.as_ref()),
    );
    if let Some(m) = plates_m.get(&scene.plate)
        && m.params.detail != m.params.with_detail(ready, bits).detail
        && let Some(mut m) = plates_m.get_mut(&scene.plate)
    {
        m.params = m.params.with_detail(ready, bits);
    }
    if let Some(m) = recents_m.get(&scene.recent)
        && m.params.detail != m.params.with_detail(ready, 0).detail
        && let Some(mut m) = recents_m.get_mut(&scene.recent)
    {
        m.params = m.params.with_detail(ready, 0);
    }
}

/// Test support: a [`GlobeScene`] with real surface materials (and placeholders for the rest)
/// and [`sync_exaggeration`], without the render plugins or globe data. Returns the plate,
/// ocean and recent material handles.
#[cfg(test)]
pub(crate) fn add_exaggeration_test_scene(
    app: &mut App,
) -> (
    Handle<PlateMaterial>,
    Handle<OceanMaterial>,
    Handle<RecentGlobeMaterial>,
) {
    app.init_asset::<PlateMaterial>()
        .init_asset::<OceanMaterial>()
        .init_asset::<RecentGlobeMaterial>()
        .init_resource::<GlobeExaggeration>()
        .add_systems(
            Update,
            sync_exaggeration
                .in_set(GlobeExaggerationSync)
                .run_if(resource_exists::<GlobeScene>),
        );
    let sun = SUN_DIRECTION;
    let params = material::globe_params_recent(0.0, 64, sun);
    let world = app.world_mut();
    let plate = world
        .resource_mut::<Assets<PlateMaterial>>()
        .add(PlateMaterial {
            params,
            younger: default(),
            older: default(),
            plates: default(),
            list_flags: default(),
            overview: default(),
            clip_fine: default(),
            clip_coarse: default(),
            tile_weights: default(),
            patches: default(),
            footprints: default(),
            seams: default(),
            era_plates: default(),
            lakes: default(),
            river_index: default(),
            river_points: default(),
            paint: default(),
        });
    let ocean = world
        .resource_mut::<Assets<OceanMaterial>>()
        .add(OceanMaterial {
            params,
            younger: default(),
            older: default(),
            lakes: default(),
            river_index: default(),
            river_points: default(),
            paint: default(),
        });
    let recent = world
        .resource_mut::<Assets<RecentGlobeMaterial>>()
        .add(RecentGlobeMaterial {
            params,
            younger: default(),
            older: default(),
            present: default(),
            overview: default(),
            clip_fine: default(),
            clip_coarse: default(),
            tile_weights: default(),
            patches: default(),
            lakes: default(),
            river_index: default(),
            river_points: default(),
            paint: default(),
        });
    world.insert_resource(GlobeScene {
        plate: plate.clone(),
        ocean: ocean.clone(),
        recent: recent.clone(),
        composite: default(),
        atmosphere: default(),
        plates_buffer: default(),
        list_buffer: default(),
        lists: Vec::new(),
        recent_target: default(),
        deep_target: default(),
        target_size: UVec2::ONE,
        sun,
        applied_age_myr: None,
        applied_debug: false,
        view: None,
        overview: default(),
        overview_ready: false,
        clip: default(),
        tile_weights: default(),
        patches: default(),
        patch_mesh: default(),
        plate_patches: default(),
        plate_coverage: default(),
        era_index: default(),
        era_plates: default(),
        plate_order: Vec::new(),
        water: default(),
        paint: default(),
    });
    (plate, ocean, recent)
}

/// Copies the sun light's direction into the materials when the light moves.
fn sync_sun(
    lights: Query<&GlobalTransform, (With<GlobeSun>, Changed<GlobalTransform>)>,
    mut scene: ResMut<GlobeScene>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut oceans_m: ResMut<Assets<OceanMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
    mut composites_m: ResMut<Assets<CompositeMaterial>>,
    mut atmospheres_m: ResMut<Assets<AtmosphereMaterial>>,
) {
    let Some(light) = lights.iter().next() else {
        return;
    };
    // A directional light shines along its forward axis; the sun lies the other way.
    let sun = -light.forward().as_vec3();
    if sun.distance(scene.sun) < 1e-6 {
        return;
    }
    scene.sun = sun;
    if let Some(mut m) = plates_m.get_mut(&scene.plate) {
        m.params = m.params.with_sun(sun);
    }
    if let Some(mut m) = oceans_m.get_mut(&scene.ocean) {
        m.params = m.params.with_sun(sun);
    }
    if let Some(mut m) = recents_m.get_mut(&scene.recent) {
        m.params = m.params.with_sun(sun);
    }
    if let Some(mut m) = composites_m.get_mut(&scene.composite) {
        m.params = m.params.with_sun(sun);
    }
    if let Some(mut m) = atmospheres_m.get_mut(&scene.atmosphere) {
        m.params = m.params.with_sun(sun);
    }
}

/// Keeps the auroras' ovals round the date's magnetic poles, pushed away from the sun.
fn sync_auroras(
    time: Res<GlobeTime>,
    scene: Res<GlobeScene>,
    mut atmospheres_m: ResMut<Assets<AtmosphereMaterial>>,
) {
    let aurora = globe_aurora(time.years(), scene.sun);
    if atmospheres_m
        .get(&scene.atmosphere)
        .is_some_and(|m| m.aurora != aurora)
        && let Some(mut m) = atmospheres_m.get_mut(&scene.atmosphere)
    {
        m.aurora = aurora;
    }
}

/// Keeps the bridge cameras on the globe camera's view and size, active only when needed.
#[expect(clippy::type_complexity, reason = "camera queries")]
fn sync_bridge_cameras(
    mut scene: ResMut<GlobeScene>,
    status: Res<GlobeRenderStatus>,
    mut images: ResMut<Assets<Image>>,
    mut composites_m: ResMut<Assets<CompositeMaterial>>,
    cloud: Option<Res<CloudDensity>>,
    mut main: Query<
        (&Camera, &Transform, &Projection, &mut RenderLayers),
        (With<GlobeCamera>, Without<BridgeCamera>),
    >,
    mut bridge: Query<
        (
            &BridgeCamera,
            &mut Camera,
            &mut Transform,
            &mut Projection,
            &mut RenderTarget,
        ),
        Without<GlobeCamera>,
    >,
) {
    let Ok((camera, transform, projection, mut layers)) = main.single_mut() else {
        return;
    };
    let warming_up = *status == GlobeRenderStatus::PreparingGpu;
    let mode = scene.view.map_or(GlobeMode::Recent, |v| v.mode);
    let covered = !warming_up && cloud.is_some_and(|cloud| cloud.0 >= OPAQUE_FROM);
    let wanted = if covered {
        covered_layers()
    } else {
        presentation_layers(mode, warming_up)
    };
    if *layers != wanted {
        *layers = wanted;
    }
    let bridging = mode == GlobeMode::Bridge;
    // Not while the globe camera is off (a region view replaces it).
    let active = camera.is_active && !covered && (warming_up || bridging);
    let size = new_target_size(active, camera.physical_target_size(), scene.target_size);
    if let Some(size) = size {
        resize_bridge_targets(&mut scene, &mut images, &mut composites_m, size);
    }
    for (bridge_camera, mut cam, mut t, mut p, mut target) in &mut bridge {
        if cam.is_active != active {
            cam.is_active = active;
        }
        if !active {
            continue;
        }
        follow_view((&mut t, &mut p), (transform, projection));
        aim_bridge(bridge_camera, &mut target, &scene);
    }
}

/// The layers the globe camera draws under a closed cloud: all but the globe, whose shaders
/// would run for every pixel without any of it showing. The sun is in the atmosphere's layer and
/// lights the fly, so that layer stays.
fn covered_layers() -> RenderLayers {
    RenderLayers::from_layers(&[ATMOSPHERE_LAYER, FLY_LAYER, CLOUD_LAYER])
}

/// The layers the presentation camera draws in `mode`. The offscreen cameras prepare both
/// inputs; while `warming_up` the camera draws the composite too, so its target-specific
/// pipeline warms up.
fn presentation_layers(mode: GlobeMode, warming_up: bool) -> RenderLayers {
    let layer = match mode {
        GlobeMode::Recent => RECENT_LAYER,
        GlobeMode::Deep => DEEP_LAYER,
        GlobeMode::Bridge => COMPOSITE_LAYER,
    };
    let wanted = globe_view_layers(layer);
    if warming_up {
        wanted.with(COMPOSITE_LAYER)
    } else {
        wanted
    }
}

/// The bridge targets' new size: the camera's `size` when the bridge is `active` and it has
/// changed from `current` and is not empty.
fn new_target_size(active: bool, size: Option<UVec2>, current: UVec2) -> Option<UVec2> {
    size.filter(|&s| active && s != current && s.x > 0 && s.y > 0)
}

/// Makes new bridge targets of `size` and hands them to the composite.
fn resize_bridge_targets(
    scene: &mut GlobeScene,
    images: &mut Assets<Image>,
    composites_m: &mut Assets<CompositeMaterial>,
    size: UVec2,
) {
    scene.recent_target = images.add(bridge_target(size));
    scene.deep_target = images.add(bridge_target(size));
    scene.target_size = size;
    if let Some(mut m) = composites_m.get_mut(&scene.composite) {
        m.recent_view = scene.recent_target.clone();
        m.deep_view = scene.deep_target.clone();
    }
}

/// Puts a bridge camera on the globe camera's view, writing only what differs.
fn follow_view(
    (t, p): (&mut Transform, &mut Projection),
    (transform, projection): (&Transform, &Projection),
) {
    if *t != *transform {
        *t = *transform;
    }
    if !same_projection(p, projection) {
        *p = projection.clone();
    }
}

/// Points a bridge camera at its layer's target.
fn aim_bridge(bridge_camera: &BridgeCamera, target: &mut RenderTarget, scene: &GlobeScene) {
    let wanted = if bridge_camera.layer == RECENT_LAYER {
        &scene.recent_target
    } else {
        &scene.deep_target
    };
    if target.as_image() != Some(wanted) {
        *target = RenderTarget::Image(wanted.clone().into());
    }
}

fn track_render_status(
    mut prepare: ResMut<GlobePrepare>,
    probe: Res<RenderProbe>,
    clock: Res<LoadClock>,
    frames: Option<Res<FrameCount>>,
    mut status: ResMut<GlobeRenderStatus>,
    first_frame: Option<ResMut<Messages<FirstInteractiveFrame>>>,
) {
    if matches!(*status, GlobeRenderStatus::Failed(_)) {
        return;
    }
    let frame = frames.map_or(0, |f| f.0);
    let report = probe.report();
    let stalled = if *status == GlobeRenderStatus::PreparingGpu {
        let now = clock.elapsed_s;
        prepare.progress = track_progress(prepare.progress, report.pending, now);
        now - prepare.progress.last_progress_secs
    } else {
        0.0
    };
    let next = next_render_status(&status, &report, prepare.spawned_at, frame, stalled);
    if next == *status {
        return;
    }
    match &next {
        GlobeRenderStatus::Interactive { first_frame: f } => {
            info!(
                startup_stage = "graphics warm-up",
                elapsed_ms = prepare.started_at.elapsed().as_millis(),
                frame = f,
                "first interactive globe frame"
            );
            if let Some(mut messages) = first_frame {
                messages.write(FirstInteractiveFrame { frame: *f });
            }
        }
        GlobeRenderStatus::Failed(error) => error!(%error, "the globe failed to render"),
        _ => {}
    }
    *status = next;
}

#[derive(Default)]
struct PipelineWatch {
    count: usize,
    was_waiting: bool,
    composite_ready: bool,
}

/// Render world: counts frames without pending pipelines and records the first pipeline error.
fn probe_pipelines(
    cache: Res<PipelineCache>,
    probe: Res<RenderProbe>,
    mut watch: Local<PipelineWatch>,
) {
    let count = cache.pipelines().size_hint().0;
    let mut waiting = cache.waiting_pipelines().peekable();
    let has_waiting = waiting.peek().is_some();
    // Cleanup runs after Bevy processes the queue. Watch the frame the queue drains too,
    // because a finished compilation can leave a terminal error behind. A shader reload
    // puts its existing pipeline IDs back in the queue.
    let scan = has_waiting || watch.was_waiting || count != watch.count;
    watch.count = count;
    watch.was_waiting = has_waiting;
    let mut pending = 0;
    let mut error = None;
    if scan {
        watch.composite_ready = false;
        (pending, error) = scan_pipelines(cache.pipelines(), &mut watch.composite_ready);
        pending += waiting.count();
    }
    // An empty pipeline queue can also mean that visibility or asset preparation has
    // not queued the composite yet. Wait for positive confirmation of its compilation.
    if !watch.composite_ready {
        pending = pending.max(1);
    }
    let Ok(mut report) = probe.0.lock() else {
        return;
    };
    report.record(pending, error);
}

/// What one cached pipeline tells the probe.
#[derive(Clone, Debug, PartialEq)]
enum PipelineSeen {
    /// Queued, compiling, or waiting for its shaders.
    Pending,
    Failed(String),
    /// The globe's composite pipeline, compiled.
    Composite,
    /// Any other compiled pipeline.
    Ready,
}

/// The pipelines still pending among `pipelines` and the first error; sets `composite_ready`
/// when the composite has compiled.
fn scan_pipelines<'a>(
    pipelines: impl Iterator<Item = &'a bevy::render::render_resource::CachedPipeline>,
    composite_ready: &mut bool,
) -> (usize, Option<String>) {
    let mut pending = 0;
    let mut error = None;
    for pipeline in pipelines {
        let seen = pipeline_seen(pipeline);
        pending += usize::from(seen == PipelineSeen::Pending);
        *composite_ready |= seen == PipelineSeen::Composite;
        if let PipelineSeen::Failed(e) = seen {
            error.get_or_insert(e);
        }
    }
    (pending, error)
}

fn pipeline_seen(pipeline: &bevy::render::render_resource::CachedPipeline) -> PipelineSeen {
    use bevy::render::render_resource::CachedPipelineState;
    match &pipeline.state {
        CachedPipelineState::Queued | CachedPipelineState::Creating(_) => PipelineSeen::Pending,
        // The pipeline cache retries these once the shader assets arrive.
        CachedPipelineState::Err(
            ShaderCacheError::ShaderImportNotYetAvailable | ShaderCacheError::ShaderNotLoaded(_),
        ) => PipelineSeen::Pending,
        CachedPipelineState::Err(e) => PipelineSeen::Failed(e.to_string()),
        CachedPipelineState::Ok(_) => composite_seen(&pipeline.descriptor),
    }
}

/// Whether a compiled pipeline's `descriptor` is the globe's composite.
fn composite_seen(descriptor: &bevy::render::render_resource::PipelineDescriptor) -> PipelineSeen {
    use bevy::render::render_resource::PipelineDescriptor;
    if let PipelineDescriptor::RenderPipelineDescriptor(desc) = descriptor
        && desc.label.as_deref() == Some(material::COMPOSITE_PIPELINE_LABEL)
    {
        PipelineSeen::Composite
    } else {
        PipelineSeen::Ready
    }
}

impl RenderProbeReport {
    /// Counts a render-world frame with `pending` pipelines, keeping the first `error`.
    fn record(&mut self, pending: usize, error: Option<String>) {
        self.frames += 1;
        self.pending = pending as u32;
        self.clean_streak = if pending == 0 {
            self.clean_streak.saturating_add(1)
        } else {
            0
        };
        if self.error.is_none() {
            self.error = error;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn the_presentation_camera_draws_its_modes_layer_and_the_composite_while_warming_up() {
        assert_eq!(
            presentation_layers(GlobeMode::Recent, false),
            globe_view_layers(RECENT_LAYER)
        );
        assert_eq!(
            presentation_layers(GlobeMode::Deep, false),
            globe_view_layers(DEEP_LAYER)
        );
        assert_eq!(
            presentation_layers(GlobeMode::Bridge, false),
            globe_view_layers(COMPOSITE_LAYER)
        );
        let warming = presentation_layers(GlobeMode::Deep, true);
        assert!(warming.intersects(&RenderLayers::layer(DEEP_LAYER)));
        assert!(warming.intersects(&RenderLayers::layer(COMPOSITE_LAYER)));
        let covered = covered_layers();
        for hidden in [RECENT_LAYER, DEEP_LAYER, COMPOSITE_LAYER] {
            let hidden = RenderLayers::layer(hidden);
            assert!(!covered.intersects(&hidden), "{hidden:?}");
        }
        for shown in [ATMOSPHERE_LAYER, FLY_LAYER, CLOUD_LAYER] {
            let shown = RenderLayers::layer(shown);
            assert!(covered.intersects(&shown), "{shown:?}");
        }
    }

    #[test]
    fn bridge_targets_resize_only_while_active_to_a_new_nonempty_size() {
        let now = UVec2::new(800, 600);
        let big = Some(UVec2::new(1600, 1200));
        assert_eq!(new_target_size(true, big, now), big);
        assert_eq!(new_target_size(false, big, now), None);
        assert_eq!(new_target_size(true, Some(now), now), None);
        assert_eq!(new_target_size(true, Some(UVec2::new(0, 600)), now), None);
        assert_eq!(new_target_size(true, Some(UVec2::new(800, 0)), now), None);
        assert_eq!(new_target_size(true, None, now), None);
    }

    #[test]
    fn the_probe_report_counts_clean_frames_and_keeps_the_first_error() {
        let mut report = RenderProbeReport::default();
        report.record(0, None);
        report.record(0, None);
        assert_eq!(
            (report.frames, report.clean_streak, report.pending),
            (2, 2, 0)
        );
        report.record(3, Some("first".into()));
        report.record(0, Some("second".into()));
        assert_eq!(
            (report.frames, report.clean_streak, report.pending),
            (4, 1, 0)
        );
        assert_eq!(report.error.as_deref(), Some("first"));
    }

    #[test]
    fn only_the_composite_label_marks_the_composite_compiled() {
        use bevy::render::render_resource::{PipelineDescriptor, RenderPipelineDescriptor};
        let labelled = |label: &'static str| {
            PipelineDescriptor::RenderPipelineDescriptor(Box::new(RenderPipelineDescriptor {
                label: Some(label.into()),
                ..default()
            }))
        };
        assert_eq!(
            composite_seen(&labelled(material::COMPOSITE_PIPELINE_LABEL)),
            PipelineSeen::Composite
        );
        assert_eq!(composite_seen(&labelled("other")), PipelineSeen::Ready);
    }

    /// GPU preparation with three pipelines that never finish, tracked from the first update.
    fn preparing_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                16,
            )))
            .insert_resource(GlobeRenderStatus::PreparingGpu)
            .insert_resource(RenderProbe(Arc::new(Mutex::new(RenderProbeReport {
                pending: 3,
                ..default()
            }))))
            .insert_resource(GlobePrepare {
                spawned_at: 0,
                started_at: Instant::now(),
                progress: PrepareProgress::default(),
            })
            .add_systems(Update, track_render_status);
        add_load_clock(&mut app);
        app.update();
        app
    }

    /// One frame stalled past the timeout (a hidden tab, a host pausing
    /// `requestAnimationFrame`) is not a stuck renderer; running time without progress is.
    #[test]
    fn a_frame_stall_does_not_fail_gpu_preparation() {
        let mut app = preparing_app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(40)));
        app.update();
        assert_eq!(
            *app.world().resource::<GlobeRenderStatus>(),
            GlobeRenderStatus::PreparingGpu,
            "a 40 s stall"
        );
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )));
        for _ in 0..(GPU_PREPARE_TIMEOUT_SECS / 0.25) as usize + 4 {
            app.update();
        }
        assert!(
            matches!(
                app.world().resource::<GlobeRenderStatus>(),
                GlobeRenderStatus::Failed(_)
            ),
            "{} s of running frames without progress",
            GPU_PREPARE_TIMEOUT_SECS
        );
    }

    /// The globe camera carries `ClusterConfig::None` from its own spawn (ruling R28).
    #[test]
    fn the_globe_camera_has_no_clusters() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<GlobeFlightState>()
            .init_resource::<GlobeLook>()
            .add_systems(Startup, spawn_globe_camera);
        app.update();
        crate::clusters::assert_no_clusters(app.world_mut());
    }
    use timefly_core::surface::{FrameMeta, FrameSource};

    fn timeline() -> Timeline {
        let ice = |age_myr, image_slot| FrameMeta {
            age_myr,
            source: FrameSource::Ice6g,
            image_slot,
        };
        let paleo = |age_myr, source_rotation_age_myr, image_slot| FrameMeta {
            age_myr,
            source: FrameSource::PaleoDem {
                source_rotation_age_myr,
            },
            image_slot,
        };
        Timeline::new(
            vec![
                ice(0.0, 0),
                ice(0.021, 1),
                ice(0.026, 2),
                paleo(0.03, 0.0, 3),
                paleo(66.0, 65.0, 4),
                paleo(540.0, 540.0, 5),
            ],
            vec![(0.0, 0.0), (0.03, -120.0)],
        )
        .unwrap()
    }

    #[test]
    fn the_bridge_endpoint_reads_etopo_for_the_detail() {
        let t = timeline();
        // 20 Ma: the bridge frame (0.03 Ma, rotation age 0) and the 66 Ma frame.
        let deep = globe_view(&t, 20.0).deep.expect("a deep view");
        assert_eq!(deep.endpoints.map(|e| e.frame), [3, 4]);
        assert_eq!(etopo_endpoints(&t, Some(&deep)), 1);
        // 100 Ma: 66 and 540 Ma, neither present-day.
        let deep = globe_view(&t, 100.0).deep.expect("a deep view");
        assert_eq!(etopo_endpoints(&t, Some(&deep)), 0);
        assert_eq!(etopo_endpoints(&t, None), 0);
    }

    #[test]
    fn view_follows_the_frame_selection() {
        let t = timeline();
        let v = globe_view(&t, 0.0105);
        assert_eq!(v.mode, GlobeMode::Recent);
        assert_eq!(v.recent.unwrap().frames, [0, 1]);
        assert!((v.recent.unwrap().older_weight - 0.5).abs() < 1e-9);
        assert_eq!(v.frames(), vec![0, 1]);

        let v = globe_view(&t, 0.028);
        assert_eq!(v.mode, GlobeMode::Bridge);
        assert!((v.deep_weight - 0.5).abs() < 1e-9);
        assert_eq!(v.recent.unwrap().frames, [2, 2]);
        let deep = v.deep.unwrap();
        assert_eq!(deep.endpoints[0].frame, 3);
        assert!(
            deep.endpoints[0].sea_level_anomaly_m < 0.0,
            "bridge frame gets sea level"
        );
        assert_eq!(v.frames(), vec![2, 3]);

        let v = globe_view(&t, 66.0);
        assert_eq!(v.mode, GlobeMode::Deep);
        let deep = v.deep.unwrap();
        assert_eq!(deep.age_myr, 66.0);
        assert_eq!(deep.source_ages_myr(), [65.0, 65.0]);
        assert_eq!(deep.anomalies_m(), [0.0, 0.0]);
    }

    #[test]
    fn selection_events_fire_on_frame_or_mode_changes_only() {
        let t = timeline();
        let a = globe_view(&t, 0.005);
        let b = globe_view(&t, 0.006);
        assert!(selection_change(None, &a).is_some());
        assert_eq!(selection_change(Some(&a), &b), None, "weight-only change");
        let c = globe_view(&t, 0.022);
        assert_eq!(
            selection_change(Some(&b), &c),
            Some(FrameSelectionChanged {
                mode: GlobeMode::Recent,
                frames: vec![1, 2]
            })
        );
        let d = globe_view(&t, 0.027);
        assert_eq!(
            selection_change(Some(&c), &d).unwrap().mode,
            GlobeMode::Bridge
        );
        let e = globe_view(&t, 0.0299);
        assert_eq!(selection_change(Some(&d), &e), None);
        let f = globe_view(&t, 0.03);
        assert_eq!(
            selection_change(Some(&e), &f).unwrap().mode,
            GlobeMode::Deep
        );
    }

    #[test]
    fn stalled_preparation_fails_after_the_timeout() {
        let preparing = GlobeRenderStatus::PreparingGpu;
        let stuck = RenderProbeReport {
            frames: 500,
            clean_streak: 0,
            pending: 2,
            error: None,
        };
        assert_eq!(
            next_render_status(&preparing, &stuck, 10, 40, 29.0),
            preparing
        );
        assert!(matches!(
            next_render_status(&preparing, &stuck, 10, 40, 31.0),
            GlobeRenderStatus::Failed(m) if m.contains("no progress")
        ));
        // Progress is fewer pending pipelines than ever before; a plateau is not progress.
        let p = track_progress(PrepareProgress::default(), 5, 1.0);
        assert_eq!(
            p,
            PrepareProgress {
                fewest_pending: Some(5),
                last_progress_secs: 1.0
            }
        );
        let p = track_progress(p, 5, 9.0);
        assert_eq!(p.last_progress_secs, 1.0);
        let p = track_progress(p, 3, 12.0);
        assert_eq!(p.last_progress_secs, 12.0);
        let p = track_progress(p, 4, 20.0);
        assert_eq!((p.fewest_pending, p.last_progress_secs), (Some(3), 12.0));
        assert_eq!(track_progress(p, 0, 50.0).last_progress_secs, 50.0);
    }

    #[test]
    fn render_status_waits_for_clean_pipelines_and_reports_errors() {
        let preparing = GlobeRenderStatus::PreparingGpu;
        let report = |frames, clean_streak, error: Option<&str>| RenderProbeReport {
            frames,
            clean_streak,
            pending: 0,
            error: error.map(str::to_string),
        };
        assert_eq!(
            next_render_status(&preparing, &report(12, 5, None), 10, 40, 0.0),
            preparing
        );
        assert_eq!(
            next_render_status(&preparing, &report(20, 1, None), 10, 40, 0.0),
            preparing
        );
        assert_eq!(
            next_render_status(&preparing, &report(20, 3, None), 10, 40, 0.0),
            GlobeRenderStatus::Interactive { first_frame: 40 }
        );
        assert!(matches!(
            next_render_status(&preparing, &report(20, 3, Some("bad shader")), 10, 40, 0.0),
            GlobeRenderStatus::Failed(m) if m.contains("bad shader")
        ));
        let done = GlobeRenderStatus::Interactive { first_frame: 3 };
        assert_eq!(
            next_render_status(&done, &report(99, 0, Some("x")), 10, 40, 0.0),
            GlobeRenderStatus::Failed("globe pipeline failed: x".into())
        );
        assert_eq!(
            next_render_status(
                &GlobeRenderStatus::LoadingData,
                &report(99, 9, None),
                10,
                40,
                0.0
            ),
            GlobeRenderStatus::LoadingData
        );
    }
}
