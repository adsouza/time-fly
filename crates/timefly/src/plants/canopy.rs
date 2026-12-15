//! A distant forest tile batches groups of real tree crowns into one mesh per palette entry.
//! Placement samples the same tree lattice as the near meshes. The plant shader fades the
//! crowns by their own 3D distance, including the outer transition to painted terrain.
//!
//! Like the near trees, the crowns keep off the settlements' footprints and clearings: a tile
//! waits until every settlement tile that can reach it is placed
//! ([`SettlementTiles::field_for`]), and is placed with their reservation.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use timefly_core::region::biome::vegetation_era;
use timefly_core::terrain::nearby_height_bound_m;
use timefly_core::vegetation::kinds::PlantKind;
use timefly_core::vegetation::lattice::TileRect;
use timefly_core::vegetation::place::{Plant, PlantField, TilePlacer};
use timefly_core::worldgen::generate::RegionGrid;

use super::material::{PlantPart, plant_vertex_colour};
use super::tiles::{PlantAssets, PlantSettings, PlantTiles};
use crate::diagnostics::gpu_time::GpuFrameMeasured;
use crate::render_origin::RenderOriginSystems;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::plant_tag;
use crate::scene::{PlantTier, PlantTileSystems, PlantView};
use crate::settlement::SettlementTiles;
use crate::terrain::render_scale::FrameBudget;
use timefly_core::settlement::SettlementField;

const TILE_M: f64 = 768.0;
pub(super) fn range_m(tier: PlantTier) -> f32 {
    match tier {
        PlantTier::Native => 5_000.0,
        PlantTier::Web => 2_400.0,
    }
}

// Count fresh GPU readings only. A single long frame (loading or shader
// compilation) cannot move the range. Recovery needs sustained headroom.
#[derive(Default)]
struct RangeControl {
    steps_down: u8,
    samples: u8,
    over: u8,
    spare: u8,
    cool_windows: u8,
}

impl RangeControl {
    fn observe(&mut self, ms: f32, budget: f32) {
        if !ms.is_finite() || ms <= 0.0 {
            return;
        }
        self.samples += 1;
        self.over += u8::from(ms > budget);
        self.spare += u8::from(ms < budget * 0.88);
        if self.samples < 30 {
            return;
        }
        if self.over >= 20 {
            self.steps_down = (self.steps_down + 1).min(4);
        }
        self.cool_windows = if self.spare >= 24 {
            self.cool_windows + 1
        } else {
            0
        };
        if self.cool_windows == 3 {
            self.steps_down = self.steps_down.saturating_sub(1);
            self.cool_windows = 0;
        }
        self.samples = 0;
        self.over = 0;
        self.spare = 0;
    }

    fn target(&self, tier: PlantTier) -> f32 {
        match tier {
            PlantTier::Native => range_m(tier) - 250.0 * f32::from(self.steps_down),
            PlantTier::Web => range_m(tier),
        }
    }
}

type Key = (i32, i32);

fn rect((x, z): Key) -> TileRect {
    TileRect {
        min_m: [f64::from(x) * TILE_M, f64::from(z) * TILE_M],
        size_m: TILE_M,
    }
}

