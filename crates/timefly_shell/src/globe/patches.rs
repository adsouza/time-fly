//! The globe's level-of-detail patches in the game (Plan B steps 2 and 3): the land near the
//! fly stands up in real geometry at the detail the shading shows, instead of a 1° sphere.
//!
//! The deep-time globe's plates draw the same patches on their own fixed lattices
//! ([`update_plate_patches`], `timefly_core::globe::plate_lod`), from a second pool on the
//! plate material. Its slots are filled plate by plate (descending source-ID rank) and its
//! entities never change visibility or bounds; an empty slot draws nothing (`globe.wesl`). The
//! draw order does not decide exact depth ties between plates (Bevy's GPU preprocessing orders
//! a batch's instances by atomic counters, differently each frame): the shader moves tied
//! plates' depths apart by source-ID rank (`tie_broken`).
//!
//! Each frame [`update_globe_patches`] selects the patches for the globe camera
//! ([`select_globe_patches`], `timefly_core::globe::lod`) when it has moved, writes them into
//! the recent material's patch buffer (slot `i` is drawn by the pooled entity whose
//! [`MeshTag`] is `i`), and shows, hides and bounds the pool's entities. They share one grid
//! mesh ([`patch_grid_mesh`]); `globe.wesl` places each vertex (`globe_lod.wesl`) and lifts it
//! by the drawn surface. As the region terrain's pool, the pool only grows, up to
//! [`MAX_GLOBE_PATCHES`], and spare entities stay hidden.

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::{Aabb, Frustum, Sphere};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::camera::visibility::{NoAutoAabb, RenderLayers};
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use bytemuck::{Pod, Zeroable};
use timefly_core::geodynamics::PlateIndex;
use timefly_core::globe::lod::{
    GLOBE_MAX_RELIEF_KM, GlobeLod, GlobePatch, face_swaps_axes, key_dir, lattice_key,
    patch_bounds_km, select_globe_patches,
};
use timefly_core::globe::plate_lod::{PlateCoverage, PlatePatch, PlatesAt, select_plate_patches};

use super::{DEEP_LAYER, EARTH_RADIUS_KM, GlobeScene, RECENT_LAYER};
use crate::scene::GlobeCamera;

/// Pool entities and buffer slots: the core's worst case over a cube corner at the 400 km
/// dive is under 500 (`patch_counts_stay_small`).
pub const MAX_GLOBE_PATCHES: usize = 640;
/// The pool grows in chunks of this many entities.
const POOL_CHUNK: usize = 64;

/// One patch as `globe_lod.wesl`'s `GlobePatch` reads it.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct GlobePatchInstance {
    /// `(face | axes swapped << 3, origin s, origin t, lod)`.
    pub cells: [u32; 4],
    /// `(morph start km, morph end km, quad m, cells per face)`.
    pub morph: [f32; 4],
}

pub const PATCH_INSTANCE_BYTES: usize = size_of::<GlobePatchInstance>();

/// The instance `globe_lod.wesl` reads for `patch`.
pub fn patch_instance(patch: &GlobePatch, lod: &GlobeLod) -> GlobePatchInstance {
    let swap = u32::from(face_swaps_axes(patch.face)) << 3;
    let [start, end] = lod.morph_range_km(patch.lod);
    GlobePatchInstance {
        cells: [
            patch.face as u32 | swap,
            patch.origin[0],
            patch.origin[1],
            patch.lod,
        ],
        morph: [
            start,
            end,
            lod.quad_m(patch.lod),
            lod.cells_per_face() as f32,
        ],
    }
}

/// The instance of a plate's patch: [`patch_instance`] with the plate index in `cells.x >> 4`.
pub fn plate_patch_instance(patch: &PlatePatch, lod: &GlobeLod) -> GlobePatchInstance {
    let mut instance = patch_instance(&patch.patch, lod);
    instance.cells[0] |= patch.plate.0 << 4;
    instance
}

/// A patch buffer's bytes: `slots` slots, the instances first, the rest zero (an empty slot).
pub fn patch_buffer_bytes(instances: &[GlobePatchInstance], slots: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; slots * PATCH_INSTANCE_BYTES];
    let used = instances.len().min(slots);
    let packed: &[u8] = bytemuck::cast_slice(&instances[..used]);
    bytes[..packed.len()].copy_from_slice(packed);
    bytes
}

/// An empty patch buffer for the recent material, before the first selection.
pub fn patch_buffer() -> ShaderBuffer {
    ShaderBuffer::new(
        patch_buffer_bytes(&[], MAX_GLOBE_PATCHES),
        RenderAssetUsages::default(),
    )
}

