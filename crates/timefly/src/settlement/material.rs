//! The settlement material (M5 plan D7, ruling R8): `settlement.wesl` over Bevy's
//! `StandardMaterial` PBR path, one material per kit family.
//!
//! - **Textures.** The kit textures' two arrays ([`super::textures::kit_texture_arrays`]),
//!   shared by every kit; the look ([`SettlementLook`]) maps each of the kit's materials and
//!   parts (wall, roof) to a layer and a tint.
//! - **The tag** ([`building_tag`]): `temperate << 31 | mapped << 30 | material << 24 | seed & 0xFF_FFFF`. The seed shifts the
//!   texture's offset and varies the tone and warmth of walls and roofs independently.
//! - **The block tier.** The box mesh (its `COLOR.g` 1) draws each material's roof in its mean
//!   colour ([`SettlementLook::means`]): the texture's mean times the tint, so the switch at
//!   [`super::BUILDING_FULL_RANGE_M`] keeps the colour.
//! - **Draws.** No depth prepass (the region camera's prepass is the plants'); full meshes cast
//!   shadows, the block tier does not (R8).

use bevy::asset::uuid_handle;
use bevy::mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::crowds::{SETTLEMENT_BLOCK_DEF, SETTLEMENT_CROWD_DEF, building_crowd_layout};
use super::kits::{KitFamily, MAX_KIT_MATERIALS};
use super::textures::KIT_TEXTURE_M;
use crate::scene::{SUDDEN_LODS, full_sun_illumination};

/// Vertex attributes and shader locations shared by all settlement meshes.
pub const SETTLEMENT_VERTEX_ATTRIBUTES: [(MeshVertexAttribute, u32); 4] = [
    (Mesh::ATTRIBUTE_POSITION, 0),
    (Mesh::ATTRIBUTE_NORMAL, 1),
    (Mesh::ATTRIBUTE_UV_0, 2),
    (Mesh::ATTRIBUTE_COLOR, 5),
];

/// `settlement.wesl`: the settlement's vertex and fragment shaders.
pub const SETTLEMENT_SHADER: Handle<Shader> = uuid_handle!("6b1f3a52-8d4e-4c7a-9f20-5e8c1d7b2a64");

/// The settlement material: Bevy's PBR with [`SettlementExtension`].
pub type SettlementMaterial = ExtendedMaterial<StandardMaterial, SettlementExtension>;

/// A building's material and seed as its mesh tag (`settlement.wesl`).
pub fn building_tag(material: u16, seed: u32, temperate: bool) -> u32 {
    u32::from(temperate) << 31 | u32::from(material.min(63)) << 24 | seed & 0xFF_FFFF
}

pub use timefly_settlement::tiles::city_block_seed;

/// What `settlement.wesl` reads besides the textures.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct SettlementLook {
    /// Per material and part (`material × 2 + part`): x the surface's layer, yzw its tint.
    pub surfaces: [Vec4; 2 * MAX_KIT_MATERIALS],
    /// The same entries' mean colours (linear RGB, tint applied), for the block tier; a wall
    /// entry's w is its material's [`super::kits::Facade`].
    pub means: [Vec4; 2 * MAX_KIT_MATERIALS],
    /// x: the metres one texture spans; y: the shade floor (the terrain's); z: Earth's radius
    /// (m, the curvature drop); w: maximum roof brightness variation (± share).
    pub params: Vec4,
    /// The block tier's cap ([`super::pools::cap_look`]): x the rank (m) at which the cap
    /// hides boxes, 0 while it doesn't bind; y the share of it over which the boxes thin out
    /// before it; z the height (m) up to which a box ranks by distance alone; w the mapped boxes’ cap rank.
    pub cap: Vec4,
}

pub use super::textures::mean_linear;

