//! The voxel tier's rock near the fly (voxel plan 2026-12-08, Tasks 3 and 4): the shell over
//! [`timefly_core::voxel`].
//!
//! - **What is needed.** Each frame [`stream_rock_tiles`] lists the [`ROCK_TILE_M`] tiles
//!   (squares aligned to multiples of it in region-local metres) whose nearest point lies within
//!   [`ROCK_WINDOW_M`] of the camera along the ground, nearest first ([`needed_rock_tiles`]).
//!   A camera more than [`ROCK_MAX_AGL_M`] above the ground needs none: from there a feature
//!   would be a few pixels, and the fade below has hidden it.
//! - **Placing and meshing.** A tile's features come from the core's pure placement
//!   ([`features_in`]) with the settlements' reservation for the tile (a tile waits until the
//!   settlement tiles that reach it are placed, as plants do), and each feature is meshed alone
//!   ([`Mesher`]). Natively one [`AsyncComputeTaskPool`] task per tile, at most
//!   [`MAX_ROCK_TILES_IN_FLIGHT`] at a time; on the web (or with [`GenMode::Budgeted`]) the
//!   nearest tile is stepped a slice of grid points at a time on the main thread until the
//!   frame's [`WEB_ROCK_BUDGET_MS`] is spent. A feature is a pure function of its cell, so the
//!   order and the timing never change what stands where.
//! - **Drawing.** A placed tile gets one entity anchored at its corner ([`ScatterAnchor`]: a
//!   recentre of the render origin moves that one transform) and one child per feature: its own
//!   mesh in its own frame, scaled into `±1` ([`rock_scale`]), turned by its yaw, drawn with the
//!   boulders' scatter material (call C6). Dry rock is in field mode (the palette's rock of its
//!   own biome and era, from its tag); rock standing in the sea is in solid mode with the
//!   region's rock, wet below the waterline and depth-pulled above it as the rapids rocks are,
//!   so the water's pull never hides its foot. Both fade out by dither over the window's last
//!   quarter ([`rock_look`]), so nothing pops in or out.
//! - **Collision** (Task 4). [`RockObstacles`] lists every shown feature as an
//!   [`Obstacle::Rock`], rewritten when the shown tiles change; the plants' obstacle list
//!   (`crate::plants::obstacles`) takes those near the fly.
//! - **Clearing.** A new grid (a snapshot change or a hop), a [`RegionSnapshotChanged`] or no
//!   region (no [`PlantView`]) clears every tile and cancels every placement, so no rock of the
//!   old region or era survives. Tiles no longer needed within [`ROCK_KEEP_M`] are despawned.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
#[cfg(not(target_arch = "wasm32"))]
use bevy::tasks::{AsyncComputeTaskPool, Task};
use timefly_core::discoveries::Find;
use timefly_core::discoveries::kinds::Phenomenon;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::settlement::SettlementField;
use timefly_core::spatial::TileRect;
use timefly_core::terrain::blended_height_m;
use timefly_core::voxel::mesh::{Mesher, RockMesh};
use timefly_core::voxel::place::RockField;
use timefly_core::voxel::{ROCK_WINDOW_M, RockFeature, features_in};

use crate::boulders::{
    BOULDER_WET_BAND, BOULDER_WET_DARKEN, FIELD_FADE_SHARE, boulder_look, field_boulder_look,
    scene_scatter_water,
};
use crate::region::{GenMode, RegionSnapshotChanged};
use crate::render_origin::RenderOriginSystems;
use crate::scatter::{
    SCATTER_MODE_SOLID, ScatterAnchor, ScatterInstance, ScatterLook, ScatterMaterial, ScatterWater,
    scatter_material,
};
use crate::scene::TERRAIN_LAYER;
use crate::scene::plant_tag;
use crate::scene::stream::{GridStep, grid_step};
use crate::scene::{PlantTileSystems, PlantView};
use crate::settlement::tiles::SettlementTiles;
use crate::spotting::Spottable;
use crate::terrain::material::{PaletteKind, palette_image};
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// Rock tiles are squares this wide (m).
pub const ROCK_TILE_M: f64 = 128.0;
/// Shown tiles are kept while their nearest point is within this of the camera (m): a tile's
/// width past the window, so a camera at a tile edge does not respawn it back and forth.
pub const ROCK_KEEP_M: f64 = ROCK_WINDOW_M + ROCK_TILE_M;
/// A camera higher than this above the ground (m) needs no rock.
pub const ROCK_MAX_AGL_M: f64 = 600.0;
/// Rock fades out by dither over this share of the window, inside it.
pub const ROCK_FADE_SHARE: f32 = 0.25;
/// At most this many tiles are placed and meshed at once (native).
pub const MAX_ROCK_TILES_IN_FLIGHT: usize = 4;
/// The web's (and [`GenMode::Budgeted`]'s default) time box per frame (ms; builder's call C4).
pub const WEB_ROCK_BUDGET_MS: f64 = 1.0;
/// A time-boxed step samples this many grid points between clock checks.
pub const ROCK_STEP_POINTS: usize = 1_024;

