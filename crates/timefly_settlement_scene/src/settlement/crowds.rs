//! Block-tier settlements drawn in crowds: one entity per `(mesh, crowd_material)` pair and one
//! vertex-instance buffer a frame with where each visible block stands.
//!
//! Mirror of [`crate::plants::crowds`]: `apply_caps` tracks block-tier membership in
//! `ShownTile::block` (storing `Entity::PLACEHOLDER` without spawning per-building ECS entities)
//! when [`super::SettlementSettings::block_crowds`] is enabled. [`gather_building_crowds`] performs
//! coarse per-tile sphere frustum culling, per-building frustum culling, `VisibilityRange` dither
//! calculation, `StreetBlock` near/distant mesh selection, and optional platform emission.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use bevy::camera::primitives::{Frustum, Sphere};
use bevy::camera::visibility::{
    NoFrustumCulling, RenderLayers, VisibilityRange, VisibilitySystems,
};
use bevy::core_pipeline::core_3d::Opaque3d;
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::SRes;
use bevy::light::NotShadowCaster;
use bevy::material::labels::{DrawFunctionLabel, InternedDrawFunctionLabel};
use bevy::math::{DVec3, Vec3A};
use bevy::mesh::MeshTag;
use bevy::pbr::{
    MATERIAL_BIND_GROUP_INDEX, MainPassOpaqueDrawFunction, PreparedMaterial, RenderMeshInstances,
    SetMaterialBindGroup, SetMeshBindGroup, SetMeshViewBindGroup, SetMeshViewBindingArrayBindGroup,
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
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::layout::MATERIAL_BAKED_BRICK;

use super::finishes::Finish;
use super::material::{SettlementMaterial, building_tag};
use super::meshes::{MESHES, ROUND_BLOCK_MESHES, balconies, building_transform};
use super::pools::{SettlementAssets, keeps_its_form, platform_transform, street_block_of};
use super::tiles::{
    Band, STREET_BLOCK_DETAIL_M, SettlementSettings, SettlementTileSystems, SettlementTiles,
    tier_ranges_scaled,
};
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::{
    DrawnCopies, ModelLodScale, PlantView, RegionCamera, SUDDEN_LODS, TERRAIN_LAYER,
};
use timefly_settlement::reach::SETTLEMENT_TILE_M;
use timefly_settlement::tiles::{PlacedBuilding, PlatformFace};

pub use timefly_materials::settlement::{BuildingCrowdInstance, building_crowd_layout};

/// A crowd of one: an entity with a crowd `SettlementMaterial` drawn where its own `Transform`
/// and `MeshTag` say (the pipeline warm-up's stand-in).
#[derive(Component)]
pub struct LoneBuildingCrowd;

struct CrowdBatch {
    entity: Entity,
    instances: Vec<BuildingCrowdInstance>,
}

#[derive(Default)]
struct DrawnBuildingCrowds {
    instances: Vec<BuildingCrowdInstance>,
    ranges: Vec<(Entity, Range<u32>)>,
}

impl DrawnBuildingCrowds {
    fn add(&mut self, entity: Entity, instances: &[BuildingCrowdInstance]) {
        let start = self.instances.len() as u32;
        self.instances.extend_from_slice(instances);
        self.ranges
            .push((entity, start..self.instances.len() as u32));
    }
}

/// Block-tier building crowds and this frame's packed instance list.
#[derive(Resource, Default)]
pub struct BuildingCrowds {
    by_pair: HashMap<(AssetId<Mesh>, AssetId<SettlementMaterial>), CrowdBatch>,
    generation: u64,
    drawn: DrawnBuildingCrowds,
}

impl BuildingCrowds {
    /// Each visible batch entity and its instances this frame.
    #[cfg(test)]
    pub fn drawn(&self) -> impl Iterator<Item = (Entity, &[BuildingCrowdInstance])> {
        self.drawn.ranges.iter().map(|(entity, range)| {
            let range = range.start as usize..range.end as usize;
            (*entity, &self.drawn.instances[range])
        })
    }

    fn clear_batches(&mut self, commands: &mut Commands) {
        for (_, batch) in self.by_pair.drain() {
            commands.entity(batch.entity).despawn();
        }
        self.drawn.instances.clear();
        self.drawn.ranges.clear();
    }
}

/// Bevy's visibility-range dither level for a building at `distance_m`, matching
/// `PlacedPool::dither_level` (`-16..=-1` fading in, `0` whole, `1..=16` fading out, `None` out
/// of range).
#[cfg(test)]
pub(super) fn dither_level(range: &VisibilityRange, distance_m: f32, sudden: bool) -> Option<i32> {
    crowd_dither_level(Band::Any, range, distance_m, distance_m, sudden)
}

/// [`dither_level`] with separate distances for the near fade-in (`start_distance_m`) and far
/// fade-out (`end_distance_m`), swapping `Band::CityHouse` and `Band::CityBlock` solidly at the
/// midpoint of `CITY_NEAR_RANGE_M` because their silhouettes differ (rowhouses vs block boxes).
pub(super) fn crowd_dither_level(
    band: Band,
    range: &VisibilityRange,
    start_distance_m: f32,
    end_distance_m: f32,
    sudden: bool,
) -> Option<i32> {
    let solid_start = band == Band::CityBlock;
    let solid_end = band == Band::CityHouse;
    let start_cut = if solid_start {
        0.5 * (range.start_margin.start + range.start_margin.end)
    } else {
        range.start_margin.start
    };
    let end_cut = if solid_end {
        0.5 * (range.end_margin.start + range.end_margin.end)
    } else {
        range.end_margin.end
    };
    if start_distance_m < start_cut || end_distance_m >= end_cut {
        return None;
    }
    if sudden {
        return Some(0);
    }
    let level = |band: &Range<f32>, distance_m: f32| {
        let span = band.end - band.start;
        if span <= 0.0 {
            return 16;
        }
        let share = (distance_m - band.start) / span;
        ((share * 16.0).round() as i32).clamp(0, 16)
    };
    Some(if !solid_end && end_distance_m >= range.end_margin.start {
        level(&range.end_margin, end_distance_m)
    } else if !solid_start && start_distance_m < range.start_margin.end {
        level(&range.start_margin, start_distance_m) - 16
    } else {
        0
    })
}

fn in_view(frustum: Option<&Frustum>, origin: Vec3, scale: Vec3) -> bool {
    let Some(frustum) = frustum else {
        return true;
    };
    let radius = 0.5 * scale.length();
    let sphere = Sphere {
        center: Vec3A::from(origin + Vec3::Y * (0.5 * scale.y)),
        radius,
    };
    frustum.intersects_sphere(&sphere, false)
}

fn tile_in_view(frustum: Option<&Frustum>, center: Vec3, max_height_m: f32) -> bool {
    let Some(frustum) = frustum else {
        return true;
    };
    let half = 0.5 * SETTLEMENT_TILE_M as f32;
    let radius = (half * half * 2.0 + (0.5 * max_height_m).powi(2)).sqrt() + 32.0;
    let sphere = Sphere {
        center: Vec3A::from(center),
        radius,
    };
    frustum.intersects_sphere(&sphere, false)
}

fn ensure_batch<'a>(
    by_pair: &'a mut HashMap<(AssetId<Mesh>, AssetId<SettlementMaterial>), CrowdBatch>,
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    material: &Handle<SettlementMaterial>,
) -> &'a mut CrowdBatch {
    by_pair
        .entry((mesh.id(), material.id()))
        .or_insert_with(|| {
            let entity = commands
                .spawn((
                    Name::new("Building crowd"),
                    DrawnCopies::default(),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    NoFrustumCulling,
                    NoAutomaticBatching,
                    NotShadowCaster,
                    RenderLayers::layer(TERRAIN_LAYER),
                ))
                .id();
            CrowdBatch {
                entity,
                instances: Vec::new(),
            }
        })
}

