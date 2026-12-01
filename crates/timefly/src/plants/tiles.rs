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
//!   [`WEB_PLANT_BUDGET_MS`] is spent. A plant is a pure function of its cell, so the order and
//!   the timing never change what grows.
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
use std::sync::Arc;
use std::time::Duration;

use bevy::math::{DVec2, DVec3};
use bevy::platform::time::Instant;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::Task;
use timefly_core::terrain::{LodSettings, nearby_height_bound_m};
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};
use timefly_core::vegetation::lattice::TileRect;
use timefly_core::vegetation::place::boulders::boulder_reach_m;
use timefly_core::vegetation::place::{Plant, PlantField, TilePlacer, class_tile_m};
use timefly_core::worldgen::generate::RegionGrid;

use crate::boulders::{
    boulder_meshes, boulder_meshes_fine, field_boulder_material, scene_scatter_water,
};
use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::plants::material::{PlantMaterial, PlantSurface, plant_material, plant_tag};
use crate::plants::meshes::{PLANT_VARIANTS, PlantLod, plant_lods, plant_meshes};
use crate::plants::thinning::{
    NO_CAP_M, class_end_m, drawn_reach_m, far_look, thin_look, thin_start_m,
};
pub use crate::plants::tier::{
    PLANT_FADE_SHARE, PlantTier, canopy_floor_range, full_mesh_range_m, plant_range,
};
use crate::region::{GenMode, RegionSnapshotChanged};
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scatter::{
    ScatterAnchor, ScatterInstance, ScatterKind, ScatterMaterial, ScatterPool, ScatterRange,
    ScatterSet, ScatterWater, update_scatter_pools,
};
use crate::terrain::material::palette_image;
use crate::terrain::view::RegionCamera;
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// The web's plant placement budget per frame (ms; plan R8).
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
/// Plant pools grow this many slots at a time (a tile holds tens to a few thousand plants).
pub const PLANT_POOL_CHUNK: usize = 64;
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
}

impl Default for PlantSettings {
    fn default() -> Self {
        let tier = PlantTier::current();
        PlantSettings {
            tier,
            mode: if cfg!(target_arch = "wasm32") {
                GenMode::Budgeted {
                    budget: web_plant_budget(),
                }
            } else {
                GenMode::Parallel
            },
            caps: tier.caps(),
        }
    }
}

/// [`WEB_PLANT_BUDGET_MS`] as a duration.
pub fn web_plant_budget() -> Duration {
    Duration::from_secs_f64(WEB_PLANT_BUDGET_MS / 1000.0)
}

/// What the plants are placed for: the region grid and its LOD lattice, and the camera
/// (region-local metres, and its heading along the ground, a unit `(x, z)`). Written from the
/// terrain scene and the region camera each frame (`sync_plant_view`); no view, no plants.
#[derive(Resource, Clone, Debug)]
pub struct PlantView {
    pub grid: Arc<RegionGrid>,
    pub settings: LodSettings,
    pub camera_local_m: DVec3,
    pub heading: DVec2,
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
}

/// Every plant kind's meshes and the two plant materials, built once at startup, and the field
/// boulders' meshes and material.
#[derive(Resource, Debug)]
pub struct PlantAssets {
    meshes: HashMap<PoolKey, VariantHandles>,
    /// One material per class and surface: each class has its own thinning, cap and far colour
    /// (`PlantLook::thin`, `PlantLook::far`; ruling R9-1).
    materials: HashMap<(SizeClass, PlantSurface), Handle<PlantMaterial>>,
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

