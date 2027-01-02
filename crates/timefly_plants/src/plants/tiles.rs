//! Streaming plant tiles around the fly (M4 design §5.4, plan Task 9): the shell over
//! [`timefly_core::vegetation::place`].
//!
//! - **What is needed.** Each frame [`stream_plant_tiles`] lists, per size class, the tiles
//!   ([`needed_tiles`]) within the class's range ([`PlantTier::range_m`]) of the camera plus one
//!   tile, the soonest needed first: by the distance from a tile's nearest point to the camera's
//!   path over the next [`PLACEMENT_LEAD_S`] (its horizontal velocity, smoothed), tiles ahead of
//!   the heading counted [`AHEAD_PRIORITY`] times nearer. So the tile the camera is in, or is
//!   about to enter, comes first, ahead of every small ground-plant tile around it: a fast fly
//!   on the web's time box otherwise met trees whose tile landed beside it (2026-12-01).
//!   Tiles are squares aligned to multiples of the class's tile side
//!   ([`class_tile_m`](timefly_core::vegetation::place::class_tile_m)) in region-local metres. A
//!   camera higher above the ground than a class's range plus a tile needs none of it, so from
//!   high up nothing is placed at all.
//! - **Placing.** Natively one [`AsyncComputeTaskPool`] task per tile, at most
//!   [`MAX_TILES_IN_FLIGHT`] at a time; on the web (or with [`GenMode::Budgeted`]) the nearest
//!   tiles' [`TilePlacer`]s are stepped a few cells at a time on the main thread until the frame's
//!   [`WEB_PLANT_BUDGET_MS`] is spent, or on a slow machine a share of the frame
//!   ([`paced_budget`]). A plant is a pure function of its cell, so the order and the timing never
//!   change what grows.
//! - **Drawing.** A placed tile gets one entity, and under it one
//!   [`ScatterPool<PlantMaterial>`] per (kind, LOD, material) present in it ([`PoolKey`]) — for
//!   boulders (M4 Task 10) a [`ScatterPool<ScatterMaterial>`] per LOD, the fine
//!   [`boulder_meshes_fine`] near and [`boulder_meshes`] beyond, with one field-boulder material
//!   ([`field_boulder_material`]) that binds the scene's terrain buffer and water as the rapids'
//!   boulders' does ([`bind_boulder_water`]) —
//!   anchored at the tile's corner ([`ScatterAnchor`]), so a recentre of the render origin moves
//!   the pools and rewrites no slot. A kind's opaque (wood) and foliage pools hold the same three
//!   variants' meshes in the same order, so an instance's shape (its seed's high bits) picks the
//!   same variant in both; where a variant has no mesh of a material, its instances are left out
//!   of that material's pool (the slot in its mesh list holds another variant's mesh, never
//!   drawn). Every pool, the plants' and the boulders', is made by one helper
//!   (`spawn_or_reuse_pool`): it comes from a free list keyed by its key and its material type,
//!   and grows [`PLANT_POOL_CHUNK`] slots at a time.
//! - **Ranges.** Each pool's range is dithered ([`plant_range`]): trees and shrubs draw their
//!   full meshes out to the class's full-mesh range and their low LOD (cards) from there to the
//!   class's range, sharing one crossfade band; ground plants one LOD out to their range.
//! - **Thinning and caps** (ruling R9-1, [`crate::plants::thinning`]): each class's material
//!   thins its instances with distance beyond its thinning start, per instance and dithered, so
//!   the densest forest keeps within the cap ([`PlantTier::cap`]) out to the full range. Boulders
//!   are not thinned (40 per hectare out to 400 m is about 2,000, a third of their cap); each
//!   fades out instead where the terrain draws it on a LOD that cannot seat it
//!   ([`field_fade`](crate::boulders::field_fade)), and its reach (`boulder_reach_m`) bounds its
//!   sets as a thinned plant's reach bounds its. Each pool holds its instances in thinning
//!   order and its set is the prefix that can show from the tile's nearest point, grown and cut
//!   as the camera moves (the scatter pool keeps a set drawing across such prefix changes). Where the drawn instances still outnumber the cap, the
//!   class's cap distance fades the farthest out, per instance and in a circle, with one warning
//!   per region, and tiles at or beyond it are not placed until the camera comes nearer.
//!   Whole tiles are never hidden by the cap.
//! - **Cache.** Placed tiles stay in an LRU of [`CACHE_FACTOR`] × the class's needed set; tiles no
//!   longer needed are hidden until evicted, their pools returned to the free list.
//! - **Clearing.** A new grid (`Arc::ptr_eq` fails: a snapshot change or a hop), a
//!   [`RegionSnapshotChanged`] or no region (no [`PlantView`]) clears every tile, cancels every
//!   placement and despawns every pool, so no plant of the old region or era survives.
//! - **Reporting.** [`PlantsChanged`] once each time the tiles settle after a change: every
//!   needed tile within its cap placed and every shown pool settled (for the benches).

use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use bevy::math::{DVec2, DVec3};
use bevy::platform::time::Instant;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::Task;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::SettlementField;
use timefly_core::terrain::{LodSettings, nearby_height_bound_m};
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};
use timefly_core::vegetation::lattice::TileRect;
use timefly_core::vegetation::place::boulders::boulder_reach_m;
use timefly_core::vegetation::place::{Plant, PlantField, TilePlacer, class_tile_m};

use crate::application::view::PlantReadiness;
use crate::boulders::{
    boulder_meshes, boulder_meshes_fine, field_boulder_material, scene_scatter_water,
};
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::plants::material::{PlantMaterial, PlantSurface, SWAY_AMPLITUDE, plant_material};
use crate::plants::meshes::{PLANT_VARIANTS, plant_lods, plant_meshes};
use crate::plants::street_trees;
use crate::plants::thinning::{class_end_m, drawn_reach_m, far_look, thin_look, thin_start_m};
use crate::region::{GenMode, RegionSnapshotChanged};
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scatter::{
    ScatterAnchor, ScatterInstance, ScatterKind, ScatterMaterial, ScatterPool, ScatterSet,
    ScatterWater, update_scatter_pools,
};
use crate::scene::ModelLodScale;
use crate::scene::NO_CAP_M;
use crate::scene::PlantLod;
use crate::scene::RegionCamera;
use crate::scene::ScatterRange;
use crate::scene::plant_tag;
use crate::scene::stream::{GridStep, grid_step};
use crate::scene::{
    PLANT_FADE_SHARE, PlantTier, PlantTileSystems, PlantView, full_mesh_range_scaled_m,
    mid_mesh_range_scaled_m, plant_range_scaled,
};

/// Marks a plant, boulder, or park scatter pool so [`sync_plant_lod_ranges`] can rescale its
/// draw range when [`ModelLodScale`] changes.
#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub(crate) struct PlantPoolLod {
    pub class: SizeClass,
    pub lod: PlantLod,
    /// Optional override for the outer `Low` LOD draw distance (used by park trees).
    pub max_end_m: Option<f32>,
}

impl PlantPoolLod {
    pub(crate) fn range(self, tier: PlantTier, lod_scale: f32) -> ScatterRange {
        if let Some(end_m) = self.max_end_m
            && self.lod == PlantLod::Low
            && let Some(full) = full_mesh_range_scaled_m(self.class, lod_scale)
        {
            let start_m = mid_mesh_range_scaled_m(tier, self.class, lod_scale).unwrap_or(full);
            return ScatterRange::Dithered {
                start_m,
                end_m,
                margin_m: PLANT_FADE_SHARE * full,
            };
        }
        plant_range_scaled(tier, self.class, self.lod, lod_scale)
    }
}
use crate::settlement::SettlementTiles;
use crate::terrain::material::palette_image;
use crate::terrain::{TerrainScene, TerrainSceneSystems};
use crate::work::paced_budget;

/// The web's plant placement budget per frame (ms; plan R8), at least ([`paced_budget`]).
pub const WEB_PLANT_BUDGET_MS: f64 = 1.5;
/// At most this many tiles are being placed at once.
pub const MAX_TILES_IN_FLIGHT: usize = 8;
/// Tiles ahead of the camera's heading count this many times nearer.
pub const AHEAD_PRIORITY: f64 = 1.5;
/// Tiles are ranked by their distance from the camera's path over this long (s): where its
/// horizontal velocity takes it.
pub const PLACEMENT_LEAD_S: f64 = 1.0;
/// The camera's velocity is smoothed over about this long (s).
const VELOCITY_SMOOTHING_S: f64 = 0.25;
/// A camera that moves farther than this in one frame (m, along the ground) jumped: its
/// velocity starts again from rest.
const JUMP_M: f64 = 2_000.0;
/// Plant pools grow this many slots at a time. A tile holds tens to a few thousand plants over many
/// pools, and Bevy looks at every slot in every frame, spare ones too.
pub const PLANT_POOL_CHUNK: usize = 8;
/// WebGL2 has no crossfade between levels of detail (`crate::webgl`): the sets change them at once
/// themselves, which spares Bevy measuring the distance to every slot in every frame.
pub(crate) use crate::scene::SUDDEN_LODS;
/// Placed tiles kept per class: this many times the class's needed set.
pub const CACHE_FACTOR: usize = 2;
/// The classes streamed here: every one (boulders since M4 Task 10).
pub const STREAMED_CLASSES: [SizeClass; 4] = SizeClass::ALL;
/// The classes drawn with the plant material (boulders draw with the scatter material).
pub const PLANT_MATERIAL_CLASSES: [SizeClass; 3] =
    [SizeClass::Tree, SizeClass::Shrub, SizeClass::Ground];