struct CrowdGatherContext<'a> {
    assets: &'a SettlementAssets,
    origin: &'a RenderOrigin,
    kits: &'a timefly_settlement::kits::KitTable,
    frustum: Option<&'a Frustum>,
    eye: Vec3,
    camera_local: Vec3,
    scale: f32,
}

fn select_block_mesh<'a>(
    ctx: &CrowdGatherContext<'a>,
    b: &PlacedBuilding,
    design: Option<Design>,
    local_m: Vec3,
    transform: &mut Transform,
    yaw: &mut f32,
) -> &'a Handle<Mesh> {
    let assets = ctx.assets;
    if let Some(mesh) =
        balconies::variant(b.mesh, &b.building, true).and_then(|index| assets.balconies.get(index))
    {
        if transform.scale.z > transform.scale.x {
            transform.scale = Vec3::new(transform.scale.z, transform.scale.y, transform.scale.x);
            *yaw += std::f32::consts::FRAC_PI_2;
        }
        mesh
    } else if let Some((skyline, [near_mesh, far_mesh])) = street_block_of(assets, b) {
        transform.scale.y /= skyline.mean();
        if local_m.distance(ctx.camera_local) > STREET_BLOCK_DETAIL_M * ctx.scale {
            far_mesh
        } else {
            near_mesh
        }
    } else if b.band == Band::CityBlock {
        &assets.city_block
    } else if let Some(mesh) = assets.town_houses.get(&b.mesh) {
        mesh
    } else if matches!(b.band, Band::CityHouse | Band::BesideWall)
        && let Some(mesh) = assets.aerial.get(&b.mesh)
    {
        mesh
    } else if design.is_some_and(keeps_its_form) {
        &assets.forms[usize::from(b.mesh)]
    } else if let Some(mesh) = assets.rowhouses.get(&b.mesh) {
        mesh
    } else if b.band == Band::Detached {
        &assets.detached
    } else if ROUND_BLOCK_MESHES.contains(&MESHES[usize::from(b.mesh)]) {
        &assets.round_block
    } else {
        &assets.block
    }
}

