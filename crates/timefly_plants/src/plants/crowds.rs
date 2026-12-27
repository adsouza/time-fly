//! Plants drawn in crowds: one entity for all the plants of a (kind, LOD, material, shape) round
//! the camera, and one buffer a frame with where each stands.
//!
//! A scatter pool has an entity for each plant. In flight hundreds a frame change their LOD or
//! their tile: each is specialised, queued and taken out of its bin again. That was the largest
//! part of a slow frame over a forest with WebGPU, where the page has one thread for all of it, and
//! low over a forest one native frame in twelve took over 25 ms, which is one in 250 now.
//! WebGL2 has no storage buffers either, so even plants that stand still are culled, extracted and
//! batched every frame, and at most 23 fit in a draw.
//!
//! The tiles keep choosing what is drawn ([`PlacedPool::set`]); a crowd's pool only has no
//! entity ([`Entity::PLACEHOLDER`]). [`gather_crowds`] writes the shown tiles' plants in view to
//! [`Crowds`], the render world uploads them as a vertex buffer that steps by the instance
//! (`plants.wesl`, `PLANT_CROWD`), and [`DrawCrowd`] draws a crowd's stretch of it.
//!
//! [`PlacedPool::set`]: super::tiles::PlacedPool::set
//! [`PlacedPool::dither_level`]: super::tiles::PlacedPool::dither_level

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use bevy::camera::primitives::{Frustum, Sphere};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d};
use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::light::NotShadowCaster;
use bevy::material::labels::{DrawFunctionLabel, InternedDrawFunctionLabel};
use bevy::math::{DVec3, Vec3A};
use bevy::mesh::MeshTag;
use bevy::pbr::{
    MATERIAL_BIND_GROUP_INDEX, MainPassAlphaMaskDrawFunction, MainPassOpaqueDrawFunction,
    PreparedMaterial, PrepassAlphaMaskDrawFunction, PrepassOpaqueDepthOnlyDrawFunction,
    PrepassOpaqueDrawFunction, RenderMeshInstances, SetMaterialBindGroup, SetMeshBindGroup,
    SetMeshViewBindGroup, SetMeshViewBindingArrayBindGroup, SetPrepassViewBindGroup,
    SetPrepassViewEmptyBindGroup,
};
use bevy::prelude::*;
use bevy::render::batching::NoAutomaticBatching;
use bevy::render::erased_render_asset::{ErasedRenderAssets, prepare_erased_assets};
use bevy::render::mesh::allocator::MeshAllocator;
use bevy::render::mesh::{RenderMesh, RenderMeshBufferInfo};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_phase::{
    AddRenderCommand, DrawFunctionId, DrawFunctions, PhaseItem, RenderCommand, RenderCommandResult,
    SetItemPipeline, TrackedRenderPass,
};
use bevy::render::render_resource::{BufferUsages, RawBufferVec};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::sync_world::{MainEntity, MainEntityHashMap};
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use timefly_core::vegetation::kinds::PLANT_VARIANTS;

use super::material::PlantMaterial;
use super::tiles::{PlantAssets, PlantTiles, PoolKey, SUDDEN_LODS};
use crate::render_origin::RenderOrigin;
use crate::scene::{DrawnCopies, PlantTileSystems, PlantView, RegionCamera, TERRAIN_LAYER};

pub use timefly_materials::plants::{CrowdInstance, PLANT_CROWD_DEF, crowd_layout};

/// A crowd of one: an entity with a crowd's material that is drawn where its own transform and
/// tag say (the pipeline warm-up's stand-ins).
#[derive(Component)]
pub struct LoneCrowd;

/// All the plants of one pool key and shape.
struct Crowd {
    entity: Entity,
    /// The least sphere round its mesh, from half a plant's height up, in plant heights.
    radius: f32,
    /// This frame's plants.
    plants: Vec<CrowdInstance>,
}

