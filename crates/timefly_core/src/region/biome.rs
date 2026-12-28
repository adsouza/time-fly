//! Biome classes, vegetation eras and surface palettes for region worlds (design spec §5.4,
//! parent spec §6.3 and §9).
//!
//! Present-day eras collapse Köppen-Geiger classes into twelve painterly biomes; deep eras use a
//! zonal rule on paleolatitude. The vegetation era says how much of the land is green, and the
//! palette table gives each `(era, biome)` pair its colours.

use crate::deep_time::YearsBp;

/// Annual precipitation (BIO12) and annual mean temperature (BIO1) at a node.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Climate {
    pub precip_mm: f32,
    pub temp_c: f32,
}

#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum BiomeClass {
    TropicalRainforest,
    MonsoonSavanna,
    HotDesert,
    ColdDesert,
    Steppe,
    Mediterranean,
    TemperateBroadleaf,
    TemperateRainforest,
    Boreal,
    Tundra,
    IceCap,
    Alpine,
}

impl BiomeClass {
    /// Every class, in discriminant order (`ALL[i] as usize == i`).
    pub const ALL: [BiomeClass; 12] = [
        BiomeClass::TropicalRainforest,
        BiomeClass::MonsoonSavanna,
        BiomeClass::HotDesert,
        BiomeClass::ColdDesert,
        BiomeClass::Steppe,
        BiomeClass::Mediterranean,
        BiomeClass::TemperateBroadleaf,
        BiomeClass::TemperateRainforest,
        BiomeClass::Boreal,
        BiomeClass::Tundra,
        BiomeClass::IceCap,
        BiomeClass::Alpine,
    ];

    /// The class a surface byte 0 holds (`None` past the last class).
    pub fn from_u8(code: u8) -> Option<BiomeClass> {
        BiomeClass::ALL.get(usize::from(code)).copied()
    }
}

/// Collapses a Beck et al. (2018) Köppen-Geiger code (1 = Af ... 30 = EF) to a biome class.
/// Code 0 (ocean or no data) and anything above 30 give `None`.
///
/// Am (tropical monsoon) is forest, not savanna: its short dry season still carries tropical
/// moist (semi-evergreen) forest, as at Tikal, the Western Ghats' coast, Manaus's fringe and the
/// Guinea coast. Only Aw, the long dry season, opens into savanna.
pub fn biome_from_koppen(code: u8) -> Option<BiomeClass> {
    use BiomeClass::*;
    Some(match code {
        1 | 2 => TropicalRainforest,    // Af, Am
        3 => MonsoonSavanna,            // Aw
        4 => HotDesert,                 // BWh
        5 => ColdDesert,                // BWk
        6 | 7 => Steppe,                // BSh, BSk
        8..=10 => Mediterranean,        // Csa, Csb, Csc
        11..=14 => TemperateBroadleaf,  // Cwa, Cwb, Cwc, Cfa
        15 | 16 => TemperateRainforest, // Cfb, Cfc
        17 | 18 => TemperateBroadleaf,  // Dsa, Dsb
        19 | 20 => Boreal,              // Dsc, Dsd
        21 | 22 => TemperateBroadleaf,  // Dwa, Dwb
        23 | 24 => Boreal,              // Dwc, Dwd
        25 | 26 => TemperateBroadleaf,  // Dfa, Dfb
        27 | 28 => Boreal,              // Dfc, Dfd
        29 => Tundra,                   // ET
        30 => IceCap,                   // EF
        _ => return None,
    })
}

/// Most the snowline drops in a glacial era (m).
pub const MAX_GLACIAL_SNOWLINE_DROP_M: f64 = 1200.0;
/// The snowline drop per metre of negative sea-level anomaly: 1,000 m at the Last Glacial
/// Maximum's -120 m.
pub const SNOWLINE_DROP_PER_ANOMALY_M: f64 = 1000.0 / 120.0;

/// Height of the permanent snowline: 5,500 m up to 20 degrees of latitude, then 70 m lower per
/// degree, lowered in glacial eras, never below sea level.
///
/// Ruling R18: ICE-6G's 1-degree grid misses mountain glaciers (the Alps at 21 ka have zero ice
/// fraction), so a glacial era lowers the snowline by `1000 m × (anomaly / −120 m)`, clamped to
/// `0..=1,200 m`: no change for a positive anomaly. `sea_level_anomaly_m` is the anomaly the era's
/// heights carry (0 from the first PaleoDEM bracket on). Mirrored by `snowline_m` in `snowline.wesl`.
pub fn snowline_m(lat_deg: f64, sea_level_anomaly_m: f64) -> f64 {
    snowline_with_raise_m(lat_deg, sea_level_anomaly_m, 0.0)
}

/// The most a dry Köppen class (BWh, BWk, BSh, BSk) raises the snowline (ruling R27): arid
/// mountains carry snow only far higher than humid ones at the same latitude. The dry Andes
/// (Atacama, Altiplano) and the Tibetan Plateau hold their snowline at about 5,800–6,000 m
/// (Ammann et al. 2001, *Palaeogeogr. Palaeoclimatol. Palaeoecol.* 172; Shi 2002, *Quat. Int.*
/// 97–98), about 1,000 m above the latitude rule's 4,800–5,000 m there.
pub const DRY_KOPPEN_SNOWLINE_RAISE_M: f64 = 1000.0;
/// The continentality raise (ruling R27; the only dryness signal in deep time): none within
/// [`CONTINENTAL_FROM_KM`] of the coast, rising linearly to [`CONTINENTAL_SNOWLINE_RAISE_M`] at
/// [`CONTINENTAL_FULL_KM`].
pub const CONTINENTAL_SNOWLINE_RAISE_M: f64 = 1000.0;
pub const CONTINENTAL_FROM_KM: f64 = 300.0;
pub const CONTINENTAL_FULL_KM: f64 = 1500.0;

/// How far dryness raises the snowline (m, never negative), ruling R27: the larger of the dry
/// Köppen classes' raise (`koppen`, present-day code where the era reads one) and the
/// continentality raise from the distance to the coast (km). The larger, not the sum: both
/// measure the same dryness.
pub fn snowline_raise_m(koppen: Option<u8>, coast_km: f64) -> f64 {
    let dry_class = matches!(koppen, Some(4..=7));
    let koppen_raise = if dry_class {
        DRY_KOPPEN_SNOWLINE_RAISE_M
    } else {
        0.0
    };
    let t = (coast_km - CONTINENTAL_FROM_KM) / (CONTINENTAL_FULL_KM - CONTINENTAL_FROM_KM);
    // NaN (no distance known) counts as no raise.
    let continental = if t.is_nan() {
        0.0
    } else {
        CONTINENTAL_SNOWLINE_RAISE_M * t.clamp(0.0, 1.0)
    };
    koppen_raise.max(continental)
}

