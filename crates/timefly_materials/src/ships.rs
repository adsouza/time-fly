//! Billowing sails on sailing boats and ships (`sail.wesl`).

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_math::Vec4;
use bevy_pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, StandardMaterial};
use bevy_reflect::Reflect;
use bevy_render::render_resource::{AsBindGroup, ShaderType};
use bevy_shader::{Shader, ShaderRef};

/// `sail.wesl`.
pub const SAIL_SHADER: Handle<Shader> = uuid_handle!("3c8e51a4-7b29-4f63-a8d0-15e9c4b72f81");

/// Material for animated ship sails and their rigid spars/yards.
pub type SailMaterial = ExtendedMaterial<StandardMaterial, SailExtension>;

/// `sail.wesl`'s `SailLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct SailLook {
    /// x: reserved; y: belly breathing amplitude (share of span);
    /// z: base wave angular speed (rad/s at 5 m span); w: panel seam contrast.
    pub cloth: Vec4,
    /// x: gust depth; y: leech flutter amplitude ratio; z: weave tile (m); w: weave contrast.
    pub wind: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct SailExtension {
    #[uniform(100)]
    pub look: SailLook,
}

impl MaterialExtension for SailExtension {
    fn vertex_shader() -> ShaderRef {
        SAIL_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SAIL_SHADER.into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Registers the sail material plugin if not already added. Returns `true` if newly added.
pub fn register_sail_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<SailMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<SailMaterial>::default());
    true
}
