//! The recent globe's level-of-detail patches in the game (Plan B step 2): the land near the
//! fly stands up in real geometry at the detail the shading shows, instead of a 1° sphere.
//!
//! Each frame [`update_globe_patches`] selects the patches for the globe camera
//! ([`select_globe_patches`], `timefly_core::globe::lod`) when it has moved, writes them into
//! the recent material's patch buffer (slot `i` is drawn by the pooled entity whose
//! [`MeshTag`] is `i`), and shows, hides and bounds the pool's entities. They share one grid
//! mesh ([`patch_grid_mesh`]); `globe.wesl` places each vertex (`globe_lod.wesl`) and lifts it
//! by the drawn surface. As the region terrain's pool, the pool only grows, up to
//! [`MAX_GLOBE_PATCHES`], and spare entities stay hidden.

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, RenderLayers};
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use bytemuck::{Pod, Zeroable};
use timefly_core::globe::lod::{
    GLOBE_MAX_RELIEF_KM, GlobeLod, GlobePatch, face_swaps_axes, patch_bounds_km,
    select_globe_patches,
};

use super::{GlobeCamera, GlobeScene, RECENT_LAYER};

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

/// The patch buffer's bytes: `MAX_GLOBE_PATCHES` slots, the instances first, the rest zero.
pub fn patch_buffer_bytes(instances: &[GlobePatchInstance]) -> Vec<u8> {
    let mut bytes = vec![0u8; MAX_GLOBE_PATCHES * PATCH_INSTANCE_BYTES];
    let used = instances.len().min(MAX_GLOBE_PATCHES);
    let packed: &[u8] = bytemuck::cast_slice(&instances[..used]);
    bytes[..packed.len()].copy_from_slice(packed);
    bytes
}

/// An empty patch buffer, for the material before the first selection.
pub fn patch_buffer() -> ShaderBuffer {
    ShaderBuffer::new(patch_buffer_bytes(&[]), RenderAssetUsages::default())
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
        data.copy_from_slice(&patch_buffer_bytes(&instances));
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

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::cube::CubeFace;
    use timefly_core::globe::lod::GLOBE_PATCH_QUADS;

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
        let bytes = patch_buffer_bytes(&[inst, inst]);
        assert_eq!(bytes.len(), MAX_GLOBE_PATCHES * 32);
        assert_eq!(&bytes[32..64], bytemuck::bytes_of(&inst));
        assert!(bytes[64..].iter().all(|&b| b == 0));
    }

    /// `globe_lod.wesl` and `globe.wesl` mirror the core's constants.
    #[test]
    fn the_shader_mirrors_the_patch_quads() {
        let lod_wesl = include_str!("../../assets/shaders/globe_lod.wesl");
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
