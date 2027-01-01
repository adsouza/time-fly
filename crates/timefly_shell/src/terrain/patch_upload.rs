//! The changed bytes of the terrain's patch buffer. The camera's header (some hundred bytes of
//! over a megabyte) changes every frame the fly moves; an asset changed the usual way is copied
//! to the render world and to the GPU whole. So the buffer's own bytes are kept up to date
//! without telling the asset system, and each changed part goes to the GPU by itself.

use std::ops::Range;

use bevy::asset::AssetId;
use bevy::prelude::*;
use bevy::render::render_asset::{RenderAssets, prepare_assets};
use bevy::render::renderer::RenderQueue;
use bevy::render::storage::{GpuShaderBuffer, ShaderBuffer};
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};

/// One changed part of a buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    buffer: AssetId<ShaderBuffer>,
    at: usize,
    bytes: Vec<u8>,
}

/// The parts changed since the render world last took them. Only there where the app renders;
/// without it a change marks the whole asset.
#[derive(Resource, Debug, Default)]
pub(crate) struct ChangedParts(Vec<Part>);

/// The parts still to write: a new buffer's wait until it is on the GPU.
#[derive(Resource, Debug, Default)]
struct PartsToWrite(Vec<Part>);

pub(super) fn add_patch_upload(app: &mut App) {
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .init_resource::<PartsToWrite>()
        .add_systems(ExtractSchedule, take_parts)
        .add_systems(
            Render,
            write_parts
                .in_set(RenderSystems::PrepareAssets)
                .after(prepare_assets::<GpuShaderBuffer>),
        );
    app.init_resource::<ChangedParts>();
}

/// Hands `change` the buffer's bytes, and sends the GPU the parts it says it changed.
pub(super) fn change_parts<const N: usize>(
    buffers: &mut Assets<ShaderBuffer>,
    parts: Option<&mut ChangedParts>,
    id: AssetId<ShaderBuffer>,
    change: impl FnOnce(&mut [u8]) -> [Option<Range<usize>>; N],
) {
    let Some(parts) = parts else {
        if let Some(mut buffer) = buffers.get_mut(id)
            && let Some(bytes) = buffer.cast_slice_mut::<u8>()
        {
            change(bytes);
        }
        return;
    };
    let Some(bytes) = buffers
        .get_mut_untracked(id)
        .and_then(|buffer| buffer.cast_slice_mut::<u8>())
    else {
        return;
    };
    let changed = change(bytes);
    parts
        .0
        .extend(changed.into_iter().flatten().map(|range| Part {
            buffer: id,
            at: range.start,
            bytes: bytes[range].to_vec(),
        }));
}

fn take_parts(mut main: ResMut<MainWorld>, mut waiting: ResMut<PartsToWrite>) {
    let Some(mut changed) = main.get_resource_mut::<ChangedParts>() else {
        return;
    };
    if changed.0.is_empty() {
        return;
    }
    waiting.0.append(&mut changed.0);
    // One terrain is drawn at a time: parts of an earlier one's buffer are no longer wanted.
    if let Some(last) = waiting.0.last().map(|part| part.buffer) {
        waiting.0.retain(|part| part.buffer == last);
    }
}

#[cfg(not(feature = "webgl"))]
fn write_parts(
    mut waiting: ResMut<PartsToWrite>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    queue: Res<RenderQueue>,
) {
    waiting.0.retain(|part| {
        let Some(gpu) = buffers.get(part.buffer) else {
            return true;
        };
        queue.write_buffer(&gpu.buffer, part.at as u64, &part.bytes);
        false
    });
}

/// [`write_parts`] into the buffer's texture and header uniform buffer ([`crate::gpu_table`]).
#[cfg(feature = "webgl")]
fn write_parts(
    mut waiting: ResMut<PartsToWrite>,
    images: Res<RenderAssets<bevy::render::texture::GpuImage>>,
    buffers: Res<RenderAssets<GpuShaderBuffer>>,
    queue: Res<RenderQueue>,
) {
    waiting.0.retain(|part| {
        !crate::gpu_table::write_part(&queue, &images, &buffers, part.buffer, part.at, &part.bytes)
    });
}

#[cfg(test)]
mod tests {
    use bevy::asset::RenderAssetUsages;

    use super::*;

    fn buffer() -> (Assets<ShaderBuffer>, AssetId<ShaderBuffer>) {
        let mut buffers = Assets::<ShaderBuffer>::default();
        let new = ShaderBuffer::new(vec![0u8; 64], RenderAssetUsages::default());
        // The handle's drop is only seen by an asset server.
        let id = buffers.add(new).id();
        (buffers, id)
    }

    #[test]
    fn only_the_changed_parts_go_to_the_gpu() {
        let (mut buffers, id) = buffer();
        let mut parts = ChangedParts::default();
        change_parts(&mut buffers, Some(&mut parts), id, |bytes| {
            bytes[4..8].fill(1);
            bytes[32..40].fill(2);
            [Some(4..8), None, Some(32..40)]
        });
        let part = |at, bytes| Part {
            buffer: id,
            at,
            bytes,
        };
        assert_eq!(parts.0, [part(4, vec![1; 4]), part(32, vec![2; 8])]);
        let kept = buffers.get(id).unwrap().cast_slice::<u8>().unwrap();
        assert_eq!((&kept[4..8], &kept[32..40]), (&[1u8; 4][..], &[2u8; 8][..]));
    }

    #[test]
    fn a_new_terrain_drops_the_parts_of_the_one_before() {
        let (mut buffers, old) = buffer();
        let new = buffers
            .add(ShaderBuffer::new(
                vec![0u8; 64],
                RenderAssetUsages::default(),
            ))
            .id();
        let mut world = World::new();
        world.init_resource::<PartsToWrite>();
        for id in [old, new] {
            let mut main = MainWorld::default();
            let mut parts = ChangedParts::default();
            change_parts(&mut buffers, Some(&mut parts), id, |_| [Some(0..4)]);
            main.insert_resource(parts);
            world.insert_resource(main);
            world.run_system_cached(take_parts).unwrap();
        }
        let waiting = &world.resource::<PartsToWrite>().0;
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].buffer, new);
    }
}