/// The crowds, and this frame's plants.
#[derive(Resource, Default)]
pub struct Crowds {
    crowds: Vec<Crowd>,
    /// Where each pool key's shapes are in `crowds`.
    by_key: HashMap<PoolKey, [Option<usize>; PLANT_VARIANTS]>,
    /// The tiles placed when the crowds were last completed ([`raise_crowds`]).
    raised: u64,
    drawn: CrowdPlants,
}

/// Every plant to draw, and each crowd's stretch of them (none for a crowd out of view).
#[derive(Default)]
struct CrowdPlants {
    plants: Vec<CrowdInstance>,
    ranges: Vec<(Entity, Range<u32>)>,
}

impl CrowdPlants {
    fn add(&mut self, entity: Entity, plants: &[CrowdInstance]) {
        let start = self.plants.len() as u32;
        self.plants.extend_from_slice(plants);
        self.ranges.push((entity, start..self.plants.len() as u32));
    }
}

impl Crowds {
    /// Each crowd in view and its plants this frame.
    pub fn drawn(&self) -> impl Iterator<Item = (Entity, &[CrowdInstance])> {
        self.drawn.ranges.iter().map(|(entity, range)| {
            let range = range.start as usize..range.end as usize;
            (*entity, &self.drawn.plants[range])
        })
    }
}

/// Gives every (pool key, shape) of the placed tiles its crowd, before a plant of it shows.
fn raise_crowds(
    mut commands: Commands,
    tiles: Res<PlantTiles>,
    assets: Option<Res<PlantAssets>>,
    mut crowds: ResMut<Crowds>,
) {
    let Some(assets) = assets else { return };
    if crowds.raised == tiles.placed_count() {
        return;
    }
    let Crowds {
        crowds,
        by_key,
        raised,
        ..
    } = &mut *crowds;
    // Only the tiles placed since, or all of them after a clear.
    let from = if *raised > tiles.placed_count() {
        0
    } else {
        *raised
    };
    *raised = tiles.placed_count();
    let new = tiles.placed().filter(|t| t.order >= from);
    for pool in new.flat_map(|t| &t.pools).filter(|p| p.crowd()) {
        let shapes = by_key.entry(pool.key).or_default();
        for i in pool.instances.iter() {
            let shape = i.shape(PLANT_VARIANTS);
            if shapes[shape].is_some() {
                continue;
            }
            let (mesh, radius) = assets.crowd_mesh(&pool.key, shape);
            let material = assets.crowd_material(pool.key.kind.class(), pool.key.surface);
            let entity = commands
                .spawn((
                    Name::new("Plant crowd"),
                    DrawnCopies::default(),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    // Its plants are culled one by one, and no two crowds may share a draw.
                    NoFrustumCulling,
                    NoAutomaticBatching,
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                ))
                .id();
            shapes[shape] = Some(crowds.len());
            crowds.push(Crowd {
                entity,
                radius,
                plants: Vec::new(),
            });
        }
    }
}

/// Whether a plant of `height_m` standing at `origin` may show in `frustum`, its mesh within
/// `radius` plant heights of its middle.
fn in_view(frustum: Option<&Frustum>, origin: Vec3, height_m: f32, radius: f32) -> bool {
    let sphere = Sphere {
        center: Vec3A::from(origin + Vec3::Y * (0.5 * height_m)),
        radius: radius * height_m,
    };
    frustum.is_none_or(|f| f.intersects_sphere(&sphere, false))
}

