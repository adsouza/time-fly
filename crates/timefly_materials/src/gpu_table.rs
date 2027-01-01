//! The tables the shaders read: lists of the game's own, such as the terrain's patches.
//!
//! A table is a [`ShaderBuffer`], which the materials bind as a read-only storage buffer. WebGL2 has
//! none, so the build for it (the `webgl` feature) lends the shaders the same bytes in a texture,
//! and gives them the [`TABLE_TEXTURES`] def; `table.wesl` reads it. What fills the tables is the
//! same everywhere: only what binds one ([`Table`]) and what goes to the GPU differ.
//!
//! WebGL2 also lets a shader read no more than 16 textures, so the globe's plates, with five tables,
//! put them in the layers of one ([`TableStack`]).

use bevy_asset::Handle;
use bevy_math::UVec2;
use bevy_render::storage::ShaderBuffer;

#[cfg(feature = "webgl")]
pub use textures::{
    Table, TablePlugin, TableStack, encode_uniform, prepare_sampler, prepare_table_texture,
    prepare_texture, prepare_uniform_buffer, sampler_layout_entry, texture_layout_entry,
    uniform_buffer_layout_entry, write_part,
};

/// A table as a material binds it.
#[cfg(not(feature = "webgl"))]
pub type Table = Handle<ShaderBuffer>;

/// `buffer` for a material to bind.
#[cfg(not(feature = "webgl"))]
pub fn table(buffer: &Handle<ShaderBuffer>) -> Table {
    buffer.clone()
}

/// `buffer` for a material to bind.
#[cfg(feature = "webgl")]
pub fn table(buffer: &Handle<ShaderBuffer>) -> Table {
    Table::of(buffer)
}

/// Bytes of the terrain patch buffer header (`TerrainParams`) mirrored into a native uniform
/// buffer on WebGL2 so shaders read it from registers instead of 9 `textureLoad` calls.
pub const HEADER_UNIFORM_BYTES: usize = 144;

/// How a `ShaderBuffer` is uploaded on WebGL2 based on its `BufferUsages`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "webgl"), allow(dead_code, reason = "WebGL2 only"))]
enum BufferUpload {
    TableOnly,
    UniformOnly,
    TableAndHeaderUniform,
}

#[cfg_attr(not(feature = "webgl"), allow(dead_code, reason = "WebGL2 only"))]
fn classify_buffer_usage(usage: bevy_render::render_resource::BufferUsages) -> BufferUpload {
    use bevy_render::render_resource::BufferUsages;
    match (
        usage.contains(BufferUsages::STORAGE),
        usage.contains(BufferUsages::UNIFORM),
    ) {
        (true, true) => BufferUpload::TableAndHeaderUniform,
        (false, true) => BufferUpload::UniformOnly,
        _ => BufferUpload::TableOnly,
    }
}

/// The shaders' def for tables in textures.
pub const TABLE_TEXTURES: &str = "TABLE_TEXTURES";

/// The textures that stand in for the tables, `TABLE_WIDTH` texels wide at most: every WebGL2
/// device takes 2048 (`table.wesl` has it as a power of two).
pub const TABLE_WIDTH: u32 = 2048;

/// The size of the texture for a table of `rows` rows of 16 bytes, with one texel more for how many
/// there are.
#[cfg_attr(not(feature = "webgl"), allow(dead_code, reason = "WebGL2 only"))]
fn table_size(rows: u32) -> UVec2 {
    let texels = rows + 1;
    UVec2::new(
        texels.next_power_of_two().min(TABLE_WIDTH),
        texels.div_ceil(TABLE_WIDTH),
    )
}

/// The texels of a table's texture of `size`: its `bytes`, zeros, and last the number of its rows.
#[cfg_attr(not(feature = "webgl"), allow(dead_code, reason = "WebGL2 only"))]
fn table_texels(bytes: &[u8], rows: u32, size: UVec2) -> Vec<u8> {
    let mut texels = vec![0; (size.x * size.y) as usize * 16];
    texels[..bytes.len()].copy_from_slice(bytes);
    let last = texels.len() - 16;
    texels[last..last + 4].copy_from_slice(&rows.to_le_bytes());
    texels
}

