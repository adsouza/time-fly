//! CDLOD terrain in the shell (design spec §4.2, §6.3): the region's grid drawn as pooled patch
//! entities with Bevy's PBR lighting and shadows.
//!
//! - **Scene.** When an [`ActiveRegion`] appears, the plugin uploads its fields as eight
//!   textures (heights, surface codes, ecology and water, inner and apron), builds one grid mesh, one
//!   [`TerrainMaterial`] and one patch buffer, and spawns the [`RegionCamera`] and the
//!   [`TerrainSun`], then compacts the grid's river footprint for flight. A replaced
//!   region (a snapshot change, a hop) swaps the textures in place over four frames: the old
//!   water released on the swap frame, the new water on the next, nothing on the third while
//!   its staging drains, the heights, surface codes and ecology on the fourth
//!   ([`TerrainScene::steps_remaining`]), so the upload's memory never peaks with both water
//!   sets or both uploads' staging; navigation holds the cloud opaque meanwhile
//!   ([`REPLACE_EXTRA_HELD_FRAMES`]).
//!   A removed one despawns everything and drops every handle, so the GPU memory goes back to
//!   where it was.
//! - **Patches.** When the camera position or terrain changes, [`select_patches_into`] selects
//!   in region-local f64 (ruling R-P1), by the camera's height above the ground under it
//!   ([`ground_under_m`], also the shader's morph term, `TerrainParams.origin.z`).
//!   The patches are drawn in render space
//!   (`crate::render_origin`): the buffer carries the render origin's cells and the
//!   render-space camera, and the patches' bounds are render-space. Patch `i` goes into
//!   buffer slot `i`, drawn by the pool entity whose [`MeshTag`] is `i`. The pool only grows, in
//!   chunks of [`PATCH_POOL_CHUNK`] up to [`MAX_TERRAIN_PATCHES`]; spare entities are hidden,
//!   never despawned, while the region lasts.
//! - **View.** While the scene exists and [`TerrainSettings::visible`] is on, the region camera
//!   replaces the globe camera (see [`view`]).
//!
//! `F2` toggles the wireframe view ([`TerrainSettings::wireframe`]).

pub mod brisk;
pub mod clearings;
mod coarse_paint;
mod creeks;
mod estuaries;
pub mod events;
pub mod golf;
pub mod ground_tiles;
mod held_shadows;
pub mod holes;
pub mod landing_mark;
pub mod marks;
pub mod material;
mod noise_quality;
pub mod overlays;
mod patch_upload;
mod plain_material;
pub mod render_scale;
#[cfg(any(test, feature = "test-support"))]
pub mod testkit;
pub mod view;

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, RenderLayers, VisibilitySystems};
use bevy::light::SimulationLightSystems;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::BufferUsages;
use bevy::render::storage::ShaderBuffer;
use timefly_core::globe::EARTH_RADIUS_KM;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::detail::DETAIL_MAX_AMPLITUDE_M;
use timefly_core::terrain::{LodSettings, PATCH_QUADS, Patch, drawn_ground_m, select_patches_into};
use tracing::instrument;

use crate::application::flight::FlyEye;
use crate::application::view::{BedHere, DrawnRegion};
pub use crate::application::view::{RegionViewSystems, TerrainSceneSystems, TerrainSettings};
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::gpu_table::table;
use crate::region::ActiveRegion;
use crate::render_origin::{RenderOrigin, add_render_origin};
use crate::scene::{RegionCamera, TERRAIN_LAYER, full_sun_illumination};
use clearings::{TerrainClearings, clearing_slots};
use coarse_paint::{COARSE_PAINT_NOISE, gradient_cache};
pub use events::{
    RegionViewSwitched, TerrainPatchOverflow, TerrainQualityChanged, TerrainSceneChanged,
    TerrainWireframeToggled,
};
pub use golf::TerrainGolf;
use ground_tiles::SavedImages;
use holes::HoleArea;
use material::{
    BLOOMS, FLOWER_FIELDS, GroundPaint, MOUTHS, PATCH_INSTANCE_BYTES, PatchInstance,
    TERRAIN_PARAMS_BYTES, TerrainLook, TerrainMaterial, TerrainParams, add_terrain_shaders,
    banked_height_image, ecology_image, height_image, palette_image, patch_instance, surface_image,
    terrain_buffer_bytes, terrain_look, terrain_material, water_image, write_patch_slots,
};
pub use noise_quality::{NoiseQuality, NoiseTally, WEB_NOISE_SIMPLIFY_BELOW_FPS};
pub use overlays::{TerrainMappedFeatures, TerrainRailCuts};
pub use render_scale::{RenderScale, ScaleTally};
use render_scale::{add_render_scale, measure_frame_load, update_quality_ladder};
use view::{
    apply_view_ranges, deepen_cascades, fly_view_ranges, spawn_region_view, sync_region_view,
};

/// The most patches drawn at once: the patch buffer's slots and the pool's ceiling. Above
/// [`select_patches_into`]' worst case for any camera over the region from half a metre above the
/// ground up (`the_patch_budget_holds_over_a_sweep`; M4 Task 2's twenty levels of 16 quads,
/// ruling R2-3; the worst sweep selects 1,258; was 640 at M3's ten levels).
pub const MAX_TERRAIN_PATCHES: usize = 1_344;

/// Terrain-painted survey geometry has a normal mesh transform instead of a
/// CDLOD patch slot. Matches SURVEY_SHORE_TAG in terrain_cdlod.wesl.
pub const SURVEY_SHORE_TAG: u32 = u32::MAX;
/// The pool grows by this many entities at a time.
pub const PATCH_POOL_CHUNK: usize = 64;
/// The wireframe toggle.
pub const WIREFRAME_KEY: KeyCode = KeyCode::F2;

const EARTH_RADIUS_M: f32 = (EARTH_RADIUS_KM * 1000.0) as f32;

/// The system that selects the patches and grows, shows and bounds the patch pool. The water
/// orders itself after it, since it draws a patch of its own on every pool slot.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TerrainPatchSystems;

/// Terrain options set at launch.
#[derive(Resource, Copy, Clone, Debug, PartialEq, Eq)]
pub struct TerrainOptions {
    /// Draw the sand seas' dunes. `--no-dunes` (web `?no-dunes`) turns them off for slower
    /// machines: the shader then skips all dune work, and sand seas draw as flat, still sand.
    pub dunes: bool,
}

impl Default for TerrainOptions {
    fn default() -> Self {
        TerrainOptions { dunes: true }
    }
}

/// The painterly look for a region: the sky's zenith as the shadow hue, the region sun's
/// illumination, the centre's latitude for the snowline, the snow-shading constants, the
/// region's frame (planet position) and prevailing wind for the dunes, and whether the dunes are
/// drawn at all.
pub fn look_for(grid: &RegionGrid, options: TerrainOptions) -> TerrainLook {
    let (era, biome) = crate::scene::region_look(grid);
    let (zenith, horizon, _) = crate::scene::sky_tint(era, biome);
    let [z, h] = [zenith, horizon].map(|c| c.to_linear());
    let mut look = terrain_look(
        Vec3::new(z.red, z.green, z.blue),
        full_sun_illumination(),
        crate::scene::centre_lat_deg(grid),
        grid.spec.sea_level_anomaly_m as f32,
        &grid.spec.frame(),
        options.dunes,
    );
    look.sky_horizon = Vec4::new(h.red, h.green, h.blue, f32::from(bare_banks(grid)));
    look.plants.z = f32::from(era.has_forests());
    look.plants.w = f32::from(metro_roofscape(
        grid.spec.frame().center,
        grid.spec.snapshot,
    ));
    look.sun.w = f32::from(timefly_core::settlement::city::footprint::garden_suburb_region(grid));
    look.mouths = mine_mouths(grid);
    look.flowers = flower_fields(grid);
    look.blooms = blooms(grid);
    look
}