fn emit_tile_block_crowds(
    ctx: &CrowdGatherContext<'_>,
    commands: &mut Commands,
    by_pair: &mut HashMap<(AssetId<Mesh>, AssetId<SettlementMaterial>), CrowdBatch>,
    tile: &super::tiles::ShownTile,
) {
    if tile.occupied_slots == 0 || tile.block.is_empty() {
        return;
    }
    let r = tile.key.rect();
    let tile_center = ctx.origin.to_render(DVec3::new(
        r.min_m[0] + 0.5 * r.size_m,
        0.5 * f64::from(tile.max_height_m),
        r.min_m[1] + 0.5 * r.size_m,
    ));
    if !tile_in_view(ctx.frustum, tile_center, tile.max_height_m) {
        return;
    }
    for (k, slot) in tile.block.iter().enumerate() {
        if *slot != Some(Entity::PLACEHOLDER) || tile.block_hidden.get(k).copied().unwrap_or(false)
        {
            continue;
        }
        emit_building_crowd(ctx, commands, by_pair, &tile.layout.buildings[k]);
    }
}

fn emit_building_crowd(
    ctx: &CrowdGatherContext<'_>,
    commands: &mut Commands,
    by_pair: &mut HashMap<(AssetId<Mesh>, AssetId<SettlementMaterial>), CrowdBatch>,
    b: &PlacedBuilding,
) {
    let range = tier_ranges_scaled(b.band, ctx.scale).1;
    let mut transform = building_transform(&b.building, b.ground_m);
    let local_m = transform.translation;
    let world_origin = ctx.origin.to_render(local_m.as_dvec3());
    let house_dist = ctx.eye.distance(world_origin);
    let end_dist = if b.band == Band::CityHouse {
        ctx.eye
            .distance(world_origin + Vec3::from_array(b.block_offset))
    } else {
        house_dist
    };
    let Some(dither) = crowd_dither_level(b.band, &range, house_dist, end_dist, SUDDEN_LODS) else {
        return;
    };
    if !in_view(ctx.frustum, world_origin, transform.scale) {
        return;
    }
    let mut yaw = b.building.footprint.yaw as f32;
    let design = Design::from_form(b.building.form);
    let temperate = b.temperate && !(b.band == Band::Mapped && design.is_some());
    let tagged = |material: u16, temp: bool| {
        building_tag(material, b.seed, temp) | (u32::from(b.band == Band::Mapped) << 30)
    };
    let tag = tagged(b.building.material.0, temperate);
    let finish = design
        .and_then(|d| Finish::of(d, &ctx.kits.family(b.kit).id))
        .and_then(|f| ctx.assets.crowd_finishes.get(f as usize));
    let material = finish.unwrap_or_else(|| ctx.assets.crowd_material(b.kit));

    let mesh = select_block_mesh(ctx, b, design, local_m, &mut transform, &mut yaw);
    ensure_batch(by_pair, commands, mesh, material)
        .instances
        .push(BuildingCrowdInstance {
            origin: world_origin.to_array(),
            yaw,
            scale: transform.scale.to_array(),
            tag,
            dither,
        });

    if let Some(local) = platform_transform(b) {
        let (p_mesh, p_tag) = match b.platform {
            PlatformFace::Walls => (&ctx.assets.block, tag),
            PlatformFace::Stone => (&ctx.assets.block, tagged(MATERIAL_BAKED_BRICK.0, false)),
            PlatformFace::Foundation => (&ctx.assets.foundation[1], tag),
        };
        let p_scale = transform.scale * local.scale;
        let p_origin = world_origin + Vec3::Y * (local.translation.y * transform.scale.y);
        ensure_batch(by_pair, commands, p_mesh, material)
            .instances
            .push(BuildingCrowdInstance {
                origin: p_origin.to_array(),
                yaw,
                scale: p_scale.to_array(),
                tag: p_tag,
                dither,
            });
    }
}

