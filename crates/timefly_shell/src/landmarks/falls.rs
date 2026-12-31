//! Falling water on landmarks ([`Finish::Falls`]): the sheets of a waterfall and the white water
//! at its foot, whose strands run down it as time goes by (`falling_water.wesl`).
//!
//! [`Finish::Falls`]: timefly_landmarks::models::Finish::Falls

use bevy::prelude::*;
pub use timefly_materials::landmarks::{FALLS_SHADER, FallsExtension, FallsLook, FallsMaterial};

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};

/// How fast (m/s) the broad and the fine strands fall. Water that has dropped 5 m free falls at
/// 10 m/s; the spray round it is slower.
const FALL_MS: [f32; 2] = [7.0, 10.0];
/// A fine strand's width (m), and how many times longer it is.
const STRAND_M: f32 = 0.45;
const STRETCH: f32 = 9.0;
/// How far (m) the strands stand out, and the size (m) of the froth that breaks them up.
const RELIEF_M: f32 = 0.06;
const FROTH_M: f32 = 0.22;
/// What of the water's colour (linear) is left between the strands: dark, and greener than white
/// water.
const GAPS: Vec3 = Vec3::new(0.24, 0.38, 0.40);

/// The material of falling water of `colour` (sRGB) where it is whitest.
pub fn material(colour: [u8; 3]) -> FallsMaterial {
    FallsMaterial {
        base: super::material(colour),
        extension: FallsExtension {
            look: FallsLook {
                strands: Vec4::new(FALL_MS[0], FALL_MS[1], STRAND_M, STRETCH),
                gaps: GAPS.extend(BOULDER_SHADE_FLOOR * full_sun_illumination()),
                splash: Vec4::new(0.0, RELIEF_M, FROTH_M, 0.0),
            },
        },
    }
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_falls_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/falling_water.wesl"),
        "embedded://timefly/falling_water.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(FALLS_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/falling_water.wesl");
        for field in ["strands", "gaps", "splash"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(wesl.contains(&field), "falling_water.wesl lacks `{field}`");
        }
        assert!(wesl.contains("@binding(100) var<uniform> look: FallsLook;"));
        assert!(wesl.contains("globals.time"), "the water stands still");
    }

    #[test]
    fn white_water_is_brighter_than_the_gaps_between_its_strands() {
        let m = material([236, 242, 244]);
        assert!(m.extension.look.gaps.truncate().max_element() < 0.5);
        const { assert!(FALL_MS[0] < FALL_MS[1]) };
    }
}