/// Writes this frame's plants: every member of the shown tiles' sets that the region camera sees.
fn gather_crowds(
    tiles: Res<PlantTiles>,
    origin: Res<RenderOrigin>,
    view: Option<Res<PlantView>>,
    cameras: Query<&Frustum, With<RegionCamera>>,
    lone: Query<(Entity, &GlobalTransform, &MeshTag), With<LoneCrowd>>,
    mut copies: Query<&mut DrawnCopies>,
    mut crowds: ResMut<Crowds>,
) {
    let Crowds {
        crowds,
        by_key,
        raised,
        drawn,
    } = &mut *crowds;
    let frustum = cameras.iter().next();
    let eye = view.map_or(Vec3::ZERO, |v| origin.to_render(v.camera_local_m));
    let earth_radius_m = (timefly_core::globe::EARTH_RADIUS_KM * 1000.0) as f32;
    for tile in tiles.placed().filter(|t| t.shown) {
        let rect = tile.key.rect();
        if let Some(frustum) = frustum {
            let half = 0.5 * rect.size_m;
            let [y_lo, y_hi] = tile.y_bounds;
            let center_local = DVec3::new(
                rect.min_m[0] + half,
                0.5 * f64::from(y_lo + y_hi),
                rect.min_m[1] + half,
            );
            let center = origin.to_render(center_local);
            let off_xz = center.xz() - eye.xz();
            let far_xz = off_xz.length() + (half as f32) * std::f32::consts::SQRT_2;
            let drop_m = far_xz * far_xz / (2.0 * earth_radius_m);
            let sphere_center = Vec3A::new(center.x, center.y - 0.5 * drop_m, center.z);
            let half_diag = (half as f32) * std::f32::consts::SQRT_2;
            let half_y = 0.5 * (y_hi - y_lo) + 0.5 * drop_m;
            let tile_sphere = Sphere {
                center: sphere_center,
                radius: half_diag.hypot(half_y) + 16.0,
            };
            if !frustum.intersects_sphere(&tile_sphere, false) {
                continue;
            }
        }
        let corner = origin.to_render(DVec3::new(rect.min_m[0], 0.0, rect.min_m[1]));
        for pool in tile.pools.iter().filter(|p| p.crowd()) {
            let shapes = by_key.get(&pool.key).copied().unwrap_or_default();
            for i in pool.set.iter() {
                let Some(crowd) = shapes[i.shape(PLANT_VARIANTS)] else {
                    // As many tiles as before a clear hid that these are others.
                    *raised = u64::MAX;
                    continue;
                };
                let crowd = &mut crowds[crowd];
                let at = corner + i.translation;
                let Some(dither) = pool.dither_level(eye.distance(at), SUDDEN_LODS) else {
                    continue;
                };
                if in_view(frustum, at, i.scale, crowd.radius) {
                    crowd.plants.push(CrowdInstance {
                        origin: at.to_array(),
                        height_m: i.scale,
                        yaw: i.yaw,
                        tag: i.tag,
                        dither,
                    });
                }
            }
        }
    }
    drawn.plants.clear();
    drawn.ranges.clear();
    for crowd in crowds.iter_mut() {
        if let Ok(mut copies) = copies.get_mut(crowd.entity) {
            copies.set_if_neq(DrawnCopies(crowd.plants.len() as u32));
        }
        if !crowd.plants.is_empty() {
            drawn.add(crowd.entity, &crowd.plants);
            crowd.plants.clear();
        }
    }
    for (entity, transform, tag) in &lone {
        let plant = CrowdInstance {
            origin: transform.translation().to_array(),
            height_m: transform.scale().y,
            yaw: 0.0,
            tag: tag.value,
            dither: 0,
        };
        drawn.add(entity, &[plant]);
    }
}

/// The crowds' systems in the main world.
pub(super) fn add_crowd_systems(app: &mut App) {
    app.init_resource::<Crowds>().add_systems(
        PostUpdate,
        (
            raise_crowds
                .after(PlantTileSystems)
                .before(VisibilitySystems::VisibilityPropagate),
            gather_crowds
                .after(PlantTileSystems)
                .after(VisibilitySystems::UpdateFrusta),
        )
            .chain(),
    );
}

/// The crowds' upload and draw commands in the render world.
pub(super) struct CrowdDrawPlugin;