    /// The material of a class's surface.
    pub fn material(&self, class: SizeClass, surface: PlantSurface) -> &Handle<PlantMaterial> {
        &self.materials[&(class, surface)]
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
fn load_plant_assets(
    mut commands: Commands,
    settings: Res<PlantSettings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<PlantMaterial>>,
    mut scatter_materials: ResMut<Assets<ScatterMaterial>>,
    mut buffers: Option<ResMut<Assets<bevy::render::storage::ShaderBuffer>>>,
) {
    let start = Instant::now();
    let palette = images.add(palette_image());
    let mut handles = HashMap::new();
    for kind in PlantKind::ALL {
        for &lod in plant_lods(kind) {
            let variants = plant_meshes(kind, lod);
            for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                let parts: Vec<Option<Handle<Mesh>>> = variants
                    .iter()
                    .map(|v| {
                        match surface {
                            PlantSurface::Solid => v.opaque.clone(),
                            PlantSurface::Foliage => v.foliage.clone(),
                        }
                        .map(|m| meshes.add(m))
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
                    },
                );
            }
        }
    }
    let mut by_class = HashMap::new();
    for class in PLANT_MATERIAL_CLASSES {
        for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
            let mut m = plant_material(&palette, surface);
            m.extension.look.thin = thin_look(thin_start_m(settings.tier, class), NO_CAP_M);
            m.extension.look.far = far_look(settings.tier, class);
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
    commands.insert_resource(PlantAssets {
        meshes: handles,
        materials: by_class,
        boulder_meshes,
        boulder_material,
        boulder_stand_in: stand_in.clone(),
        boulder_bound: stand_in,
    });
}

/// A tile being placed.
enum Placing {
    /// Natively, an async task (the web steps instead).
    #[cfg(not(target_arch = "wasm32"))]
    Task(Task<(Vec<Plant>, f32)>),
    Steps(Box<TilePlacer>),
}

/// A placed tile.
#[derive(Debug)]
pub struct PlacedTile {
    pub key: TileKey,
    pub plants: Arc<[Plant]>,
    /// The tile's entity (its pools are its children).
    pub entity: Entity,
    pub pools: Vec<PlacedPool>,
    /// Every plant's reach ([`drawn_reach_m`]), region-local `(x, z)` and seed, farthest reach
    /// first: the plants that can show from a distance are a prefix.
    pub reach: Vec<(f32, DVec2, u32)>,
    /// Where the camera was (region-local, m) and the class's cap distance when the pools' sets
    /// were last refreshed.
    pub refreshed_at: DVec3,
    pub refreshed_cap_m: f32,
    /// The frame it was last needed in.
    pub last_needed: u64,
    pub shown: bool,
    /// Its distance and priority when last needed.
    pub distance_m: f64,
    pub priority_m: f64,
    /// The order it was placed in (0 first, since the last clear).
    pub order: u64,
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
    pub entity: Entity,
    pub instances: Arc<[ScatterInstance]>,
    pub reach: Vec<f32>,
    /// `[near, far]` (m): Bevy's visibility range of the pool's LOD, margins included.
    pub lod_m: [f32; 2],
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

impl PlacedPool {
    fn new(
        key: PoolKey,
        material: TypeId,
        instances: Arc<[ScatterInstance]>,
        reach: Vec<f32>,
        lod_m: [f32; 2],
    ) -> Self {
        let n = instances.len();
        PlacedPool {
            key,
            material,
            entity: Entity::PLACEHOLDER,
            instances,
            reach,
            lod_m,
            set: Arc::from([]),
            slots: Vec::new(),
            slot_of: vec![NO_SLOT; n],
        }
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
            && d3 < hi + SET_SLACK_M
            && d3 > lo - SET_SLACK_M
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

/// The streamed plant tiles (module docs).
#[derive(Resource)]
pub struct PlantTiles {
    grid: Option<Arc<RegionGrid>>,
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
    awaiting: Option<timefly_core::worldgen::generate::RegionSpec>,
    dirty: bool,
    settled: bool,
    place_ms: f64,
    stream_ms: f64,
    /// Each class's tiles' placement times since the last clear (ms, by `SizeClass as usize`):
    /// natively a worker task's own time, time-boxed the sum of a placer's steps.
    tile_ms: Option<[Vec<f32>; 4]>,
    /// The time-boxed placers' steps so far (ms).
    stepped_ms: HashMap<TileKey, f64>,
    /// Test hook (ruling M-3): the time-boxed placement's work (each step and install) runs
    /// this many times as long, as on a slower runner ([`slowed`]). 1 outside tests.
    #[cfg(test)]
    pub(crate) slowdown: u32,
    /// Test hook: the time box counts work, not time: this many cells a frame (an install a
    /// quarter cell a plant), the same on any runner, for tests of what a slow placement shows.
    #[cfg(test)]
    pub(crate) work_box: Option<usize>,
}

impl Default for PlantTiles {
    fn default() -> Self {
        PlantTiles {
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
            place_ms: 0.0,
            stream_ms: 0.0,
            tile_ms: Default::default(),
            stepped_ms: HashMap::new(),
            #[cfg(test)]
            slowdown: 1,
            #[cfg(test)]
            work_box: None,
        }
    }
}

impl PlantTiles {
    /// The placed tiles, in no order.
    pub fn placed(&self) -> impl Iterator<Item = &PlacedTile> {
        self.tiles.values()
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
        .add_domain_event::<PlantsChanged>()
        .add_systems(Startup, load_plant_assets)
        .add_systems(Update, bind_boulder_water.after(TerrainSceneSystems))
        .add_systems(
            PostUpdate,
            stream_plant_tiles
                .in_set(PlantTileSystems)
                .before(RenderOriginSystems)
                .before(update_scatter_pools::<PlantMaterial>)
                .before(update_scatter_pools::<ScatterMaterial>),
        );
}

/// The tile streaming's set (in `PostUpdate`, before the anchors are placed and the plant pools
/// step): [`sync_plant_view`] runs before it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlantTileSystems;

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
) {
    let changed_to = snapshots.read().last().map(|m| m.spec);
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
    // A snapshot change: until the scene shows the new grid, nothing of the old era is placed
    // again (the message may come before the scene swaps its grid).
    if let Some(spec) = changed_to
        && tiles.grid.as_ref().is_none_or(|g| g.spec != spec)
    {
        info!(
            tiles = tiles.tiles.len(),
            "plant tiles cleared: a snapshot change"
        );
        tiles.clear(&mut commands);
        tiles.awaiting = (view.grid.spec != spec).then_some(spec);
    }
    if tiles.awaiting.is_some_and(|spec| view.grid.spec != spec) {
        return;
    }
    tiles.awaiting = None;
    let same = tiles
        .grid
        .as_ref()
        .is_some_and(|g| Arc::ptr_eq(g, &view.grid));
    if !same {
        if tiles.grid.is_some() {
            info!(
                tiles = tiles.tiles.len(),
                "plant tiles cleared: a new region grid"
            );
        }
        tiles.clear(&mut commands);
        tiles.grid = Some(view.grid.clone());
    }
    tiles.frame += 1;
    let start = Instant::now();

    // What the camera needs, every class in one priority order: the soonest reached first.
    let camera = view.camera_local_m;
    tiles.track_camera(camera, time.delta_secs_f64());
    // Real time: the virtual clock clamps a long frame and stops while paused, but the camera
    // moves in real time.
    let lead = tiles.velocity * PLACEMENT_LEAD_S;
    let mut needed: Vec<NeededTile> = Vec::new();
    let mut needed_per_class = [0usize; 4];
    for class in STREAMED_CLASSES {
        let range = f64::from(settings.tier.range_m(class));
        let n = needed_on_terrain(&view.grid, class, range, camera, view.heading, lead);
        needed_per_class[class as usize] = n.len();
        needed.extend(n);
    }
    needed.sort_by(|a, b| {
        a.priority_m
            .total_cmp(&b.priority_m)
            .then(a.distance_m.total_cmp(&b.distance_m))
    });
    let frame = tiles.frame;
    for t in &needed {
        if let Some(p) = tiles.tiles.get_mut(&t.key) {
            p.last_needed = frame;
            p.distance_m = t.distance_m;
            p.priority_m = t.priority_m;
        }
    }

    // Finished placements become tiles: natively as their tasks finish; time-boxed, stepped and
    // installed nearest first within the frame's budget.
    let worked_cells = match settings.mode {
        #[cfg(not(target_arch = "wasm32"))]
        GenMode::Parallel => {
            let mut finished: Vec<(TileKey, Vec<Plant>)> = Vec::new();
            let tiles_ms = &mut tiles.tile_ms;
            tiles.placing.retain(|&key, placing| match placing {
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
                Placing::Steps(_) => true,
            });
            for (key, plants) in finished {
                tiles.install(&mut commands, &assets, &settings, key, plants, camera);
            }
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
        ),
    };

    // Who shows; each shown tile's pools thinned to what can show from its nearest point; the
    // drawn instances counted, and each class's cap distance set (ruling R9-1). Tiles at or
    // beyond the cap distance are not placed.
    // The placement's own time so far: the frame's time box counts placing, not the
    // bookkeeping below.
    let placed_for = start.elapsed();
    tiles.show_needed(&mut commands);
    tiles.thin_and_cap(
        &mut commands,
        &assets,
        &settings,
        (&mut materials, &mut scatter_materials),
        camera,
    );
    let cap_m = tiles.cap_m;
    let within = |t: &NeededTile| t.near_m < f64::from(cap_m[t.key.class as usize]);
    let wanted: HashMap<TileKey, NeededTile> = needed
        .iter()
        .filter(|t| within(t))
        .map(|t| (t.key, *t))
        .collect();
    // Placements no longer wanted are dropped (a task is cancelled with it).
    tiles.placing.retain(|k, _| wanted.contains_key(k));
    let placing = &tiles.placing;
    tiles.stepped_ms.retain(|k, _| placing.contains_key(k));
    // New placements, by priority.
    let creating = Instant::now();
    #[cfg(test)]
    let work_box = tiles.work_box;
    #[cfg(not(test))]
    let work_box = None::<usize>;
    let new_placers_spent = |budget: Duration| match work_box {
        Some(cells) => worked_cells >= cells,
        None => placed_for + creating.elapsed() >= budget,
    };
    for t in needed.iter().filter(|t| within(t)) {
        if tiles.placing.len() >= MAX_TILES_IN_FLIGHT {
            break;
        }
        if tiles.tiles.contains_key(&t.key) || tiles.placing.contains_key(&t.key) {
            continue;
        }
        let placing = match settings.mode {
            #[cfg(not(target_arch = "wasm32"))]
            GenMode::Parallel => {
                let (grid, lod, key) = (view.grid.clone(), view.settings, t.key);
                let measure = tiles.tile_ms.is_some();
                Placing::Task(bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                    let start = measure.then(Instant::now);
                    let field = PlantField::new(&grid, lod);
                    let plants =
                        timefly_core::vegetation::place::place_tile(&field, key.class, key.rect());
                    (
                        plants,
                        start.map_or(0.0, |s| s.elapsed().as_secs_f32() * 1e3),
                    )
                }))
            }
            // Time-boxed: a new placer (its tile's boundary projected) only within the budget,
            // or when none is in flight.
            GenMode::Budgeted { budget }
                if !tiles.placing.is_empty() && new_placers_spent(budget) =>
            {
                break;
            }
            _ => {
                let field = PlantField::new(&view.grid, view.settings);
                Placing::Steps(Box::new(TilePlacer::new(&field, t.key.class, t.key.rect())))
            }
        };
        tiles.placing.insert(t.key, placing);
    }
    tiles.place_ms = (placed_for + creating.elapsed()).as_secs_f64() * 1e3;
    tiles.evict(&mut commands, &needed_per_class);
    tiles.stream_ms = start.elapsed().as_secs_f64() * 1e3;

    // Settled: nothing placing, every wanted tile placed, every shown pool settled.
    let settled = tiles.placing.is_empty()
        && wanted.keys().all(|k| tiles.tiles.contains_key(k))
        && tiles.tiles.values().filter(|t| t.shown).all(|t| {
            t.pools.iter().all(|p| {
                pools.get(p.entity).is_ok_and(|p| p.settled())
                    || boulder_pools.get(p.entity).is_ok_and(|p| p.settled())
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
) -> usize {
    let field = PlantField::new(&view.grid, view.settings);
    let mut worked = false;
    #[cfg(test)]
    let (slowdown, work_box) = (tiles.slowdown, tiles.work_box);
    #[cfg(not(test))]
    let (slowdown, work_box) = (1, None::<usize>);
    let mut used = 0usize;
    let spent = |used: usize| match work_box {
        Some(cells) => used >= cells,
        None => start.elapsed() >= budget,
    };
    for t in needed {
        if worked && spent(used) {
            break;
        }
        let Some(Placing::Steps(placer)) = tiles.placing.get_mut(&t.key) else {
            continue;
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
            && let Some(Placing::Steps(placer)) = tiles.placing.remove(&t.key)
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
                tiles.install(commands, assets, settings, t.key, plants, camera);
            });
        }
    }
    used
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

impl PlantTiles {
    /// Despawns every tile and pool and cancels every placement.
    fn clear(&mut self, commands: &mut Commands) {
        for t in self.tiles.drain().map(|(_, t)| t) {
            commands.entity(t.entity).despawn();
        }
        if let Some(root) = self.free_root.take() {
            commands.entity(root).despawn();
        }
        self.free.clear();
        self.placing.clear();
        self.stepped_ms.clear();
        if let Some(times) = &mut self.tile_ms {
            *times = Default::default();
        }
        self.grid = None;
        self.placed_count = 0;
        self.cap_warned = [false; 4];
        self.cap_m = [f32::NAN; 4];
        self.drawn = [0; 4];
        self.last_camera = None;
        self.velocity = DVec2::ZERO;
        self.dirty = true;
        self.settled = false;
    }

    /// The camera's smoothed horizontal velocity (m/s), as the placement lead reads it.
    pub fn velocity(&self) -> DVec2 {
        self.velocity
    }

    /// Follows the camera to `camera` after `dt_s` seconds: its horizontal velocity, smoothed
    /// over [`VELOCITY_SMOOTHING_S`], from rest again after a jump ([`JUMP_M`]).
    fn track_camera(&mut self, camera: DVec3, dt_s: f64) {
        if let Some(last) = self.last_camera
            && dt_s > 0.0
        {
            let moved = DVec2::new(camera.x - last.x, camera.z - last.z);
            if moved.length() > JUMP_M || !moved.is_finite() {
                self.velocity = DVec2::ZERO;
            } else {
                let k = 1.0 - (-dt_s / VELOCITY_SMOOTHING_S).exp();
                self.velocity += (moved / dt_s - self.velocity) * k;
            }
        }
        self.last_camera = Some(camera);
    }

    /// The hidden entity free pools wait under.
    fn free_root(&mut self, commands: &mut Commands) -> Entity {
        *self.free_root.get_or_insert_with(|| {
            commands
                .spawn((
                    Name::new("Free plant pools"),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                ))
                .id()
        })
    }

    /// A placed tile's entity and pools: one per (kind, LOD, material) its plants need.
    fn install(
        &mut self,
        commands: &mut Commands,
        assets: &PlantAssets,
        settings: &PlantSettings,
        key: TileKey,
        plants: Vec<Plant>,
        camera: DVec3,
    ) {
        let rect = key.rect();
        let key_class = key.class;
        let anchor = DVec3::new(rect.min_m[0], 0.0, rect.min_m[1]);
        let start = thin_start_m(settings.tier, key.class);
        let cap_m = match self.cap_m[key.class as usize] {
            c if c.is_nan() => NO_CAP_M,
            c => c,
        };
        let near_m = {
            let nearest = DVec2::new(
                camera.x.clamp(rect.min_m[0], rect.min_m[0] + rect.size_m),
                camera.z.clamp(rect.min_m[1], rect.min_m[1] + rect.size_m),
            );
            nearest.distance(DVec2::new(camera.x, camera.z)) as f32
        };
        let entity = commands
            .spawn((
                Name::new("Plant tile"),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        // Every plant's reach, farthest first: thinning drops them from the end.
        let reach_of = |p: &Plant| plant_reach_m(key.class, p, start);
        let mut reach: Vec<(f32, DVec2, u32)> = plants
            .iter()
            .map(|p| {
                let at = DVec2::new(p.local_m.x, p.local_m.z);
                (reach_of(p), at, p.seed)
            })
            .collect();
        reach.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        let mut by_kind: BTreeMap<u8, Vec<&Plant>> = BTreeMap::new();
        for p in &plants {
            by_kind.entry(p.kind as u8).or_default().push(p);
        }
        let mut pools = Vec::new();
        for (kind, group) in &by_kind {
            let kind = PlantKind::ALL[usize::from(*kind)];
            let mut drawn: Vec<(f32, ScatterInstance)> = group
                .iter()
                .map(|p| {
                    let i = ScatterInstance {
                        translation: (p.local_m - anchor).as_vec3(),
                        scale: p.height_m,
                        yaw: p.yaw,
                        tag: plant_tag(p.biome, p.era, p.seed),
                    };
                    (reach_of(p), i)
                })
                .collect();
            drawn.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.tag.cmp(&b.1.tag)));
            let site = PoolSite {
                tile: entity,
                anchor,
                camera: (camera - anchor).as_vec3(),
                cap_m,
                near_m,
            };
            if kind == PlantKind::Boulder {
                for lod in [PlantLod::Full, PlantLod::Low] {
                    let key = PoolKey {
                        kind,
                        lod,
                        surface: PlantSurface::Solid,
                    };
                    let range = plant_range(settings.tier, key_class, lod);
                    let meshes = assets.boulder_meshes(lod).to_vec();
                    let material = assets.boulder_material.clone();
                    pools.push(self.spawn_or_reuse_pool(
                        commands,
                        &site,
                        key,
                        drawn.clone(),
                        range,
                        move || ScatterPool::new(meshes, material, range),
                    ));
                }
                continue;
            }
            for &lod in plant_lods(kind) {
                for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                    let pool_key = PoolKey { kind, lod, surface };
                    let Some(v) = assets.meshes.get(&pool_key) else {
                        continue;
                    };
                    let shown: Vec<(f32, ScatterInstance)> = drawn
                        .iter()
                        .filter(|(_, i)| v.present[i.shape(PLANT_VARIANTS)])
                        .copied()
                        .collect();
                    if shown.is_empty() {
                        continue;
                    }
                    let range = plant_range(settings.tier, key_class, lod);
                    let meshes = v.handles.clone();
                    let material = assets.material(key_class, surface).clone();
                    pools.push(self.spawn_or_reuse_pool(
                        commands,
                        &site,
                        pool_key,
                        shown,
                        range,
                        move || ScatterPool::new(meshes, material, range),
                    ));
                }
            }
        }
        let order = self.placed_count;
        self.placed_count += 1;
        self.tiles.insert(
            key,
            PlacedTile {
                key,
                plants: plants.into(),
                entity,
                pools,
                reach,
                refreshed_at: camera,
                refreshed_cap_m: cap_m,
                last_needed: self.frame,
                shown: false,
                distance_m: f64::MAX,
                priority_m: f64::MAX,
                order,
            },
        );
        self.dirty = true;
    }

    /// One pool of a placed tile (the plants' and the boulders' alike): its instances `drawn`
    /// (reach and instance, in thinning order) and the dithered `range` of its LOD, its set
    /// refreshed for `site`'s camera, drawn by an evicted pool of the same key and material
    /// type from the free list, or else by a new one from `new_pool` (grown
    /// [`PLANT_POOL_CHUNK`] slots at a time, sparse updates), under the tile at its anchor.
    fn spawn_or_reuse_pool<M: Material>(
        &mut self,
        commands: &mut Commands,
        site: &PoolSite,
        key: PoolKey,
        drawn: Vec<(f32, ScatterInstance)>,
        range: ScatterRange,
        new_pool: impl FnOnce() -> ScatterPool<M>,
    ) -> PlacedPool {
        let (reach, instances): (Vec<f32>, Vec<ScatterInstance>) = drawn.into_iter().unzip();
        let bevy_range = range.visibility_range();
        let material = TypeId::of::<M>();
        let mut placed = PlacedPool::new(
            key,
            material,
            instances.into(),
            reach,
            [bevy_range.start_margin.start, bevy_range.end_margin.end],
        );
        placed.refresh(site.camera, site.cap_m, site.near_m);
        let set = ScatterSet {
            kind: pool_scatter_kind(&key),
            instances: placed.set.clone(),
        };
        let at = ScatterAnchor {
            local_m: site.anchor,
        };
        placed.entity = match self.free.get_mut(&(key, material)).and_then(Vec::pop) {
            Some(e) => {
                commands.entity(e).insert((set, at, ChildOf(site.tile)));
                e
            }
            None => commands
                .spawn((
                    Name::new(if key.kind == PlantKind::Boulder {
                        "Boulder pool"
                    } else {
                        "Plant pool"
                    }),
                    set,
                    at,
                    new_pool()
                        .with_chunk(PLANT_POOL_CHUNK)
                        .with_sparse_updates(),
                    ChildOf(site.tile),
                ))
                .id(),
        };
        placed
    }

    /// Shows the tiles needed this frame and hides the rest (cached, or no longer needed).
    fn show_needed(&mut self, commands: &mut Commands) {
        for t in self.tiles.values_mut() {
            let show = t.last_needed == self.frame;
            if show != t.shown {
                t.shown = show;
                self.dirty = true;
                commands.entity(t.entity).insert(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }

    /// Distance thinning and the cap (ruling R9-1). Each shown tile's pools hold the prefix of
    /// their instances that can show from the tile's nearest point ([`PlacedPool::wanted`]).
    /// Each class's drawn instances (fade above 0 at their distance from `camera`, within the
    /// class's end) are counted; where they outnumber the cap, the cap distance is the
    /// cap-plus-first nearest one's, so no more than the cap are nearer, and the class's
    /// materials fade instances out inside it. The materials' value shrinks at once and grows
    /// only by more than 2 m, so a moving camera rarely rewrites them.
    fn thin_and_cap(
        &mut self,
        commands: &mut Commands,
        assets: &PlantAssets,
        settings: &PlantSettings,
        (materials, scatter_materials): (&mut Assets<PlantMaterial>, &mut Assets<ScatterMaterial>),
        camera3: DVec3,
    ) {
        let camera = DVec2::new(camera3.x, camera3.z);
        let mut distances: [Vec<f32>; 4] = Default::default();
        for t in self.tiles.values_mut().filter(|t| t.shown) {
            let c = t.key.class as usize;
            let r = t.key.rect();
            let nearest = DVec2::new(
                camera.x.clamp(r.min_m[0], r.min_m[0] + r.size_m),
                camera.y.clamp(r.min_m[1], r.min_m[1] + r.size_m),
            );
            let near = nearest.distance(camera) as f32;
            let end = class_end_m(settings.tier, t.key.class);
            for &(reach, at, _) in t.reach.iter().take_while(|r| r.0 > near) {
                let d = at.distance(camera) as f32;
                if d < reach.min(end) {
                    distances[c].push(d);
                }
            }
        }
        for class in STREAMED_CLASSES {
            let c = class as usize;
            let cap = settings.caps[c];
            let d = &mut distances[c];
            let desired = if d.len() > cap {
                *d.select_nth_unstable_by(cap, f32::total_cmp).1
            } else {
                NO_CAP_M
            };
            let current = self.cap_m[c];
            let next = if current.is_nan() || desired < current || desired > current + 2.0 {
                desired
            } else {
                current
            };
            if next.to_bits() != current.to_bits() {
                self.cap_m[c] = next;
                if class == SizeClass::Boulder {
                    if let Some(mut m) = scatter_materials.get_mut(&assets.boulder_material) {
                        m.extension.look.field.y = next;
                    }
                } else {
                    for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                        if let Some(mut m) = materials.get_mut(assets.material(class, surface)) {
                            m.extension.look.thin.z = next;
                        }
                    }
                }
            }
            if desired < NO_CAP_M && !self.cap_warned[c] {
                self.cap_warned[c] = true;
                self.cap_warnings += 1;
                warn!(
                    ?class,
                    cap,
                    from_m = format!("{desired:.0}"),
                    "plant cap reached; the farthest instances fade out"
                );
            }
            self.drawn[c] = d.iter().filter(|&&x| x < self.cap_m[c]).count();
        }
        // The sets, under the cap now in the materials: refreshed where the cap distance has
        // changed or the camera has moved past the deadline since the tile's last refresh, then
        // the farthest moved past [`REFRESH_M`] while the frame's work lasts.
        let mut due: Vec<(TileKey, f64, bool)> = self
            .tiles
            .values()
            .filter(|t| t.shown)
            .filter_map(|t| {
                let moved = t.refreshed_at.distance(camera3);
                let cap = self.cap_m[t.key.class as usize];
                let forced =
                    moved > REFRESH_DEADLINE_M || (cap - t.refreshed_cap_m).abs() > CAP_REFRESH_M;
                (forced || moved > REFRESH_M).then_some((t.key, moved, forced))
            })
            .collect();
        due.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.total_cmp(&a.1)));
        let mut work = 0usize;
        for (key, _, forced) in due {
            if !forced && work >= REFRESH_WORK {
                break;
            }
            let Some(t) = self.tiles.get_mut(&key) else {
                continue;
            };
            let cap = self.cap_m[t.key.class as usize];
            let r = t.key.rect();
            let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
            let nearest = DVec2::new(
                camera.x.clamp(r.min_m[0], r.min_m[0] + r.size_m),
                camera.y.clamp(r.min_m[1], r.min_m[1] + r.size_m),
            );
            let near = nearest.distance(camera) as f32;
            let at = (camera3 - anchor).as_vec3();
            for pool in &mut t.pools {
                work += pool.reach.partition_point(|&r| r + SET_SLACK_M > near);
                if pool.refresh(at, cap, near) {
                    commands.entity(pool.entity).insert(ScatterSet {
                        kind: pool_scatter_kind(&pool.key),
                        instances: pool.set.clone(),
                    });
                }
            }
            t.refreshed_at = camera3;
            t.refreshed_cap_m = cap;
        }
    }

    /// Keeps each class's placed tiles within [`CACHE_FACTOR`] × its needed set: the tiles least
    /// recently needed go first (the farthest of them first), their pools to the free list.
    fn evict(&mut self, commands: &mut Commands, needed_per_class: &[usize; 4]) {
        let mut by_class: [Vec<TileKey>; 4] = Default::default();
        for t in self.tiles.values() {
            by_class[t.key.class as usize].push(t.key);
        }
        for (c, keys) in by_class.iter_mut().enumerate() {
            let keep = CACHE_FACTOR * needed_per_class[c];
            if keys.len() <= keep {
                continue;
            }
            keys.sort_by(|a, b| {
                let (ta, tb) = (&self.tiles[a], &self.tiles[b]);
                ta.last_needed
                    .cmp(&tb.last_needed)
                    .then(tb.distance_m.total_cmp(&ta.distance_m))
            });
            let excess = keys.len() - keep;
            for k in keys.iter().take(excess) {
                let Some(t) = self.tiles.remove(k) else {
                    continue;
                };
                let root = self.free_root(commands);
                for pool in t.pools {
                    commands.entity(pool.entity).insert(ChildOf(root));
                    self.free
                        .entry((pool.key, pool.material))
                        .or_default()
                        .push(pool.entity);
                }
                commands.entity(t.entity).despawn();
                self.dirty = true;
            }
        }
    }
}

#[cfg(test)]
mod tests;