/// [`TerrainLook::flowers`] for the region: its nearest orchards and flower fields.
fn flower_fields(grid: &RegionGrid) -> [Vec4; 2 * FLOWER_FIELDS] {
    let mut out = [Vec4::ZERO; 2 * FLOWER_FIELDS];
    let fields = timefly_core::landuse::crops::painted(
        &grid.spec.frame(),
        grid.spec.snapshot,
        FLOWER_FIELDS,
    );
    for (pair, f) in out.as_chunks_mut::<2>().0.iter_mut().zip(fields) {
        let [from, to] = f.rolls;
        let edges = Vec4::from_array(f.local_m.map(|m| m as f32));
        pair.copy_from_slice(&[
            edges,
            Vec4::new(from, to, f32::from(f.crop as u8), f.crowns),
        ]);
    }
    out
}

/// [`TerrainLook::blooms`] for the region: its nearest land in bloom.
fn blooms(grid: &RegionGrid) -> [Vec4; 3 * BLOOMS] {
    let mut out = [Vec4::ZERO; 3 * BLOOMS];
    let blooms = timefly_core::vegetation::blooms::painted(&grid.spec.frame(), grid.spec.snapshot);
    for (part, (local_m, b)) in out.as_chunks_mut::<3>().0.iter_mut().zip(blooms) {
        let edges = Vec4::from_array(local_m.map(|m| m as f32));
        let drifts = b.spread.map_or(Vec4::ZERO, |s| {
            let [low, high] = s.height_m;
            Vec4::new(low, high, s.drift_m as f32, s.level)
        });
        *part = [edges, Vec3::from_array(b.colour).extend(b.strength), drifts];
    }
    out
}

/// Whether the region's rivers grow no wood of their own on their banks: Iceland's.
fn bare_banks(grid: &RegionGrid) -> bool {
    timefly_core::vegetation::iceland::region_holds(grid.spec.snapshot, grid.spec.frame().center)
}

/// [`TerrainLook::mouths`] for the region's mines: the first by rank, should it have more.
fn mine_mouths(grid: &RegionGrid) -> [Vec4; 2 * MOUTHS] {
    let settings = LodSettings::region();
    let mut out = [Vec4::ZERO; 2 * MOUTHS];
    let mines = timefly_core::landmarks::for_region(&grid.spec);
    let mouths = mines
        .iter()
        .filter_map(|p| timefly_landmarks::mouth(grid, &settings, p));
    for (pair, m) in out.as_chunks_mut::<2>().0.iter_mut().zip(mouths) {
        let [a, b] = m.ends.map(|e| e.as_vec3());
        pair.copy_from_slice(&[a.extend(m.half_width_m), b.extend(m.height_m)]);
    }
    out
}

/// Whether a region centred on `centre` at `age` paints its city roofscape in the present-day
/// palette (`terrain.wesl` `METRO_ROOF_GRAVEL`): its centre's towns build in the metro style
/// then, as the block boxes of its city districts do, so the far paint matches them.
pub fn metro_roofscape(
    centre: timefly_core::geo::RenderDir,
    age: timefly_core::deep_time::YearsBp,
) -> bool {
    use timefly_core::settlement::{Style, Tier, style_at};
    style_at(timefly_core::geo::render_to_geo(centre), age, Tier::Town) == Style::Metro
}

/// A pooled patch entity; it draws buffer slot `slot` (its [`MeshTag`]).
#[derive(Component, Copy, Clone, Debug, PartialEq, Eq)]
pub struct TerrainPatch {
    pub slot: u32,
}

/// The terrain's GPU resources and entities for the current region. Present exactly while the
/// terrain has a region to draw. Read-only for other plugins (the water binds its textures).
#[derive(Resource, Debug)]
pub struct TerrainScene {
    /// The grid the textures hold (compared by pointer to notice a replaced region).
    pub grid: Arc<RegionGrid>,
    pub settings: LodSettings,
    pub material: Handle<TerrainMaterial>,
    pub buffer: Handle<ShaderBuffer>,
    pub mesh: Handle<Mesh>,
    /// `mesh` for the patches no hole touches ([`holes`]).
    pub solid_mesh: Handle<Mesh>,
    pub inner_height: Handle<Image>,
    pub apron_height: Handle<Image>,
    pub inner_surface: Handle<Image>,
    pub apron_surface: Handle<Image>,
    /// The fields' ecology bytes ([`material::ecology_image`]).
    pub inner_ecology: Handle<Image>,
    pub apron_ecology: Handle<Image>,
    /// Both fields' land use ([`material::landuse_image`]).
    pub landuse: Handle<Image>,
    /// The fields' water ([`material::water_image`]), which the water's material binds. Empty
    /// (`Handle::default()`) on a replace's swap frame, before the new water is made.
    pub inner_water: Handle<Image>,
    pub apron_water: Handle<Image>,
    /// Where the grid's rivers run briskly, read before their flow was freed.
    pub brisk: brisk::BriskRivers,
    /// The terrain's stand-in for the inner water while a replace swaps it
    /// ([`material::no_water_image`]).
    pub no_water: Handle<Image>,
    pub palette: Handle<Image>,
    /// The grid's ground-feature records ([`material::volcanic_rows`]), which the terrain's
    /// material binds and the water's too (a gorge's water, `water.wesl`). A replace makes the
    /// new grid's with its water, so the new water never reads the old grid's gorges.
    pub volcanic_features: Handle<ShaderBuffer>,
    /// Cached empty rail-cutting buffer reused whenever railways clear their cuts.
    pub(crate) no_rail_cuts: Handle<ShaderBuffer>,
    /// What the ground's paint reads. `material` follows it ([`bind_ground`]).
    pub paint: GroundPaint,
    /// The header without the per-frame camera and debug values.
    pub params: TerrainParams,
    /// `[lowest, highest]` height in either field (m), for the patch bounds.
    pub height_range_m: [f32; 2],
    /// Pool entities by slot.
    pub pool: Vec<Entity>,
    patch_cache: PatchCache,
    pub camera: Entity,
    pub sun: Entity,
    /// Whether a frame needing more than [`MAX_TERRAIN_PATCHES`] was already reported.
    overflow_reported: bool,
    /// A replace's uploads still to make ([`TerrainScene::steps_remaining`]).
    staged: Staged,
}

/// Frames a replace draws incomplete or mixed fields after its swap frame, for which navigation
/// keeps the cloud at density exactly 1 (`NavInputs::fields_settling`): the owner's rulings of
/// 2026-11-25, two more frames in cloud than M3. The swap frame itself binds no water (the old
/// water is freed in the render world the frame after its removal); the next draws the new
/// water over the old heights, and so does the one after, which uploads nothing while the
/// water's staging drains; the fourth is complete.
pub const REPLACE_EXTRA_HELD_FRAMES: u32 = 2;

#[cfg(not(target_arch = "wasm32"))]
type PendingHeights = Option<bevy::tasks::Task<Box<[Image; 7]>>>;
#[cfg(target_arch = "wasm32")]
type PendingHeights = Option<Box<[Image; 4]>>;

/// A replace's uploads still to make ([`begin_replace`], [`advance_replace`]).
enum Staged {
    Done,
    /// The new grid's water, built on the swap frame (when the grid's rivers could be freed),
    /// added to the assets the frame after. On native, the heights task packs in the background.
    Water(Box<[Image; 2]>, PendingHeights),
    /// A frame with no upload, while the water's staging drains (the GPU still holds it for the
    /// frames in flight). On wasm, CPU-packs the first four images into `Heights` with no GPU
    /// upload.
    Drain(PendingHeights),
    /// The new grid's heights, surface codes and ecology.
    Heights(PendingHeights),
}

impl std::fmt::Debug for Staged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Staged::Done => "Done",
            Staged::Water(..) => "Water",
            Staged::Drain(..) => "Drain",
            Staged::Heights(..) => "Heights",
        })
    }
}

impl TerrainScene {
    /// The frames a replace still has to step through: 3 after its swap frame (the water, a
    /// frame for its staging to drain, then the heights, surface codes and ecology), 2 and 1 after the
    /// next two, 0 once the fields are the grid's.
    pub fn steps_remaining(&self) -> u32 {
        match self.staged {
            Staged::Done => 0,
            Staged::Heights(..) => 1,
            Staged::Drain(..) => 2,
            Staged::Water(..) => 3,
        }
    }

