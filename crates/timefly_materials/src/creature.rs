//! Dragonfly / nymph creature material types and plugin registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_math::{Vec3, Vec4};
use bevy_mesh::{Mesh, MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat};
use bevy_pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::Reflect;
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy_shader::{Shader, ShaderRef};

/// `dragonfly.wesl`: the wing flap.
pub const DRAGONFLY_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e41");

/// Per-vertex part attribute for the dragonfly / nymph mesh.
pub const ATTRIBUTE_WING: MeshVertexAttribute =
    MeshVertexAttribute::new("TimeflyWing", 0x7f1e_0a01, VertexFormat::Float32);

/// How far the wing beat steps each frame (cycles).
pub const FLAP_CYCLES_PER_FRAME: f32 = 0.4;
/// The wing beat's amplitude about each wing's hinge, parallel to the body axis (radians).
pub const FLAP_AMPLITUDE_RAD: f32 = 0.6;
/// The hind pair's lag behind the fore pair in the beat (cycles).
pub const HIND_WING_PHASE: f32 = 0.25;
/// The wings' hinge height (model `y`).
pub const WING_HINGE_Y: f32 = 0.05;
/// The wings' opacity at rest.
pub const WING_ALPHA: f32 = 0.45;
/// The wings' opacity at full flap speed, mid-stroke.
pub const WING_BLUR_ALPHA: f32 = 0.25;
/// How much more opaque the veins are than the membrane around them.
pub const VEIN_OPACITY: f32 = 2.0;
/// The rim light's colour (linear).
pub const RIM_COLOR: Vec3 = Vec3::new(0.55, 0.9, 1.0);
/// The rim light's strength edge-on to the view.
pub const RIM_STRENGTH: f32 = 0.35;
/// How tightly the rim hugs the outline.
pub const RIM_POWER: f32 = 3.0;

/// The dragonfly's material.
pub type DragonflyMaterial = ExtendedMaterial<StandardMaterial, DragonflyExtension>;

/// The flap, rim and wing parameters, as `dragonfly.wesl`'s `DragonflyLook`.
#[derive(Clone, Copy, Debug, ShaderType, Reflect)]
pub struct DragonflyLook {
    /// x: beat step (cycles/frame); y: amplitude (rad); z: hind lag; w: wing hinge height.
    pub flap: Vec4,
    /// rgb: rim colour; w: strength.
    pub rim: Vec4,
    /// x: rim power.
    pub rim_shape: Vec4,
    /// x: blurred over resting wing alpha; z: veins' opacity over membrane's.
    pub wing: Vec4,
    /// x: leg sweep; y: abdomen beat; z: beat strength; w: wing fold.
    pub swim: Vec4,
}

impl Default for DragonflyLook {
    fn default() -> Self {
        DragonflyLook {
            flap: Vec4::new(
                FLAP_CYCLES_PER_FRAME,
                FLAP_AMPLITUDE_RAD,
                HIND_WING_PHASE,
                WING_HINGE_Y,
            ),
            rim: RIM_COLOR.extend(RIM_STRENGTH),
            rim_shape: Vec4::new(RIM_POWER, 0.0, 0.0, 0.0),
            wing: Vec4::new(WING_BLUR_ALPHA / WING_ALPHA, 0.0, VEIN_OPACITY, 0.0),
            swim: Vec4::ZERO,
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct DragonflyExtension {
    #[uniform(100)]
    pub look: DragonflyLook,
}

impl MaterialExtension for DragonflyExtension {
    fn vertex_shader() -> ShaderRef {
        DRAGONFLY_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        DRAGONFLY_SHADER.into()
    }
    // The fly is drawn at a scale that follows the chase distance (kilometres high up), so its
    // shadow would mislead; it sits in no prepass either (the vertex stage needs the wing
    // attribute, which Bevy's prepass shader does not read).
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
            ATTRIBUTE_WING.at_shader_location(8),
        ])?];
        Ok(())
    }
}

/// Registers the dragonfly material plugin.
pub fn register_dragonfly_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<DragonflyMaterial>::default());
}