/// [`WEB_ROCK_BUDGET_MS`] as a duration.
pub fn web_rock_budget() -> Duration {
    Duration::from_secs_f64(WEB_ROCK_BUDGET_MS / 1000.0)
}

/// How rock is meshed: in async tasks (native) or time-boxed on the main thread (the web).
#[derive(Resource, Clone, Debug)]
pub struct RockSettings {
    pub mode: GenMode,
}

impl Default for RockSettings {
    fn default() -> Self {
        RockSettings {
            mode: if cfg!(target_arch = "wasm32") {
                GenMode::Budgeted {
                    budget: web_rock_budget(),
                }
            } else {
                GenMode::Parallel
            },
        }
    }
}

/// The shown rock features, as obstacles (region-local): the plants' obstacle list takes those
/// near the fly. Replaced whole when the shown tiles change; compared by pointer.
#[derive(Resource, Clone, Debug, Default)]
pub struct RockObstacles(pub Arc<Vec<Obstacle>>);

/// What the rock streaming has done, for the benches: tiles and features shown, their triangles,
/// and the meshing time of each feature meshed so far (ms, when [`RockStats::measure`]).
#[derive(Resource, Clone, Debug, Default)]
pub struct RockStats {
    pub tiles: usize,
    pub features: usize,
    pub triangles: usize,
    pub measure: bool,
    pub mesh_ms: Vec<f32>,
    /// The streaming system's own time in the last frame (ms).
    pub stream_ms: f64,
}

/// A feature placed and meshed: what it is, its mesh, and how long the mesh took (ms).
#[derive(Clone, Debug)]
pub struct BuiltFeature {
    pub feature: RockFeature,
    pub mesh: RockMesh,
    pub ms: f32,
}

/// A tile's features being meshed in bounded steps (the web's time box).
#[derive(Debug)]
struct TileSteps {
    features: Vec<RockFeature>,
    next: usize,
    mesher: Option<(Mesher, Instant)>,
    built: Vec<BuiltFeature>,
}

impl TileSteps {
    /// Steps until `deadline`; `true` once every feature is meshed.
    fn step(&mut self, deadline: Instant) -> bool {
        loop {
            if self.mesher.is_none() {
                let Some(f) = self.features.get(self.next) else {
                    return true;
                };
                self.mesher = Some((Mesher::new(f), Instant::now()));
            }
            let (mesher, _) = self.mesher.as_mut().expect("just set");
            if mesher.step(ROCK_STEP_POINTS) {
                let (mesher, started) = self.mesher.take().expect("just set");
                let ms = started.elapsed().as_secs_f32() * 1e3;
                self.built.push(BuiltFeature {
                    feature: self.features[self.next],
                    mesh: mesher.finish(),
                    ms,
                });
                self.next += 1;
            }
            if Instant::now() >= deadline {
                return self.next >= self.features.len();
            }
        }
    }
}

enum Placing {
    #[cfg(not(target_arch = "wasm32"))]
    Task(Task<Vec<BuiltFeature>>),
    Steps(Box<TileSteps>),
}