/// Cells a time-boxed placer decides between looks at the clock.
const CELLS_PER_STEP: usize = 4;

/// How plants are placed and how many show.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct PlantSettings {
    pub tier: PlantTier,
    /// `Parallel`: async tasks (native only; the web steps instead). `Budgeted`: time-boxed
    /// steps on the main thread.
    pub mode: GenMode,
    /// The most instances each class shows, by `SizeClass as usize`.
    pub caps: [usize; 4],
    /// Plants drawn in crowds ([`super::crowds`]) instead of an entity each.
    pub crowds: bool,
}

/// Leaner per-class instance caps `[Tree, Shrub, Ground, Boulder]` on WebGL2.
pub const WEBGL_PLANT_CAPS: [usize; 4] = [3_500, 3_000, 6_000, 1_500];
pub const WEBGL_MOBILE_PLANT_CAPS: [usize; 4] = [2_000, 1_500, 2_500, 1_000];

impl PlantSettings {
    /// Platform-appropriate plant streaming mode and instance caps.
    pub fn for_platform(web: bool, webgl: bool, mobile: bool) -> Self {
        let tier = if web {
            PlantTier::Web
        } else {
            PlantTier::Native
        };
        let caps = match (webgl, mobile) {
            (true, true) => WEBGL_MOBILE_PLANT_CAPS,
            (true, false) => WEBGL_PLANT_CAPS,
            (false, _) => tier.caps(),
        };
        PlantSettings {
            tier,
            mode: if web {
                GenMode::Budgeted {
                    budget: web_plant_budget(),
                }
            } else {
                GenMode::Parallel
            },
            caps,
            crowds: true,
        }
    }
}

impl Default for PlantSettings {
    fn default() -> Self {
        PlantSettings::for_platform(
            cfg!(target_arch = "wasm32"),
            cfg!(all(feature = "webgl", target_arch = "wasm32")),
            crate::region::worker::on_mobile(),
        )
    }
}

/// [`WEB_PLANT_BUDGET_MS`] as a duration.
pub fn web_plant_budget() -> Duration {
    Duration::from_secs_f64(WEB_PLANT_BUDGET_MS / 1000.0)
}

/// Domain event: the plant tiles settled after a change, showing `tiles` tiles and drawing
/// `instances` plants (thinning and the caps applied; the benches read it).
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlantsChanged {
    pub tiles: u32,
    pub instances: u32,
}

/// A tile: its class and its index on the class's tile grid.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub class: SizeClass,
    pub ix: i64,
    pub iz: i64,
}

impl TileKey {
    /// Its square, in region-local metres.
    pub fn rect(&self) -> TileRect {
        let s = class_tile_m(self.class);
        TileRect {
            min_m: [self.ix as f64 * s, self.iz as f64 * s],
            size_m: s,
        }
    }

    /// Its centre (region-local `(x, z)`).
    pub fn centre(&self) -> DVec2 {
        let r = self.rect();
        DVec2::new(r.min_m[0], r.min_m[1]) + r.size_m / 2.0
    }
}

/// A tile the camera needs: how far its centre is (m, along the ground) and its priority (how
/// far its nearest point is from the camera's path over the lead, over [`AHEAD_PRIORITY`] when
/// it lies ahead of the heading).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NeededTile {
    pub key: TileKey,
    pub distance_m: f64,
    pub priority_m: f64,
    /// How far its nearest point is (m, along the ground).
    pub near_m: f64,
}

/// The tiles of `class` within `range_m` plus one tile of the camera, at `camera` (region-local
/// metres) over ground `ground_m` high, heading along `heading`: a tile is needed where its
/// nearest point is within `√((range + tile)² − agl²)` along the ground. In priority order
/// (ties by distance, then index), for a camera standing still.
pub fn needed_tiles(
    class: SizeClass,
    range_m: f64,
    camera: DVec3,
    ground_m: f64,
    heading: DVec2,
) -> Vec<NeededTile> {
    needed_tiles_led(class, range_m, camera, ground_m, heading, DVec2::ZERO)
}

/// [`needed_tiles`] for a camera that will move `lead` (m, along the ground) over the next
/// [`PLACEMENT_LEAD_S`]: each tile's priority is its nearest point's distance from that stretch
/// of path (over [`AHEAD_PRIORITY`] ahead of the heading), so the tiles the camera is about to
/// reach rank with the one it is in.
pub fn needed_tiles_led(
    class: SizeClass,
    range_m: f64,
    camera: DVec3,
    ground_m: f64,
    heading: DVec2,
    lead: DVec2,
) -> Vec<NeededTile> {
    let size = class_tile_m(class);
    let reach_3d = range_m + size;
    let agl = (camera.y - ground_m).max(0.0);
    // A NaN height (no ground) needs nothing either.
    if agl >= reach_3d || agl.is_nan() {
        return Vec::new();
    }
    let reach = (reach_3d * reach_3d - agl * agl).sqrt();
    let c = DVec2::new(camera.x, camera.z);
    let lo = ((c - reach) / size).floor();
    let hi = ((c + reach) / size).floor();
    let mut out = Vec::new();
    for iz in lo.y as i64..=hi.y as i64 {
        for ix in lo.x as i64..=hi.x as i64 {
            let key = TileKey { class, ix, iz };
            let r = key.rect();
            let nearest = DVec2::new(
                c.x.clamp(r.min_m[0], r.min_m[0] + size),
                c.y.clamp(r.min_m[1], r.min_m[1] + size),
            );
            let near_m = nearest.distance(c);
            if near_m > reach {
                continue;
            }
            let to = key.centre() - c;
            let distance_m = to.length();
            let ahead = to.dot(heading) > 0.0;
            let min = DVec2::new(r.min_m[0], r.min_m[1]);
            let path_m = rect_segment_distance(min, min + size, c, c + lead);
            let priority_m = if ahead {
                path_m / AHEAD_PRIORITY
            } else {
                path_m
            };
            out.push(NeededTile {
                key,
                distance_m,
                priority_m,
                near_m,
            });
        }
    }
    out.sort_by(|a, b| {
        a.priority_m
            .total_cmp(&b.priority_m)
            .then(a.distance_m.total_cmp(&b.distance_m))
            .then((a.key.ix, a.key.iz).cmp(&(b.key.ix, b.key.iz)))
    });
    out
}