impl Plugin for CrowdDrawPlugin {
    #[tracing::instrument(name = "CrowdDrawPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<CrowdBuffer>()
            .init_resource::<CrowdMaterials>()
            .add_render_command::<Opaque3d, DrawCrowdMaterial>()
            .add_render_command::<AlphaMask3d, DrawCrowdMaterial>()
            .add_render_command::<Opaque3dPrepass, DrawCrowdPrepass>()
            .add_render_command::<AlphaMask3dPrepass, DrawCrowdPrepass>()
            .add_systems(ExtractSchedule, extract_crowds)
            .add_systems(
                Render,
                (
                    draw_as_crowds
                        .in_set(RenderSystems::PrepareAssets)
                        .after(prepare_erased_assets::<MeshMaterial3d<PlantMaterial>>),
                    upload_crowds.in_set(RenderSystems::PrepareResources),
                ),
            );
    }
}

/// This frame's plants on the graphics card.
#[derive(Resource)]
struct CrowdBuffer {
    plants: RawBufferVec<CrowdInstance>,
    ranges: MainEntityHashMap<Range<u32>>,
    dirty: bool,
}

impl Default for CrowdBuffer {
    fn default() -> Self {
        CrowdBuffer {
            plants: RawBufferVec::new(BufferUsages::VERTEX),
            ranges: Default::default(),
            dirty: false,
        }
    }
}

/// The materials whose plants are drawn in crowds.
#[derive(Resource, Default)]
struct CrowdMaterials(Vec<AssetId<PlantMaterial>>);

fn extract_crowds(
    crowds: Extract<Option<Res<Crowds>>>,
    materials: Extract<Res<Assets<PlantMaterial>>>,
    mut buffer: ResMut<CrowdBuffer>,
    mut ids: ResMut<CrowdMaterials>,
) {
    let crowd = materials.iter().filter(|(_, m)| m.extension.crowd);
    ids.0.clear();
    ids.0.extend(crowd.map(|(id, _)| id));
    let Some(crowds) = crowds.as_deref() else {
        if !buffer.plants.is_empty() || !buffer.ranges.is_empty() {
            buffer.plants.clear();
            buffer.ranges.clear();
            buffer.dirty = true;
        }
        return;
    };
    let same_plants = buffer.plants.values() == crowds.drawn.plants.as_slice();
    let same_ranges = buffer.ranges.len() == crowds.drawn.ranges.len()
        && crowds
            .drawn
            .ranges
            .iter()
            .all(|(e, r)| buffer.ranges.get(&MainEntity::from(*e)) == Some(r));
    if same_plants && same_ranges {
        buffer.dirty = false;
        return;
    }
    buffer.plants.clear();
    buffer.ranges.clear();
    buffer.plants.extend(crowds.drawn.plants.iter().copied());
    let ranges = crowds.drawn.ranges.iter().cloned();
    buffer
        .ranges
        .extend(ranges.map(|(entity, range)| (MainEntity::from(entity), range)));
    buffer.dirty = true;
}

fn upload_crowds(
    mut buffer: ResMut<CrowdBuffer>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    if buffer.dirty || (buffer.plants.buffer().is_none() && !buffer.plants.is_empty()) {
        buffer.plants.write_buffer(&device, &queue);
        buffer.dirty = false;
    }
}