    /// Region-local `(origin_m, size_m)` of the selected patch in `slot`, if active.
    pub fn selected_patch_rect_m(&self, slot: usize) -> Option<([f64; 2], f64)> {
        let patch = self.patch_cache.selected.get(slot)?;
        Some((patch.origin_m, patch.size_m))
    }

    /// Whether the scene's fields are incomplete or mixed (a replace under way).
    pub fn fields_pending(&self) -> bool {
        self.steps_remaining() > 0
    }

    /// Whether this frame's step (the scene runs after navigation) still leaves the fields
    /// incomplete, so navigation must draw the frame at cloud density 1.
    pub fn holds_cloud(&self) -> bool {
        self.steps_remaining() > 1
    }
}

/// One frame's patches: what goes into the buffer and onto the pool.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatchPlan {
    /// Buffer slots in order; at most [`MAX_TERRAIN_PATCHES`].
    pub instances: Vec<PatchInstance>,
    /// The world bounds of each instance's displaced patch.
    pub bounds: Vec<Aabb>,
    /// The pool size after this frame.
    pub pool_len: usize,
    /// Selected patches that did not fit (zero unless the selection exceeds the ceiling).
    pub dropped: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PatchInputs {
    camera_m: DVec3,
    origin: RenderOrigin,
    settings: LodSettings,
    height_range_m: [f32; 2],
}

#[derive(Debug, Default)]
struct PatchCache {
    inputs: Option<PatchInputs>,
    ground_m: f64,
    selected: Vec<Patch>,
    scratch: Vec<Patch>,
    plan: PatchPlan,
    header: Option<TerrainParams>,
    visible: Option<bool>,
    /// The [`TerrainClearings`] version the buffer's clearing section holds.
    clearings: Option<u64>,
    /// The region whose ground marks the buffer holds ([`marks`]), and the window's centre.
    marks: Option<(timefly_core::region::grid::RegionSpec, [f64; 2])>,
    /// The [`TerrainGolf`] version the buffer holds, and the window's centre.
    golf: Option<(u64, [f64; 2])>,
    /// The holes `open` was found for: the [`TerrainRailCuts`] version and the mines' mouths.
    holes: Option<(u64, [Vec4; 2 * MOUTHS])>,
    /// Whether each selected patch has a hole in it ([`holes`]).
    open: Vec<bool>,
    /// The region's ground marks and painted canals' water, made once per region, and whether
    /// those canals are a lagoon city's.
    mark_list: Option<(
        timefly_core::region::grid::RegionSpec,
        Vec<timefly_core::landmarks::marks::Mark>,
        bool,
    )>,
}

impl PatchCache {
    /// The ground under the camera: the last value while the camera hasn't moved across.
    fn ground_at(&self, inputs: &PatchInputs, grid: &RegionGrid) -> f64 {
        let still = self.inputs.is_some_and(|last| {
            last.camera_m.x == inputs.camera_m.x && last.camera_m.z == inputs.camera_m.z
        });
        if still {
            self.ground_m
        } else {
            ground_under_m(grid, inputs.camera_m)
        }
    }
}

/// The region's ground marks, made once per region. Painted canals' water (Amsterdam's,
/// Venice's, the Rideau's) rides with the marks, and so do the trails and wallows of the great
/// bison herds.
fn mark_list_for<'a>(
    cached: &'a mut Option<(
        timefly_core::region::grid::RegionSpec,
        Vec<timefly_core::landmarks::marks::Mark>,
        bool,
    )>,
    grid: &RegionGrid,
) -> (&'a [timefly_core::landmarks::marks::Mark], bool) {
    let spec = grid.spec;
    if cached.as_ref().is_none_or(|(s, ..)| *s != spec) {
        use timefly_core::landmarks::{canals, marks::Mark};
        let mut list = timefly_core::landmarks::marks::for_region(&spec);
        let pieces = canals::for_region(crate::region::canals::courses(), &spec);
        list.extend(canals::water_marks(&pieces));
        list.extend(timefly_core::landmarks::waterways::for_region(&spec).marks());
        let tracks = timefly_core::fauna::great_herds::tracks(grid);
        list.extend((tracks.iter()).map(|t| Mark::Stroke {
            a: t.a,
            b: t.b,
            half: [t.half_m; 2],
        }));
        *cached = Some((spec, list, canals::in_lagoon(&pieces)));
    }
    cached
        .as_ref()
        .map_or((&[][..], false), |(_, l, lagoon)| (&l[..], *lagoon))
}

/// Reports patches past the pool once.
fn report_overflow(commands: &mut Commands, dropped: usize, reported: &mut bool) {
    if dropped > 0 && !*reported {
        *reported = true;
        commands.write_message(TerrainPatchOverflow {
            dropped,
            max: MAX_TERRAIN_PATCHES,
        });
    }
}

/// The buffer's clearing section: the land's clearings, or none.
fn clearing_section(clearings: Option<&TerrainClearings>) -> Vec<PatchInstance> {
    match clearings {
        Some(c) => clearings::land_slots_outlined(
            &c.rects,
            &c.outlines,
            c.wandering,
            c.grounds,
            c.verges,
            &c.paved,
            c.rings,
            &c.farms,
            c.centre_m,
        ),
        None => clearing_slots(&[], [0.0; 2]),
    }
}

impl PatchCache {
    /// Finds again which selected patches have a hole in them, and reports whether any slot's
    /// answer changed.
    fn find_holes(&mut self, areas: &[HoleArea], mouths: &[Vec4]) -> bool {
        let mouths = holes::mouth_areas(mouths);
        let open: Vec<bool> = self
            .selected
            .iter()
            .map(|p| holes::has_hole(p, areas) || holes::has_hole(p, &mouths))
            .collect();
        let changed = open != self.open;
        if changed {
            debug!(
                patches = open.len(),
                open = open.iter().filter(|&&o| o).count(),
                "terrain patches with holes"
            );
        }
        self.open = open;
        changed
    }

    /// Updates the plan in place and reports whether its slots and bounds changed.
    fn replan(&mut self, inputs: PatchInputs, ground_m: f64, current_pool: usize) -> (bool, bool) {
        let PatchInputs {
            camera_m,
            origin,
            settings,
            height_range_m,
        } = inputs;
        self.plan.dropped = select_nearest(camera_m, ground_m, &settings, &mut self.scratch);
        let slots_changed = self.scratch != self.selected
            || self.inputs.is_none_or(|last| last.settings != settings);
        if slots_changed {
            std::mem::swap(&mut self.selected, &mut self.scratch);
            self.plan.instances.clear();
            self.plan
                .instances
                .extend(self.selected.iter().map(|p| patch_instance(p, &settings)));
        }
        let bounds_changed = slots_changed
            || self.inputs.is_none_or(|last| {
                last.camera_m.x != camera_m.x
                    || last.camera_m.z != camera_m.z
                    || last.origin != origin
                    || last.height_range_m != height_range_m
            });
        if bounds_changed {
            self.plan.bounds.clear();
            self.plan.bounds.extend(
                self.selected
                    .iter()
                    .map(|p| patch_bounds(p, height_range_m, camera_m, &origin)),
            );
        }
        self.plan.pool_len = pool_len(current_pool, self.selected.len());
        self.inputs = Some(inputs);
        self.ground_m = ground_m;
        (slots_changed, bounds_changed)
    }
}

/// The pool size for `needed` patches when it holds `current`: never smaller than now, grown to
/// a whole number of [`PATCH_POOL_CHUNK`]s, capped at [`MAX_TERRAIN_PATCHES`].
pub fn pool_len(current: usize, needed: usize) -> usize {
    let chunked = needed.div_ceil(PATCH_POOL_CHUNK) * PATCH_POOL_CHUNK;
    current.max(chunked).min(MAX_TERRAIN_PATCHES)
}