/// The stretches of the texture that `count` texels of a table from `first` on lie in: the texel
/// each starts at, and its size.
#[cfg_attr(not(feature = "webgl"), allow(dead_code, reason = "WebGL2 only"))]
fn stretches(first: u32, count: u32) -> impl Iterator<Item = (UVec2, UVec2)> {
    let end = first + count;
    let mut at = first;
    std::iter::from_fn(move || {
        if at >= end {
            return None;
        }
        let place = UVec2::new(at % TABLE_WIDTH, at / TABLE_WIDTH);
        let whole_rows = (end - at) / TABLE_WIDTH;
        let size = if place.x == 0 && whole_rows > 0 {
            UVec2::new(TABLE_WIDTH, whole_rows)
        } else {
            UVec2::new((TABLE_WIDTH - place.x).min(end - at), 1)
        };
        at += size.x * size.y;
        Some((place, size))
    })
}

#[cfg(feature = "webgl")]
mod textures {
    use std::collections::HashMap;

    use bevy_app::{App, Plugin};
    use bevy_asset::{AssetId, Assets, Handle, uuid::Uuid, uuid_handle};
    use bevy_ecs::prelude::{IntoScheduleConfigs, Res, ResMut, Resource};
    use bevy_ecs::system::SystemParam;
    use bevy_image::Image;
    use bevy_log::warn;
    use bevy_math::UVec2;
    use bevy_reflect::Reflect;
    use bevy_render::extract_resource::{ExtractResource, ExtractResourcePlugin};
    use bevy_render::render_asset::{ExtractedAssets, RenderAssets, prepare_assets};
    use bevy_render::render_resource::*;
    use bevy_render::renderer::{RenderDevice, RenderQueue};
    use bevy_render::storage::{
        GpuShaderBuffer, RenderChangedShaderBuffers, ShaderBuffer, ShaderBufferData,
    };
    use bevy_render::texture::{DefaultImageSampler, GpuImage};
    use bevy_render::{Render, RenderApp, RenderSystems};
    use bevy_shader::Shader;
    use bevy_utils::default;

    use super::{HEADER_UNIFORM_BYTES, TABLE_TEXTURES, stretches, table_size, table_texels};

    const TABLE_SHADER: Handle<Shader> = uuid_handle!("b0a3c1de-52f7-4c0b-9b9c-6e1f6a7d2c01");

    /// A table as a material binds it: a buffer, and the texture that holds its bytes.
    #[derive(Clone, Debug, Default, PartialEq, Reflect)]
    pub struct Table {
        buffer: Handle<ShaderBuffer>,
        texture: Handle<Image>,
    }

    impl Table {
        pub(super) fn of(buffer: &Handle<ShaderBuffer>) -> Table {
            Table {
                buffer: buffer.clone(),
                texture: Handle::Uuid(texture_uuid(buffer.id()), default()),
            }
        }

        pub fn buffer(&self) -> &Handle<ShaderBuffer> {
            &self.buffer
        }
    }

    impl std::ops::Deref for Table {
        type Target = Handle<ShaderBuffer>;

        fn deref(&self) -> &Handle<ShaderBuffer> {
            &self.buffer
        }
    }

