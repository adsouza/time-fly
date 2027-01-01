//! Plant material types, vertex layouts, and plugin registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_math::Vec4;
use bevy_mesh::{
    Mesh, MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexBufferLayout, VertexFormat,
};
use bevy_pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::Reflect;
#[cfg(not(feature = "webgl"))]
use bevy_render::render_resource::AsBindGroup;
use bevy_render::render_resource::{
    CompareFunction, FragmentState, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError, VertexAttribute, VertexStepMode,
};
use bevy_shader::{Shader, ShaderDefVal, ShaderRef};
use bevy_utils::default;
use bytemuck::{Pod, Zeroable};

use crate::SUDDEN_LODS;
use crate::gpu_table::Table;

/// `plants.wesl`: vegetation vertex and fragment shaders.
pub const PLANT_SHADER: Handle<Shader> = uuid_handle!("f83b5589-c4cb-44c8-94bf-744313ee1ef2");

/// `plants.wesl`'s shader def for the plants' main pass, after the depth prepass (M4 Task 13c).
pub const PLANT_PREPASSED_DEF: &str = "PLANT_PREPASSED";

/// `plants.wesl`'s shader def for a crowd's plants, each placed by the instance's attributes.
pub const PLANT_CROWD_DEF: &str = "PLANT_CROWD";

/// The vertex attributes every plant mesh carries and their shader locations in `plants.wesl`.
pub const PLANT_VERTEX_ATTRIBUTES: [(MeshVertexAttribute, u32); 4] = [
    (Mesh::ATTRIBUTE_POSITION, 0),
    (Mesh::ATTRIBUTE_NORMAL, 1),
    (Mesh::ATTRIBUTE_UV_0, 2),
    (Mesh::ATTRIBUTE_COLOR, 5),
];

/// One plant as the shader reads it: where it stands (render space, m), its height (m), its turn
/// about `+y` (radians), its plant tag, and its LOD's fade.
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct CrowdInstance {
    pub origin: [f32; 3],
    pub height_m: f32,
    pub yaw: f32,
    pub tag: u32,
    /// How far its LOD is faded: dither level.
    pub dither: i32,
}

/// [`CrowdInstance`]'s place in the pipeline: the second vertex buffer.
pub fn crowd_layout() -> VertexBufferLayout {
    let attribute = |format, offset, shader_location| VertexAttribute {
        format,
        offset,
        shader_location,
    };
    VertexBufferLayout {
        array_stride: size_of::<CrowdInstance>() as u64,
        step_mode: VertexStepMode::Instance,
        attributes: vec![
            attribute(VertexFormat::Float32x4, 0, 6),
            attribute(VertexFormat::Float32, 16, 7),
            attribute(VertexFormat::Uint32, 20, 8),
            attribute(VertexFormat::Sint32, 24, 9),
        ],
    }
}

/// Which meshes and pipeline a plant pool draws with.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Reflect)]
pub enum PlantSurface {
    /// Opaque: trunks, stems, caps and rock.
    Solid,
    /// Alpha-masked and double-sided: leaves, fronds, grass and leaf cards.
    Foliage,
}

/// The plants' look uniform (`PlantLook` in `plants.wesl`).
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct PlantLook {
    /// `x`: sway amplitude at weight 1; `y`: Earth radius (m); `zw`: unused.
    pub sway: Vec4,
    /// `xy`: foliage fade (m); `zw`: view capsule (m).
    pub fade: Vec4,
    /// `x`: minimum light floor; `y`: hue jitter (± rad); `z`: value jitter (± share); `w`: unused.
    pub light: Vec4,
    /// Distance thinning and cap: start (m), band, cap distance (m), cap band share.
    pub thin: Vec4,
    /// Far colour blend distances (m), blend at far end, outer range of batched crowns.
    pub far: Vec4,
}

/// The plants' material.
pub type PlantMaterial = ExtendedMaterial<StandardMaterial, PlantExtension>;

/// What a plant material's pipelines depend on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlantPipelineKey {
    pub surface: PlantSurface,
    pub crowd: bool,
}

impl From<&PlantExtension> for PlantPipelineKey {
    fn from(extension: &PlantExtension) -> Self {
        PlantPipelineKey {
            surface: extension.surface,
            crowd: extension.crowd,
        }
    }
}

/// The plants' extension of `StandardMaterial`: the terrain palette, the look, and its surface.
#[derive(Asset, Reflect, Debug, Clone)]
#[cfg_attr(not(feature = "webgl"), derive(AsBindGroup))]
#[cfg_attr(not(feature = "webgl"), bind_group_data(PlantPipelineKey))]
pub struct PlantExtension {
    /// `palette_image()` (`Rgba8UnormSrgb`, read with `textureLoad`).
    #[cfg_attr(
        not(feature = "webgl"),
        texture(100, sample_type = "float", filterable = false)
    )]
    pub palette: Handle<Image>,
    #[cfg_attr(not(feature = "webgl"), uniform(101))]
    pub look: PlantLook,
    /// The natural surfaces' generated textures: bark and leaf detail.
    #[cfg_attr(not(feature = "webgl"), texture(102, dimension = "2d_array"))]
    #[cfg_attr(not(feature = "webgl"), sampler(103))]
    pub natural: Handle<Image>,
    /// The view capsule buffer (native uniform buffer on WebGL2).
    #[cfg_attr(not(feature = "webgl"), storage(104, read_only, visibility(fragment)))]
    pub view: Table,
    /// Its surface (not bound: the material's key).
    pub surface: PlantSurface,
    /// Whether it draws crowds (not bound either).
    pub crowd: bool,
}