/// Plate pool entities and buffer slots: the core's count over the shipped plates peaks under
/// 900 at the 400 km dive (`patch_counts_on_the_real_plates`).
pub const MAX_PLATE_PATCHES: usize = 1280;

/// An empty patch buffer for the plate material.
pub fn plate_patch_buffer() -> ShaderBuffer {
    ShaderBuffer::new(
        patch_buffer_bytes(&[], MAX_PLATE_PATCHES),
        RenderAssetUsages::default(),
    )
}

/// The shared patch mesh: `(quads + 1)²` vertices at `(i, 0, j) / quads`, each quad split on
/// its `(i, j)–(i + 1, j + 1)` diagonal (the one the morph collapses along) and wound to face
/// `+y` (the region terrain's `grid_mesh`).
pub fn patch_grid_mesh(quads: u32) -> Mesh {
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

/// A pooled patch entity, drawing buffer slot `slot`.
#[derive(Component)]
pub struct GlobePatchSlot {
    pub slot: u32,
}

/// The selection and the pool.
#[derive(Resource, Default)]
pub struct GlobePatches {
    camera_km: Option<DVec3>,
    selected: Vec<GlobePatch>,
    scratch: Vec<GlobePatch>,
    pool: Vec<Entity>,
    overflow_reported: bool,
}

impl GlobePatches {
    /// The patches selected last.
    pub fn selected(&self) -> &[GlobePatch] {
        &self.selected
    }
}

/// Selects the patches for the globe camera, writes the buffer and updates the pool.
pub(super) fn update_globe_patches(
    mut commands: Commands,
    mut state: ResMut<GlobePatches>,
    scene: Res<GlobeScene>,
    cameras: Query<&Transform, With<GlobeCamera>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut slots: Query<(&GlobePatchSlot, &mut Visibility, &mut Aabb)>,
) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let camera_km = camera.translation.as_dvec3();
    if state.camera_km == Some(camera_km) {
        return;
    }
    state.camera_km = Some(camera_km);
    let lod = GlobeLod::standard();
    let state = &mut *state;
    select_globe_patches(camera_km, &lod, &mut state.scratch);
    if state.scratch.len() > MAX_GLOBE_PATCHES && !state.overflow_reported {
        state.overflow_reported = true;
        warn!(
            selected = state.scratch.len(),
            max = MAX_GLOBE_PATCHES,
            "more globe patches selected than the pool holds; the last are not drawn"
        );
    }
    state.scratch.truncate(MAX_GLOBE_PATCHES);
    if state.scratch == state.selected {
        return;
    }
    std::mem::swap(&mut state.scratch, &mut state.selected);
    let instances: Vec<GlobePatchInstance> = state
        .selected
        .iter()
        .map(|p| patch_instance(p, &lod))
        .collect();
    if let Some(mut buffer) = buffers.get_mut(&scene.patches)
        && let Some(data) = buffer.cast_slice_mut::<u8>()
    {
        data.copy_from_slice(&patch_buffer_bytes(&instances, MAX_GLOBE_PATCHES));
    }
    let bounds = |slot: usize| {
        state.selected.get(slot).map_or_else(Aabb::default, |p| {
            let [lo, hi] = patch_bounds_km(p, &lod, GLOBE_MAX_RELIEF_KM);
            Aabb::from_min_max(lo.as_vec3(), hi.as_vec3())
        })
    };
    let shown = |slot: usize| {
        if slot < state.selected.len() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (patch, mut visibility, mut aabb) in &mut slots {
        let slot = patch.slot as usize;
        visibility.set_if_neq(shown(slot));
        aabb.set_if_neq(bounds(slot));
    }
    let want = state
        .selected
        .len()
        .div_ceil(POOL_CHUNK)
        .saturating_mul(POOL_CHUNK)
        .min(MAX_GLOBE_PATCHES);
    for slot in state.pool.len()..want {
        let entity = commands
            .spawn((
                Name::new("Globe patch"),
                GlobePatchSlot { slot: slot as u32 },
                Mesh3d(scene.patch_mesh.clone()),
                MeshMaterial3d(scene.recent.clone()),
                MeshTag::new(slot as u32),
                Transform::IDENTITY,
                shown(slot),
                NoAutoAabb,
                bounds(slot),
                RenderLayers::layer(RECENT_LAYER),
            ))
            .id();
        state.pool.push(entity);
    }
}

/// What the plate selection depends on besides the camera, set by `update_globe_view` whenever
/// the deep view changes: the draw order, each plate's current rotation and the coverage age.
/// `None` while the globe shows no deep view.
#[derive(Resource, Default)]
pub struct PlateSelectionInputs {
    pub view: Option<PlateView>,
    /// Bumped on every change, so the selection reruns.
    pub version: u64,
}

pub struct PlateView {
    /// Plates in draw order: descending source-ID rank, the lowest source ID last.
    pub order: Vec<PlateIndex>,
    /// Each plate's normalised current rotation, by plate index.
    pub current: Vec<Option<Quat>>,
    pub age: timefly_core::globe::plate_lod::CoverageAge,
}

/// The plate selection and its pool.
#[derive(Resource, Default)]
pub struct PlatePatches {
    /// The camera's position, rotation and projection, and the deep view's version, the
    /// selection was made for.
    key: Option<(DVec3, Quat, Mat4, u64)>,
    selected: Vec<PlatePatch>,
    pool: Vec<Entity>,
    overflow_reported: bool,
}

impl PlatePatches {
    /// The plate patches selected last, in draw order.
    pub fn selected(&self) -> &[PlatePatch] {
        &self.selected
    }
}

/// The plates in draw order for `ranks` (source-ID rank by plate index): descending rank, so
/// the lowest source ID draws last.
pub fn plate_draw_order(ranks: &[u32]) -> Vec<PlateIndex> {
    let mut order: Vec<PlateIndex> = (0..ranks.len() as u32).map(PlateIndex).collect();
    order.sort_by_key(|p| std::cmp::Reverse(ranks[p.0 as usize]));
    order
}

/// A sphere (globe world km) round everything a plate's patch draws when the plate is placed
/// by `current`: the patch's centre on the globe, and its half diagonal (a bound on its arc)
/// widened by the relief either way (land lifted up to [`GLOBE_MAX_RELIEF_KM`], skirts and the
/// shell below the surface).
pub fn plate_patch_sphere(patch: &PlatePatch, current: Quat, lod: &GlobeLod) -> Sphere {
    let p = &patch.patch;
    let half = p.cells(lod) / 2;
    let centre = key_dir(lattice_key(
        p.face,
        [p.origin[0] + half, p.origin[1] + half],
        lod.cells_per_face(),
    ));
    let world = current.as_dquat().normalize() * centre * EARTH_RADIUS_KM;
    let half_diagonal = lod.patch_side_km(p.lod) * std::f64::consts::FRAC_1_SQRT_2;
    let radius =
        half_diagonal * (1.0 + GLOBE_MAX_RELIEF_KM / EARTH_RADIUS_KM) + GLOBE_MAX_RELIEF_KM + 1.0;
    Sphere {
        center: world.as_vec3().into(),
        radius: radius as f32,
    }
}

/// Selects the plates' patches the globe camera sees when it or the deep view changed (inside
/// the horizon and the view frustum: off screen their vertices would still run, each lifting
/// the plate's detail), writes the plate buffer in draw order, grows the pool and hides its
/// unused slots.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_plate_patches(
    mut commands: Commands,
    mut state: ResMut<PlatePatches>,
    inputs: Res<PlateSelectionInputs>,
    scene: Res<GlobeScene>,
    cameras: Query<(&Transform, &Projection), With<GlobeCamera>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut slots: Query<&mut Visibility, With<GlobePatchSlot>>,
) {
    let Ok((camera, projection)) = cameras.single() else {
        return;
    };
    let key = (
        camera.translation.as_dvec3(),
        camera.rotation,
        projection.get_clip_from_view(),
        inputs.version,
    );
    if state.key == Some(key) {
        return;
    }
    state.key = Some(key);
    let frustum: Frustum = projection.compute_frustum(&GlobalTransform::from(*camera));
    let lod = GlobeLod::standard();
    let mut selected = inputs.view.as_ref().map_or_else(Vec::new, |view| {
        visible_plate_patches(view, &scene.plate_coverage, &frustum, &lod, key.0)
    });
    cap_plate_patches(&mut selected, &mut state.overflow_reported);
    if selected == state.selected {
        return;
    }
    state.selected = selected;
    write_plate_buffer(&mut buffers, &scene.plate_patches, &state.selected, &lod);
    show_plate_slots(&state.pool, &mut slots, state.selected.len());
    let used = state.selected.len();
    grow_plate_pool(&mut commands, &mut state.pool, &scene, used);
}

