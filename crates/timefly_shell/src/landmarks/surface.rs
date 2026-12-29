//! Textured landmark surfaces ([`Finish::Stone`], [`Finish::Brick`], [`Finish::Plaster`],
//! [`Finish::Whitewash`], [`Finish::Timber`], [`Finish::Planking`], [`Finish::RoofTile`],
//! [`Finish::PaintedSteel`], [`Finish::Asphalt`]): reuses the shared settlement kit texture arrays
//! via triplanar model-space projection (`landmark_surface.wesl`), adding zero extra VRAM and no external image files.

use bevy::prelude::*;
use timefly_landmarks::models::Finish;
pub use timefly_materials::landmarks::{
    SURFACE_SHADER, SurfaceExtension, SurfaceLook, SurfaceMaterial,
};
use timefly_settlement::textures::Surface;

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};
use crate::textures::{KIT_COLOUR_TEXTURES, KIT_NORMAL_TEXTURES};

/// Metres to an asphalt texture's repeat, and to the repeat of the same texture drawn large as the
/// road's wear. Both divide a survey chunk (400 m), so that the roads' chunks meet without a seam.
pub const ROAD_REPEAT_M: f32 = 1.6;
pub const ROAD_WEAR_M: f32 = 400.0 / 23.0;
/// How strongly the wear lightens and darkens a road.
const ROAD_WEAR: f32 = 1.0;
/// How much damp darkens the foot of a wall by the water.
const DAMP: f32 = 0.16;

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
        Finish::PaintedSteel => Some((Surface::PaintedSteel, 2.4, 0.45, 0.09)),
        Finish::Asphalt => Some((Surface::Asphalt, ROAD_REPEAT_M, 0.75, 0.0)),
        Finish::Matte
        | Finish::Glass
        | Finish::Stained(_)
        | Finish::Falls
        | Finish::Pond
        | Finish::Flare
        | Finish::Screen => None,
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

/// `SurfaceLook::wear` of `finish`: a road's broad wear, or a wall's damp foot.
fn wear(finish: Finish) -> Vec4 {
    if finish != Finish::Asphalt {
        return Vec4::new(DAMP, 0.0, 1.0, 0.0);
    }
    let [r, g, b] = Surface::Asphalt.palette();
    let mean = Color::srgb_u8(r, g, b).to_linear().green;
    Vec4::new(0.0, ROAD_WEAR_M, mean, ROAD_WEAR)
}

/// A road's asphalt of `colour` (sRGB), lifted toward the eye by `depth_bias`. Its mesh carries its
/// positions ([`road_mesh`]).
pub fn asphalt(colour: [u8; 3], depth_bias: f32) -> SurfaceMaterial {
    let mut material = material(Finish::Asphalt, colour);
    material.base.depth_bias = depth_bias;
    material
}

/// A flat shaded mesh to draw with [`asphalt`].
pub fn road_mesh(mut mesh: Mesh) -> Mesh {
    timefly_landmarks::models::carry_positions(&mut mesh);
    mesh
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
                wear: wear(finish),
            },
        },
    }
}

/// Ensures the shared kit texture arrays, shader, and render plugin are registered.
pub fn register(app: &mut App) {
    crate::textures::add_kit_textures(app);
    if !timefly_materials::landmarks::register_surface_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/landmark_surface.wesl"),
        "embedded://timefly/landmark_surface.wesl",
    );
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    crate::scene::add_growth_shader(&mut shaders);
    let _ = shaders.insert(SURFACE_SHADER.id(), shader);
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

    /// Asphalt has its broad wear and no damp foot, whatever height it lies at, and its repeats
    /// divide a survey chunk; every other surface is drawn on all its sides.
    #[test]
    fn a_road_wears_and_a_wall_gets_damp() {
        let road = asphalt([91, 91, 89], 200.0);
        assert_eq!(road.base.depth_bias, 200.0);
        let look = road.extension.look;
        assert_eq!((look.wear.x, look.params.z), (0.0, 0.0));
        assert!(look.wear.y > 5.0 * look.params.x && look.wear.w > 0.0);
        assert!((0.0..1.0).contains(&look.wear.z));
        for repeat in [ROAD_REPEAT_M, ROAD_WEAR_M] {
            let times = timefly_settlement::survey::CHUNK_M / f64::from(repeat);
            assert!((times - times.round()).abs() < 1e-3, "{repeat}");
        }
        for finish in [Finish::Stone, Finish::PaintedSteel] {
            let look = material(finish, [192, 54, 36]).extension.look;
            assert_eq!((look.wear.x, look.wear.y), (DAMP, 0.0));
            assert!(
                look.tint.xyz().max_element() < 3.0,
                "the tint isn't clamped"
            );
        }
    }
}
