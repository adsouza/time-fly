//! Warms the region's render pipelines while the globe loads (ruling R11's first-region frame).
//!
//! The region camera is spawned inactive, and the terrain, sea and sky only draw once it is
//! active, so without this their pipelines (main pass and the sun's shadow pass) compile on the
//! first frame the region camera draws: 1.1 s on a cold Metal shader cache, and through Tint on
//! every cold page load in Chrome. So while the globe's data loads and its own pipelines compile
//! (behind the loading screen), a tiny stand-in region is drawn through a camera built like the
//! region camera:
//!
//! - **Without a graphics card.** Browser software drivers (WebGL and WebGPU) get stand-ins
//!   without triangles ([`builds_shaders_slowly_at_first_draw`]).
//! - **Same keys.** The terrain, sea and sky materials come from the same constructors as the
//!   real ones; the meshes have the same vertex layout (positions only, and for the terrain also
//!   the marked layout of a patch without holes, `crate::terrain::holes`) and topology; the camera
//!   has the region camera's components; the sun casts the same cascaded shadows. A pipeline's
//!   colour format is its camera's target's, so the camera draws into a 1 × 1 image in the
//!   format Bevy gives a window's main pass ([`WARMUP_TARGET_FORMAT`]). A 1 × 1 target keeps
//!   the camera's own textures (MSAA colour, depth, main textures) at a few bytes: drawn to the
//!   window, the warm-up left about 100 MiB resident for the session.
//! - **Its own layer** ([`WARMUP_LAYER`]), so nothing else ever sees it.
//! - **Phases** ([`WarmupPhase`], decided by [`warmup_action`]). Behind the loading screen the
//!   main-pass pipelines compile with the sun's shadows off; the globe's render probe counts
//!   every pending pipeline, these included, so "interactive" waits for them. Once the globe is
//!   interactive the sun casts shadows until the shadow pass's pipelines have compiled too (the
//!   probe clean again), a fraction of a second. Shadows wait for that because the shadow map is
//!   shared by every view: while the globe's offscreen bridge cameras render (they do during
//!   loading) a four-cascade map stays resident after it is no longer used (about 100 MiB, as
//!   measured on the region bench). Natively the shadow pipelines compile off the main thread; on
//!   the web this is one compile on the idle globe, against the whole set on the first region
//!   frame before. Then the camera stops and the shadows go off, and [`RETIRE_FRAMES`] later the
//!   entities are despawned and every handle dropped: no asset outlives it. Bevy keeps the
//!   compiled pipelines, so the first region finds them ready.
//! - **The ground's tiles.** Their pass has no camera, so it gets the stand-in's paint
//!   ([`GroundWarmUp`]) and draws one texel with it. Its shader is the longest of all: on a phone
//!   it held the first region frame until the browser took the page's graphics away. It is drawn
//!   in its own [`WarmupPhase::Ground`] phase once the globe is interactive, [`GROUND_LINE_FRAMES`]
//!   after the line that explains the wait, and clears before secondary stand-ins and shadows start.
//! - **The cloud.** The transition cloud (`crate::cloud`) draws in the region camera too, at
//!   density 0 here (it outputs nothing), so a snapshot change never waits on its pipeline
//!   while the views must be covered.
//! - **Under the water.** The surface seen from below and the specks (`crate::underwater`) are
//!   first drawn as the froth of a dive opens, and so are the stones on the bed
//!   (`crate::underwater::submerged`), so their pipelines are warmed too.
//! - **The dragonfly.** The region camera draws the fly (`crate::creature`), so a stand-in fly
//!   (one `dragonfly_mesh`, drawn with the body's opaque material and the wings' blended one)
//!   warms both of its pipelines; in Chrome they would otherwise compile through Tint on the
//!   first region frame (the final review).
//! - **The boulders.** The region camera draws the boulders (`crate::boulders`, Task 9), so a
//!   stand-in boulder warms their pipeline: one of `boulder_meshes` (positions and normals),
//!   the boulders' material from `scatter_material` over the warm-up's own palette (held by
//!   the material until the warm-up retires) and a `MeshTag`, as every pooled boulder has.
//!   It carries no `VisibilityRange`: the boulders' range is abrupt, which adds nothing to the
//!   key, while a range could cull the stand-in from this camera. A stand-in foam collar
//!   (Task 11c: `foam_collar_mesh`, `foam_collar_material`, alpha-masked, so its own key) warms
//!   the collars' pipeline the same way, and a stand-in field boulder (M4 Task 10:
//!   `field_boulder_material` with the plants' dithered [`PLANT_WARMUP_RANGE`], as every field
//!   boulder pool's range is dithered) the field boulders'.
//! - **The plants.** The region camera draws plants (`crate::plants`, M4 Task 7) with two
//!   pipelines, the trunks' (opaque) and the foliage's (alpha-masked), so two stand-ins warm
//!   them: `plant_card_mesh` (the plants' vertex layout) with each of `plant_material`'s
//!   surfaces over the warm-up's palette, a `MeshTag`, and a dithered `VisibilityRange`
//!   ([`PLANT_WARMUP_RANGE`]): every plant pool's range is dithered, which is a key bit
//!   (`VISIBILITY_RANGE_DITHER`), and this one draws them from the warm-up camera. The camera's
//!   parts are the region camera's, its depth prepass included (M4 Task 13c), so the plants'
//!   prepass pipelines warm too, and every main-pass pipeline has the prepass's key.

use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilityRange};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshTag};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::storage::ShaderBuffer;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
use timefly_core::terrain::{LodSettings, select_patches};

use crate::boulders::{
    boulder_look, boulder_meshes, boulder_meshes_fine, field_boulder_material,
    foam_collar_material, foam_collar_mesh,
};
use crate::cloud::{CloudMaterial, CloudParams};
use crate::creature::{DragonflyMaterial, body_material, dragonfly_mesh, wing_material};
use crate::globe::RenderProbe;
use crate::landmarks::surface::SurfaceMaterial;
use crate::plants::crowds::LoneCrowd;
use crate::plants::material::{PlantMaterial, PlantSurface, plant_card_mesh, plant_material};
use crate::scatter::{ScatterMaterial, scatter_material};
use crate::scene::GlobeRenderStatus;
use crate::scene::ScatterRange;
use crate::scene::region_look;
use crate::settlement::LoneBuildingCrowd;
use crate::settlement::kits::shipped_kits;
use crate::settlement::material::{
    SettlementMaterial, settlement_crowd_material, settlement_material,
};
use crate::settlement::meshes::block_mesh;
use crate::settlement::textures::ensure_kit_textures;
use crate::sky::{SkyMaterial, distance_fog, sky_params};
use crate::terrain::ground_tiles::{GroundFirstDrawInstalled, GroundWarmUp, SavedImages};
use crate::terrain::material::{
    GroundPaint, TerrainMaterial, TerrainParams, palette_image, patch_instances, terrain_look,
    terrain_material,
};
use crate::terrain::view::{
    REGION_SKY, region_camera_parts, region_shadows_enabled, region_sun, region_sun_parts,
};
use crate::terrain::{grid_mesh, ground_paint, patch_buffer, upload_fields};
use crate::underwater::submerged::{
    SubmergedMaterial, clear_material, growth_material, stand_in_mesh, submerged_material,
};
use crate::underwater::{UnderwaterMaterial, UnderwaterPart, surface_mesh};
use crate::water::{WaterMaterial, shoal_material, water_look, water_material};
use tracing::instrument;
use wgpu::{AdapterInfo, Backend, DeviceType};

/// The warm-up's render layer: its camera, sun, patch, sea, sky, cloud, dragonfly, boulder and
/// plants only.
pub const WARMUP_LAYER: usize = 5;
/// The stand-in plants' range: dithered (as every plant pool's is) and out far enough to draw
/// them from the warm-up camera, kilometres above.
pub const PLANT_WARMUP_RANGE: ScatterRange = ScatterRange::Dithered {
    start_m: 0.0,
    end_m: 1.0e6,
    margin_m: 1.0e3,
};
/// Its camera's order: below every other camera (no other camera shares it).
pub const WARMUP_CAMERA_ORDER: isize = -10;

/// The colour format the region camera's main pass renders in, so its pipelines' format. Bevy
/// renders a non-HDR window camera's main pass in the window's view format, normalized
/// (`bevy_render::camera`): `Bgra8UnormSrgb` becomes `Rgba8UnormSrgb`, and before the window's
/// first swap-chain texture is known the format falls back to `Rgba8UnormSrgb`. Metal, Vulkan and
/// WebGPU windows are 8-bit sRGB, so this is the format in every case this game runs.
pub const WARMUP_TARGET_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

