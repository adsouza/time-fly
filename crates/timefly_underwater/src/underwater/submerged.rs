//! The material of what lies, grows and swims under the water: painted by its vertex colours, lit
//! like everything else in the region, with the ripples' net of light playing over it
//! (`submerged.wesl`).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
pub use timefly_materials::underwater::{
    SUBMERGED_SHADER, SubmergedExtension, SubmergedLook, SubmergedMaterial,
};

use crate::scene::{BOULDER_SHADE_FLOOR, full_sun_illumination};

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
