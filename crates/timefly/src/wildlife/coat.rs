//! Animal coats: `StandardMaterial` lighting over colour painted in the model's own space
//! (`coat.wesl`). Every land animal part gets soft gradients (darker toward the feet and along
//! the back, a paler belly), and the striped and spotted species get their markings painted
//! onto the body instead of modelled as shells over it, which cost the leopard 38k triangles
//! and floated as hoops off the flanks (the 2026-12-07 model review). Under the colour lies a
//! skin ([`Skin`]): fur on the mammals, scales on the reptiles and dinosaurs, a wrinkled,
//! mottled hide on elephants and the other thick-skinned beasts. All of it is painted in the
//! shader from the model-space position, so it costs no texture memory.
use bevy::asset::uuid_handle;
use bevy::color::{Luminance, Mix};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// `coat.wesl`.
pub const COAT_SHADER: Handle<Shader> = uuid_handle!("a3c9d4e2-5b71-4f08-8e26-1d7c0b9f4a53");

/// A wildlife part's material.
pub type CoatMaterial = ExtendedMaterial<StandardMaterial, CoatExtension>;

/// The markings painted over a part's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pattern {
    #[default]
    Plain,
    /// Black stripes across the body, rings round the legs.
    Zebra,
    /// Narrower, broken stripes over a white belly.
    Tiger,
    /// Rosettes on the body, solid spots on the legs.
    Leopard,
    /// Brown patches parted by pale lines, fading down the legs.
    Giraffe,
}

impl Pattern {
    /// The shader's code for it (`coat.wesl`'s `mark.w`).
    fn code(self) -> f32 {
        match self {
            Pattern::Plain => 0.,
            Pattern::Zebra => 1.,
            Pattern::Tiger => 2.,
            Pattern::Leopard => 3.,
            Pattern::Giraffe => 4.,
        }
    }
    /// The markings' colour (sRGB).
    fn mark(self) -> [u8; 3] {
        match self {
            Pattern::Giraffe => [128, 66, 30],
            _ => [32, 26, 24],
        }
    }
    /// Stripes per metre, or cells per metre for spots and patches.
    fn frequency(self) -> f32 {
        match self {
            Pattern::Plain => 0.,
            Pattern::Zebra => 6.,
            Pattern::Tiger => 5.4,
            Pattern::Leopard => 10.,
            Pattern::Giraffe => 3.4,
        }
    }
    /// The belly's colour (sRGB) and how far it replaces the coat there, `None` for a coat
    /// lightened toward cream.
    fn belly(self) -> Option<([u8; 3], f32)> {
        match self {
            Pattern::Tiger => Some(([240, 233, 214], 0.9)),
            Pattern::Leopard => Some(([236, 222, 190], 0.75)),
            Pattern::Giraffe => Some(([226, 204, 160], 0.55)),
            _ => None,
        }
    }
}

/// The skin a part's colour and markings lie on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skin {
    /// Plain colour: eyes, horns, hooves, feathers, shells, plants.
    #[default]
    Smooth,
    /// Short fur: fine streaks running back along the body and down the legs.
    Fur,
    /// Long, shaggy fur in wavy locks (bears, apes, llamas, mammoths, bison).
    Shag,
    /// Rounded scales parted by dark seams, larger along the back.
    Scales,
    /// Thick hide: mottled blotches and fine wrinkles (elephants, rhinos, tapirs, walruses).
    Hide,
}

impl Skin {
    /// The shader's code for it (`coat.wesl`'s `skin.x`).
    fn code(self) -> f32 {
        match self {
            Skin::Smooth => 0.,
            Skin::Fur => 1.,
            Skin::Shag => 2.,
            Skin::Scales => 3.,
            Skin::Hide => 4.,
        }
    }
    /// How strongly its grain lightens and darkens the colour.
    fn strength(self) -> f32 {
        match self {
            Skin::Smooth => 0.,
            Skin::Fur => 0.24,
            Skin::Shag => 0.34,
            Skin::Scales => 0.32,
            Skin::Hide => 0.24,
        }
    }
}

/// A part's coat: its pattern, the height (model metres) below which the legs start, where
/// stripes turn to rings, rosettes to spots and giraffe patches fade, and its skin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Coat {
    pub pattern: Pattern,
    pub belly_m: f32,
    pub skin: Skin,
}

impl Coat {
    pub fn new(pattern: Pattern, belly_m: f32) -> Self {
        Coat {
            pattern,
            belly_m,
            skin: Skin::Smooth,
        }
    }
    pub fn with_skin(self, skin: Skin) -> Self {
        Coat { skin, ..self }
    }
}