/// Frames the ground's shader may hold the warm-up before moving on (about 10 s at 60 Hz).
pub const GROUND_MAX_FRAMES: u32 = 600;
/// Frames between secondary warm-up batches when staggered on WebGL2.
pub const SECONDARY_BATCH_GAP_FRAMES: u32 = 2;
/// Number of batches secondary stand-ins are split into.
const SECONDARY_BATCH_COUNT: u8 = 4;
/// Frames the shadow phase lasts at least, and at most (about 10 s at 60 Hz: a pipeline that
/// never finishes compiling must not keep the stand-in forever).
pub const SHADOW_MIN_FRAMES: u32 = 6;
pub const SHADOW_MAX_FRAMES: u32 = 600;
/// Frames of the ground phase before the ground's shader is drawn, fewer than
/// [`SHADOW_MIN_FRAMES`].
pub const GROUND_LINE_FRAMES: u32 = 3;
/// Frames without a pending pipeline that end the shadow phase.
pub const CLEAN_FRAMES: u32 = 3;
/// Frames between switching the warm-up's camera and shadows off and despawning it.
pub const RETIRE_FRAMES: u32 = 3;

/// Whether this adapter is a browser software driver (OpenGL or WebGPU without a graphics card).
/// Such a driver makes the machine code of a shader at its first draw, and every later call waits
/// for it: the region's large shaders held Chrome's software WebGL for about 100 s behind the
/// loading screen, and SwiftShader WebGPU for ~4.5 minutes in CI, for one pixel each. There the
/// stand-ins have no triangles (and the ground's tile warm-up does not draw), so their pipelines
/// are made and checked as everywhere else, and each shader's machine code waits for the region
/// that first draws it.
///
/// wgpu knows Chrome's and Mesa's software drivers, and maps WebGPU's `isFallbackAdapter` to
/// `DeviceType::Cpu`, but not the OpenGL one Windows has.
pub fn builds_shaders_slowly_at_first_draw(adapter: &AdapterInfo) -> bool {
    match adapter.backend {
        Backend::Gl => {
            adapter.device_type == DeviceType::Cpu
                || adapter.name.contains("Microsoft Basic Render Driver")
        }
        Backend::BrowserWebGpu => adapter.device_type == DeviceType::Cpu,
        _ => false,
    }
}

/// Where a warm-up is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WarmupPhase {
    /// Behind the loading screen, until the globe is interactive: the main-pass pipelines,
    /// the sun's shadows off.
    MainPass,
    /// The globe is interactive: the ground shader compiles alone via [`GroundWarmUp`] so the
    /// caption clears before secondary stand-ins start.
    Ground { frames: u32 },
    /// After the ground shader finishes: the sun casts shadows and secondary stand-ins spawn
    /// (staggered on WebGL2) so their main and shadow pipelines compile, `frames` so far.
    Shadows { frames: u32 },
    /// The camera and the shadows are off, `frames` so far; then the entities go.
    Retiring { frames: u32 },
}

/// What the warm-up does this frame.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WarmupAction {
    Wait,
    Start,
    /// Go to (or stay in) this phase; apply its switches on entry.
    Phase(WarmupPhase),
    Despawn,
}

/// The warm-up's decision. `phase` is `None` while it is not running; `done` once it has run;
/// `clean_streak` is the render probe's frames without a pending pipeline; `ground_done` signals
/// that the ground shader does not need to hold the warm-up (either skipped or drawn);
/// `secondary_done` signals that every secondary stand-in batch has been spawned.
pub fn warmup_action(
    status: &GlobeRenderStatus,
    phase: Option<WarmupPhase>,
    done: bool,
    clean_streak: u32,
    ground_done: bool,
    secondary_done: bool,
) -> WarmupAction {
    use WarmupPhase as P;
    match phase {
        None => match status {
            _ if done => WarmupAction::Wait,
            GlobeRenderStatus::Interactive { .. } | GlobeRenderStatus::Failed(_) => {
                WarmupAction::Wait
            }
            _ => WarmupAction::Start,
        },
        Some(P::MainPass) => WarmupAction::Phase(match status {
            GlobeRenderStatus::Interactive { .. } if ground_done => P::Shadows { frames: 0 },
            GlobeRenderStatus::Interactive { .. } => P::Ground { frames: 0 },
            GlobeRenderStatus::Failed(_) => P::Retiring { frames: 0 },
            _ => P::MainPass,
        }),
        Some(P::Ground { frames }) => {
            let failed = matches!(status, GlobeRenderStatus::Failed(_));
            WarmupAction::Phase(if failed {
                P::Retiring { frames: 0 }
            } else if ground_done || frames >= GROUND_MAX_FRAMES {
                P::Shadows { frames: 0 }
            } else {
                P::Ground { frames: frames + 1 }
            })
        }
        Some(P::Shadows { frames }) => {
            let compiled =
                secondary_done && frames >= SHADOW_MIN_FRAMES && clean_streak >= CLEAN_FRAMES;
            let failed = matches!(status, GlobeRenderStatus::Failed(_));
            WarmupAction::Phase(if compiled || failed || frames >= SHADOW_MAX_FRAMES {
                P::Retiring { frames: 0 }
            } else {
                P::Shadows { frames: frames + 1 }
            })
        }
        Some(P::Retiring { frames }) if frames >= RETIRE_FRAMES => WarmupAction::Despawn,
        Some(P::Retiring { frames }) => WarmupAction::Phase(P::Retiring { frames: frames + 1 }),
    }
}

/// Inputs kept until [`WarmupPhase::Shadows`] so secondary region pipelines warm after the
/// globe is interactive and the ground shader has finished.
#[derive(Debug)]
struct SecondaryWarmup {
    grid: RegionGrid,
    palette: Handle<Image>,
    buffer: Handle<ShaderBuffer>,
    volcanic_features: Handle<ShaderBuffer>,
    inner_water: Handle<Image>,
    apron_water: Handle<Image>,
    drawn_at_once: bool,
    next_batch: u8,
    last_batch_frame: Option<u32>,
    stagger: bool,
    boulder_mesh: Option<Handle<Mesh>>,
}

/// The warm-up's entities while it runs (they hold every asset it made).
#[derive(Resource, Debug)]
pub struct RegionWarmup {
    pub entities: Vec<Entity>,
    pub camera: Entity,
    pub sun: Entity,
    pub phase: WarmupPhase,
    /// The stand-in's paint, until the ground phase draws the ground with it ([`GroundWarmUp`]).
    /// None where nothing is drawn.
    ground: Option<GroundPaint>,
    /// Secondary stand-ins deferred until [`WarmupPhase::Shadows`].
    secondary: Option<SecondaryWarmup>,
    /// The `Shadows` frame on which the final secondary batch spawned.
    last_secondary_frame: u32,
}

impl RegionWarmup {
    fn ground_done(&self, first_draw_installed: bool, ground: Option<&GroundWarmUp>) -> bool {
        match self.phase {
            WarmupPhase::MainPass => self.ground.is_none(),
            WarmupPhase::Ground { frames } => {
                frames >= GROUND_LINE_FRAMES
                    && (!first_draw_installed || ground.is_none_or(GroundWarmUp::is_drawn))
            }
            _ => true,
        }
    }

    fn secondary_done(&self) -> bool {
        self.secondary.is_none()
            && match self.phase {
                WarmupPhase::Shadows { frames } => {
                    frames >= self.last_secondary_frame + SHADOW_MIN_FRAMES
                }
                _ => true,
            }
    }
}

/// Set once the warm-up has run.
#[derive(Resource, Debug, Default)]
struct WarmupDone(bool);

pub struct RegionWarmupPlugin;

impl Plugin for RegionWarmupPlugin {
    #[tracing::instrument(name = "RegionWarmupPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<WarmupDone>().add_systems(
            Update,
            region_warmup.run_if(|done: Res<WarmupDone>| !done.0),
        );
    }
}

/// A stand-in region: a 3 × 3 field rising from sea to land, so its look is an ordinary one. It is
/// older than any town, mine or orchard, whose tables the web game may still be waiting for.
pub fn warmup_grid() -> RegionGrid {
    let field = |size_m: f64| {
        Field::dry(
            3,
            size_m,
            vec![
                -200.0, -50.0, 100.0, -50.0, 100.0, 400.0, 100.0, 400.0, 900.0,
            ],
            vec![[0, 0, 0, 0]; 9],
        )
    };
    RegionGrid {
        spec: RegionSpec {
            inner_res: 3,
            apron_res: 3,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(46.5, 10.0)), YearsBp(1.0e6), 0)
        },
        inner: field(REGION_SIZE_M),
        apron: field(APRON_SIZE_M),
        boulders: Vec::new(),
    }
}

/// The asset stores the stand-in region is made in.
#[derive(SystemParam)]
struct WarmupAssets<'w> {
    images: ResMut<'w, Assets<Image>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    terrain: ResMut<'w, Assets<TerrainMaterial>>,
    water: ResMut<'w, Assets<WaterMaterial>>,
    sky: ResMut<'w, Assets<SkyMaterial>>,
    cloud: ResMut<'w, Assets<CloudMaterial>>,
    underwater: ResMut<'w, Assets<UnderwaterMaterial>>,
    submerged: ResMut<'w, Assets<SubmergedMaterial>>,
    fly: ResMut<'w, Assets<DragonflyMaterial>>,
    scatter: ResMut<'w, Assets<ScatterMaterial>>,
    plant: ResMut<'w, Assets<PlantMaterial>>,
    settlement: ResMut<'w, Assets<SettlementMaterial>>,
    standard: ResMut<'w, Assets<StandardMaterial>>,
    surface: ResMut<'w, Assets<SurfaceMaterial>>,
}