#[derive(Default)]
struct Crowns {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

impl Crowns {
    fn add(&mut self, plant: &Plant, anchor: DVec3) {
        // One five-sided crown, narrower and deeper for conifers. Its radius fits inside
        // the half-height allowance that placement uses at river banks.
        let (radius, shoulder, bottom) = match plant.kind {
            PlantKind::ConiferTree | PlantKind::GiantClubmoss => (0.27, 0.45, 0.26),
            PlantKind::Palm | PlantKind::TreeFern | PlantKind::GiantHorsetail => (0.36, 0.88, 0.64),
            _ => (0.48, 0.73, 0.36),
        };
        let base = (plant.local_m - anchor).as_vec3();
        let h = plant.height_m;
        let first = self.positions.len() as u32;
        let mut vertex = |offset: Vec3, normal: Vec3| {
            self.positions.push((base + offset * h).to_array());
            self.normals.push(normal.to_array());
        };
        vertex(Vec3::Y, Vec3::Y);
        vertex(Vec3::Y * bottom, Vec3::NEG_Y);
        for i in 0..5 {
            let angle = plant.yaw + std::f32::consts::TAU * i as f32 / 5.0;
            let side = Vec3::new(angle.cos(), 0.0, angle.sin());
            vertex(
                side * radius + Vec3::Y * shoulder,
                (side + Vec3::Y * 0.3).normalize(),
            );
            let a = first + 2 + i;
            let b = first + 2 + (i + 1) % 5;
            self.indices.extend([first, b, a, first + 1, a, b]);
        }
    }

    fn mesh(self) -> Mesh {
        let n = self.positions.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; n])
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_COLOR,
            vec![plant_vertex_colour(PlantPart::Leaf, 0.0, false); n],
        )
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[derive(Component)]
struct Arriving(f32);

fn fade_in(
    mut commands: Commands,
    time: Res<Time>,
    mut arriving: Query<(Entity, &mut MeshTag, &mut Arriving)>,
) {
    for (entity, mut tag, mut fade) in &mut arriving {
        fade.0 = (fade.0 + time.delta_secs() / 0.45).min(1.0);
        tag.value = (tag.value & !255) | (fade.0 * 255.0).round() as u32;
        if fade.0 >= 1.0 {
            commands.entity(entity).remove::<Arriving>();
        }
    }
}

#[derive(Default, Resource)]
struct Canopy {
    grid: Option<Arc<RegionGrid>>,
    centre: Option<Key>,
    control: RangeControl,
    requested_m: f64,
    upper_m: f64,
    active: bool,
    tiles: HashMap<Key, Vec<Entity>>,
    pending: Vec<Key>,
    /// The tile being placed, with the settlements' reservation it is placed with.
    placing: Option<(Key, TilePlacer, Option<Arc<SettlementField>>)>,
}

impl Canopy {
    fn clear(&mut self, commands: &mut Commands) {
        for entity in self.tiles.drain().flat_map(|(_, entities)| entities) {
            commands.entity(entity).despawn();
        }
        self.placing = None;
        self.pending.clear();
        self.active = false;
    }