/// The distance from the square `[min, max]` to the segment `a`–`b` (0 where they meet).
pub fn rect_segment_distance(min: DVec2, max: DVec2, a: DVec2, b: DVec2) -> f64 {
    let to_rect = |p: DVec2| p.distance(p.clamp(min, max));
    // Liang–Barsky: does the segment cross the square?
    let d = b - a;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let mut crosses = true;
    for (p, q) in [
        (-d.x, a.x - min.x),
        (d.x, max.x - a.x),
        (-d.y, a.y - min.y),
        (d.y, max.y - a.y),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                crosses = false;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if crosses && t0 <= t1 {
        return 0.0;
    }
    let to_segment = |p: DVec2| {
        let len2 = d.length_squared();
        let t = if len2 > 0.0 {
            ((p - a).dot(d) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        p.distance(a + d * t)
    };
    [
        to_rect(a),
        to_rect(b),
        to_segment(min),
        to_segment(max),
        to_segment(DVec2::new(min.x, max.y)),
        to_segment(DVec2::new(max.x, min.y)),
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min)
}

/// A ledge within horizontal draw range may be much higher than the ground under the eye.
fn needed_on_terrain(
    grid: &RegionGrid,
    class: SizeClass,
    range: f64,
    camera: DVec3,
    heading: DVec2,
    lead: DVec2,
) -> Vec<NeededTile> {
    use timefly_core::terrain::detail::{DETAIL_MAX_AMPLITUDE_M, FINEST_QUAD_M};
    use timefly_core::vegetation::place::boulders::BOULDER_MAX_RADIUS;
    let rock = if class == SizeClass::Boulder {
        BOULDER_MAX_RADIUS
    } else {
        0.0
    };
    let radius = range + class_tile_m(class) + f64::from(rock + FINEST_QUAD_M);
    let upper =
        nearby_height_bound_m(grid, camera.x, camera.z, radius) + DETAIL_MAX_AMPLITUDE_M + rock;
    needed_tiles_led(class, range, camera, f64::from(upper), heading, lead)
}

/// One pool's place in a tile: its kind, LOD and material.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PoolKey {
    pub kind: PlantKind,
    pub lod: PlantLod,
    pub surface: PlantSurface,
}

/// The mesh handles of one (kind, LOD, material): one per variant, in variant order, and which
/// variants really have a mesh of that material (the others hold a stand-in, never drawn).
#[derive(Clone, Debug)]
struct VariantHandles {
    handles: Vec<Handle<Mesh>>,
    present: [bool; PLANT_VARIANTS],
    /// The least spheres round the meshes from half their height up ([`reach_of_mesh`]).
    radii: [f32; PLANT_VARIANTS],
}

/// How far a plant's mesh reaches from the middle of its height, in heights, its sway included.
fn reach_of_mesh(mesh: &Mesh) -> f32 {
    let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
    let places = places.and_then(|p| p.as_float3()).unwrap_or_default();
    let middle = Vec3::new(0.0, 0.5, 0.0);
    let reach = places.iter().map(|p| Vec3::from(*p).distance(middle));
    reach.fold(0.0, f32::max) + SWAY_AMPLITUDE
}

/// Every plant kind's meshes and the two plant materials, built once at startup, and the field
/// boulders' meshes and material.
#[derive(Resource, Debug)]
pub struct PlantAssets {
    pub(super) canopy: Handle<PlantMaterial>,
    meshes: HashMap<PoolKey, VariantHandles>,
    /// The kinds' close-up meshes ([`super::close_fruit`]), by variant.
    close: HashMap<PlantKind, [Handle<Mesh>; PLANT_VARIANTS]>,
    /// One material per class and surface: each class has its own thinning, cap and far colour
    /// (`PlantLook::thin`, `PlantLook::far`; ruling R9-1).
    materials: HashMap<(SizeClass, PlantSurface), Handle<PlantMaterial>>,
    /// The same for the crowds ([`PlantSettings::crowds`]; empty without them).
    crowd_materials: HashMap<(SizeClass, PlantSurface), Handle<PlantMaterial>>,
    /// The boulders' shapes by [`PlantLod`] (`as usize`): [`boulder_meshes_fine`] for the full
    /// LOD, [`boulder_meshes`] for the low.
    boulder_meshes: [Vec<Handle<Mesh>>; 2],
    boulder_material: Handle<ScatterMaterial>,
    /// Dry stand-in water while the scene has none ready (a `u_int` binding can't take the
    /// default image), and the water the material binds now.
    boulder_stand_in: ScatterWater,
    boulder_bound: ScatterWater,
}

impl PlantAssets {
    /// The field boulders' material (one for every boulder pool).
    pub fn boulder_material(&self) -> &Handle<ScatterMaterial> {
        &self.boulder_material
    }

    /// The field boulders' meshes for `lod`, by shape.
    pub fn boulder_meshes(&self, lod: PlantLod) -> &[Handle<Mesh>] {
        &self.boulder_meshes[lod as usize]
    }

    /// What is drawn over a plant of `kind` near the eye, if anything is.
    pub(super) fn close_mesh(&self, kind: PlantKind, variant: usize) -> Option<&Handle<Mesh>> {
        self.close.get(&kind).map(|m| &m[variant])
    }

    #[cfg(test)]
    pub(super) fn test_close_assets(kind: PlantKind, mesh: Handle<Mesh>) -> Self {
        Self {
            canopy: Handle::default(),
            meshes: HashMap::new(),
            close: HashMap::from([(kind, std::array::from_fn(|_| mesh.clone()))]),
            materials: HashMap::from([((kind.class(), PlantSurface::Solid), Handle::default())]),
            crowd_materials: HashMap::new(),
            boulder_meshes: [Vec::new(), Vec::new()],
            boulder_material: Handle::default(),
            boulder_stand_in: ScatterWater::default(),
            boulder_bound: ScatterWater::default(),
        }
    }

    /// The material of a class's surface.
    pub fn material(&self, class: SizeClass, surface: PlantSurface) -> &Handle<PlantMaterial> {
        &self.materials[&(class, surface)]
    }

    /// The materials of a class's surface: the slots' and the crowds'.
    fn materials_of(
        &self,
        class: SizeClass,
        surface: PlantSurface,
    ) -> impl Iterator<Item = &Handle<PlantMaterial>> {
        let key = (class, surface);
        self.materials
            .get(&key)
            .into_iter()
            .chain(self.crowd_materials.get(&key))
    }

    /// A crowd's material of a class's surface.
    pub(super) fn crowd_material(
        &self,
        class: SizeClass,
        surface: PlantSurface,
    ) -> &Handle<PlantMaterial> {
        &self.crowd_materials[&(class, surface)]
    }

    /// The mesh of a pool's shape, and how far it reaches from half its height up, in heights.
    pub(super) fn crowd_mesh(&self, key: &PoolKey, shape: usize) -> (&Handle<Mesh>, f32) {
        let v = &self.meshes[key];
        (&v.handles[shape], v.radii[shape])
    }

    /// The mesh list of a pool (one per variant, in variant order) and which variants it draws.
    pub fn pool_meshes(&self, key: &PoolKey) -> Option<(&[Handle<Mesh>], [bool; PLANT_VARIANTS])> {
        self.meshes
            .get(key)
            .map(|v| (v.handles.as_slice(), v.present))
    }
}

/// Builds every kind's meshes (Task 8) and the opaque and foliage materials over the palette,
/// and the field boulders' meshes and material.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn load_plant_assets(
    mut commands: Commands,
    settings: Res<PlantSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<PlantMaterial>>,
    mut scatter_materials: ResMut<Assets<ScatterMaterial>>,
    mut buffers: Option<ResMut<Assets<bevy::render::storage::ShaderBuffer>>>,
    mut turn: Option<ResMut<crate::scene::RegionAssetTurn>>,
    frame: Option<Res<bevy::diagnostic::FrameCount>>,
) {
    if !crate::scene::claim_region_asset_turn(turn.as_deref_mut(), frame.map(|f| f.0)) {
        return;
    }
    let start = Instant::now();
    let palette = images.add(palette_image());
    let mut handles = HashMap::new();
    let mut close = HashMap::new();
    for kind in PlantKind::ALL {
        for &lod in plant_lods(kind) {
            let mut variants = plant_meshes(kind, lod);
            let rounded: Vec<_> = variants.iter_mut().filter_map(|v| v.close.take()).collect();
            if let Ok(rounded) = <[Mesh; PLANT_VARIANTS]>::try_from(rounded) {
                close.insert(kind, rounded.map(|m| meshes.add(m)));
            }
            for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                let mut radii = [0.0; PLANT_VARIANTS];
                let parts: Vec<Option<Handle<Mesh>>> = variants
                    .iter()
                    .zip(&mut radii)
                    .map(|(v, radius)| {
                        let mesh = match surface {
                            PlantSurface::Solid => v.opaque.clone(),
                            PlantSurface::Foliage => v.foliage.clone(),
                        }?;
                        *radius = reach_of_mesh(&mesh);
                        Some(meshes.add(mesh))
                    })
                    .collect();
                let Some(stand_in) = parts.iter().flatten().next().cloned() else {
                    continue;
                };
                let present = std::array::from_fn(|i| parts[i].is_some());
                let handles_for = parts
                    .into_iter()
                    .map(|h| h.unwrap_or_else(|| stand_in.clone()))
                    .collect();
                handles.insert(
                    PoolKey { kind, lod, surface },
                    VariantHandles {
                        handles: handles_for,
                        present,
                        radii,
                    },
                );
            }
        }
    }
    let mut by_class = HashMap::new();
    let mut crowd_materials = HashMap::new();
    for class in PLANT_MATERIAL_CLASSES {
        for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
            let mut m = plant_material(&palette, surface);
            m.extension.look.thin = thin_look(thin_start_m(settings.tier, class), NO_CAP_M);
            m.extension.look.far = far_look(settings.tier, class);
            if settings.crowds {
                let mut crowd = m.clone();
                crowd.extension.crowd = true;
                crowd_materials.insert((class, surface), materials.add(crowd));
            }
            by_class.insert((class, surface), materials.add(m));
        }
    }
    debug!(
        pools = handles.len(),
        ms = format!("{:.1}", start.elapsed().as_secs_f64() * 1e3),
        "plant meshes built"
    );
    let stand_in = ScatterWater::placeholder(&mut images, buffers.as_deref_mut());
    let boulder_material = scatter_materials.add(field_boulder_material(&palette, &stand_in));
    let boulder_meshes = [
        boulder_meshes_fine().map(|m| meshes.add(m)).to_vec(),
        boulder_meshes().map(|m| meshes.add(m)).to_vec(),
    ];
    let mut canopy = plant_material(&palette, PlantSurface::Foliage);
    let near = settings.tier.range_m(SizeClass::Tree);
    // Distance bands for batched crowns: overlap individual trees, then fade to terrain.
    let far = super::canopy::range_m(settings.tier);
    // The low tag byte carries the tile arrival fade, not per-tree colour jitter.
    canopy.extension.look.light.y = 0.0;
    canopy.extension.look.light.z = 0.0;
    canopy.extension.look.far = Vec4::new(0.45 * near, near, 0.35, far);
    commands.insert_resource(PlantAssets {
        canopy: materials.add(canopy),
        meshes: handles,
        close,
        materials: by_class,
        crowd_materials,
        boulder_meshes,
        boulder_material,
        boulder_stand_in: stand_in.clone(),
        boulder_bound: stand_in,
    });
    crate::scene::log_region_asset_load("plant_assets", start.elapsed().as_secs_f64() * 1e3);
}