/// [`snowline_m`] raised by `raise_m` of dryness ([`snowline_raise_m`]): the glacial lowering
/// still applies on top. Mirrored by `snowline_m` in `snowline.wesl` (its third argument).
pub fn snowline_with_raise_m(lat_deg: f64, sea_level_anomaly_m: f64, raise_m: f64) -> f64 {
    let drop = (-sea_level_anomaly_m * SNOWLINE_DROP_PER_ANOMALY_M)
        .clamp(0.0, MAX_GLACIAL_SNOWLINE_DROP_M);
    (5500.0 - 70.0 * (lat_deg.abs() - 20.0).max(0.0) + raise_m.max(0.0) - drop).max(0.0)
}

/// The zonal rule for deep time, from paleolatitude (degrees), effective elevation (m),
/// distance to the coast (km) and the era's sea-level anomaly (m, for [`snowline_m`]; 0 from the
/// first PaleoDEM bracket on). Bands are `[lower, upper)` in |latitude|; a distance threshold belongs to its wetter
/// side ("within 500 km" includes 500).
pub fn zonal_biome(
    paleolat_deg: f64,
    elevation_m: f64,
    coast_distance_km: f64,
    sea_level_anomaly_m: f64,
) -> BiomeClass {
    zonal_biome_with_raise(
        paleolat_deg,
        elevation_m,
        coast_distance_km,
        sea_level_anomaly_m,
        snowline_raise_m(None, coast_distance_km),
    )
}

/// The biome a surface shows (before [`effective_biome`]): today's Köppen biome where the
/// data gives a code, else the zonal rule at `class_lat` (degrees, called only then) with the
/// dryness raise `raise_m`; then, where the era has a baked climate (`climates`: today's and the
/// era's, called only when `has_climate`), [`era_biome`]. The one rule region texels and the
/// globe's paint near the dive share, so both show the same biome at a place.
#[expect(
    clippy::too_many_arguments,
    reason = "the rule's inputs, two of them lazy"
)]
pub fn surface_biome(
    koppen: Option<u8>,
    class_lat: impl FnOnce() -> f64,
    elevation_m: f64,
    coast_km: f64,
    sea_level_anomaly_m: f64,
    raise_m: f64,
    has_climate: bool,
    climates: impl FnOnce() -> (Option<Climate>, Option<Climate>),
) -> BiomeClass {
    let biome = match koppen.and_then(biome_from_koppen) {
        Some(b) => b,
        None => zonal_biome_with_raise(
            class_lat(),
            elevation_m,
            coast_km,
            sea_level_anomaly_m,
            raise_m,
        ),
    };
    if has_climate {
        let (today, era) = climates();
        era_biome(biome, today, era)
    } else {
        biome
    }
}

/// Region surfaces must classify ice caps with the same quantized raise as
/// the snow ramp. Other callers can use the continuous raise in zonal_biome.
pub(crate) fn zonal_biome_with_raise(
    paleolat_deg: f64,
    elevation_m: f64,
    coast_distance_km: f64,
    sea_level_anomaly_m: f64,
    raise: f64,
) -> BiomeClass {
    let lat = paleolat_deg.abs();
    if elevation_m > snowline_with_raise_m(lat, sea_level_anomaly_m, raise) {
        return if lat > 60.0 {
            BiomeClass::IceCap
        } else {
            BiomeClass::Alpine
        };
    }
    let coast = coast_distance_km;
    if lat < 10.0 {
        if coast <= 1500.0 {
            BiomeClass::TropicalRainforest
        } else {
            BiomeClass::MonsoonSavanna
        }
    } else if lat < 30.0 {
        if coast > 500.0 {
            BiomeClass::HotDesert
        } else {
            BiomeClass::MonsoonSavanna
        }
    } else if lat < 45.0 {
        if coast <= 500.0 {
            BiomeClass::Mediterranean
        } else {
            BiomeClass::Steppe
        }
    } else if lat < 60.0 {
        if coast <= 1000.0 {
            BiomeClass::TemperateBroadleaf
        } else {
            BiomeClass::Steppe
        }
    } else if lat < 70.0 {
        BiomeClass::Boreal
    } else {
        BiomeClass::Tundra
    }
}

#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum VegetationEra {
    Barren,
    EarlyPlants,
    FirstForests,
    ConiferAge,
    FloweringPlants,
    Modern,
}

impl VegetationEra {
    /// Tree crowns contribute to the canopy from the first forests onward.
    pub fn has_forests(self) -> bool {
        !matches!(self, Self::Barren | Self::EarlyPlants)
    }

    /// Every era, in discriminant order (`ALL[i] as usize == i`).
    pub const ALL: [VegetationEra; 6] = [
        VegetationEra::Barren,
        VegetationEra::EarlyPlants,
        VegetationEra::FirstForests,
        VegetationEra::ConiferAge,
        VegetationEra::FloweringPlants,
        VegetationEra::Modern,
    ];

    /// The era a surface byte 1 holds (`None` past the last era).
    pub fn from_u8(code: u8) -> Option<VegetationEra> {
        VegetationEra::ALL.get(usize::from(code)).copied()
    }
}

/// The era whose half-open age range `[young, old)` (Ma) contains `age`.
pub fn vegetation_era(age: YearsBp) -> VegetationEra {
    let ma = age.myr();
    if ma < 20.0 {
        VegetationEra::Modern
    } else if ma < 130.0 {
        VegetationEra::FloweringPlants
    } else if ma < 300.0 {
        VegetationEra::ConiferAge
    } else if ma < 385.0 {
        VegetationEra::FirstForests
    } else if ma < 470.0 {
        VegetationEra::EarlyPlants
    } else {
        VegetationEra::Barren
    }
}

/// Grasslands spread only in the last 20 Myr, so older eras swap steppe for shrubland and
/// savanna for open woodland.
pub fn effective_biome(era: VegetationEra, biome: BiomeClass) -> BiomeClass {
    if era == VegetationEra::Modern {
        return biome;
    }
    match biome {
        BiomeClass::Steppe => BiomeClass::Mediterranean,
        BiomeClass::MonsoonSavanna => BiomeClass::TemperateBroadleaf,
        other => other,
    }
}