    impl<'a> From<&'a Table> for Option<&'a Handle<Image>> {
        fn from(table: &'a Table) -> Self {
            Some(&table.texture)
        }
    }

    /// The asset ID of the texture that holds `buffer`'s bytes.
    fn texture_uuid(buffer: AssetId<ShaderBuffer>) -> Uuid {
        const KIND: u64 = 0x7461_626c_6573_0001;
        match buffer {
            AssetId::Index { index, .. } => Uuid::from_u64_pair(KIND, index.to_bits()),
            AssetId::Uuid { uuid } => Uuid::from_u128(uuid.as_u128() ^ u128::from(KIND)),
        }
    }

    /// The tables that share one texture, a layer each: the first one's.
    #[derive(Resource, ExtractResource, Clone, Debug)]
    #[extract_app(bevy_render::RenderApp)]
    pub struct TableStack(pub Vec<Handle<ShaderBuffer>>);

    /// The bytes of the stack's tables, for when its texture has to grow.
    #[derive(Resource, Default)]
    struct StackBytes(HashMap<AssetId<ShaderBuffer>, Vec<u8>>);

    /// Keeps the tables' textures, and tells the shaders to read them.
    pub struct TablePlugin;

    impl Plugin for TablePlugin {
        #[tracing::instrument(name = "TablePlugin::build", level = "debug", skip_all)]
        fn build(&self, app: &mut App) {
            app.world_mut()
                .resource_mut::<Assets<Shader>>()
                .insert(
                    TABLE_SHADER.id(),
                    Shader::from_wesl(
                        include_str!("../../timefly/assets/shaders/table.wesl"),
                        "embedded://timefly/table.wesl",
                    ),
                )
                .expect("the tables' shader has a fixed asset ID");
            app.add_plugins(ExtractResourcePlugin::<TableStack>::default());
        }

        // The other plugins have added their shaders by now, and nothing has compiled them yet.
        fn finish(&self, app: &mut App) {
            let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
            let ours: Vec<_> = shaders
                .iter()
                .filter(|(_, shader)| shader.path.starts_with("embedded://timefly/"))
                .map(|(id, _)| id)
                .collect();
            for id in ours {
                if let Some(mut shader) = shaders.get_mut(id) {
                    shader.shader_defs.push(TABLE_TEXTURES.into());
                }
            }
            let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
                return;
            };
            render_app.init_resource::<StackBytes>().add_systems(
                Render,
                keep_textures
                    .in_set(RenderSystems::PrepareAssets)
                    .before(prepare_assets::<GpuShaderBuffer>)
                    .before(prepare_assets::<GpuImage>),
            );
        }
    }

    /// What a texture is made with.
    #[derive(SystemParam)]
    struct Gpu<'w> {
        device: Res<'w, RenderDevice>,
        queue: Res<'w, RenderQueue>,
        sampler: Res<'w, DefaultImageSampler>,
        images: ResMut<'w, RenderAssets<GpuImage>>,
    }

    impl Gpu<'_> {
        /// The texture `id`, `size` and of `layers` layers. True where it's a new one.
        fn texture(&mut self, id: AssetId<Image>, size: UVec2, layers: Option<u32>) -> bool {
            let extent = Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: layers.unwrap_or(1),
            };
            if self
                .images
                .get(id)
                .is_some_and(|image| image.texture_descriptor.size == extent)
            {
                return false;
            }
            let texture_descriptor = TextureDescriptor {
                label: Some("table"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba32Uint,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[] as &'static [TextureFormat],
            };
            let texture = self.device.create_texture(&texture_descriptor);
            let texture_view_descriptor = TextureViewDescriptor {
                dimension: Some(match layers {
                    Some(_) => TextureViewDimension::D2Array,
                    None => TextureViewDimension::D2,
                }),
                ..default()
            };
            let image = GpuImage {
                texture_view: texture.create_view(&texture_view_descriptor),
                texture,
                sampler: (**self.sampler).clone(),
                texture_descriptor,
                texture_view_descriptor: Some(texture_view_descriptor),
                had_data: true,
            };
            self.images.insert(id, image);
            true
        }

        fn write(&self, id: AssetId<Image>, layer: u32, at: UVec2, size: UVec2, texels: &[u8]) {
            if let Some(image) = self.images.get(id) {
                write_texels(&self.queue, image, layer, at, size, texels);
            }
        }
    }

    /// Writes `size` texels of 16 bytes at `at`.
    fn write_texels(
        queue: &RenderQueue,
        image: &GpuImage,
        layer: u32,
        at: UVec2,
        size: UVec2,
        texels: &[u8],
    ) {
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &image.texture,
                mip_level: 0,
                origin: Origin3d {
                    x: at.x,
                    y: at.y,
                    z: layer,
                },
                aspect: TextureAspect::All,
            },
            texels,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.x * 16),
                rows_per_image: None,
            },
            Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Layout entry for a uniform buffer bound in a manual WebGL2 `AsBindGroup` impl.
    pub fn uniform_buffer_layout_entry(
        binding: u32,
        visibility: ShaderStages,
    ) -> BindGroupLayoutEntry {
        BindGroupLayoutEntry {
            binding,
            visibility,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }
    }

    /// Binds a prepared uniform `ShaderBuffer`. Retries next frame until `keep_textures` has
    /// created the real uniform buffer, avoiding Bevy's 1-byte `FallbackBuffer`.
    pub fn prepare_uniform_buffer(
        buffers: &RenderAssets<GpuShaderBuffer>,
        handle: &Handle<ShaderBuffer>,
    ) -> Result<UnpreparedBindingResource, AsBindGroupError> {
        buffers
            .get(handle.id())
            .ok_or(AsBindGroupError::RetryNextUpdate)?;
        Ok(UnpreparedBindingResource::ShaderBuffer(handle.clone()))
    }

    /// Encodes an inline `ShaderType` uniform into a GPU buffer binding resource.
    pub fn encode_uniform<T: ShaderType + encase::internal::WriteInto>(
        device: &RenderDevice,
        value: &T,
    ) -> UnpreparedBindingResource {
        let mut buffer = encase::UniformBuffer::new(Vec::new());
        buffer.write(value).unwrap();
        UnpreparedBindingResource::Buffer(device.create_buffer_with_data(&BufferInitDescriptor {
            label: None,
            usage: BufferUsages::UNIFORM,
            contents: buffer.as_ref(),
        }))
    }

    /// Layout entry for a texture bound in a manual WebGL2 `AsBindGroup` impl.
    pub fn texture_layout_entry(
        binding: u32,
        visibility: ShaderStages,
        sample_type: TextureSampleType,
        view_dimension: TextureViewDimension,
    ) -> BindGroupLayoutEntry {
        BindGroupLayoutEntry {
            binding,
            visibility,
            ty: BindingType::Texture {
                sample_type,
                view_dimension,
                multisampled: false,
            },
            count: None,
        }
    }

    /// Binds a prepared `GpuImage` view, retrying next frame if it is not yet uploaded.
    pub fn prepare_texture(
        images: &RenderAssets<GpuImage>,
        handle: &Handle<Image>,
        view_dimension: TextureViewDimension,
    ) -> Result<UnpreparedBindingResource, AsBindGroupError> {
        let image = images
            .get(handle.id())
            .ok_or(AsBindGroupError::RetryNextUpdate)?;
        Ok(UnpreparedBindingResource::TextureView(
            view_dimension,
            image.texture_view.clone(),
        ))
    }

    /// Binds a `Table`'s backing `Rgba32Uint` 2D texture, retrying next frame if not yet uploaded.
    pub fn prepare_table_texture(
        images: &RenderAssets<GpuImage>,
        table: &Table,
    ) -> Result<UnpreparedBindingResource, AsBindGroupError> {
        prepare_texture(images, &table.texture, TextureViewDimension::D2)
    }

    /// Layout entry for a sampler bound in a manual WebGL2 `AsBindGroup` impl.
    pub fn sampler_layout_entry(
        binding: u32,
        visibility: ShaderStages,
        sampler_type: SamplerBindingType,
    ) -> BindGroupLayoutEntry {
        BindGroupLayoutEntry {
            binding,
            visibility,
            ty: BindingType::Sampler(sampler_type),
            count: None,
        }
    }

    /// Binds a prepared `GpuImage` sampler, retrying next frame if it is not yet uploaded.
    pub fn prepare_sampler(
        images: &RenderAssets<GpuImage>,
        handle: &Handle<Image>,
        sampler_type: SamplerBindingType,
    ) -> Result<UnpreparedBindingResource, AsBindGroupError> {
        let image = images
            .get(handle.id())
            .ok_or(AsBindGroupError::RetryNextUpdate)?;
        Ok(UnpreparedBindingResource::Sampler(
            sampler_type,
            image.sampler.clone(),
        ))
    }

    /// Writes `bytes` over a table's, from `at` on, both whole rows of 16. On WebGL2, bytes within
    /// [`HEADER_UNIFORM_BYTES`] go straight to the header uniform buffer (skipping
    /// `texSubImage2D`). False while the target buffer or texture does not exist yet.
    pub fn write_part(
        queue: &RenderQueue,
        images: &RenderAssets<GpuImage>,
        buffers: &RenderAssets<GpuShaderBuffer>,
        table: AssetId<ShaderBuffer>,
        at: usize,
        bytes: &[u8],
    ) -> bool {
        let mut tex_at = at;
        let mut tex_bytes = bytes;
        if at < HEADER_UNIFORM_BYTES {
            let Some(gpu_buf) = buffers.get(table) else {
                return false;
            };
            let take = (HEADER_UNIFORM_BYTES - at).min(bytes.len());
            queue.write_buffer(&gpu_buf.buffer, at as u64, &bytes[..take]);
            if take == bytes.len() {
                return true;
            }
            tex_at += take;
            tex_bytes = &bytes[take..];
        }
        let texture = AssetId::Uuid {
            uuid: texture_uuid(table),
        };
        let Some(image) = images.get(texture) else {
            return false;
        };
        debug_assert!(tex_at.is_multiple_of(16) && tex_bytes.len().is_multiple_of(16));
        let first = (tex_at / 16) as u32;
        for (place, size) in stretches(first, (tex_bytes.len() / 16) as u32) {
            let from = (place.y * super::TABLE_WIDTH + place.x - first) as usize * 16;
            let texels = &tex_bytes[from..from + (size.x * size.y) as usize * 16];
            write_texels(queue, image, 0, place, size, texels);
        }
        true
    }

    fn upsert_uniform_buffer(
        device: &RenderDevice,
        queue: &RenderQueue,
        gpu_buffers: &mut RenderAssets<GpuShaderBuffer>,
        changed_buffers: &mut RenderChangedShaderBuffers,
        id: AssetId<ShaderBuffer>,
        label: std::borrow::Cow<'static, str>,
        bytes: &[u8],
    ) {
        let usage = BufferUsages::UNIFORM | BufferUsages::COPY_DST;
        if let Some(prev) = gpu_buffers.get(id)
            && prev.buffer.size() == bytes.len() as u64
            && prev.buffer_usage == usage
        {
            queue.write_buffer(&prev.buffer, 0, bytes);
            return;
        }
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some(&*label),
            size: bytes.len() as u64,
            usage,
            mapped_at_creation: true,
        });
        buffer
            .get_mapped_range_mut(..bytes.len() as u64)
            .unwrap()
            .copy_from_slice(bytes);
        buffer.unmap();
        gpu_buffers.insert(
            id,
            GpuShaderBuffer {
                buffer,
                label,
                buffer_usage: usage,
                had_data: true,
            },
        );
        changed_buffers.insert(id);
    }

    /// Puts the tables that changed in their textures (and uniform buffers where marked
    /// `BufferUsages::UNIFORM`), in the place of storage buffers.
    fn keep_textures(
        mut tables: ResMut<ExtractedAssets<GpuShaderBuffer>>,
        stack: Option<Res<TableStack>>,
        mut stacked: ResMut<StackBytes>,
        mut gpu_buffers: ResMut<RenderAssets<GpuShaderBuffer>>,
        mut changed_buffers: ResMut<RenderChangedShaderBuffers>,
        mut gpu: Gpu,
    ) {
        let texture = |table: AssetId<ShaderBuffer>| AssetId::Uuid {
            uuid: texture_uuid(table),
        };
        for id in tables.removed.drain() {
            gpu.images.remove(texture(id));
            gpu_buffers.remove(id);
            stacked.0.remove(&id);
        }
        let mut changed = Vec::new();
        for (id, table) in tables.extracted.drain(..) {
            let ShaderBufferData::Initialized {
                mut data,
                buffer_size,
            } = table.data
            else {
                continue;
            };
            let usage = table.buffer_usage;
            let upload = super::classify_buffer_usage(usage);
            if upload == super::BufferUpload::UniformOnly {
                let target = (buffer_size as usize).max(16).next_multiple_of(16);
                data.resize(target, 0);
                upsert_uniform_buffer(
                    &gpu.device,
                    &gpu.queue,
                    &mut gpu_buffers,
                    &mut changed_buffers,
                    id,
                    table.label,
                    &data,
                );
                continue;
            }
            data.resize((buffer_size as usize).next_multiple_of(16), 0);
            if upload == super::BufferUpload::TableAndHeaderUniform {
                let mut header = [0u8; HEADER_UNIFORM_BYTES];
                let copy = data.len().min(HEADER_UNIFORM_BYTES);
                header[..copy].copy_from_slice(&data[..copy]);
                upsert_uniform_buffer(
                    &gpu.device,
                    &gpu.queue,
                    &mut gpu_buffers,
                    &mut changed_buffers,
                    id,
                    table.label,
                    &header,
                );
            }
            if stack
                .as_ref()
                .is_some_and(|stack| stack.0.iter().any(|table| table.id() == id))
            {
                stacked.0.insert(id, data.to_vec());
                changed.push(id);
                continue;
            }
            let rows = (data.len() / 16) as u32;
            let size = table_size(rows);
            gpu.texture(texture(id), size, None);
            gpu.write(
                texture(id),
                0,
                UVec2::ZERO,
                size,
                &table_texels(&data, rows, size),
            );
        }
        if let Some(stack) = stack
            && !changed.is_empty()
        {
            keep_stack(&stack, &stacked, &changed, &mut gpu);
        }
    }

    /// The same for the tables that share a texture, once all are there. Its height leaves room for
    /// the tables to grow in: the material keeps the first texture it is made with.
    fn keep_stack(
        stack: &TableStack,
        stacked: &StackBytes,
        changed: &[AssetId<ShaderBuffer>],
        gpu: &mut Gpu,
    ) {
        let Some(tables) = stack
            .0
            .iter()
            .map(|table| Some((table.id(), stacked.0.get(&table.id())?)))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let texture = AssetId::Uuid {
            uuid: texture_uuid(tables[0].0),
        };
        let row = super::TABLE_WIDTH as usize * 16;
        let needed = tables
            .iter()
            .map(|(_, bytes)| bytes.len().div_ceil(row) as u32)
            .max()
            .unwrap_or(1);
        let held = gpu
            .images
            .get(texture)
            .map_or(0, |image| image.texture_descriptor.size.height);
        if held != 0 && held < needed {
            warn!(
                held,
                needed, "the globe's tables have outgrown their texture"
            );
        }
        let height = if held < needed {
            (needed + needed / 4).next_power_of_two()
        } else {
            held
        };
        let size = UVec2::new(super::TABLE_WIDTH, height);
        let new = gpu.texture(texture, size, Some(tables.len() as u32));
        for (layer, (id, bytes)) in (0..).zip(&tables) {
            if !new && !changed.contains(id) {
                continue;
            }
            for (at, size) in stretches(0, (bytes.len() / 16) as u32) {
                let from = (at.y as usize * row) + at.x as usize * 16;
                let texels = &bytes[from..from + (size.x * size.y) as usize * 16];
                gpu.write(texture, layer, at, size, texels);
            }
        }
    }
}