impl Placing {
    fn start(
        mode: GenMode,
        view: &PlantView,
        reserve: Option<Arc<SettlementField>>,
        rect: TileRect,
        measure: bool,
    ) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = measure;
        match mode {
            #[cfg(not(target_arch = "wasm32"))]
            GenMode::Parallel => {
                let (grid, lod) = (view.grid.clone(), view.settings);
                Placing::Task(AsyncComputeTaskPool::get().spawn(async move {
                    let field = RockField {
                        settlements: reserve.as_deref(),
                        ..RockField::new(&grid, lod)
                    };
                    build_tile(&field, rect, measure)
                }))
            }
            _ => {
                // Placement itself is cheap (most cells are turned away unread); the meshing is
                // what the time box slices.
                let field = RockField {
                    settlements: reserve.as_deref(),
                    ..RockField::new(&view.grid, view.settings)
                };
                Placing::Steps(Box::new(TileSteps {
                    features: features_in(&field, rect),
                    next: 0,
                    mesher: None,
                    built: Vec::new(),
                }))
            }
        }
    }
}

/// A shown tile and its collision and drawing data.
#[derive(Debug)]
struct ShownTile {
    entity: Entity,
    features: Vec<RockFeature>,
    triangles: usize,
}

/// The rock tiles: the grid they belong to, the shown ones and those being placed.
#[derive(Resource, Default)]
pub struct RockTiles {
    grid: Option<Arc<RegionGrid>>,
    awaiting: Option<RegionSpec>,
    shown: HashMap<(i64, i64), ShownTile>,
    placing: HashMap<(i64, i64), Placing>,
}

impl RockTiles {
    /// Follows the region: drops the tiles when the snapshot changes or a new grid arrives,
    /// and waits (false) while the changed snapshot's grid is not yet the view's.
    fn follow(
        &mut self,
        grid: &Arc<RegionGrid>,
        changed_to: Option<RegionSpec>,
        commands: &mut Commands,
    ) -> bool {
        match grid_step(self.grid.as_ref(), self.awaiting, changed_to, grid) {
            GridStep::Await(spec) => {
                if self.grid.is_some() {
                    self.clear(commands);
                }
                self.awaiting = Some(spec);
                return false;
            }
            GridStep::Replace => {
                self.clear(commands);
                self.awaiting = None;

                self.grid = Some(grid.clone());
            }
            GridStep::Continue => {}
        }
        true
    }

    fn clear(&mut self, commands: &mut Commands) {
        for (_, t) in self.shown.drain() {
            commands.entity(t.entity).despawn();
        }
        self.placing.clear();
        self.grid = None;
    }

    /// Every shown feature.
    pub fn features(&self) -> impl Iterator<Item = &RockFeature> {
        self.shown.values().flat_map(|t| t.features.iter())
    }

    /// Whether nothing is being placed.
    pub fn settled(&self) -> bool {
        self.placing.is_empty()
    }
}

/// The two rock materials and the water they bind.
#[derive(Resource, Debug)]
pub struct RockMaterials {
    pub dry: Handle<ScatterMaterial>,
    pub wet: Handle<ScatterMaterial>,
    stand_in: ScatterWater,
    bound: ScatterWater,
    /// The grid whose region look the wet material holds.
    look_grid: Option<Arc<RegionGrid>>,
}

/// The rock's look: the field boulders' (dry, `wet == None`: the palette's rock of each
/// feature's biome and era) or the rapids boulders' for `grid`'s region (wet), with the fade over
/// the window's last [`ROCK_FADE_SHARE`] along the ground and the field boulders' seating reach
/// (which a feature of a few metres or more never reaches inside the window).
pub fn rock_look(wet: Option<&RegionGrid>) -> ScatterLook {
    let field = field_boulder_look(ROCK_WINDOW_M as f32);
    let base = match wet {
        Some(grid) => boulder_look(grid),
        None => field,
    };
    ScatterLook {
        field: Vec4::new(FIELD_FADE_SHARE, ROCK_WINDOW_M as f32, ROCK_FADE_SHARE, 0.0),
        reach_radius: field.reach_radius,
        reach_m: field.reach_m,
        ..base
    }
}