/// The Whittaker-style class of an annual climate (M4 Task 4): annual mean temperature T (°C,
/// BIO1) and precipitation P (mm/yr, BIO12). Never `IceCap` or `Alpine`, which come from the
/// snowline and the ice data. A bound belongs to the row above it (`T < 3` is false at 3 °C):
///
/// | T | P | Biome |
/// |---|---|---|
/// | < −5 | any | Tundra |
/// | < 3 | < 250 | ColdDesert |
/// | < 3 | < 450 | Tundra |
/// | < 3 | ≥ 450 | Boreal |
/// | < 12 | < 250 | ColdDesert |
/// | < 12 | < 500 | Steppe |
/// | < 12 | ≥ 1,500 | TemperateRainforest |
/// | < 12 | otherwise | TemperateBroadleaf |
/// | < 20 | < 250 | HotDesert if T ≥ 16, else ColdDesert |
/// | < 20 | < 500 | Steppe |
/// | < 20 | < 800 | Mediterranean |
/// | < 20 | otherwise | TemperateBroadleaf |
/// | ≥ 20 | < 250 | HotDesert |
/// | ≥ 20 | < 600 | Steppe |
/// | ≥ 20 | < 1,500 | MonsoonSavanna |
/// | ≥ 20 | otherwise | TropicalRainforest |
pub fn whittaker_biome(c: Climate) -> BiomeClass {
    use BiomeClass::*;
    let (t, p) = (c.temp_c, c.precip_mm);
    if t < -5.0 {
        Tundra
    } else if t < 3.0 {
        if p < 250.0 {
            ColdDesert
        } else if p < 450.0 {
            Tundra
        } else {
            Boreal
        }
    } else if t < 12.0 {
        if p < 250.0 {
            ColdDesert
        } else if p < 500.0 {
            Steppe
        } else if p >= 1500.0 {
            TemperateRainforest
        } else {
            TemperateBroadleaf
        }
    } else if t < 20.0 {
        if p < 250.0 {
            if t >= 16.0 { HotDesert } else { ColdDesert }
        } else if p < 500.0 {
            Steppe
        } else if p < 800.0 {
            Mediterranean
        } else {
            TemperateBroadleaf
        }
    } else if p < 250.0 {
        HotDesert
    } else if p < 600.0 {
        Steppe
    } else if p < 1500.0 {
        MonsoonSavanna
    } else {
        TropicalRainforest
    }
}

/// Ruling R4-1: an era at least this much colder than today (°C, annual mean) at a point has lost
/// its temperate and boreal forests ([`era_biome`]).
pub const GLACIAL_COOLING_C: f32 = 4.0;
/// The temperature (°C) below which a glacial era's lost forest is tundra rather than steppe:
/// the [`whittaker_biome`] table's own cold-band cut.
pub const GLACIAL_TUNDRA_BELOW_C: f32 = 3.0;

/// The biome of an era with a baked climate (design §5.6, M4 Task 4): `today_biome` (today's
/// Köppen biome, or the zonal one where Köppen has no code) unless the era's
/// [`whittaker_biome`] differs from today's; then the era's class. So today's Köppen detail
/// stays wherever the era's climate class agrees with today's. Without an era climate (the
/// era's sea) it is `today_biome`; with an era climate but no today's one (an exposed shelf
/// farther than [`TODAY_LAND_RING_CELLS`] cells from today's land, ruling R4-2) it is the era's
/// class, with no glacial adjustment.
///
/// [`TODAY_LAND_RING_CELLS`]: crate::hydrology::climate::TODAY_LAND_RING_CELLS
///
/// **Glacial forest loss (ruling R4-1).** Where the era is at least [`GLACIAL_COOLING_C`] colder
/// than today at the point, a temperate or boreal forest (`Boreal`, `TemperateBroadleaf`,
/// `TemperateRainforest`) becomes `Tundra` below [`GLACIAL_TUNDRA_BELOW_C`], else `Steppe`.
/// Annual temperature and precipitation under-read what cleared the glacial forests: cold
/// winters, permafrost and low CO2. Beyer's 21 ka central Europe is about 0 °C and 550 mm, which
/// the table calls boreal, while the pollen record shows steppe-tundra. Tropical forest and
/// savanna are untouched. The rule is not glacial-only: measured on Beyer's grids (fix round 1,
/// `holocene_cooling_against_today`), land cells cool by at least 4 °C against today at 2,105
/// cells at 11 ka, 1,083 at 10 ka, 824 at 9 ka, 37 at 8 ka and 23 at 6 ka. They lie mostly
/// beside the ice sheets' remnants north of 50° N in North America and Greenland (the most is
/// 22.6 °C at 79.5° N 68.5° W at 11 ka), plus Scandinavia and Arctic Eurasia at 10–11 ka and a
/// few cells at 20–50° N. There it fires too, but only where the biome is a temperate or boreal
/// forest.
///
/// `IceCap` and `Alpine` stay as they are: they come from the snowline and Köppen's ice, which a
/// 1° climate grid does not resolve (the snowline, ice and cap rules then apply as before).
pub fn era_biome(
    today_biome: BiomeClass,
    today: Option<Climate>,
    era: Option<Climate>,
) -> BiomeClass {
    if matches!(today_biome, BiomeClass::IceCap | BiomeClass::Alpine) {
        return today_biome;
    }
    let Some(era) = era else {
        return today_biome;
    };
    // An era's land with no today's land within reach (ruling R4-2): the era's own class.
    let Some(today) = today else {
        return whittaker_biome(era);
    };
    let then = whittaker_biome(era);
    let biome = if whittaker_biome(today) == then {
        today_biome
    } else {
        then
    };
    let glacial = era.temp_c <= today.temp_c - GLACIAL_COOLING_C;
    match biome {
        BiomeClass::Boreal | BiomeClass::TemperateBroadleaf | BiomeClass::TemperateRainforest
            if glacial =>
        {
            if era.temp_c < GLACIAL_TUNDRA_BELOW_C {
                BiomeClass::Tundra
            } else {
                BiomeClass::Steppe
            }
        }
        other => other,
    }
}

/// Surface colours in linear RGB.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SurfacePalette {
    /// Soil, sand, snow: what shows between plants.
    pub ground: [f32; 3],
    /// Vegetation. Equal to `ground` where nothing grows.
    pub canopy: [f32; 3],
    /// Exposed rock on steep slopes.
    pub rock: [f32; 3],
}

type Srgb = [u8; 3];

/// Per-biome colours of a vegetated land, as sRGB bytes `(ground, canopy, rock)`, indexed by
/// `BiomeClass as usize`. Painterly naturalism: real biome colours (photos of Amazonia, the
/// Serengeti, the Sahara, the Great Plains, the Mediterranean, an English oak wood, the Pacific
/// Northwest, taiga, tundra, ice sheets and the Alps), slightly simplified and warmed.
const VEGETATED: [(Srgb, Srgb, Srgb); 12] = [
    ([92, 84, 52], [36, 96, 40], [110, 98, 88]), // TropicalRainforest
    ([176, 150, 82], [118, 132, 58], [140, 112, 84]), // MonsoonSavanna
    ([214, 176, 118], [160, 150, 86], [178, 122, 84]), // HotDesert
    ([172, 152, 128], [128, 122, 90], [132, 120, 112]), // ColdDesert
    ([186, 166, 100], [140, 150, 76], [150, 128, 100]), // Steppe
    ([170, 140, 96], [104, 112, 62], [156, 130, 104]), // Mediterranean
    ([96, 84, 56], [70, 112, 48], [116, 104, 92]), // TemperateBroadleaf
    ([70, 70, 48], [36, 86, 52], [96, 96, 90]),  // TemperateRainforest
    ([88, 84, 70], [38, 74, 58], [108, 106, 104]), // Boreal
    ([136, 128, 106], [110, 118, 86], [126, 122, 118]), // Tundra
    ([236, 242, 250], [222, 232, 246], [170, 184, 204]), // IceCap
    ([150, 142, 130], [108, 120, 92], [132, 128, 126]), // Alpine
];