fn apply_phase_entry(
    commands: &mut Commands,
    warmup: &RegionWarmup,
    prev: WarmupPhase,
    next: WarmupPhase,
    cameras: &mut Query<&mut Camera>,
    suns: &mut Query<&mut DirectionalLight>,
) {
    let shadows = matches!(next, WarmupPhase::Shadows { .. }) && region_shadows_enabled();
    if let Ok(mut sun) = suns.get_mut(warmup.sun) {
        sun.shadow_maps_enabled = shadows;
    }
    if matches!(next, WarmupPhase::Retiring { .. })
        && let Ok(mut camera) = cameras.get_mut(warmup.camera)
    {
        camera.is_active = false;
    }
    if matches!(prev, WarmupPhase::Ground { .. }) {
        commands.remove_resource::<GroundWarmUp>();
    }
    info!(phase = ?next, "region pipeline warm-up phase");
}

fn advance_secondary_warmup(
    commands: &mut Commands,
    assets: &mut WarmupAssets,
    warmup: &mut RegionWarmup,
    frames: u32,
    clean_streak: u32,
) {
    let spawn_now = warmup.secondary.as_ref().is_some_and(|s| {
        !s.stagger
            || s.last_batch_frame
                .is_none_or(|last| frames >= last + SECONDARY_BATCH_GAP_FRAMES && clean_streak >= 1)
    });
    if !spawn_now {
        return;
    }
    let Some(secondary) = warmup.secondary.as_mut() else {
        return;
    };
    if secondary.stagger {
        let batch = secondary.next_batch;
        let extra = spawn_secondary_batch(commands, assets, secondary, batch);
        warmup.entities.extend(extra);
        secondary.next_batch += 1;
        secondary.last_batch_frame = Some(frames);
    } else {
        while secondary.next_batch < SECONDARY_BATCH_COUNT {
            let batch = secondary.next_batch;
            let extra = spawn_secondary_batch(commands, assets, secondary, batch);
            warmup.entities.extend(extra);
            secondary.next_batch += 1;
        }
    }
    if secondary.next_batch >= SECONDARY_BATCH_COUNT {
        warmup.secondary = None;
        warmup.last_secondary_frame = frames;
    }
}

/// Gathers the globe's status and the render probe, decides with [`warmup_action`], and
/// spawns, switches or removes the stand-in region.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn region_warmup(
    mut commands: Commands,
    status: Option<Res<GlobeRenderStatus>>,
    probe: Option<Res<RenderProbe>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    first_draw: Option<Res<GroundFirstDrawInstalled>>,
    warmup: Option<ResMut<RegionWarmup>>,
    mut ground: Option<ResMut<GroundWarmUp>>,
    mut done: ResMut<WarmupDone>,
    mut assets: WarmupAssets,
    mut cameras: Query<&mut Camera>,
    mut suns: Query<&mut DirectionalLight>,
) {
    let Some(status) = status else { return };
    let clean_streak = probe
        .and_then(|p| p.0.lock().ok().map(|r| r.clean_streak))
        .unwrap_or(u32::MAX);
    let phase = warmup.as_ref().map(|w| w.phase);
    let ground_done = warmup
        .as_deref()
        .is_none_or(|w| w.ground_done(first_draw.is_some(), ground.as_deref()));
    let secondary_done = warmup.as_deref().is_none_or(RegionWarmup::secondary_done);
    match warmup_action(
        &status,
        phase,
        done.0,
        clean_streak,
        ground_done,
        secondary_done,
    ) {
        WarmupAction::Wait => {}
        WarmupAction::Start => {
            let drawn_at_once = !adapter.is_some_and(|a| builds_shaders_slowly_at_first_draw(&a));
            let warmup = spawn_warmup(&mut commands, &mut assets, drawn_at_once);
            info!(
                entities = warmup.entities.len(),
                drawn_at_once, "region pipeline warm-up started"
            );
            commands.insert_resource(warmup);
        }
        WarmupAction::Phase(next) => {
            let Some(mut warmup) = warmup else { return };
            let prev = warmup.phase;
            if std::mem::discriminant(&next) != std::mem::discriminant(&prev) {
                apply_phase_entry(&mut commands, &warmup, prev, next, &mut cameras, &mut suns);
            }
            if let WarmupPhase::Ground { frames } = next {
                if let Some(paint) = warmup.ground.take() {
                    commands.insert_resource(GroundWarmUp::new(paint));
                }
                if let Some(ground) = &mut ground
                    && frames >= GROUND_LINE_FRAMES
                {
                    ground.due = true;
                }
            }
            if let WarmupPhase::Shadows { frames } = next {
                advance_secondary_warmup(
                    &mut commands,
                    &mut assets,
                    &mut warmup,
                    frames,
                    clean_streak,
                );
            }
            warmup.phase = next;
        }
        WarmupAction::Despawn => {
            if let Some(warmup) = warmup {
                for &e in &warmup.entities {
                    commands.entity(e).despawn();
                }
            }
            commands.remove_resource::<RegionWarmup>();
            commands.remove_resource::<GroundWarmUp>();
            done.0 = true;
            info!(globe = ?*status, "region pipeline warm-up finished");
        }
    }
}

#[instrument(level = "debug", skip_all)]
fn spawn_warmup(
    commands: &mut Commands,
    assets: &mut WarmupAssets,
    drawn_at_once: bool,
) -> RegionWarmup {
    let WarmupAssets {
        images,
        meshes,
        buffers,
        terrain: terrain_m,
        water: water_m,
        sky: sky_m,
        cloud: cloud_m,
        ..
    } = assets;
    let grid = warmup_grid();
    let settings = LodSettings::region();
    let params = TerrainParams::new(&grid, &settings);
    let start = DVec3::new(
        0.0,
        f64::from(crate::application::flight::CAMERA_START_ALTITUDE_M),
        0.0,
    );
    let patches = select_patches(start, 0.0, &settings);
    let instances = patch_instances(&patches[..patches.len().min(1)], &settings);
    let fields = upload_fields(&grid, images);
    let palette = images.add(palette_image());
    let buffer = buffers.add(patch_buffer(&params, &instances));
    let mut stand_in = |mesh: Mesh| {
        meshes.add(if drawn_at_once {
            mesh
        } else {
            mesh.with_inserted_indices(Indices::U32(Vec::new()))
        })
    };
    // Every mesh of the region has positions only, as triangle lists: one quad stands in.
    let mesh = stand_in(grid_mesh(1));
    // The terrain's own patches have a second layout, and pipeline, where the ground has no holes.
    let solid_mesh = stand_in(crate::terrain::holes::solid_mesh(1));
    let layer = RenderLayers::layer(WARMUP_LAYER);
    let volcanic_features = crate::terrain::volcanic_buffer(&grid, buffers);
    let paint = ground_paint(
        &fields,
        &palette,
        &buffer,
        buffers.add(crate::terrain::material::no_rail_cuts()),
        &volcanic_features,
        // A uniform value doesn't change a pipeline, so any look warms every one. A region's own
        // takes the tables of its towns.
        terrain_look(Vec3::ONE, 1.0, 0.0, 0.0, &grid.spec.frame(), false),
    );
    let saved = SavedImages::new(0, images);
    let terrain = terrain_m.add(terrain_material(&paint, &saved));
    // The sea binds the stand-in's water textures (`Field::dry`: no water, no river), as the
    // region's water binds its own.
    let water = water_material(
        &buffer,
        &volcanic_features,
        &fields.inner_water,
        &fields.apron_water,
        water_look(&grid),
    );
    let shoals = water_m.add(shoal_material(&water));
    let water = water_m.add(water);
    let mut target = Image::new_target_texture(1, 1, WARMUP_TARGET_FORMAT, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let target = images.add(target);
    let (era, biome) = region_look(&grid);
    let sky = sky_m.add(SkyMaterial {
        params: sky_params(era, biome),
        night: default(),
    });
    // Positions only, triangle lists: the quad gives the cloud's pipeline the same key as the
    // full-screen triangle's. Clear (density 0, so it draws nothing), at a depth of 1: at 0 its
    // plane would project to an infinite clip z.
    let cloud = cloud_m.add(CloudMaterial {
        params: CloudParams {
            state: Vec4::new(0.0, 1.0, 0.0, 1.0),
            ..default()
        },
    });
    let drawn = |name: &'static str| {
        (
            Name::new(name),
            Mesh3d(mesh.clone()),
            Transform::IDENTITY,
            NoFrustumCulling,
            layer.clone(),
        )
    };
    let mut camera_commands = commands.spawn((
        Name::new("Warm-up camera"),
        Camera {
            is_active: true,
            order: WARMUP_CAMERA_ORDER,
            clear_color: ClearColorConfig::Custom(REGION_SKY),
            ..default()
        },
        RenderTarget::Image(target.into()),
        region_camera_parts(&grid),
        distance_fog(era, biome),
        layer.clone(),
    ));
    if crate::terrain::view::region_uses_depth_prepass() {
        camera_commands.insert(bevy::core_pipeline::prepass::DepthPrepass);
    }
    let camera = camera_commands.id();
    // The region's sun, its shadows off until the shadow phase.
    let sun = commands
        .spawn((Name::new("Warm-up sun"), region_sun_parts(), layer.clone()))
        .insert(DirectionalLight {
            shadow_maps_enabled: false,
            ..region_sun()
        })
        .id();
    let entities = vec![
        commands
            .spawn((
                drawn("Warm-up terrain patch"),
                MeshMaterial3d(terrain.clone()),
                MeshTag::new(0),
            ))
            .id(),
        commands
            .spawn((
                drawn("Warm-up solid terrain patch"),
                MeshMaterial3d(terrain),
                MeshTag::new(0),
            ))
            .insert(Mesh3d(solid_mesh))
            .id(),
        // The sea rides the terrain's patches, reading its patch through the tag as they do.
        commands
            .spawn((drawn("Warm-up sea"), MeshMaterial3d(water), MeshTag::new(0)))
            .id(),
        commands
            .spawn((
                drawn("Warm-up shallows"),
                MeshMaterial3d(shoals),
                MeshTag::new(0),
            ))
            .id(),
        commands
            .spawn((drawn("Warm-up sky"), MeshMaterial3d(sky)))
            .id(),
        commands
            .spawn((drawn("Warm-up cloud"), MeshMaterial3d(cloud)))
            .id(),
        camera,
        sun,
    ];
    RegionWarmup {
        entities,
        camera,
        sun,
        phase: WarmupPhase::MainPass,
        ground: drawn_at_once.then_some(paint),
        secondary: Some(SecondaryWarmup {
            grid,
            palette,
            buffer,
            volcanic_features,
            inner_water: fields.inner_water,
            apron_water: fields.apron_water,
            drawn_at_once,
            next_batch: 0,
            last_batch_frame: None,
            stagger: cfg!(all(feature = "webgl", target_arch = "wasm32")),
            boulder_mesh: None,
        }),
        last_secondary_frame: 0,
    }
}