/// Render-space bounds of a patch's displaced surface: its footprint, from the lowest height
/// minus the curvature drop at its corner farthest from the camera up to the highest height,
/// each widened by the detail relief's largest amplitude ([`DETAIL_MAX_AMPLITUDE_M`], M4 Task 5:
/// the relief moves a vertex up or down by less). Morphing keeps vertices inside the footprint,
/// and the drop only lowers them. A metre of slack (and a thousandth of the drop) covers the
/// shader's f32 rounding. `camera_m` is region-local.
pub fn patch_bounds(
    patch: &Patch,
    height_range_m: [f32; 2],
    camera_m: DVec3,
    origin: &RenderOrigin,
) -> Aabb {
    let min_xz = origin
        .to_render(DVec3::new(patch.origin_m[0], 0.0, patch.origin_m[1]))
        .xz();
    let max_xz = min_xz + Vec2::splat(patch.size_m as f32);
    let cam = origin.to_render(camera_m).xz();
    let far = (min_xz - cam).abs().max((max_xz - cam).abs());
    let drop = far.length_squared() / (2.0 * EARTH_RADIUS_M);
    let relief = DETAIL_MAX_AMPLITUDE_M;
    Aabb::from_min_max(
        Vec3::new(
            min_xz.x,
            height_range_m[0] - relief - drop * 1.001 - 1.0,
            min_xz.y,
        ),
        Vec3::new(max_xz.x, height_range_m[1] + relief + 1.0, max_xz.y),
    )
}

/// Selection, packing and pool sizing for one frame, for a camera at region-local metres
/// `camera_m` (selection is region-local, ruling R-P1) over ground at `ground_m`
/// ([`ground_under_m`]), with the bounds in render space from `origin`.
pub fn plan_patches(
    camera_m: DVec3,
    ground_m: f64,
    origin: &RenderOrigin,
    settings: &LodSettings,
    height_range_m: [f32; 2],
    current_pool: usize,
) -> PatchPlan {
    let mut cache = PatchCache::default();
    cache.replan(
        PatchInputs {
            camera_m,
            origin: *origin,
            settings: *settings,
            height_range_m,
        },
        ground_m,
        current_pool,
    );
    cache.plan
}

fn select_nearest(
    camera_m: DVec3,
    ground_m: f64,
    settings: &LodSettings,
    patches: &mut Vec<Patch>,
) -> usize {
    select_patches_into(camera_m, ground_m, settings, patches);
    let dropped = patches.len().saturating_sub(MAX_TERRAIN_PATCHES);
    if dropped > 0 {
        // Keep the nearest: the farthest patches matter least.
        let distance = |p: &Patch| {
            let centre = DVec3::new(
                p.origin_m[0] + p.size_m / 2.0,
                0.0,
                p.origin_m[1] + p.size_m / 2.0,
            );
            centre.distance_squared(DVec3::new(camera_m.x, 0.0, camera_m.z))
        };
        patches.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
        patches.truncate(MAX_TERRAIN_PATCHES);
    }
    dropped
}

/// The ground under a camera at region-local `camera_m`, which the terrain selects and morphs by
/// the camera's height above: the drawn ground at LOD 0 with its detail relief
/// ([`drawn_ground_m`], M4 Task 5), the ground collision uses, so a camera a metre or two up
/// measures its height from the bumps it sees.
pub fn ground_under_m(grid: &RegionGrid, camera_m: DVec3) -> f64 {
    f64::from(drawn_ground_m(
        grid,
        &LodSettings::region(),
        camera_m.x,
        camera_m.z,
        0,
    ))
}

