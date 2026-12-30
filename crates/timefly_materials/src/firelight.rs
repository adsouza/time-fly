//! The material of a room that a fire lights: its light is its vertices', and the fire's part of
//! that flickers.

use bevy_app::App;
use bevy_asset::{Asset, Assets, Handle, uuid_handle};
use bevy_math::Vec4;
use bevy_pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, StandardMaterial};
use bevy_reflect::Reflect;
use bevy_render::render_resource::{AsBindGroup, ShaderType};
use bevy_shader::{Shader, ShaderRef};

/// `firelight.wesl`.
pub const FIRELIGHT_SHADER: Handle<Shader> = uuid_handle!("7e4a91c6-08d3-4b5f-a2e7-f6103c9d8b42");

/// An unlit surface whose vertices' alpha is how much of the light on them is steady.
pub type FirelightMaterial = ExtendedMaterial<StandardMaterial, FirelightExtension>;

/// `firelight.wesl`'s `FirelightLook`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct FirelightLook {
    /// The waves the light flickers in. x: turns a second; y: where in its turn it is at first;
    /// z: how far from the mean it goes.
    pub waves: [Vec4; 3],
    /// rgb: the fire's colour, whose red is 1.
    pub colour: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct FirelightExtension {
    #[uniform(100)]
    pub look: FirelightLook,
}

impl MaterialExtension for FirelightExtension {
    fn fragment_shader() -> ShaderRef {
        FIRELIGHT_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// Registers the material, whose shader is `source`.
pub fn register_firelight_material(app: &mut App, source: &'static str) {
    app.add_plugins(MaterialPlugin::<FirelightMaterial>::default());
    let shader = Shader::from_wesl(source, "embedded://timefly/firelight.wesl");
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(FIRELIGHT_SHADER.id(), shader);
}