/// The look of rock in the sea before a region's look is known (the wet material's stand-in,
/// and the rock sheet's): [`rock_look`]'s fade over the rapids boulders' solid look for the
/// palette's rock of `biome` in `era`, wet below the waterline.
pub fn sea_rock_look(biome: BiomeClass, era: VegetationEra) -> ScatterLook {
    let field = rock_look(None);
    ScatterLook {
        texel: UVec4::new(
            biome as u32 * 3 + PaletteKind::Rock as u32,
            era as u32,
            SCATTER_MODE_SOLID,
            0,
        ),
        colour: Vec4::new(
            field.colour.x,
            field.colour.y,
            BOULDER_WET_DARKEN,
            BOULDER_WET_BAND,
        ),
        ..field
    }
}

/// The uniform scale a feature's mesh is drawn at (m): its local box's farthest coordinate, so
/// the mesh fits in `±1` and the scatter shader's height and wet share read in its units.
pub fn rock_scale(f: &RockFeature) -> f32 {
    let (lo, hi) = f.local_bounds();
    lo.abs().max(hi.abs()).max_element().max(1.0)
}

/// A feature's tag and whether it draws wet: dry, its biome and era and seed (`plant_tag`);
/// in the sea, the share of its drawn height under the water, as the scatter shader reads it
/// (`(y / scale + 1) / 2` at the waterline), and its seed.
pub fn rock_tag(f: &RockFeature) -> (bool, u32) {
    match f.water_m {
        Some(level) => {
            let wet = ((f64::from(level) - f.seat_m.y) as f32 / rock_scale(f) + 1.0) / 2.0;
            (true, ScatterInstance::tag_of(wet.clamp(0.0, 1.0), f.seed))
        }
        None => (false, plant_tag(f.biome, f.era, f.seed)),
    }
}

/// A feature's mesh as drawn: positions over [`rock_scale`], normals as they are.
pub fn rock_mesh(f: &RockFeature, mesh: &RockMesh) -> Mesh {
    let s = rock_scale(f);
    let positions: Vec<[f32; 3]> = mesh.positions.iter().map(|p| p.map(|c| c / s)).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, mesh.normals.clone())
    .with_inserted_indices(Indices::U32(mesh.indices.clone()))
}

/// A feature's transform under its tile's anchor at region-local `anchor`.
pub fn rock_transform(f: &RockFeature, anchor: DVec3) -> Transform {
    Transform {
        translation: (f.seat_m - anchor).as_vec3(),
        rotation: Quat::from_rotation_y(f.yaw),
        scale: Vec3::splat(rock_scale(f)),
    }
}

/// The tile `(ix, iz)`'s square.
pub fn rock_tile_rect(ix: i64, iz: i64) -> TileRect {
    TileRect {
        min_m: [ix as f64 * ROCK_TILE_M, iz as f64 * ROCK_TILE_M],
        size_m: ROCK_TILE_M,
    }
}

/// The distance (m) along the ground from region-local `(x, z)` to tile `(ix, iz)`'s nearest
/// point.
pub fn rock_tile_distance_m(ix: i64, iz: i64, x: f64, z: f64) -> f64 {
    let r = rock_tile_rect(ix, iz);
    let dx = (r.min_m[0] - x).max(x - (r.min_m[0] + r.size_m)).max(0.0);
    let dz = (r.min_m[1] - z).max(z - (r.min_m[1] + r.size_m)).max(0.0);
    dx.hypot(dz)
}