/// The plates' patches the camera sees: inside the horizon and the view frustum.
fn visible_plate_patches(
    view: &PlateView,
    coverage: &PlateCoverage,
    frustum: &Frustum,
    lod: &GlobeLod,
    camera_km: DVec3,
) -> Vec<PlatePatch> {
    let mut selected = Vec::new();
    select_plate_patches(
        camera_km,
        &PlatesAt {
            order: &view.order,
            current: &view.current,
            age: &view.age,
        },
        coverage,
        lod,
        true,
        &mut selected,
    );
    selected.retain(|p| {
        view.current
            .get(p.plate.0 as usize)
            .copied()
            .flatten()
            .is_some_and(|q| frustum.intersects_sphere(&plate_patch_sphere(p, q, lod), false))
    });
    selected
}

/// Keeps the patches the pool holds, warning once when there are more.
fn cap_plate_patches(selected: &mut Vec<PlatePatch>, overflow_reported: &mut bool) {
    if selected.len() > MAX_PLATE_PATCHES && !*overflow_reported {
        *overflow_reported = true;
        warn!(
            selected = selected.len(),
            max = MAX_PLATE_PATCHES,
            "more plate patches selected than the pool holds; the last are not drawn"
        );
    }
    selected.truncate(MAX_PLATE_PATCHES);
}