/// Packs all visible block-tier buildings (and their platforms) from shown tiles into
/// [`BuildingCrowds`] when [`SettlementSettings::block_crowds`] is enabled.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn gather_building_crowds(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    settings: Res<SettlementSettings>,
    assets: Option<Res<SettlementAssets>>,
    origin: Option<Res<RenderOrigin>>,
    view: Option<Res<PlantView>>,
    lod_scale: Option<Res<ModelLodScale>>,
    cameras: Query<&Frustum, With<RegionCamera>>,
    lone: Query<(Entity, &GlobalTransform, &MeshTag), With<LoneBuildingCrowd>>,
    mut copies: Query<&mut DrawnCopies>,
    mut crowds: ResMut<BuildingCrowds>,
) {
    if crowds.generation != tiles.generation || tiles.grid().is_none() {
        crowds.clear_batches(&mut commands);
        crowds.generation = tiles.generation;
    }
    crowds.drawn.instances.clear();
    crowds.drawn.ranges.clear();

    if settings.block_crowds
        && let (Some(assets), Some(view), Some(origin)) =
            (assets.as_deref(), view.as_deref(), origin.as_deref())
    {
        let frustum = cameras.iter().next();
        let camera_local = view.camera_local_m;
        let eye = origin.to_render(camera_local);
        let scale = lod_scale
            .as_deref()
            .map_or(1.0, ModelLodScale::scale)
            .clamp(crate::scene::MODEL_LOD_MIN, 1.0);
        let kits = super::kits::shipped_kits();
        let by_pair = &mut crowds.by_pair;
        let ctx = CrowdGatherContext {
            assets,
            origin,
            kits,
            frustum,
            eye,
            camera_local: camera_local.as_vec3(),
            scale,
        };

        for tile in tiles.shown.values() {
            emit_tile_block_crowds(&ctx, &mut commands, by_pair, tile);
        }
    }

    let BuildingCrowds { by_pair, drawn, .. } = &mut *crowds;
    for batch in by_pair.values_mut() {
        if let Ok(mut c) = copies.get_mut(batch.entity) {
            c.set_if_neq(DrawnCopies(batch.instances.len() as u32));
        }
        if !batch.instances.is_empty() {
            drawn.add(batch.entity, &batch.instances);
            batch.instances.clear();
        }
    }

    for (entity, transform, tag) in &lone {
        let (scale, rot, translation) = transform.to_scale_rotation_translation();
        let (yaw, _, _) = rot.to_euler(EulerRot::YXZ);
        let inst = BuildingCrowdInstance {
            origin: translation.to_array(),
            yaw,
            scale: scale.to_array(),
            tag: tag.value,
            dither: 0,
        };
        crowds.drawn.add(entity, &[inst]);
    }
}

/// Adds the main-world building-crowd gathering system.
pub(super) fn add_building_crowd_systems(app: &mut App) {
    app.init_resource::<BuildingCrowds>().add_systems(
        PostUpdate,
        gather_building_crowds
            .after(SettlementTileSystems)
            .after(VisibilitySystems::UpdateFrusta)
            .after(RenderOriginSystems),
    );
}

/// Render-world upload and draw commands for block-tier building crowds.
pub(super) struct SettlementCrowdDrawPlugin;

impl Plugin for SettlementCrowdDrawPlugin {
    #[tracing::instrument(name = "SettlementCrowdDrawPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .init_resource::<BuildingCrowdBuffer>()
            .init_resource::<BuildingCrowdMaterials>()
            .add_render_command::<Opaque3d, DrawBuildingCrowdMaterial>()
            .add_systems(ExtractSchedule, extract_building_crowds)
            .add_systems(
                Render,
                (
                    draw_as_building_crowds
                        .in_set(RenderSystems::PrepareAssets)
                        .after(prepare_erased_assets::<MeshMaterial3d<SettlementMaterial>>),
                    upload_building_crowds.in_set(RenderSystems::PrepareResources),
                ),
            );
    }
}

#[derive(Resource)]
struct BuildingCrowdBuffer {
    instances: RawBufferVec<BuildingCrowdInstance>,
    ranges: MainEntityHashMap<Range<u32>>,
    dirty: bool,
}

impl Default for BuildingCrowdBuffer {
    fn default() -> Self {
        BuildingCrowdBuffer {
            instances: RawBufferVec::new(BufferUsages::VERTEX),
            ranges: Default::default(),
            dirty: false,
        }
    }
}

#[derive(Resource, Default)]
struct BuildingCrowdMaterials(Vec<AssetId<SettlementMaterial>>);

fn extract_building_crowds(
    crowds: Extract<Option<Res<BuildingCrowds>>>,
    materials: Extract<Res<Assets<SettlementMaterial>>>,
    mut buffer: ResMut<BuildingCrowdBuffer>,
    mut ids: ResMut<BuildingCrowdMaterials>,
) {
    let crowd_mats = materials.iter().filter(|(_, m)| m.extension.crowd);
    ids.0.clear();
    ids.0.extend(crowd_mats.map(|(id, _)| id));
    let Some(crowds) = crowds.as_deref() else {
        if !buffer.instances.is_empty() || !buffer.ranges.is_empty() {
            buffer.instances.clear();
            buffer.ranges.clear();
            buffer.dirty = true;
        }
        return;
    };
    let same_instances = buffer.instances.values() == crowds.drawn.instances.as_slice();
    let same_ranges = buffer.ranges.len() == crowds.drawn.ranges.len()
        && crowds
            .drawn
            .ranges
            .iter()
            .all(|(e, r)| buffer.ranges.get(&MainEntity::from(*e)) == Some(r));
    if same_instances && same_ranges {
        buffer.dirty = false;
        return;
    }
    buffer.instances.clear();
    buffer.ranges.clear();
    buffer
        .instances
        .extend(crowds.drawn.instances.iter().copied());
    buffer.ranges.extend(
        crowds
            .drawn
            .ranges
            .iter()
            .map(|(entity, range)| (MainEntity::from(*entity), range.clone())),
    );
    buffer.dirty = true;
}

fn upload_building_crowds(
    mut buffer: ResMut<BuildingCrowdBuffer>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    if buffer.dirty || (buffer.instances.buffer().is_none() && !buffer.instances.is_empty()) {
        buffer.instances.write_buffer(&device, &queue);
        buffer.dirty = false;
    }
}