#[cfg(feature = "webgl")]
impl bevy_render::render_resource::AsBindGroup for PlantExtension {
    type Data = PlantPipelineKey;
    type Param = (
        bevy_ecs::system::lifetimeless::SRes<
            bevy_render::render_asset::RenderAssets<bevy_render::texture::GpuImage>,
        >,
        bevy_ecs::system::lifetimeless::SRes<
            bevy_render::render_asset::RenderAssets<bevy_render::storage::GpuShaderBuffer>,
        >,
    );

    fn label() -> &'static str {
        "plant_extension"
    }

    fn bind_group_data(&self) -> Self::Data {
        Self::Data::from(self)
    }

    fn build_bind_group(
        &self,
        _layout: &bevy_render::render_resource::BindGroupLayout,
        render_device: &bevy_render::renderer::RenderDevice,
        (images, buffers): &mut bevy_ecs::system::SystemParamItem<'_, '_, Self::Param>,
        _force_no_bindless: bool,
        output: &mut bevy_render::render_resource::BindGroupBuilder,
    ) -> Result<(), bevy_render::render_resource::AsBindGroupError> {
        use bevy_render::render_resource::{SamplerBindingType, TextureViewDimension};
        use crate::gpu_table::{
            encode_uniform, prepare_sampler, prepare_texture, prepare_uniform_buffer,
        };
        output.push((
            100,
            prepare_texture(images, &self.palette, TextureViewDimension::D2)?,
        ));
        output.push((101, encode_uniform(render_device, &self.look)));
        output.push((
            102,
            prepare_texture(images, &self.natural, TextureViewDimension::D2Array)?,
        ));
        output.push((
            103,
            prepare_sampler(images, &self.natural, SamplerBindingType::Filtering)?,
        ));
        output.push((104, prepare_uniform_buffer(buffers, self.view.buffer())?));
        Ok(())
    }

    fn bind_group_layout_entries(
        _render_device: &bevy_render::renderer::RenderDevice,
        _force_no_bindless: bool,
    ) -> Vec<bevy_render::render_resource::BindGroupLayoutEntry> {
        use bevy_render::render_resource::{
            SamplerBindingType, ShaderStages, TextureSampleType, TextureViewDimension,
        };
        use crate::gpu_table::{
            sampler_layout_entry, texture_layout_entry, uniform_buffer_layout_entry,
        };
        vec![
            texture_layout_entry(
                100,
                ShaderStages::VERTEX_FRAGMENT,
                TextureSampleType::Float { filterable: false },
                TextureViewDimension::D2,
            ),
            uniform_buffer_layout_entry(101, ShaderStages::VERTEX_FRAGMENT),
            texture_layout_entry(
                102,
                ShaderStages::VERTEX_FRAGMENT,
                TextureSampleType::Float { filterable: true },
                TextureViewDimension::D2Array,
            ),
            sampler_layout_entry(
                103,
                ShaderStages::VERTEX_FRAGMENT,
                SamplerBindingType::Filtering,
            ),
            uniform_buffer_layout_entry(104, ShaderStages::FRAGMENT),
        ]
    }
}

impl MaterialExtension for PlantExtension {
    fn vertex_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    // The region camera's depth prepass draws the plants (M4 Task 13c), with their own shader.
    fn prepass_vertex_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        PLANT_SHADER.into()
    }
    // Small and many, as the scatter's: no shadows cast.
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let attributes = PLANT_VERTEX_ATTRIBUTES.map(|(a, at)| a.at_shader_location(at));
        descriptor.vertex.buffers = vec![layout.0.get_layout(&attributes)?];
        if key.bind_group_data.crowd {
            descriptor.vertex.buffers.push(crowd_layout());
            // Bevy sets the crossfade's def for an entity with a visibility range, a crowd has none.
            let fades = (!SUDDEN_LODS).then_some("VISIBILITY_RANGE_DITHER");
            for def in fades.into_iter().chain([PLANT_CROWD_DEF]) {
                descriptor.vertex.shader_defs.push(def.into());
                if let Some(fragment) = descriptor.fragment.as_mut() {
                    fragment.shader_defs.push(def.into());
                }
            }
        }
        specialize_plant_pipeline(descriptor, key.bind_group_data.surface);
        Ok(())
    }
}

fn has_vertex_def(descriptor: &RenderPipelineDescriptor, wanted: &str) -> bool {
    descriptor
        .vertex
        .shader_defs
        .iter()
        .any(|def| matches!(def, ShaderDefVal::Bool(name, true) if name.as_ref() == wanted))
}

/// Depth-only draws write the samples covered by the plants. A view with that depth prepass
/// shades those samples at equal depth. Other views use the shader's single-pass coverage.
pub fn specialize_plant_pipeline(
    descriptor: &mut RenderPipelineDescriptor,
    _surface: PlantSurface,
) {
    // Bevy also sets PREPASS_PIPELINE for shadow maps. Plants opt out of shadow casting above.
    if has_vertex_def(descriptor, "PREPASS_PIPELINE") {
        if descriptor.fragment.is_none() {
            descriptor.fragment = Some(FragmentState {
                shader: PLANT_SHADER,
                shader_defs: descriptor.vertex.shader_defs.clone(),
                targets: Vec::new(),
                ..default()
            });
        }
        return;
    }
    if has_vertex_def(descriptor, "DEPTH_PREPASS") {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment
                .shader_defs
                .retain(|d| !matches!(d, ShaderDefVal::Bool(name, _) if name == "MAY_DISCARD"));
            fragment.shader_defs.push(PLANT_PREPASSED_DEF.into());
        }
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
            depth.depth_compare = Some(CompareFunction::Equal);
        }
    }
}

/// Registers the plant material plugin.
pub fn register_plant_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<PlantMaterial>::default());
}
