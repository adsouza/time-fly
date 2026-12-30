//! The surface of a landmark's lake ([`Finish::Pond`]): ripples that drift over deep water and
//! mirror the sky at a low view (`pond_water.wesl`).
//!
//! [`Finish::Pond`]: timefly_landmarks::models::Finish::Pond

use bevy::prelude::*;
pub use timefly_materials::landmarks::{POND_SHADER, PondExtension, PondLook, PondMaterial};

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};

/// A ripple's length (m), how fast it drifts (m/s) and how steep it is: a light breeze.
const RIPPLE_M: f32 = 0.9;
const RIPPLE_MPS: f32 = 0.35;
const STEEP: f32 = 0.09;
/// What the water mirrors: a clear sky's blue.
const SKY: Vec3 = Vec3::new(0.33, 0.50, 0.74);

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

/// How much of a swimming pool's floor its water hides, looking straight down.
const CLEAR: f32 = 0.42;
/// A pool's ripples: shorter, as people keep stirring it up.
const STIRRED: Vec4 = Vec4::new(0.45, 0.3, 0.08, 0.0);

/// The material of a swimming pool's water of `colour` (sRGB), over whatever is under it.
pub fn clear(colour: [u8; 3]) -> PondMaterial {
    let mut water = material(colour);
    water.base.base_color.set_alpha(CLEAR);
    water.base.alpha_mode = AlphaMode::Blend;
    water.extension.look.ripples = STIRRED;
    water
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_pond_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/pond_water.wesl"),
        "embedded://timefly/pond_water.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(POND_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/pond_water.wesl");
        for field in ["ripples", "sky"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(wesl.contains(&field), "pond_water.wesl lacks `{field}`");
        }
        assert!(wesl.contains("@binding(100) var<uniform> look: PondLook;"));
        assert!(wesl.contains("globals.time"), "the water stands still");
    }
}
