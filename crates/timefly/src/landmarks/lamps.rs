//! The lamps of the buildings the fly may enter ([`timefly_landmarks::doors`]): their matte
//! surfaces draw with [`LampMaterial`] (`landmark_lamps.wesl`), which adds the lamps' light to
//! what faces them, and their windows glow (`glass.wesl`). The region's clustered lights are off
//! (ruling R28), so neither is a light of Bevy's.
//!
//! How bright a building's lamps burn is one number, eased by the fly's distance ([`Lights`]) and
//! written into the [`MeshTag`] of each of its meshes ([`Lit`]), so one material serves a building
//! lit and dark.

use std::collections::HashMap;

use bevy::asset::uuid_handle;
use bevy::mesh::MeshTag;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use timefly_landmarks::doors::{Lamp, MAX_LAMPS};

use crate::scene::full_sun_illumination;

/// `landmark_lamps.wesl`.
pub const LAMP_SHADER: Handle<Shader> = uuid_handle!("b7c1e2a4-58d3-4f0e-9a61-2e8d4c7f5b03");

/// A matte surface of a building with lamps.
pub type LampMaterial = ExtendedMaterial<StandardMaterial, LampExtension>;

/// The lamps' warm light (linear).
pub const WARM: Vec3 = Vec3::new(1.0, 0.80, 0.55);
/// How bright a surface close to a lamp is, as a share of one in full sun: enough to read through
/// a doorway from the sunlit ground before it.
const STRENGTH: f32 = 1.1;
/// How much of a lamp's light reaches a surface edge on to it: the hall's walls light each other.
const WRAP: f32 = 0.25;
/// How far (m) a lamp's light fades out past its room's edge.
const EDGE_M: f32 = 0.4;

/// `landmark_lamps.wesl`'s `Lamp`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct LampUniform {
    /// xyz: where it hangs (m, model space); w: where its light has fallen to half (m).
    pub at: Vec4,
    /// xyz: its room's centre (m); w: the sine of the room's yaw.
    pub room: Vec4,
    /// xyz: its room's half extents (m); w: the cosine of the room's yaw.
    pub half: Vec4,
}

/// `landmark_lamps.wesl`'s `LampLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct LampLook {
    /// rgb: the lamps' light on a white surface facing one close by; w: how many lamps there are.
    pub light: Vec4,
    /// x: [`WRAP`]; y: [`EDGE_M`]; z, w: unused.
    pub fall: Vec4,
    pub lamps: [LampUniform; MAX_LAMPS],
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct LampExtension {
    #[uniform(100)]
    pub look: LampLook,
}

impl MaterialExtension for LampExtension {
    fn fragment_shader() -> ShaderRef {
        LAMP_SHADER.into()
    }
}

/// The matte material of `colour` (sRGB) in a building lit by `lamps`.
pub fn material(colour: [u8; 3], lamps: &[Lamp]) -> LampMaterial {
    let mut look = LampLook {
        light: (WARM * STRENGTH * full_sun_illumination())
            .extend(lamps.len().min(MAX_LAMPS) as f32),
        fall: Vec4::new(WRAP, EDGE_M, 0.0, 0.0),
        ..default()
    };
    for (uniform, lamp) in look.lamps.iter_mut().zip(lamps) {
        let (sin, cos) = lamp.room.yaw.sin_cos();
        *uniform = LampUniform {
            at: lamp.at.extend(lamp.reach_m),
            room: lamp.room.centre.extend(sin),
            half: lamp.room.half.extend(cos),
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
    if app.is_plugin_added::<MaterialPlugin<LampMaterial>>() {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../assets/shaders/landmark_lamps.wesl"),
        "embedded://timefly/landmark_lamps.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(LAMP_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<LampMaterial>::default());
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
                yaw: 0.5,
                centre: Vec3::new(4.0, 5.0, 6.0),
                half: Vec3::new(7.0, 8.0, 9.0),
            },
        };
        let m = material([200, 180, 150], &[lamp, lamp]);
        let matte = super::super::material([200, 180, 150]);
        assert_eq!(m.base.base_color, matte.base_color);
        assert_eq!(m.base.emissive, matte.emissive);
        let look = m.extension.look;
        assert_eq!(look.light.w, 2.0);
        assert_eq!(look.lamps[1].at, Vec4::new(1.0, 2.0, 3.0, 9.0));
        assert_eq!(look.lamps[1].room.w, 0.5_f32.sin());
        assert_eq!(look.lamps[1].half.w, 0.5_f32.cos());
        assert_eq!(look.lamps[2], LampUniform::default());
    }

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../assets/shaders/landmark_lamps.wesl");
        for field in [
            "at: vec4<f32>,",
            "room: vec4<f32>,",
            "half: vec4<f32>,",
            "light: vec4<f32>,",
            "fall: vec4<f32>,",
            "lamps: array<Lamp, MAX_LAMPS>,",
            "@binding(100) var<uniform> look: LampLook;",
        ] {
            assert!(wesl.contains(field), "landmark_lamps.wesl lacks `{field}`");
        }
        assert!(wesl.contains(&format!("const MAX_LAMPS: u32 = {MAX_LAMPS}u;")));
    }
}
