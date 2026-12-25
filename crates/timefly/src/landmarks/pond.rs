//! The surface of a landmark's lake ([`Finish::Pond`]): ripples that drift over deep water and
//! mirror the sky at a low view (`pond_water.wesl`).
//!
//! [`Finish::Pond`]: timefly_landmarks::models::Finish::Pond

use bevy::asset::uuid_handle;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};

/// `pond_water.wesl`.
pub const POND_SHADER: Handle<Shader> = uuid_handle!("b7d1a2c6-3f58-4e0b-8c94-61f0a7e2d935");

/// A landmark's lake.
pub type PondMaterial = ExtendedMaterial<StandardMaterial, PondExtension>;

/// A ripple's length (m), how fast it drifts (m/s) and how steep it is: a light breeze.
const RIPPLE_M: f32 = 0.9;
const RIPPLE_MPS: f32 = 0.35;
const STEEP: f32 = 0.09;
/// What the water mirrors: a clear sky's blue.
const SKY: Vec3 = Vec3::new(0.33, 0.50, 0.74);

/// `pond_water.wesl`'s `PondLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct PondLook {
    /// x: [`RIPPLE_M`]; y: [`RIPPLE_MPS`]; z: [`STEEP`].
    pub ripples: Vec4,
    /// rgb: [`SKY`]; w: the shade floor's emissive.
    pub sky: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct PondExtension {
    #[uniform(100)]
    pub look: PondLook,
}

impl MaterialExtension for PondExtension {
    fn fragment_shader() -> ShaderRef {
        POND_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// The material of a lake whose deep water is of `colour` (sRGB).
pub fn material(colour: [u8; 3]) -> PondMaterial {
    PondMaterial {
        base: super::material(colour),
        extension: PondExtension {
            look: PondLook {
                ripples: Vec4::new(RIPPLE_M, RIPPLE_MPS, STEEP, 0.0),
                sky: SKY.extend(BOULDER_SHADE_FLOOR * full_sun_illumination()),
            },
        },
    }
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if app.is_plugin_added::<MaterialPlugin<PondMaterial>>() {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../assets/shaders/pond_water.wesl"),
        "embedded://timefly/pond_water.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(POND_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<PondMaterial>::default());
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../assets/shaders/pond_water.wesl");
        for field in ["ripples", "sky"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(wesl.contains(&field), "pond_water.wesl lacks `{field}`");
        }
        assert!(wesl.contains("@binding(100) var<uniform> look: PondLook;"));
        assert!(wesl.contains("globals.time"), "the water stands still");
    }
}