/// The tiles a camera at region-local `camera` over ground `ground_m` needs, nearest first
/// (module docs): those within `reach_m` of it, none when it is more than [`ROCK_MAX_AGL_M`]
/// above the ground.
pub fn needed_rock_tiles(camera: DVec3, ground_m: f64, reach_m: f64) -> Vec<(i64, i64)> {
    if camera.y - ground_m > ROCK_MAX_AGL_M {
        return Vec::new();
    }
    let lo = |c: f64| ((c - reach_m) / ROCK_TILE_M).floor() as i64;
    let hi = |c: f64| ((c + reach_m) / ROCK_TILE_M).floor() as i64;
    let mut out: Vec<(f64, (i64, i64))> = Vec::new();
    for iz in lo(camera.z)..=hi(camera.z) {
        for ix in lo(camera.x)..=hi(camera.x) {
            let d = rock_tile_distance_m(ix, iz, camera.x, camera.z);
            if d <= reach_m {
                out.push((d, (ix, iz)));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    out.into_iter().map(|(_, k)| k).collect()
}

/// Places and meshes every feature of `rect` in `field`, measuring each mesh when `measure`.
pub fn build_tile(field: &RockField, rect: TileRect, measure: bool) -> Vec<BuiltFeature> {
    features_in(field, rect)
        .into_iter()
        .map(|feature| {
            let start = measure.then(Instant::now);
            let mesh = timefly_core::voxel::mesh::mesh(&feature);
            BuiltFeature {
                feature,
                mesh,
                ms: start.map_or(0.0, |s| s.elapsed().as_secs_f32() * 1e3),
            }
        })
        .collect()
}

pub struct VoxelRockPlugin;

impl Plugin for VoxelRockPlugin {
    #[tracing::instrument(name = "VoxelRockPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_rock_systems(app);
    }
}

/// The rock's systems (the scatter's material plugin comes from `ScatterPlugin`), for headless
/// tests too.
pub fn add_rock_systems(app: &mut App) {
    app.add_message::<RegionSnapshotChanged>()
        .init_resource::<RockSettings>()
        .init_resource::<RockTiles>()
        .init_resource::<RockObstacles>()
        .init_resource::<RockStats>()
        .add_systems(Startup, spawn_rock_materials)
        .add_systems(Update, sync_rock_materials.after(TerrainSceneSystems))
        .add_systems(
            PostUpdate,
            stream_rock_tiles
                .after(PlantTileSystems)
                .before(RenderOriginSystems),
        );
}

fn spawn_rock_materials(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut buffers: Option<ResMut<Assets<ShaderBuffer>>>,
    mut materials: ResMut<Assets<ScatterMaterial>>,
) {
    let palette = images.add(palette_image());
    let water = ScatterWater::placeholder(&mut images, buffers.as_deref_mut());
    let dry = materials.add(scatter_material(&palette, rock_look(None), &water));
    // The wet look is a stand-in until the first region's.
    let wet_look = sea_rock_look(BiomeClass::Mediterranean, VegetationEra::Modern);
    let wet = materials.add(scatter_material(&palette, wet_look, &water));
    commands.insert_resource(RockMaterials {
        dry,
        wet,
        stand_in: water.clone(),
        bound: water,
        look_grid: None,
    });
}

/// Binds the scene's water to both materials (the stand-in while it has none), and the region's
/// rock look to the wet one when the grid changes.
fn sync_rock_materials(
    scene: Option<Res<TerrainScene>>,
    view: Option<Res<PlantView>>,
    rock: Option<ResMut<RockMaterials>>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<ScatterMaterial>>,
) {
    let Some(mut rock) = rock else { return };
    let water = scene_scatter_water(scene.as_deref(), &images, &rock.stand_in);
    if water != rock.bound {
        for handle in [&rock.dry, &rock.wet] {
            if let Some(mut m) = materials.get_mut(handle) {
                water.bind(&mut m.extension);
            }
        }
        rock.bound = water;
    }
    let grid = view.as_ref().map(|v| &v.grid);
    let same = match (grid, &rock.look_grid) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    if !same {
        if let Some(grid) = grid
            && let Some(mut m) = materials.get_mut(&rock.wet)
        {
            m.extension.look = rock_look(Some(grid));
        }
        rock.look_grid = grid.cloned();
    }
}

/// Spawns a placed tile: its anchor and one mesh per feature, wet or dry rock.
fn spawn_tile(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    rock: &RockMaterials,
    key: (i64, i64),
    built: Vec<BuiltFeature>,
) -> ShownTile {
    let rect = rock_tile_rect(key.0, key.1);
    let anchor = DVec3::new(rect.min_m[0], 0.0, rect.min_m[1]);
    let triangles = built.iter().map(|b| b.mesh.indices.len() / 3).sum();
    let entity = commands
        .spawn((
            Name::new("Rock tile"),
            ScatterAnchor { local_m: anchor },
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    for b in built.iter().filter(|b| !b.mesh.indices.is_empty()) {
        let (wet, tag) = rock_tag(&b.feature);
        let material = if wet { &rock.wet } else { &rock.dry };
        commands.spawn((
            Name::new("Rock feature"),
            Mesh3d(meshes.add(rock_mesh(&b.feature, &b.mesh))),
            MeshMaterial3d(material.clone()),
            MeshTag::new(tag),
            Spottable::new(
                Find::phenomenon(Phenomenon::Rock(b.feature.kind)),
                rock_scale(&b.feature),
            ),
            rock_transform(&b.feature, anchor),
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(entity),
        ));
    }
    ShownTile {
        entity,
        features: built.into_iter().map(|b| b.feature).collect(),
        triangles,
    }
}

type RockKey = (i64, i64);

struct RockPlan<T> {
    install: Vec<(RockKey, T)>,
    evict: Vec<RockKey>,
    cancel: Vec<RockKey>,
    candidates: Vec<RockKey>,
    slots: usize,
}

impl<T> RockPlan<T> {
    /// A grid swap can clear the collision surface even if no jobs finished.
    fn changes_obstacles(&self, grid_cleared: bool) -> bool {
        grid_cleared || !self.install.is_empty() || !self.evict.is_empty()
    }

    // Gather reservations lazily, stopping at the worker limit. Waiting for a
    // settlement never consumes a slot or blocks a farther, ready tile.
    fn starts<R>(&self, reserve: impl Fn(RockKey) -> Option<R>) -> Vec<(RockKey, R)> {
        self.candidates
            .iter()
            .copied()
            .filter_map(|key| Some((key, reserve(key)?)))
            .take(self.slots)
            .collect()
    }
}

/// Finished jobs have already left the queue. Keep their results in the wider
/// retention window, but spend worker slots only inside the placement window.
fn rock_plan<T, S, P>(
    needed: &[RockKey],
    keep: &[RockKey],
    shown: &HashMap<RockKey, S>,
    placing: &HashMap<RockKey, P>,
    mut finished: Vec<(RockKey, T)>,
    parallel: bool,
) -> RockPlan<T> {
    finished.retain(|(k, _)| keep.contains(k));
    let cancel: Vec<_> = placing
        .keys()
        .filter(|k| !needed.contains(k))
        .copied()
        .collect();
    let slots = if parallel {
        MAX_ROCK_TILES_IN_FLIGHT.saturating_sub(placing.len() - cancel.len())
    } else {
        usize::MAX
    };
    RockPlan {
        evict: shown
            .keys()
            .filter(|k| !keep.contains(k))
            .copied()
            .collect(),
        candidates: needed
            .iter()
            .copied()
            .filter(|k| {
                !shown.contains_key(k)
                    && !placing.contains_key(k)
                    && !finished.iter().any(|(key, _)| key == k)
            })
            .collect(),
        slots,
        cancel,
        install: finished,
    }
}

/// Streams the rock tiles round the camera (module docs).
#[allow(clippy::too_many_arguments)]
pub fn stream_rock_tiles(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    settings: Res<RockSettings>,
    rock: Option<Res<RockMaterials>>,
    mut tiles: ResMut<RockTiles>,
    mut stats: ResMut<RockStats>,
    mut obstacles: ResMut<RockObstacles>,
    mut snapshots: MessageReader<RegionSnapshotChanged>,
    mut meshes: ResMut<Assets<Mesh>>,
    settlements: Option<Res<SettlementTiles>>,
) {
    let start = Instant::now();
    let changed_to = snapshots.read().last().map(|m| m.spec);
    let tiles = &mut *tiles;
    let before = tiles.shown.len();
    let Some(view) = view else {
        tiles.awaiting = None;
        if tiles.grid.is_some() || !tiles.shown.is_empty() {
            tiles.clear(&mut commands);
        }
        publish(tiles, &mut stats, &mut obstacles, before != 0);
        return;
    };
    let Some(rock) = rock else { return };
    if !tiles.follow(&view.grid, changed_to, &mut commands) {
        publish(
            tiles,
            &mut stats,
            &mut obstacles,
            before != tiles.shown.len(),
        );
        return;
    }
    let camera = view.camera_local_m;
    let ground = f64::from(blended_height_m(&view.grid, camera.x, camera.z));
    let needed = needed_rock_tiles(camera, ground, ROCK_WINDOW_M);
    let keep = needed_rock_tiles(camera, ground, ROCK_KEEP_M);
    let finished = gather_finished(tiles, &needed, settings.mode, start);
    let parallel = matches!(settings.mode, GenMode::Parallel) && cfg!(not(target_arch = "wasm32"));
    let plan = rock_plan(
        &needed,
        &keep,
        &tiles.shown,
        &tiles.placing,
        finished,
        parallel,
    );
    let starts = plan.starts(|(x, z)| {
        settlements.as_deref().map_or(Some(None), |s| {
            s.field_for(rock_tile_rect(x, z), &view.grid)
        })
    });
    let changed = plan.changes_obstacles(before != tiles.shown.len());
    for (key, built) in plan.install {
        if stats.measure {
            stats.mesh_ms.extend(built.iter().map(|b| b.ms));
        }
        let tile = spawn_tile(&mut commands, &mut meshes, &rock, key, built);
        tiles.shown.insert(key, tile);
    }
    for key in plan.evict {
        let tile = tiles.shown.remove(&key).expect("planned from shown tiles");
        commands.entity(tile.entity).despawn();
    }
    for key in plan.cancel {
        tiles.placing.remove(&key);
    }
    for (key, reserve) in starts {
        let rect = rock_tile_rect(key.0, key.1);
        let placing = Placing::start(settings.mode, &view, reserve, rect, stats.measure);
        tiles.placing.insert(key, placing);
    }
    publish(tiles, &mut stats, &mut obstacles, changed);
    stats.stream_ms = start.elapsed().as_secs_f64() * 1e3;
}

/// Collect completed worker results or step the frame's budget on the main thread.
fn gather_finished(
    tiles: &mut RockTiles,
    needed: &[RockKey],
    mode: GenMode,
    start: Instant,
) -> Vec<(RockKey, Vec<BuiltFeature>)> {
    let mut finished = Vec::new();
    match mode {
        #[cfg(not(target_arch = "wasm32"))]
        GenMode::Parallel => {
            tiles.placing.retain(|&key, placing| match placing {
                Placing::Task(task) => match bevy::tasks::futures::check_ready(task) {
                    Some(built) => {
                        finished.push((key, built));
                        false
                    }
                    None => true,
                },
                Placing::Steps(_) => true,
            });
        }
        #[cfg(target_arch = "wasm32")]
        GenMode::Parallel => step_nearest(tiles, needed, start + web_rock_budget(), &mut finished),
        GenMode::Budgeted { budget } => {
            step_nearest(tiles, needed, start + budget, &mut finished);
        }
    }
    finished
}

/// Steps the nearest needed tile being placed (then the next) until `deadline`, moving finished
/// ones to `finished`.
fn step_nearest(
    tiles: &mut RockTiles,
    needed: &[(i64, i64)],
    deadline: Instant,
    finished: &mut Vec<((i64, i64), Vec<BuiltFeature>)>,
) {
    for key in needed {
        let Some(Placing::Steps(steps)) = tiles.placing.get_mut(key) else {
            continue;
        };
        if steps.step(deadline)
            && let Some(Placing::Steps(steps)) = tiles.placing.remove(key)
        {
            finished.push((*key, steps.built));
        }
        if Instant::now() >= deadline {
            break;
        }
    }
}

/// Rewrites [`RockObstacles`] and the counts when the shown tiles `changed`.
fn publish(tiles: &RockTiles, stats: &mut RockStats, obstacles: &mut RockObstacles, changed: bool) {
    if !changed {
        return;
    }
    obstacles.0 = Arc::new(tiles.features().copied().map(Obstacle::Rock).collect());
    stats.tiles = tiles.shown.len();
    stats.features = obstacles.0.len();
    stats.triangles = tiles.shown.values().map(|t| t.triangles).sum();
}

#[cfg(test)]
mod tests;
