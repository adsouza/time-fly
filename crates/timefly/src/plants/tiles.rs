//! Streaming plant tiles around the fly (M4 design §5.4, plan Task 9): the shell over
//! [`timefly_core::vegetation::place`].
//!
//! - **What is needed.** Each frame [`stream_plant_tiles`] lists, per size class, the tiles
//!   ([`needed_tiles`]) within the class's range ([`PlantTier::range_m`]) of the camera plus one
//!   tile, nearest first, tiles ahead of the heading counted [`AHEAD_PRIORITY`] times nearer.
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
//!   [`ScatterPool<PlantMaterial>`] per (kind, LOD, material) present in it ([`PoolKey`]),
//!   anchored at the tile's corner ([`ScatterAnchor`]), so a recentre of the render origin moves
//!   the pools and rewrites no slot. A kind's opaque (wood) and foliage pools hold the same three
//!   variants' meshes in the same order, so an instance's shape (its seed's high bits) picks the
//!   same variant in both; where a variant has no mesh of a material, its instances are left out
//!   of that material's pool (the slot in its mesh list holds another variant's mesh, never
//!   drawn). Pools come from a free list and grow [`PLANT_POOL_CHUNK`] slots at a time.
//! - **Ranges.** Each pool's range is dithered ([`plant_range`]): trees and shrubs draw their
//!   full meshes out to the class's full-mesh range and their low LOD (cards) from there to the
//!   class's range, sharing one crossfade band; ground plants one LOD out to their range.
//! - **Caps** ([`PlantTier::cap`]): per class, the nearest tiles show until the next would take
//!   the class over its cap; it and every farther tile are hidden, with one warning per region,
//!   and tiles past that distance are not placed until the camera comes nearer.
//! - **Cache.** Placed tiles stay in an LRU of [`CACHE_FACTOR`] × the class's needed set; tiles no
//!   longer needed are hidden until evicted, their pools returned to the free list.
//! - **Clearing.** A new grid (`Arc::ptr_eq` fails: a snapshot change or a hop), a
//!   [`RegionSnapshotChanged`] or no region (no [`PlantView`]) clears every tile, cancels every
//!   placement and despawns every pool, so no plant of the old region or era survives.
//! - **Reporting.** [`PlantsChanged`] once each time the tiles settle after a change: every
//!   needed tile within its cap placed and every shown pool settled (for the benches).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Duration;

use bevy::math::{DVec2, DVec3};
use bevy::platform::time::Instant;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::Task;
use timefly_core::terrain::{LodSettings, blended_height_m};
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};
use timefly_core::vegetation::lattice::TileRect;
use timefly_core::vegetation::place::{Plant, PlantField, TilePlacer, class_tile_m};
use timefly_core::worldgen::generate::RegionGrid;

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::plants::material::{PlantMaterial, PlantSurface, plant_material, plant_tag};
use crate::plants::meshes::{PLANT_VARIANTS, PlantLod, plant_lods, plant_meshes};
use crate::region::{GenMode, RegionSnapshotChanged};
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scatter::{
    ScatterAnchor, ScatterInstance, ScatterKind, ScatterPool, ScatterRange, ScatterSet,
    update_scatter_pools,
};
use crate::terrain::TerrainScene;
use crate::terrain::material::palette_image;
use crate::terrain::view::RegionCamera;

/// The web's plant placement budget per frame (ms; plan R8).
pub const WEB_PLANT_BUDGET_MS: f64 = 1.5;
/// At most this many tiles are being placed at once.
pub const MAX_TILES_IN_FLIGHT: usize = 8;
/// Tiles ahead of the camera's heading count this many times nearer.
pub const AHEAD_PRIORITY: f64 = 1.5;
/// Plant pools grow this many slots at a time (a tile holds tens to a few thousand plants).
pub const PLANT_POOL_CHUNK: usize = 64;
/// Placed tiles kept per class: this many times the class's needed set.
pub const CACHE_FACTOR: usize = 2;
/// The classes streamed here (boulders are Task 10's).
pub const STREAMED_CLASSES: [SizeClass; 3] = [SizeClass::Tree, SizeClass::Shrub, SizeClass::Ground];
/// Cells a time-boxed placer decides between looks at the clock.
const CELLS_PER_STEP: usize = 4;

/// The plant tier, chosen at build time: the web draws fewer and nearer plants (design §8 A4).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlantTier {
    Native,
    Web,
}