#[instrument(level = "debug", skip_all)]
fn spawn_secondary_batch(
    commands: &mut Commands,
    assets: &mut WarmupAssets,
    secondary: &mut SecondaryWarmup,
    batch: u8,
) -> Vec<Entity> {
    let WarmupAssets {
        images,
        meshes,
        underwater: underwater_m,
        submerged: submerged_m,
        fly: fly_m,
        scatter: scatter_m,
        plant: plant_m,
        settlement: settlement_m,
        standard: standard_m,
        surface: surface_m,
        ..
    } = assets;
    let drawn_at_once = secondary.drawn_at_once;
    let mut stand_in = |mesh: Mesh| {
        meshes.add(if drawn_at_once {
            mesh
        } else {
            mesh.with_inserted_indices(Indices::U32(Vec::new()))
        })
    };
    let layer = RenderLayers::layer(WARMUP_LAYER);
    match batch {
        0 => {
            let fly_mesh = stand_in(dragonfly_mesh());
            let fly = |name: &'static str, material: Handle<DragonflyMaterial>| {
                (
                    Name::new(name),
                    Mesh3d(fly_mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    NotShadowCaster,
                    layer.clone(),
                )
            };
            let scatter_water = crate::scatter::ScatterWater::of(
                &secondary.buffer,
                &secondary.volcanic_features,
                &secondary.inner_water,
                &secondary.apron_water,
            );
            let [boulder_mesh, ..] = boulder_meshes();
            let boulder_mesh = stand_in(boulder_mesh);
            secondary.boulder_mesh = Some(boulder_mesh.clone());
            let boulder = (
                Name::new("Warm-up boulder"),
                Mesh3d(boulder_mesh),
                MeshMaterial3d(scatter_m.add(scatter_material(
                    &secondary.palette,
                    boulder_look(&secondary.grid),
                    &scatter_water,
                ))),
                MeshTag::new(0),
                Transform::IDENTITY,
                NoFrustumCulling,
                NotShadowCaster,
                layer.clone(),
            );
            let field_boulder = (
                Name::new("Warm-up field boulder"),
                Mesh3d(stand_in(boulder_meshes_fine()[0].clone())),
                MeshMaterial3d(
                    scatter_m.add(field_boulder_material(&secondary.palette, &scatter_water)),
                ),
                MeshTag::new(0),
                PLANT_WARMUP_RANGE.visibility_range(),
                Transform::IDENTITY,
                NoFrustumCulling,
                NotShadowCaster,
                layer.clone(),
            );
            let collar = (
                Name::new("Warm-up foam collar"),
                Mesh3d(stand_in(foam_collar_mesh())),
                MeshMaterial3d(
                    scatter_m.add(foam_collar_material(&secondary.palette, &scatter_water)),
                ),
                MeshTag::new(0),
                Transform::IDENTITY,
                NoFrustumCulling,
                NotShadowCaster,
                layer.clone(),
            );
            vec![
                commands
                    .spawn(fly("Warm-up dragonfly body", fly_m.add(body_material())))
                    .id(),
                commands
                    .spawn(fly("Warm-up dragonfly wings", fly_m.add(wing_material())))
                    .id(),
                commands.spawn(boulder).id(),
                commands.spawn(field_boulder).id(),
                commands.spawn(collar).id(),
            ]
        }
        1 => {
            let card = stand_in(plant_card_mesh());
            let mut plant = |name: &'static str, surface: PlantSurface| {
                (
                    Name::new(name),
                    Mesh3d(card.clone()),
                    MeshMaterial3d(plant_m.add(plant_material(&secondary.palette, surface))),
                    MeshTag::new(0),
                    PLANT_WARMUP_RANGE.visibility_range(),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    NotShadowCaster,
                    layer.clone(),
                )
            };
            let plants = [
                plant("Warm-up plant trunk", PlantSurface::Solid),
                plant("Warm-up plant foliage", PlantSurface::Foliage),
            ];
            let crowds = [PlantSurface::Solid, PlantSurface::Foliage]
                .into_iter()
                .map(|surface| {
                    let mut material = plant_material(&secondary.palette, surface);
                    material.extension.crowd = true;
                    let material = MeshMaterial3d(plant_m.add(material));
                    let mut stand_in = commands.spawn(plants[0].clone());
                    stand_in
                        .insert((Name::new("Warm-up plant crowd"), material, LoneCrowd))
                        .remove::<VisibilityRange>()
                        .id()
                })
                .collect::<Vec<_>>();
            let mut entities = Vec::with_capacity(4);
            entities.extend(plants.map(|p| commands.spawn(p).id()));
            entities.extend(crowds);
            entities
        }
        2 => {
            // The game's own: what is on them doesn't change a pipeline, and a second pair would
            // take a browser a second to work out.
            let (kit_colour, kit_normal) = ensure_kit_textures(images);
            let settlement_mesh = stand_in(block_mesh());
            let family = &shipped_kits().families[0];
            let block_crowd = commands
                .spawn((
                    Name::new("Warm-up building crowd"),
                    Mesh3d(settlement_mesh.clone()),
                    MeshMaterial3d(settlement_m.add(settlement_crowd_material(
                        family,
                        &kit_colour,
                        &kit_normal,
                    ))),
                    MeshTag::new(0),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    NotShadowCaster,
                    LoneBuildingCrowd,
                    layer.clone(),
                ))
                .id();
            let full_building = commands
                .spawn((
                    Name::new("Warm-up full building"),
                    Mesh3d(settlement_mesh),
                    MeshMaterial3d(settlement_m.add(settlement_material(
                        family,
                        &kit_colour,
                        &kit_normal,
                    ))),
                    MeshTag::new(0),
                    PLANT_WARMUP_RANGE.visibility_range(),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    layer.clone(),
                ))
                .id();
            let under_mesh = stand_in(surface_mesh());
            let mut under = |name: &'static str, part: UnderwaterPart| {
                (
                    Name::new(name),
                    Mesh3d(under_mesh.clone()),
                    MeshMaterial3d(underwater_m.add(UnderwaterMaterial::unseen(part))),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    NotShadowCaster,
                    layer.clone(),
                )
            };
            let under = [
                under("Warm-up water from below", UnderwaterPart::Surface),
                under("Warm-up specks in the water", UnderwaterPart::Specks),
            ];
            let bed_mesh = stand_in(stand_in_mesh());
            let submerged = [
                ("Warm-up stone on the bed", submerged_material(0.7)),
                ("Warm-up growth on the bed", growth_material()),
                ("Warm-up jelly in the water", clear_material(0.45)),
            ]
            .map(|(name, material)| {
                (
                    Name::new(name),
                    Mesh3d(bed_mesh.clone()),
                    MeshMaterial3d(submerged_m.add(material)),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    NotShadowCaster,
                    layer.clone(),
                )
            });
            let mut entities = vec![block_crowd, full_building];
            entities.extend(under.map(|p| commands.spawn(p).id()));
            entities.extend(submerged.map(|part| commands.spawn(part).id()));
            entities
        }
        _ => {
            #[cfg(any(test, all(feature = "webgl", target_arch = "wasm32")))]
            {
                let boulder_mesh = secondary
                    .boulder_mesh
                    .as_ref()
                    .expect("batch 0 spawns before batch 3");
                let uv_mesh = stand_in(Mesh::from(Cuboid::from_length(1.0)));
                let tar_mesh = stand_in(crate::landmarks::surface::road_mesh(Mesh::from(
                    Cuboid::from_length(1.0),
                )));
                spawn_standard_warmup(
                    commands,
                    images,
                    (standard_m, surface_m),
                    boulder_mesh,
                    &uv_mesh,
                    &tar_mesh,
                    &layer,
                )
                .to_vec()
            }
            #[cfg(not(any(test, all(feature = "webgl", target_arch = "wasm32"))))]
            {
                let _ = (standard_m, surface_m);
                Vec::new()
            }
        }
    }
}