/// Gives the crowds' materials their own draw commands. Bevy prepares a material anew, with its
/// own commands, whenever it changes.
fn draw_as_crowds(
    ids: Res<CrowdMaterials>,
    mut materials: ResMut<ErasedRenderAssets<PreparedMaterial>>,
    opaque: Res<DrawFunctions<Opaque3d>>,
    masked: Res<DrawFunctions<AlphaMask3d>>,
    opaque_prepass: Res<DrawFunctions<Opaque3dPrepass>>,
    masked_prepass: Res<DrawFunctions<AlphaMask3dPrepass>>,
) {
    let prepass = opaque_prepass.read().id::<DrawCrowdPrepass>();
    let ours = [
        (
            MainPassOpaqueDrawFunction.intern(),
            opaque.read().id::<DrawCrowdMaterial>(),
        ),
        (
            MainPassAlphaMaskDrawFunction.intern(),
            masked.read().id::<DrawCrowdMaterial>(),
        ),
        (PrepassOpaqueDrawFunction.intern(), prepass),
        (PrepassOpaqueDepthOnlyDrawFunction.intern(), prepass),
        (
            PrepassAlphaMaskDrawFunction.intern(),
            masked_prepass.read().id::<DrawCrowdPrepass>(),
        ),
    ];
    for id in &ids.0 {
        let Some(material) = materials.get_mut(*id) else {
            continue;
        };
        let drawn_so = |functions: &[(InternedDrawFunctionLabel, DrawFunctionId)]| {
            ours.iter().all(|f| functions.contains(f))
        };
        if drawn_so(&material.properties.draw_functions) {
            continue;
        }
        // Just prepared: nothing else holds it yet.
        let Some(properties) = Arc::get_mut(&mut material.properties) else {
            error_once!("a plant material was taken before its crowds' draw commands were set");
            continue;
        };
        for (label, function) in &mut properties.draw_functions {
            if let Some((_, crowd)) = ours.iter().find(|(ours, _)| ours == label) {
                *function = *crowd;
            }
        }
    }
}

type DrawCrowdMaterial = (
    SkipEmptyCrowd,
    SetItemPipeline,
    SetMeshViewBindGroup<0>,
    SetMeshViewBindingArrayBindGroup<1>,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<MATERIAL_BIND_GROUP_INDEX>,
    DrawCrowd,
);

type DrawCrowdPrepass = (
    SkipEmptyCrowd,
    SetItemPipeline,
    SetPrepassViewBindGroup<0>,
    SetPrepassViewEmptyBindGroup<1>,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<MATERIAL_BIND_GROUP_INDEX>,
    DrawCrowd,
);

/// Ends a crowd's draw before anything is bound where none of its plants is in view.
struct SkipEmptyCrowd;

impl<P: PhaseItem> RenderCommand<P> for SkipEmptyCrowd {
    type Param = SRes<CrowdBuffer>;
    type ViewQuery = ();
    type ItemQuery = ();

    fn render<'w>(
        item: &P,
        _view: (),
        _entity: Option<()>,
        crowds: SystemParamItem<'w, '_, Self::Param>,
        _pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        if crowds.ranges.contains_key(&item.main_entity()) {
            RenderCommandResult::Success
        } else {
            RenderCommandResult::Skip
        }
    }
}

/// Bevy's `DrawMesh` for a crowd: its mesh once for each of its plants.
struct DrawCrowd;

impl<P: PhaseItem> RenderCommand<P> for DrawCrowd {
    type Param = (
        SRes<CrowdBuffer>,
        SRes<RenderAssets<RenderMesh>>,
        SRes<RenderMeshInstances>,
        SRes<MeshAllocator>,
    );
    type ViewQuery = ();
    type ItemQuery = ();

    fn render<'w>(
        item: &P,
        _view: (),
        _entity: Option<()>,
        (crowds, meshes, mesh_instances, allocator): SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let (crowds, allocator) = (crowds.into_inner(), allocator.into_inner());
        let Some(id) = mesh_instances.mesh_asset_id(item.main_entity()) else {
            return RenderCommandResult::Skip;
        };
        let (Some(range), Some(plants), Some(mesh), Some(corners), Some(indices)) = (
            crowds.ranges.get(&item.main_entity()),
            crowds.plants.buffer(),
            meshes.into_inner().get(id),
            allocator.mesh_vertex_slice(&id),
            allocator.mesh_index_slice(&id),
        ) else {
            return RenderCommandResult::Skip;
        };
        let RenderMeshBufferInfo::Indexed {
            index_format,
            count,
        } = &mesh.buffer_info
        else {
            return RenderCommandResult::Skip;
        };
        let bytes = |plant: u32| u64::from(plant) * size_of::<CrowdInstance>() as u64;
        pass.set_vertex_buffer(0, corners.buffer.slice(..));
        pass.set_vertex_buffer(1, plants.slice(bytes(range.start)..bytes(range.end)));
        pass.set_index_buffer(indices.buffer.slice(..), *index_format);
        pass.draw_indexed(
            indices.range.start..indices.range.start + count,
            corners.range.start as i32,
            0..range.len() as u32,
        );
        RenderCommandResult::Success
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bevy::camera::visibility::VisibilityPlugin;
    use bevy::math::DVec2;
    use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::region::biome::BiomeClass;