/// A tile being placed.
enum Placing {
    /// Natively, an async task (the web steps instead).
    #[cfg(not(target_arch = "wasm32"))]
    Task(Task<(Vec<Plant>, f32)>),
    /// Stepped, with the settlements' reservation its tile is placed with.
    Steps(Box<TilePlacer>, Option<Arc<SettlementField>>),
}

impl Placing {
    fn start(
        mode: GenMode,
        view: &PlantView,
        reserve: Option<Arc<SettlementField>>,
        key: TileKey,
        measure: bool,
    ) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = measure;
        match mode {
            #[cfg(not(target_arch = "wasm32"))]
            GenMode::Parallel => {
                let (grid, lod) = (view.grid.clone(), view.settings);

                Placing::Task(bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                    let start = measure.then(Instant::now);
                    let field = PlantField {
                        settlements: reserve.as_deref(),
                        ..PlantField::new(&grid, lod)
                    };
                    let plants =
                        timefly_core::vegetation::place::place_tile(&field, key.class, key.rect());
                    (
                        plants,
                        start.map_or(0.0, |s| s.elapsed().as_secs_f32() * 1e3),
                    )
                }))
            }
            _ => {
                let field = PlantField {
                    settlements: reserve.as_deref(),
                    ..PlantField::new(&view.grid, view.settings)
                };
                Placing::Steps(
                    Box::new(TilePlacer::new(&field, key.class, key.rect())),
                    reserve,
                )
            }
        }
    }
}

/// A placed tile.
#[derive(Debug)]
pub struct PlacedTile {
    pub key: TileKey,
    pub plants: Arc<[Plant]>,
    /// The settlement tiles its street trees are from ([`super::street_trees`]).
    pub(super) streets: street_trees::Streets,
    /// The tile's entity (its pools are its children).
    pub entity: Entity,
    pub pools: Vec<PlacedPool>,
    /// Every plant's reach ([`drawn_reach_m`]), region-local `(x, z)` and seed, farthest reach
    /// first: the plants that can show from a distance are a prefix.
    pub reach: Vec<(f32, DVec2, u32)>,
    /// `[min_y, max_top_y]` of all plants in this tile (m), for tile-level frustum culling.
    pub(super) y_bounds: [f32; 2],
    /// Where the camera was (region-local, m) and the class's cap distance when the pools' sets
    /// were last refreshed.
    pub refreshed_at: DVec3,
    pub refreshed_cap_m: f32,
    /// The model-LOD distance multiplier when the pools' sets were last refreshed.
    pub refreshed_lod_scale: f32,
    /// The frame it was last needed in.
    pub last_needed: u64,
    pub shown: bool,
    /// Its distance and priority when last needed.
    pub distance_m: f64,
    pub priority_m: f64,
    /// The order it was placed in (0 first, since the last clear).
    pub order: u64,
}

impl PlacedTile {
    /// How far along the ground its nearest edge is from `camera` (region-local m).
    pub fn nearest_m(&self, camera: DVec3) -> f64 {
        let rect = self.key.rect();
        let min = DVec2::from(rect.min_m);
        camera
            .xz()
            .distance(camera.xz().clamp(min, min + rect.size_m))
    }

    /// Test the nearest tile edge, allowing for crowns beyond the boundary.
    pub fn nearby_tree(&self, view: &PlantView, range: f64) -> bool {
        self.shown
            && self.key.class == SizeClass::Tree
            && self.nearest_m(view.camera_local_m) < range + 6.
    }
}

/// A pool's set holds every instance within this slack (m) of showing from the camera's place
/// at its tile's last refresh, so it holds whatever shows until the camera has moved this far
/// (less any growth of the cap distance), and an instance leaves it only far past its fade.
pub const SET_SLACK_M: f32 = 8.0;
/// A tile's sets are refreshed, within the frame's [`REFRESH_WORK`], once the camera has moved
/// this far (m, in 3D) since the tile's last refresh...
pub const REFRESH_M: f64 = 2.0;
/// ...and in the frame it has moved this far, whatever the work: with [`CAP_REFRESH_M`], still
/// inside [`SET_SLACK_M`] (no instance that shows is ever missing from its set).
pub const REFRESH_DEADLINE_M: f64 = 5.0;
/// The instances a frame's soft refreshes may look at (deadline refreshes and cap changes are
/// not counted against it), so the work spreads over the frames as the camera moves.
pub const REFRESH_WORK: usize = 8_192;
/// A cap distance changed by more than this (m) refreshes the class's sets: grown, so what now
/// shows is held; shrunk, so what the cap fades out leaves the sets (task review).
pub const CAP_REFRESH_M: f32 = 2.0;

/// One pool of a placed tile: all its instances in thinning order (farthest reach first), their
/// reaches, the distances its LOD draws over (3D, Bevy's range with its margins), and the set
/// it draws now ([`PlacedPool::refresh`]), each member in a slot it keeps while it stays.
#[derive(Debug)]
pub struct PlacedPool {
    pub key: PoolKey,
    /// The type of its pool's material (`ScatterPool<M>`'s `M`): the free list hands a pool
    /// back only to a pool of the same key and material type.
    pub material: TypeId,
    /// What draws it; [`Entity::PLACEHOLDER`] for a crowd's ([`PlacedPool::crowd`]).
    pub entity: Entity,
    pub instances: Arc<[ScatterInstance]>,
    pub reach: Vec<f32>,
    /// `[near, far]` (m): Bevy's visibility range of the pool's LOD, margins included, or where it
    /// changes ([`SUDDEN_LODS`]).
    pub lod_m: [f32; 2],
    /// The bands (m) its LOD fades in and out over: the margins of Bevy's visibility range.
    fade_m: [Range<f32>; 2],
    /// How far (m) past `lod_m` the set holds instances.
    lod_slack_m: f32,
    pub set: Arc<[ScatterInstance]>,
    /// Each slot's instance (an index into `instances`)...
    slots: Vec<u32>,
    /// ...and each instance's slot ([`NO_SLOT`] when not in the set).
    slot_of: Vec<u32>,
}

/// An instance in no slot.
const NO_SLOT: u32 = u32::MAX;

/// Where a tile's new pools go ([`PlantTiles::spawn_or_reuse_pool`]): the tile's entity and
/// anchor, and the camera (relative to the anchor), the class's cap distance and the tile's
/// nearest point's distance their sets are first refreshed for.
struct PoolSite {
    tile: Entity,
    anchor: DVec3,
    camera: Vec3,
    cap_m: f32,
    near_m: f32,
    /// Whether the LODs change at once ([`SUDDEN_LODS`]).
    sudden: bool,
}

/// How far along the ground a placed plant of `class` can show at all (m): a thinned class's
/// [`drawn_reach_m`] from its thinning start `start_m`; a boulder's [`boulder_reach_m`] (on the
/// region's LOD lattice, as `field_boulder_look` bakes it), by its radius.
pub fn plant_reach_m(class: SizeClass, p: &Plant, start_m: f32) -> f32 {
    if class == SizeClass::Boulder {
        boulder_reach_m(&LodSettings::region(), p.height_m)
    } else {
        drawn_reach_m(p.seed, start_m)
    }
}

/// The scatter kind a pool's sets are (only logged): boulders' or plants'.
fn pool_scatter_kind(key: &PoolKey) -> ScatterKind {
    if key.kind == PlantKind::Boulder {
        ScatterKind::Boulders
    } else {
        ScatterKind::Plants
    }
}

/// The distances ([`PlacedPool::lod_m`]) a pool drawn over `range` draws between.
fn lod_bounds_m(range: ScatterRange, sudden: bool) -> [f32; 2] {
    let range = range.visibility_range();
    let [near, far] = [range.start_margin, range.end_margin];
    if sudden {
        [near.start.midpoint(near.end), far.start.midpoint(far.end)]
    } else {
        [near.start, far.end]
    }
}

/// The bands ([`PlacedPool::dither_level`]) a pool drawn over `range` fades in and out over.
fn fade_bands_m(range: ScatterRange) -> [Range<f32>; 2] {
    let range = range.visibility_range();
    [range.start_margin, range.end_margin]
}

