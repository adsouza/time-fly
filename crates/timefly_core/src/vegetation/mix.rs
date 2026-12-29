//! What grows where and when (M4 design §5.2): per (era, biome, continent, age) and size class,
//! the kinds, their shares and heights and the density ([`plant_mix`]); and how much of that
//! density the ground at a point allows ([`ground_factor`]).
//!
//! # Densities
//!
//! Per hectare, before the ground rules ([`params`](super::params)):
//! - **Trees:** the brief's per-biome values (tropical rainforest 400 … cold desert 0.2, tundra
//!   and ice 0), × the era's vegetation share (`era_vegetation`: Barren 0, Early plants 0.25,
//!   First forests 0.8, Conifer age 0.9, later 1). The Early plants' only tree, *Prototaxites*,
//!   is thinned × 0.2 more: it stood scattered, never as a forest.
//! - **Shrubs:** per biome (maquis 500, rainforest understoreys 600–700, deserts 25–40), × the
//!   era's share.
//! - **Ground:** per biome, with grass in the Modern era (steppe 9,000, savanna 8,000, tundra
//!   8,000, desert 300), and a barer moss-only table before it, × the era's share. In the Barren
//!   era, microbial mats at 4,000 per hectare everywhere but the ice (Task 9 keeps only those
//!   on wet shores).
//! - **Boulders:** 40 at full roughness: placement reads the ecology field's roughness at the
//!   point and grows `40 × roughness²` ([`boulder_per_ha`]), so scree and outcrops (rough rock,
//!   steep slopes) get boulder fields and meadows few or none (Task 10).
//!
//! Deep eras' biomes are first mapped through `effective_biome` (no steppe or savanna before
//! grass), so the tables below need only the ten remaining biomes there.
//!
//! # The mix tables
//!
//! Heights in metres. Shares within a class sum to 1. Every kind obeys
//! [`kind_allowed`](super::kinds::kind_allowed) (tested over all inputs).
//!
//! - **Modern** (< 20 Ma):
//!   - *Tropical rainforest:* tall broadleaf (20–45 m), a fifth of the trees giants on buttress
//!     roots (28–50 m), with palms; ferns and shrubs below; a
//!     dark floor of moss and mushrooms, more than half of them the tropics' own (veiled
//!     stinkhorns, cup fungi, pinwheels).
//!   - *Monsoon savanna:* scattered broadleaf (acacia, baobab look, 4–14 m) and palms; shrubs,
//!     with candelabra spurges in Africa and Asia and cacti in the Americas; tall grass.
//!   - *Hot desert:* rare trees by water (acacia, date palms); sparse shrubs with cacti (the
//!     Americas, up to saguaro height) or succulents (Africa, Eurasia), shrubs alone in
//!     Australia; sparse grass.
//!   - *Cold desert:* junipers and riparian poplars; sagebrush (with small cacti in the
//!     Americas); bunch grass and soil-crust moss.
//!   - *Steppe:* a few broadleaf and conifers; low shrubs (prickly pear in the Americas, a few
//!     succulents in Africa and Asia); grass.
//!   - *Mediterranean:* oaks, olives and pines; maquis shrubs (cacti or succulents by
//!     continent); grass with some moss and mushrooms.
//!   - *Temperate broadleaf:* broadleaf with some conifers; shrubs and ferns; grass, moss and
//!     mushrooms.
//!   - *Temperate rainforest:* giant conifers (25–60 m) with broadleaf; ferns; a moss floor.
//!   - *Boreal:* 85% conifers with birch; low shrubs and ferns; a moss floor with mushrooms,
//!     fly agarics most of all where they are native.
//!   - Daisies, wild tulips, wild roses and bougainvillea take the place of some of the grass and
//!     shrubs of these ([`super::flowers`]).
//!   - *Tundra:* no trees; dwarf shrubs (≤ 0.6 m); moss and sedge tufts.
//!   - *Alpine:* krummholz conifers (2–10 m); low shrubs; short grass and moss (the ground
//!     rules thin them to bare rock at the snowline).
//! - **Flowering plants** (20–130 Ma): broadleaf and conifers share the forests (conifers
//!   still a quarter of the tropics); palms from 80 Ma in the tropics and, rarely, the warm
//!   temperate forests; ferns fill the open ground grass will later take; moss and mushrooms on
//!   forest floors, moss alone in deserts and the cold.
//! - **Conifer age** (130–300 Ma): conifers everywhere trees grow, with tree ferns, ginkgos and
//!   *Equisetites* horsetails (2–6 m) in the wet tropics, ginkgos in the temperate and boreal
//!   belts; cycads and ferns below (cycads alone in deserts); moss floors.
//! - **First forests** (300–385 Ma): the coal swamp in the wet tropics (giant clubmosses 20–40
//!   m, *Calamites* 5–15 m, tree ferns; ferns and seed ferns below); the same kinds, shorter,
//!   elsewhere (horsetails by desert water, seed ferns in dry ground). From 370 Ma, one Late
//!   Devonian table for every biome: tree ferns (standing in for *Archaeopteris* and the
//!   cladoxylopsids) with a few clubmosses, horsetails and *Prototaxites*.
//! - **Early plants** (385–470 Ma): no trees but *Prototaxites* (2–8 m, from 420 Ma); no
//!   shrubs; moss, stalked early plants (5–40 cm) and microbial mats.
//! - **Barren** (> 470 Ma): microbial mats and boulders only.

use crate::deep_time::YearsBp;
use crate::region::biome::{BiomeClass, VegetationEra, dryness, effective_biome, era_vegetation};
use crate::vegetation::continent::Continent;
use crate::vegetation::kinds::{PlantKind, SizeClass};
use crate::vegetation::params::{
    BOULDER_PER_HA, GROUND_SLOPE_FADE, GROUND_SNOW_FADE_M, MAX_ICE, MICROBIAL_MAT_PER_HA,
    PALM_MAX_MA, PROTOTAXITES_MAX_MA, PROTOTAXITES_MIN_MA, PROTOTAXITES_THINNING, RIPARIAN_GAIN,
    SHORE_BOULDERS, SHRUB_SLOPE_FADE, SHRUB_SNOW_FADE_M, TREE_SLOPE_FADE, TREELINE_FADE_M,
    ground_per_ha_before_grass, ground_per_ha_modern, shrub_per_ha, tree_per_ha,
};

/// One kind in a class's mix: its share of the class's plants and its height range (m; a
/// boulder's radius).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MixEntry {
    pub kind: PlantKind,
    pub share: f32,
    pub height_m: [f32; 2],
}

/// A size class's mix at a point: plants per hectare before the ground rules, and the kinds
/// with their shares (summing to 1; empty exactly when `per_ha` is 0).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ClassMix {
    pub per_ha: f32,
    pub entries: &'static [MixEntry],
}

impl ClassMix {
    /// Nothing grows.
    pub const NONE: ClassMix = ClassMix {
        per_ha: 0.0,
        entries: &[],
    };
}

impl ClassMix {
    /// `entries` at `per_ha`, or [`ClassMix::NONE`] when either is empty.
    fn of(per_ha: f32, entries: &'static [MixEntry]) -> ClassMix {
        if per_ha > 0.0 && !entries.is_empty() {
            ClassMix { per_ha, entries }
        } else {
            ClassMix::NONE
        }
    }
}

