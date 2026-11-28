//! Plants in region worlds (M4 design §5.3): kinds generated in code, placed around the fly and
//! drawn through instanced scatter pools ([`crate::scatter::ScatterPool`]) with their own
//! material.
//!
//! - [`material`]: the plants' material and shader (`plants.wesl`): their vertex layout and part
//!   codes, the instance tag (biome, era and seed), painterly sway, foliage that dithers out near
//!   the camera, Bevy's dithered LOD crossfade, palette tinting and base darkening.
//! - [`meshes`]: every kind's meshes, generated in code: three variants, a full and a low LOD
//!   (ground kinds one), each split into an opaque and a foliage mesh.

pub mod material;
pub mod meshes;

pub use material::{
    PlantExtension, PlantLook, PlantMaterial, PlantMaterialPlugin, PlantPart, PlantSurface,
    plant_material, plant_tag, plant_tag_parts,
};