impl SettlementLook {
    /// The look of `family`: its materials' layers, tints and means, in id order.
    pub fn of(family: &KitFamily, shade_floor: f32) -> SettlementLook {
        let mut look = SettlementLook {
            params: Vec4::new(
                KIT_TEXTURE_M,
                shade_floor,
                timefly_core::region::frame::EARTH_RADIUS_M as f32,
                0.32,
            ),
            ..default()
        };
        for m in &family.materials {
            let k = usize::from(m.id.0);
            if k >= MAX_KIT_MATERIALS {
                continue;
            }
            for (part, surface, tint) in [(0, m.wall, m.wall_tint), (1, m.roof, m.roof_tint)] {
                look.surfaces[2 * k + part] =
                    Vec4::new(surface.layer() as f32, tint[0], tint[1], tint[2]);
                look.means[2 * k + part] = mean_linear(surface, tint).extend(1.0);
            }
            look.means[2 * k].w = f32::from(m.facade as u8);
        }
        look
    }
}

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
        let mut defs: Vec<&'static str> = Vec::new();
        if key.bind_group_data.block {
            defs.push(SETTLEMENT_BLOCK_DEF);
        }
        if key.bind_group_data.crowd {
            let attributes = SETTLEMENT_VERTEX_ATTRIBUTES.map(|(a, at)| a.at_shader_location(at));
            descriptor.vertex.buffers =
                vec![layout.0.get_layout(&attributes)?, building_crowd_layout()];
            defs.push(SETTLEMENT_CROWD_DEF);
            if !SUDDEN_LODS {
                defs.push("VISIBILITY_RANGE_DITHER");
            }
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

/// The full-tier material of `family` over the kit textures.
pub fn settlement_material(
    family: &KitFamily,
    colour: &Handle<Image>,
    normal: &Handle<Image>,
) -> SettlementMaterial {
    make_settlement_material(family, colour, normal, false, false)
}

/// The entity-based block-tier material of `family` (`SETTLEMENT_BLOCK`).
pub fn settlement_block_material(
    family: &KitFamily,
    colour: &Handle<Image>,
    normal: &Handle<Image>,
) -> SettlementMaterial {
    make_settlement_material(family, colour, normal, true, false)
}

/// The instanced block-tier crowd material of `family` (`SETTLEMENT_BLOCK` + `SETTLEMENT_CROWD`).
pub fn settlement_crowd_material(
    family: &KitFamily,
    colour: &Handle<Image>,
    normal: &Handle<Image>,
) -> SettlementMaterial {
    make_settlement_material(family, colour, normal, true, true)
}

fn make_settlement_material(
    family: &KitFamily,
    colour: &Handle<Image>,
    normal: &Handle<Image>,
    block: bool,
    crowd: bool,
) -> SettlementMaterial {
    SettlementMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.9,
            reflectance: 0.3,
            ..default()
        },
        extension: SettlementExtension {
            colour: colour.clone(),
            normal: normal.clone(),
            look: SettlementLook::of(family, shade_floor()),
            block,
            crowd,
        },
    }
}

/// The least light a wall shows (exposure applied): the boulders' and plants' floor.
fn shade_floor() -> f32 {
    crate::scene::BOULDER_SHADE_FLOOR * full_sun_illumination()
}

/// Registers the shader and the material.
pub struct SettlementMaterialPlugin;

impl Plugin for SettlementMaterialPlugin {
    #[tracing::instrument(name = "SettlementMaterialPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let shader = Shader::from_wesl(
            include_str!("../../assets/shaders/settlement.wesl"),
            "embedded://timefly/settlement.wesl",
        );
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        crate::scene::add_growth_shader(&mut shaders);
        let _ = shaders.insert(SETTLEMENT_SHADER.id(), shader);
        app.add_plugins(MaterialPlugin::<SettlementMaterial>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::kits::shipped_kits;

    /// The present-day kit's facades reach the block tier: glass on the towers, windows on
    /// the brick blocks (the kit's own test checks the table).
    #[test]
    fn the_present_day_look_carries_its_facades() {
        use timefly_core::settlement::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT};
        let t = shipped_kits();
        let metro = t.family(t.kits.for_family("metro"));
        let look = SettlementLook::of(metro, 0.1);
        assert_eq!(look.means[2 * usize::from(MATERIAL_MONUMENT.0)].w, 2.0);
        assert_eq!(look.means[2 * usize::from(MATERIAL_BAKED_BRICK.0)].w, 1.0);
    }

    #[test]
    fn the_tag_packs_material_and_seed() {
        assert_eq!(building_tag(2, 0x1234_5678, false), 0x0234_5678);
        assert_eq!(building_tag(2, 0x1234_5678, true), 0x8234_5678);
        assert_eq!(building_tag(300, 1, false) >> 24, 63);
    }

    /// The block tier's colour is the texture's mean (its palette entry) times the tint.
    #[test]
    fn the_look_maps_materials_to_layers_and_means() {
        let t = shipped_kits();
        let family = &t.families[0];
        let look = SettlementLook::of(family, 0.1);
        for m in &family.materials {
            let k = usize::from(m.id.0);
            assert_eq!(look.surfaces[2 * k].x, m.wall.layer() as f32);
            assert_eq!(look.surfaces[2 * k + 1].x, m.roof.layer() as f32);
            let mean = look.means[2 * k + 1].truncate();
            assert!((mean - mean_linear(m.roof, m.roof_tint)).length() < 1e-6);
        }
        assert_eq!(look.params.x, KIT_TEXTURE_M);
    }
}
