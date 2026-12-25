//! Textured landmark surfaces ([`Finish::Stone`], [`Finish::Brick`], [`Finish::Plaster`],
//! [`Finish::Whitewash`], [`Finish::Timber`], [`Finish::Planking`], [`Finish::RoofTile`]): reuses the shared
//! settlement kit texture arrays via triplanar model-space projection (`landmark_surface.wesl`),
//! adding zero extra VRAM and no external image files.

use bevy::asset::uuid_handle;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use timefly_landmarks::models::Finish;
use timefly_settlement::textures::Surface;

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};
use crate::textures::{KIT_COLOUR_TEXTURES, KIT_NORMAL_TEXTURES};

/// `landmark_surface.wesl`.
pub const SURFACE_SHADER: Handle<Shader> = uuid_handle!("3f9a1d7c-6e24-4b88-a5c2-7d0e9b3f41a2");

/// A textured landmark material.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SurfaceExtension>;

/// `landmark_surface.wesl`'s `SurfaceLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect, PartialEq)]
pub struct SurfaceLook {
    /// rgb: linear tint multiplier (`target_linear / surface_mean_linear`); w: layer index.
    pub tint: Vec4,
    /// x: metres per texture repeat, below 0 to turn the texture on its side; y: normal relief strength; z: weathering amplitude;
    /// w: shade-floor emissive scalar.
    pub params: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SurfaceExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub colour: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    pub normal: Handle<Image>,
    #[uniform(104)]
    pub look: SurfaceLook,
}

impl MaterialExtension for SurfaceExtension {
    fn fragment_shader() -> ShaderRef {
        SURFACE_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// Maps a landmark surface [`Finish`] to its shared kit [`Surface`], repeat size (m),
/// normal relief strength, and weathering amplitude. A repeat below 0 lies on its side.
pub fn surface_spec(finish: Finish) -> Option<(Surface, f32, f32, f32)> {
    match finish {
        Finish::Stone => Some((Surface::Stone, 2.0, 0.85, 0.10)),
        Finish::Brick => Some((Surface::BakedBrick, 1.4, 0.80, 0.10)),
        Finish::Plaster => Some((Surface::MudPlaster, 2.2, 0.50, 0.09)),
        Finish::Whitewash => Some((Surface::Whitewash, 2.2, 0.35, 0.08)),
        Finish::Timber => Some((Surface::Timber, 1.8, 0.70, 0.10)),
        Finish::Planking => Some((Surface::Timber, -1.5, 0.80, 0.10)),
        Finish::RoofTile => Some((Surface::RoofTile, 1.6, 0.85, 0.09)),
        Finish::Matte | Finish::Glass | Finish::Falls | Finish::Pond => None,
    }
}

/// Linear RGB tint that shifts `surface`'s mean palette colour to `target` (sRGB).
fn linear_tint(surface: Surface, [r, g, b]: [u8; 3]) -> Vec3 {
    let target = Color::srgb_u8(r, g, b).to_linear();
    let [pr, pg, pb] = surface.palette();
    let mean = Color::srgb_u8(pr, pg, pb).to_linear();
    Vec3::new(
        (target.red / mean.red.max(1e-4)).clamp(0.0, 3.0),
        (target.green / mean.green.max(1e-4)).clamp(0.0, 3.0),
        (target.blue / mean.blue.max(1e-4)).clamp(0.0, 3.0),
    )
}

/// Builds the textured material for `finish` tinted to `colour` (sRGB).
pub fn material(finish: Finish, colour: [u8; 3]) -> SurfaceMaterial {
    let (surface, scale_m, relief, weather) =
        surface_spec(finish).unwrap_or((Surface::Stone, 2.0, 0.55, 0.08));
    let tint = linear_tint(surface, colour);
    let shade_floor = BOULDER_SHADE_FLOOR * full_sun_illumination();
    SurfaceMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.9,
            reflectance: 0.22,
            ..default()
        },
        extension: SurfaceExtension {
            colour: KIT_COLOUR_TEXTURES,
            normal: KIT_NORMAL_TEXTURES,
            look: SurfaceLook {
                tint: tint.extend(surface.layer() as f32),
                params: Vec4::new(scale_m, relief, weather, shade_floor),
            },
        },
    }
}

/// Ensures the shared kit texture arrays, shader, and render plugin are registered.
pub fn register(app: &mut App) {
    crate::textures::add_kit_textures(app);
    if app.is_plugin_added::<MaterialPlugin<SurfaceMaterial>>() {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../assets/shaders/landmark_surface.wesl"),
        "embedded://timefly/landmark_surface.wesl",
    );
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    crate::scene::add_growth_shader(&mut shaders);
    let _ = shaders.insert(SURFACE_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<SurfaceMaterial>::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_tint_is_identity_for_the_surface_palette() {
        for finish in [
            Finish::Stone,
            Finish::Brick,
            Finish::Plaster,
            Finish::Whitewash,
            Finish::Timber,
            Finish::Planking,
            Finish::RoofTile,
        ] {
            let (surface, scale, relief, weather) = surface_spec(finish).unwrap();
            let tint = linear_tint(surface, surface.palette());
            assert!((tint - Vec3::ONE).length() < 1e-4, "{finish:?}: {tint}");
            assert!((scale < 0.0) == (finish == Finish::Planking));
            assert!(relief > 0.0 && weather > 0.0);
        }
        assert!(surface_spec(Finish::Matte).is_none());
        assert!(surface_spec(Finish::Glass).is_none());
        assert!(surface_spec(Finish::Falls).is_none());
    }
}
