//! Cloud and cloud-picture material types and plugin registrations.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_image::Image;
use bevy_material::AlphaMode;
use bevy_math::Vec4;
use bevy_mesh::MeshVertexBufferLayoutRef;
use bevy_pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy_reflect::{Reflect, TypePath};
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

use crate::draw_in_clip_space;

/// `cloud.wesl`: the transition cloud.
pub const CLOUD_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e51");

/// `cloud_picture.wesl`: the picture drawn in front of/behind the cloud.
pub const PICTURE_SHADER: Handle<Shader> = uuid_handle!("2f7c3a9e-84d1-4b06-9e5d-c1a70b86f3d2");

/// `CloudParams` in `cloud.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct CloudParams {
    /// x: density; y: the cloud's view depth (world units); z: the tilt-shift amount; w: aspect.
    pub state: Vec4,
    /// The fly's hole in the opaque cloud: xy centre (NDC), z radius, w view depth just past fly.
    pub fly: Vec4,
    /// xyz: camera motion and wind in cloud depths; w: froth bubble rise.
    pub motion: Vec4,
    /// xyz: world direction toward active world's sun; w: 1 to draw froth.
    pub sun: Vec4,
    /// The sun's linear colour; w: how much of the night there is (0..1).
    pub sun_color: Vec4,
    /// The era's sky overhead and at the horizon, linear; in froth, the water's colour.
    pub zenith: Vec4,
    pub horizon: Vec4,
}

/// The cloud's material: one uniform.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct CloudMaterial {
    #[uniform(0)]
    pub params: CloudParams,
}

impl Material for CloudMaterial {
    fn vertex_shader() -> ShaderRef {
        CLOUD_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        CLOUD_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        draw_in_clip_space(descriptor, layout)
    }
}

/// `PictureParams` in `cloud_picture.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq)]
pub struct PictureParams {
    pub area: Vec4,
    pub fly: Vec4,
    pub state: Vec4,
    pub in_front: [Vec4; 2],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PictureMaterial {
    #[uniform(0)]
    pub params: PictureParams,
    #[texture(1)]
    #[sampler(2)]
    pub image: Handle<Image>,
}

impl Material for PictureMaterial {
    fn vertex_shader() -> ShaderRef {
        PICTURE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        PICTURE_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        draw_in_clip_space(descriptor, layout)
    }
}

/// Registers the cloud material plugin.
pub fn register_cloud_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<CloudMaterial>::default());
}

/// Registers the cloud picture material plugin.
pub fn register_picture_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<PictureMaterial>::default());
}