/// Stand-ins for Bevy's `StandardMaterial` pipelines used in regions (landmarks, ground roads,
/// surveyed roofs/concrete, and translucent/double-sided props) and the textured ones (landmarks'
/// surfaces, asphalt on decks and on the ground), so WebGL2 links them during the
/// post-interactive warm-up phase instead of mid-flight.
#[cfg(any(test, all(feature = "webgl", target_arch = "wasm32")))]
fn spawn_standard_warmup(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    (standard_m, surface_m): (&mut Assets<StandardMaterial>, &mut Assets<SurfaceMaterial>),
    pos_normal_mesh: &Handle<Mesh>,
    uv_mesh: &Handle<Mesh>,
    tar_mesh: &Handle<Mesh>,
    layer: &RenderLayers,
) -> [Entity; 6] {
    let pixel = images.add(Image::new_fill(
        bevy::render::render_resource::Extent3d::default(),
        bevy::render::render_resource::TextureDimension::D2,
        &[255, 255, 255, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));
    let matte = standard_m.add(crate::landmarks::material([180, 175, 165]));
    let road = standard_m.add(StandardMaterial {
        depth_bias: 200.0,
        ..crate::landmarks::material([120, 120, 120])
    });
    let textured = standard_m.add(StandardMaterial {
        base_color_texture: Some(pixel.clone()),
        emissive_texture: Some(pixel),
        ..crate::landmarks::material([255, 255, 255])
    });
    let blended = standard_m.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..crate::landmarks::material([220, 220, 220])
    });
    let mut tar = |name: &'static str, depth_bias: f32| {
        commands
            .spawn((
                Name::new(name),
                Mesh3d(tar_mesh.clone()),
                MeshMaterial3d(
                    surface_m.add(crate::landmarks::surface::asphalt([90, 90, 90], depth_bias)),
                ),
                Transform::IDENTITY,
                NoFrustumCulling,
                layer.clone(),
            ))
            .id()
    };
    let deck = tar("Warm-up textured surface", 0.0);
    let street = tar("Warm-up asphalt street", 200.0);
    [
        deck,
        street,
        commands
            .spawn((
                Name::new("Warm-up standard matte"),
                Mesh3d(pos_normal_mesh.clone()),
                MeshMaterial3d(matte),
                Transform::IDENTITY,
                NoFrustumCulling,
                layer.clone(),
            ))
            .id(),
        commands
            .spawn((
                Name::new("Warm-up standard road"),
                Mesh3d(pos_normal_mesh.clone()),
                MeshMaterial3d(road),
                Transform::IDENTITY,
                NoFrustumCulling,
                NotShadowCaster,
                layer.clone(),
            ))
            .id(),
        commands
            .spawn((
                Name::new("Warm-up standard textured"),
                Mesh3d(uv_mesh.clone()),
                MeshMaterial3d(textured),
                Transform::IDENTITY,
                NoFrustumCulling,
                layer.clone(),
            ))
            .id(),
        commands
            .spawn((
                Name::new("Warm-up standard blended"),
                Mesh3d(uv_mesh.clone()),
                MeshMaterial3d(blended),
                Transform::IDENTITY,
                NoFrustumCulling,
                NotShadowCaster,
                layer.clone(),
            ))
            .id(),
    ]
}

#[cfg(test)]
mod tests {
    use bevy::asset::AssetPlugin;

    use super::*;
    use crate::cloud::CloudMaterial;
    use crate::creature::{ATTRIBUTE_WING, DragonflyMaterial};
    use crate::plants::PlantMaterial;
    use crate::scene::RegionCamera;
    use bevy::mesh::PrimitiveTopology;

    #[test]
    fn the_warm_up_runs_once_and_takes_shadows_after_the_globe() {
        use GlobeRenderStatus as S;
        use WarmupAction as A;
        use WarmupPhase as P;
        let interactive = S::Interactive { first_frame: 9 };
        let failed = S::Failed("no adapter".into());
        let act = |status: &S, phase, done, clean, ground_done, secondary_done| {
            warmup_action(status, phase, done, clean, ground_done, secondary_done)
        };
        // Starts only behind the loading screen, and only once.
        assert_eq!(act(&S::LoadingData, None, false, 0, false, false), A::Start);
        assert_eq!(
            act(&S::PreparingGpu, None, false, 0, false, false),
            A::Start
        );
        assert_eq!(act(&S::PreparingGpu, None, true, 0, false, false), A::Wait);
        assert_eq!(act(&interactive, None, false, 9, false, false), A::Wait);
        assert_eq!(act(&interactive, None, true, 9, false, false), A::Wait);
        // The main pass holds behind the loading screen.
        assert_eq!(
            act(&S::PreparingGpu, Some(P::MainPass), false, 9, false, false),
            A::Phase(P::MainPass)
        );
        // Ground phase once the globe is interactive (unless skipped), never on a failed one.
        assert_eq!(
            act(&interactive, Some(P::MainPass), false, 9, false, false),
            A::Phase(P::Ground { frames: 0 })
        );
        assert_eq!(
            act(&interactive, Some(P::MainPass), false, 9, true, false),
            A::Phase(P::Shadows { frames: 0 })
        );
        assert_eq!(
            act(&failed, Some(P::MainPass), false, 9, false, false),
            A::Phase(P::Retiring { frames: 0 })
        );
        // The ground phase holds until ground_done or GROUND_MAX_FRAMES, or retires on failure.
        assert_eq!(
            act(
                &interactive,
                Some(P::Ground { frames: 0 }),
                false,
                99,
                false,
                false
            ),
            A::Phase(P::Ground { frames: 1 })
        );
        assert_eq!(
            act(
                &interactive,
                Some(P::Ground { frames: 3 }),
                false,
                99,
                true,
                false
            ),
            A::Phase(P::Shadows { frames: 0 })
        );
        assert_eq!(
            act(
                &interactive,
                Some(P::Ground {
                    frames: GROUND_MAX_FRAMES
                }),
                false,
                0,
                false,
                false
            ),
            A::Phase(P::Shadows { frames: 0 })
        );
        assert_eq!(
            act(
                &failed,
                Some(P::Ground { frames: 1 }),
                false,
                0,
                false,
                false
            ),
            A::Phase(P::Retiring { frames: 0 })
        );
        // The shadow phase waits for its secondary batches, minimum frames, and a clean probe.
        assert_eq!(
            act(
                &interactive,
                Some(P::Shadows { frames: 0 }),
                false,
                99,
                true,
                true
            ),
            A::Phase(P::Shadows { frames: 1 })
        );
        let late = P::Shadows {
            frames: SHADOW_MIN_FRAMES,
        };
        assert_eq!(
            act(
                &interactive,
                Some(late),
                false,
                CLEAN_FRAMES - 1,
                true,
                true
            ),
            A::Phase(P::Shadows {
                frames: SHADOW_MIN_FRAMES + 1
            })
        );
        assert_eq!(
            act(&interactive, Some(late), false, CLEAN_FRAMES, true, false),
            A::Phase(P::Shadows {
                frames: SHADOW_MIN_FRAMES + 1
            })
        );
        assert_eq!(
            act(&interactive, Some(late), false, CLEAN_FRAMES, true, true),
            A::Phase(P::Retiring { frames: 0 })
        );
        // ...but not forever.
        let stuck = P::Shadows {
            frames: SHADOW_MAX_FRAMES,
        };
        assert_eq!(
            act(&interactive, Some(stuck), false, 0, true, false),
            A::Phase(P::Retiring { frames: 0 })
        );
        // Retiring: a few frames with everything off, then despawned.
        assert_eq!(
            act(
                &interactive,
                Some(P::Retiring { frames: 0 }),
                false,
                0,
                true,
                true
            ),
            A::Phase(P::Retiring { frames: 1 })
        );
        assert_eq!(
            act(
                &interactive,
                Some(P::Retiring {
                    frames: RETIRE_FRAMES
                }),
                false,
                0,
                true,
                true
            ),
            A::Despawn
        );
    }