impl PlantTier {
    /// This build's tier.
    pub const fn current() -> PlantTier {
        if cfg!(target_arch = "wasm32") {
            PlantTier::Web
        } else {
            PlantTier::Native
        }
    }

    /// How far from the camera a class draws (m; plan Global Constraints).
    pub fn range_m(self, class: SizeClass) -> f32 {
        let web = self == PlantTier::Web;
        match class {
            SizeClass::Tree if web => 700.0,
            SizeClass::Tree => 1_200.0,
            SizeClass::Shrub if web => 150.0,
            SizeClass::Shrub => 250.0,
            SizeClass::Ground if web => 20.0,
            SizeClass::Ground => 35.0,
            SizeClass::Boulder if web => 250.0,
            SizeClass::Boulder => 400.0,
        }
    }

    /// The most instances a class shows (plan Global Constraints).
    pub fn cap(self, class: SizeClass) -> usize {
        let web = self == PlantTier::Web;
        match class {
            SizeClass::Tree | SizeClass::Shrub if web => 6_000,
            SizeClass::Tree | SizeClass::Shrub => 12_000,
            SizeClass::Ground if web => 12_000,
            SizeClass::Ground => 30_000,
            SizeClass::Boulder if web => 3_000,
            SizeClass::Boulder => 6_000,
        }
    }

    /// Every class's cap, by `SizeClass as usize`.
    pub fn caps(self) -> [usize; 4] {
        SizeClass::ALL.map(|c| self.cap(c))
    }
}

/// How far a class's full meshes draw (m) before its low LOD takes over; `None` for the ground
/// plants' single LOD.
pub fn full_mesh_range_m(class: SizeClass) -> Option<f32> {
    match class {
        SizeClass::Tree => Some(150.0),
        SizeClass::Shrub => Some(60.0),
        SizeClass::Ground => None,
        SizeClass::Boulder => Some(80.0),
    }
}

/// A pool's crossfade margins are this share of the class's full-mesh range (its range for a
/// one-LOD class), at both ends of a LOD's range, so adjacent LODs share one band.
pub const PLANT_FADE_SHARE: f32 = 0.2;

/// The dithered range a class's `lod` draws over in `tier`: the full mesh from the camera to the
/// full-mesh range, the low LOD from there to the class's range, sharing one crossfade band;
/// a one-LOD class from the camera to its range.
pub fn plant_range(tier: PlantTier, class: SizeClass, lod: PlantLod) -> ScatterRange {
    let end = tier.range_m(class);
    match (full_mesh_range_m(class), lod) {
        (None, _) => ScatterRange::Dithered {
            start_m: 0.0,
            end_m: end,
            margin_m: PLANT_FADE_SHARE * end,
        },
        (Some(full), PlantLod::Full) => ScatterRange::Dithered {
            start_m: 0.0,
            end_m: full,
            margin_m: PLANT_FADE_SHARE * full,
        },
        (Some(full), PlantLod::Low) => ScatterRange::Dithered {
            start_m: full,
            end_m: end,
            margin_m: PLANT_FADE_SHARE * full,
        },
    }
}

/// How far from the camera the terrain's canopy floor darkens, and the band it fades out over
/// (m): the shrubs' low LOD's end and crossfade band in `tier` (ruling R5-6), so the shade under
/// the trees ends where the understorey does.
pub fn canopy_floor_range(tier: PlantTier) -> (f32, f32) {
    match plant_range(tier, SizeClass::Shrub, PlantLod::Low) {
        ScatterRange::Dithered {
            end_m, margin_m, ..
        } => (end_m, margin_m),
        ScatterRange::Abrupt(end_m) => (end_m, 0.0),
    }
}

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

/// Domain event: the plant tiles settled after a change, showing `tiles` tiles and `instances`
/// plants (the benches read it).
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

/// A tile the camera needs: how far its centre is (m, along the ground) and its priority (that
/// distance, over [`AHEAD_PRIORITY`] when it lies ahead of the heading).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NeededTile {
    pub key: TileKey,
    pub distance_m: f64,
    pub priority_m: f64,
}