/// The shared patch mesh: `(quads + 1)²` vertices at `(i, 0, j) / quads`, each quad split on its
/// `(i, j)–(i + 1, j + 1)` diagonal and wound to face `+y`. That diagonal is the one CDLOD's
/// collapse-to-the-lower-index morph needs: a fully morphed 2 × 2 block becomes exactly its
/// parent quad, split the same way.
pub fn grid_mesh(quads: u32) -> Mesh {
    let n = quads + 1;
    let positions: Vec<[f32; 3]> = (0..n)
        .flat_map(|j| (0..n).map(move |i| [i as f32 / quads as f32, 0.0, j as f32 / quads as f32]))
        .collect();
    let at = |i: u32, j: u32| j * n + i;
    let indices: Vec<u32> = (0..quads)
        .flat_map(|j| (0..quads).map(move |i| (i, j)))
        .flat_map(|(i, j)| {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            [a, c, d, a, d, b]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

/// `[lowest, highest]` height over both fields of a grid, widened by the most its rock-layer
/// zones move the drawn ground ([`StrataZone::max_offset_m`](timefly_core::region::strata::StrataZone::max_offset_m)).
pub fn height_range_m(grid: &RegionGrid) -> [f32; 2] {
    let strata = grid
        .inner
        .strata()
        .iter()
        .map(|z| z.max_offset_m())
        .fold(0.0, f32::max);
    let [lo, hi] = grid
        .inner
        .elevation_m()
        .iter()
        .chain(grid.apron.elevation_m())
        .fold([f32::INFINITY, f32::NEG_INFINITY], |[lo, hi], &h| {
            [lo.min(h), hi.max(h)]
        });
    [lo - strata, hi + strata]
}

pub struct TerrainCdlodPlugin;

impl Plugin for TerrainCdlodPlugin {
    #[tracing::instrument(name = "TerrainCdlodPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_terrain_shaders(&mut app.world_mut().resource_mut::<Assets<Shader>>());
        crate::textures::add_natural_textures(app);
        let started = bevy::platform::time::Instant::now();
        let cache = gradient_cache();
        debug!(
            ms = started.elapsed().as_secs_f64() * 1000.0,
            bytes = cache.cast_slice::<u8>().map_or(0, <[u8]>::len),
            "coarse terrain paint cache built"
        );
        app.world_mut()
            .resource_mut::<Assets<ShaderBuffer>>()
            .insert(COARSE_PAINT_NOISE.id(), cache)
            .expect("the coarse paint cache has a fixed asset ID");
        timefly_materials::terrain::register_terrain_material(app);
        ground_tiles::add_ground_tiles(app);
        patch_upload::add_patch_upload(app);
        add_terrain_systems(app);
        debug!(
            max_patches = MAX_TERRAIN_PATCHES,
            layer = TERRAIN_LAYER,
            "terrain plugin ready"
        );
    }
}

/// Everything but the render plugin and the shaders, so the pool runs in headless tests.
pub fn add_terrain_systems(app: &mut App) {
    add_render_origin(app);
    app.init_resource::<TerrainSettings>()
        .init_resource::<NoiseQuality>()
        .init_resource::<TerrainClearings>()
        .init_resource::<TerrainGolf>()
        .init_resource::<TerrainRailCuts>()
        .init_resource::<TerrainMappedFeatures>()
        .add_structured_domain_event(TerrainSceneChanged::log)
        .add_structured_domain_event(TerrainPatchOverflow::log)
        .add_structured_domain_event(TerrainQualityChanged::log)
        .add_domain_event::<TerrainWireframeToggled>()
        .add_domain_event::<RegionViewSwitched>()
        .add_systems(
            Update,
            (
                (sync_terrain_scene, publish_drawn_region)
                    .chain()
                    .in_set(TerrainSceneSystems),
                toggle_wireframe,
                sync_region_view.in_set(RegionViewSystems),
                // The quality ladder (M4 Task 13d): the noise simplification, then the scale.
                measure_frame_load,
                update_quality_ladder,
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            (
                bind_ground.after(crate::render_origin::RenderOriginSystems),
                update_patches
                    .in_set(TerrainPatchSystems)
                    .before(VisibilitySystems::VisibilityPropagate),
                view::sync_region_cloud_cover.before(VisibilitySystems::VisibilityPropagate),
                apply_view_ranges.before(bevy::camera::CameraUpdateSystems),
                (deepen_cascades, held_shadows::hold_cascades)
                    .chain()
                    .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                    .before(SimulationLightSystems::UpdateLightFrusta),
            ),
        );
    add_render_scale(app);
    held_shadows::add_held_shadows(app);
}

fn toggle_wireframe(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut settings: ResMut<TerrainSettings>,
    mut toggled: MessageWriter<TerrainWireframeToggled>,
) {
    if keys.is_some_and(|k| k.just_pressed(WIREFRAME_KEY)) {
        settings.wireframe = !settings.wireframe;
        toggled.write(TerrainWireframeToggled {
            wireframe: settings.wireframe,
        });
    }
}

/// What the scene must do for the current region.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum SceneAction {
    Keep,
    Build,
    Replace,
    Teardown,
}

fn scene_action(region: Option<&Arc<RegionGrid>>, scene: Option<&Arc<RegionGrid>>) -> SceneAction {
    match (region, scene) {
        (None, None) => SceneAction::Keep,
        (Some(_), None) => SceneAction::Build,
        (None, Some(_)) => SceneAction::Teardown,
        (Some(r), Some(s)) if Arc::ptr_eq(r, s) => SceneAction::Keep,
        (Some(_), Some(_)) => SceneAction::Replace,
    }
}

/// The region's textures, by field.
pub struct FieldImages {
    inner_height: Handle<Image>,
    apron_height: Handle<Image>,
    inner_surface: Handle<Image>,
    apron_surface: Handle<Image>,
    inner_ecology: Handle<Image>,
    apron_ecology: Handle<Image>,
    landuse: Handle<Image>,
    pub inner_water: Handle<Image>,
    pub apron_water: Handle<Image>,
}

/// The bytes of a region's field textures: what one upload copies to the GPU (each texture once
/// more through the queue's staging), and the GPU textures it allocates.
pub fn field_texture_bytes(grid: &RegionGrid) -> usize {
    let texels = |f: &timefly_core::region::grid::Field| (f.res() as usize).pow(2);
    // Height, surface, ecology and water; the inner heights carry their rivers' banks.
    let per_texel = 4 + 4 + 4 + material::WATER_TEXEL_BYTES;
    let banks = material::BANKED_HEIGHT_TEXEL_BYTES - 4;
    // The land use: both fields side by side, as tall as the larger, then their volcanic bytes
    // four to a texel, and their forest kinds and covers, two to a texel
    // (`material::landuse_image`).
    let shares = (grid.inner.res() + grid.apron.res()) as usize;
    let landuse = (shares + shares.div_ceil(4) + shares.div_ceil(2))
        * grid.inner.res().max(grid.apron.res()) as usize
        * 4;
    // The heights' river-floor mips (`material::height_image`): (res >> j)² texels for j ≥ 1.
    let floors = |f: &timefly_core::region::grid::Field| {
        (1..=f.res().max(1).ilog2())
            .map(|j| ((f.res() >> j) as usize).pow(2))
            .sum::<usize>()
    };
    (texels(&grid.inner) + texels(&grid.apron)) * per_texel
        + (floors(&grid.inner) + floors(&grid.apron)) * 4
        + (texels(&grid.inner) + floors(&grid.inner)) * banks
        + floors(&grid.inner) * material::WATER_TEXEL_BYTES
        + landuse
}

#[instrument(level = "debug", skip_all, fields(inner = grid.inner.res(), apron = grid.apron.res()))]
pub fn upload_fields(grid: &RegionGrid, images: &mut Assets<Image>) -> FieldImages {
    let [inner_water, apron_water] = upload_water(grid, images);
    let [
        inner_height,
        apron_height,
        inner_surface,
        apron_surface,
        inner_ecology,
        apron_ecology,
        landuse,
    ] = upload_heights(grid, images);
    debug!(
        mib = format!("{:.1}", field_texture_bytes(grid) as f64 / 1_048_576.0),
        "terrain field textures uploaded"
    );
    FieldImages {
        inner_height,
        apron_height,
        inner_surface,
        apron_surface,
        inner_ecology,
        apron_ecology,
        landuse,
        inner_water,
        apron_water,
    }
}

/// The water textures, inner and apron (16 B a texel).
fn upload_water(grid: &RegionGrid, images: &mut Assets<Image>) -> [Handle<Image>; 2] {
    water_images(grid).map(|image| images.add(image))
}

fn water_images(grid: &RegionGrid) -> [Image; 2] {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pool) = bevy::tasks::AsyncComputeTaskPool::try_get() {
        let mut results = pool.scope(|s| {
            s.spawn(async {
                let mut inner = material::inner_water_image(&grid.inner);
                estuaries::tint(&grid.spec, &grid.inner, &mut inner);
                inner
            });
            s.spawn(async {
                let mut apron = water_image(&grid.apron);
                estuaries::tint(&grid.spec, &grid.apron, &mut apron);
                apron
            });
        });
        let apron = results.pop().expect("apron water image");
        let inner = results.pop().expect("inner water image");
        return [inner, apron];
    }
    let mut inner = material::inner_water_image(&grid.inner);
    let mut apron = water_image(&grid.apron);
    estuaries::tint(&grid.spec, &grid.inner, &mut inner);
    estuaries::tint(&grid.spec, &grid.apron, &mut apron);
    [inner, apron]
}

/// Packs the 7 height, surface, ecology, and land-use CPU images for `grid`.
fn height_images(grid: &RegionGrid) -> [Image; 7] {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pool) = bevy::tasks::AsyncComputeTaskPool::try_get() {
        let mut results = pool.scope(|s| {
            s.spawn(async { banked_height_image(&grid.inner) });
            s.spawn(async { height_image(&grid.apron) });
            s.spawn(async { surface_image(&grid.inner) });
            s.spawn(async { surface_image(&grid.apron) });
            s.spawn(async { ecology_image(&grid.inner) });
            s.spawn(async { ecology_image(&grid.apron) });
            s.spawn(async { material::landuse_image(grid) });
        });
        let mut it = results.drain(..);
        return std::array::from_fn(|_| it.next().expect("height image"));
    }
    [
        banked_height_image(&grid.inner),
        height_image(&grid.apron),
        surface_image(&grid.inner),
        surface_image(&grid.apron),
        ecology_image(&grid.inner),
        ecology_image(&grid.apron),
        material::landuse_image(grid),
    ]
}

/// The height, surface, ecology and land-use textures: inner and apron heights, inner and apron
/// surfaces, inner and apron ecology (12 B a texel), then both fields' land use.
fn upload_heights(grid: &RegionGrid, images: &mut Assets<Image>) -> [Handle<Image>; 7] {
    height_images(grid).map(|image| images.add(image))
}

/// After upload, the CPU keeps the packed river footprint needed by the flight floor.
/// The full river texture can be released while the region
/// holds the only reference, which it does from the region job until the scene adopts the grid;
/// otherwise they stay. Returns where the inner field's rivers run briskly.
fn free_rivers(grid: &mut Arc<RegionGrid>) -> brisk::BriskRivers {
    let brisk = brisk::BriskRivers::of(&grid.inner);
    match Arc::get_mut(grid) {
        Some(g) => {
            let before = g.bytes();
            g.inner.free_rivers();
            g.apron.free_rivers();
            debug!(
                freed = before - g.bytes(),
                "region river texels freed after the upload"
            );
        }
        None => debug!("the region grid is shared; its river texels stay"),
    }
    brisk
}

/// Publish after deferred scene insertion/removal. Navigation reads the
/// previous frame before synchronization, flight reads this frame after it.
fn publish_drawn_region(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    ground: Option<Res<ground_tiles::GroundTiles>>,
    drawn: Option<ResMut<DrawnRegion>>,
) {
    let Some(scene) = scene else {
        if drawn.is_some() {
            commands.remove_resource::<DrawnRegion>();
        }
        return;
    };
    // The cloud also hides a region whose ground isn't drawn yet.
    let holds_cloud = scene.holds_cloud() || ground.is_some_and(|ground| ground.waits(&scene));
    let next = || DrawnRegion {
        grid: scene.grid.clone(),
        camera: scene.camera,
        settings: scene.settings,
        holds_cloud,
    };
    if let Some(mut drawn) = drawn {
        if !Arc::ptr_eq(&drawn.grid, &scene.grid)
            || drawn.camera != scene.camera
            || drawn.settings != scene.settings
            || drawn.holds_cloud != holds_cloud
        {
            *drawn = next();
        }
    } else {
        commands.insert_resource(next());
    }
}

