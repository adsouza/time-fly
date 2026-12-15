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
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::kits::{KitFamily, MAX_KIT_MATERIALS};
use super::textures::KIT_TEXTURE_M;
use crate::scene::full_sun_illumination;

/// `settlement.wesl`: the settlement's vertex and fragment shaders.
pub const SETTLEMENT_SHADER: Handle<Shader> = uuid_handle!("6b1f3a52-8d4e-4c7a-9f20-5e8c1d7b2a64");

/// The settlement material: Bevy's PBR with [`SettlementExtension`].
pub type SettlementMaterial = ExtendedMaterial<StandardMaterial, SettlementExtension>;

/// A building's material and seed as its mesh tag (`settlement.wesl`).
pub fn building_tag(material: u16, seed: u32, temperate: bool) -> u32 {
    u32::from(temperate) << 31 | u32::from(material.min(63)) << 24 | seed & 0xFF_FFFF
}

/// A city street block's seed (its tag's low 24 bits; `settlement.wesl`'s `city_roofs`): its
/// houses' depth and frontage in quarter metres (bits 0 to 7 and 8 to 15), whether they fill the block
/// (bit 16), and seven bits of `seed` for its colour's jitter.
pub fn city_block_seed(seed: u32, house_m: [f64; 2], packed: bool) -> u32 {
    let quarter = |m: f64| (m * 4.0).round().clamp(0.0, 255.0) as u32;
    quarter(house_m[1]) | quarter(house_m[0]) << 8 | u32::from(packed) << 16 | (seed & 0x7F) << 17
}

/// What `settlement.wesl` reads besides the textures.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType, Reflect)]
pub struct SettlementLook {
    /// Per material and part (`material × 2 + part`): x the surface's layer, yzw its tint.
    pub surfaces: [Vec4; 8],
    /// The same entries' mean colours (linear RGB, tint applied), for the block tier; a wall
    /// entry's w is its material's [`super::kits::Facade`].
    pub means: [Vec4; 8],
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

/// The settlement's part of the material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SettlementExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub colour: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    pub normal: Handle<Image>,
    #[uniform(104)]
    pub look: SettlementLook,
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
}

/// The material of `family` over the kit textures.
pub fn settlement_material(
    family: &KitFamily,
    colour: &Handle<Image>,
    normal: &Handle<Image>,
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
    fn build(&self, app: &mut App) {
        let shader = Shader::from_wesl(
            include_str!("../../assets/shaders/settlement.wesl"),
            "embedded://timefly/settlement.wesl",
        );
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(SETTLEMENT_SHADER.id(), shader);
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