/// How strongly the gradients show: the belly's lightening and the back's and feet's
/// darkening. Kept soft so the colours the species were tuned with still read.
const BELLY_LIGHTEN: f32 = 0.45;
const BELLY_STRENGTH: f32 = 0.55;
/// Below this luminance a part (eyes, noses, hooves) keeps its colour: no pale belly.
pub(super) const DARK_PART: f32 = 0.06;

/// `coat.wesl`'s `CoatLook`.
#[derive(Clone, Copy, Debug, Default, ShaderType, Reflect)]
pub struct CoatLook {
    /// rgb: the markings' colour (linear); w: the pattern ([`Pattern::code`]).
    pub mark: Vec4,
    /// rgb: the belly's colour (linear); w: how far it replaces the coat on the underside.
    pub under: Vec4,
    /// x: the model's height in metres (0: no gradients, for groves); y: where the legs start;
    /// z: the pattern's frequency per metre; w: the shade floor the emissive keeps
    /// ([`crate::ships::shade_floor_emissive`]), so painted markings stay dark in shade.
    pub shape: Vec4,
    /// x: the skin ([`Skin::code`]); y: how strongly its grain shows; z, w: unused.
    pub skin: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct CoatExtension {
    #[uniform(100)]
    pub look: CoatLook,
}

impl MaterialExtension for CoatExtension {
    fn fragment_shader() -> ShaderRef {
        COAT_SHADER.into()
    }
}

/// A part's material: `colour` with `coat` painted over it, on a model `height_m` tall (0 for
/// plants, which take no gradients).
pub fn material(colour: Color, coat: Coat, height_m: f32) -> CoatMaterial {
    let linear = |c: [u8; 3]| Color::srgb_u8(c[0], c[1], c[2]).to_linear();
    let base = colour.to_linear();
    let (under, strength) = match coat.pattern.belly() {
        Some((c, s)) => (linear(c), s),
        None => {
            let cream = linear([236, 226, 200]);
            let mixed = base.mix(&cream, BELLY_LIGHTEN);
            let dark = base.luminance() < DARK_PART;
            (mixed, if dark { 0. } else { BELLY_STRENGTH })
        }
    };
    let mark = linear(coat.pattern.mark());
    let floor = crate::ships::shade_floor_emissive(Color::WHITE).red;
    CoatMaterial {
        base: StandardMaterial {
            base_color: colour,
            emissive: crate::ships::shade_floor_emissive(colour),
            perceptual_roughness: 0.9,
            ..default()
        },
        extension: CoatExtension {
            look: CoatLook {
                mark: Vec4::new(mark.red, mark.green, mark.blue, coat.pattern.code()),
                under: Vec4::new(under.red, under.green, under.blue, strength),
                shape: Vec4::new(height_m, coat.belly_m, coat.pattern.frequency(), floor),
                skin: Vec4::new(coat.skin.code(), coat.skin.strength(), 0., 0.),
            },
        },
    }
}

/// The shader and the material's render plugin (the app, not the headless tests, which only
/// need `Assets<CoatMaterial>`).
pub fn register(app: &mut App) {
    if app.is_plugin_added::<MaterialPlugin<CoatMaterial>>() {
        return;
    }
    let shader = Shader::from_wesl(
        include_str!("../../assets/shaders/coat.wesl"),
        "embedded://timefly/coat.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(COAT_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<CoatMaterial>::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coat_codes_match_the_shader() {
        let wesl = include_str!("../../assets/shaders/coat.wesl");
        for (p, name) in [
            (Pattern::Zebra, "ZEBRA"),
            (Pattern::Tiger, "TIGER"),
            (Pattern::Leopard, "LEOPARD"),
            (Pattern::Giraffe, "GIRAFFE"),
        ] {
            let line = format!("const {name}: f32 = {:.1};", p.code());
            assert!(wesl.contains(&line), "coat.wesl lacks `{line}`");
        }
        for (s, name) in [
            (Skin::Fur, "FUR"),
            (Skin::Shag, "SHAG"),
            (Skin::Scales, "SCALES"),
            (Skin::Hide, "HIDE"),
        ] {
            let line = format!("const {name}: f32 = {:.1};", s.code());
            assert!(wesl.contains(&line), "coat.wesl lacks `{line}`");
        }
    }

    #[test]
    fn dark_parts_keep_their_colour_underneath() {
        let eye = material(Color::srgb_u8(32, 26, 24), Coat::default(), 2.);
        assert_eq!(eye.extension.look.under.w, 0.);
        let hide = material(Color::srgb_u8(205, 151, 80), Coat::default(), 2.);
        assert!(hide.extension.look.under.w > 0.);
        let tiger = material(
            Color::srgb_u8(223, 121, 39),
            Coat::new(Pattern::Tiger, 0.4),
            1.5,
        );
        assert_eq!(tiger.extension.look.mark.w, 2.);
        assert_eq!(tiger.extension.look.shape.y, 0.4);
    }
}