/// Gathers the region, decides with [`scene_action`], and builds, replaces or tears down the
/// terrain scene.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn sync_terrain_scene(
    mut commands: Commands,
    region: Option<ResMut<ActiveRegion>>,
    terrain: Res<TerrainSettings>,
    mut scene: Option<ResMut<TerrainScene>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<TerrainMaterial>>,
    rail_cuts: Option<Res<TerrainRailCuts>>,
    features: Option<Res<TerrainMappedFeatures>>,
    options: Option<Res<TerrainOptions>>,
    mut origin: ResMut<RenderOrigin>,
) {
    let options = options.map_or_else(TerrainOptions::default, |o| *o);
    // A staged replace's next step comes first, whatever this frame brings.
    if let Some(scene) = scene.as_mut().filter(|s| s.fields_pending())
        && advance_replace(
            scene,
            &mut images,
            &mut buffers,
            rail_cuts.as_deref(),
            features.as_deref(),
            options,
        )
    {
        commands.write_message(TerrainSceneChanged::FieldsReplaced);
    }
    let action = match scene_action(
        region.as_ref().map(|r| &r.grid),
        scene.as_ref().map(|s| &s.grid),
    ) {
        SceneAction::Replace if terrain.hold_swap => SceneAction::Keep,
        action => action,
    };
    match (action, region, scene) {
        (SceneAction::Build, Some(mut region), _) => {
            // A new region starts drawn from its centre (the camera spawns there).
            origin.set_if_neq(RenderOrigin::default());
            // Freeing the rivers changes no value anything watches the region for.
            let scene = build_scene(
                &mut commands,
                &mut region.bypass_change_detection().grid,
                &mut images,
                &mut meshes,
                &mut buffers,
                &mut materials,
                options,
            );
            commands.insert_resource(scene);
        }
        (SceneAction::Replace, Some(mut region), Some(mut scene)) => {
            // The camera stays put: region navigation places it over the new region.
            begin_replace(
                &mut scene,
                &mut region.bypass_change_detection().grid,
                &mut images,
            );
        }
        (SceneAction::Teardown, _, Some(scene)) => {
            commands.write_message(TerrainSceneChanged::Removed {
                patches: scene.pool.len(),
            });
            for &e in scene.pool.iter().chain([&scene.camera, &scene.sun]) {
                commands.entity(e).despawn();
            }
            commands.remove_resource::<TerrainScene>();
        }
        _ => {}
    }
}

#[instrument(level = "debug", skip_all, fields(snapshot_years = grid.spec.snapshot.0))]
fn build_scene(
    commands: &mut Commands,
    grid: &mut Arc<RegionGrid>,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    buffers: &mut Assets<ShaderBuffer>,
    materials: &mut Assets<TerrainMaterial>,
    options: TerrainOptions,
) -> TerrainScene {
    let settings = LodSettings::region();
    let params = TerrainParams::new(grid, &settings);
    let fields = upload_fields(grid, images);
    let brisk = free_rivers(grid);
    let palette = images.add(palette_image());
    let buffer = buffers.add(patch_buffer(&params, &[]));
    let volcanic_features = volcanic_buffer(grid, buffers);
    let no_rail_cuts = buffers.add(material::no_rail_cuts());
    let paint = ground_paint(
        &fields,
        &palette,
        &buffer,
        no_rail_cuts.clone(),
        &volcanic_features,
        look_for(grid, options),
    );
    let material = materials.add(terrain_material(&paint, &SavedImages::default()));
    let (camera, sun) = spawn_region_view(commands, grid);
    let height_range_m = height_range_m(grid);
    commands.write_message(TerrainSceneChanged::Built {
        lowest_m: height_range_m[0],
        highest_m: height_range_m[1],
    });
    TerrainScene {
        grid: grid.clone(),
        settings,
        material,
        buffer,
        mesh: meshes.add(grid_mesh(PATCH_QUADS)),
        solid_mesh: meshes.add(holes::solid_mesh(PATCH_QUADS)),
        inner_height: fields.inner_height,
        apron_height: fields.apron_height,
        inner_surface: fields.inner_surface,
        apron_surface: fields.apron_surface,
        inner_ecology: fields.inner_ecology,
        apron_ecology: fields.apron_ecology,
        landuse: fields.landuse,
        inner_water: fields.inner_water,
        apron_water: fields.apron_water,
        brisk,
        no_water: images.add(material::no_water_image()),
        palette,
        volcanic_features,
        no_rail_cuts,
        paint,
        params,
        height_range_m,
        pool: Vec::new(),
        patch_cache: PatchCache::default(),
        camera,
        sun,
        overflow_reported: false,
        staged: Staged::Done,
    }
}

/// The patch buffer: the header, up to [`MAX_TERRAIN_PATCHES`] instances, then the settlement
/// clearings' section ([`clearings`], empty until the settlements set it) and the ground marks'
/// ([`marks`], empty until the patches are first written for the region), then the golf courses'
/// ([`golf`], empty until the settlements set them).
pub fn patch_buffer(params: &TerrainParams, instances: &[PatchInstance]) -> ShaderBuffer {
    let mut bytes = terrain_buffer_bytes(params, instances, MAX_TERRAIN_PATCHES);
    bytes.extend_from_slice(bytemuck::cast_slice(&clearing_slots(&[], [0.0; 2])));
    bytes.extend_from_slice(bytemuck::cast_slice(&marks::mark_slots(&[])));
    bytes.extend_from_slice(bytemuck::cast_slice(&golf::golf_slots(&[], DVec2::ZERO)));
    let mut buffer = ShaderBuffer::new(bytes, RenderAssetUsages::default());
    buffer.buffer_usage = if cfg!(feature = "webgl") {
        BufferUsages::STORAGE | BufferUsages::UNIFORM | BufferUsages::COPY_DST
    } else {
        BufferUsages::STORAGE | BufferUsages::COPY_DST
    };
    buffer.label = "terrain patches".into();
    buffer
}

/// `grid`'s ground-feature records as a storage buffer ([`material::feature_rows`]: its
/// craters, then its rock-layer zones).
pub fn volcanic_buffer(
    grid: &RegionGrid,
    buffers: &mut Assets<ShaderBuffer>,
) -> Handle<ShaderBuffer> {
    buffers.add(ShaderBuffer::new(
        material::feature_rows(grid),
        RenderAssetUsages::RENDER_WORLD,
    ))
}

/// The ground's paint over a region's textures (shared with the pipeline warm-up, so its
/// pipeline keys match).
pub fn ground_paint(
    fields: &FieldImages,
    palette: &Handle<Image>,
    buffer: &Handle<ShaderBuffer>,
    rail_cuts: Handle<ShaderBuffer>,
    volcanic_features: &Handle<ShaderBuffer>,
    look: TerrainLook,
) -> GroundPaint {
    GroundPaint {
        patches: table(buffer),
        rail_cuts,
        volcanic_features: table(volcanic_features),
        inner_height: fields.inner_height.clone(),
        apron_height: fields.apron_height.clone(),
        inner_surface: fields.inner_surface.clone(),
        apron_surface: fields.apron_surface.clone(),
        palette: palette.clone(),
        look,
        inner_ecology: fields.inner_ecology.clone(),
        apron_ecology: fields.apron_ecology.clone(),
        coarse_paint_noise: table(&COARSE_PAINT_NOISE),
        landuse: fields.landuse.clone(),
        inner_water: fields.inner_water.clone(),
    }
}

/// The scene's paint and pages, as its material last took them.
type Bound = (Handle<TerrainMaterial>, GroundPaint, SavedImages);

/// Puts the overlays on the scene's paint, and keeps its material on that and the pages. A frame
/// that changes neither never touches `Assets<TerrainMaterial>`.
fn bind_ground(
    scene: Option<ResMut<TerrainScene>>,
    ground: Option<Res<ground_tiles::GroundTiles>>,
    rail_cuts: Option<Res<TerrainRailCuts>>,
    features: Option<Res<TerrainMappedFeatures>>,
    mut materials: ResMut<Assets<TerrainMaterial>>,
    mut bound: Local<Option<Bound>>,
) {
    let Some(mut scene) = scene else {
        *bound = None;
        return;
    };
    // A staged replace applies them with the new grid's fields.
    if !scene.fields_pending() {
        overlays::apply_to_paint(&mut scene, rail_cuts.as_deref(), features.as_deref());
    }
    let detail = ground.as_ref().and_then(|g| g.detail());
    let saved = ground
        .map(|ground| ground.images.clone())
        .unwrap_or_default();
    let held = |b: &Bound| b.0 == scene.material && b.1 == scene.paint && b.2 == saved;
    if bound.as_ref().is_some_and(held) {
        if let Some((bias, stretch)) = detail
            && materials.get(&scene.material).is_some_and(|cur| {
                cur.extension.look.frame_north.w != bias
                    || cur.extension.look.frame_east.w != stretch
            })
            && let Some(mut mat) = materials.get_mut(&scene.material)
        {
            mat.extension.look.frame_north.w = bias;
            mat.extension.look.frame_east.w = stretch;
        }
        return;
    }
    if let Some(mut material) = materials.get_mut(&scene.material) {
        let mut next = terrain_material(&scene.paint, &saved);
        if let Some((bias, stretch)) = detail {
            next.extension.look.frame_north.w = bias;
            next.extension.look.frame_east.w = stretch;
        }
        *material = next;
        *bound = Some((scene.material.clone(), scene.paint.clone(), saved));
    }
}