/// Per-biome colours before land plants, as sRGB bytes `(ground, rock)`: sediment and bare rock,
/// warmed by iron oxides, with no green anywhere. Same indexing as `VEGETATED`. Ice stays white.
const BARREN: [(Srgb, Srgb); 12] = [
    ([150, 104, 80], [120, 96, 84]),   // TropicalRainforest: laterite red
    ([176, 140, 100], [140, 112, 90]), // MonsoonSavanna
    ([216, 176, 120], [180, 124, 86]), // HotDesert
    ([170, 150, 128], [134, 120, 110]), // ColdDesert
    ([180, 150, 110], [146, 122, 98]), // Steppe
    ([168, 138, 104], [150, 126, 104]), // Mediterranean
    ([150, 126, 100], [124, 108, 94]), // TemperateBroadleaf
    ([130, 110, 92], [110, 98, 90]),   // TemperateRainforest
    ([128, 114, 100], [112, 106, 102]), // Boreal
    ([150, 140, 126], [130, 124, 120]), // Tundra
    ([232, 240, 250], [176, 190, 208]), // IceCap
    ([144, 134, 124], [132, 126, 122]), // Alpine
];

/// How much of the vegetated palette an era shows (0 = bare sediment) and a multiplicative tint
/// on its canopy: swampy dark green for the first forests, cool blue-green conifers, warm modern
/// greens. The amount also scales the riparian tint (the ecology field, M4 Task 3) and, from
/// Task 6, plant density.
pub fn era_vegetation(era: VegetationEra) -> (f32, [f32; 3]) {
    match era {
        VegetationEra::Barren => (0.0, [1.0, 1.0, 1.0]),
        VegetationEra::EarlyPlants => (0.25, [0.9, 1.0, 0.85]),
        VegetationEra::FirstForests => (0.8, [0.85, 0.95, 0.8]),
        VegetationEra::ConiferAge => (0.9, [0.8, 0.9, 0.85]),
        VegetationEra::FloweringPlants => (1.0, [1.0, 1.0, 0.95]),
        VegetationEra::Modern => (1.0, [1.0, 1.0, 1.0]),
    }
}

fn to_linear(c: Srgb) -> [f32; 3] {
    c.map(|b| {
        let s = f32::from(b) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    })
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Colours for an era and biome. Callers map the biome through [`effective_biome`] first; this
/// function takes it as given.
pub fn palette(era: VegetationEra, biome: BiomeClass) -> SurfacePalette {
    let (veg_ground, veg_canopy, veg_rock) = VEGETATED[biome as usize];
    let (bare_ground, bare_rock) = BARREN[biome as usize];
    let (bare_ground, bare_rock) = (to_linear(bare_ground), to_linear(bare_rock));
    let (amount, tint) = era_vegetation(era);
    let canopy = to_linear(veg_canopy);
    let canopy = [0, 1, 2].map(|i| canopy[i] * tint[i]);
    SurfacePalette {
        ground: mix(bare_ground, to_linear(veg_ground), amount),
        canopy: mix(bare_ground, canopy, amount),
        rock: mix(bare_rock, to_linear(veg_rock), amount),
    }
}

/// How much of a biome's ground is sand where it meets the sea: 1.0 for the deserts, else 0.0.
pub fn sand_sea_weight(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::HotDesert | BiomeClass::ColdDesert => 1.0,
        _ => 0.0,
    }
}

/// How dry a biome is, for the riparian tint (M4 Task 3): how much greener the ground near water
/// is than the land around it. 0 in wet biomes, where the banks look like everywhere else.
pub fn dryness(biome: BiomeClass) -> f32 {
    match biome {
        BiomeClass::HotDesert => 1.0,
        BiomeClass::ColdDesert => 0.9,
        BiomeClass::Steppe => 0.8,
        BiomeClass::Mediterranean => 0.6,
        BiomeClass::MonsoonSavanna => 0.5,
        BiomeClass::Alpine => 0.3,
        BiomeClass::Tundra => 0.2,
        BiomeClass::TropicalRainforest
        | BiomeClass::TemperateBroadleaf
        | BiomeClass::TemperateRainforest
        | BiomeClass::Boreal
        | BiomeClass::IceCap => 0.0,
    }
}