impl PlacedPool {
    /// A pool of the tile at `site`, its set for the site's camera, nothing drawing it yet.
    fn placed<M: Material>(
        site: &PoolSite,
        key: PoolKey,
        drawn: Vec<(f32, ScatterInstance)>,
        range: ScatterRange,
    ) -> Self {
        let (reach, instances): (Vec<f32>, Vec<ScatterInstance>) = drawn.into_iter().unzip();
        let material = TypeId::of::<M>();
        let mut pool = Self::new(key, material, instances.into(), reach, range, site.sudden);
        pool.refresh(site.camera, site.cap_m, site.near_m);
        pool
    }

    fn new(
        key: PoolKey,
        material: TypeId,
        instances: Arc<[ScatterInstance]>,
        reach: Vec<f32>,
        range: ScatterRange,
        sudden: bool,
    ) -> Self {
        let n = instances.len();
        PlacedPool {
            key,
            material,
            entity: Entity::PLACEHOLDER,
            instances,
            reach,
            lod_m: lod_bounds_m(range, sudden),
            fade_m: fade_bands_m(range),
            lod_slack_m: if sudden { 0.0 } else { SET_SLACK_M },
            set: Arc::from([]),
            slots: Vec::new(),
            slot_of: vec![NO_SLOT; n],
        }
    }

    /// Whether its plants are drawn by the [crowds](super::crowds), not by slots of its own.
    pub fn crowd(&self) -> bool {
        self.entity == Entity::PLACEHOLDER
    }

    /// Bevy's dither level (`get_visibility_range_dither_level`) of a plant `distance_m` from the
    /// camera: 0 whole, toward -16 as its LOD fades in, toward 16 as it fades out, none out of the
    /// range. Whole where the LODs [change at once](SUDDEN_LODS), as the set's members are then.
    pub fn dither_level(&self, distance_m: f32, sudden: bool) -> Option<i32> {
        if sudden {
            return Some(0);
        }
        let [fade_in, fade_out] = &self.fade_m;
        if !(fade_in.start..fade_out.end).contains(&distance_m) {
            return None;
        }
        let level = |band: &Range<f32>| {
            let share = (distance_m - band.start) / (band.end - band.start);
            ((share * 16.0).round() as i32).clamp(0, 16)
        };
        Some(if distance_m >= fade_out.start {
            level(fade_out)
        } else if distance_m >= fade_in.end {
            0
        } else {
            level(fade_in) - 16
        })
    }

    /// Whether instance `k` can show, within [`SET_SLACK_M`], for a camera at `camera`
    /// (relative to the pool's anchor, m) under the cap distance `cap_m` (ruling R9-1, task
    /// review): along the ground nearer than its reach and the cap, in 3D within the LOD's
    /// range.
    fn can_show(&self, k: usize, camera: Vec3, cap_m: f32) -> bool {
        let to = self.instances[k].translation - camera;
        let along = to.xz().length();
        let d3 = to.length();
        let [lo, hi] = self.lod_m;
        along < self.reach[k] + SET_SLACK_M
            && along < cap_m + SET_SLACK_M
            && d3 < hi + self.lod_slack_m
            && d3 >= lo - self.lod_slack_m
    }

    /// Updates the set to the instances that [can show](Self::can_show) for a camera at
    /// `camera` (relative to the anchor), `near_m` along the ground from the tile's nearest
    /// point (only the reach-sorted prefix that can reach the tile is looked at); true if it
    /// changed. Members keep their slots: a leaving instance's slot takes the last slot's
    /// instance and an entering one is appended, so a change rewrites at most two slots per
    /// instance that enters or leaves (task re-review), with a sparse scatter pool.
    fn refresh(&mut self, camera: Vec3, cap_m: f32, near_m: f32) -> bool {
        let candidates = self.reach.partition_point(|&r| r + SET_SLACK_M > near_m);
        let leaving: Vec<u32> = self
            .slots
            .iter()
            .copied()
            .filter(|&k| (k as usize) >= candidates || !self.can_show(k as usize, camera, cap_m))
            .collect();
        for k in &leaving {
            let slot = self.slot_of[*k as usize] as usize;
            let last = self.slots.pop().expect("a member has a slot");
            if slot < self.slots.len() {
                self.slots[slot] = last;
                self.slot_of[last as usize] = slot as u32;
            }
            self.slot_of[*k as usize] = NO_SLOT;
        }
        let mut entered = false;
        for k in 0..candidates {
            if self.slot_of[k] == NO_SLOT && self.can_show(k, camera, cap_m) {
                self.slot_of[k] = self.slots.len() as u32;
                self.slots.push(k as u32);
                entered = true;
            }
        }
        if leaving.is_empty() && !entered {
            return false;
        }
        self.set = self
            .slots
            .iter()
            .map(|&k| self.instances[k as usize])
            .collect();
        true
    }
}

/// Reusable scratch buffers for [`PlantTiles::plan`].
#[derive(Default)]
struct PlanScratch {
    distances: [Vec<f32>; 4],
    by_class: [Vec<TileKey>; 4],
}

/// The streamed plant tiles (module docs).
#[derive(Resource)]
pub struct PlantTiles {
    pub(super) geysers: crate::scene::GeyserClearings,
    pub(super) rail_clearance: Option<Arc<crate::railways::RailClearance>>,
    pub(super) grid: Option<Arc<RegionGrid>>,
    tiles: HashMap<TileKey, PlacedTile>,
    placing: HashMap<TileKey, Placing>,
    /// Evicted pools by key and material type ([`PlacedPool::material`]).
    free: HashMap<(PoolKey, TypeId), Vec<Entity>>,
    free_root: Option<Entity>,
    frame: u64,
    placed_count: u64,
    cap_warned: [bool; 4],
    cap_warnings: u32,
    /// Each class's cap distance (m; [`NO_CAP_M`] while it does not bind), as its materials
    /// hold it; NaN until written for this region, so the first frame writes it.
    cap_m: [f32; 4],
    /// Each class's instances drawn last frame (their fade above 0, the cap's included).
    drawn: [usize; 4],
    /// The camera's place last frame (region-local m) and its smoothed horizontal velocity
    /// (m/s), for the placement lead ([`PLACEMENT_LEAD_S`]).
    last_camera: Option<DVec3>,
    velocity: DVec2,
    /// After a snapshot change, the spec of the grid placement waits for.
    awaiting: Option<timefly_core::region::grid::RegionSpec>,
    dirty: bool,
    settled: bool,
    /// Whether some placed tiles still lack their street trees, or keep them after their
    /// streets went ([`plant_streets`]).
    streets_due: bool,
    place_ms: f64,
    stream_ms: f64,
    /// Each class's tiles' placement times since the last clear (ms, by `SizeClass as usize`):
    /// natively a worker task's own time, time-boxed the sum of a placer's steps.
    tile_ms: Option<[Vec<f32>; 4]>,
    /// The time-boxed placers' steps so far (ms).
    stepped_ms: HashMap<TileKey, f64>,
    plan_scratch: PlanScratch,
    /// Test hook (ruling M-3): the time-boxed placement's work (each step and install) runs
    /// this many times as long, as on a slower runner ([`slowed`]). 1 outside tests.
    #[cfg(test)]
    pub(crate) slowdown: u32,
    /// Test hook: the time box counts work, not time: this many cells a frame (an install a
    /// quarter cell a plant), the same on any runner, for tests of what a slow placement shows.
    pub work_box: Option<usize>,
    /// Test hook: [`PlantTiles::place_ms`] on the stream system's thread's own CPU clock
    /// ([`thread_cpu_time`]), which does not run while the thread is preempted.
    #[cfg(test)]
    place_cpu_ms: f64,
}

impl Default for PlantTiles {
    fn default() -> Self {
        PlantTiles {
            geysers: Default::default(),
            rail_clearance: Some(Arc::default()),
            grid: None,
            tiles: HashMap::new(),
            placing: HashMap::new(),
            free: HashMap::new(),
            free_root: None,
            frame: 0,
            placed_count: 0,
            cap_warned: [false; 4],
            cap_warnings: 0,
            cap_m: [f32::NAN; 4],
            drawn: [0; 4],
            last_camera: None,
            velocity: DVec2::ZERO,
            awaiting: None,
            dirty: false,
            settled: false,
            streets_due: false,
            place_ms: 0.0,
            stream_ms: 0.0,
            tile_ms: Default::default(),
            stepped_ms: HashMap::new(),
            plan_scratch: PlanScratch::default(),
            #[cfg(test)]
            slowdown: 1,
            work_box: None,
            #[cfg(test)]
            place_cpu_ms: 0.0,
        }
    }
}

