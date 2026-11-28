//! Vegetation constants (plan Global Constraints and Task 6 brief): lattice cells, densities and
//! the ground rules' thresholds.

use crate::worldgen::biome::BiomeClass;

/// Lattice spacing at a cube-face centre (m), per size class. The tree cell is 4.5 m (not 6.0)
/// so that 400 trees per hectare (one per 25 m²) fits one tree per cell (20.25 m²).
pub const TREE_CELL_M: f64 = 4.5;
pub const SHRUB_CELL_M: f64 = 2.5;
pub const GROUND_CELL_M: f64 = 0.8;
pub const BOULDER_CELL_M: f64 = 5.0;

/// The seed every vegetation lattice hashes from; each class salts it with its cell size
/// ([`lattice_salt`](super::lattice::lattice_salt)).
pub const VEGETATION_SEED: u32 = 0x7E6E_7A71;

/// Palms grow only at ages below this (Ma).
pub const PALM_MAX_MA: f64 = 80.0;
/// *Prototaxites* stands only between these ages (Ma, inclusive).
pub const PROTOTAXITES_MIN_MA: f64 = 370.0;
pub const PROTOTAXITES_MAX_MA: f64 = 420.0;
/// *Prototaxites* stood scattered among low plants, never as a forest: the Early-plants era's
/// tree density (the biome's tree density × the era's 0.25 share) is thinned by this factor
/// more, so a wet lowland's 100 per hectare becomes 20.
pub const PROTOTAXITES_THINNING: f32 = 0.2;

/// Trees per hectare before the ground rules, per biome (brief); [`plant_mix`] scales them by
/// the era's vegetation share.
///
/// [`plant_mix`]: super::mix::plant_mix
pub fn tree_per_ha(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::TropicalRainforest => 400.0,
        BiomeClass::TemperateRainforest => 350.0,
        BiomeClass::Boreal => 300.0,
        BiomeClass::TemperateBroadleaf => 250.0,
        BiomeClass::Mediterranean => 80.0,
        BiomeClass::MonsoonSavanna => 30.0,
        BiomeClass::Alpine => 5.0,
        BiomeClass::Steppe => 2.0,
        BiomeClass::HotDesert => 0.5,
        BiomeClass::ColdDesert => 0.2,
        BiomeClass::Tundra | BiomeClass::IceCap => 0.0,
    }
}

/// Shrubs (ferns, cycads, cacti, succulents included) per hectare before the ground rules, per
/// biome, scaled by the era's share. Maquis and the fern-filled rainforest understoreys are
/// densest; a desert holds a shrub every 400 m² or so.
pub fn shrub_per_ha(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::TropicalRainforest => 600.0,
        BiomeClass::TemperateRainforest => 700.0,
        BiomeClass::Boreal => 300.0,
        BiomeClass::TemperateBroadleaf => 400.0,
        BiomeClass::Mediterranean => 500.0,
        BiomeClass::MonsoonSavanna => 250.0,
        BiomeClass::Alpine => 300.0,
        BiomeClass::Steppe => 120.0,
        BiomeClass::HotDesert => 25.0,
        BiomeClass::ColdDesert => 40.0,
        BiomeClass::Tundra => 250.0,
        BiomeClass::IceCap => 0.0,
    }
}

/// Ground plants (grass tufts, moss clumps, mushrooms) per hectare in the Modern era, per biome:
/// grassland and tundra carpets are densest, the shaded rainforest floor and deserts sparse.
pub fn ground_per_ha_modern(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::TropicalRainforest => 1_500.0,
        BiomeClass::TemperateRainforest => 4_000.0,
        BiomeClass::Boreal => 5_000.0,
        BiomeClass::TemperateBroadleaf => 2_500.0,
        BiomeClass::Mediterranean => 2_500.0,
        BiomeClass::MonsoonSavanna => 8_000.0,
        BiomeClass::Alpine => 7_000.0,
        BiomeClass::Steppe => 9_000.0,
        BiomeClass::HotDesert => 300.0,
        BiomeClass::ColdDesert => 800.0,
        BiomeClass::Tundra => 8_000.0,
        BiomeClass::IceCap => 0.0,
    }
}

/// Ground plants per hectare before grass (every era from the Early plants to the Flowering
/// plants), scaled by the era's share: moss and, later, mushrooms only, so open dry ground is
/// much barer than with grass, while damp cold ground keeps its moss carpet.
pub fn ground_per_ha_before_grass(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::TropicalRainforest => 1_200.0,
        BiomeClass::TemperateRainforest => 4_000.0,
        BiomeClass::Boreal => 5_000.0,
        BiomeClass::TemperateBroadleaf => 2_000.0,
        BiomeClass::Mediterranean => 600.0,
        BiomeClass::MonsoonSavanna => 600.0,
        BiomeClass::Alpine => 2_500.0,
        BiomeClass::Steppe => 400.0,
        BiomeClass::HotDesert => 100.0,
        BiomeClass::ColdDesert => 200.0,
        BiomeClass::Tundra => 6_000.0,
        BiomeClass::IceCap => 0.0,
    }
}

/// Microbial mats per hectare in the Barren era (not scaled by the era's share, which is 0),
/// everywhere but the ice. Task 9 keeps them only on wet shores.
pub const MICROBIAL_MAT_PER_HA: f32 = 4_000.0;

/// Boulders per hectare on fully exposed rock: the Boulder class's density is this ×
/// `rock_exposure(era, biome)` until Task 10 replaces it with the roughness rule.
pub const BOULDER_PER_HA: f32 = 40.0;

/// Ground rules ([`ground_factor`](super::mix::ground_factor)): nothing grows on more ice than
/// this.
pub const MAX_ICE: f32 = 0.3;
/// Slope (rise over run) fades `[start, end]` per class: trees leave cliffs first.
pub const TREE_SLOPE_FADE: [f32; 2] = [0.5, 0.8];
pub const SHRUB_SLOPE_FADE: [f32; 2] = [0.7, 1.0];
pub const GROUND_SLOPE_FADE: [f32; 2] = [0.9, 1.2];
/// Trees thin from this far below the snowline (m) to none this far below it: the treeline.
pub const TREELINE_FADE_M: [f64; 2] = [600.0, 300.0];
/// Shrubs and ground plants thin from this far below the snowline (m) to none at it, so
/// alpine grass and low shrubs give way to bare rock (design §5.2's alpine example).
pub const SHRUB_SNOW_FADE_M: f64 = 300.0;
pub const GROUND_SNOW_FADE_M: f64 = 150.0;
/// In dry biomes, trees and shrubs near rivers and lakes gain `× (1 + RIPARIAN_GAIN ·
/// riparian)`.
pub const RIPARIAN_GAIN: f32 = 2.0;

/// Barrel cacti stand this high (m), whatever the cactus entry's range (ruling R9-2: drawn at
/// saguaro height they read as giant eggs); an entry whose range is lower keeps it.
pub const BARREL_CACTUS_HEIGHT_M: [f32; 2] = [0.3, 1.5];

/// In the Americas' hot deserts, palms grow only where the riparian byte reaches this (fan-palm
/// oases, ruling R9-2); elsewhere their trees are small broadleaf (palo verde, mesquite).
pub const OASIS_RIPARIAN: f32 = 0.3;
