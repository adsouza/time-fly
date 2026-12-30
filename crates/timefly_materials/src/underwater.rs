//! Underwater, drowned, and submerged material types and plugin registrations.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_material::AlphaMode;
use bevy_math::Vec4;
use bevy_mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy_pbr::{
    ExtendedMaterial, Material, MaterialExtension, MaterialPipeline, MaterialPipelineKey,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::{Reflect, TypePath};
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

/// `underwater.wesl`: the surface from below and the specks.
pub const UNDERWATER_SHADER: Handle<Shader> = uuid_handle!("0b0d7c6a-52c9-4f7e-8f43-6a2d4e5b9c10");
/// `submerged.wesl`: what lies, grows and swims under the water.
pub const SUBMERGED_SHADER: Handle<Shader> = uuid_handle!("0b0d7c6a-52c9-4f7e-8f43-6a2d4e5b9c11");
/// `drowned.wesl`: what stands drowned beneath the water.
pub const DROWNED_SHADER: Handle<Shader> = uuid_handle!("0b0d7c6a-52c9-4f7e-8f43-6a2d4e5b9c12");

/// What a material of [`UnderwaterMaterial`] draws.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Reflect)]
pub enum UnderwaterPart {
    Surface,
    Specks,
    /// The air a fast river drags down with it.
    Bubbles,
}

/// `UnderParams` in `underwater.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct UnderParams {
    /// x: 0 the surface, 1 the specks, 2 the bubbles; y: their box (m); z: surface height (m); w:
    /// daylight share.
    pub state: Vec4,
    /// xyz: eye's place in the water (m), which the current carries past it; w: glow_from.
    pub eye: Vec4,
    /// rgb: water's colour in the distance; w: fog density (1/m).
    pub fog: Vec4,
    /// The sky over the water, overhead and at the horizon.
    pub zenith: Vec4,
    pub horizon: Vec4,
    /// xyz: direction toward the sun; w: its glare.
    pub sun: Vec4,
    /// xy: how the water flows, toward region +x and +z (m/s); z: how rough that makes it (0 to
    /// 1); w: how far down (m) it carries bubbles.
    pub flow: Vec4,
}

/// The surface from below or the specks: one uniform.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct UnderwaterMaterial {
    #[uniform(0)]
    pub params: UnderParams,
    pub part: UnderwaterPart,
}

impl UnderwaterMaterial {
    /// The part's material before it is first seen.
    pub fn unseen(part: UnderwaterPart) -> UnderwaterMaterial {
        UnderwaterMaterial {
            params: UnderParams::default(),
            part,
        }
    }
}

impl Material for UnderwaterMaterial {
    fn vertex_shader() -> ShaderRef {
        UNDERWATER_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        UNDERWATER_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.part {
            UnderwaterPart::Surface => AlphaMode::Opaque,
            UnderwaterPart::Specks | UnderwaterPart::Bubbles => AlphaMode::Blend,
        }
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
        // The disc is only ever seen from below, the specks always face the eye.
        descriptor.primitive.cull_mode = None;
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
        ])?];
        Ok(())
    }
}

/// Material for drowned geometry.
pub type DrownedMaterial = ExtendedMaterial<StandardMaterial, DrownedExtension>;

/// `DrownedLook` in `drowned.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct DrownedLook {
    /// x: how much of the growth it takes.
    pub growth: Vec4,
}

impl Default for DrownedLook {
    fn default() -> Self {
        DrownedLook { growth: Vec4::X }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default)]
pub struct DrownedExtension {
    #[uniform(100)]
    pub look: DrownedLook,
}

impl MaterialExtension for DrownedExtension {
    fn fragment_shader() -> ShaderRef {
        DROWNED_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// Material for submerged flora, fauna, and props.
pub type SubmergedMaterial = ExtendedMaterial<StandardMaterial, SubmergedExtension>;

/// `SubmergedLook` in `submerged.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct SubmergedLook {
    /// x: least light; y: net of light share; z: scales per metre; w: shimmer.
    pub light: Vec4,
    /// What bends in waves as it swims; all 0 for what doesn't.
    pub wave: Vec4,
    /// What beats broad soft wings; all 0 for what doesn't.
    pub flap: Vec4,
    /// What shines of itself; all 0 for what doesn't.
    pub glow: Vec4,
    /// x: least light where it faces the eye; yz: how far the current has carried the water (m).
    pub facing: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default)]
pub struct SubmergedExtension {
    #[uniform(100)]
    pub look: SubmergedLook,
}

impl MaterialExtension for SubmergedExtension {
    fn vertex_shader() -> ShaderRef {
        SUBMERGED_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SUBMERGED_SHADER.into()
    }
    // The prepass would draw the leaves where they stand, not where the water has carried them.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Registers the underwater material plugin.
pub fn register_underwater_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<UnderwaterMaterial>::default());
}

/// Registers the drowned material plugin.
pub fn register_drowned_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<DrownedMaterial>::default());
}

/// Registers the submerged material plugin.
pub fn register_submerged_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<SubmergedMaterial>::default());
}