/// A replaced region at the same LOD settings, its uploads spread over four frames so the old
/// and new image data, their staging and the old and new GPU textures never all peak together
/// (the hop's memory, M3's gate). This frame, the swap's (at cloud density 1): the old water's
/// images are removed, the scene takes the new grid, and the new water is built while the
/// region alone holds the grid, so its rivers can be freed; nothing binds water this frame. The
/// next three ([`advance_replace`]): the new water, once the render world has freed the old; a
/// frame without uploads while the water's staging drains; then the heights, surface codes and
/// ecology,
/// with the patches' header, the bounds and the look. The terrain draws the old heights until
/// then; the same material and pool throughout. The terrain's wet bank reads the inner water, so
/// its paint binds the stand-in ([`material::no_water_image`]: no wet bank) from the swap
/// frame until the heights, and the new water with them.
fn begin_replace(scene: &mut TerrainScene, grid: &mut Arc<RegionGrid>, images: &mut Assets<Image>) {
    scene.paint.inner_water = scene.no_water.clone();
    release(images, &mut scene.inner_water);
    release(images, &mut scene.apron_water);
    let water = Box::new(water_images(grid));
    scene.brisk = free_rivers(grid);
    scene.grid = grid.clone();
    // The same camera point can have a different ground height in the replacement grid.
    scene.patch_cache.inputs = None;
    #[cfg(not(target_arch = "wasm32"))]
    let pending: PendingHeights = bevy::tasks::AsyncComputeTaskPool::try_get().map(|pool| {
        let grid = scene.grid.clone();
        pool.spawn(async move { Box::new(height_images(&grid)) })
    });
    #[cfg(target_arch = "wasm32")]
    let pending: PendingHeights = None;
    scene.staged = Staged::Water(water, pending);
    debug!("terrain water released; the new water follows next frame, then the heights");
}

/// The next step of a staged replace, if one is under way: the water, a frame to drain its
/// staging, then the heights. True once the heights are in (the replace is done).
fn advance_replace(
    scene: &mut TerrainScene,
    images: &mut Assets<Image>,
    buffers: &mut Assets<ShaderBuffer>,
    rail_cuts: Option<&TerrainRailCuts>,
    features: Option<&TerrainMappedFeatures>,
    options: TerrainOptions,
) -> bool {
    match std::mem::replace(&mut scene.staged, Staged::Done) {
        Staged::Done => {}
        Staged::Water(water, pending) => {
            let [inner, apron] = *water;
            scene.inner_water = images.add(inner);
            scene.apron_water = images.add(apron);
            scene.volcanic_features = volcanic_buffer(&scene.grid, buffers);
            scene.staged = Staged::Drain(pending);
            debug!("terrain water replaced; the heights follow in two frames");
        }
        Staged::Drain(pending) => {
            #[cfg(target_arch = "wasm32")]
            let pending: PendingHeights = {
                let _ = pending;
                let grid = &scene.grid;
                Some(Box::new([
                    banked_height_image(&grid.inner),
                    height_image(&grid.apron),
                    surface_image(&grid.inner),
                    surface_image(&grid.apron),
                ]))
            };
            scene.staged = Staged::Heights(pending);
        }
        Staged::Heights(pending) => {
            #[cfg(not(target_arch = "wasm32"))]
            let packed = match pending {
                Some(mut task) => match bevy::tasks::block_on(bevy::tasks::poll_once(&mut task)) {
                    Some(b) => Some(*b),
                    None => {
                        scene.staged = Staged::Heights(Some(task));
                        return false;
                    }
                },
                None => None,
            };
            #[cfg(target_arch = "wasm32")]
            let packed = pending.map(|f| {
                let [h_in, h_ap, s_in, s_ap] = *f;
                let grid = &scene.grid;
                [
                    h_in,
                    h_ap,
                    s_in,
                    s_ap,
                    ecology_image(&grid.inner),
                    ecology_image(&grid.apron),
                    material::landuse_image(grid),
                ]
            });
            finish_replace(scene, images, packed, rail_cuts, features, options);
            return true;
        }
    }
    false
}

/// Takes `handle` and removes its image now, rather than once every handle has gone (a frame
/// later): the render world then frees its texture in the frame the replacement is made. The
/// materials that also hold it are rebound in the same frame.
fn release(images: &mut Assets<Image>, handle: &mut Handle<Image>) {
    let old = std::mem::take(handle);
    images.remove(&old);
}

/// The last frame of a replace ([`begin_replace`]): the scene grid's heights, surface codes and
/// ecology, the old ones released first.
fn finish_replace(
    scene: &mut TerrainScene,
    images: &mut Assets<Image>,
    packed: Option<[Image; 7]>,
    rail_cuts: Option<&TerrainRailCuts>,
    features: Option<&TerrainMappedFeatures>,
    options: TerrainOptions,
) {
    let grid = scene.grid.clone();
    for h in [
        &mut scene.inner_height,
        &mut scene.apron_height,
        &mut scene.inner_surface,
        &mut scene.apron_surface,
        &mut scene.inner_ecology,
        &mut scene.apron_ecology,
        &mut scene.landuse,
    ] {
        release(images, h);
    }
    let [
        inner_height,
        apron_height,
        inner_surface,
        apron_surface,
        inner_ecology,
        apron_ecology,
        landuse,
    ] = match packed {
        Some(packed) => packed.map(|image| images.add(image)),
        None => upload_heights(&grid, images),
    };
    scene.paint = GroundPaint {
        inner_height: inner_height.clone(),
        apron_height: apron_height.clone(),
        inner_surface: inner_surface.clone(),
        apron_surface: apron_surface.clone(),
        inner_ecology: inner_ecology.clone(),
        apron_ecology: apron_ecology.clone(),
        landuse: landuse.clone(),
        inner_water: scene.inner_water.clone(),
        look: look_for(&grid, options),
        ..scene.paint.clone()
    };
    overlays::apply_to_paint(scene, rail_cuts, features);
    scene.inner_height = inner_height;
    scene.apron_height = apron_height;
    scene.inner_surface = inner_surface;
    scene.apron_surface = apron_surface;
    scene.inner_ecology = inner_ecology;
    scene.apron_ecology = apron_ecology;
    scene.landuse = landuse;
    scene.params = TerrainParams::new(&grid, &scene.settings);
    scene.height_range_m = height_range_m(&grid);
}

/// What [`update_patches`] changes on a pool entity.
type PoolPatch = (
    &'static TerrainPatch,
    &'static mut Visibility,
    &'static mut Aabb,
    &'static mut Mesh3d,
);

/// Where the patch buffer's sections lie, in bytes: the header, the patches' slots, the
/// clearings, the ground marks and the golf courses ([`patch_buffer`]).
const SECTIONS: [std::ops::Range<usize>; 5] = {
    let slots = TERRAIN_PARAMS_BYTES;
    let clearings = slots + MAX_TERRAIN_PATCHES * PATCH_INSTANCE_BYTES;
    let marks = clearings + clearings::CLEARING_SLOTS * PATCH_INSTANCE_BYTES;
    let golf = marks + marks::MARK_SLOTS * PATCH_INSTANCE_BYTES;
    let end = golf + golf::GOLF_SLOTS * PATCH_INSTANCE_BYTES;
    [
        0..slots,
        slots..clearings,
        clearings..marks,
        marks..golf,
        golf..end,
    ]
};