/// Writes the selected patches into the plate buffer, in draw order.
fn write_plate_buffer(
    buffers: &mut Assets<ShaderBuffer>,
    handle: &Handle<ShaderBuffer>,
    selected: &[PlatePatch],
    lod: &GlobeLod,
) {
    let instances: Vec<GlobePatchInstance> = selected
        .iter()
        .map(|p| plate_patch_instance(p, lod))
        .collect();
    if let Some(mut buffer) = buffers.get_mut(handle)
        && let Some(data) = buffer.cast_slice_mut::<u8>()
    {
        data.copy_from_slice(&patch_buffer_bytes(&instances, MAX_PLATE_PATCHES));
    }
}

/// Slots past the selection are empty; hidden, they don't run the patch's vertices at all.
/// Ties between plates are settled in the shader, not by the draw order.
fn slot_visibility(slot: usize, used: usize) -> Visibility {
    if slot < used {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn show_plate_slots(
    pool: &[Entity],
    slots: &mut Query<&mut Visibility, With<GlobePatchSlot>>,
    used: usize,
) {
    for (slot, &entity) in pool.iter().enumerate() {
        if let Ok(mut visibility) = slots.get_mut(entity) {
            visibility.set_if_neq(slot_visibility(slot, used));
        }
    }
}

/// Grows the plate patch pool in whole chunks to hold `used` patches.
fn grow_plate_pool(
    commands: &mut Commands,
    pool: &mut Vec<Entity>,
    scene: &GlobeScene,
    used: usize,
) {
    let want = used
        .div_ceil(POOL_CHUNK)
        .saturating_mul(POOL_CHUNK)
        .min(MAX_PLATE_PATCHES);
    for slot in pool.len()..want {
        let entity = commands
            .spawn((
                Name::new("Plate patch"),
                GlobePatchSlot { slot: slot as u32 },
                Mesh3d(scene.patch_mesh.clone()),
                MeshMaterial3d(scene.plate.clone()),
                MeshTag::new(slot as u32),
                Transform::IDENTITY,
                slot_visibility(slot, used),
                NoFrustumCulling,
                RenderLayers::layer(DEEP_LAYER),
            ))
            .id();
        pool.push(entity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::cube::CubeFace;
    use timefly_core::globe::lod::GLOBE_PATCH_QUADS;

    #[test]
    fn slots_past_the_selection_are_hidden() {
        assert_eq!(slot_visibility(0, 2), Visibility::Inherited);
        assert_eq!(slot_visibility(1, 2), Visibility::Inherited);
        assert_eq!(slot_visibility(2, 2), Visibility::Hidden);
        assert_eq!(slot_visibility(0, 0), Visibility::Hidden);
    }

    #[test]
    fn plate_patches_past_the_pool_are_dropped_with_one_warning() {
        let one = PlatePatch {
            plate: PlateIndex(1),
            patch: GlobePatch {
                face: CubeFace::PosX,
                lod: 0,
                origin: [0, 0],
            },
        };
        let mut selected = vec![one; MAX_PLATE_PATCHES + 3];
        let mut reported = false;
        cap_plate_patches(&mut selected, &mut reported);
        assert_eq!(selected.len(), MAX_PLATE_PATCHES);
        assert!(reported);
        let mut few = vec![one; 2];
        cap_plate_patches(&mut few, &mut reported);
        assert_eq!(few.len(), 2);
    }

    #[test]
    fn a_plate_patch_sphere_holds_the_patch_lifted_and_rotated() {
        let lod = GlobeLod::standard();
        let q = Quat::from_euler(EulerRot::XYZ, 0.4, -1.1, 0.7);
        for (face, origin, level) in [
            (CubeFace::PosX, [0, 0], 0),
            (CubeFace::NegZ, [4096, 2048], 4),
            (CubeFace::PosY, [0, 0], lod.root_lod()),
        ] {
            let patch = PlatePatch {
                plate: PlateIndex(3),
                patch: GlobePatch {
                    face,
                    origin,
                    lod: level,
                },
            };
            let sphere = plate_patch_sphere(&patch, q, &lod);
            let n = lod.cells_per_face();
            let side = patch.patch.cells(&lod);
            for a in 0..=8 {
                for b in 0..=8 {
                    let c = [origin[0] + side * a / 8, origin[1] + side * b / 8];
                    let d = q.as_dquat().normalize() * key_dir(lattice_key(face, c, n));
                    for r in [
                        EARTH_RADIUS_KM - GLOBE_MAX_RELIEF_KM,
                        EARTH_RADIUS_KM + GLOBE_MAX_RELIEF_KM,
                    ] {
                        let gap = (d * r).as_vec3().distance(Vec3::from(sphere.center));
                        assert!(
                            gap <= sphere.radius,
                            "{face:?} lod {level}: {gap} > {}",
                            sphere.radius
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn instances_pack_like_the_shader() {
        let lod = GlobeLod::standard();
        let patch = GlobePatch {
            face: CubeFace::NegY,
            origin: [256, 512],
            lod: 3,
        };
        let inst = patch_instance(&patch, &lod);
        let swap = u32::from(face_swaps_axes(CubeFace::NegY)) << 3;
        assert_eq!(inst.cells, [3 | swap, 256, 512, 3]);
        assert_eq!(inst.morph[2], lod.quad_m(3));
        assert_eq!(inst.morph[3], lod.cells_per_face() as f32);
        assert_eq!(PATCH_INSTANCE_BYTES, 32);
        let bytes = patch_buffer_bytes(&[inst, inst], MAX_GLOBE_PATCHES);
        assert_eq!(bytes.len(), MAX_GLOBE_PATCHES * 32);
        assert_eq!(&bytes[32..64], bytemuck::bytes_of(&inst));
        assert!(bytes[64..].iter().all(|&b| b == 0));
        // A plate patch keeps the face and swap bits under its plate index.
        let plate = plate_patch_instance(
            &PlatePatch {
                plate: PlateIndex(37),
                patch,
            },
            &lod,
        );
        assert_eq!(plate.cells[0] & 15, inst.cells[0]);
        assert_eq!(plate.cells[0] >> 4, 37);
        assert_eq!(plate.cells[1..], inst.cells[1..]);
    }

    #[test]
    fn the_lowest_source_id_draws_last() {
        // Ranks by plate index: plate 2 has the lowest source ID.
        let order = plate_draw_order(&[1, 2, 0, 3]);
        assert_eq!(
            order,
            [3, 1, 0, 2].map(PlateIndex).to_vec(),
            "descending rank"
        );
    }

    /// `globe_lod.wesl` and `globe.wesl` mirror the core's constants.
    #[test]
    fn the_shader_mirrors_the_patch_quads() {
        let lod_wesl = include_str!("../../../timefly/assets/shaders/globe_lod.wesl");
        assert!(lod_wesl.contains(&format!(
            "const GLOBE_PATCH_QUADS: u32 = {GLOBE_PATCH_QUADS}u;"
        )));
        let faces = [
            (CubeFace::PosX, "case 0u"),
            (CubeFace::NegX, "case 1u"),
            (CubeFace::PosY, "case 2u"),
            (CubeFace::NegY, "case 3u"),
            (CubeFace::PosZ, "case 4u"),
        ];
        for (face, case) in faces {
            assert_eq!(face as u32, case[5..6].parse::<u32>().unwrap());
            assert!(lod_wesl.contains(case));
        }
    }

    #[test]
    fn the_grid_mesh_has_the_patch_vertices() {
        let mesh = patch_grid_mesh(GLOBE_PATCH_QUADS);
        let n = (GLOBE_PATCH_QUADS + 1) as usize;
        assert_eq!(mesh.count_vertices(), n * n);
        assert_eq!(
            mesh.indices().unwrap().len(),
            6 * (GLOBE_PATCH_QUADS * GLOBE_PATCH_QUADS) as usize
        );
    }
}