/// The mix of `class` in `era`, `biome`, on `continent`, at `age` (module docs). `era` is
/// `vegetation_era(age)`: the tables are the era's, and `age` gates the kinds whose range ends
/// inside an era (palms from 80 Ma, *Prototaxites* 370–420 Ma).
pub fn plant_mix(
    era: VegetationEra,
    biome: BiomeClass,
    continent: Continent,
    age: YearsBp,
    class: SizeClass,
) -> ClassMix {
    let biome = effective_biome(era, biome);
    let share = era_vegetation(era).0;
    let ma = age.myr();
    match class {
        SizeClass::Tree => {
            let thinning = if era == VegetationEra::EarlyPlants {
                PROTOTAXITES_THINNING
            } else {
                1.0
            };
            let entries = if american_desert(era, biome, continent) {
                tables::AMERICAN_DESERT_TREES
            } else {
                tables::trees(era, biome, continent, ma)
            };
            ClassMix::of(tree_per_ha(biome) * share * thinning, entries)
        }
        SizeClass::Shrub => ClassMix::of(
            shrub_per_ha(biome) * share,
            tables::shrubs(era, biome, continent),
        ),
        SizeClass::Ground => {
            let per_ha = match era {
                VegetationEra::Barren if biome == BiomeClass::IceCap => 0.0,
                VegetationEra::Barren => MICROBIAL_MAT_PER_HA,
                VegetationEra::Modern => ground_per_ha_modern(biome),
                _ => ground_per_ha_before_grass(biome) * share,
            };
            ClassMix::of(per_ha, tables::ground(era, biome))
        }
        // The ceiling: the roughness and the shore at the point decide ([`boulder_per_ha`],
        // [`shore_boulder_per_ha`]).
        SizeClass::Boulder => ClassMix::of(BOULDER_MOST_PER_HA, tables::BOULDERS),
    }
}

/// The tree mix of a mangrove forest (`vegetation::mangroves`): mangroves alone, at
/// [`MANGROVE_TREE_PER_HA`](super::params::MANGROVE_TREE_PER_HA). No shrub or ground plant
/// grows on its tidal mud.
pub const MANGROVES: ClassMix = ClassMix {
    per_ha: super::params::MANGROVE_TREE_PER_HA,
    entries: tables::MANGROVES,
};

/// Trees per hectare, before the ground rules, where the forest map shows a closed forest in a
/// biome whose climate grows fewer (`vegetation::forests`: a savanna's woodland, a steppe's
/// forest island, the forest-tundra): a temperate forest's density, scaled by the map's cover.
pub const MAPPED_TREE_PER_HA: f32 = 250.0;

/// The needleleaved kinds among the trees: the rest have broad leaves (palms, acacias and
/// eucalypts included).
pub fn needleleaved(kind: PlantKind) -> bool {
    matches!(kind, PlantKind::ConiferTree | PlantKind::Larch)
}

/// The tree a cell draws from `entries` with `pick` (uniform in 0..1), the forest map's
/// needleleaved share `needle` (`vegetation::forests`) choosing its leaf where known: a share
/// `needle` of the picks takes the needleleaved entries, the rest the broadleaved, each group
/// by its own entries' shares. A group the mix lacks takes a plain conifer or broadleaf tree
/// over the mix's height range (4–14 m in a mix of none, broadleaf where `needle` is unknown),
/// so the map's kind wins over the climate's table. With `needle` unknown, the plain shares.
pub fn pick_by_leaf(entries: &[MixEntry], pick: f32, needle: Option<f32>) -> MixEntry {
    // The entry `u` (0..1) falls on among those `keep` takes, by their shares.
    let by_share = |keep: &dyn Fn(&MixEntry) -> bool, u: f32| {
        let total: f32 = entries.iter().filter(|e| keep(e)).map(|e| e.share).sum();
        if total <= 0.0 {
            return None;
        }
        let mut acc = 0.0;
        let mut last = None;
        for e in entries.iter().filter(|e| keep(e)) {
            acc += e.share / total;
            last = Some(*e);
            if u < acc {
                return last;
            }
        }
        last
    };
    if needle.is_none()
        && let Some(entry) = by_share(&|_| true, pick)
    {
        return entry;
    }
    // A mix of none, with no kind known: a broadleaf tree.
    let needle = needle.unwrap_or(0.0).clamp(0.0, 1.0);
    let conifer = pick < needle;
    let u = if conifer {
        pick / needle
    } else {
        (pick - needle) / (1.0 - needle)
    };
    by_share(&|e| needleleaved(e.kind) == conifer, u).unwrap_or_else(|| {
        let lo = entries
            .iter()
            .map(|e| e.height_m[0])
            .fold(f32::INFINITY, f32::min);
        let hi = entries.iter().map(|e| e.height_m[1]).fold(0.0, f32::max);
        MixEntry {
            kind: if conifer {
                PlantKind::ConiferTree
            } else {
                PlantKind::BroadleafTree
            },
            share: 1.0,
            height_m: if entries.is_empty() {
                [4.0, 14.0]
            } else {
                [lo, hi]
            },
        }
    })
}

/// The most boulders a hectare holds: the roughest ground on a wholly rocky shore.
pub const BOULDER_MOST_PER_HA: f32 = BOULDER_PER_HA + SHORE_BOULDERS[0].0 + SHORE_BOULDERS[1].0;

/// The boulders (per hectare) the sea has left on a shore `rock` (0..1) of which is bare rock,
/// `h_m` above the sea.
pub fn shore_boulder_per_ha(rock: f32, h_m: f32) -> f32 {
    let whole: f32 = SHORE_BOULDERS
        .iter()
        .map(|&(per_ha, [full, none])| per_ha * ((none - h_m) / (none - full)).clamp(0.0, 1.0))
        .sum();
    whole * rock.clamp(0.0, 1.0)
}

/// The Boulder class's density (per hectare) on ground of `roughness` (the ecology field's
/// byte 2 over 255; clamped to 0..1): `40 × roughness²` (Task 10).
pub fn boulder_per_ha(roughness: f32) -> f32 {
    let r = if roughness.is_nan() {
        0.0
    } else {
        roughness.clamp(0.0, 1.0)
    };
    BOULDER_PER_HA * r * r
}

/// A Modern hot desert in the Americas (ruling R9-2): open-desert trees are small broadleaf,
/// palms grow only in oases ([`oasis_trees`]).
fn american_desert(era: VegetationEra, biome: BiomeClass, continent: Continent) -> bool {
    era == VegetationEra::Modern
        && effective_biome(era, biome) == BiomeClass::HotDesert
        && continent == Continent::Americas
}

/// The tree entries where the riparian byte reaches
/// [`OASIS_RIPARIAN`](super::params::OASIS_RIPARIAN), where they differ from [`plant_mix`]'s:
/// the Americas' hot-desert oases, fan palms among broadleaf trees (ruling R9-2). Same density.
pub fn oasis_trees(
    era: VegetationEra,
    biome: BiomeClass,
    continent: Continent,
) -> Option<&'static [MixEntry]> {
    american_desert(era, biome, continent).then_some(tables::AMERICAN_OASIS_TREES)
}

