//! Glass curtain walls on landmarks ([`Finish::Glass`]; One World Trade Center): the glass's
//! body lit as any landmark part, with a sharper sun glint, under a mirror of the view's sky
//! (`glass.wesl`). The sky comes from the view itself (the ambient light's zenith colour and
//! the fog's horizon colour), so one material serves every region, era and the night.
//!
//! [`Finish::Glass`]: timefly_landmarks::models::Finish::Glass

use bevy::prelude::*;
pub use timefly_materials::landmarks::{GLASS_SHADER, GlassExtension, GlassLook, GlassMaterial};

use timefly_landmarks::models::Side;

use super::lamps;
use crate::night::NIGHT_STOPS;
use crate::scene::{REGION_AMBIENT, full_sun_illumination};

/// The glass's reflectance face on (Schlick's f0): coated curtain-wall glass mirrors about a
/// fifth of the sky looking straight at it, and nearly all of it at grazing views.
pub const GLASS_F0: f32 = 0.2;
/// How far the mirrored sky takes the glass's own hue: 0 mirrors the sky as it is, 1 multiplies
/// it by the glass's colour scaled to its brightest channel.
const TINT_SHARE: f32 = 0.45;
/// The mirrored ground's brightness as a share of the horizon's colour: the streets and roofs a
/// facet looking down mirrors.
const GROUND_SHARE: f32 = 0.45;
/// How far the spandrels and mullions darken the glass where they cover it.
const FRAME_DARKEN: f32 = 0.25;
/// One World Trade Center's floors (m; 13.4 ft floor to floor) and curtain-wall panels (m; 5 ft
/// wide).
const FLOOR_M: f32 = 4.08;
const MULLION_M: f32 = 1.52;
/// The spandrel's share of each floor and the mullion's of each panel.
const SPANDREL_SHARE: f32 = 0.12;
const MULLION_SHARE: f32 = 0.06;
/// The glass's sun glint: smoother than the matte parts' 0.92.
const GLASS_ROUGHNESS: f32 = 0.2;

/// How bright a window is with the lamps behind it lit ([`lamps::Lit`]), as a share of a surface
/// of its colour in full sun.
const GLOW: f32 = 0.9;
/// The same for stained glass, whose saturated colours let little through.
const STAINED_GLOW: f32 = 1.3;
/// Stained glass's reflectance face on: a plain pane's, uncoated.
const STAINED_F0: f32 = 0.04;
/// Daylight through stained glass (linear).
const DAYLIGHT: Vec3 = Vec3::new(1.0, 0.98, 0.94);

/// The mirror's tint for glass of `colour` (sRGB): white leaning [`TINT_SHARE`] toward the
/// colour's hue at full brightness.
fn tint([r, g, b]: [u8; 3]) -> Vec3 {
    let c = Color::srgb_u8(r, g, b).to_linear();
    let c = Vec3::new(c.red, c.green, c.blue);
    let hue = c / c.max_element().max(1e-4);
    Vec3::ONE.lerp(hue, TINT_SHARE)
}

/// The material of glass of `colour` (sRGB).
pub fn material(colour: [u8; 3]) -> GlassMaterial {
    GlassMaterial {
        base: StandardMaterial {
            perceptual_roughness: GLASS_ROUGHNESS,
            ..super::material(colour)
        },
        extension: GlassExtension {
            look: GlassLook {
                tint: tint(colour).extend(GLASS_F0),
                sky: Vec4::new(REGION_AMBIENT, GROUND_SHARE, FRAME_DARKEN, NIGHT_STOPS),
                grid: Vec4::new(FLOOR_M, MULLION_M, SPANDREL_SHARE, MULLION_SHARE),
                glow: (lamps::WARM * GLOW * full_sun_illumination()).extend(0.0),
            },
        },
    }
}

/// The material of a pane of stained glass of `colour` (sRGB), seen from `side`: no floors or
/// mullions, and a light of its own ([`Finish::Stained`]).
///
/// [`Finish::Stained`]: timefly_landmarks::models::Finish::Stained
pub fn stained(colour: [u8; 3], side: Side) -> GlassMaterial {
    // The lamps show the glass that is dull from outside in its full colour.
    let full = side.daylit().powf(-2.2);
    let (light, side) = match side {
        Side::Inside => (DAYLIGHT, 1.0),
        Side::Outside => (lamps::WARM * full, 2.0),
    };
    let mut glass = material(colour);
    let look = &mut glass.extension.look;
    look.tint = Vec3::ONE.extend(STAINED_F0);
    look.sky.z = 0.0;
    look.glow = (light * STAINED_GLOW * full_sun_illumination()).extend(side);
    glass
}

/// The shader and the material's render plugin.
pub fn register(app: &mut App) {
    if !timefly_materials::landmarks::register_glass_material(app) {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/glass.wesl"),
        "embedded://timefly/glass.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(GLASS_SHADER.id(), shader);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mirror_leans_blue_for_blue_glass_and_stays_bright() {
        let t = tint([84, 106, 128]);
        assert_eq!(t.z, 1.0);
        assert!(t.x < t.y && t.y < t.z, "{t}");
        assert!(t.min_element() > 1.0 - TINT_SHARE, "{t}");
        assert_eq!(tint([200, 200, 200]), Vec3::ONE);
    }

    #[test]
    fn the_glass_glints_and_keeps_the_matte_parts_shade_floor() {
        let m = material([84, 106, 128]);
        let matte = super::super::material([84, 106, 128]);
        assert!(m.base.perceptual_roughness < matte.perceptual_roughness);
        assert_eq!(m.base.base_color, matte.base_color);
        assert_eq!(m.base.emissive, matte.emissive);
        assert_eq!(m.extension.look.sky.x, REGION_AMBIENT);
    }

    #[test]
    fn stained_glass_glows_by_itself_and_has_no_mullions() {
        let c = [30, 58, 176];
        let [inside, outside] = [Side::Inside, Side::Outside].map(|s| stained(c, s));
        assert_eq!(inside.base.base_color, material(c).base.base_color);
        let wesl = include_str!("../../../timefly/assets/shaders/glass.wesl");
        for (name, m) in [("INSIDE", &inside), ("OUTSIDE", &outside)] {
            let look = m.extension.look;
            assert_eq!(look.sky.z, 0.0, "no frame");
            assert!(look.tint.w < GLASS_F0);
            let side = format!("const STAINED_{name}: f32 = {:.1};", look.glow.w);
            assert!(wesl.contains(&side), "{side}");
        }
        assert_eq!(material(c).extension.look.glow.w, 0.0, "a curtain wall");
    }

    #[test]
    fn the_shader_reads_the_look_it_is_given() {
        let wesl = include_str!("../../../timefly/assets/shaders/glass.wesl");
        for field in ["tint", "sky", "grid", "glow"] {
            let field = format!("{field}: vec4<f32>,");
            assert!(wesl.contains(&field), "glass.wesl lacks `{field}`");
        }
        assert!(wesl.contains("@binding(100) var<uniform> look: GlassLook;"));
    }
}
