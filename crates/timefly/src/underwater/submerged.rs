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