/// The height range a plant of `entry` drawing mesh `variant` takes: the entry's, but barrel
/// cacti ([`BARREL_CACTUS_VARIANT`](super::kinds::BARREL_CACTUS_VARIANT)) at most
/// [`BARREL_CACTUS_HEIGHT_M`](super::params::BARREL_CACTUS_HEIGHT_M) (ruling R9-2), and each
/// mushroom of a mixed kind its species' own size.
pub fn variant_height_m(entry: &MixEntry, variant: usize) -> [f32; 2] {
    use crate::vegetation::kinds::BARREL_CACTUS_VARIANT;
    use crate::vegetation::params::BARREL_CACTUS_HEIGHT_M;
    if entry.kind == PlantKind::Cactus && variant == BARREL_CACTUS_VARIANT {
        let [lo, hi] = entry.height_m;
        [
            lo.min(BARREL_CACTUS_HEIGHT_M[0]),
            hi.min(BARREL_CACTUS_HEIGHT_M[1]),
        ]
    } else {
        match (entry.kind, variant) {
            // Chanterelles, ink caps, puffballs.
            (PlantKind::WoodlandMushroom, 0) => [0.04, 0.09],
            (PlantKind::WoodlandMushroom, 1) => [0.1, 0.2],
            (PlantKind::WoodlandMushroom, _) => [0.05, 0.18],
            // Veiled stinkhorns, cup fungi, pinwheels.
            (PlantKind::TropicalMushroom, 0) => [0.13, 0.22],
            (PlantKind::TropicalMushroom, 1) => [0.04, 0.07],
            (PlantKind::TropicalMushroom, _) => [0.04, 0.08],
            _ => entry.height_m,
        }
    }
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of a class's density the ground at a point allows (it multiplies `per_ha`): `slope`
/// is rise over run, `ice` the ice cover (0..1), `height_m` the ground's height and
/// `snowline_m` the snowline's, `riparian` the ecology field's byte 0 (0..1).
///
/// - Nothing grows where `ice` > 0.3 (boulders included: they lie under the ice).
/// - Slopes shed trees over 0.5–0.8, shrubs over 0.7–1.0 and ground plants over 0.9–1.2;
///   boulders stay on any slope.
/// - Trees thin from 600 m below the snowline to none 300 m below it (the treeline); shrubs
///   from 300 m below to none at it, ground plants from 150 m below (bare rock above).
/// - In dry biomes (`dryness` > 0), trees and shrubs gain `× (1 + 2 · riparian)` near rivers
///   and lakes. `riparian` already carries the biome's dryness and the era's share.
pub fn ground_factor(
    class: SizeClass,
    slope: f32,
    ice: f32,
    height_m: f64,
    snowline_m: f64,
    riparian: f32,
    biome: BiomeClass,
) -> f32 {
    // A NaN ice grows nothing too.
    if ice.is_nan() || ice > MAX_ICE {
        return 0.0;
    }
    let slope_fade = |[start, end]: [f32; 2]| {
        1.0 - smoothstep(f64::from(start), f64::from(end), f64::from(slope))
    };
    let below_snowline = snowline_m - height_m;
    let [tree_full, tree_none] = TREELINE_FADE_M;
    let ground = match class {
        SizeClass::Tree => {
            slope_fade(TREE_SLOPE_FADE) * smoothstep(tree_none, tree_full, below_snowline)
        }
        SizeClass::Shrub => {
            slope_fade(SHRUB_SLOPE_FADE) * smoothstep(0.0, SHRUB_SNOW_FADE_M, below_snowline)
        }
        SizeClass::Ground => {
            slope_fade(GROUND_SLOPE_FADE) * smoothstep(0.0, GROUND_SNOW_FADE_M, below_snowline)
        }
        SizeClass::Boulder => 1.0,
    };
    let riparian_gain =
        if matches!(class, SizeClass::Tree | SizeClass::Shrub) && dryness(biome) > 0.0 {
            1.0 + RIPARIAN_GAIN * riparian.clamp(0.0, 1.0)
        } else {
            1.0
        };
    ground as f32 * riparian_gain
}

/// The biome whose leaf colour a gallery's own trees ([`gallery_trees`]) wear: the riparian
/// green `terrain.wesl` paints the strip's canopy toward (TemperateBroadleaf's canopy).
pub const GALLERY_BIOME: BiomeClass = BiomeClass::TemperateBroadleaf;

/// The trees of a river's gallery strip where they differ from the land's (river heads, the
/// bank trees that matched the scrub): in the Modern era's open biomes (savanna, steppe,
/// Mediterranean, the deserts), a riverside wood of taller broadleaf trees, with raffia and
/// oil palms along tropical streams and date palms in desert ones. Closed forests and the cold
/// biomes keep their own trees.
pub fn gallery_trees(era: VegetationEra, biome: BiomeClass) -> Option<&'static [MixEntry]> {
    use BiomeClass::*;
    if era != VegetationEra::Modern {
        return None;
    }
    match effective_biome(era, biome) {
        MonsoonSavanna => Some(tables::TROPICAL_GALLERY_TREES),
        HotDesert => Some(tables::DESERT_GALLERY_TREES),
        Mediterranean | Steppe | ColdDesert => Some(tables::GALLERY_TREES),
        _ => None,
    }
}

/// The mix tables (module docs). Deep eras see only `effective_biome`s: their steppe and
/// savanna arms share the Mediterranean's and temperate broadleaf's tables.
mod tables {
    use super::{MixEntry, PALM_MAX_MA, PROTOTAXITES_MAX_MA, PROTOTAXITES_MIN_MA};
    use crate::region::biome::{BiomeClass, VegetationEra};
    use crate::vegetation::continent::Continent;
    use crate::vegetation::kinds::PlantKind::{self, *};

    const fn e(kind: PlantKind, share: f32, lo: f32, hi: f32) -> MixEntry {
        MixEntry {
            kind,
            share,
            height_m: [lo, hi],
        }
    }

    pub(super) const BOULDERS: &[MixEntry] = &[e(Boulder, 1.0, 0.3, 2.5)];

    /// A mangrove forest (`super::MANGROVES`): low grey mangroves on an arid coast like the
    /// Indus's grow 3–6 m, the Sundarbans' and the Niger's 10–20 m.
    pub(super) const MANGROVES: &[MixEntry] = &[e(Mangrove, 1.0, 3.5, 12.0)];

    /// The Americas' open hot desert (ruling R9-2): palo verde and mesquite, as small
    /// broadleaf trees.
    pub(super) const AMERICAN_DESERT_TREES: &[MixEntry] = &[e(BroadleafTree, 1.0, 2.0, 6.0)];
    /// Its oases: fan palms among the broadleaf trees.
    pub(super) const AMERICAN_OASIS_TREES: &[MixEntry] =
        &[e(Palm, 0.6, 6.0, 15.0), e(BroadleafTree, 0.4, 3.0, 8.0)];

    /// A gallery strip's wood (`super::gallery_trees`): poplars, willows, ashes and planes.
    pub(super) const GALLERY_TREES: &[MixEntry] = &[e(BroadleafTree, 1.0, 8.0, 22.0)];
    /// Along a tropical stream: evergreen broadleaf trees taller than the savanna's, and palms.
    pub(super) const TROPICAL_GALLERY_TREES: &[MixEntry] =
        &[e(BroadleafTree, 0.75, 12.0, 28.0), e(Palm, 0.25, 8.0, 18.0)];
    /// Along a desert stream: date palms among tamarisks and acacias.
    pub(super) const DESERT_GALLERY_TREES: &[MixEntry] =
        &[e(Palm, 0.6, 6.0, 18.0), e(BroadleafTree, 0.4, 4.0, 10.0)];

    // Shared ground covers before grass.
    const MOSS_WET: &[MixEntry] = &[e(Moss, 1.0, 0.02, 0.12)];
    const MOSS_DRY: &[MixEntry] = &[e(Moss, 1.0, 0.01, 0.05)];
    const MOSS_COLD: &[MixEntry] = &[e(Moss, 1.0, 0.02, 0.08)];
    const FOREST_FLOOR: &[MixEntry] = &[e(Moss, 0.7, 0.02, 0.12), e(Mushroom, 0.3, 0.03, 0.15)];
    const DWARF_SHRUBS: &[MixEntry] = &[e(Shrub, 1.0, 0.1, 0.6)];
    const ALPINE_SHRUBS: &[MixEntry] = &[e(Shrub, 1.0, 0.1, 0.8)];
    const KRUMMHOLZ: &[MixEntry] = &[e(ConiferTree, 1.0, 2.0, 10.0)];
    const RAINFOREST_UNDERSTOREY: &[MixEntry] = &[e(Fern, 0.6, 0.5, 2.0), e(Shrub, 0.4, 1.0, 4.0)];