fn draw_as_building_crowds(
    ids: Res<BuildingCrowdMaterials>,
    mut materials: ResMut<ErasedRenderAssets<PreparedMaterial>>,
    opaque: Res<DrawFunctions<Opaque3d>>,
) {
    let draw_fn = (
        MainPassOpaqueDrawFunction.intern(),
        opaque.read().id::<DrawBuildingCrowdMaterial>(),
    );
    for id in &ids.0 {
        let Some(material) = materials.get_mut(*id) else {
            continue;
        };
        let drawn_so = |functions: &[(InternedDrawFunctionLabel, DrawFunctionId)]| {
            functions.contains(&draw_fn)
        };
        if drawn_so(&material.properties.draw_functions) {
            continue;
        }
        let Some(properties) = Arc::get_mut(&mut material.properties) else {
            error_once!("a settlement material was taken before its crowd draw commands were set");
            continue;
        };
        for (label, function) in &mut properties.draw_functions {
            if *label == draw_fn.0 {
                *function = draw_fn.1;
            }
        }
    }
}

type DrawBuildingCrowdMaterial = (
    SkipEmptyBuildingCrowd,
    SetItemPipeline,
    SetMeshViewBindGroup<0>,
    SetMeshViewBindingArrayBindGroup<1>,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<MATERIAL_BIND_GROUP_INDEX>,
    DrawBuildingCrowd,
);

struct SkipEmptyBuildingCrowd;

impl<P: PhaseItem> RenderCommand<P> for SkipEmptyBuildingCrowd {
    type Param = SRes<BuildingCrowdBuffer>;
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

struct DrawBuildingCrowd;

impl<P: PhaseItem> RenderCommand<P> for DrawBuildingCrowd {
    type Param = (
        SRes<BuildingCrowdBuffer>,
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
        let (Some(range), Some(instances), Some(mesh), Some(corners), Some(indices)) = (
            crowds.ranges.get(&item.main_entity()),
            crowds.instances.buffer(),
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
        let bytes = |i: u32| u64::from(i) * size_of::<BuildingCrowdInstance>() as u64;
        pass.set_vertex_buffer(0, corners.buffer.slice(..));
        pass.set_vertex_buffer(1, instances.slice(bytes(range.start)..bytes(range.end)));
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
    use super::*;
    use crate::settlement::material::SETTLEMENT_VERTEX_ATTRIBUTES;
    use bevy::camera::visibility::VisibilityPlugin;
    use bevy::mesh::skinning::SkinnedMeshInverseBindposes;

    #[test]
    fn building_crowd_layout_uses_distinct_locations_and_packed_stride() {
        use bevy::render::render_resource::VertexStepMode;
        let layout = building_crowd_layout();
        assert_eq!(layout.array_stride, 36);
        assert_eq!(layout.step_mode, VertexStepMode::Instance);
        for a in &layout.attributes {
            assert!(a.offset + a.format.size() <= layout.array_stride);
            assert!(
                SETTLEMENT_VERTEX_ATTRIBUTES
                    .iter()
                    .all(|(_, at)| *at != a.shader_location)
            );
        }
    }

    #[test]
    fn dither_level_matches_range_bands() {
        let range = VisibilityRange {
            start_margin: 100.0..200.0,
            end_margin: 800.0..1000.0,
            use_aabb: false,
        };
        assert_eq!(dither_level(&range, 50.0, false), None);
        assert_eq!(dither_level(&range, 100.0, false), Some(-16));
        assert_eq!(dither_level(&range, 500.0, false), Some(0));
        assert_eq!(dither_level(&range, 900.0, false), Some(8));
        assert_eq!(dither_level(&range, 1000.0, false), None);
        assert_eq!(dither_level(&range, 150.0, true), Some(0));
    }

    #[test]
    fn crowd_dither_level_swaps_city_house_and_block_solidly() {
        let (_, house_range) = tier_ranges_scaled(Band::CityHouse, 1.0);
        let (_, block_range) = tier_ranges_scaled(Band::CityBlock, 1.0);
        // Full <-> Block transition at 600 m still dithers smoothly.
        assert_eq!(
            crowd_dither_level(Band::CityHouse, &house_range, 600.0, 600.0, false),
            Some(-8)
        );
        // Just inside the 1000 m seam: house stays solid, block is absent.
        assert_eq!(
            crowd_dither_level(Band::CityHouse, &house_range, 1030.0, 999.0, false),
            Some(0)
        );
        assert_eq!(
            crowd_dither_level(Band::CityBlock, &block_range, 999.0, 999.0, false),
            None
        );
        // At and past the 1000 m seam: house is absent, block is solid (no Bayer dither).
        assert_eq!(
            crowd_dither_level(Band::CityHouse, &house_range, 970.0, 1000.0, false),
            None
        );
        assert_eq!(
            crowd_dither_level(Band::CityBlock, &block_range, 1000.0, 1000.0, false),
            Some(0)
        );
        // Far horizon fade at 12 km still dithers smoothly.
        assert_eq!(
            crowd_dither_level(Band::CityBlock, &block_range, 11_960.0, 11_960.0, false),
            Some(8)
        );
    }

    #[test]
    fn lone_building_crowd_draws_at_its_transform() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            TransformPlugin,
            VisibilityPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .init_resource::<SettlementTiles>()
        .init_resource::<SettlementSettings>();
        crate::render_origin::add_render_origin(&mut app);
        add_building_crowd_systems(&mut app);
        let at = Transform::from_xyz(10.0, 5.0, -20.0).with_scale(Vec3::new(8.0, 12.0, 6.0));
        let e = app
            .world_mut()
            .spawn((at, MeshTag::new(42), LoneBuildingCrowd))
            .id();
        app.update();
        let crowds = app.world().resource::<BuildingCrowds>();
        let want = BuildingCrowdInstance {
            origin: [10.0, 5.0, -20.0],
            yaw: 0.0,
            scale: [8.0, 12.0, 6.0],
            tag: 42,
            dither: 0,
        };
        assert_eq!(crowds.drawn().collect::<Vec<_>>(), [(e, &[want][..])]);
    }

    fn distinct_mesh(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        meshes.add(Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        ))
    }

