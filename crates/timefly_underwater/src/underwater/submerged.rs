//! The material of what lies, grows and swims under the water: painted by its vertex colours, lit
//! like everything else in the region, with the ripples' net of light playing over it
//! (`submerged.wesl`).

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use timefly_geom::Builder;
pub use timefly_materials::underwater::{
    SUBMERGED_SHADER, SubmergedExtension, SubmergedLook, SubmergedMaterial,
};

use super::animal_models::painted;
use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};

/// The waves along a body that swims like an eel, in its own measures. A vertex swings to the side
/// by the slow wave of the body, which grows from the snout to the tail, and by the quick ripple
/// of its fins, as many metres as its colour's alpha falls short of 1.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Wave {
    /// How far (m) its tail swings either way.
    pub body_m: f32,
    /// Its length (m), its middle at the origin.
    pub long_m: f32,
    /// How many ripples stand along it, and how many pass a second.
    pub ripples: f32,
    pub beats_per_s: f32,
}

/// Wings that beat up and down together, bending as they do.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Flap {
    /// How far (m) their tips go either way.
    pub tip_m: f32,
    /// From the middle of the body to a tip (m).
    pub wing_m: f32,
    /// How far (radians) the tips are behind the body.
    pub lag: f32,
    pub beats_per_s: f32,
}

/// How an animal's lights shine ([`glowing`]), each over a white thing's brightness in full sun.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glow {
    /// The light its lights always give, in their own colours.
    pub steady: f32,
    /// How much its combs split the daylight into colours, 0 to 1.
    pub rainbow: f32,
    /// The light its combs give when it flashes.
    pub flash: f32,
    /// How clear the rest of its body is, 0 to 1.
    pub clear: f32,
}

/// The alpha of a vertex colour from which it is a light's, to 1 over it from the light's one end
/// to its other.
pub(super) const LIGHT_ALPHA: f32 = 3.0;
/// The alpha from which it is a ball of lit haze's, to 1 over it by how thick that is.
const HAZE_ALPHA: f32 = 5.0;

/// `mesh` as lights, each corner as far along its light (0 to 1) as `place` says.
pub(super) fn glowing(mut mesh: Mesh, place: impl Fn(Vec3) -> f32) -> Mesh {
    let along: Vec<f32> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => {
            at.iter().map(|p| place(Vec3::from_array(*p))).collect()
        }
        _ => Vec::new(),
    };
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for (colour, along) in colours.iter_mut().zip(along) {
            colour[3] = LIGHT_ALPHA + along;
        }
    }
    mesh
}

/// The water a light at `centre` lights round it: a soft ball of `colour`, `thick` (0 to 1) in the
/// middle. Its material is a [`clear_material`].
pub(super) fn haze(centre: Vec3, radii: Vec3, colour: Vec3, thick: f32) -> Mesh {
    let mut ball = Builder::default();
    ball.sheet(10, 16, |around, down| {
        let (s, c) = (PI * down).sin_cos();
        let (z, x) = (TAU * around).sin_cos();
        centre + radii * Vec3::new(s * x, c, s * z)
    });
    let mut mesh = painted(&ball, |_, _| colour);
    if let Some(VertexAttributeValues::Float32x4(colours)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for colour in colours {
            colour[3] = HAZE_ALPHA + thick;
        }
    }
    mesh
}

impl From<Glow> for Vec4 {
    fn from(g: Glow) -> Vec4 {
        let white = full_sun_illumination();
        Vec4::new(g.steady * white, g.rainbow, g.flash * white, g.clear)
    }
}

impl From<Flap> for Vec4 {
    fn from(f: Flap) -> Vec4 {
        Vec4::new(f.tip_m, f.wing_m, f.lag, f.beats_per_s)
    }
}

impl From<Wave> for Vec4 {
    fn from(w: Wave) -> Vec4 {
        Vec4::new(w.body_m, w.long_m, w.ripples, w.beats_per_s)
    }
}

/// A surface painted by its mesh's vertex colours.
pub fn submerged_material(roughness: f32) -> SubmergedMaterial {
    SubmergedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: roughness,
            reflectance: 0.25,
            ..default()
        },
        extension: SubmergedExtension {
            look: SubmergedLook {
                light: Vec4::new(BOULDER_SHADE_FLOOR * full_sun_illumination(), 1.0, 0.0, 0.0),
                wave: Vec4::ZERO,
                flap: Vec4::ZERO,
                glow: Vec4::ZERO,
                facing: Vec4::ZERO,
            },
        },
    }
}

/// [`submerged_material`] for thin leaves, which are seen from both sides and lit alike on them.
pub fn growth_material() -> SubmergedMaterial {
    let mut material = submerged_material(0.75);
    material.base.cull_mode = None;
    material
}

/// [`submerged_material`] for what is clear or no more than light: its far side shows through it.
pub fn clear_material(roughness: f32) -> SubmergedMaterial {
    let mut material = submerged_material(roughness);
    material.base.alpha_mode = AlphaMode::Blend;
    material.base.cull_mode = None;
    material
}

/// A triangle with the vertex layout of everything in this material, for the warm-up.
pub fn stand_in_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

/// The shader and the material's render plugin.
pub(super) fn register(app: &mut App) {
    let shader = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/submerged.wesl"),
        "embedded://timefly/submerged.wesl",
    );
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    crate::scene::add_daylight_shader(&mut shaders);
    let _ = shaders.insert(SUBMERGED_SHADER.id(), shader);
    timefly_materials::underwater::register_submerged_material(app);
}
