//! [`StandardMaterial`] without its textures.

use bevy::material::OpaqueRendererMethod;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    MaterialPipeline, MaterialPipelineKey, StandardMaterialKey, StandardMaterialUniform,
};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, AsBindGroupShaderType, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::texture::GpuImage;
use bevy::shader::ShaderRef;

/// A [`StandardMaterial`] that binds only its uniform. Bevy's binds six textures even where it has
/// none, and the ground needs their places ([`super::material::TerrainExtension`]). Its mesh must have
/// no UVs, so that Bevy's shader reads no texture.
#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default, Deref, DerefMut)]
#[uniform(0, StandardMaterialUniform)]
#[bind_group_data(StandardMaterialKey)]
pub struct PlainMaterial {
    pub standard: StandardMaterial,
}

impl AsBindGroupShaderType<StandardMaterialUniform> for PlainMaterial {
    fn as_bind_group_shader_type(
        &self,
        images: &RenderAssets<GpuImage>,
    ) -> StandardMaterialUniform {
        self.standard.as_bind_group_shader_type(images)
    }
}

impl From<&PlainMaterial> for StandardMaterialKey {
    fn from(material: &PlainMaterial) -> Self {
        (&material.standard).into()
    }
}

impl Material for PlainMaterial {
    fn vertex_shader() -> ShaderRef {
        StandardMaterial::vertex_shader()
    }

    fn fragment_shader() -> ShaderRef {
        StandardMaterial::fragment_shader()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        StandardMaterial::prepass_fragment_shader()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        StandardMaterial::deferred_fragment_shader()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.standard.alpha_mode()
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        self.standard.opaque_render_method()
    }

    fn depth_bias(&self) -> f32 {
        self.standard.depth_bias()
    }

    fn reads_view_transmission_texture(&self) -> bool {
        self.standard.reads_view_transmission_texture()
    }

    fn specialize(
        pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let key = MaterialPipelineKey {
            mesh_key: key.mesh_key,
            bind_group_data: key.bind_group_data,
        };
        StandardMaterial::specialize(pipeline, descriptor, layout, key)
    }
}