    fn test_settlement_assets(
        meshes: &mut Assets<Mesh>,
        mats: &mut Assets<SettlementMaterial>,
    ) -> SettlementAssets {
        let mut mat = || {
            mats.add(SettlementMaterial {
                base: StandardMaterial::default(),
                extension: super::super::material::SettlementExtension {
                    colour: Handle::default(),
                    normal: Handle::default(),
                    look: Default::default(),
                    block: true,
                    crowd: true,
                },
            })
        };
        let forms: Vec<_> = (0..MESHES.len()).map(|_| distinct_mesh(meshes)).collect();
        let balconies = (0..balconies::variants().count())
            .map(|_| distinct_mesh(meshes))
            .collect();
        let street_blocks = (0..super::super::meshes::Skyline::ALL.len())
            .map(|_| [distinct_mesh(meshes), distinct_mesh(meshes)])
            .collect();
        let rowhouses = [Design::Brownstone, Design::MarbleRowhouse]
            .into_iter()
            .map(|d| {
                (
                    super::super::meshes::regional_index(d),
                    distinct_mesh(meshes),
                )
            })
            .collect();
        let town_houses = super::super::meshes::TOWN_HOUSES
            .into_iter()
            .map(|d| {
                (
                    super::super::meshes::regional_index(d),
                    distinct_mesh(meshes),
                )
            })
            .collect();
        let aerial = super::super::meshes::aerial_meshes()
            .into_iter()
            .map(|(k, _)| (k, distinct_mesh(meshes)))
            .collect();
        let crowd_materials = vec![mat()];
        let crowd_finishes = (0..Finish::ALL.len()).map(|_| mat()).collect();
        SettlementAssets {
            forms,
            block: distinct_mesh(meshes),
            balconies,
            city_block: distinct_mesh(meshes),
            round_block: distinct_mesh(meshes),
            detached: distinct_mesh(meshes),
            rowhouses,
            town_houses,
            aerial,
            street_blocks,
            platform: distinct_mesh(meshes),
            chimney: distinct_mesh(meshes),
            foundation: [false, true].map(|_| distinct_mesh(meshes)),
            materials: vec![mat()],
            finishes: vec![mat()],
            block_materials: vec![mat()],
            block_finishes: vec![mat()],
            crowd_materials,
            crowd_finishes,
        }
    }