    fn warmup_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ShaderBuffer>()
            .init_asset::<TerrainMaterial>()
            .init_asset::<WaterMaterial>()
            .init_asset::<SkyMaterial>()
            .init_asset::<CloudMaterial>()
            .init_asset::<UnderwaterMaterial>()
            .init_asset::<SubmergedMaterial>()
            .init_asset::<DragonflyMaterial>()
            .init_asset::<ScatterMaterial>()
            .init_asset::<PlantMaterial>()
            .init_asset::<SettlementMaterial>()
            .init_asset::<StandardMaterial>()
            .init_asset::<SurfaceMaterial>()
            .add_plugins(RegionWarmupPlugin);
        app
    }

    fn advance_to_shadows(app: &mut App) {
        for _ in 0..=GROUND_LINE_FRAMES + 4 {
            if matches!(
                app.world().resource::<RegionWarmup>().phase,
                WarmupPhase::Shadows { .. }
            ) {
                return;
            }
            app.update();
        }
        panic!(
            "warm-up did not reach Shadows phase; stuck at {:?}",
            app.world().resource::<RegionWarmup>().phase
        );
    }

    fn asset_counts(app: &App) -> [usize; 15] {
        let w = app.world();
        [
            w.resource::<Assets<Image>>().len(),
            w.resource::<Assets<Mesh>>().len(),
            w.resource::<Assets<ShaderBuffer>>().len(),
            w.resource::<Assets<TerrainMaterial>>().len(),
            w.resource::<Assets<WaterMaterial>>().len(),
            w.resource::<Assets<SkyMaterial>>().len(),
            w.resource::<Assets<CloudMaterial>>().len(),
            w.resource::<Assets<UnderwaterMaterial>>().len(),
            w.resource::<Assets<SubmergedMaterial>>().len(),
            w.resource::<Assets<DragonflyMaterial>>().len(),
            w.resource::<Assets<ScatterMaterial>>().len(),
            w.resource::<Assets<PlantMaterial>>().len(),
            w.resource::<Assets<SettlementMaterial>>().len(),
            w.resource::<Assets<StandardMaterial>>().len(),
            w.resource::<Assets<SurfaceMaterial>>().len(),
        ]
    }

    #[test]
    fn software_webgl_makes_the_pipelines_and_draws_nothing() {
        let adapter = |backend, device_type, name: &str| AdapterInfo {
            name: name.into(),
            ..AdapterInfo::new(device_type, backend)
        };
        let chrome = adapter(Backend::Gl, DeviceType::Cpu, "ANGLE (Google, SwiftShader)");
        let webgpu_cpu = adapter(Backend::BrowserWebGpu, DeviceType::Cpu, "");
        let windows = "ANGLE (Microsoft, Microsoft Basic Render Driver Direct3D11 vs_5_0 ps_5_0)";
        let slow = builds_shaders_slowly_at_first_draw;
        assert!(slow(&chrome));
        assert!(slow(&webgpu_cpu));
        assert!(slow(&adapter(Backend::Gl, DeviceType::Other, windows)));
        assert!(!slow(&adapter(
            Backend::BrowserWebGpu,
            DeviceType::Other,
            ""
        )));
        assert!(!slow(&adapter(
            Backend::Gl,
            DeviceType::Other,
            "ANGLE (Apple, M4)"
        )));
        assert!(!slow(&adapter(
            Backend::Vulkan,
            DeviceType::Cpu,
            "llvmpipe"
        )));

        let triangles = |adapter: Option<AdapterInfo>| {
            let mut app = warmup_app();
            if let Some(adapter) = adapter {
                app.insert_resource(RenderAdapterInfo::new(adapter));
            }
            app.insert_resource(GlobeRenderStatus::PreparingGpu);
            app.update();
            *app.world_mut().resource_mut::<GlobeRenderStatus>() =
                GlobeRenderStatus::Interactive { first_frame: 1 };
            app.update();
            let ground = app.world().contains_resource::<GroundWarmUp>();
            advance_to_shadows(&mut app);
            let meshes = app.world().resource::<Assets<Mesh>>();
            let counts = meshes.iter().map(|(_, mesh)| {
                assert!(mesh.count_vertices() > 0);
                mesh.indices().map_or(mesh.count_vertices(), Indices::len)
            });
            (counts.collect::<Vec<_>>(), ground)
        };
        let (drawn, ground) = triangles(None);
        assert!(drawn.len() == 12 && !drawn.contains(&0), "{drawn:?}");
        assert!(ground, "the ground's tiles are drawn too");
        assert_eq!(triangles(Some(chrome)), (vec![0; 12], false));
        assert_eq!(triangles(Some(webgpu_cpu)), (vec![0; 12], false));
    }

    /// Review Focus 5's rule for the warm-up: it leaves no entity and no asset behind.
    #[test]
    fn the_warm_up_leaves_nothing_behind() {
        let mut app = warmup_app();
        app.update();
        assert!(app.world().get_resource::<RegionWarmup>().is_none());
        assert_eq!(asset_counts(&app), [0; 15]);

        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        let entities = app.world().resource::<RegionWarmup>().entities.clone();
        assert_eq!(
            entities.len(),
            8,
            "core stand-ins only behind the loading screen"
        );
        // Its camera has no clusters (ruling R28), without the app-wide observer.
        crate::clusters::assert_no_clusters(app.world_mut());
        // Behind the loading screen only core terrain/sea/sky/cloud assets are created.
        assert_eq!(
            asset_counts(&app),
            [14, 2, 3, 1, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        {
            let world = app.world_mut();
            // Everything on its own layer, none of it the region's camera or sun.
            for &e in &entities {
                let layers = world.get::<RenderLayers>(e).expect("a layer");
                assert_eq!(*layers, RenderLayers::layer(WARMUP_LAYER));
            }
            assert_eq!(world.query::<&RegionCamera>().iter(world).count(), 0);
            let mut cameras = world.query::<(&Camera, &RenderTarget)>();
            let (camera, target) = cameras.single(world).unwrap();
            assert!(camera.is_active);
            assert_eq!(camera.order, WARMUP_CAMERA_ORDER);
            let image = world
                .resource::<Assets<Image>>()
                .get(target.as_image().unwrap())
                .unwrap();
            assert_eq!((image.width(), image.height()), (1, 1));
            assert_eq!(image.texture_descriptor.format, WARMUP_TARGET_FORMAT);
            // No shadows behind the loading screen.
            let mut suns = world.query::<&DirectionalLight>();
            assert!(!suns.single(world).unwrap().shadow_maps_enabled);
        }
        // It stays while the globe prepares.
        app.update();
        assert_eq!(app.world().resource::<RegionWarmup>().entities, entities);

        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 30 };
        let parts = |app: &App| {
            let warmup = app.world().resource::<RegionWarmup>();
            let world = app.world();
            (
                warmup.phase,
                world.get::<Camera>(warmup.camera).unwrap().is_active,
                world
                    .get::<DirectionalLight>(warmup.sun)
                    .unwrap()
                    .shadow_maps_enabled,
            )
        };
        // First, the ground phase runs alone with shadows still off.
        app.update();
        assert_eq!(
            parts(&app),
            (WarmupPhase::Ground { frames: 0 }, true, false)
        );
        assert_eq!(app.world().resource::<RegionWarmup>().entities.len(), 8);
        // The ground's shader waits until its line has been on the screen.
        let due = |app: &App| app.world().resource::<GroundWarmUp>().due;
        assert!(!due(&app));
        for frame in 1..=GROUND_LINE_FRAMES {
            app.update();
            assert_eq!(
                parts(&app),
                (WarmupPhase::Ground { frames: frame }, true, false)
            );
            assert_eq!(due(&app), frame >= GROUND_LINE_FRAMES);
        }
        // Then GroundWarmUp clears and Shadows starts with shadows on and secondary stand-ins.
        app.update();
        let entities = app.world().resource::<RegionWarmup>().entities.clone();
        assert_eq!(entities.len(), 30);
        assert_eq!(
            asset_counts(&app),
            [17, 12, 3, 1, 2, 1, 1, 2, 3, 2, 3, 4, 2, 4, 2]
        );
        assert!(!app.world().contains_resource::<GroundWarmUp>());
        assert_eq!(
            parts(&app),
            (WarmupPhase::Shadows { frames: 0 }, true, true)
        );
        for _ in 1..=SHADOW_MIN_FRAMES + 1 {
            app.update();
        }
        // Then the camera stops and the shadows go off, the entities still there.
        assert_eq!(
            parts(&app),
            (WarmupPhase::Retiring { frames: 0 }, false, false)
        );
        // Then they go. Freeing cascades over a few frames: entities, then materials, then
        // their textures.
        for _ in 0..RETIRE_FRAMES + 4 {
            app.update();
        }
        assert!(app.world().get_resource::<RegionWarmup>().is_none());
        assert!(!app.world().contains_resource::<GroundWarmUp>());
        for e in entities {
            assert!(app.world().get_entity(e).is_err());
        }
        // But the kits' two texture arrays, which are the game's own.
        let mut left = [0; 15];
        left[0] = 2;
        assert_eq!(asset_counts(&app), left);
        // Never again.
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        assert!(app.world().get_resource::<RegionWarmup>().is_none());
    }

    #[test]
    fn ground_warmup_waits_for_first_draw_before_spawning_secondary_stand_ins() {
        let mut app = warmup_app();
        app.insert_resource(GroundFirstDrawInstalled);
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        app.update();
        assert_eq!(
            app.world().resource::<RegionWarmup>().phase,
            WarmupPhase::Ground { frames: 0 }
        );
        for _ in 0..GROUND_LINE_FRAMES + 5 {
            app.update();
        }
        let warmup = app.world().resource::<RegionWarmup>();
        assert!(matches!(warmup.phase, WarmupPhase::Ground { .. }));
        assert_eq!(warmup.entities.len(), 8);
        assert!(
            !app.world()
                .get::<DirectionalLight>(warmup.sun)
                .unwrap()
                .shadow_maps_enabled
        );
        let ground = app.world().resource::<GroundWarmUp>();
        assert!(ground.due);
        ground
            .drawn
            .store(true, std::sync::atomic::Ordering::Release);

        app.update();
        let warmup = app.world().resource::<RegionWarmup>();
        assert_eq!(warmup.phase, WarmupPhase::Shadows { frames: 0 });
        assert_eq!(warmup.entities.len(), 30);
        assert!(!app.world().contains_resource::<GroundWarmUp>());
        assert!(
            app.world()
                .get::<DirectionalLight>(warmup.sun)
                .unwrap()
                .shadow_maps_enabled
        );
    }

    #[test]
    fn staggered_secondary_warmup_spawns_batches_across_frames_and_retires_cleanly() {
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        app.world_mut()
            .resource_mut::<RegionWarmup>()
            .secondary
            .as_mut()
            .unwrap()
            .stagger = true;
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        advance_to_shadows(&mut app);

        let expected = [13, 17, 24, 30];
        let count = |app: &App| app.world().resource::<RegionWarmup>().entities.len();
        assert_eq!(count(&app), expected[0]);
        for &target in &expected[1..] {
            for _ in 1..SECONDARY_BATCH_GAP_FRAMES {
                app.update();
                assert!(count(&app) < target);
            }
            app.update();
            assert_eq!(count(&app), target);
        }
        let last_frame = app.world().resource::<RegionWarmup>().last_secondary_frame;
        assert_eq!(
            last_frame,
            (expected.len() as u32 - 1) * SECONDARY_BATCH_GAP_FRAMES
        );
        for step in 1..=SHADOW_MIN_FRAMES {
            app.update();
            assert_eq!(
                app.world().resource::<RegionWarmup>().phase,
                WarmupPhase::Shadows {
                    frames: last_frame + step
                }
            );
        }
        app.update();
        assert_eq!(
            app.world().resource::<RegionWarmup>().phase,
            WarmupPhase::Retiring { frames: 0 }
        );
        for _ in 0..RETIRE_FRAMES + 4 {
            app.update();
        }
        assert!(app.world().get_resource::<RegionWarmup>().is_none());
        assert!(!app.world().contains_resource::<GroundWarmUp>());
        let mut left = [0; 15];
        left[0] = 2;
        assert_eq!(asset_counts(&app), left);
    }

    /// The region camera draws the dragonfly too: its body (opaque) and wings (blended) must
    /// not compile on the first region frame (final review).
    #[test]
    fn the_warm_up_draws_the_dragonfly() {
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        advance_to_shadows(&mut app);
        let entities = app.world().resource::<RegionWarmup>().entities.clone();
        let world = app.world_mut();
        let mut flies = world.query::<(Entity, &Mesh3d, &MeshMaterial3d<DragonflyMaterial>)>();
        let flies: Vec<_> = flies
            .iter(world)
            .map(|(e, m, mat)| (e, m.0.clone(), mat.0.clone()))
            .collect();
        assert_eq!(flies.len(), 2, "a body and wings");
        let materials = world.resource::<Assets<DragonflyMaterial>>();
        let mut modes: Vec<_> = flies
            .iter()
            .map(|(_, _, mat)| materials.get(mat).unwrap().base.alpha_mode)
            .collect();
        modes.sort_by_key(|m| format!("{m:?}"));
        assert_eq!(modes, [AlphaMode::Blend, AlphaMode::Opaque]);
        let meshes = world.resource::<Assets<Mesh>>();
        for (e, mesh, _) in &flies {
            assert!(entities.contains(e));
            // The real fly's vertex layout: the wing attribute the flap reads.
            assert!(meshes.get(mesh).unwrap().contains_attribute(ATTRIBUTE_WING));
            assert_eq!(
                *world.get::<RenderLayers>(*e).unwrap(),
                RenderLayers::layer(WARMUP_LAYER)
            );
        }
    }

    /// The warm-up's sea binds both water textures (Task 8), built from the stand-in grid's
    /// dry fields like the real region's: a pipeline's key doesn't depend on the data.
    #[test]
    fn the_warm_up_draws_the_new_water() {
        use bevy::render::render_resource::TextureFormat;
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        let entities = app.world().resource::<RegionWarmup>().entities.clone();
        let world = app.world_mut();
        let mut seas = world.query::<(Entity, &MeshMaterial3d<WaterMaterial>)>();
        let seas: Vec<_> = seas.iter(world).map(|(e, m)| (e, m.0.clone())).collect();
        // The solid water, then the see-through shallows: two pipelines.
        assert_eq!(seas.len(), 2);
        assert!(seas.iter().all(|(sea, _)| entities.contains(sea)));
        let materials = world.resource::<Assets<WaterMaterial>>();
        let [material, shoals] = [0, 1].map(|k| materials.get(&seas[k].1).unwrap().clone());
        let modes = [&material, &shoals].map(|m| m.base.alpha_mode);
        assert_eq!(modes, [AlphaMode::Mask(0.0), AlphaMode::Blend]);
        let images = world.resource::<Assets<Image>>();
        let grid = warmup_grid();
        for (handle, field) in [
            (&material.extension.inner_water, &grid.inner),
            (&material.extension.apron_water, &grid.apron),
        ] {
            let image = images
                .get(handle)
                .expect("a water texture held by the warm-up sea");
            assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba32Uint);
            assert_eq!(image.size(), UVec2::splat(field.res()));
        }
        assert_ne!(
            material.extension.inner_water,
            material.extension.apron_water
        );
    }

    /// The region camera draws the boulders (Task 9): a stand-in boulder warms their pipeline
    /// with the real key: a boulder mesh (positions and normals), the boulders' material from
    /// the same constructor over a live palette, a `MeshTag`, and no dithered visibility range.
    /// A stand-in field boulder (M4 Task 10) warms theirs: the field material, a dithered range.
    #[test]
    fn the_warm_up_draws_the_boulders() {
        use crate::boulders::{boulder_look, boulder_meshes};
        use crate::scatter::scatter_material;
        use bevy::camera::visibility::VisibilityRange;
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        advance_to_shadows(&mut app);
        let entities = app.world().resource::<RegionWarmup>().entities.clone();
        let world = app.world_mut();
        let mut rocks = world.query::<(
            Entity,
            &Mesh3d,
            &MeshMaterial3d<ScatterMaterial>,
            Has<MeshTag>,
            Option<&VisibilityRange>,
        )>();
        let rocks: Vec<_> = rocks
            .iter(world)
            .map(|(e, m, mat, tag, range)| (e, m.0.clone(), mat.0.clone(), tag, range.cloned()))
            .collect();
        assert_eq!(
            rocks.len(),
            3,
            "a boulder, a field boulder and a foam collar"
        );
        // The collar: the real collar mesh and material, alpha-masked, tagged.
        let materials = world.resource::<Assets<ScatterMaterial>>();
        let (collar, solid): (Vec<_>, Vec<_>) = rocks
            .iter()
            .cloned()
            .partition(|r| materials.get(&r.2).unwrap().base.alpha_mode != AlphaMode::Opaque);
        // The field boulder: its material's look and a dithered range, tagged.
        let (field, boulder): (Vec<_>, Vec<_>) = solid
            .into_iter()
            .partition(|r| r.4.as_ref().is_some_and(|range| !range.is_abrupt()));
        assert_eq!((field.len(), boulder.len()), (1, 1));
        let (fe, _, fmat, ftag, _) = field[0].clone();
        assert!(entities.contains(&fe) && ftag);
        let want = crate::boulders::field_boulder_material(
            &Handle::default(),
            &crate::scatter::ScatterWater::default(),
        );
        assert_eq!(
            materials.get(&fmat).unwrap().extension.look,
            want.extension.look
        );
        let (ce, cmesh, cmat, ctag, crange) = collar[0].clone();
        assert!(entities.contains(&ce) && ctag && crange.is_none());
        let want = crate::boulders::foam_collar_material(
            &Handle::default(),
            &crate::scatter::ScatterWater::default(),
        );
        let got = materials.get(&cmat).unwrap();
        assert_eq!(got.base.alpha_mode, want.base.alpha_mode);
        assert_eq!(got.extension.look, want.extension.look);
        let cmesh = world.resource::<Assets<Mesh>>().get(&cmesh).unwrap();
        let real = crate::boulders::foam_collar_mesh();
        let ids = |m: &Mesh| m.attributes().map(|(a, _)| a.id).collect::<Vec<_>>();
        assert_eq!(ids(cmesh), ids(&real));
        let (e, mesh, material, tagged, range) = boulder[0].clone();
        assert!(entities.contains(&e));
        assert!(tagged, "a MeshTag, as every pooled boulder has");
        assert!(range.is_none_or(|r| r.is_abrupt()), "no dithered pipeline");
        assert_eq!(
            *world.get::<RenderLayers>(e).unwrap(),
            RenderLayers::layer(WARMUP_LAYER)
        );
        // The real boulders' vertex layout and topology.
        let real = &boulder_meshes()[0];
        let mesh = world.resource::<Assets<Mesh>>().get(&mesh).unwrap();
        let ids = |m: &Mesh| m.attributes().map(|(a, _)| a.id).collect::<Vec<_>>();
        assert_eq!(ids(mesh), ids(real));
        assert_eq!(mesh.primitive_topology(), real.primitive_topology());
        assert_eq!(mesh.indices().is_some(), real.indices().is_some());
        // The real material's constructor, over a palette the warm-up holds.
        let material = world
            .resource::<Assets<ScatterMaterial>>()
            .get(&material)
            .unwrap()
            .clone();
        let want = scatter_material(
            &material.extension.palette,
            boulder_look(&warmup_grid()),
            &crate::scatter::ScatterWater::default(),
        );
        assert_eq!(material.base.alpha_mode, want.base.alpha_mode);
        assert_eq!(material.extension.look, want.extension.look);
        let palette = world
            .resource::<Assets<Image>>()
            .get(&material.extension.palette)
            .expect("a palette held by the warm-up boulder");
        assert_eq!(palette.data, palette_image().data);
    }

    /// The region camera draws plants (M4 Task 7): two stand-ins warm both plant pipelines
    /// with the real keys: the plants' vertex layout, the opaque and the foliage material from
    /// the same constructor over a palette the warm-up holds, a `MeshTag`, and a dithered
    /// visibility range (every plant pool's is, so their pipelines have
    /// `VISIBILITY_RANGE_DITHER`) that draws them from the warm-up camera.
    #[test]
    fn the_warm_up_draws_a_plant() {
        use crate::plants::material::{PLANT_VERTEX_ATTRIBUTES, PlantSurface, plant_material};
        use bevy::camera::visibility::VisibilityRange;
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        advance_to_shadows(&mut app);
        let warmup = app.world().resource::<RegionWarmup>();
        let (entities, camera) = (warmup.entities.clone(), warmup.camera);
        let world = app.world_mut();
        let eye = world.get::<Transform>(camera).unwrap().translation;
        // The region camera's depth prepass (M4 Task 13c): the plants' prepass pipelines warm,
        // and every main-pass pipeline has the prepass's key.
        assert!(
            world
                .get::<bevy::core_pipeline::prepass::DepthPrepass>(camera)
                .is_some()
        );
        let mut plants = world.query_filtered::<(
            Entity,
            &Mesh3d,
            &MeshMaterial3d<PlantMaterial>,
            &Transform,
            Has<MeshTag>,
            Option<&VisibilityRange>,
        ), Without<LoneCrowd>>();
        let plants: Vec<_> = plants
            .iter(world)
            .map(|(e, m, mat, t, tag, range)| {
                (e, m.0.clone(), mat.0.clone(), *t, tag, range.cloned())
            })
            .collect();
        assert_eq!(plants.len(), 2, "a trunk and foliage");
        let materials = world.resource::<Assets<PlantMaterial>>();
        let mut modes: Vec<_> = plants
            .iter()
            .map(|p| materials.get(&p.2).unwrap().base.alpha_mode)
            .collect();
        modes.sort_by_key(|m| format!("{m:?}"));
        assert_eq!(modes, [AlphaMode::Mask(0.5), AlphaMode::Opaque]);
        for (e, mesh, material, transform, tagged, range) in plants {
            assert!(entities.contains(&e));
            assert!(tagged, "a MeshTag, as every pooled plant has");
            assert_eq!(
                *world.get::<RenderLayers>(e).unwrap(),
                RenderLayers::layer(WARMUP_LAYER)
            );
            let range = range.expect("a visibility range");
            assert!(!range.is_abrupt(), "the dithered pipeline");
            let distance = (eye - transform.translation).length();
            assert!(
                range.is_visible_at_all(distance),
                "{distance} m: {:?}",
                (&range.start_margin, &range.end_margin)
            );
            // The plants' vertex layout.
            let mesh = world.resource::<Assets<Mesh>>().get(&mesh).unwrap();
            let ids: Vec<_> = mesh.attributes().map(|(a, _)| a.id).collect();
            let want: Vec<_> = PLANT_VERTEX_ATTRIBUTES.iter().map(|(a, _)| a.id).collect();
            assert_eq!(ids, want);
            assert_eq!(mesh.primitive_topology(), PrimitiveTopology::TriangleList);
            // The real constructor, over a palette the warm-up holds.
            let got = world
                .resource::<Assets<PlantMaterial>>()
                .get(&material)
                .unwrap()
                .clone();
            let surface = if got.base.alpha_mode == AlphaMode::Opaque {
                PlantSurface::Solid
            } else {
                PlantSurface::Foliage
            };
            let want = plant_material(&got.extension.palette, surface);
            assert_eq!(got.base.alpha_mode, want.base.alpha_mode);
            assert_eq!(got.base.cull_mode, want.base.cull_mode);
            assert_eq!(got.base.double_sided, want.base.double_sided);
            assert_eq!(got.extension.look, want.extension.look);
            let palette = world
                .resource::<Assets<Image>>()
                .get(&got.extension.palette)
                .expect("a palette held by the warm-up plant");
            assert_eq!(palette.data, palette_image().data);
        }
    }

    /// Plants are drawn in crowds, whose pipelines are others than those of a plant by itself.
    #[test]
    fn the_warm_up_draws_a_crowd_of_each_plant_surface() {
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        advance_to_shadows(&mut app);
        let entities = app.world().resource::<RegionWarmup>().entities.clone();
        let world = app.world_mut();
        let mut crowds = world.query_filtered::<(
            Entity,
            &MeshMaterial3d<PlantMaterial>,
            &RenderLayers,
            Has<bevy::camera::visibility::VisibilityRange>,
        ), With<LoneCrowd>>();
        let materials = world.resource::<Assets<PlantMaterial>>();
        let mut modes = Vec::new();
        for (e, material, layers, ranged) in crowds.iter(world) {
            assert!(entities.contains(&e));
            assert_eq!(*layers, RenderLayers::layer(WARMUP_LAYER));
            assert!(!ranged, "a crowd fades its plants itself");
            let material = materials.get(&material.0).unwrap();
            assert!(material.extension.crowd);
            modes.push(material.base.alpha_mode);
        }
        modes.sort_by_key(|m| format!("{m:?}"));
        assert_eq!(modes, [AlphaMode::Mask(0.5), AlphaMode::Opaque]);
    }

    /// The warm-up cloud's depth is positive, so its plane never projects to an infinite clip
    /// z (Tint, the final review).
    #[test]
    fn the_warm_up_cloud_sits_at_a_finite_depth() {
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        let world = app.world();
        let clouds = world.resource::<Assets<CloudMaterial>>();
        let (_, cloud) = clouds.iter().next().unwrap();
        assert_eq!(cloud.params.state.x, 0.0, "clear: it draws nothing");
        assert!(cloud.params.state.y > 0.0, "{:?}", cloud.params.state);
    }

    #[test]
    fn the_warm_up_draws_full_settlements_and_standard_materials() {
        let mut app = warmup_app();
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 1 };
        advance_to_shadows(&mut app);
        let world = app.world_mut();
        let mut settlements = world.query::<(
            &MeshMaterial3d<SettlementMaterial>,
            Has<LoneBuildingCrowd>,
            Has<NotShadowCaster>,
        )>();
        let mut saw_crowd = false;
        let mut saw_full = false;
        let mats = world.resource::<Assets<SettlementMaterial>>();
        for (mat, crowd, no_shadow) in settlements.iter(world) {
            let ext = &mats.get(&mat.0).unwrap().extension;
            if crowd {
                assert!(ext.crowd && ext.block && no_shadow);
                saw_crowd = true;
            } else {
                assert!(!ext.crowd && !ext.block && !no_shadow);
                saw_full = true;
            }
        }
        assert!(saw_crowd && saw_full);
        assert_eq!(
            world
                .query::<&MeshMaterial3d<StandardMaterial>>()
                .iter(world)
                .count(),
            4
        );
        assert_eq!(
            world
                .query::<&MeshMaterial3d<SurfaceMaterial>>()
                .iter(world)
                .count(),
            2
        );
    }
}
