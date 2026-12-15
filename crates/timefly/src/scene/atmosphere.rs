//! The region's air: the sky's colours and the fog's reach for its era and look biome, which
//! the sky dome, the terrain's ambient light and the cloud all tint by (review 3, F5: the terrain
//! and the cloud read them here, not from the sky).

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::region::biome::{BiomeClass, VegetationEra, vegetation_era};
use timefly_core::worldgen::generate::RegionGrid;

type Srgb = [u8; 3];

/// `(zenith, horizon)` per era, indexed by `VegetationEra as usize`.
const ERA_SKY: [(Srgb, Srgb); 6] = [
    ([118, 126, 150], [224, 184, 138]), // Barren: dusty grey-violet over an ochre haze
    ([100, 128, 168], [216, 194, 160]), // EarlyPlants
    ([88, 128, 172], [204, 204, 186]),  // FirstForests: humid coal-swamp haze
    ([84, 128, 180], [216, 202, 172]),  // ConiferAge: hot greenhouse haze
    ([72, 126, 192], [198, 210, 216]),  // FloweringPlants
    ([62, 122, 202], [184, 208, 232]),  // Modern: clean blue
];

/// A biome's horizon haze `(colour, amount)`, indexed by `BiomeClass as usize`.
const BIOME_HAZE: [(Srgb, f32); 12] = [
    ([212, 220, 214], 0.30), // TropicalRainforest: humid white
    ([226, 210, 176], 0.25), // MonsoonSavanna
    ([232, 202, 150], 0.45), // HotDesert: dust
    ([216, 202, 172], 0.30), // ColdDesert
    ([218, 204, 168], 0.25), // Steppe
    ([226, 212, 182], 0.20), // Mediterranean
    ([200, 210, 220], 0.00), // TemperateBroadleaf
    ([210, 218, 222], 0.25), // TemperateRainforest
    ([204, 220, 238], 0.20), // Boreal
    ([206, 222, 240], 0.30), // Tundra
    ([212, 228, 246], 0.35), // IceCap
    ([206, 222, 240], 0.25), // Alpine
];

/// How far the fog's colour leans from the horizon toward the zenith: distant land reads a
/// little bluer than the sky at the horizon line.
const FOG_ZENITH_SHARE: f32 = 0.15;

/// The sky's colours for an era and biome, linear and before exposure-independent tonemapping:
/// `(zenith, horizon, fog)`. The dome blends zenith to horizon; the fog colour is the horizon
/// leaning slightly toward the zenith.
pub fn sky_tint(era: VegetationEra, biome: BiomeClass) -> (Color, Color, Color) {
    let (zenith, horizon) = ERA_SKY[era as usize];
    let (haze, amount) = BIOME_HAZE[biome as usize];
    let zenith = linear(zenith);
    let horizon = linear(horizon).mix(&linear(haze), amount);
    let fog = horizon.mix(&zenith, FOG_ZENITH_SHARE);
    (
        Color::LinearRgba(zenith),
        Color::LinearRgba(horizon),
        Color::LinearRgba(fog),
    )
}

/// The fog's visibility (m) for an era and biome: hazier in dusty, humid and barren air.
pub fn fog_visibility_m(era: VegetationEra, biome: BiomeClass) -> f32 {
    let biome_m = match biome {
        BiomeClass::HotDesert => 220_000.0,
        BiomeClass::TropicalRainforest | BiomeClass::TemperateRainforest => 250_000.0,
        BiomeClass::ColdDesert | BiomeClass::Steppe | BiomeClass::MonsoonSavanna => 300_000.0,
        BiomeClass::Mediterranean | BiomeClass::TemperateBroadleaf => 340_000.0,
        BiomeClass::Boreal | BiomeClass::Alpine => 400_000.0,
        BiomeClass::Tundra | BiomeClass::IceCap => 460_000.0,
    };
    let era_factor = match era {
        VegetationEra::Barren => 0.75,
        VegetationEra::EarlyPlants => 0.8,
        VegetationEra::FirstForests | VegetationEra::ConiferAge => 0.85,
        VegetationEra::FloweringPlants => 0.95,
        VegetationEra::Modern => 1.0,
    };
    biome_m * era_factor
}

fn linear(c: Srgb) -> LinearRgba {
    Color::srgb_u8(c[0], c[1], c[2]).to_linear()
}

/// The region's vegetation era (from its snapshot) and its look biome: the commonest biome over
/// the inner field's land (every fourth texel each way), or the centre texel's where the field
/// has no land.
pub fn region_look(grid: &RegionGrid) -> (VegetationEra, BiomeClass) {
    let era = vegetation_era(YearsBp(grid.spec.snapshot.0));
    let field = &grid.inner;
    let res = field.res() as usize;
    let mut counts = [0u32; 12];
    for row in (0..res).step_by(4) {
        for col in (0..res).step_by(4) {
            let i = row * res + col;
            if field.elevation_m()[i] > 0.0 {
                counts[usize::from(field.surface()[i][0]).min(11)] += 1;
            }
        }
    }
    let commonest = (0..12).max_by_key(|&b| (counts[b], std::cmp::Reverse(b)));
    let biome = match commonest {
        Some(b) if counts[b] > 0 => b,
        _ => usize::from(field.surface()[(res / 2) * res + res / 2][0]).min(11),
    };
    (era, BiomeClass::ALL[biome])
}

/// The region centre's latitude (degrees) in the era frame (`CoarseField::paleolat`).
pub fn centre_lat_deg(grid: &RegionGrid) -> f32 {
    grid.spec
        .center
        .0
        .normalize()
        .y
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees() as f32
}