/// Gathers the region camera, plans the frame's patches, then writes the buffer and updates the
/// pool: grows it if needed, shows the used slots with their bounds and hides the rest.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn update_patches(
    mut commands: Commands,
    scene: Option<ResMut<TerrainScene>>,
    settings: Res<TerrainSettings>,
    fly: FlyEye,
    origin: Res<RenderOrigin>,
    cameras: Query<&Transform, With<RegionCamera>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut patches: Query<PoolPatch>,
    noise_quality: Res<NoiseQuality>,
    (clearings, golf): (Option<Res<TerrainClearings>>, Option<Res<TerrainGolf>>),
    rail_cuts: Option<Res<TerrainRailCuts>>,
    mut changes: ground_tiles::GroundChangesWriter,
    mut parts: Option<ResMut<patch_upload::ChangedParts>>,
    bed: Option<Res<BedHere>>,
) {
    let fly = fly.spot();
    let Some(mut scene) = scene else {
        return;
    };
    let Ok(camera) = cameras.get(scene.camera) else {
        return;
    };
    // The camera's transform is in render space; selection is region-local.
    let camera = camera.translation;
    let inputs = PatchInputs {
        camera_m: origin.to_local(camera),
        origin: *origin,
        settings: scene.settings,
        height_range_m: scene.height_range_m,
    };
    let cached = &scene.patch_cache;
    let geometry_changed = cached.inputs != Some(inputs);
    let ground_m = cached.ground_at(&inputs, &scene.grid);
    let params = scene
        .params
        .with_origin(origin.cells(&scene.settings))
        .with_camera(camera)
        .with_ground(ground_m as f32)
        .with_wireframe(settings.wireframe)
        .with_fog(&fly_view_ranges(fly.as_ref()))
        .with_noise_reduction(noise_quality.reduction())
        .with_bed(bed.as_ref().and_then(|b| b.0.as_ref()));
    let header_changed = cached.header != Some(params);
    let visibility_changed = cached.visible != Some(settings.visible);
    let clearings_version = clearings.as_ref().map_or(0, |c| c.version);
    let clearings_changed = cached.clearings != Some(clearings_version);
    let mark_focus = marks::window_focus(inputs.camera_m.x, inputs.camera_m.z);
    let marks_changed = cached.marks != Some((scene.grid.spec, mark_focus));
    let golf_wanted = (golf.as_ref().map_or(0, |g| g.version()), mark_focus);
    let golf_changed = match cached.golf {
        // No course before or now: the section is empty wherever the window lies.
        Some((version, _)) if golf.as_ref().is_none_or(|g| g.strokes().is_empty()) => {
            version != golf_wanted.0
        }
        held => held != Some(golf_wanted),
    };
    let holes = (
        rail_cuts.as_ref().map_or(0, |r| r.version()),
        scene.paint.look.mouths,
    );
    let holes_changed = cached.holes != Some(holes);
    if !geometry_changed
        && !header_changed
        && !visibility_changed
        && !clearings_changed
        && !marks_changed
        && !golf_changed
        && !holes_changed
    {
        return;
    }

    let scene = &mut *scene;
    let cached = &mut scene.patch_cache;
    let previous_slots = cached.plan.instances.len();
    let (slots_changed, bounds_changed) = if geometry_changed {
        cached.replan(inputs, ground_m, scene.pool.len())
    } else {
        (false, false)
    };
    let meshes_changed = (slots_changed || holes_changed) && {
        let areas = rail_cuts
            .as_ref()
            .map_or(&[][..], |r| r.areas_for(&scene.grid));
        cached.holes = Some(holes);
        cached.find_holes(areas, &scene.paint.look.mouths)
    };
    let plan = &cached.plan;
    report_overflow(&mut commands, plan.dropped, &mut scene.overflow_reported);
    if header_changed || slots_changed || clearings_changed || marks_changed || golf_changed {
        let parts = parts.as_deref_mut();
        patch_upload::change_parts(&mut buffers, parts, scene.buffer.id(), |data| {
            let [header, slots, section, mark_section, golf_section] = SECTIONS;
            if header_changed {
                data[header.clone()].copy_from_slice(bytemuck::bytes_of(&params));
                cached.header = Some(params);
            }
            // The slots that were in use, or are.
            let used = plan.instances.len().max(previous_slots) * PATCH_INSTANCE_BYTES;
            let used = slots.start..slots.end.min(slots.start + used);
            if slots_changed {
                write_patch_slots(&mut data[slots], &plan.instances, previous_slots);
            }
            if clearings_changed {
                let written = clearing_section(clearings.as_deref());
                data[section.clone()].copy_from_slice(bytemuck::cast_slice(&written));
                changes.clearings(written);
                cached.clearings = Some(clearings_version);
            }
            if marks_changed {
                let spec = scene.grid.spec;
                let (list, lagoon) = mark_list_for(&mut cached.mark_list, &scene.grid);
                let mut written = marks::mark_slots_at(list, DVec2::from(mark_focus));
                marks::set_lagoon(&mut written, lagoon);
                data[mark_section.clone()].copy_from_slice(bytemuck::cast_slice(&written));
                cached.marks = Some((spec, mark_focus));
                changes.marks(written);
            }
            if golf_changed {
                let middle = DVec2::from(mark_focus);
                let written = golf
                    .as_deref()
                    .map_or_else(|| golf::golf_slots(&[], middle), |g| g.slots(middle));
                data[golf_section.clone()].copy_from_slice(bytemuck::cast_slice(&written));
                cached.golf = Some(golf_wanted);
                changes.golf_window(mark_focus);
            }
            [
                header_changed.then_some(header),
                slots_changed.then_some(used),
                clearings_changed.then_some(section),
                marks_changed.then_some(mark_section),
                golf_changed.then_some(golf_section),
            ]
        });
    }
    let change = PoolChange {
        visibility: visibility_changed || previous_slots != plan.instances.len(),
        bounds: bounds_changed,
        meshes: meshes_changed,
    };
    if change == PoolChange::default() {
        return;
    }
    cached.visible = Some(settings.visible);
    update_pool(&mut commands, scene, &mut patches, settings.visible, change);
}

/// What changed for the pool's entities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PoolChange {
    visibility: bool,
    bounds: bool,
    meshes: bool,
}

/// Puts the plan onto the pool: shows the used slots with their bounds and meshes, hides the
/// rest, and grows the pool if the plan needs it.
fn update_pool(
    commands: &mut Commands,
    scene: &mut TerrainScene,
    patches: &mut Query<PoolPatch>,
    visible: bool,
    change: PoolChange,
) {
    let plan = &scene.patch_cache.plan;
    let shown = |slot: usize| {
        if visible && slot < plan.instances.len() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let bounds = |slot: usize| plan.bounds.get(slot).copied().unwrap_or_default();
    let mesh = |slot: usize| match scene.patch_cache.open.get(slot) {
        Some(false) => &scene.solid_mesh,
        _ => &scene.mesh,
    };
    for (patch, mut visibility, mut aabb, mut drawn) in patches {
        let slot = patch.slot as usize;
        if change.visibility {
            visibility.set_if_neq(shown(slot));
        }
        if change.bounds {
            aabb.set_if_neq(bounds(slot));
        }
        // A spare slot keeps the mesh it last drew: nothing draws it.
        if change.meshes && slot < plan.instances.len() && drawn.0 != *mesh(slot) {
            drawn.0 = mesh(slot).clone();
        }
    }
    let grown = scene.pool.len()..plan.pool_len;
    if !grown.is_empty() {
        debug!(
            from = grown.start,
            to = grown.end,
            "terrain patch pool grown"
        );
    }
    for slot in grown {
        let entity = commands
            .spawn((
                Name::new("Terrain patch"),
                TerrainPatch { slot: slot as u32 },
                Mesh3d(mesh(slot).clone()),
                MeshMaterial3d(scene.material.clone()),
                MeshTag::new(slot as u32),
                Transform::IDENTITY,
                shown(slot),
                NoAutoAabb,
                bounds(slot),
                RenderLayers::layer(TERRAIN_LAYER),
            ))
            .id();
        scene.pool.push(entity);
    }
}

#[cfg(test)]
pub(crate) mod tests;
