//! Settlement and marker material types, crowd layouts, and plugin registrations.

use bevy_app::App;
use bevy_asset::{Asset, Assets, Handle, uuid_handle};
use bevy_image::Image;
use bevy_material::AlphaMode;
use bevy_math::Vec4;
use bevy_mesh::{
    Mesh, MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexBufferLayout, VertexFormat,
};
use bevy_pbr::{
    ExtendedMaterial, Material, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy_reflect::{Reflect, TypePath};
use bevy_render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    VertexAttribute, VertexStepMode,
};
use bevy_shader::{Shader, ShaderRef};
use bytemuck::{Pod, Zeroable};

use crate::SUDDEN_LODS;

/// Must equal `timefly_settlement::kits::MAX_KIT_MATERIALS` (verified by const assertion in `timefly`).
pub const MAX_KIT_MATERIALS: usize = 5;

/// `settlement.wesl`: the settlement's vertex and fragment shaders.
pub const SETTLEMENT_SHADER: Handle<Shader> = uuid_handle!("6b1f3a52-8d4e-4c7a-9f20-5e8c1d7b2a64");

/// `settlement_markers.wesl`: dated settlements and standalone landmarks.
pub const MARKER_SHADER: Handle<Shader> = uuid_handle!("bb686f8f-4214-4432-b637-56442b4acdf4");

/// `shop_window.wesl`: the rooms seen through shop windows.
pub const SHOP_WINDOW_SHADER: Handle<Shader> = uuid_handle!("c93e1f07-5b2a-4d86-9f31-0a7de4b8c652");

/// Vertex attributes and shader locations shared by all settlement meshes.
pub const SETTLEMENT_VERTEX_ATTRIBUTES: [(MeshVertexAttribute, u32); 4] = [
    (Mesh::ATTRIBUTE_POSITION, 0),
    (Mesh::ATTRIBUTE_NORMAL, 1),
    (Mesh::ATTRIBUTE_UV_0, 2),
    (Mesh::ATTRIBUTE_COLOR, 5),
];

/// `settlement.wesl` shader def for block-tier rendering (skips kit texture sampling, TBN,
/// openings, weathering, and ivy).
pub const SETTLEMENT_BLOCK_DEF: &str = "SETTLEMENT_BLOCK";
/// `settlement.wesl` shader def for instanced block-tier crowds.
pub const SETTLEMENT_CROWD_DEF: &str = "SETTLEMENT_CROWD";
/// `settlement.wesl` shader def for WebGL2's compact fragment path (skips multi-branch procedural
/// facades, ivy loops, normal-map TBN, and dynamic constant-array lookups that spill registers on
/// mobile TBDR GPUs).
pub const SETTLEMENT_SIMPLE_DEF: &str = "SETTLEMENT_SIMPLE";

/// One block-tier building (or its platform) as `settlement.wesl` reads it from vertex buffer 1.
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct BuildingCrowdInstance {
    pub origin: [f32; 3],
    pub yaw: f32,
    pub scale: [f32; 3],
    pub tag: u32,
    pub dither: i32,
}

/// [`BuildingCrowdInstance`]'s vertex buffer layout: slot 1, stepping per instance.
pub fn building_crowd_layout() -> VertexBufferLayout {
    let attribute = |format, offset, shader_location| VertexAttribute {
        format,
        offset,
        shader_location,
    };
    VertexBufferLayout {
        array_stride: size_of::<BuildingCrowdInstance>() as u64,
        step_mode: VertexStepMode::Instance,
        attributes: vec![
            attribute(VertexFormat::Float32x4, 0, 6),
            attribute(VertexFormat::Float32x3, 16, 7),
            attribute(VertexFormat::Uint32, 28, 8),
            attribute(VertexFormat::Sint32, 32, 9),
        ],
    }
}

/// What `settlement.wesl` reads besides the textures.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct SettlementLook {
    /// Per material and part (`material × 2 + part`): x the surface's layer, yzw its tint.
    pub surfaces: [Vec4; 2 * MAX_KIT_MATERIALS],
    /// The same entries' mean colours (linear RGB, tint applied), for the block tier; a wall
    /// entry's w is its material's facade code.
    pub means: [Vec4; 2 * MAX_KIT_MATERIALS],
    /// x: the metres one texture spans; y: the shade floor; z: Earth's radius (m); w: roof variation.
    pub params: Vec4,
    /// The block tier's cap rank parameters.
    pub cap: Vec4,
}

/// The settlement material: Bevy's PBR with [`SettlementExtension`].
pub type SettlementMaterial = ExtendedMaterial<StandardMaterial, SettlementExtension>;

/// Pipeline key for [`SettlementExtension`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SettlementMaterialKey {
    pub block: bool,
    pub crowd: bool,
}