    use super::*;
    use crate::plants::material::PLANT_VERTEX_ATTRIBUTES;
    use crate::plants::tiles::PlantSettings;
    use crate::plants::tiles::tests::{enter, finland, place_camera, plant_app, settle};
    use crate::region::GenMode;
    use crate::scatter::{ScatterPool, ScatterSlot};
    use crate::scene::{PlantTier, plant_range_scaled};

    /// A boreal wood drawn in crowds, seen from 30 m over it.
    fn wood() -> App {
        let mut app = plant_app(GenMode::Parallel);
        app.insert_resource(PlantSettings {
            tier: PlantTier::Web,
            crowds: true,
            ..default()
        });
        add_crowd_systems(&mut app);
        enter(&mut app, &finland(YearsBp(0.0), BiomeClass::Boreal));
        place_camera(&mut app, 0.0, 0.0, 30.0, DVec2::NEG_Y);
        settle(&mut app, 400);
        app
    }

    /// The plants drawn, by tag, place and height to the bit, with how often.
    fn drawn(app: &App) -> BTreeMap<(u32, [u32; 3], u32), usize> {
        let mut out = BTreeMap::new();
        for p in app.world().resource::<Crowds>().drawn().flat_map(|c| c.1) {
            let key = (p.tag, p.origin.map(f32::to_bits), p.height_m.to_bits());
            *out.entry(key).or_default() += 1;
        }
        out
    }

    /// The same of the shown tiles' sets, those that Bevy would show at their LOD's range.
    fn wanted(app: &App) -> BTreeMap<(u32, [u32; 3], u32), usize> {
        let origin = app.world().resource::<RenderOrigin>();
        let mut out = BTreeMap::new();
        let tiles = app.world().resource::<PlantTiles>();
        let eye = origin.to_render(app.world().resource::<PlantView>().camera_local_m);
        for t in tiles.placed().filter(|t| t.shown) {
            let [x, z] = t.key.rect().min_m;
            let corner = origin.to_render(DVec3::new(x, 0.0, z));
            for pool in t.pools.iter().filter(|p| p.crowd()) {
                let range = plant_range_scaled(PlantTier::Web, t.key.class, pool.key.lod, 1.0);
                let range = range.visibility_range();
                for i in &*pool.set {
                    let at = corner + i.translation;
                    if range.is_visible_at_all(eye.distance(at)) {
                        let at = at.to_array().map(f32::to_bits);
                        *out.entry((i.tag, at, i.scale.to_bits())).or_default() += 1;
                    }
                }
            }
        }
        out
    }