/// The tiles of `class` within `range_m` plus one tile of the camera, at `camera` (region-local
/// metres) over ground `ground_m` high, heading along `heading`: a tile is needed where its
/// nearest point is within `√((range + tile)² − agl²)` along the ground. In priority order
/// (ties by distance, then index).
pub fn needed_tiles(
    class: SizeClass,
    range_m: f64,
    camera: DVec3,
    ground_m: f64,
    heading: DVec2,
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
            if nearest.distance(c) > reach {
                continue;
            }
            let to = key.centre() - c;
            let distance_m = to.length();
            let ahead = to.dot(heading) > 0.0;
            let priority_m = if ahead {
                distance_m / AHEAD_PRIORITY
            } else {
                distance_m
            };
            out.push(NeededTile {
                key,
                distance_m,
                priority_m,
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

/// Every plant kind's meshes and the two plant materials, built once at startup.
#[derive(Resource, Debug)]
pub struct PlantAssets {
    meshes: HashMap<PoolKey, VariantHandles>,
    solid: Handle<PlantMaterial>,
    foliage: Handle<PlantMaterial>,
}

impl PlantAssets {
    /// The material of a surface.
    pub fn material(&self, surface: PlantSurface) -> &Handle<PlantMaterial> {
        match surface {
            PlantSurface::Solid => &self.solid,
            PlantSurface::Foliage => &self.foliage,
        }
    }

    /// The mesh list of a pool (one per variant, in variant order) and which variants it draws.
    pub fn pool_meshes(&self, key: &PoolKey) -> Option<(&[Handle<Mesh>], [bool; PLANT_VARIANTS])> {
        self.meshes
            .get(key)
            .map(|v| (v.handles.as_slice(), v.present))
    }
}

/// Builds every kind's meshes (Task 8) and the opaque and foliage materials over the palette.
fn load_plant_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<PlantMaterial>>,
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
    let solid = materials.add(plant_material(&palette, PlantSurface::Solid));
    let foliage = materials.add(plant_material(&palette, PlantSurface::Foliage));
    debug!(
        pools = handles.len(),
        ms = format!("{:.1}", start.elapsed().as_secs_f64() * 1e3),
        "plant meshes built"
    );
    commands.insert_resource(PlantAssets {
        meshes: handles,
        solid,
        foliage,
    });
}

/// A tile being placed.
enum Placing {
    /// Natively, an async task (the web steps instead).
    #[cfg(not(target_arch = "wasm32"))]
    Task(Task<Vec<Plant>>),
    Steps(Box<TilePlacer>),
}

/// A placed tile.
#[derive(Debug)]
pub struct PlacedTile {
    pub key: TileKey,
    pub plants: Arc<[Plant]>,
    /// The tile's entity (its pools are its children).
    pub entity: Entity,
    pub pools: Vec<(PoolKey, Entity)>,
    /// The frame it was last needed in.
    pub last_needed: u64,
    pub shown: bool,
    /// Its distance and priority when last needed.
    pub distance_m: f64,
    pub priority_m: f64,
    /// The order it was placed in (0 first, since the last clear).
    pub order: u64,
}

/// The streamed plant tiles (module docs).
#[derive(Resource, Default)]
pub struct PlantTiles {
    grid: Option<Arc<RegionGrid>>,
    tiles: HashMap<TileKey, PlacedTile>,
    placing: HashMap<TileKey, Placing>,
    free: HashMap<PoolKey, Vec<Entity>>,
    free_root: Option<Entity>,
    frame: u64,
    placed_count: u64,
    cap_warned: [bool; 4],
    cap_warnings: u32,
    /// After a snapshot change, the spec of the grid placement waits for.
    awaiting: Option<timefly_core::worldgen::generate::RegionSpec>,
    dirty: bool,
    settled: bool,
    place_ms: f64,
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

    /// How long the last frame spent placing on the main thread (ms).
    pub fn place_ms(&self) -> f64 {
        self.place_ms
    }

    /// Cap warnings logged (one per class per region).
    pub fn cap_warnings(&self) -> u32 {
        self.cap_warnings
    }

    /// Whether `class` reached its cap in this region.
    pub fn cap_reached(&self, class: SizeClass) -> bool {
        self.cap_warned[class as usize]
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
        .add_systems(
            PostUpdate,
            stream_plant_tiles
                .in_set(PlantTileSystems)
                .before(RenderOriginSystems)
                .before(update_scatter_pools::<PlantMaterial>),
        );
}

/// The tile streaming's set (in `PostUpdate`, before the anchors are placed and the plant pools
/// step): [`sync_plant_view`] runs before it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlantTileSystems;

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
    pools: Query<&ScatterPool<PlantMaterial>>,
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

    // What the camera needs, every class in one priority order.
    let camera = view.camera_local_m;
    let ground = f64::from(blended_height_m(&view.grid, camera.x, camera.z));
    let mut needed: Vec<NeededTile> = Vec::new();
    let mut needed_per_class = [0usize; 4];
    for class in STREAMED_CLASSES {
        let range = f64::from(settings.tier.range_m(class));
        let n = needed_tiles(class, range, camera, ground, view.heading);
        needed_per_class[class as usize] = n.len();
        needed.extend(n);
    }
    needed.sort_by(|a, b| a.priority_m.total_cmp(&b.priority_m));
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
    match settings.mode {
        #[cfg(not(target_arch = "wasm32"))]
        GenMode::Parallel => {
            let mut finished: Vec<(TileKey, Vec<Plant>)> = Vec::new();
            tiles.placing.retain(|&key, placing| match placing {
                Placing::Task(task) => match bevy::tasks::futures::check_ready(task) {
                    Some(plants) => {
                        finished.push((key, plants));
                        false
                    }
                    None => true,
                },
                Placing::Steps(_) => true,
            });
            for (key, plants) in finished {
                tiles.install(&mut commands, &assets, &settings, key, plants);
            }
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
    }

    // Who shows (the caps), and how far each class may be placed.
    let cutoff = tiles.update_visibility(&mut commands, &settings.caps);
    let within = |t: &NeededTile| cutoff[t.key.class as usize].is_none_or(|d| t.distance_m < d);
    let wanted: HashMap<TileKey, NeededTile> = needed
        .iter()
        .filter(|t| within(t))
        .map(|t| (t.key, *t))
        .collect();
    // Placements no longer wanted are dropped (a task is cancelled with it).
    tiles.placing.retain(|k, _| wanted.contains_key(k));
    // New placements, by priority.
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
                Placing::Task(bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
                    let field = PlantField::new(&grid, lod);
                    timefly_core::vegetation::place::place_tile(&field, key.class, key.rect())
                }))
            }
            // Time-boxed: a new placer (its tile's boundary projected) only within the budget,
            // or when none is in flight.
            GenMode::Budgeted { budget }
                if !tiles.placing.is_empty() && start.elapsed() >= budget =>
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
    tiles.evict(&mut commands, &needed_per_class);
    tiles.place_ms = start.elapsed().as_secs_f64() * 1e3;

    // Settled: nothing placing, every wanted tile placed, every shown pool settled.
    let settled = tiles.placing.is_empty()
        && wanted.keys().all(|k| tiles.tiles.contains_key(k))
        && tiles.tiles.values().filter(|t| t.shown).all(|t| {
            t.pools
                .iter()
                .all(|(_, e)| pools.get(*e).is_ok_and(|p| p.settled()))
        });
    tiles.settled = settled;
    if settled && tiles.dirty {
        tiles.dirty = false;
        let shown = tiles.tiles.values().filter(|t| t.shown);
        let (n, instances) =
            shown.fold((0u32, 0u32), |(n, i), t| (n + 1, i + t.plants.len() as u32));
        changed.write(PlantsChanged {
            tiles: n,
            instances,
        });
    }
}