impl PlantTiles {
    /// Installs the placements whose tasks have finished, timing them when measured.
    #[cfg(not(target_arch = "wasm32"))]
    fn install_finished(
        &mut self,
        commands: &mut Commands,
        assets: &PlantAssets,
        settings: &PlantSettings,
        camera: DVec3,
        lod_scale: f32,
    ) {
        let mut finished: Vec<(TileKey, Vec<Plant>)> = Vec::new();
        let tiles_ms = &mut self.tile_ms;
        self.placing.retain(|&key, placing| match placing {
            Placing::Task(task) => match bevy::tasks::futures::check_ready(task) {
                Some((plants, ms)) => {
                    if let Some(times) = tiles_ms {
                        times[key.class as usize].push(ms);
                    }
                    finished.push((key, plants));
                    false
                }
                None => true,
            },
            Placing::Steps(..) => true,
        });
        for (key, plants) in finished {
            self.install(commands, assets, settings, key, plants, camera, lod_scale);
        }
    }

    /// Whether every shown tile's pools have settled (`pool_settled` of each pool's entity).
    fn pools_settled(&self, pool_settled: impl Fn(Entity) -> bool) -> bool {
        self.tiles
            .values()
            .filter(|t| t.shown)
            .all(|t| t.pools.iter().all(|p| p.crowd() || pool_settled(p.entity)))
    }

    /// Follows the region: drops the tiles when the snapshot changes or a new grid arrives,
    /// and waits (false) while the changed snapshot's grid is not yet the view's (the message
    /// may come before the scene swaps its grid, and nothing of the old era is placed again).
    fn follow(
        &mut self,
        grid: &Arc<RegionGrid>,
        changed_to: Option<timefly_core::region::grid::RegionSpec>,
        commands: &mut Commands,
    ) -> bool {
        match grid_step(self.grid.as_ref(), self.awaiting, changed_to, grid) {
            GridStep::Await(spec) => {
                if self.grid.is_some() {
                    info!(
                        tiles = self.tiles.len(),
                        "plant tiles cleared: a snapshot change"
                    );
                    self.clear(commands);
                }
                self.awaiting = Some(spec);
                return false;
            }
            GridStep::Replace => {
                if self.grid.is_some() {
                    info!(
                        tiles = self.tiles.len(),
                        "plant tiles cleared: a new region grid"
                    );
                }
                self.clear(commands);
                self.awaiting = None;
                self.geysers = crate::scene::GeyserClearings::new(grid.spec);
                self.grid = Some(grid.clone());
            }
            GridStep::Continue => {}
        }
        true
    }

    /// Test hook: `plants` placed as the tile `key`, without pools.
    #[cfg(test)]
    pub(super) fn put(&mut self, key: TileKey, entity: Entity, plants: &[Plant], shown: bool) {
        let y_bounds = plant_y_bounds(plants);
        let tile = PlacedTile {
            key,
            plants: Arc::from(plants),
            streets: Default::default(),
            entity,
            pools: Vec::new(),
            reach: Vec::new(),
            y_bounds,
            refreshed_at: DVec3::ZERO,
            refreshed_cap_m: NO_CAP_M,
            refreshed_lod_scale: 1.0,
            last_needed: 0,
            shown,
            distance_m: 0.0,
            priority_m: 0.0,
            order: 0,
        };
        self.tiles.insert(key, tile);
    }

    /// The tiles placed since the last clear.
    pub(super) fn placed_count(&self) -> u64 {
        self.placed_count
    }

    /// Whether tiles are placed for `grid` and can be drawn: its railways are known.
    fn ready_for(&self, grid: &Arc<RegionGrid>) -> bool {
        self.rail_clearance.is_some() && self.grid.as_ref().is_some_and(|g| Arc::ptr_eq(g, grid))
    }

    /// The placed tile `key`.
    pub(super) fn placed_mut(&mut self, key: &TileKey) -> Option<&mut PlacedTile> {
        self.tiles.get_mut(key)
    }

    /// The placed tiles, in no order.
    pub fn placed(&self) -> impl Iterator<Item = &PlacedTile> {
        self.tiles.values()
    }

    /// The placed tile of `class` containing region-local `(x, z)`, in O(1).
    pub fn tile_at(&self, class: SizeClass, pos: DVec2) -> Option<&PlacedTile> {
        let size = class_tile_m(class);
        let key = TileKey {
            class,
            ix: (pos.x / size).floor() as i64,
            iz: (pos.y / size).floor() as i64,
        };
        self.tiles.get(&key)
    }

    /// Tiles being placed.
    pub fn in_flight(&self) -> usize {
        self.placing.len()
    }

    /// Whether every needed tile within its cap is placed and shown, and every shown pool has
    /// settled.
    pub fn settled(&self) -> bool {
        self.settled
    }

    /// How long the last frame spent placing on the main thread (ms): stepping and installing
    /// placements and starting new ones, not the tiles' bookkeeping.
    pub fn place_ms(&self) -> f64 {
        self.place_ms
    }

    /// [`PlantTiles::place_ms`] in the stream system's thread's CPU time (ms): the placement's
    /// own work, without the time the thread waited preempted on a loaded machine.
    #[cfg(test)]
    pub(crate) fn place_cpu_ms(&self) -> f64 {
        self.place_cpu_ms
    }

    /// How long the last frame's streaming took in all (ms): placing, plus the needed tiles,
    /// the thinning prefixes, the cap and the cache.
    pub fn stream_ms(&self) -> f64 {
        self.stream_ms
    }

    /// Enables per-tile placement history for a benchmark or diagnostic run.
    pub fn record_placement_times(&mut self) {
        self.tile_ms.get_or_insert_with(Default::default);
    }

    /// The placement times (ms) of the tiles of `class` placed since the last clear (a new
    /// region or era): natively each worker task's own time (off the main thread), time-boxed
    /// the sum of its placer's steps (on it). For the benches (M4 Task 13).
    pub fn tile_place_ms(&self, class: SizeClass) -> &[f32] {
        self.tile_ms
            .as_ref()
            .map_or(&[], |times| times[class as usize].as_slice())
    }

    /// Cap warnings logged (one per class per region).
    pub fn cap_warnings(&self) -> u32 {
        self.cap_warnings
    }

    /// Whether `class` reached its cap in this region.
    pub fn cap_reached(&self, class: SizeClass) -> bool {
        self.cap_warned[class as usize]
    }

    /// The cap distance of `class` its materials hold (m; [`NO_CAP_M`] while it does not
    /// bind): no instance at or beyond it shows.
    pub fn cap_m(&self, class: SizeClass) -> f32 {
        self.cap_m[class as usize]
    }

    /// The instances of `class` drawn last frame (fade above 0).
    pub fn drawn(&self, class: SizeClass) -> usize {
        self.drawn[class as usize]
    }

    /// The grid the tiles come from.
    pub fn grid(&self) -> Option<&Arc<RegionGrid>> {
        self.grid.as_ref()
    }
}

/// The plants' systems without the material's render plugin and shader (headless tests): the
/// settings, the assets, the streaming from [`PlantView`] and [`PlantsChanged`]. The plant
/// pools' own steps come from the material plugin ([`add_plant_material_systems`](
/// crate::plants::material::add_plant_material_systems)).
pub fn add_plant_tile_systems(app: &mut App) {
    app.add_message::<RegionSnapshotChanged>()
        .init_resource::<PlantSettings>()
        .init_resource::<PlantTiles>()
        .init_resource::<PlantReadiness>()
        .init_resource::<crate::scene::RegionAssetTurn>()
        .add_domain_event::<PlantsChanged>()
        .add_systems(
            Startup,
            load_plant_assets.run_if(not(resource_exists::<crate::scene::GlobeRenderStatus>)),
        )
        .add_systems(
            Update,
            load_plant_assets
                .run_if(resource_exists::<crate::scene::GlobeRenderStatus>)
                .run_if(not(resource_exists::<PlantAssets>))
                .run_if(crate::scene::region_assets_due),
        )
        .add_systems(Update, bind_boulder_water.after(TerrainSceneSystems))
        .add_systems(
            PostUpdate,
            (
                (plant_streets, stream_plant_tiles, publish_plant_readiness)
                    .chain()
                    .in_set(PlantTileSystems),
                sync_plant_lod_ranges.after(PlantTileSystems),
            )
                .before(RenderOriginSystems)
                .before(update_scatter_pools::<PlantMaterial>)
                .before(update_scatter_pools::<ScatterMaterial>),
        );
}

fn publish_plant_readiness(tiles: Res<PlantTiles>, mut ready: ResMut<PlantReadiness>) {
    match tiles.grid().filter(|_| tiles.settled()) {
        Some(grid) if !ready.ready_for(grid) => ready.0 = Some(grid.clone()),
        None if ready.0.is_some() => ready.0 = None,
        _ => {}
    }
}

