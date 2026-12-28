//! The skin of Las Vegas's Sphere ([`Finish::Screen`]): 1.2 million LED pucks that show one
//! picture after another, an eyeball that watches the fly among them (`led_sphere.wesl`).
//!
//! [`Finish::Screen`]: timefly_landmarks::models::Finish::Screen

use bevy::prelude::*;
use timefly_landmarks::models::SCREEN_RADIUS_M;
pub use timefly_materials::landmarks::{
    SCREEN_SHADER, ScreenExtension, ScreenLook, ScreenMaterial,
};

use crate::scene::full_sun_illumination;

/// A full-on puck against a white wall in full sun. The Sphere is lit by day too.
const GLOW: f32 = 1.3;
/// From one puck to the next (m).
const PUCK_M: f32 = 0.2;
/// How long (s) a picture shows, and how long one takes to give way to the next. The shader's
/// clock starts over each hour, which is a whole number of rounds of its eight pictures.
const SHOWS_S: f32 = 15.0;
const CHANGES_S: f32 = 1.4;
/// The tiles that a changing picture breaks into, from pole to pole.
const TILES: f32 = 34.0;
/// Shows each picture in turn.
const IN_TURN: f32 = -1.0;

/// The material of the screen, whose pucks sit on a skin of `colour` (sRGB).
pub fn material(colour: [u8; 3]) -> ScreenMaterial {
    ScreenMaterial {
        base: super::material(colour),
        extension: ScreenExtension {
            look: ScreenLook {
                pucks: Vec4::new(
                    GLOW * full_sun_illumination(),
                    SCREEN_RADIUS_M,
                    PUCK_M,
                    IN_TURN,
                ),
                turns: Vec4::new(SHOWS_S, CHANGES_S, TILES, 0.0),
            },
        },
    }
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_screen_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/led_sphere.wesl"),
        "embedded://timefly/led_sphere.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(SCREEN_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;

    const WESL: &str = include_str!("../../../timefly/assets/shaders/led_sphere.wesl");

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        for field in ["pucks", "turns"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(WESL.contains(&field), "led_sphere.wesl lacks `{field}`");
        }
        assert!(WESL.contains("@binding(100) var<uniform> look: ScreenLook;"));
        assert!(WESL.contains("globals.time"), "the picture never changes");
    }

    #[test]
    fn the_pictures_come_round_a_whole_number_of_times_an_hour() {
        let pictures: f32 = WESL
            .split_once("const PICTURES: i32 = ")
            .and_then(|(_, rest)| rest.split_once(';'))
            .and_then(|(n, _)| n.parse().ok())
            .expect("the number of pictures");
        assert_eq!(3600.0 % (pictures * SHOWS_S), 0.0);
    }
}
