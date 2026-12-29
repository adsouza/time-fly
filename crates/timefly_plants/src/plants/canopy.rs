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
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::nearby_height_bound_m;
use timefly_core::vegetation::kinds::PlantKind;
use timefly_core::vegetation::lattice::TileRect;
use timefly_core::vegetation::place::{Plant, PlantField, TilePlacer};

use super::material::{LEAF_CHERRY, LEAF_JACARANDA, LEAF_LARCH, PlantPart, plant_vertex_colour};
use super::meshes::fruit_leaves;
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
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Crowns {
    fn add(&mut self, plant: &Plant, anchor: DVec3) {
        // One five-sided crown, narrower and deeper for conifers. Its radius fits inside
        // the half-height allowance that placement uses at river banks.
        let (radius, shoulder, bottom) = match plant.kind {
            PlantKind::ConiferTree | PlantKind::GiantClubmoss => (0.27, 0.45, 0.26),
            // A larch's open cone, narrower and starting higher.
            PlantKind::Larch => (0.2, 0.5, 0.34),
            // A giant's broad, flat crown above the rest, on a bare trunk.
            PlantKind::ButtressTree => (0.45, 0.82, 0.58),
            PlantKind::DatePalm => (0.36, 0.88, 0.64),
            PlantKind::Palm | PlantKind::TreeFern | PlantKind::GiantHorsetail => (0.36, 0.88, 0.64),
            // A cherry's crown and a jacaranda's spread low and wide.
            PlantKind::CherryTree | PlantKind::Jacaranda => (0.52, 0.66, 0.3),
            // A citrus tree's round crown comes almost to the ground.
            PlantKind::Citrus => (0.44, 0.6, 0.16),
            _ => (0.48, 0.73, 0.36),
        };
        let base = (plant.local_m - anchor).as_vec3();
        let h = plant.height_m;
        let first = self.positions.len() as u32;
        // A larch's crown in its needles' colour, a cherry's and a jacaranda's in flower, as their near
        // meshes.
        let mut colour = plant_vertex_colour(PlantPart::Leaf, 0.0, false);
        match plant.kind {
            PlantKind::Larch => colour[3] = LEAF_LARCH,
            PlantKind::CherryTree => colour[3] = LEAF_CHERRY,
            PlantKind::Jacaranda => colour[3] = LEAF_JACARANDA,
            kind => {
                if let Some(tone) = fruit_leaves(kind) {
                    colour[3] = tone;
                }
            }
        }
        let mut vertex = |offset: Vec3, normal: Vec3| {
            self.positions.push((base + offset * h).to_array());
            self.normals.push(normal.to_array());
            self.colours.push(colour);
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
        // A tapered three-sided trunk connects the crown to the ground from
        // every heading. Its tip ends inside the crown (Angkor's floating palms).
        let trunk = self.positions.len() as u32;
        let bark = plant_vertex_colour(PlantPart::Bark, 0., false);
        self.positions
            .push((base + Vec3::Y * (shoulder * h)).to_array());
        self.normals.push(Vec3::Y.to_array());
        self.colours.push(bark);
        for i in 0..3 {
            let angle = plant.yaw + std::f32::consts::TAU * i as f32 / 3.;
            let side = Vec3::new(angle.cos(), 0., angle.sin());
            self.positions.push((base + side * (0.04 * h)).to_array());
            self.normals.push(side.to_array());
            self.colours.push(bark);
            self.indices
                .extend([trunk, trunk + 1 + (i + 1) % 3, trunk + 1 + i]);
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
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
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

    /// Drops everything once no region (or another region's plants) is in view.
    fn leave(&mut self, commands: &mut Commands) {
        if self.grid.take().is_some() {
            self.clear(commands);
            self.centre = None;
        }
    }

    /// Starts over, range control included, when the view's region is a new one.
    fn follow(&mut self, grid: &Arc<RegionGrid>, commands: &mut Commands) {
        if self.grid.as_ref().is_none_or(|g| !Arc::ptr_eq(g, grid)) {
            self.clear(commands);
            self.centre = None;
            self.control = RangeControl::default();
            self.grid = Some(grid.clone());
        }
    }

    /// Follows the camera at `range` (m): re-lists the tiles when the camera's tile or the
    /// range changes. False, with every crown dropped, while the camera is too far above the
    /// highest ground in range for any crown to show.
    fn track(&mut self, view: &PlantView, range: f64, commands: &mut Commands) -> bool {
        let cam = view.camera_local_m;
        let centre = (
            (cam.x / TILE_M).floor() as i32,
            (cam.z / TILE_M).floor() as i32,
        );
        let moved = self.centre != Some(centre) || self.requested_m != range;
        if moved {
            let [x, z] = rect(centre).min_m;
            self.upper_m = f64::from(nearby_height_bound_m(
                &view.grid,
                x + TILE_M / 2.0,
                z + TILE_M / 2.0,
                range + TILE_M,
            )) + 100.0;
            self.centre = Some(centre);
            self.requested_m = range;
        }
        if cam.y - self.upper_m > range + TILE_M {
            if self.active {
                self.clear(commands);
            }
            return false;
        }
        if moved || !self.active {
            self.request(centre, range, view.heading, commands);
            self.active = true;
        }
        true
    }

    /// Starts placing the first pending tile (by priority, from the back) whose settlements
    /// are placed, with their reservation. False when no pending tile is ready.
    fn start_next(
        &mut self,
        settlements: Option<&SettlementTiles>,
        field: PlantField,
        grid: &Arc<RegionGrid>,
    ) -> bool {
        let Some(at) = self
            .pending
            .iter()
            .rposition(|&k| reservation_ready(settlements, rect(k), grid))
        else {
            return false;
        };
        let key = self.pending.remove(at);
        let reserve = settlements.and_then(|s| s.field_for(rect(key), grid).flatten());
        let reserved = PlantField {
            settlements: reserve.as_deref(),
            ..field
        };
        self.placing = Some((key, TilePlacer::canopy(&reserved, rect(key)), reserve));
        true
    }

    /// Places 32 more cells of the tile being placed: its key and trees once it is done.
    fn step(&mut self, field: PlantField) -> Option<(Key, Vec<Plant>)> {
        let (_, work, reserve) = self.placing.as_mut()?;
        let reserved = PlantField {
            settlements: reserve.as_deref(),
            ..field
        };
        if !work.step(&reserved, 32) {
            return None;
        }
        let (key, work, _) = self.placing.take()?;
        Some((key, work.finish()))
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
    let state = &mut *state;
    let view = view
        .as_deref()
        .filter(|v| trees.grid.as_ref().is_some_and(|g| Arc::ptr_eq(g, &v.grid)));
    let Some(view) = view else {
        state.leave(&mut commands);
        return;
    };
    let Some(assets) = assets else { return };
    state.follow(&view.grid, &mut commands);
    if !vegetation_era(view.grid.spec.snapshot).has_forests() {
        return;
    }
    if settings.tier == PlantTier::Native {
        for frame in samples {
            state.control.observe(frame.ms, budget.ms);
        }
    }
    let target = state.control.target(settings.tier);
    ease_range(&mut materials, &assets.canopy, target, time.delta_secs());
    if !state.track(view, f64::from(target), &mut commands) {
        return;
    }
    let Some(rails) = &trees.rail_clearance else {
        return;
    };
    let field = PlantField::new(&view.grid, view.settings);
    let start = Instant::now();
    // Budget the sampled cells as well as tile starts on both native and web.
    let budget_s = if settings.tier == PlantTier::Web {
        0.0004
    } else {
        0.001
    };
    while start.elapsed().as_secs_f64() < budget_s {
        if state.placing.is_none() && !state.start_next(settlements.as_deref(), field, &view.grid) {
            break;
        }
        let Some((key, plants)) = state.step(field) else {
            continue;
        };
        let groups = group_crowns(plants, rect(key), |tree| {
            rails.allows(tree.local_m, tree.height_m) && trees.geysers.fit_plant(tree)
        });
        let entities = spawn_crowns(
            &mut commands,
            &mut meshes,
            &assets.canopy,
            rect(key),
            groups,
        );
        state.tiles.insert(key, entities);
    }
}

/// Eases the canopy shader's range toward `target` (m) at 500 m/s, without rebuilding the tile
/// queue every frame: the outer ring is prefetched.
fn ease_range(
    materials: &mut Assets<super::PlantMaterial>,
    canopy: &Handle<super::PlantMaterial>,
    target: f32,
    delta_s: f32,
) {
    let Some(current) = materials.get(canopy).map(|m| m.extension.look.far.w) else {
        return;
    };
    if current == target {
        return;
    }
    let limit = 500.0 * delta_s.min(0.1);
    if let Some(mut material) = materials.get_mut(canopy) {
        material.extension.look.far.w = current + (target - current).clamp(-limit, limit);
    }
}

/// The crowns of a finished tile at `rect` that `keep` lets stand (it may also fit them), one
/// group per plant tag, placed from the tile's corner.
fn group_crowns(
    plants: Vec<Plant>,
    rect: TileRect,
    mut keep: impl FnMut(&mut Plant) -> bool,
) -> BTreeMap<u32, Crowns> {
    let anchor = tile_anchor(rect);
    let mut groups = BTreeMap::<u32, Crowns>::new();
    for mut tree in plants {
        if keep(&mut tree) {
            groups
                .entry(plant_tag(tree.biome, tree.era, 0))
                .or_default()
                .add(&tree, anchor);
        }
    }
    groups
}

/// The tile's corner, where its crowns' meshes are anchored.
fn tile_anchor(rect: TileRect) -> DVec3 {
    let [x, z] = rect.min_m;
    DVec3::new(x, 0.0, z)
}

/// One fading-in mesh entity per crown group of the tile at `rect`.
fn spawn_crowns(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<super::PlantMaterial>,
    rect: TileRect,
    groups: BTreeMap<u32, Crowns>,
) -> Vec<Entity> {
    let anchor = tile_anchor(rect);
    groups
        .into_iter()
        .map(|(tag, crowns)| {
            commands
                .spawn((
                    Mesh3d(meshes.add(crowns.mesh())),
                    MeshMaterial3d(material.clone()),
                    MeshTag::new(tag),
                    ScatterAnchor { local_m: anchor },
                    Arriving(0.0),
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                ))
                .id()
        })
        .collect()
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
    fn a_distant_palm_has_a_trunk_from_ground_into_the_crown() {
        use timefly_core::region::biome::{BiomeClass, VegetationEra};
        let palm = Plant {
            kind: PlantKind::Palm,
            local_m: DVec3::new(4., 12., 9.),
            height_m: 20.,
            yaw: 0.7,
            seed: 9,
            biome: BiomeClass::TemperateBroadleaf,
            era: VegetationEra::Modern,
        };
        let mut mesh = Crowns::default();
        mesh.add(&palm, DVec3::new(3., 10., 4.));
        let bark = plant_vertex_colour(PlantPart::Bark, 0., false);
        let (triangles, remainder) = mesh.indices.as_chunks::<3>();
        assert!(remainder.is_empty());
        let trunks = triangles
            .iter()
            .filter(|face| face.iter().all(|&i| mesh.colours[i as usize] == bark));
        assert_eq!(trunks.clone().count(), 3);
        for face in trunks {
            let mut heights = face.iter().map(|&i| mesh.positions[i as usize][1]);
            assert!(heights.clone().any(|y| y == 2.));
            assert!(heights.any(|y| y > 2. + 0.64 * palm.height_m));
        }
    }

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

    /// The system end to end in a headless app: crowns over a boreal region near the camera,
    /// the range easing down under GPU load, none from far above, and nothing once the region
    /// is gone.
    #[test]
    fn stream_places_crowns_round_the_camera_and_drops_them_from_above_or_out_of_region() {
        use crate::diagnostics::gpu_time::GpuBenchmarkScope;
        use crate::plants::tiles::tests::{enter, finland, place_camera, plant_app};
        use crate::region::ActiveRegion;
        use crate::region::GenMode;
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        use timefly_core::deep_time::YearsBp;
        use timefly_core::region::biome::BiomeClass;

        let mut app = plant_app(GenMode::Parallel);
        add_systems(&mut app);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
            16_667,
        )));
        let grid = finland(YearsBp(0.0), BiomeClass::Boreal);
        enter(&mut app, &grid);
        place_camera(&mut app, 0.0, 0.0, 300.0, DVec2::NEG_Y);
        let mut frames = 0;
        while app.world().resource::<Canopy>().tiles.is_empty() {
            frames += 1;
            assert!(frames < 20_000, "no crown tile placed");
            app.update();
        }
        let canopy = app.world().resource::<Canopy>();
        assert!(canopy.active);
        assert_eq!(canopy.centre, Some((0, 0)));
        let (&key, entities) = canopy.tiles.iter().next().unwrap();
        assert!(!entities.is_empty());
        let first = entities.clone();
        let anchor = tile_anchor(rect(key));
        let material = app.world().resource::<PlantAssets>().canopy.clone();
        for &e in &first {
            let crown = app.world().entity(e);
            assert_eq!(crown.get::<ScatterAnchor>().unwrap().local_m, anchor);
            assert_eq!(
                crown
                    .get::<MeshMaterial3d<super::super::PlantMaterial>>()
                    .unwrap()
                    .0,
                material
            );
            let mesh = &crown.get::<Mesh3d>().unwrap().0;
            assert!(
                app.world()
                    .resource::<Assets<Mesh>>()
                    .get(mesh)
                    .unwrap()
                    .count_vertices()
                    >= 7
            );
        }

        // Sustained GPU load lowers the range by a step; the shader eases to it.
        let far = |app: &App| {
            let assets = app
                .world()
                .resource::<Assets<super::super::PlantMaterial>>();
            assets.get(&material).unwrap().extension.look.far.w
        };
        assert_eq!(far(&app), 5_000.0);
        for frame in 0..30 {
            app.world_mut().write_message(GpuFrameMeasured {
                frame,
                scope: GpuBenchmarkScope::Unmeasured,
                ms: 40.0,
            });
        }
        app.update();
        let eased = far(&app);
        assert!(eased < 5_000.0 && eased > 4_750.0, "{eased}");
        for _ in 0..60 {
            app.update();
        }
        assert_eq!(far(&app), 4_750.0);
        assert_eq!(app.world().resource::<Canopy>().requested_m, 4_750.0);

        // Far above the ground: every crown goes.
        place_camera(&mut app, 0.0, 0.0, 30_000.0, DVec2::NEG_Y);
        app.update();
        app.update();
        let canopy = app.world().resource::<Canopy>();
        assert!(!canopy.active && canopy.tiles.is_empty() && canopy.pending.is_empty());
        assert!(first.iter().all(|&e| app.world().get_entity(e).is_err()));

        // Leaving the region forgets it.
        app.world_mut().remove_resource::<ActiveRegion>();
        for _ in 0..4 {
            app.update();
        }
        assert!(app.world().resource::<Canopy>().grid.is_none());
    }
}
