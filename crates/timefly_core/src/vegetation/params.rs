//! Vegetation constants (plan Global Constraints and Task 6 brief): lattice cells, densities and
//! the ground rules' thresholds.

use crate::region::biome::BiomeClass;

/// Lattice spacing at a cube-face centre (m), per size class. The tree cell is 4.5 m (not 6.0)
/// so that 400 trees per hectare (one per 25 m²) fits one tree per cell (20.25 m²).
pub const TREE_CELL_M: f64 = 4.5;
pub const SHRUB_CELL_M: f64 = 2.5;
pub const GROUND_CELL_M: f64 = 0.8;
pub const BOULDER_CELL_M: f64 = 5.0;

/// The seed every vegetation lattice hashes from; each class salts it with its cell size
/// ([`lattice_salt`](super::lattice::lattice_salt)).
pub const VEGETATION_SEED: u32 = crate::spatial::LATTICE_SEED;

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

/// Mangrove trees per hectare where the map's cover is full, before the ground rules: a closed
/// tidal forest, as dense as a rainforest's canopy trees.
pub const MANGROVE_TREE_PER_HA: f32 = 450.0;
/// Mangroves stand in drawn water up to this deep (m): the mud at a creek's edge, not its
/// channel, so the trees line the creeks rather than stand out in them.
pub const MANGROVE_WATER_M: f32 = 0.3;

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

/// Boulders per hectare on the roughest ground: the Boulder class's density is this ×
/// roughness² ([`boulder_per_ha`](super::mix::boulder_per_ha); the roughness is the ecology
/// field's byte 2, Task 3).
pub const BOULDER_PER_HA: f32 = 40.0;
/// The heights (m above the sea) between which storm waves stop keeping a shore's rock and pebbles
/// bare of plants.
pub const BARE_SHORE_M: [f32; 2] = [2.5, 4.5];
/// Boulders per hectare a wholly rocky shore adds ([`crate::region::shore`]), each with the
/// heights (m above the sea) between which they thin out to none: those scattered over its ledges,
/// and those the waves heap at the water's edge. With [`BOULDER_PER_HA`] they fill the lattice, which
/// holds 400 a hectare: one to a [`BOULDER_CELL_M`] cell.
pub const SHORE_BOULDERS: [(f32, [f32; 2]); 2] = [(130.0, [4.0, 9.0]), (230.0, [1.2, 2.4])];
/// The boulders' size classes, as `(radius range (m), share of the count)`: small, mid-size
/// (in clusters of [`BOULDER_CLUSTER_SIZE`]) and large (Task 10 brief).
pub const BOULDER_SMALL: ([f32; 2], f32) = ([0.3, 0.8], 0.70);
pub const BOULDER_MID: ([f32; 2], f32) = ([0.8, 1.6], 0.25);
pub const BOULDER_LARGE: ([f32; 2], f32) = ([1.6, 2.5], 0.05);
/// A cluster of mid-size boulders holds this many (inclusive), around its seed cell.
pub const BOULDER_CLUSTER_SIZE: [u32; 2] = [3, 7];
/// A field boulder's bottom lies this share of its height below the lowest drawn ground under
/// it (the rapids rocks' `BOULDER_EMBED`).
pub const BOULDER_FIELD_EMBED: f32 = 0.2;
/// A coarser terrain LOD may draw a boulder only while its ground's worst drop below LOD 0's
/// (the relief octaves it cannot resolve, plus [`BOULDER_SAG_M`]) is at most this share of the
/// boulder's radius: the boulder is seated under every LOD that may draw it, so that is all the
/// deeper it can sit at LOD 0 (at most 70% of its height under the lowest ground round it, with
/// [`BOULDER_FIELD_EMBED`]; the worst measured is under half that). At 0.5 the small boulders
/// (70% of them) faded out from 66 m, a ring of thinning round the camera at cruise height.
pub const BOULDER_SEAT_SHARE: f32 = 1.0;
/// A coarser LOD's triangles sag this far (m) below the heights at their vertices (Task 9's
/// seating tolerance).
pub const BOULDER_SAG_M: f32 = 0.05;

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

/// A river's gallery strip (river-heads step 4): the bank within `[0]` m of a river's water is
/// all gallery, fading to none `[1]` m out (farther by a wider river's half-width), read from the
/// drawn ribbon ([`gallery_of`](super::place::gallery_of)). Its trees and shrubs take the
/// riparian gain `1 + RIPARIAN_GAIN · gallery` in every climate, no field is laid on it and the
/// land use's clearing leaves its wood standing; `terrain.wesl` mirrors it (`GALLERY_REACH_M`),
/// thickens its canopy by the same gain and tints it the riparian green.
pub const GALLERY_REACH_M: [f32; 2] = [15.0, 35.0];
/// A wider river's strip reaches farther: both ends move out by this many metres per metre of
/// the river's half-width, up to [`GALLERY_HALF_WIDTH_CAP_M`] of it.
pub const GALLERY_REACH_PER_HALF_WIDTH: f32 = 1.0;
pub const GALLERY_HALF_WIDTH_CAP_M: f32 = 100.0;
/// A creek's strip narrows toward its head: under this half-width (m) both ends of the reach
/// ([`GALLERY_REACH_M`]) scale with the half-width's share of it, down to
/// [`GALLERY_HEAD_SHARE`] of themselves at a spring, so the green fringe tapers with the stream.
pub const GALLERY_FULL_HALF_WIDTH_M: f32 = 3.0;
pub const GALLERY_HEAD_SHARE: f32 = 0.25;
/// A gallery strip's trees stand as a riverside wood, however open the land beyond: on the
/// strip a tree cell keeps at least this many per hectare times the gallery
/// ([`gallery_of`](super::place::gallery_of)) and the ground rules without the riparian byte,
/// a broadleaf forest's density ([`MAPPED_TREE_PER_HA`](super::mix::MAPPED_TREE_PER_HA)).
/// `terrain.wesl` paints the same wood: its canopy cover is at least `GALLERY_COVER` times the
/// gallery.
pub const GALLERY_TREE_PER_HA: f32 = 250.0;
pub const GALLERY_COVER: f32 = 0.8;
/// Fields keep this far (m) beyond a gallery strip's outer edge ([`GALLERY_REACH_M`]`[1]`, as
/// the river widens and narrows it): a headland of the land's own uncut ground between the bank's
/// green and the nearest field, whose edge there is as sharp as a parcel's
/// ([`keeps_fields_off`](super::place::keeps_fields_off)). The paint used to fade a field out
/// across the strip by `1 − gallery`, so the bank's green bled into the crop over tens of metres
/// (the owner's Madagascar bug shot of 2026-12-17, a village's field beside a highland river).
pub const FIELD_BANK_BUFFER_M: f32 = 20.0;
/// Trees keep half their height plus two metres clear of a river's edge, but beside a creek at
/// most two metres plus this many times its half-width: alders and willows lean over a brook.
pub const CREEK_CLEARANCE_PER_HALF_WIDTH: f32 = 2.0;

/// Barrel cacti stand this high (m), whatever the cactus entry's range (ruling R9-2: drawn at
/// saguaro height they read as giant eggs); an entry whose range is lower keeps it.
pub const BARREL_CACTUS_HEIGHT_M: [f32; 2] = [0.3, 1.5];

/// In the Americas' hot deserts, palms grow only where the riparian byte reaches this (fan-palm
/// oases, ruling R9-2); elsewhere their trees are small broadleaf (palo verde, mesquite).
pub const OASIS_RIPARIAN: f32 = 0.3;