    #[test]
    fn crowds_draw_every_plant_of_the_sets_without_an_entity_each() {
        let mut app = wood();
        let plants = drawn(&app);
        assert!(plants.len() > 500, "{} plants", plants.len());
        assert_eq!(plants, wanted(&app));
        // A plant in the band between two LODs is drawn in both, its fades those of one plant.
        let mut fading: HashMap<_, Vec<i32>> = HashMap::new();
        for p in app.world().resource::<Crowds>().drawn().flat_map(|c| c.1) {
            let at = p.origin.map(f32::to_bits);
            fading.entry((p.tag, at)).or_default().push(p.dither);
        }
        let ins = |l: &[i32]| l.iter().filter(|&&l| l < 0).count();
        let outs = |l: &[i32]| l.iter().filter(|&&l| l > 0).count();
        let crossing = fading.values().filter(|l| ins(l) > 0 && outs(l) > 0);
        let crossing: Vec<_> = crossing.collect();
        assert!(crossing.len() > 5, "{} between two LODs", crossing.len());
        for levels in crossing {
            let out = levels.iter().find(|&&l| l > 0).unwrap();
            assert!(
                levels.iter().all(|l| l == out || *l == out - 16),
                "{levels:?}"
            );
        }
        let world = app.world_mut();
        let mut pools = world.query::<&ScatterPool<PlantMaterial>>();
        assert_eq!(pools.iter(world).count(), 0);
        let boulders: usize = world
            .query::<&ScatterPool<crate::scatter::ScatterMaterial>>()
            .iter(world)
            .map(|p| p.slots().len())
            .sum();
        assert_eq!(world.query::<&ScatterSlot>().iter(world).count(), boulders);

        // Each crowd's plants are of its mesh's shape and its material's surface.
        let assets = app.world().resource::<PlantAssets>();
        let crowds = app.world().resource::<Crowds>();
        let mut seen = 0;
        for (key, shapes) in &crowds.by_key {
            for (shape, crowd) in shapes.iter().enumerate() {
                let Some(crowd) = crowd.map(|i| &crowds.crowds[i]) else {
                    continue;
                };
                let entity = app.world().entity(crowd.entity);
                let plants = crowds.drawn().find(|(e, _)| *e == crowd.entity);
                let plants = plants.map_or(0, |(_, plants)| plants.len() as u32);
                assert_eq!(entity.get(), Some(&DrawnCopies(plants)));
                let mesh = &entity.get::<Mesh3d>().unwrap().0;
                assert_eq!(mesh, assets.crowd_mesh(key, shape).0);
                let material = &entity.get::<MeshMaterial3d<PlantMaterial>>().unwrap().0;
                let material = app
                    .world()
                    .resource::<Assets<PlantMaterial>>()
                    .get(material);
                let extension = &material.unwrap().extension;
                assert!(extension.crowd && extension.surface == key.surface);
                for (_, plants) in crowds.drawn().filter(|(e, _)| *e == crowd.entity) {
                    seen += plants.len();
                    let shape_of = |p: &CrowdInstance| {
                        crate::scatter::ScatterInstance {
                            translation: Vec3::ZERO,
                            scale: 1.0,
                            yaw: 0.0,
                            tag: p.tag,
                        }
                        .shape(PLANT_VARIANTS)
                    };
                    assert!(plants.iter().all(|p| shape_of(p) == shape));
                }
            }
        }
        assert_eq!(seen, plants.values().sum::<usize>());
    }

    #[test]
    fn crowds_follow_a_flight_and_a_new_region() {
        let mut app = wood();
        for step in 1..=20 {
            place_camera(&mut app, 0.0, -12.0 * f64::from(step), 30.0, DVec2::NEG_Y);
            app.update();
            assert_eq!(drawn(&app), wanted(&app), "step {step}");
        }
        enter(
            &mut app,
            &finland(YearsBp(0.0), BiomeClass::TemperateBroadleaf),
        );
        settle(&mut app, 400);
        let plants = drawn(&app);
        assert!(!plants.is_empty());
        assert_eq!(plants, wanted(&app));
    }

    #[test]
    fn only_plants_in_view_are_drawn() {
        let mut app = wood();
        let all: usize = drawn(&app).values().sum();
        // Looking north: the half space of z below the camera's.
        let world = app.world_mut();
        let mut q = world.query_filtered::<(Entity, &Transform), With<RegionCamera>>();
        let (camera, at) = q.single(world).map(|(e, t)| (e, t.translation)).unwrap();
        let ahead = bevy::shape::HalfSpace::new(Vec4::new(0.0, 0.0, -1.0, at.z));
        world
            .entity_mut(camera)
            .insert(Frustum(bevy::shape::ViewFrustum {
                half_spaces: [ahead; 6],
            }));
        app.update();
        let crowds = app.world().resource::<Crowds>();
        let seen: Vec<_> = crowds.drawn().flat_map(|c| c.1).collect();
        assert!(
            seen.len() * 4 > all && seen.len() * 4 < 3 * all,
            "{} of {all}",
            seen.len()
        );
        assert!(seen.iter().all(|p| p.origin[2] < at.z + 3.0 * p.height_m));
    }