/// Keeps every live plant, field-boulder, and park-tree pool's `ScatterRange` matched to the
/// current [`ModelLodScale`].
pub(crate) fn sync_plant_lod_ranges(
    settings: Res<PlantSettings>,
    lod_scale: Option<Res<ModelLodScale>>,
    mut plant_pools: Query<(&PlantPoolLod, &mut ScatterPool<PlantMaterial>)>,
    mut boulder_pools: Query<
        (&PlantPoolLod, &mut ScatterPool<ScatterMaterial>),
        Without<ScatterPool<PlantMaterial>>,
    >,
) {
    let scale = lod_scale.as_deref().map_or(1.0, ModelLodScale::scale);
    for (tag, mut pool) in &mut plant_pools {
        pool.set_range(tag.range(settings.tier, scale));
    }
    for (tag, mut pool) in &mut boulder_pools {
        pool.set_range(tag.range(settings.tier, scale));
    }
}

/// The field boulders' material binds the scene's terrain buffer and water once its water is
/// ready, the dry stand-in otherwise ([`scene_scatter_water`], the rapids' boulders' rule): the
/// fade reads the camera and the ground under it from the buffer.
pub fn bind_boulder_water(
    scene: Option<Res<TerrainScene>>,
    assets: Option<ResMut<PlantAssets>>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<ScatterMaterial>>,
) {
    let Some(mut assets) = assets else { return };
    let water = scene_scatter_water(scene.as_deref(), &images, &assets.boulder_stand_in);
    if water != assets.boulder_bound {
        if let Some(mut m) = materials.get_mut(&assets.boulder_material) {
            water.bind(&mut m.extension);
        }
        assets.boulder_bound = water;
    }
}

/// Writes [`PlantView`] from the terrain scene and its camera, and removes it with no scene.
pub fn sync_plant_view(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    origin: Res<RenderOrigin>,
    cameras: Query<&Transform, With<RegionCamera>>,
    view: Option<ResMut<PlantView>>,
) {
    let Some(scene) = scene else {
        if view.is_some() {
            commands.remove_resource::<PlantView>();
        }
        return;
    };
    let Ok(camera) = cameras.get(scene.camera) else {
        return;
    };
    let camera_local_m = origin.to_local(camera.translation);
    let forward = camera.rotation * Vec3::NEG_Z;
    let heading = DVec2::new(f64::from(forward.x), f64::from(forward.z))
        .try_normalize()
        .unwrap_or(DVec2::NEG_Y);
    match view {
        Some(mut v) => {
            if !Arc::ptr_eq(&v.grid, &scene.grid) {
                v.grid = scene.grid.clone();
            }
            v.settings = scene.settings;
            v.camera_local_m = camera_local_m;
            v.heading = heading;
        }
        None => commands.insert_resource(PlantView {
            grid: scene.grid.clone(),
            settings: scene.settings,
            camera_local_m,
            heading,
        }),
    }
}

/// Every streamed class's tiles the camera needs, in one priority order (the soonest reached
/// first; ties — notably tiles directly on the upcoming flight path at `priority_m == 0` —
/// broken by size class (`Tree` first) then distance, so smaller shrub/boulder/ground tiles whose
/// centres lie closer do not starve tree tiles ahead of a fast fly), and how many each class
/// needs.
fn needed_by_class(
    view: &PlantView,
    settings: &PlantSettings,
    lead: DVec2,
) -> (Vec<NeededTile>, [usize; 4]) {
    let mut needed: Vec<NeededTile> = Vec::new();
    let mut per_class = [0usize; 4];
    for class in STREAMED_CLASSES {
        let range = f64::from(settings.tier.range_m(class));
        let n = needed_on_terrain(
            &view.grid,
            class,
            range,
            view.camera_local_m,
            view.heading,
            lead,
        );
        per_class[class as usize] = n.len();
        needed.extend(n);
    }
    needed.sort_by(|a, b| {
        a.priority_m
            .total_cmp(&b.priority_m)
            .then((a.key.class as usize).cmp(&(b.key.class as usize)))
            .then(a.distance_m.total_cmp(&b.distance_m))
    });
    (needed, per_class)
}

/// Whether a needed tile's nearest point lies within its class's cap distance: tiles at or
/// beyond it are not placed (ruling R9-1).
fn within_cap(t: &NeededTile, cap_m: &[f32; 4]) -> bool {
    t.near_m < f64::from(cap_m[t.key.class as usize])
}

/// Whether ground in sight misses plants: a tile not placed yet, nearer than where its class
/// fades out.
fn bare_in_sight(tiles: &PlantTiles, tier: PlantTier, needed: &[NeededTile]) -> bool {
    needed.iter().any(|t| {
        let full_m = f64::from((1.0 - PLANT_FADE_SHARE) * tier.range_m(t.key.class));
        t.near_m < full_m && within_cap(t, &tiles.cap_m) && !tiles.tiles.contains_key(&t.key)
    })
}

/// Stamps the placed tiles the camera needs this frame with the frame and their distances.
fn mark_placed_needed(tiles: &mut PlantTiles, needed: &[NeededTile]) {
    let frame = tiles.frame;
    for t in needed {
        if let Some(p) = tiles.tiles.get_mut(&t.key) {
            p.last_needed = frame;
            p.distance_m = t.distance_m;
            p.priority_m = t.priority_m;
        }
    }
}

/// Only boulders can be placed before railway clearances arrive.
fn plant_candidate(class: SizeClass, known: bool, rails_ready: bool) -> bool {
    !known && (class == SizeClass::Boulder || rails_ready)
}

/// The first placement may start even on a spent frame to guarantee progress.
fn plant_admission(in_flight: usize, spent: bool) -> bool {
    in_flight < MAX_TILES_IN_FLIGHT && (in_flight == 0 || !spent)
}

/// Adds the street trees to the placed tree tiles, and takes them off again with their streets.
fn plant_streets(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    settings: Res<PlantSettings>,
    assets: Option<Res<PlantAssets>>,
    mut tiles: ResMut<PlantTiles>,
    settlements: Option<Res<SettlementTiles>>,
    lod_scale: Option<Res<ModelLodScale>>,
) {
    let (Some(view), Some(assets), Some(settlements)) = (view, assets, settlements) else {
        return;
    };
    if !tiles.ready_for(&view.grid) {
        return;
    }
    let scale = lod_scale.as_deref().map_or(1.0, ModelLodScale::scale);
    let stale = street_trees::stale_tiles(&tiles, &settlements, view.camera_local_m);
    tiles.streets_due = !stale.is_empty();
    for stale in stale {
        let look = (&*assets, &*settings);
        tiles.replant(&mut commands, look, stale, &settlements, (&view, scale));
    }
}

