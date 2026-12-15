//! What the plants share with the region's other features: the view they are placed for, the
//! tile streaming's sets, the thinning's cap constants and the plant mesh tag.

use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::terrain::LodSettings;
use timefly_core::worldgen::generate::RegionGrid;

/// What the plants are placed for: the region grid and its LOD lattice, and the camera
/// (region-local metres, and its heading along the ground, a unit `(x, z)`). Written from the
/// terrain scene and the region camera each frame (`sync_plant_view`); no view, no plants.
#[derive(Resource, Clone, Debug)]
pub struct PlantView {
    pub grid: Arc<RegionGrid>,
    pub settings: LodSettings,
    pub camera_local_m: DVec3,
    pub heading: DVec2,
}

/// The tile streaming's set (in `PostUpdate`, before the anchors are placed and the plant pools
/// step): the plant view's sync ([`PlantViewSystems`]) runs before it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlantTileSystems;

/// The system that copies the terrain scene and the region camera into the [`PlantView`]
/// (`PostUpdate`). Whatever places by the view orders itself after it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlantViewSystems;

/// The cap's fade band, a share of the cap distance (inside it).
pub const CAP_BAND_SHARE: f32 = 0.1;

/// The cap distance when the cap does not bind (m).
pub const NO_CAP_M: f32 = 1.0e9;

/// A plant instance's [`MeshTag`](bevy::mesh::MeshTag): `biome << 27 | era << 24 | seed &
/// 0xFF_FFFF` (biome 4 bits, era 3 bits).
pub fn plant_tag(biome: BiomeClass, era: VegetationEra, seed: u32) -> u32 {
    (biome as u32) << 27 | (era as u32) << 24 | seed & 0xFF_FFFF
}

/// A tag's biome, era and seed (`None` for a biome or era code past the last).
pub fn plant_tag_parts(tag: u32) -> Option<(BiomeClass, VegetationEra, u32)> {
    let biome = *BiomeClass::ALL.get((tag >> 27) as usize)?;
    let era = *VegetationEra::ALL.get(((tag >> 24) & 7) as usize)?;
    Some((biome, era, tag & 0xFF_FFFF))
}