    #[test]
    fn a_lone_crowd_stands_where_its_entity_does() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            VisibilityPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .init_resource::<PlantTiles>();
        crate::render_origin::add_render_origin(&mut app);
        add_crowd_systems(&mut app);
        let at = Transform::from_xyz(1.0, 2.0, 3.0).with_scale(Vec3::splat(4.0));
        let e = app.world_mut().spawn((at, MeshTag::new(7), LoneCrowd)).id();
        app.update();
        let crowds = app.world().resource::<Crowds>();
        let plant = CrowdInstance {
            origin: [1.0, 2.0, 3.0],
            height_m: 4.0,
            yaw: 0.0,
            tag: 7,
            dither: 0,
        };
        assert_eq!(crowds.drawn().collect::<Vec<_>>(), [(e, &[plant][..])]);
    }

    #[test]
    fn the_instance_buffer_has_a_plants_bytes_and_locations_of_its_own() {
        use bevy::render::render_resource::VertexStepMode;
        let layout = crowd_layout();
        assert_eq!(layout.array_stride, 28);
        assert_eq!(layout.step_mode, VertexStepMode::Instance);
        for a in &layout.attributes {
            assert!(a.offset + a.format.size() <= layout.array_stride);
            assert!(
                PLANT_VERTEX_ATTRIBUTES
                    .iter()
                    .all(|(_, at)| *at != a.shader_location)
            );
        }
    }

    #[test]
    fn extract_crowds_tracks_materials_and_dirty_flag() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy::render::MainWorld;
        let run = |main: &mut World, render: &mut World| {
            let mut mw = MainWorld::default();
            std::mem::swap(&mut *mw, main);
            render.insert_resource(mw);
            render.run_system_once(extract_crowds).unwrap();
            let mut mw = render.remove_resource::<MainWorld>().unwrap();
            std::mem::swap(&mut *mw, main);
        };
        let mut main = World::new();
        let mut mats = Assets::<PlantMaterial>::default();
        let mut crowd_mat = super::super::material::plant_material(
            &Handle::default(),
            timefly_materials::plants::PlantSurface::Solid,
        );
        crowd_mat.extension.crowd = true;
        let plain_mat = super::super::material::plant_material(
            &Handle::default(),
            timefly_materials::plants::PlantSurface::Solid,
        );
        let crowd_id = mats.add(crowd_mat).id();
        let _plain_id = mats.add(plain_mat).id();
        main.insert_resource(mats);
        let mut crowds = Crowds::default();
        crowds.drawn.add(
            Entity::from_bits(7),
            &[CrowdInstance {
                origin: [1.0, 2.0, 3.0],
                height_m: 4.0,
                yaw: 0.0,
                tag: 9,
                dither: 0,
            }],
        );
        main.insert_resource(crowds);

        let mut render = World::new();
        render.init_resource::<CrowdBuffer>();
        render.init_resource::<CrowdMaterials>();

        run(&mut main, &mut render);
        assert_eq!(render.resource::<CrowdMaterials>().0, vec![crowd_id]);
        assert!(render.resource::<CrowdBuffer>().dirty);
        assert_eq!(render.resource::<CrowdBuffer>().plants.len(), 1);
        assert_eq!(render.resource::<CrowdBuffer>().ranges.len(), 1);

        run(&mut main, &mut render);
        assert!(!render.resource::<CrowdBuffer>().dirty);

        main.remove_resource::<Crowds>();
        run(&mut main, &mut render);
        let buf = render.resource::<CrowdBuffer>();
        assert!(buf.dirty);
        assert!(buf.plants.is_empty());
        assert!(buf.ranges.is_empty());
    }
}