/// Steps the time-boxed placers nearest (by priority) first, and installs each as it finishes,
/// until `budget` from `start` is spent. The first piece of work of a frame always runs, so
/// even a tiny budget makes progress; a placer that finishes after the budget is spent is
/// installed first thing next frame.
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
) {
    let field = PlantField::new(&view.grid, view.settings);
    let mut worked = false;
    for t in needed {
        if worked && start.elapsed() >= budget {
            break;
        }
        let Some(Placing::Steps(placer)) = tiles.placing.get_mut(&t.key) else {
            continue;
        };
        if !placer.done() {
            worked = true;
            while !placer.step(&field, CELLS_PER_STEP) && start.elapsed() < budget {}
        }
        if placer.done()
            && (!worked || start.elapsed() < budget)
            && let Some(Placing::Steps(placer)) = tiles.placing.remove(&t.key)
        {
            worked = true;
            tiles.install(commands, assets, settings, t.key, placer.finish());
        }
    }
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
        self.grid = None;
        self.placed_count = 0;
        self.cap_warned = [false; 4];
        self.dirty = true;
        self.settled = false;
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
    ) {
        let rect = key.rect();
        let anchor = DVec3::new(rect.min_m[0], 0.0, rect.min_m[1]);
        let entity = commands
            .spawn((
                Name::new("Plant tile"),
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id();
        let mut by_kind: BTreeMap<u8, Vec<&Plant>> = BTreeMap::new();
        for p in &plants {
            by_kind.entry(p.kind as u8).or_default().push(p);
        }
        let mut pools = Vec::new();
        for (kind, group) in &by_kind {
            let kind = PlantKind::ALL[usize::from(*kind)];
            let drawn: Vec<ScatterInstance> = group
                .iter()
                .map(|p| ScatterInstance {
                    translation: (p.local_m - anchor).as_vec3(),
                    scale: p.height_m,
                    yaw: p.yaw,
                    tag: plant_tag(p.biome, p.era, p.seed),
                })
                .collect();
            for &lod in plant_lods(kind) {
                for surface in [PlantSurface::Solid, PlantSurface::Foliage] {
                    let pool_key = PoolKey { kind, lod, surface };
                    let Some(v) = assets.meshes.get(&pool_key) else {
                        continue;
                    };
                    let instances: Arc<[ScatterInstance]> = drawn
                        .iter()
                        .filter(|i| v.present[i.shape(PLANT_VARIANTS)])
                        .copied()
                        .collect();
                    if instances.is_empty() {
                        continue;
                    }
                    let set = ScatterSet {
                        kind: ScatterKind::Plants,
                        instances,
                    };
                    let at = ScatterAnchor { local_m: anchor };
                    let pool = match self.free.get_mut(&pool_key).and_then(Vec::pop) {
                        Some(e) => {
                            commands.entity(e).insert((set, at, ChildOf(entity)));
                            e
                        }
                        None => commands
                            .spawn((
                                Name::new("Plant pool"),
                                set,
                                at,
                                ScatterPool::new(
                                    v.handles.clone(),
                                    assets.material(surface).clone(),
                                    plant_range(settings.tier, key.class, lod),
                                )
                                .with_chunk(PLANT_POOL_CHUNK),
                                ChildOf(entity),
                            ))
                            .id(),
                    };
                    pools.push((pool_key, pool));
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
                last_needed: self.frame,
                shown: false,
                distance_m: f64::MAX,
                priority_m: f64::MAX,
                order,
            },
        );
        self.dirty = true;
    }

    /// Shows the needed tiles of each class nearest first while the class stays within its
    /// cap; hides the rest, and every tile not needed this frame. Returns, per class, the
    /// distance from which the cap hides tiles (`None` where it does not bite).
    fn update_visibility(
        &mut self,
        commands: &mut Commands,
        caps: &[usize; 4],
    ) -> [Option<f64>; 4] {
        let mut cutoff = [None; 4];
        let mut by_class: [Vec<TileKey>; 4] = Default::default();
        for t in self.tiles.values() {
            if t.last_needed == self.frame {
                by_class[t.key.class as usize].push(t.key);
            }
        }
        let mut want: HashMap<TileKey, bool> = HashMap::new();
        for (c, keys) in by_class.iter_mut().enumerate() {
            keys.sort_by(|a, b| {
                let (ta, tb) = (&self.tiles[a], &self.tiles[b]);
                ta.distance_m
                    .total_cmp(&tb.distance_m)
                    .then((a.ix, a.iz).cmp(&(b.ix, b.iz)))
            });
            let mut count = 0usize;
            for k in keys.iter() {
                let t = &self.tiles[k];
                let fits = cutoff[c].is_none() && count + t.plants.len() <= caps[c];
                if fits {
                    count += t.plants.len();
                } else if cutoff[c].is_none() {
                    cutoff[c] = Some(t.distance_m);
                    if !self.cap_warned[c] {
                        self.cap_warned[c] = true;
                        self.cap_warnings += 1;
                        warn!(
                            class = ?SizeClass::ALL[c],
                            cap = caps[c],
                            from_m = format!("{:.0}", t.distance_m),
                            "plant cap reached; the farthest tiles are hidden"
                        );
                    }
                }
                want.insert(*k, fits);
            }
        }
        for t in self.tiles.values_mut() {
            let show = want.get(&t.key).copied().unwrap_or(false);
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
        cutoff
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
                for (pool_key, pool) in t.pools {
                    commands.entity(pool).insert(ChildOf(root));
                    self.free.entry(pool_key).or_default().push(pool);
                }
                commands.entity(t.entity).despawn();
                self.dirty = true;
            }
        }
    }
}

#[cfg(test)]
mod tests;