    /// Tree shares subdivide the existing density by region and era.
    pub(super) fn trees(
        era: VegetationEra,
        biome: BiomeClass,
        continent: Continent,
        ma: f64,
    ) -> &'static [MixEntry] {
        use BiomeClass::*;
        let prototaxites = (PROTOTAXITES_MIN_MA..=PROTOTAXITES_MAX_MA).contains(&ma);
        match era {
            VegetationEra::Barren => &[],
            VegetationEra::EarlyPlants if prototaxites => {
                const { &[e(Prototaxites, 1.0, 2.0, 8.0)] }
            }
            VegetationEra::EarlyPlants => &[],
            VegetationEra::FirstForests if prototaxites => match biome {
                Tundra | IceCap => &[],
                _ => {
                    const {
                        &[
                            e(TreeFern, 0.55, 3.0, 10.0),
                            e(GiantClubmoss, 0.15, 8.0, 20.0),
                            e(GiantHorsetail, 0.15, 3.0, 8.0),
                            e(Prototaxites, 0.15, 2.0, 8.0),
                        ]
                    }
                }
            },
            VegetationEra::FirstForests => match biome {
                TropicalRainforest => {
                    const {
                        &[
                            e(GiantClubmoss, 0.55, 20.0, 40.0),
                            e(GiantHorsetail, 0.25, 5.0, 15.0),
                            e(TreeFern, 0.2, 3.0, 10.0),
                        ]
                    }
                }
                TemperateRainforest => {
                    const {
                        &[
                            e(GiantClubmoss, 0.4, 15.0, 35.0),
                            e(TreeFern, 0.3, 3.0, 10.0),
                            e(GiantHorsetail, 0.3, 5.0, 12.0),
                        ]
                    }
                }
                TemperateBroadleaf | MonsoonSavanna => {
                    const {
                        &[
                            e(TreeFern, 0.4, 3.0, 8.0),
                            e(GiantClubmoss, 0.3, 10.0, 30.0),
                            e(GiantHorsetail, 0.3, 4.0, 10.0),
                        ]
                    }
                }
                Boreal => {
                    const {
                        &[
                            e(GiantHorsetail, 0.5, 4.0, 10.0),
                            e(TreeFern, 0.3, 3.0, 6.0),
                            e(GiantClubmoss, 0.2, 8.0, 20.0),
                        ]
                    }
                }
                Mediterranean | Steppe => {
                    const {
                        &[
                            e(TreeFern, 0.5, 2.0, 6.0),
                            e(GiantHorsetail, 0.3, 3.0, 8.0),
                            e(GiantClubmoss, 0.2, 8.0, 20.0),
                        ]
                    }
                }
                HotDesert => const { &[e(GiantHorsetail, 1.0, 3.0, 8.0)] },
                ColdDesert => const { &[e(GiantHorsetail, 1.0, 2.0, 6.0)] },
                Alpine => const { &[e(TreeFern, 1.0, 2.0, 5.0)] },
                Tundra | IceCap => &[],
            },
            VegetationEra::ConiferAge => match biome {
                TropicalRainforest => {
                    const {
                        &[
                            e(ConiferTree, 0.5, 20.0, 45.0),
                            e(TreeFern, 0.25, 3.0, 10.0),
                            e(GiantHorsetail, 0.15, 2.0, 6.0),
                            e(Ginkgo, 0.1, 10.0, 25.0),
                        ]
                    }
                }
                TemperateBroadleaf | MonsoonSavanna => {
                    const {
                        &[
                            e(ConiferTree, 0.6, 15.0, 35.0),
                            e(Ginkgo, 0.25, 10.0, 25.0),
                            e(TreeFern, 0.15, 3.0, 8.0),
                        ]
                    }
                }
                TemperateRainforest => {
                    const {
                        &[
                            e(ConiferTree, 0.65, 25.0, 50.0),
                            e(TreeFern, 0.25, 3.0, 10.0),
                            e(GiantHorsetail, 0.1, 2.0, 6.0),
                        ]
                    }
                }
                Mediterranean | Steppe => {
                    const { &[e(ConiferTree, 0.8, 8.0, 25.0), e(Ginkgo, 0.2, 8.0, 20.0)] }
                }
                Boreal => const { &[e(ConiferTree, 0.85, 8.0, 24.0), e(Ginkgo, 0.15, 8.0, 20.0)] },
                HotDesert => const { &[e(ConiferTree, 1.0, 3.0, 10.0)] },
                ColdDesert => const { &[e(ConiferTree, 1.0, 2.0, 6.0)] },
                Alpine => KRUMMHOLZ,
                Tundra | IceCap => &[],
            },
            VegetationEra::FloweringPlants => {
                let palms = ma < PALM_MAX_MA;
                match biome {
                    TropicalRainforest if palms => {
                        const {
                            &[
                                e(BroadleafTree, 0.7, 15.0, 40.0),
                                e(Palm, 0.15, 8.0, 22.0),
                                e(ConiferTree, 0.15, 15.0, 35.0),
                            ]
                        }
                    }
                    TropicalRainforest => {
                        const {
                            &[
                                e(BroadleafTree, 0.75, 15.0, 40.0),
                                e(ConiferTree, 0.25, 15.0, 35.0),
                            ]
                        }
                    }
                    TemperateBroadleaf | MonsoonSavanna if palms => {
                        const {
                            &[
                                e(BroadleafTree, 0.65, 12.0, 30.0),
                                e(ConiferTree, 0.3, 12.0, 30.0),
                                e(Palm, 0.05, 6.0, 15.0),
                            ]
                        }
                    }
                    TemperateBroadleaf | MonsoonSavanna => {
                        const {
                            &[
                                e(BroadleafTree, 0.7, 12.0, 30.0),
                                e(ConiferTree, 0.3, 12.0, 30.0),
                            ]
                        }
                    }
                    TemperateRainforest => {
                        const {
                            &[
                                e(ConiferTree, 0.7, 25.0, 50.0),
                                e(BroadleafTree, 0.3, 10.0, 30.0),
                            ]
                        }
                    }
                    Mediterranean | Steppe => {
                        const {
                            &[
                                e(ConiferTree, 0.5, 6.0, 18.0),
                                e(BroadleafTree, 0.5, 5.0, 14.0),
                            ]
                        }
                    }
                    Boreal => {
                        const {
                            &[
                                e(ConiferTree, 0.85, 8.0, 24.0),
                                e(BroadleafTree, 0.15, 6.0, 18.0),
                            ]
                        }
                    }
                    HotDesert => {
                        const {
                            &[
                                e(ConiferTree, 0.5, 3.0, 8.0),
                                e(BroadleafTree, 0.5, 3.0, 8.0),
                            ]
                        }
                    }
                    ColdDesert => const { &[e(ConiferTree, 1.0, 2.0, 6.0)] },
                    Alpine => KRUMMHOLZ,
                    Tundra | IceCap => &[],
                }
            }
            VegetationEra::Modern => match biome {
                TropicalRainforest => {
                    const {
                        &[
                            e(BroadleafTree, 0.38, 20., 45.),
                            // 12 to 35 trees in a hundred stand on buttresses in tropical
                            // forests (Chapman et al. 1998, Milliken 1998), the big ones above
                            // all.
                            e(ButtressTree, 0.2, 28., 50.),
                            e(VineTree, 0.22, 20., 45.),
                            e(Palm, 0.2, 8., 25.),
                        ]
                    }
                }
                MonsoonSavanna if continent == Continent::Africa => {
                    const {
                        &[
                            e(Acacia, 0.55, 4., 10.),
                            e(Baobab, 0.07, 9., 18.),
                            e(BroadleafTree, 0.23, 4., 14.),
                            e(Palm, 0.15, 6., 15.),
                        ]
                    }
                }
                Steppe if continent == Continent::Africa => {
                    const {
                        &[
                            e(Acacia, 0.5, 4., 9.),
                            e(BroadleafTree, 0.2, 4., 12.),
                            e(ConiferTree, 0.3, 4., 10.),
                        ]
                    }
                }
                MonsoonSavanna if continent == Continent::Australia => {
                    const {
                        &[
                            e(Eucalyptus, 0.65, 6., 16.),
                            e(BroadleafTree, 0.2, 4., 14.),
                            e(Palm, 0.15, 6., 15.),
                        ]
                    }
                }
                Steppe | Mediterranean if continent == Continent::Australia => {
                    const {
                        &[
                            e(Eucalyptus, 0.55, 5., 14.),
                            e(BroadleafTree, 0.25, 4., 12.),
                            e(ConiferTree, 0.2, 5., 14.),
                        ]
                    }
                }
                TemperateBroadleaf if continent == Continent::Australia => {
                    const {
                        &[
                            e(Eucalyptus, 0.65, 14., 35.),
                            e(BroadleafTree, 0.2, 12., 30.),
                            e(ConiferTree, 0.15, 12., 30.),
                        ]
                    }
                }
                // The mountain ash and alpine ash forests of Victoria, Tasmania and the high
                // country of New South Wales, over myrtle beech and other broadleaves.
                TemperateRainforest if continent == Continent::Australia => {
                    const {
                        &[
                            e(Eucalyptus, 0.75, 30., 60.),
                            e(BroadleafTree, 0.25, 10., 30.),
                        ]
                    }
                }
                MonsoonSavanna => {
                    const { &[e(BroadleafTree, 0.85, 4.0, 14.0), e(Palm, 0.15, 6.0, 15.0)] }
                }
                HotDesert => const { &[e(BroadleafTree, 0.6, 3.0, 8.0), e(Palm, 0.4, 6.0, 15.0)] },
                ColdDesert => {
                    const {
                        &[
                            e(ConiferTree, 0.6, 2.0, 6.0),
                            e(BroadleafTree, 0.4, 4.0, 10.0),
                        ]
                    }
                }
                Steppe => {
                    const {
                        &[
                            e(BroadleafTree, 0.7, 4.0, 12.0),
                            e(ConiferTree, 0.3, 4.0, 10.0),
                        ]
                    }
                }
                Mediterranean => {
                    const {
                        &[
                            e(BroadleafTree, 0.6, 5.0, 14.0),
                            e(ConiferTree, 0.4, 6.0, 18.0),
                        ]
                    }
                }
                TemperateBroadleaf => {
                    const {
                        &[
                            e(BroadleafTree, 0.85, 12.0, 30.0),
                            e(ConiferTree, 0.15, 12.0, 30.0),
                        ]
                    }
                }
                TemperateRainforest => {
                    const {
                        &[
                            e(ConiferTree, 0.75, 25.0, 60.0),
                            e(BroadleafTree, 0.25, 10.0, 30.0),
                        ]
                    }
                }
                Boreal => {
                    const {
                        &[
                            e(ConiferTree, 0.85, 8.0, 24.0),
                            e(BroadleafTree, 0.15, 6.0, 18.0),
                        ]
                    }
                }
                Alpine => KRUMMHOLZ,
                Tundra | IceCap => &[],
            },
        }
    }

    /// The shrub table of a biome in an era, on a continent.
    pub(super) fn shrubs(
        era: VegetationEra,
        biome: BiomeClass,
        continent: Continent,
    ) -> &'static [MixEntry] {
        use BiomeClass::*;
        let americas = continent == Continent::Americas;
        let old_world = matches!(continent, Continent::Africa | Continent::Eurasia);
        match era {
            VegetationEra::Barren | VegetationEra::EarlyPlants => &[],
            VegetationEra::FirstForests => match biome {
                TropicalRainforest | TemperateRainforest => {
                    const { &[e(Fern, 0.6, 0.3, 1.5), e(SeedFern, 0.4, 1.0, 4.0)] }
                }
                TemperateBroadleaf | MonsoonSavanna => {
                    const { &[e(SeedFern, 0.5, 1.0, 4.0), e(Fern, 0.5, 0.3, 1.2)] }
                }
                Boreal => const { &[e(Fern, 0.7, 0.3, 1.0), e(SeedFern, 0.3, 1.0, 3.0)] },
                Mediterranean | Steppe => {
                    const { &[e(SeedFern, 0.7, 1.0, 3.0), e(Fern, 0.3, 0.3, 1.0)] }
                }
                HotDesert => const { &[e(SeedFern, 1.0, 0.5, 2.0)] },
                ColdDesert => const { &[e(SeedFern, 0.5, 0.5, 1.5), e(Fern, 0.5, 0.2, 0.6)] },
                Tundra => const { &[e(Fern, 1.0, 0.1, 0.4)] },
                Alpine => const { &[e(Fern, 1.0, 0.1, 0.5)] },
                IceCap => &[],
            },
            VegetationEra::ConiferAge => match biome {
                TropicalRainforest => const { &[e(Fern, 0.6, 0.5, 2.0), e(Cycad, 0.4, 0.5, 3.0)] },
                TemperateBroadleaf | MonsoonSavanna => {
                    const { &[e(Fern, 0.6, 0.3, 1.2), e(Cycad, 0.4, 0.5, 2.5)] }
                }
                TemperateRainforest => const { &[e(Fern, 0.9, 0.4, 1.8), e(Cycad, 0.1, 0.5, 2.5)] },
                Mediterranean | Steppe => {
                    const { &[e(Cycad, 0.6, 0.5, 2.5), e(Fern, 0.4, 0.3, 1.0)] }
                }
                Boreal => const { &[e(Fern, 1.0, 0.3, 1.0)] },
                HotDesert => const { &[e(Cycad, 1.0, 0.5, 2.0)] },
                ColdDesert => const { &[e(Fern, 1.0, 0.2, 0.6)] },
                Tundra => const { &[e(Fern, 1.0, 0.1, 0.4)] },
                Alpine => const { &[e(Fern, 1.0, 0.1, 0.5)] },
                IceCap => &[],
            },
            VegetationEra::FloweringPlants => match biome {
                TropicalRainforest => RAINFOREST_UNDERSTOREY,
                TemperateBroadleaf | MonsoonSavanna => {
                    const { &[e(Fern, 0.5, 0.3, 1.2), e(Shrub, 0.5, 0.5, 3.0)] }
                }
                TemperateRainforest => const { &[e(Fern, 0.8, 0.4, 1.8), e(Shrub, 0.2, 0.5, 3.0)] },
                // Ferns fill the open ground that grass later takes.
                Mediterranean | Steppe => {
                    const { &[e(Shrub, 0.7, 0.5, 3.0), e(Fern, 0.3, 0.3, 1.0)] }
                }
                Boreal => const { &[e(Shrub, 0.6, 0.2, 1.5), e(Fern, 0.4, 0.3, 1.0)] },
                HotDesert => const { &[e(Shrub, 1.0, 0.3, 1.5)] },
                ColdDesert => const { &[e(Shrub, 1.0, 0.3, 1.2)] },
                Tundra => DWARF_SHRUBS,
                Alpine => ALPINE_SHRUBS,
                IceCap => &[],
            },
            VegetationEra::Modern => match biome {
                TropicalRainforest => RAINFOREST_UNDERSTOREY,
                MonsoonSavanna if americas => {
                    const { &[e(Shrub, 0.9, 0.5, 2.5), e(Cactus, 0.1, 0.5, 5.0)] }
                }
                MonsoonSavanna if old_world => {
                    const { &[e(Shrub, 0.85, 0.5, 2.5), e(Succulent, 0.15, 0.5, 4.0)] }
                }
                MonsoonSavanna => const { &[e(Shrub, 1.0, 0.5, 2.5)] },
                HotDesert if americas => {
                    const { &[e(Shrub, 0.5, 0.3, 1.5), e(Cactus, 0.5, 0.5, 8.0)] }
                }
                HotDesert if old_world => {
                    const { &[e(Shrub, 0.6, 0.3, 1.5), e(Succulent, 0.4, 0.3, 2.0)] }
                }
                HotDesert => const { &[e(Shrub, 1.0, 0.3, 1.5)] },
                ColdDesert if americas => {
                    const { &[e(Shrub, 0.9, 0.3, 1.2), e(Cactus, 0.1, 0.2, 0.8)] }
                }
                ColdDesert => const { &[e(Shrub, 1.0, 0.3, 1.2)] },
                Steppe if americas => {
                    const { &[e(Shrub, 0.9, 0.3, 1.5), e(Cactus, 0.1, 0.2, 0.8)] }
                }
                Steppe if old_world => {
                    const { &[e(Shrub, 0.95, 0.3, 1.5), e(Succulent, 0.05, 0.2, 1.0)] }
                }
                Steppe => const { &[e(Shrub, 1.0, 0.3, 1.5)] },
                Mediterranean if americas => {
                    const { &[e(Shrub, 0.9, 0.5, 3.0), e(Cactus, 0.1, 0.3, 2.0)] }
                }
                Mediterranean if old_world => {
                    const { &[e(Shrub, 0.9, 0.5, 3.0), e(Succulent, 0.1, 0.3, 1.5)] }
                }
                Mediterranean => const { &[e(Shrub, 1.0, 0.5, 3.0)] },
                TemperateBroadleaf => const { &[e(Shrub, 0.6, 0.5, 3.0), e(Fern, 0.4, 0.3, 1.2)] },
                TemperateRainforest => const { &[e(Fern, 0.7, 0.4, 1.8), e(Shrub, 0.3, 0.5, 3.0)] },
                Boreal => const { &[e(Shrub, 0.8, 0.2, 1.5), e(Fern, 0.2, 0.3, 1.0)] },
                Tundra => DWARF_SHRUBS,
                Alpine => ALPINE_SHRUBS,
                IceCap => &[],
            },
        }
    }

    /// The ground-plant table of a biome in an era.
    pub(super) fn ground(era: VegetationEra, biome: BiomeClass) -> &'static [MixEntry] {
        use BiomeClass::*;
        match era {
            VegetationEra::Barren => const { &[e(MicrobialMat, 1.0, 0.01, 0.04)] },
            VegetationEra::EarlyPlants => {
                const {
                    &[
                        e(Moss, 0.5, 0.02, 0.08),
                        e(EarlyStalk, 0.4, 0.05, 0.4),
                        e(MicrobialMat, 0.1, 0.01, 0.04),
                    ]
                }
            }
            VegetationEra::FirstForests | VegetationEra::ConiferAge => match biome {
                HotDesert | ColdDesert | Mediterranean | Steppe => MOSS_DRY,
                Tundra | Alpine => MOSS_COLD,
                IceCap => &[],
                _ => MOSS_WET,
            },
            VegetationEra::FloweringPlants => match biome {
                HotDesert | ColdDesert => MOSS_DRY,
                Tundra | Alpine => MOSS_COLD,
                IceCap => &[],
                _ => FOREST_FLOOR,
            },
            VegetationEra::Modern => match biome {
                TropicalRainforest => {
                    const {
                        &[
                            e(Moss, 0.7, 0.02, 0.1),
                            e(Mushroom, 0.12, 0.03, 0.15),
                            e(TropicalMushroom, 0.18, 0.04, 0.22),
                        ]
                    }
                }
                MonsoonSavanna => const { &[e(GrassTuft, 1.0, 0.3, 1.5)] },
                HotDesert => const { &[e(GrassTuft, 1.0, 0.1, 0.5)] },
                ColdDesert => const { &[e(GrassTuft, 0.8, 0.1, 0.4), e(Moss, 0.2, 0.01, 0.05)] },
                Steppe => const { &[e(GrassTuft, 1.0, 0.15, 0.8)] },
                Mediterranean => {
                    const {
                        &[
                            e(GrassTuft, 0.8, 0.1, 0.6),
                            e(Moss, 0.1, 0.02, 0.08),
                            e(Mushroom, 0.06, 0.03, 0.12),
                            e(WoodlandMushroom, 0.04, 0.04, 0.2),
                        ]
                    }
                }
                TemperateBroadleaf => {
                    const {
                        &[
                            e(GrassTuft, 0.4, 0.1, 0.5),
                            e(Moss, 0.4, 0.02, 0.1),
                            e(Mushroom, 0.08, 0.03, 0.15),
                            e(WoodlandMushroom, 0.06, 0.04, 0.2),
                            e(FlyAgaric, 0.06, 0.08, 0.22),
                        ]
                    }
                }
                TemperateRainforest => {
                    const {
                        &[
                            e(Moss, 0.8, 0.02, 0.15),
                            e(Mushroom, 0.08, 0.03, 0.15),
                            e(WoodlandMushroom, 0.06, 0.04, 0.2),
                            e(FlyAgaric, 0.06, 0.08, 0.22),
                        ]
                    }
                }
                Boreal => {
                    const {
                        &[
                            e(Moss, 0.7, 0.02, 0.12),
                            e(GrassTuft, 0.1, 0.1, 0.4),
                            e(Mushroom, 0.05, 0.03, 0.15),
                            e(WoodlandMushroom, 0.03, 0.04, 0.2),
                            e(FlyAgaric, 0.12, 0.08, 0.22),
                        ]
                    }
                }
                Tundra => const { &[e(Moss, 0.65, 0.02, 0.08), e(GrassTuft, 0.35, 0.05, 0.3)] },
                Alpine => const { &[e(GrassTuft, 0.7, 0.05, 0.3), e(Moss, 0.3, 0.02, 0.06)] },
                IceCap => &[],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every era's ground cover in every biome is a whole mix of low plants, and only the ice
    /// cap goes bare once plants have land.
    #[test]
    fn every_ground_mix_shares_out_to_one() {
        for era in VegetationEra::ALL {
            for biome in BiomeClass::ALL {
                let mix = tables::ground(era, biome);
                let bare = biome == BiomeClass::IceCap && era.has_forests();
                assert_eq!(mix.is_empty(), bare, "{era:?} {biome:?}");
                if bare {
                    continue;
                }
                let total: f32 = mix.iter().map(|m| m.share).sum();
                assert!(
                    (total - 1.0).abs() < 1e-4,
                    "{era:?} {biome:?} sums to {total}"
                );
                for m in mix {
                    assert!(
                        0.0 < m.height_m[0] && m.height_m[0] < m.height_m[1],
                        "{m:?}"
                    );
                    assert!(
                        m.height_m[1] <= 1.5,
                        "{era:?} {biome:?} {m:?} is not ground cover"
                    );
                }
            }
        }
    }

    /// A mixed kind's mushrooms each keep their species' size, inside the mix's range.
    #[test]
    fn mushrooms_grow_to_their_own_size() {
        let mix = |biome| tables::ground(VegetationEra::Modern, biome);
        for (biome, kind) in [
            (BiomeClass::TemperateBroadleaf, PlantKind::WoodlandMushroom),
            (BiomeClass::TropicalRainforest, PlantKind::TropicalMushroom),
            (BiomeClass::Boreal, PlantKind::FlyAgaric),
        ] {
            let entry = mix(biome).iter().find(|e| e.kind == kind).unwrap();
            for v in 0..3 {
                let [lo, hi] = variant_height_m(entry, v);
                assert!(lo < hi && lo >= entry.height_m[0] && hi <= entry.height_m[1]);
            }
        }
    }

    /// The map's needleleaved share picks the leaf, each group by its shares; a group the mix
    /// lacks takes a plain tree over the mix's heights; no share known keeps the plain shares.
    #[test]
    fn the_map_picks_the_leaf() {
        let mix = tables::trees(
            VegetationEra::Modern,
            BiomeClass::TemperateBroadleaf,
            Continent::Eurasia,
            0.0,
        );
        let kind = |pick: f32, needle| pick_by_leaf(mix, pick, needle).kind;
        assert_eq!(kind(0.1, None), PlantKind::BroadleafTree);
        assert_eq!(kind(0.9, None), PlantKind::ConiferTree);
        assert_eq!(kind(0.1, Some(1.0)), PlantKind::ConiferTree);
        assert_eq!(kind(0.99, Some(1.0)), PlantKind::ConiferTree);
        assert_eq!(kind(0.9, Some(0.0)), PlantKind::BroadleafTree);
        assert_eq!(kind(0.29, Some(0.3)), PlantKind::ConiferTree);
        assert_eq!(kind(0.31, Some(0.3)), PlantKind::BroadleafTree);
        // The pick shares out evenly: a 30% needleleaved forest draws 30% conifers.
        let n = 10_000;
        let conifers = (0..n)
            .filter(|k| kind((*k as f32 + 0.5) / n as f32, Some(0.3)) == PlantKind::ConiferTree)
            .count();
        assert_eq!(conifers, 3_000);
        // A rainforest has no conifer: the map's conifers stand over its heights.
        let rain = tables::trees(
            VegetationEra::Modern,
            BiomeClass::TropicalRainforest,
            Continent::Americas,
            0.0,
        );
        let pine = pick_by_leaf(rain, 0.5, Some(1.0));
        assert_eq!(
            (pine.kind, pine.height_m),
            (PlantKind::ConiferTree, [8.0, 50.0])
        );
        // A mix of none: a plain tree by the map's leaf, broadleaf when unknown.
        assert_eq!(
            pick_by_leaf(&[], 0.5, Some(1.0)).kind,
            PlantKind::ConiferTree
        );
        assert_eq!(pick_by_leaf(&[], 0.5, None).kind, PlantKind::BroadleafTree);
        assert_eq!(pick_by_leaf(&[], 0.5, None).height_m, [4.0, 14.0]);
    }
    use crate::region::biome::vegetation_era;

    fn at_ma(ma: f64) -> (VegetationEra, YearsBp) {
        let age = YearsBp::from_myr(ma);
        (vegetation_era(age), age)
    }

    fn mix(ma: f64, biome: BiomeClass, continent: Continent, class: SizeClass) -> ClassMix {
        let (era, age) = at_ma(ma);
        plant_mix(era, biome, continent, age, class)
    }

    fn share_of(m: &ClassMix, kind: PlantKind) -> f32 {
        m.entries
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.share)
            .sum()
    }

    #[test]
    fn the_coal_swamp_has_clubmosses_and_horsetails() {
        for ma in [300.0, 310.0, 340.0, 369.0, 375.0, 384.9] {
            let trees = mix(
                ma,
                BiomeClass::TropicalRainforest,
                Continent::Unknown,
                SizeClass::Tree,
            );
            assert!(
                share_of(&trees, PlantKind::GiantClubmoss) > 0.0,
                "{ma} Ma: {trees:?}"
            );
            assert!(
                share_of(&trees, PlantKind::GiantHorsetail) > 0.0,
                "{ma} Ma: {trees:?}"
            );
            // Coal-swamp density: the rainforest's 400 per hectare × the era's 0.8.
            assert_eq!(trees.per_ha, 320.0);
            let shrubs = mix(
                ma,
                BiomeClass::TropicalRainforest,
                Continent::Unknown,
                SizeClass::Shrub,
            );
            assert!(share_of(&shrubs, PlantKind::Fern) > 0.0);
            assert!(share_of(&shrubs, PlantKind::SeedFern) > 0.0);
        }
    }

    /// Ruling R9-2's tables: the Americas' open hot desert grows small broadleaf trees, its
    /// oases fan palms with them; no other place has oasis trees; barrel cacti stand low.
    #[test]
    fn american_deserts_have_oases() {
        use crate::vegetation::kinds::{BARREL_CACTUS_VARIANT, kind_allowed};
        let open = mix(
            0.0,
            BiomeClass::HotDesert,
            Continent::Americas,
            SizeClass::Tree,
        );
        assert_eq!(share_of(&open, PlantKind::Palm), 0.0);
        assert!(open.entries.iter().all(|e| e.height_m[1] <= 6.0));
        let (era, age) = at_ma(0.0);
        let oasis = oasis_trees(era, BiomeClass::HotDesert, Continent::Americas).unwrap();
        let total: f32 = oasis.iter().map(|e| e.share).sum();
        assert!((total - 1.0).abs() < 1e-6);
        for e in oasis {
            assert!(kind_allowed(e.kind, era, Continent::Americas, age), "{e:?}");
        }
        assert!(oasis.iter().any(|e| e.kind == PlantKind::Palm));
        for c in Continent::ALL {
            for b in BiomeClass::ALL {
                for ma in [0.0, 50.0, 200.0] {
                    let (era, _) = at_ma(ma);
                    let american = c == Continent::Americas
                        && b == BiomeClass::HotDesert
                        && era == VegetationEra::Modern;
                    assert_eq!(
                        oasis_trees(era, b, c).is_some(),
                        american,
                        "{c:?} {b:?} {ma}"
                    );
                }
            }
        }
        // The Sahara keeps its date palms.
        let sahara = mix(
            0.0,
            BiomeClass::HotDesert,
            Continent::Africa,
            SizeClass::Tree,
        );
        assert!(share_of(&sahara, PlantKind::Palm) > 0.0);
        // Barrels: 0.3-1.5 m from a saguaro-high entry, a lower entry kept.
        let tall = MixEntry {
            kind: PlantKind::Cactus,
            share: 1.0,
            height_m: [0.5, 8.0],
        };
        assert_eq!(variant_height_m(&tall, BARREL_CACTUS_VARIANT), [0.3, 1.5]);
        assert_eq!(variant_height_m(&tall, 0), [0.5, 8.0]);
        let small = MixEntry {
            height_m: [0.2, 0.8],
            ..tall
        };
        assert_eq!(variant_height_m(&small, BARREL_CACTUS_VARIANT), [0.2, 0.8]);
    }

    #[test]
    fn tundra_has_no_trees() {
        for ma in [0.0, 0.021, 10.0, 60.0, 200.0, 320.0, 400.0, 500.0] {
            for c in Continent::ALL {
                let trees = mix(ma, BiomeClass::Tundra, c, SizeClass::Tree);
                assert_eq!(trees, ClassMix::NONE, "{ma} Ma");
            }
        }
        // But it has moss and low shrubs.
        let shrubs = mix(
            0.0,
            BiomeClass::Tundra,
            Continent::Eurasia,
            SizeClass::Shrub,
        );
        assert_eq!(share_of(&shrubs, PlantKind::Shrub), 1.0);
        assert!(shrubs.entries.iter().all(|e| e.height_m[1] <= 1.0));
        let ground = mix(
            0.0,
            BiomeClass::Tundra,
            Continent::Eurasia,
            SizeClass::Ground,
        );
        assert!(share_of(&ground, PlantKind::Moss) >= 0.5);
    }

    #[test]
    fn boreal_is_conifer_dominated() {
        for ma in [0.0, 0.021, 10.0, 60.0, 100.0, 140.0, 250.0] {
            for c in Continent::ALL {
                let trees = mix(ma, BiomeClass::Boreal, c, SizeClass::Tree);
                assert!(
                    share_of(&trees, PlantKind::ConiferTree) >= 0.8,
                    "{ma} Ma: {trees:?}"
                );
            }
        }
        let modern = mix(0.0, BiomeClass::Boreal, Continent::Eurasia, SizeClass::Tree);
        assert_eq!(modern.per_ha, 300.0);
        let floor = mix(
            0.0,
            BiomeClass::Boreal,
            Continent::Eurasia,
            SizeClass::Ground,
        );
        assert!(
            share_of(&floor, PlantKind::Moss) >= 0.5,
            "a moss floor: {floor:?}"
        );
    }

    #[test]
    fn tree_densities_follow_the_brief() {
        use BiomeClass::*;
        let want = [
            (TropicalRainforest, 400.0),
            (TemperateRainforest, 350.0),
            (Boreal, 300.0),
            (TemperateBroadleaf, 250.0),
            (Mediterranean, 80.0),
            (MonsoonSavanna, 30.0),
            (Alpine, 5.0),
            (Steppe, 2.0),
            (HotDesert, 0.5),
            (ColdDesert, 0.2),
            (Tundra, 0.0),
            (IceCap, 0.0),
        ];
        for (biome, per_ha) in want {
            let m = mix(0.0, biome, Continent::Americas, SizeClass::Tree);
            assert_eq!(m.per_ha, per_ha, "{biome:?}");
        }
        // Scaled by the era's share; deep eras' biomes are their effective biomes.
        let conifer_age = mix(200.0, Boreal, Continent::Unknown, SizeClass::Tree);
        assert_eq!(conifer_age.per_ha, 300.0 * 0.9);
        let steppe = mix(200.0, Steppe, Continent::Unknown, SizeClass::Tree);
        assert_eq!(steppe.per_ha, 80.0 * 0.9);
        assert_eq!(
            mix(100.0, Boreal, Continent::Unknown, SizeClass::Tree).per_ha,
            300.0
        );
        assert_eq!(
            mix(500.0, Boreal, Continent::Unknown, SizeClass::Tree).per_ha,
            0.0
        );
    }

    #[test]
    fn regional_tree_shares_respect_habitat_and_era() {
        use BiomeClass::*;
        use Continent::*;
        use PlantKind::*;
        for (kind, home, biome) in [
            (Acacia, Africa, Steppe),
            (Baobab, Africa, MonsoonSavanna),
            (Eucalyptus, Australia, TemperateBroadleaf),
            (Eucalyptus, Australia, TemperateRainforest),
            (VineTree, Americas, TropicalRainforest),
            (ButtressTree, Africa, TropicalRainforest),
        ] {
            let share = |ma, c, b| share_of(&mix(ma, b, c, SizeClass::Tree), kind);
            assert!(share(0., home, biome) > 0.);
            assert!(share(5., home, biome) > 0.);
            assert_eq!(share(50., home, biome), 0.);
            assert_eq!(share(0., home, Boreal), 0.);
            if !matches!(kind, VineTree | ButtressTree) {
                assert_eq!(share(0., Americas, biome), 0.);
            }
        }
        for c in Continent::ALL {
            for b in [
                MonsoonSavanna,
                Steppe,
                Mediterranean,
                TemperateBroadleaf,
                TropicalRainforest,
            ] {
                let m = mix(0., b, c, SizeClass::Tree);
                assert!((m.entries.iter().map(|e| e.share).sum::<f32>() - 1.).abs() < 1e-5);
                for e in m.entries {
                    assert!(crate::vegetation::kinds::kind_allowed(
                        e.kind,
                        VegetationEra::Modern,
                        c,
                        YearsBp(0.)
                    ));
                }
            }
        }
    }
    #[test]
    fn deserts_grow_cacti_or_succulents_by_continent() {
        let shrubs = |c| mix(0.0, BiomeClass::HotDesert, c, SizeClass::Shrub);
        assert!(share_of(&shrubs(Continent::Americas), PlantKind::Cactus) > 0.0);
        for c in [Continent::Africa, Continent::Eurasia] {
            assert!(share_of(&shrubs(c), PlantKind::Succulent) > 0.0, "{c:?}");
            assert_eq!(share_of(&shrubs(c), PlantKind::Cactus), 0.0);
        }
        assert_eq!(
            share_of(&shrubs(Continent::Australia), PlantKind::Shrub),
            1.0
        );
        let trees = mix(
            0.0,
            BiomeClass::TropicalRainforest,
            Continent::Africa,
            SizeClass::Tree,
        );
        assert!(share_of(&trees, PlantKind::Palm) > 0.0);
        let broadleaved =
            share_of(&trees, PlantKind::BroadleafTree) + share_of(&trees, PlantKind::ButtressTree);
        assert!(broadleaved >= 0.5);
    }

    #[test]
    fn early_plants_stand_low_but_for_prototaxites() {
        let trees = |ma| {
            mix(
                ma,
                BiomeClass::TropicalRainforest,
                Continent::Unknown,
                SizeClass::Tree,
            )
        };
        assert_eq!(trees(450.0), ClassMix::NONE);
        let late = trees(400.0);
        assert_eq!(late.entries.len(), 1);
        assert_eq!(late.entries[0].kind, PlantKind::Prototaxites);
        assert!((late.per_ha - 400.0 * 0.25 * 0.2).abs() < 1e-3);
        let ground = mix(
            450.0,
            BiomeClass::Boreal,
            Continent::Unknown,
            SizeClass::Ground,
        );
        assert!(share_of(&ground, PlantKind::EarlyStalk) > 0.0);
        assert!(share_of(&ground, PlantKind::Moss) > 0.0);
        assert_eq!(
            mix(
                450.0,
                BiomeClass::Boreal,
                Continent::Unknown,
                SizeClass::Shrub
            ),
            ClassMix::NONE
        );
    }

    fn factor(class: SizeClass, height_m: f64) -> f32 {
        ground_factor(class, 0.0, 0.0, height_m, 3_000.0, 0.0, BiomeClass::Alpine)
    }

    #[test]
    fn trees_thin_toward_the_treeline() {
        // Full 600 m below the snowline, none from 300 m below, thinning in between.
        assert_eq!(factor(SizeClass::Tree, 2_000.0), 1.0);
        assert_eq!(factor(SizeClass::Tree, 2_400.0), 1.0);
        let mid = factor(SizeClass::Tree, 2_550.0);
        assert!(mid > 0.3 && mid < 0.7, "{mid}");
        assert!(factor(SizeClass::Tree, 2_500.0) > factor(SizeClass::Tree, 2_600.0));
        assert_eq!(factor(SizeClass::Tree, 2_700.0), 0.0);
        assert_eq!(factor(SizeClass::Tree, 3_500.0), 0.0);
        // Shrubs and grass outlast the trees, then give way to bare rock at the snowline.
        assert_eq!(factor(SizeClass::Shrub, 2_700.0), 1.0);
        assert!(factor(SizeClass::Shrub, 2_850.0) > 0.0);
        assert_eq!(factor(SizeClass::Shrub, 3_000.0), 0.0);
        assert!(factor(SizeClass::Ground, 2_950.0) > 0.0);
        assert_eq!(factor(SizeClass::Ground, 3_000.0), 0.0);
        assert_eq!(factor(SizeClass::Boulder, 4_000.0), 1.0);
    }

    #[test]
    fn no_plants_on_ice() {
        for class in SizeClass::ALL {
            for biome in BiomeClass::ALL {
                for ice in [0.31, 0.5, 1.0] {
                    let f = ground_factor(class, 0.0, ice, 0.0, 5_000.0, 1.0, biome);
                    assert_eq!(f, 0.0, "{class:?} {biome:?} ice {ice}");
                }
                assert!(ground_factor(class, 0.0, 0.3, 0.0, 5_000.0, 0.0, biome) > 0.0);
            }
        }
    }

    #[test]
    fn slopes_shed_trees_before_shrubs_before_grass() {
        let f =
            |class, slope| ground_factor(class, slope, 0.0, 0.0, 5_000.0, 0.0, BiomeClass::Boreal);
        for (class, [start, end]) in [
            (SizeClass::Tree, [0.5, 0.8]),
            (SizeClass::Shrub, [0.7, 1.0]),
            (SizeClass::Ground, [0.9, 1.2]),
        ] {
            assert_eq!(f(class, start), 1.0, "{class:?}");
            let mid = f(class, (start + end) / 2.0);
            assert!(mid > 0.3 && mid < 0.7, "{class:?}: {mid}");
            assert_eq!(f(class, end), 0.0, "{class:?}");
        }
        assert_eq!(f(SizeClass::Boulder, 1.5), 1.0);
    }

    #[test]
    fn dry_banks_grow_more_trees_and_shrubs() {
        let f =
            |class, riparian, biome| ground_factor(class, 0.0, 0.0, 0.0, 5_000.0, riparian, biome);
        assert_eq!(f(SizeClass::Tree, 1.0, BiomeClass::HotDesert), 3.0);
        assert_eq!(f(SizeClass::Shrub, 0.5, BiomeClass::Steppe), 2.0);
        assert_eq!(f(SizeClass::Ground, 1.0, BiomeClass::HotDesert), 1.0);
        assert_eq!(f(SizeClass::Tree, 1.0, BiomeClass::Boreal), 1.0);
    }
}