impl From<&SettlementExtension> for SettlementMaterialKey {
    fn from(ext: &SettlementExtension) -> Self {
        Self {
            block: ext.block,
            crowd: ext.crowd,
        }
    }
}

/// The settlement's part of the material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(SettlementMaterialKey)]
pub struct SettlementExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub colour: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    pub normal: Handle<Image>,
    #[uniform(104)]
    pub look: SettlementLook,
    /// Block-tier pipeline (`SETTLEMENT_BLOCK`): skips kit texture fetches, TBN, openings,
    /// weathering, and ivy.
    pub block: bool,
    /// Instanced block-tier crowd pipeline (`SETTLEMENT_CROWD`).
    pub crowd: bool,
}

fn settlement_shader_defs(key: SettlementMaterialKey) -> Vec<&'static str> {
    let mut defs = Vec::new();
    if key.block {
        defs.push(SETTLEMENT_BLOCK_DEF);
    }
    if key.crowd {
        defs.push(SETTLEMENT_CROWD_DEF);
        if !SUDDEN_LODS {
            defs.push("VISIBILITY_RANGE_DITHER");
        }
    }
    if SUDDEN_LODS {
        defs.push(SETTLEMENT_SIMPLE_DEF);
    }
    defs
}

impl MaterialExtension for SettlementExtension {
    fn vertex_shader() -> ShaderRef {
        SETTLEMENT_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        SETTLEMENT_SHADER.into()
    }
    // No depth prepass (R8; the region camera's prepass is the plants', M4 Task 13c).
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        true
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let defs = settlement_shader_defs(key.bind_group_data);
        if key.bind_group_data.crowd {
            let attributes = SETTLEMENT_VERTEX_ATTRIBUTES.map(|(a, at)| a.at_shader_location(at));
            descriptor.vertex.buffers =
                vec![layout.0.get_layout(&attributes)?, building_crowd_layout()];
        }
        for def in defs {
            descriptor.vertex.shader_defs.push(def.into());
            if let Some(fragment) = descriptor.fragment.as_mut() {
                fragment.shader_defs.push(def.into());
            }
        }
        Ok(())
    }
}

/// Dated settlements and standalone landmarks marker material.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct MarkerMaterial {
    /// Scale, opacity, Earth radius, regional fog end. Negative scale selects landmark
    /// ink: globe diameter in physical pixels or regional radius at 720p.
    #[uniform(0)]
    pub style: Vec4,
}

impl Material for MarkerMaterial {
    fn vertex_shader() -> ShaderRef {
        MARKER_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        MARKER_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// What stands in a shop, seen through its window.
pub type ShopWindowMaterial = ExtendedMaterial<StandardMaterial, ShopWindowExtension>;

/// `shop_window.wesl`'s `WindowLook`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct ShopWindowLook {
    /// x, y: the window's foot and head (m); z: how far off (m) rooms are gone; w: over how many
    /// metres they fade.
    pub rect: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct ShopWindowExtension {
    #[uniform(100)]
    pub look: ShopWindowLook,
}

impl MaterialExtension for ShopWindowExtension {
    fn fragment_shader() -> ShaderRef {
        SHOP_WINDOW_SHADER.into()
    }
    // The room stands within a building: only its shader knows where it is seen.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Registers the material of what is seen through shop windows, and its shader's `source`.
pub fn register_shop_window_material(app: &mut App, source: &'static str) {
    app.add_plugins(MaterialPlugin::<ShopWindowMaterial>::default());
    let shader = Shader::from_wesl(source, "embedded://timefly/shop_window.wesl");
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(SHOP_WINDOW_SHADER.id(), shader);
}

/// Registers the settlement material plugin.
pub fn register_settlement_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<SettlementMaterial>::default());
}

/// Registers the settlement marker material plugin.
pub fn register_marker_material(app: &mut App) {
    app.add_plugins(MaterialPlugin::<MarkerMaterial>::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_shader_defs_match_material_key() {
        for block in [false, true] {
            for crowd in [false, true] {
                let key = SettlementMaterialKey { block, crowd };
                let defs = settlement_shader_defs(key);
                assert_eq!(defs.contains(&SETTLEMENT_BLOCK_DEF), block);
                assert_eq!(defs.contains(&SETTLEMENT_CROWD_DEF), crowd);
                assert_eq!(
                    defs.contains(&"VISIBILITY_RANGE_DITHER"),
                    crowd && !SUDDEN_LODS
                );
                assert_eq!(defs.contains(&SETTLEMENT_SIMPLE_DEF), SUDDEN_LODS);
            }
        }
        let ext = SettlementExtension {
            colour: Handle::default(),
            normal: Handle::default(),
            look: SettlementLook::default(),
            block: true,
            crowd: true,
        };
        assert_eq!(
            SettlementMaterialKey::from(&ext),
            SettlementMaterialKey {
                block: true,
                crowd: true
            }
        );
    }
}