/// How much bare rock shows through a biome's cover in an era (0..1): everything but ice in the
/// `Barren` era, and a per-biome share once plants grow.
pub fn rock_exposure(era: VegetationEra, biome: BiomeClass) -> f32 {
    if era == VegetationEra::Barren {
        return if biome == BiomeClass::IceCap {
            0.0
        } else {
            1.0
        };
    }
    match biome {
        BiomeClass::HotDesert | BiomeClass::ColdDesert => 1.0,
        BiomeClass::Steppe => 0.8,
        BiomeClass::Mediterranean => 0.4,
        BiomeClass::Tundra | BiomeClass::Alpine => 0.35,
        BiomeClass::MonsoonSavanna => 0.2,
        BiomeClass::TropicalRainforest
        | BiomeClass::TemperateBroadleaf
        | BiomeClass::TemperateRainforest
        | BiomeClass::Boreal
        | BiomeClass::IceCap => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_BIOMES: [BiomeClass; 12] = [
        BiomeClass::TropicalRainforest,
        BiomeClass::MonsoonSavanna,
        BiomeClass::HotDesert,
        BiomeClass::ColdDesert,
        BiomeClass::Steppe,
        BiomeClass::Mediterranean,
        BiomeClass::TemperateBroadleaf,
        BiomeClass::TemperateRainforest,
        BiomeClass::Boreal,
        BiomeClass::Tundra,
        BiomeClass::IceCap,
        BiomeClass::Alpine,
    ];
    const ALL_ERAS: [VegetationEra; 6] = [
        VegetationEra::Barren,
        VegetationEra::EarlyPlants,
        VegetationEra::FirstForests,
        VegetationEra::ConiferAge,
        VegetationEra::FloweringPlants,
        VegetationEra::Modern,
    ];

    #[test]
    fn koppen_collapse_table() {
        use BiomeClass::*;
        // Beck et al. 2018 legend order, codes 1..=30.
        let expected = [
            TropicalRainforest,  // 1 Af
            TropicalRainforest,  // 2 Am
            MonsoonSavanna,      // 3 Aw
            HotDesert,           // 4 BWh
            ColdDesert,          // 5 BWk
            Steppe,              // 6 BSh
            Steppe,              // 7 BSk
            Mediterranean,       // 8 Csa
            Mediterranean,       // 9 Csb
            Mediterranean,       // 10 Csc
            TemperateBroadleaf,  // 11 Cwa
            TemperateBroadleaf,  // 12 Cwb
            TemperateBroadleaf,  // 13 Cwc
            TemperateBroadleaf,  // 14 Cfa
            TemperateRainforest, // 15 Cfb
            TemperateRainforest, // 16 Cfc
            TemperateBroadleaf,  // 17 Dsa
            TemperateBroadleaf,  // 18 Dsb
            Boreal,              // 19 Dsc
            Boreal,              // 20 Dsd
            TemperateBroadleaf,  // 21 Dwa
            TemperateBroadleaf,  // 22 Dwb
            Boreal,              // 23 Dwc
            Boreal,              // 24 Dwd
            TemperateBroadleaf,  // 25 Dfa
            TemperateBroadleaf,  // 26 Dfb
            Boreal,              // 27 Dfc
            Boreal,              // 28 Dfd
            Tundra,              // 29 ET
            IceCap,              // 30 EF
        ];
        assert_eq!(biome_from_koppen(0), None);
        for (i, want) in expected.iter().enumerate() {
            assert_eq!(
                biome_from_koppen(i as u8 + 1),
                Some(*want),
                "code {}",
                i + 1
            );
        }
        assert_eq!(biome_from_koppen(31), None);
        assert_eq!(biome_from_koppen(255), None);
    }

    #[test]
    fn vegetation_era_boundaries() {
        use VegetationEra::*;
        let era = |ma: f64| vegetation_era(YearsBp::from_myr(ma));
        assert_eq!(era(0.0), Modern);
        assert_eq!(era(19.999), Modern);
        assert_eq!(era(20.0), FloweringPlants);
        assert_eq!(era(129.999), FloweringPlants);
        assert_eq!(era(130.0), ConiferAge);
        assert_eq!(era(299.999), ConiferAge);
        assert_eq!(era(300.0), FirstForests);
        assert_eq!(era(384.999), FirstForests);
        assert_eq!(era(385.0), EarlyPlants);
        assert_eq!(era(469.999), EarlyPlants);
        assert_eq!(era(470.0), Barren);
        assert_eq!(era(540.0), Barren);
        // The standard snapshots.
        assert_eq!(era(400.0), EarlyPlants);
        assert_eq!(era(250.0), ConiferAge);
    }

    #[test]
    fn no_grass_before_20_ma() {
        use BiomeClass::*;
        for era in ALL_ERAS {
            for b in ALL_BIOMES {
                let got = effective_biome(era, b);
                if era == VegetationEra::Modern {
                    assert_eq!(got, b);
                } else {
                    assert_ne!(got, Steppe, "{era:?} {b:?}");
                    assert_ne!(got, MonsoonSavanna, "{era:?} {b:?}");
                    match b {
                        Steppe => assert_eq!(got, Mediterranean),
                        MonsoonSavanna => assert_eq!(got, TemperateBroadleaf),
                        _ => assert_eq!(got, b),
                    }
                }
            }
        }
    }

    #[test]
    fn no_green_before_470_ma() {
        for b in ALL_BIOMES {
            let p = palette(VegetationEra::Barren, b);
            for c in [p.ground, p.canopy, p.rock] {
                assert!(c[1] <= c[0].max(c[2]) + 0.02, "{b:?}: {c:?}");
            }
        }
    }

    #[test]
    fn palette_is_valid_linear_rgb_and_distinguishes_biomes() {
        for era in ALL_ERAS {
            for b in ALL_BIOMES {
                let p = palette(era, b);
                for c in [p.ground, p.canopy, p.rock] {
                    assert!(
                        c.iter().all(|v| (0.0..=1.0).contains(v)),
                        "{era:?} {b:?}: {c:?}"
                    );
                }
            }
        }
        // Vegetation shows up: a modern rainforest canopy is greener than bare rock of the same place.
        let modern = palette(VegetationEra::Modern, BiomeClass::TropicalRainforest);
        assert!(modern.canopy[1] > modern.canopy[0] && modern.canopy[1] > modern.canopy[2]);
        let ice = palette(VegetationEra::Modern, BiomeClass::IceCap);
        assert!(ice.ground.iter().all(|&v| v > 0.6));
    }

    #[test]
    fn zonal_rule_bands() {
        use BiomeClass::*;
        let z = |lat, e, c| zonal_biome(lat, e, c, 0.0);
        for lat in [0.0, 5.0, -9.9] {
            assert_eq!(z(lat, 100.0, 1500.0), TropicalRainforest);
            assert_eq!(z(lat, 100.0, 1500.1), MonsoonSavanna);
        }
        for lat in [10.0, 20.0, -29.9] {
            assert_eq!(z(lat, 100.0, 500.1), HotDesert);
            assert_eq!(z(lat, 100.0, 500.0), MonsoonSavanna);
        }
        for lat in [30.0, 40.0, -44.9] {
            assert_eq!(z(lat, 100.0, 500.0), Mediterranean);
            assert_eq!(z(lat, 100.0, 500.1), Steppe);
        }
        for lat in [45.0, 55.0, -59.9] {
            assert_eq!(z(lat, 100.0, 1000.0), TemperateBroadleaf);
            assert_eq!(z(lat, 100.0, 1000.1), Steppe);
        }
        for lat in [60.0, 65.0, -69.9] {
            assert_eq!(z(lat, 100.0, 0.0), Boreal);
            assert_eq!(z(lat, 100.0, 5000.0), Boreal);
        }
        for lat in [70.1, 80.0, -89.0] {
            assert_eq!(z(lat, 0.0, 0.0), Tundra);
        }
        // Above the snowline.
        assert_eq!(z(0.0, 5500.1, 0.0), Alpine);
        assert_eq!(z(0.0, 5500.0, 0.0), TropicalRainforest);
        assert_eq!(z(45.0, 5500.0 - 70.0 * 25.0 + 1.0, 0.0), Alpine);
        assert_eq!(z(61.0, snowline_m(61.0, 0.0) + 1.0, 0.0), IceCap);
        assert_eq!(z(-80.0, snowline_m(80.0, 0.0) + 1.0, 0.0), IceCap);
        assert_eq!(z(60.0, snowline_m(60.0, 0.0) + 1.0, 0.0), Alpine);
    }

    #[test]
    fn snowline() {
        assert_eq!(snowline_m(0.0, 0.0), 5500.0);
        assert_eq!(snowline_m(20.0, 0.0), 5500.0);
        assert_eq!(snowline_m(-20.0, 0.0), 5500.0);
        assert!((snowline_m(30.0, 0.0) - 4800.0).abs() < 1e-9);
        assert!((snowline_m(-30.0, 0.0) - 4800.0).abs() < 1e-9);
        assert!((snowline_m(60.0, 0.0) - 2700.0).abs() < 1e-9);
        assert!(snowline_m(90.0, 0.0) >= 0.0);
        assert_eq!(snowline_m(90.0, 0.0), 600.0);
    }

    /// Ruling R18: glacial eras lower the snowline by 1,000 m per -120 m of sea-level anomaly,
    /// clamped to 0..1,200 m, so mountain glaciers too small for ICE-6G's 1-degree grid show.
    #[test]
    fn snowline_drops_in_glacial_eras() {
        for lat in [0.0, 20.0, -35.0, 46.5, 60.0, 63.0] {
            let base = snowline_m(lat, 0.0);
            // -120 m: 1,000 m lower; -60 m: 500 m lower.
            assert!(
                (snowline_m(lat, -120.0) - (base - 1000.0)).abs() < 1e-9,
                "{lat}"
            );
            assert!(
                (snowline_m(lat, -60.0) - (base - 500.0)).abs() < 1e-9,
                "{lat}"
            );
            // -150 m would be 1,250 m: clamped to 1,200 m, and so is anything deeper.
            assert!(
                (snowline_m(lat, -150.0) - (base - 1200.0)).abs() < 1e-9,
                "{lat}"
            );
            assert!(
                (snowline_m(lat, -400.0) - (base - 1200.0)).abs() < 1e-9,
                "{lat}"
            );
            // Positive anomalies (warm eras) never raise it.
            assert_eq!(snowline_m(lat, 8.96), base, "{lat}");
            assert_eq!(snowline_m(lat, 50.0), base, "{lat}");
        }
        // The Alps at the Last Glacial Maximum: 3,645 m today, 2,645 m at -120 m.
        assert!((snowline_m(46.5, -120.0) - 2645.0).abs() < 1e-9);
        // Never below sea level.
        assert_eq!(snowline_m(85.0, -120.0), 0.0);
        // The zonal rule takes the anomaly too: alpine 1,000 m lower at -120 m.
        assert_eq!(
            zonal_biome(45.0, 3000.0, 0.0, 0.0),
            BiomeClass::TemperateBroadleaf
        );
        assert_eq!(zonal_biome(45.0, 3000.0, 0.0, -120.0), BiomeClass::Alpine);
    }

    #[test]
    fn dryness_raises_the_snowline_inland_and_in_dry_climates() {
        // Near a coast with a humid class: nothing.
        assert_eq!(snowline_raise_m(None, 0.0), 0.0);
        assert_eq!(snowline_raise_m(Some(15), 100.0), 0.0);
        assert_eq!(snowline_raise_m(None, CONTINENTAL_FROM_KM), 0.0);
        // Continentality: linear from 300 to 1,500 km, then flat.
        assert!((snowline_raise_m(None, 900.0) - 500.0).abs() < 1e-9);
        assert_eq!(snowline_raise_m(None, CONTINENTAL_FULL_KM), 1000.0);
        assert_eq!(snowline_raise_m(None, 1.0e6), 1000.0);
        // The dry classes at a coast.
        for code in [4, 5, 6, 7] {
            assert_eq!(
                snowline_raise_m(Some(code), 0.0),
                DRY_KOPPEN_SNOWLINE_RAISE_M
            );
        }
        // The larger of the two, never the sum.
        assert_eq!(snowline_raise_m(Some(5), 2000.0), 1000.0);
        assert!((snowline_raise_m(Some(5), 900.0) - 1000.0).abs() < 1e-9);
        // Never lowers it, wherever it is.
        for code in [
            None,
            Some(0),
            Some(1),
            Some(5),
            Some(29),
            Some(30),
            Some(99),
        ] {
            for km in [-50.0, 0.0, 299.0, 301.0, 800.0, 1e6, f64::NAN] {
                let r = snowline_raise_m(code, km);
                assert!((0.0..=1000.0).contains(&r), "{code:?} {km}: {r}");
            }
        }
    }

    #[test]
    fn a_raised_snowline_still_drops_in_glacial_eras() {
        for lat in [0.0, 28.0, 46.5, 60.0] {
            for raise in [0.0, 400.0, 1000.0] {
                let today = snowline_with_raise_m(lat, 0.0, raise);
                assert!(
                    (today - (snowline_m(lat, 0.0) + raise)).abs() < 1e-9,
                    "{lat} {raise}"
                );
                let glacial = snowline_with_raise_m(lat, -120.0, raise);
                assert!((glacial - (today - 1000.0)).abs() < 1e-9, "{lat} {raise}");
            }
        }
        assert_eq!(
            snowline_with_raise_m(46.5, -50.0, 0.0),
            snowline_m(46.5, -50.0)
        );
    }

    #[test]
    fn sand_only_in_deserts() {
        for b in ALL_BIOMES {
            let want = if matches!(b, BiomeClass::HotDesert | BiomeClass::ColdDesert) {
                1.0
            } else {
                0.0
            };
            assert_eq!(sand_sea_weight(b), want, "{b:?}");
        }
    }

    #[test]
    fn exposure_table() {
        use BiomeClass::*;
        for b in ALL_BIOMES {
            let want = if b == IceCap { 0.0 } else { 1.0 };
            assert_eq!(
                rock_exposure(VegetationEra::Barren, b),
                want,
                "Barren {b:?}"
            );
        }
        let table = [
            (HotDesert, 1.0),
            (ColdDesert, 1.0),
            (Steppe, 0.8),
            (Mediterranean, 0.4),
            (Tundra, 0.35),
            (Alpine, 0.35),
            (MonsoonSavanna, 0.2),
            (TropicalRainforest, 0.0),
            (TemperateBroadleaf, 0.0),
            (TemperateRainforest, 0.0),
            (Boreal, 0.0),
            (IceCap, 0.0),
        ];
        assert_eq!(table.len(), ALL_BIOMES.len());
        for era in ALL_ERAS {
            if era == VegetationEra::Barren {
                continue;
            }
            for (b, want) in table {
                assert_eq!(rock_exposure(era, b), want, "{era:?} {b:?}");
            }
        }
        assert_eq!(rock_exposure(VegetationEra::Modern, Boreal), 0.0);
    }

    /// The Global Constraints' dryness table (M4 Task 3).
    #[test]
    fn dryness_of_every_biome() {
        use BiomeClass::*;
        let table = [
            (HotDesert, 1.0),
            (ColdDesert, 0.9),
            (Steppe, 0.8),
            (Mediterranean, 0.6),
            (MonsoonSavanna, 0.5),
            (Alpine, 0.3),
            (Tundra, 0.2),
            (TropicalRainforest, 0.0),
            (TemperateBroadleaf, 0.0),
            (TemperateRainforest, 0.0),
            (Boreal, 0.0),
            (IceCap, 0.0),
        ];
        assert_eq!(table.len(), ALL_BIOMES.len());
        for (b, want) in table {
            assert_eq!(dryness(b), want, "{b:?}");
        }
    }

    #[test]
    fn surface_bytes_decode_to_their_classes() {
        assert_eq!(BiomeClass::ALL, ALL_BIOMES);
        assert_eq!(VegetationEra::ALL, ALL_ERAS);
        for b in ALL_BIOMES {
            assert_eq!(BiomeClass::from_u8(b as u8), Some(b));
        }
        for e in ALL_ERAS {
            assert_eq!(VegetationEra::from_u8(e as u8), Some(e));
        }
        assert_eq!(BiomeClass::from_u8(12), None);
        assert_eq!(VegetationEra::from_u8(6), None);
    }

    fn climate(temp_c: f32, precip_mm: f32) -> Climate {
        Climate { precip_mm, temp_c }
    }

    #[test]
    fn whittaker_classes_known_climates() {
        use BiomeClass::*;
        for (t, p, want) in [
            (-8.0, 300.0, Tundra),
            (-2.0, 350.0, Tundra),
            (-2.0, 600.0, Boreal),
            (25.0, 100.0, HotDesert),
            (26.0, 2_500.0, TropicalRainforest),
            (15.0, 650.0, Mediterranean),
        ] {
            assert_eq!(whittaker_biome(climate(t, p)), want, "T {t} P {p}");
        }
        // Every row of the table, either side of its bounds (a bound belongs to the row above:
        // `T < 3` is false at 3).
        for (t, p, want) in [
            (-5.01, 5_000.0, Tundra),
            (-5.0, 249.0, ColdDesert),
            (2.99, 250.0, Tundra),
            (2.99, 449.0, Tundra),
            (2.99, 450.0, Boreal),
            (3.0, 249.0, ColdDesert),
            (11.99, 250.0, Steppe),
            (11.99, 499.0, Steppe),
            (3.0, 500.0, TemperateBroadleaf),
            (11.99, 1_499.0, TemperateBroadleaf),
            (11.99, 1_500.0, TemperateRainforest),
            (12.0, 249.0, ColdDesert),
            (15.99, 249.0, ColdDesert),
            (16.0, 249.0, HotDesert),
            (19.99, 0.0, HotDesert),
            (16.0, 250.0, Steppe),
            (19.99, 499.0, Steppe),
            (12.0, 500.0, Mediterranean),
            (19.99, 799.0, Mediterranean),
            (12.0, 800.0, TemperateBroadleaf),
            (19.99, 9_000.0, TemperateBroadleaf),
            (20.0, 249.0, HotDesert),
            (20.0, 250.0, Steppe),
            (30.0, 599.0, Steppe),
            (20.0, 600.0, MonsoonSavanna),
            (30.0, 1_499.0, MonsoonSavanna),
            (20.0, 1_500.0, TropicalRainforest),
        ] {
            assert_eq!(whittaker_biome(climate(t, p)), want, "T {t} P {p}");
        }
    }

    #[test]
    fn era_biome_keeps_today_where_the_climate_class_is_unchanged() {
        use BiomeClass::*;
        // Today's Köppen detail (Mediterranean in a Whittaker Steppe cell) survives an era whose
        // climate is another Steppe climate, and any era without a climate value.
        let (today, era) = (climate(14.0, 400.0), climate(13.0, 300.0));
        assert_eq!(whittaker_biome(today), Steppe);
        assert_eq!(whittaker_biome(era), Steppe);
        assert_eq!(
            era_biome(Mediterranean, Some(today), Some(era)),
            Mediterranean
        );
        let cold = climate(-10.0, 200.0);
        for (t, e) in [(Some(today), None), (None, None)] {
            assert_eq!(era_biome(Mediterranean, t, e), Mediterranean, "{t:?} {e:?}");
        }
        // Ice and the mountains' snow class are the snowline's and the ice data's, not the 1°
        // climate's: they stay whatever the era's class.
        for b in [IceCap, Alpine] {
            assert_eq!(era_biome(b, Some(today), Some(cold)), b);
        }
    }

    /// Ruling R4-2: an era's land with no today's climate within 5° (an exposed shelf far out)
    /// paints the era's own class, with no glacial adjustment.
    #[test]
    fn an_era_without_todays_climate_paints_the_eras_class() {
        use BiomeClass::*;
        for (era, want) in [
            (climate(-10.0, 200.0), Tundra),
            (climate(2.0, 600.0), Boreal),
            (climate(9.0, 900.0), TemperateBroadleaf),
        ] {
            assert_eq!(era_biome(Mediterranean, None, Some(era)), want, "{era:?}");
        }
        // Ice and alpine still stay.
        assert_eq!(era_biome(IceCap, None, Some(climate(9.0, 900.0))), IceCap);
    }

    /// Ruling R4-1: an era at least [`GLACIAL_COOLING_C`] colder than today loses its temperate
    /// and boreal forests, whatever the Whittaker classes say.
    #[test]
    fn a_glacial_era_turns_cold_forest_to_tundra() {
        use BiomeClass::*;
        // Both boreal by the table (T < 3, P >= 450), but 5 °C colder.
        let (today, era) = (climate(2.0, 600.0), climate(-3.0, 600.0));
        assert_eq!(whittaker_biome(today), Boreal);
        assert_eq!(whittaker_biome(era), Boreal);
        for b in [Boreal, TemperateBroadleaf, TemperateRainforest] {
            assert_eq!(era_biome(b, Some(today), Some(era)), Tundra, "{b:?}");
        }
    }

    #[test]
    fn a_glacial_era_turns_temperate_forest_to_steppe() {
        use BiomeClass::*;
        // Both broadleaf by the table, the era 5 °C colder but still at or above 3 °C.
        let (today, era) = (climate(12.0, 900.0), climate(7.0, 900.0));
        assert_eq!(whittaker_biome(today), TemperateBroadleaf);
        assert_eq!(whittaker_biome(era), TemperateBroadleaf);
        for b in [TemperateBroadleaf, TemperateRainforest, Boreal] {
            assert_eq!(era_biome(b, Some(today), Some(era)), Steppe, "{b:?}");
        }
        // The cut is the table's own 3 °C: exactly 3 is the steppe side.
        let era = climate(3.0, 900.0);
        assert_eq!(
            era_biome(TemperateBroadleaf, Some(climate(7.0, 900.0)), Some(era)),
            Steppe
        );
        let era = climate(2.99, 900.0);
        assert_eq!(
            era_biome(TemperateBroadleaf, Some(climate(7.0, 900.0)), Some(era)),
            Tundra
        );
    }

    #[test]
    fn a_mild_cooling_keeps_the_forest() {
        use BiomeClass::*;
        let today = climate(12.0, 900.0);
        // 3.9 °C colder: no glacial rule, the broadleaf class is unchanged.
        let era = climate(8.1, 900.0);
        assert_eq!(
            era_biome(TemperateBroadleaf, Some(today), Some(era)),
            TemperateBroadleaf
        );
        // Exactly 4 °C colder is glacial.
        let era = climate(8.0, 900.0);
        assert_eq!(
            era_biome(TemperateBroadleaf, Some(today), Some(era)),
            Steppe
        );
    }

    #[test]
    fn tropical_forest_is_not_glaciated() {
        use BiomeClass::*;
        // 6 °C colder, still tropical by the table: rainforest and savanna stay.
        let (today, era) = (climate(26.0, 2_500.0), climate(20.0, 2_500.0));
        assert_eq!(
            era_biome(TropicalRainforest, Some(today), Some(era)),
            TropicalRainforest
        );
        let (today, era) = (climate(27.0, 1_000.0), climate(21.0, 1_000.0));
        assert_eq!(
            era_biome(MonsoonSavanna, Some(today), Some(era)),
            MonsoonSavanna
        );
        // And no other class is touched by the rule: a cooled steppe stays steppe.
        let (today, era) = (climate(14.0, 400.0), climate(9.0, 400.0));
        assert_eq!(
            era_biome(Mediterranean, Some(today), Some(era)),
            Mediterranean
        );
    }

    #[test]
    fn era_biome_follows_the_era_where_it_changed() {
        use BiomeClass::*;
        // Central Europe today (8 °C, 650 mm: broadleaf) under the glacial maximum's -3 °C and
        // 350 mm: tundra, whatever today's Köppen detail.
        let (today, era) = (climate(8.0, 650.0), climate(-3.0, 350.0));
        for b in [TemperateBroadleaf, TemperateRainforest, Boreal, Steppe] {
            assert_eq!(era_biome(b, Some(today), Some(era)), Tundra, "{b:?}");
        }
        // The Sahara in the African Humid Period: hot desert to savanna.
        let (today, era) = (climate(26.0, 30.0), climate(25.0, 700.0));
        assert_eq!(era_biome(HotDesert, Some(today), Some(era)), MonsoonSavanna);
    }
}

/// The snowline's and the era biome's rules over generated inputs (the examples above pin the
/// bands and particular places).
#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;

    fn lat() -> impl Strategy<Value = f64> {
        prop_oneof![
            -90.0f64..=90.0,
            Just(0.0),
            Just(20.0),
            Just(-20.0),
            Just(90.0)
        ]
    }

    /// A sea-level anomaly (m): glacial lows to a little above today.
    fn anomaly() -> impl Strategy<Value = f64> {
        prop_oneof![-200.0f64..50.0, Just(0.0)]
    }

    fn biome() -> impl Strategy<Value = BiomeClass> {
        prop::sample::select(BiomeClass::ALL.to_vec())
    }

    fn climate() -> impl Strategy<Value = Climate> {
        (0.0f32..4_000.0, -30.0f32..35.0)
            .prop_map(|(precip_mm, temp_c)| Climate { precip_mm, temp_c })
    }

    proptest! {
        /// The snowline is never below sea level, the same in both hemispheres, no higher
        /// poleward, no lower for a drier place, and no higher for a lower sea, which lowers
        /// it by at most `MAX_GLACIAL_SNOWLINE_DROP_M`.
        #[test]
        fn the_snowline_falls_poleward_rises_with_dryness_and_drops_in_glacials(
            (a, b) in (lat(), lat()),
            (sa, sb) in (anomaly(), anomaly()),
            (ra, rb) in (0.0f64..2_000.0, 0.0f64..2_000.0),
        ) {
            let line = snowline_with_raise_m;
            prop_assert!(line(a, sa, ra) >= 0.0);
            prop_assert_eq!(line(a, sa, ra), line(-a, sa, ra));
            if a.abs() <= b.abs() {
                prop_assert!(line(a, sa, ra) >= line(b, sa, ra));
            }
            if ra <= rb {
                prop_assert!(line(a, sa, ra) <= line(a, sa, rb));
            }
            if sa <= sb {
                prop_assert!(line(a, sa, ra) <= line(a, sb, ra));
            }
            prop_assert!(line(a, sa, ra) >= line(a, 0.0, ra) - MAX_GLACIAL_SNOWLINE_DROP_M);
            prop_assert_eq!(snowline_m(a, sa), line(a, sa, 0.0));
        }

        /// Dryness raises the snowline by at most the larger of its two terms, by the full dry
        /// Köppen raise in a dry class, and never less farther from the coast.
        #[test]
        fn the_dryness_raise_is_bounded_and_grows_inland(
            koppen in prop::option::of(0u8..32),
            (near, far) in (0.0f64..3_000.0, 0.0f64..3_000.0),
        ) {
            let r = snowline_raise_m(koppen, near);
            prop_assert!((0.0..=DRY_KOPPEN_SNOWLINE_RAISE_M.max(CONTINENTAL_SNOWLINE_RAISE_M))
                .contains(&r));
            if matches!(koppen, Some(4..=7)) {
                prop_assert!(r >= DRY_KOPPEN_SNOWLINE_RAISE_M);
            }
            if near <= far {
                prop_assert!(r <= snowline_raise_m(koppen, far));
            }
            prop_assert_eq!(snowline_raise_m(koppen, f64::NAN), snowline_raise_m(koppen, 0.0));
        }

        /// Ground above the zonal rule's snowline is ice or alpine, and stays so when the sea
        /// falls.
        #[test]
        fn ground_above_the_snowline_stays_frozen_as_the_sea_falls(
            lat in lat(),
            elevation_m in -500.0f64..9_000.0,
            coast_km in 0.0f64..3_000.0,
            (higher, lower) in (anomaly(), anomaly()),
        ) {
            let (higher, lower) = (higher.max(lower), higher.min(lower));
            let frozen = |b| matches!(b, BiomeClass::IceCap | BiomeClass::Alpine);
            let raise = snowline_raise_m(None, coast_km);
            let above = elevation_m > snowline_with_raise_m(lat, higher, raise);
            prop_assert_eq!(above, frozen(zonal_biome(lat, elevation_m, coast_km, higher)));
            if above {
                prop_assert!(frozen(zonal_biome(lat, elevation_m, coast_km, lower)));
            }
        }

        /// An era whose climate is today's keeps today's biome; ice and alpine always stay;
        /// with no era climate the biome is today's.
        #[test]
        fn the_era_biome_changes_only_with_the_climate(b in biome(), c in climate(), e in climate()) {
            prop_assert_eq!(era_biome(b, Some(c), Some(c)), b);
            prop_assert_eq!(era_biome(b, Some(c), None), b);
            prop_assert_eq!(era_biome(b, None, None), b);
            if matches!(b, BiomeClass::IceCap | BiomeClass::Alpine) {
                prop_assert_eq!(era_biome(b, Some(c), Some(e)), b);
            }
        }
    }
}