    fn test_building(
        mesh: u16,
        band: Band,
        half: [f64; 2],
        height_m: f32,
        form: timefly_core::settlement::layout::FormId,
    ) -> PlacedBuilding {
        use timefly_core::settlement::layout::{Building, OrientedRect};
        PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [0.0, 0.0],
                    half,
                    yaw: 0.0,
                },
                height_m,
                form,
                material: MATERIAL_BAKED_BRICK,
            },
            ground_m: 0.0,
            seed: 0,
            kit: timefly_core::settlement::KitId(0),
            mesh,
            platform_base_m: None,
            platform: PlatformFace::Walls,
            temperate: false,
            band,
            block_offset: [0.0; 3],
            chimney: None,
        }
    }

    #[test]
    fn select_block_mesh_picks_expected_mesh_for_every_building_category() {
        let mut meshes = Assets::<Mesh>::default();
        let mut mats = Assets::<SettlementMaterial>::default();
        let assets = test_settlement_assets(&mut meshes, &mut mats);
        let origin = RenderOrigin::default();
        let kits = super::super::kits::shipped_kits();
        let ctx = CrowdGatherContext {
            assets: &assets,
            origin: &origin,
            kits,
            frustum: None,
            eye: Vec3::ZERO,
            camera_local: Vec3::ZERO,
            scale: 1.0,
        };
        let form0 = timefly_core::settlement::layout::FormId(0);
        let mesh_index = |name: &str| MESHES.iter().position(|m| *m == name).unwrap() as u16;

        // Balcony variant with scale.z > scale.x swaps axes and rotates yaw by FRAC_PI_2.
        let flats = mesh_index("flats");
        let b_balc = (0..100).find_map(|i| {
            let b = test_building(
                flats,
                Band::Any,
                [6.0, 10.0 + f64::from(i) * 0.05],
                18.0,
                form0,
            );
            balconies::variant(b.mesh, &b.building, true).map(|idx| (b, idx))
        });
        let (b_balc, balc_idx) = b_balc.expect("balcony variant exists");
        let mut t = Transform::from_scale(Vec3::new(12.0, 18.0, 20.0));
        let mut yaw = 0.0;
        let m = select_block_mesh(&ctx, &b_balc, None, Vec3::ZERO, &mut t, &mut yaw);
        assert_eq!(m.id(), assets.balconies[balc_idx].id());
        assert_eq!(t.scale, Vec3::new(20.0, 18.0, 12.0));
        assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6);

        // Street block near and far meshes.
        let sb_b = (0..500u16)
            .filter(|&m| (m as usize) < MESHES.len())
            .find_map(|m| {
                let mut b = test_building(m, Band::CityBlock, [10.0, 10.0], 20.0, form0);
                for seed in 0..8 {
                    b.seed = seed;
                    if let Some(pair) = street_block_of(&assets, &b) {
                        return Some((b, pair));
                    }
                }
                None
            });
        let (sb_b, (skyline, [near_m, far_m])) = sb_b.expect("street block exists");
        let mut t_near = Transform::from_scale(Vec3::splat(10.0));
        let mut y = 0.0;
        let m_near = select_block_mesh(&ctx, &sb_b, None, Vec3::ZERO, &mut t_near, &mut y);
        assert_eq!(m_near.id(), near_m.id());
        assert!((t_near.scale.y - 10.0 / skyline.mean()).abs() < 1e-5);
        let far_pos = Vec3::new(STREET_BLOCK_DETAIL_M + 100.0, 0.0, 0.0);
        let mut t_far = Transform::from_scale(Vec3::splat(10.0));
        let m_far = select_block_mesh(&ctx, &sb_b, None, far_pos, &mut t_far, &mut y);
        assert_eq!(m_far.id(), far_m.id());

        let mut t = Transform::IDENTITY;
        // CityBlock fallback (mesh index without a street block).
        let cb_idx = (0..MESHES.len() as u16)
            .find(|&m| {
                street_block_of(
                    &assets,
                    &test_building(m, Band::CityBlock, [5.0, 5.0], 5.0, form0),
                )
                .is_none()
            })
            .expect("city block mesh without street block");
        let cb = test_building(cb_idx, Band::CityBlock, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &cb, None, Vec3::ZERO, &mut t, &mut y).id(),
            assets.city_block.id()
        );
        // Town house.
        let (&th_idx, th_mesh) = assets.town_houses.iter().next().unwrap();
        let th = test_building(th_idx, Band::Any, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &th, None, Vec3::ZERO, &mut t, &mut y).id(),
            th_mesh.id()
        );
        // Aerial.
        let (&ae_idx, ae_mesh) = assets.aerial.iter().next().unwrap();
        let ae = test_building(ae_idx, Band::CityHouse, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &ae, None, Vec3::ZERO, &mut t, &mut y).id(),
            ae_mesh.id()
        );
        // Keeps its form.
        let kf = test_building(0, Band::Any, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &kf, Some(Design::Palace), Vec3::ZERO, &mut t, &mut y).id(),
            assets.forms[0].id()
        );
        // Rowhouse.
        let (&rh_idx, rh_mesh) = assets.rowhouses.iter().next().unwrap();
        let rh = test_building(rh_idx, Band::Any, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &rh, None, Vec3::ZERO, &mut t, &mut y).id(),
            rh_mesh.id()
        );
        // Detached.
        let det = test_building(0, Band::Detached, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &det, None, Vec3::ZERO, &mut t, &mut y).id(),
            assets.detached.id()
        );
        // Round block.
        let round = test_building(
            mesh_index(ROUND_BLOCK_MESHES[0]),
            Band::Any,
            [5.0, 5.0],
            5.0,
            form0,
        );
        assert_eq!(
            select_block_mesh(&ctx, &round, None, Vec3::ZERO, &mut t, &mut y).id(),
            assets.round_block.id()
        );
        // Default block.
        let plain = test_building(0, Band::Any, [5.0, 5.0], 5.0, form0);
        assert_eq!(
            select_block_mesh(&ctx, &plain, None, Vec3::ZERO, &mut t, &mut y).id(),
            assets.block.id()
        );
    }

    #[test]
    fn emit_tile_block_crowds_and_building_crowd_populate_batches() {
        let mut meshes = Assets::<Mesh>::default();
        let mut mats = Assets::<SettlementMaterial>::default();
        let assets = test_settlement_assets(&mut meshes, &mut mats);
        let origin = RenderOrigin::default();
        let kits = super::super::kits::shipped_kits();
        let form0 = timefly_core::settlement::layout::FormId(0);
        let mut b_platform = test_building(0, Band::Any, [5.0, 5.0], 10.0, form0);
        b_platform.ground_m = 2.0;
        b_platform.platform_base_m = Some(0.0);
        b_platform.platform = PlatformFace::Stone;
        let mut b_house = test_building(0, Band::CityHouse, [5.0, 5.0], 8.0, form0);
        b_house.block_offset = [0.0; 3];
        let b_hidden = test_building(0, Band::Any, [5.0, 5.0], 8.0, form0);
        let tile = super::super::tiles::ShownTile {
            key: super::super::tiles::SettlementTileKey { ix: 0, iz: 0 },
            max_height_m: 12.0,
            kite_roofs: Default::default(),
            pens: Default::default(),
            layout: Arc::new(super::super::tiles::TileLayout {
                buildings: vec![b_platform, b_house, b_hidden],
                ..Default::default()
            }),
            field: Arc::new(timefly_core::settlement::SettlementField::default()),
            ranking: timefly_settlement::ranking::Ranking::default(),
            obstacles: Arc::from([]),
            entity: Entity::PLACEHOLDER,
            full: vec![None; 3],
            block: vec![
                Some(Entity::PLACEHOLDER),
                Some(Entity::PLACEHOLDER),
                Some(Entity::PLACEHOLDER),
            ],
            block_hidden: vec![false, false, true],
            occupied_slots: 3,
        };
        let mut world = World::new();
        let mut by_pair: HashMap<(AssetId<Mesh>, AssetId<SettlementMaterial>), CrowdBatch> =
            HashMap::new();
        // Inside range of Band::Any (block range ~600..12000) and CityHouse.
        let eye = Vec3::new(0.0, 100.0, 800.0);
        let ctx = CrowdGatherContext {
            assets: &assets,
            origin: &origin,
            kits,
            frustum: None,
            eye,
            camera_local: eye,
            scale: 1.0,
        };
        let mut commands = world.commands();
        emit_tile_block_crowds(&ctx, &mut commands, &mut by_pair, &tile);
        let total: usize = by_pair.values().map(|b| b.instances.len()).sum();
        assert_eq!(total, 3, "two visible buildings plus one platform");
        // Empty tile returns early.
        let empty = super::super::tiles::ShownTile {
            occupied_slots: 0,
            ..tile
        };
        let mut empty_batches = HashMap::new();
        let mut commands = world.commands();
        emit_tile_block_crowds(&ctx, &mut commands, &mut empty_batches, &empty);
        assert!(empty_batches.is_empty());
    }

    #[test]
    fn extract_building_crowds_tracks_materials_and_dirty_flag() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy::render::MainWorld;
        let run = |main: &mut World, render: &mut World| {
            let mut mw = MainWorld::default();
            std::mem::swap(&mut *mw, main);
            render.insert_resource(mw);
            render.run_system_once(extract_building_crowds).unwrap();
            let mut mw = render.remove_resource::<MainWorld>().unwrap();
            std::mem::swap(&mut *mw, main);
        };
        let mut main = World::new();
        let mut mats = Assets::<SettlementMaterial>::default();
        let crowd_id = mats
            .add(SettlementMaterial {
                base: StandardMaterial::default(),
                extension: super::super::material::SettlementExtension {
                    colour: Handle::default(),
                    normal: Handle::default(),
                    look: Default::default(),
                    block: true,
                    crowd: true,
                },
            })
            .id();
        mats.add(SettlementMaterial {
            base: StandardMaterial::default(),
            extension: super::super::material::SettlementExtension {
                colour: Handle::default(),
                normal: Handle::default(),
                look: Default::default(),
                block: true,
                crowd: false,
            },
        });
        main.insert_resource(mats);
        let mut crowds = BuildingCrowds::default();
        crowds.drawn.add(
            Entity::from_bits(9),
            &[BuildingCrowdInstance {
                origin: [1.0, 2.0, 3.0],
                yaw: 0.0,
                scale: [4.0, 5.0, 6.0],
                tag: 7,
                dither: 0,
            }],
        );
        main.insert_resource(crowds);

        let mut render = World::new();
        render.init_resource::<BuildingCrowdBuffer>();
        render.init_resource::<BuildingCrowdMaterials>();

        run(&mut main, &mut render);
        assert_eq!(
            render.resource::<BuildingCrowdMaterials>().0,
            vec![crowd_id]
        );
        assert!(render.resource::<BuildingCrowdBuffer>().dirty);
        assert_eq!(render.resource::<BuildingCrowdBuffer>().instances.len(), 1);
        assert_eq!(render.resource::<BuildingCrowdBuffer>().ranges.len(), 1);

        run(&mut main, &mut render);
        assert!(!render.resource::<BuildingCrowdBuffer>().dirty);

        main.remove_resource::<BuildingCrowds>();
        run(&mut main, &mut render);
        let buf = render.resource::<BuildingCrowdBuffer>();
        assert!(buf.dirty);
        assert!(buf.instances.is_empty());
        assert!(buf.ranges.is_empty());
    }
}