/// Lists, places, shows and evicts the plant tiles (module docs).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn stream_plant_tiles(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    settings: Res<PlantSettings>,
    assets: Option<Res<PlantAssets>>,
    mut tiles: ResMut<PlantTiles>,
    mut snapshots: MessageReader<RegionSnapshotChanged>,
    mut changed: MessageWriter<PlantsChanged>,
    time: Res<Time<Real>>,
    pools: Query<&ScatterPool<PlantMaterial>>,
    boulder_pools: Query<&ScatterPool<ScatterMaterial>>,
    mut materials: ResMut<Assets<PlantMaterial>>,
    mut scatter_materials: ResMut<Assets<ScatterMaterial>>,
    settlements: Option<Res<SettlementTiles>>,
    rails: Option<Res<crate::railways::RailReservations>>,
    lod_scale: Option<Res<ModelLodScale>>,
) {
    let changed_to = snapshots.read().last().map(|m| m.spec);
    let scale = lod_scale.as_deref().map_or(1.0, ModelLodScale::scale);
    let tiles = &mut *tiles;
    let Some(view) = view else {
        tiles.awaiting = None;
        if tiles.grid.is_some() {
            info!(tiles = tiles.tiles.len(), "plant tiles cleared: no region");
            tiles.clear(&mut commands);
        }
        return;
    };
    let Some(assets) = assets else { return };
    if !tiles.follow(&view.grid, changed_to, &mut commands) {
        return;
    }
    if let Some(rails) = rails {
        tiles.rail_clearance = rails.for_grid(&view.grid);
    }
    tiles.frame += 1;
    let start = Instant::now();
    #[cfg(test)]
    let cpu_start = thread_cpu_time();

    // What the camera needs, every class in one priority order: the soonest reached first.
    let camera = view.camera_local_m;
    tiles.track_camera(camera, time.delta_secs_f64());
    // Real time: the virtual clock clamps a long frame and stops while paused, but the camera
    // moves in real time.
    let lead = tiles.velocity * PLACEMENT_LEAD_S;
    let (needed, needed_per_class) = needed_by_class(&view, &settings, lead);
    mark_placed_needed(tiles, &needed);

    // Finished placements become tiles: natively as their tasks finish; time-boxed, stepped and
    // installed nearest first within the frame's budget.
    let bare = bare_in_sight(tiles, settings.tier, &needed);
    let mode = match settings.mode {
        GenMode::Budgeted { budget } if cfg!(target_arch = "wasm32") => GenMode::Budgeted {
            budget: paced_budget(budget, time.delta(), bare),
        },
        mode => mode,
    };
    let worked_cells = match mode {
        #[cfg(not(target_arch = "wasm32"))]
        GenMode::Parallel => {
            tiles.install_finished(&mut commands, &assets, &settings, camera, scale);
            0
        }
        #[cfg(target_arch = "wasm32")]
        GenMode::Parallel => place_budgeted(
            tiles,
            &mut commands,
            &assets,
            &settings,
            &view,
            &needed,
            web_plant_budget(),
            start,
            scale,
        ),
        GenMode::Budgeted { budget } => place_budgeted(
            tiles,
            &mut commands,
            &assets,
            &settings,
            &view,
            &needed,
            budget,
            start,
            scale,
        ),
    };

    // Who shows; each shown tile's pools thinned to what can show from its nearest point; the
    // drawn instances counted, and each class's cap distance set (ruling R9-1). Tiles at or
    // beyond the cap distance are not placed.
    // The placement's own time so far: the frame's time box counts placing, not the
    // bookkeeping below.
    let placed_for = start.elapsed();
    #[cfg(test)]
    let cpu_placed_for = thread_cpu_time().saturating_sub(cpu_start);
    let plan = tiles.plan(&settings, camera, scale, &needed, &needed_per_class);
    tiles.apply_display(
        &plan,
        &mut commands,
        &assets,
        &settings,
        (&mut materials, &mut scatter_materials),
        camera,
        scale,
    );
    for key in &plan.placements.cancel {
        tiles.placing.remove(key);
        tiles.stepped_ms.remove(key);
    }
    // New placements, by priority.
    let creating = Instant::now();
    #[cfg(test)]
    let cpu_creating = thread_cpu_time();
    let work_box = tiles.work_box;
    let new_placers_spent = |budget: Duration| match work_box {
        Some(cells) => worked_cells >= cells,
        None => placed_for + creating.elapsed() >= budget,
    };
    let starts = plan.placements.starts(
        |key| {
            settlements
                .as_deref()
                .map_or(Some(None), |s| s.field_for(key.rect(), &view.grid))
        },
        || matches!(mode, GenMode::Budgeted { budget } if new_placers_spent(budget)),
    );
    for (key, reserve) in starts {
        let placing = Placing::start(settings.mode, &view, reserve, key, tiles.tile_ms.is_some());
        tiles.placing.insert(key, placing);
    }
    tiles.place_ms = (placed_for + creating.elapsed()).as_secs_f64() * 1e3;
    #[cfg(test)]
    {
        let cpu = cpu_placed_for + thread_cpu_time().saturating_sub(cpu_creating);
        tiles.place_cpu_ms = cpu.as_secs_f64() * 1e3;
    }
    tiles.evict(&mut commands, &plan.evict);
    tiles.stream_ms = start.elapsed().as_secs_f64() * 1e3;

    // Settled: nothing placing, every wanted tile placed with its street trees, every shown pool
    // settled.
    let settled = plan.placements.settled(|| {
        !tiles.streets_due
            && tiles.pools_settled(|e| {
                pools.get(e).is_ok_and(|p| p.settled())
                    || boulder_pools.get(e).is_ok_and(|p| p.settled())
            })
    });
    tiles.settled = settled;
    if settled && tiles.dirty {
        tiles.dirty = false;
        // The instances drawn (thinning and the caps applied), not those placed.
        let n = tiles.tiles.values().filter(|t| t.shown).count() as u32;
        let instances = tiles.drawn.iter().sum::<usize>() as u32;
        changed.write(PlantsChanged {
            tiles: n,
            instances,
        });
    }
}

/// Steps the time-boxed placers nearest (by priority) first, and installs each as it finishes,
/// until `budget` from `start` is spent. The first piece of work of a frame always runs, so
/// even a tiny budget makes progress; a placer that finishes after the budget is spent is
/// installed first thing next frame. Returns the work done in cells (test hook,
/// [`PlantTiles::work_box`]: an install counts a quarter cell a plant).
#[expect(
    clippy::too_many_arguments,
    reason = "the stream system's state, passed through"
)]
fn place_budgeted(
    tiles: &mut PlantTiles,
    commands: &mut Commands,
    assets: &PlantAssets,
    settings: &PlantSettings,
    view: &PlantView,
    needed: &[NeededTile],
    budget: Duration,
    start: Instant,
    lod_scale: f32,
) -> usize {
    let base = PlantField::new(&view.grid, view.settings);
    let mut worked = false;
    #[cfg(test)]
    let slowdown = tiles.slowdown;
    #[cfg(not(test))]
    let slowdown = 1;
    let work_box = tiles.work_box;
    let mut used = 0usize;
    let window = crate::work::FrameWindow::new(start, budget);
    let spent = |used: usize| match work_box {
        Some(cells) => used >= cells,
        None => window.spent(),
    };
    for t in needed {
        if worked && spent(used) {
            break;
        }
        let Some(Placing::Steps(placer, reserve)) = tiles.placing.get_mut(&t.key) else {
            continue;
        };
        let field = PlantField {
            settlements: reserve.as_deref(),
            ..base
        };
        if !placer.done() {
            worked = true;
            let stepping = tiles.tile_ms.is_some().then(Instant::now);
            loop {
                let done = slowed(slowdown, || placer.step(&field, CELLS_PER_STEP));
                used += CELLS_PER_STEP;
                if done || spent(used) {
                    break;
                }
            }
            if let Some(start) = stepping {
                *tiles.stepped_ms.entry(t.key).or_default() += start.elapsed().as_secs_f64() * 1e3;
            }
        }
        if placer.done()
            && (!worked || !spent(used))
            && let Some(Placing::Steps(placer, _)) = tiles.placing.remove(&t.key)
        {
            worked = true;
            if let Some(times) = &mut tiles.tile_ms {
                let ms = tiles.stepped_ms.remove(&t.key).unwrap_or(0.0);
                times[t.key.class as usize].push(ms as f32);
            }
            let camera = view.camera_local_m;
            let plants = placer.finish();
            used += plants.len() / 4;
            slowed(slowdown, || {
                tiles.install(commands, assets, settings, t.key, plants, camera, lod_scale);
            });
        }
    }
    used
}

/// The calling thread's CPU time so far (test hook): a clock that stops while the thread is
/// preempted, so a test of the time box on a loaded runner counts the placement's own work and
/// not the other tests' (unix: `CLOCK_THREAD_CPUTIME_ID`; elsewhere the wall clock).
#[cfg(test)]
pub(crate) fn thread_cpu_time() -> Duration {
    #[cfg(unix)]
    {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` is a valid, writable timespec for the call to fill.
        let ok = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) } == 0;
        assert!(ok, "the thread CPU clock reads");
        Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32)
    }
    #[cfg(not(unix))]
    {
        static EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        EPOCH.get_or_init(Instant::now).elapsed()
    }
}

/// Runs `work`, then, with a `slowdown` over 1 (a test hook, ruling M-3), spins for
/// `slowdown − 1` times as long again: the work as a slower machine would take it.
#[inline]
fn slowed<T>(slowdown: u32, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = work();
    if slowdown > 1 {
        let until = Instant::now() + start.elapsed() * (slowdown - 1);
        while Instant::now() < until {
            std::hint::spin_loop();
        }
    }
    out
}

/// `[min_y, max_top_y]` across `plants` (or `[0.0, 0.0]` when empty).
pub(super) fn plant_y_bounds(plants: &[Plant]) -> [f32; 2] {
    if plants.is_empty() {
        return [0.0, 0.0];
    }
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for p in plants {
        let y = p.local_m.y as f32;
        lo = lo.min(y);
        hi = hi.max(y + p.height_m);
    }
    [lo, hi]
}

mod plan;
mod pools;

#[cfg(test)]
pub(super) mod tests;

#[cfg(test)]
#[test]
fn tile_at_matches_positive_and_negative_coordinates() {
    let mut tiles = PlantTiles::default();
    let s = class_tile_m(SizeClass::Tree);
    for (ix, iz) in [(0, 0), (-1, 0), (2, -3)] {
        let key = TileKey {
            class: SizeClass::Tree,
            ix,
            iz,
        };
        tiles.put(key, Entity::PLACEHOLDER, &[], true);
    }
    assert_eq!(
        tiles
            .tile_at(SizeClass::Tree, DVec2::new(0.1, 0.1))
            .map(|t| t.key.ix),
        Some(0)
    );
    assert_eq!(
        tiles
            .tile_at(SizeClass::Tree, DVec2::new(-0.1, 0.1))
            .map(|t| t.key.ix),
        Some(-1)
    );
    assert_eq!(
        tiles
            .tile_at(SizeClass::Tree, DVec2::new(2.5 * s, -2.5 * s))
            .map(|t| (t.key.ix, t.key.iz)),
        Some((2, -3))
    );
    assert!(
        tiles
            .tile_at(SizeClass::Tree, DVec2::new(-5.0 * s, 0.0))
            .is_none()
    );
}
