//! The material of what lies, grows and swims under the water: painted by its vertex colours, lit
//! like everything else in the region, with the ripples' net of light playing over it
//! (`submerged.wesl`).

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};

pub const SUBMERGED_SHADER: Handle<Shader> = uuid_handle!("0b0d7c6a-52c9-4f7e-8f43-6a2d4e5b9c11");

pub type SubmergedMaterial = ExtendedMaterial<StandardMaterial, SubmergedExtension>;

/// `SubmergedLook` in `submerged.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct SubmergedLook {
    /// x: the least light a surface shows; y: how much of the net of light it takes; z: a fish's
    /// scales to the metre; w: how much they shimmer, 0 to 1.
    pub light: Vec4,
    /// What bends in waves as it swims ([`Wave`]); all 0 for what doesn't.
    pub wave: Vec4,
    /// What beats broad soft wings ([`Flap`]); all 0 for what doesn't.
    pub flap: Vec4,
    /// x: the least light a surface shows where it faces the eye.
    pub facing: Vec4,
}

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

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default)]
pub struct SubmergedExtension {
    #[uniform(100)]
    pub look: SubmergedLook,
}

impl MaterialExtension for SubmergedExtension {
    fn vertex_shader() -> ShaderRef {
        SUBMERGED_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SUBMERGED_SHADER.into()
    }
    // The prepass would draw the leaves where they stand, not where the water has carried them.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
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
        include_str!("../../assets/shaders/submerged.wesl"),
        "embedded://timefly/submerged.wesl",
    );
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    crate::scene::add_daylight_shader(&mut shaders);
    let _ = shaders.insert(SUBMERGED_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<SubmergedMaterial>::default());
}
