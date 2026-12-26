//! The lamps of the buildings the fly may enter ([`timefly_landmarks::doors`]): their matte
//! surfaces draw with [`LampMaterial`] (`landmark_lamps.wesl`), which adds the lamps' light to
//! what faces them, and their windows glow (`glass.wesl`). The region's clustered lights are off
//! (ruling R28), so neither is a light of Bevy's.
//!
//! How bright a building's lamps burn is one number, eased by the fly's distance ([`Lights`]) and
//! written into the [`MeshTag`] of each of its meshes ([`Lit`]), so one material serves a building
//! lit and dark.

use std::collections::HashMap;

use bevy::mesh::MeshTag;
use bevy::prelude::*;
pub use timefly_landmarks::doors::WARM;
use timefly_landmarks::doors::{Lamp, MAX_LAMPS};
use timefly_landmarks::models::Dusk;
pub use timefly_materials::landmarks::{
    LAMP_SHADER, LampExtension, LampLook, LampMaterial, LampUniform,
};

use crate::scene::full_sun_illumination;

const _: () = assert!(timefly_materials::landmarks::MAX_LAMPS == MAX_LAMPS);

/// How bright a surface close to a lamp is, as a share of one in full sun: enough to read through
/// a doorway from the sunlit ground before it.
const STRENGTH: f32 = 1.1;
/// How much of a lamp's light reaches a surface edge on to it: the hall's walls light each other.
const WRAP: f32 = 0.25;
/// How far (m) a lamp's light fades out past its room's edge.
const EDGE_M: f32 = 0.4;
/// The same in a mine, whose halls run into each other with metres of rock beside them.
const MINE_EDGE_M: f32 = 3.0;
/// Of the light that lamps shed, the share that reaches even the surfaces turned from them deep
/// in a mine, where there is no other.
const STRAY: f32 = 0.1;

/// The matte material of `colour` (sRGB) in a building lit by `lamps`, in the ground if it has a
/// `dusk`.
pub fn material(colour: [u8; 3], lamps: &[Lamp], dusk: Option<Dusk>) -> LampMaterial {
    let edge_m = if dusk.is_some() { MINE_EDGE_M } else { EDGE_M };
    let mut look = LampLook {
        fall: Vec4::new(WRAP, edge_m, STRAY, lamps.len().min(MAX_LAMPS) as f32),
        dusk: dusk.map_or(Vec4::ZERO, |d| {
            let inward = d.inward / d.fade_m;
            inward.extend(d.mouth.dot(inward))
        }),
        ..default()
    };
    for (uniform, lamp) in look.lamps.iter_mut().zip(lamps) {
        let (sin, cos) = lamp.room.yaw.sin_cos();
        *uniform = LampUniform {
            at: lamp.at.extend(lamp.reach_m),
            room: lamp.room.centre.extend(sin),
            half: lamp.room.half.extend(cos),
            light: (lamp.colour * STRENGTH * full_sun_illumination()).extend(0.0),
        };
    }
    LampMaterial {
        base: super::material(colour),
        extension: LampExtension { look },
    }
}

/// How bright each landmark's lamps burn, 0 (out) to 1, by its place in the region's list.
#[derive(Resource, Default)]
pub struct Lights(pub HashMap<usize, f32>);

/// A mesh of the landmark at this place in the region's list, which lights up with its lamps.
#[derive(Component, Copy, Clone)]
#[require(MeshTag)]
pub struct Lit(pub usize);

/// Writes each lit mesh's brightness into its tag, when it changes.
pub fn animate_lights(lights: Res<Lights>, mut meshes: Query<(&Lit, &mut MeshTag)>) {
    for (lit, mut tag) in &mut meshes {
        let level = lights.0.get(&lit.0).copied().unwrap_or(0.0);
        tag.set_if_neq(MeshTag::new((level * 255.0).round() as u32));
    }
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_lamp_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/landmark_lamps.wesl"),
        "embedded://timefly/landmark_lamps.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(LAMP_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_landmarks::models::Collider;

    #[test]
    fn the_material_carries_each_lamp_and_keeps_the_matte_look() {
        let lamp = Lamp {
            at: Vec3::new(1.0, 2.0, 3.0),
            reach_m: 9.0,
            room: Collider {
                shell: None,
                yaw: 0.5,
                centre: Vec3::new(4.0, 5.0, 6.0),
                half: Vec3::new(7.0, 8.0, 9.0),
            },
            colour: Vec3::new(0.2, 0.4, 1.0),
        };
        let m = material([200, 180, 150], &[lamp, lamp], None);
        let matte = super::super::material([200, 180, 150]);
        assert_eq!(m.base.base_color, matte.base_color);
        assert_eq!(m.base.emissive, matte.emissive);
        let look = m.extension.look;
        assert_eq!(look.fall.w, 2.0);
        assert_eq!(look.dusk, Vec4::ZERO, "in the open");
        assert!((look.lamps[1].light.x / look.lamps[1].light.z - 0.2).abs() < 1e-5);
        assert_eq!(look.lamps[1].at, Vec4::new(1.0, 2.0, 3.0, 9.0));
        assert_eq!(look.lamps[1].room.w, 0.5_f32.sin());
        assert_eq!(look.lamps[1].half.w, 0.5_f32.cos());
        assert_eq!(look.lamps[2], LampUniform::default());
        let dusk = Dusk {
            mouth: Vec3::new(18.0, 1.0, 5.0),
            inward: Vec3::X,
            fade_m: 10.0,
        };
        let deep = material([200, 180, 150], &[lamp], Some(dusk));
        let into = Vec4::new(0.1, 0.0, 0.0, 1.8);
        assert!(deep.extension.look.dusk.abs_diff_eq(into, 1e-6));
    }

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/landmark_lamps.wesl");
        for field in [
            "at: vec4<f32>,",
            "room: vec4<f32>,",
            "half: vec4<f32>,",
            "light: vec4<f32>,",
            "fall: vec4<f32>,",
            "dusk: vec4<f32>,",
            "lamps: array<Lamp, MAX_LAMPS>,",
            "@binding(100) var<uniform> look: LampLook;",
        ] {
            assert!(wesl.contains(field), "landmark_lamps.wesl lacks `{field}`");
        }
        assert!(wesl.contains(&format!("const MAX_LAMPS: u32 = {MAX_LAMPS}u;")));
    }
}