/// Defines a WebGL2 `AsBindGroup` implementation from one list of bindings so binding numbers,
/// stages, and resource kinds cannot drift between `build_bind_group` and
/// `bind_group_layout_entries`.
#[cfg(feature = "webgl")]
macro_rules! webgl_bind_group {
    (
        $ty:ty,
        label = $label:expr,
        $( $entry:tt ),* $(,)?
    ) => {
        $crate::gpu_table::webgl_bind_group!(
            $ty,
            label = $label,
            data = () => |_: &Self| {},
            $( $entry ),*
        );
    };
    (
        $ty:ty,
        label = $label:expr,
        data = $data:ty => $data_fn:expr,
        $( $entry:tt ),* $(,)?
    ) => {
        #[cfg(feature = "webgl")]
        impl bevy_render::render_resource::AsBindGroup for $ty {
            type Data = $data;
            type Param = (
                bevy_ecs::system::lifetimeless::SRes<
                    bevy_render::render_asset::RenderAssets<bevy_render::texture::GpuImage>,
                >,
                bevy_ecs::system::lifetimeless::SRes<
                    bevy_render::render_asset::RenderAssets<bevy_render::storage::GpuShaderBuffer>,
                >,
            );

            fn label() -> &'static str {
                $label
            }

            fn bind_group_data(&self) -> Self::Data {
                ($data_fn)(self)
            }

            fn build_bind_group(
                &self,
                _layout: &bevy_render::render_resource::BindGroupLayout,
                render_device: &bevy_render::renderer::RenderDevice,
                (images, buffers): &mut bevy_ecs::system::SystemParamItem<'_, '_, Self::Param>,
                _force_no_bindless: bool,
                output: &mut bevy_render::render_resource::BindGroupBuilder,
            ) -> Result<(), bevy_render::render_resource::AsBindGroupError> {
                $(
                    $crate::gpu_table::webgl_bind_group!(
                        @push self, render_device, images, buffers, output, $entry
                    );
                )*
                Ok(())
            }

            fn bind_group_layout_entries(
                _render_device: &bevy_render::renderer::RenderDevice,
                _force_no_bindless: bool,
            ) -> Vec<bevy_render::render_resource::BindGroupLayoutEntry> {
                vec![
                    $( $crate::gpu_table::webgl_bind_group!(@entry $entry) ),*
                ]
            }
        }
    };
    (@stages v) => { bevy_render::render_resource::ShaderStages::VERTEX };
    (@stages f) => { bevy_render::render_resource::ShaderStages::FRAGMENT };
    (@stages vf) => { bevy_render::render_resource::ShaderStages::VERTEX_FRAGMENT };
    (@sample u) => { bevy_render::render_resource::TextureSampleType::Uint };
    (@sample f_nf) => { bevy_render::render_resource::TextureSampleType::Float { filterable: false } };
    (@sample f_lin) => { bevy_render::render_resource::TextureSampleType::Float { filterable: true } };
    (@dim d2) => { bevy_render::render_resource::TextureViewDimension::D2 };
    (@dim arr) => { bevy_render::render_resource::TextureViewDimension::D2Array };
    (@sampler filtering) => { bevy_render::render_resource::SamplerBindingType::Filtering };
    (@push $self:ident, $dev:ident, $images:ident, $buffers:ident, $out:ident,
        (table_tex $binding:expr, $field:ident, $vis:ident)
    ) => {
        $out.push(($binding, $crate::gpu_table::prepare_table_texture($images, &$self.$field)?));
    };
    (@push $self:ident, $dev:ident, $images:ident, $buffers:ident, $out:ident,
        (table_ubo $binding:expr, $field:ident, $vis:ident)
    ) => {
        $out.push(($binding, $crate::gpu_table::prepare_uniform_buffer($buffers, $self.$field.buffer())?));
    };
    (@push $self:ident, $dev:ident, $images:ident, $buffers:ident, $out:ident,
        (uniform $binding:expr, $field:ident, $vis:ident)
    ) => {
        $out.push(($binding, $crate::gpu_table::encode_uniform($dev, &$self.$field)));
    };
    (@push $self:ident, $dev:ident, $images:ident, $buffers:ident, $out:ident,
        (tex $binding:expr, $field:ident, $vis:ident, $sample:ident, $dim:ident)
    ) => {
        $out.push((
            $binding,
            $crate::gpu_table::prepare_texture(
                $images,
                &$self.$field,
                $crate::gpu_table::webgl_bind_group!(@dim $dim),
            )?,
        ));
    };
    (@push $self:ident, $dev:ident, $images:ident, $buffers:ident, $out:ident,
        (sampler $binding:expr, $field:ident, $vis:ident, $sample:ident)
    ) => {
        $out.push((
            $binding,
            $crate::gpu_table::prepare_sampler(
                $images,
                &$self.$field,
                $crate::gpu_table::webgl_bind_group!(@sampler $sample),
            )?,
        ));
    };
    (@entry (table_tex $binding:expr, $field:ident, $vis:ident)) => {
        $crate::gpu_table::texture_layout_entry(
            $binding,
            $crate::gpu_table::webgl_bind_group!(@stages $vis),
            bevy_render::render_resource::TextureSampleType::Uint,
            bevy_render::render_resource::TextureViewDimension::D2,
        )
    };
    (@entry (table_ubo $binding:expr, $field:ident, $vis:ident)) => {
        $crate::gpu_table::uniform_buffer_layout_entry(
            $binding,
            $crate::gpu_table::webgl_bind_group!(@stages $vis),
        )
    };
    (@entry (uniform $binding:expr, $field:ident, $vis:ident)) => {
        $crate::gpu_table::uniform_buffer_layout_entry(
            $binding,
            $crate::gpu_table::webgl_bind_group!(@stages $vis),
        )
    };
    (@entry (tex $binding:expr, $field:ident, $vis:ident, $sample:ident, $dim:ident)) => {
        $crate::gpu_table::texture_layout_entry(
            $binding,
            $crate::gpu_table::webgl_bind_group!(@stages $vis),
            $crate::gpu_table::webgl_bind_group!(@sample $sample),
            $crate::gpu_table::webgl_bind_group!(@dim $dim),
        )
    };
    (@entry (sampler $binding:expr, $field:ident, $vis:ident, $sample:ident)) => {
        $crate::gpu_table::sampler_layout_entry(
            $binding,
            $crate::gpu_table::webgl_bind_group!(@stages $vis),
            $crate::gpu_table::webgl_bind_group!(@sampler $sample),
        )
    };
}

