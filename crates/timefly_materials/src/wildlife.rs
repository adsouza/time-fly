//! Wildlife coat material types and plugin registration.

use bevy_app::App;
use bevy_asset::{Asset, Handle, uuid_handle};
use bevy_math::Vec4;
use bevy_pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, StandardMaterial};
use bevy_reflect::Reflect;
use bevy_render::render_resource::{AsBindGroup, ShaderType};
use bevy_shader::{Shader, ShaderRef};

/// `coat.wesl`.
pub const COAT_SHADER: Handle<Shader> = uuid_handle!("a3c9d4e2-5b71-4f08-8e26-1d7c0b9f4a53");

/// A wildlife part's material.
pub type CoatMaterial = ExtendedMaterial<StandardMaterial, CoatExtension>;

/// `coat.wesl`'s `CoatLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct CoatLook {
    /// rgb: markings' colour (linear); w: pattern code.
    pub mark: Vec4,
    /// rgb: belly's colour (linear); w: belly strength.
    pub under: Vec4,
    /// x: model height (m); y: belly height; z: pattern frequency; w: shade floor.
    pub shape: Vec4,
    /// x: skin code; y: grain strength; z, w: unused.
    pub skin: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct CoatExtension {
    #[uniform(100)]
    pub look: CoatLook,
}

impl MaterialExtension for CoatExtension {
    fn fragment_shader() -> ShaderRef {
        COAT_SHADER.into()
    }

    // The animals fade in with distance, and an opaque prepass would write the depth of the pixels
    // the fade leaves out. The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// Registers the coat material plugin if not already added. Returns `true` if newly added.
pub fn register_coat_material(app: &mut App) -> bool {
    if app.is_plugin_added::<MaterialPlugin<CoatMaterial>>() {
        return false;
    }
    app.add_plugins(MaterialPlugin::<CoatMaterial>::default());
    true
}