    fn request(&mut self, centre: Key, range: f64, heading: DVec2, commands: &mut Commands) {
        // The extra ring prefetches every direction and covers motion within the centre tile.
        let rings = (range / TILE_M).ceil() as i32 + 1;
        let mut needed = HashSet::new();
        let mut pending = Vec::new();
        for z in -rings..=rings {
            for x in -rings..=rings {
                if f64::from(x).hypot(f64::from(z)) * TILE_M > range + 2.0 * TILE_M {
                    continue;
                }
                let key = (centre.0 + x, centre.1 + z);
                needed.insert(key);
                if !self.tiles.contains_key(&key)
                    && self.placing.as_ref().is_none_or(|(k, ..)| *k != key)
                {
                    let ahead = f64::from(x) * heading.x + f64::from(z) * heading.y;
                    pending.push((f64::from(x * x + z * z) - 0.65 * ahead, key));
                }
            }
        }
        self.tiles.retain(|key, entities| {
            if needed.contains(key) {
                return true;
            }
            for &e in entities.iter() {
                commands.entity(e).despawn();
            }
            false
        });
        if self
            .placing
            .as_ref()
            .is_some_and(|(key, ..)| !needed.contains(key))
        {
            self.placing = None;
        }
        pending.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
        self.pending = pending.into_iter().map(|(_, k)| k).collect();
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn stream(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    trees: Res<PlantTiles>,
    settings: Res<PlantSettings>,
    assets: Option<Res<PlantAssets>>,
    settlements: Option<Res<SettlementTiles>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut state: ResMut<Canopy>,
    mut readings: MessageReader<GpuFrameMeasured>,
    budget: Res<FrameBudget>,
    time: Res<Time<Real>>,
    mut materials: ResMut<Assets<super::PlantMaterial>>,
) {
    let samples = readings.read();
    let view = view
        .as_deref()
        .filter(|v| trees.grid.as_ref().is_some_and(|g| Arc::ptr_eq(g, &v.grid)));
    let Some(view) = view else {
        if state.grid.take().is_some() {
            state.clear(&mut commands);
            state.centre = None;
        }
        return;
    };
    let Some(assets) = assets else { return };
    if state
        .grid
        .as_ref()
        .is_none_or(|g| !Arc::ptr_eq(g, &view.grid))
    {
        state.clear(&mut commands);
        state.centre = None;
        state.control = RangeControl::default();
        state.grid = Some(view.grid.clone());
    }
    if !vegetation_era(view.grid.spec.snapshot).has_forests() {
        return;
    }
    let cam = view.camera_local_m;
    let centre = (
        (cam.x / TILE_M).floor() as i32,
        (cam.z / TILE_M).floor() as i32,
    );
    if settings.tier == PlantTier::Native {
        for frame in samples {
            state.control.observe(frame.ms, budget.ms);
        }
    }
    let target = state.control.target(settings.tier);
    // The outer ring is prefetched. Ease the shader through each step without
    // rebuilding the tile queue every frame, even when the camera is stationary.
    if let Some(material) = materials.get(&assets.canopy) {
        let current = material.extension.look.far.w;
        if current != target {
            let limit = 500.0 * time.delta_secs().min(0.1);
            let next = current + (target - current).clamp(-limit, limit);
            if let Some(mut material) = materials.get_mut(&assets.canopy) {
                material.extension.look.far.w = next;
            }
        }
    }
    let range = f64::from(target);
    let moved = state.centre != Some(centre) || state.requested_m != range;
    if moved {
        let [x, z] = rect(centre).min_m;
        state.upper_m = f64::from(nearby_height_bound_m(
            &view.grid,
            x + TILE_M / 2.0,
            z + TILE_M / 2.0,
            range + TILE_M,
        )) + 100.0;
        state.centre = Some(centre);
        state.requested_m = range;
    }
    if cam.y - state.upper_m > range + TILE_M {
        if state.active {
            state.clear(&mut commands);
        }
        return;
    }
    if moved || !state.active {
        state.request(centre, range, view.heading, &mut commands);
        state.active = true;
    }
    let Some(rails) = &trees.rail_clearance else {
        return;
    };
    let field = PlantField::new(&view.grid, view.settings);
    let start = Instant::now();
    // Budget the sampled cells as well as tile starts on both native and web.
    let budget = if settings.tier == PlantTier::Web {
        0.0004
    } else {
        0.001
    };
    while start.elapsed().as_secs_f64() < budget {
        if state.placing.is_none() {
            // The first pending tile (by priority, from the back) whose settlements are placed.
            let Some(at) = state
                .pending
                .iter()
                .rposition(|&k| reservation_ready(settlements.as_deref(), rect(k), &view.grid))
            else {
                break;
            };
            let key = state.pending.remove(at);
            let reserve = settlements
                .as_deref()
                .and_then(|s| s.field_for(rect(key), &view.grid).flatten());
            let reserved = PlantField {
                settlements: reserve.as_deref(),
                ..field
            };
            state.placing = Some((key, TilePlacer::canopy(&reserved, rect(key)), reserve));
        }
        let (_, work, reserve) = state.placing.as_mut().unwrap();
        let reserved = PlantField {
            settlements: reserve.as_deref(),
            ..field
        };
        if !work.step(&reserved, 32) {
            continue;
        }
        let (key, work, _) = state.placing.take().unwrap();
        let [x, z] = rect(key).min_m;
        let anchor = DVec3::new(x, 0.0, z);
        let mut groups = BTreeMap::<u32, Crowns>::new();
        for mut tree in work.finish() {
            if !rails.allows(tree.local_m, tree.height_m) || !trees.geysers.fit_plant(&mut tree) {
                continue;
            }
            groups
                .entry(plant_tag(tree.biome, tree.era, 0))
                .or_default()
                .add(&tree, anchor);
        }
        let entities = groups
            .into_iter()
            .map(|(tag, crowns)| {
                commands
                    .spawn((
                        Mesh3d(meshes.add(crowns.mesh())),
                        MeshMaterial3d(assets.canopy.clone()),
                        MeshTag::new(tag),
                        ScatterAnchor { local_m: anchor },
                        Arriving(0.0),
                        NotShadowCaster,
                        RenderLayers::layer(TERRAIN_LAYER),
                    ))
                    .id()
            })
            .collect();
        state.tiles.insert(key, entities);
    }
}

/// Whether a crown tile over `rect` may be placed: without settlements always, otherwise once
/// every settlement tile that can reach it is placed.
fn reservation_ready(
    settlements: Option<&SettlementTiles>,
    rect: TileRect,
    grid: &Arc<RegionGrid>,
) -> bool {
    settlements.is_none_or(|s| s.placed_for(rect, grid))
}

pub(super) fn add_systems(app: &mut App) {
    app.init_resource::<Canopy>().add_systems(
        PostUpdate,
        (stream, fade_in)
            .chain()
            .after(PlantTileSystems)
            .before(RenderOriginSystems),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_tracks_sustained_gpu_load_and_recovers_slowly() {
        let mut c = RangeControl::default();
        let native = PlantTier::Native;
        assert_eq!(c.target(native), 5000.0);
        for ms in [f32::NAN, 0.0, -1.0, 200.0] {
            c.observe(ms, 16.67);
        }
        for _ in 0..29 {
            c.observe(16.0, 16.67);
        }
        assert_eq!(c.target(native), 5000.0);
        for _ in 0..30 {
            c.observe(18.0, 16.67);
        }
        assert_eq!(c.target(native), 4750.0);
        for _ in 0..150 {
            c.observe(18.0, 16.67);
        }
        assert_eq!(c.target(native), 4000.0);
        assert_eq!(c.target(PlantTier::Web), 2400.0);
        for _ in 0..90 {
            c.observe(16.0, 16.67);
        }
        for _ in 0..89 {
            c.observe(18.0, 33.33);
        }
        assert_eq!(c.target(native), 4000.0);
        c.observe(18.0, 33.33);
        assert_eq!(c.target(native), 4250.0);
        for _ in 0..360 {
            c.observe(10.0, 16.67);
        }
        assert_eq!(c.target(native), 5000.0);
    }

    #[test]
    fn crossing_a_tile_retains_overlap_and_leaving_a_region_drops_the_meshes() {
        let mut world = World::new();
        let mut state = Canopy::default();
        let range = f64::from(range_m(PlantTier::Native));
        state.request((0, 0), range, DVec2::X, &mut world.commands());
        assert_eq!(state.pending.pop(), Some((0, 0)));
        let tree = world.spawn_empty().id();
        state.tiles.insert((0, 0), vec![tree]);

        state.request((1, 0), range, DVec2::X, &mut world.commands());
        world.flush();
        assert!(world.get_entity(tree).is_ok());
        assert!(!state.pending.contains(&(0, 0)));

        state.request((40, 0), range, DVec2::X, &mut world.commands());
        world.flush();
        assert!(world.get_entity(tree).is_err());
        assert!(state.pending.iter().all(|(x, _)| *x > 30));
        let distant = world.spawn_empty().id();
        state.tiles.insert((40, 0), vec![distant]);
        state.clear(&mut world.commands());
        world.flush();
        assert!(world.get_entity(distant).is_err());
        assert!(state.pending.is_empty());
    }
}