#[cfg(feature = "webgl")]
pub(crate) use webgl_bind_group;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tables_texture_has_its_bytes_and_last_how_many_rows() {
        for rows in [0, 1, 9, 2047, 2048, 5000] {
            let bytes: Vec<u8> = (0..rows * 16).map(|i| i as u8).collect();
            let size = table_size(rows);
            assert!(size.x <= TABLE_WIDTH && size.x * size.y > rows, "{size}");
            assert!(size.y == 1 || size.x == TABLE_WIDTH, "{size}");
            let texels = table_texels(&bytes, rows, size);
            assert_eq!(texels.len() as u32, size.x * size.y * 16);
            assert_eq!(texels[..bytes.len()], bytes);
            let last: [u8; 4] = texels[texels.len() - 16..][..4].try_into().unwrap();
            assert_eq!(u32::from_le_bytes(last), rows);
        }
    }

    #[test]
    fn a_part_is_written_in_whole_stretches_of_the_texture() {
        for (first, count) in [
            (0, 0),
            (0, 9),
            (2040, 8),
            (2040, 9),
            (100, 9000),
            (4096, 4096),
        ] {
            let mut next = first;
            for (at, size) in stretches(first, count) {
                assert_eq!(at.y * TABLE_WIDTH + at.x, next);
                assert!(at.x + size.x <= TABLE_WIDTH);
                assert!(size.y == 1 || size.x == TABLE_WIDTH);
                next += size.x * size.y;
            }
            assert_eq!(next, first + count);
            assert!(stretches(first, count).count() <= 3);
        }
    }

    #[test]
    fn the_shader_reads_tables_as_wide_as_they_are() {
        let wesl = include_str!("../../timefly/assets/shaders/table.wesl");
        let width = format!("const TABLE_WIDTH_LOG2: u32 = {}u;", TABLE_WIDTH.ilog2());
        assert!(wesl.contains(&width));
    }

    #[test]
    fn header_uniform_bytes_matches_terrain_params_size() {
        assert_eq!(HEADER_UNIFORM_BYTES, 144);
        assert!(HEADER_UNIFORM_BYTES.is_multiple_of(16));
    }

    #[test]
    fn buffer_usage_classifies_table_uniform_and_dual_mode() {
        use bevy_render::render_resource::BufferUsages;
        assert_eq!(
            classify_buffer_usage(BufferUsages::STORAGE | BufferUsages::COPY_DST),
            BufferUpload::TableOnly
        );
        assert_eq!(
            classify_buffer_usage(BufferUsages::UNIFORM | BufferUsages::COPY_DST),
            BufferUpload::UniformOnly
        );
        assert_eq!(
            classify_buffer_usage(
                BufferUsages::STORAGE | BufferUsages::UNIFORM | BufferUsages::COPY_DST
            ),
            BufferUpload::TableAndHeaderUniform
        );
    }
}
