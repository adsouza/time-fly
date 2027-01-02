//! Settlements (M5 plan D7, Task 10): where people lived at an age, and what they built.
//!
//! - **Documented sites** ([`documented`], O15) come first: each one occupied at the age stands at
//!   its coordinates (moved at most [`DOCUMENTED_SHIFT_M`] off water or steep ground, or reported
//!   by [`covered_documented`]), its tier from its area. They skip the population and farming
//!   gates, the record outranking the model, but not the physical ones.
//! - **Lattice sites** ([`sites`]): an era-frame cube-face lattice of [`SITE_CELL_M`] cells with
//!   its own salt, the plants' face mapping. A cell holds a site where people lived (the arrival
//!   table), on dry, ice-free ground no steeper than [`MAX_SITE_SLOPE`] and above the flood
//!   margin (a farming site up to [`MAX_PLATFORM_M`] below it stands on a raised platform),
//!   clear of documented sites, with probability and tier from the population density.
//!   Before farming there are only camps. A site whose layout would come within [`SITE_GAP_M`]
//!   of a neighbouring cell's larger one stands down, so layouts never meet.
//! - **Chosen skylines** ([`skyline`]): a present-day city drawn on its own street grid from
//!   today's building heights (Manhattan), one site per district; lattice sites keep off it.
//! - **Recorded cities' districts** ([`fabric`]): each recorded city's footprint cut into
//!   districts of houses wall to wall in its style, one site each; lattice sites keep off it.
//! - **Layouts** ([`layout`]): a pure function of the site, in the site's own tangent frame, so
//!   overlapping regions agree on every footprint. The site's [`Setting`], read from the ground
//!   where it is placed, lines a lattice site up along the shore or bank of water nearby, the
//!   contour of a slope, or a valley or spur, and stretches it that way. [`fit_to_water`] then leaves out the
//!   buildings, path stretches and fields in drawn water, and drops a lattice site more than
//!   [`MAX_WET_SHARE`] of whose buildings would stand in it.
//! - **Reservation** ([`SettlementField`]): footprints and paths, with a margin, for plant
//!   placement to skip.
//!
//! Eligibility reads only inputs that are the same for every region at a place: the land-use
//! query, the era's hydrology and the region grid's heights, water and ice. It never reads the
//! regional dryness raise or the apron climate.

pub mod africa;
pub mod architecture;
mod atlas;
pub mod bathing;
pub mod caribbean;
pub mod chimneys;
pub mod china;
pub mod city;
pub mod city_names;
pub mod contact;
pub mod coverage;
pub mod dispatch;
pub mod documented;
pub mod europe;
pub mod families;
pub mod farm_work;
pub mod farms;
pub mod field;
pub mod foragers;
pub mod friaries;
pub mod frontier_town;
pub mod japan;
pub mod languages;
pub mod layout;
pub mod livestock_grid;
pub mod madagascar;
pub mod marinas;
pub mod markers;
pub mod maya;
pub mod model;
mod ohm;
pub mod oilfields;
pub mod outline;
pub mod pacific;
pub mod params;
pub mod power;
pub mod recorded;
pub mod sites;
pub mod skins;
pub mod solar;
pub mod south_asia;
pub mod southeast_asia;
pub mod steppe;
pub mod styles;
pub mod temple_town;
pub mod troughs;
pub mod variety;
pub mod wind;
pub mod world_parts;

#[cfg(test)]
mod agreement_tests;
#[cfg(test)]
mod tests;

use crate::culture::{Chronology, EntryKind, Regions};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, RenderDir};
use crate::hydrology::EraHydrology;
use crate::landuse::LandUseSample;
use crate::region::biome::BiomeClass;
use crate::region::grid::RegionGrid;
use crate::spatial::{LatticeCell, TileRect};

pub use crate::culture::hominins::Hominin;
pub use crate::deep_time::bce_age;
pub use dispatch::layout;
pub use documented::{DocumentedSite, SitesError, curated_sites, shipped_sites, sites_from_json};
pub use field::{SettlementField, SiteCarry};
pub use model::{
    Building, FieldPatch, FormId, HardStanding, Landing, Layout, MaterialId, OrientedRect, Path,
};
pub use params::*;
pub use sites::{
    SiteScan, WaterFit, add_landing, biome_at, climate_at, covered_documented, fit_to_water,
    layout_radius_m, setting_at, sites_in,
};
pub use styles::{style_at, style_for_culture};

/// A settlement's size class (D7's table).
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Tier {
    Camp,
    Hamlet,
    Village,
    MarketTown,
    Town,
}

/// The broad climate a site's shelters answer (Task 17): a kit family may give each its own
/// mesh, as foragers built hide tents on the steppe and tundra, pit houses where winters bite in
/// the temperate woods, and brush huts in the warm lands.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Climate {
    Cold,
    Temperate,
    Warm,
}

impl Climate {
    /// Every climate, in index order.
    pub const ALL: [Climate; 3] = [Climate::Cold, Climate::Temperate, Climate::Warm];

    /// The climate of `biome` (temperate where it is unknown).
    pub fn of(biome: Option<BiomeClass>) -> Climate {
        use BiomeClass::*;
        match biome {
            Some(Tundra | Boreal | IceCap | Alpine | ColdDesert | Steppe) => Climate::Cold,
            Some(TropicalRainforest | MonsoonSavanna | HotDesert | Mediterranean) => Climate::Warm,
            Some(TemperateBroadleaf | TemperateRainforest) | None => Climate::Temperate,
        }
    }

    /// Its name in `kits.json`.
    pub fn name(self) -> &'static str {
        match self {
            Climate::Cold => "cold",
            Climate::Temperate => "temperate",
            Climate::Warm => "warm",
        }
    }
}

/// A kit family (Task 12 fills them from `kits.json`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct KitId(pub u16);

/// The kit families: which kit a culture builds with, and the kit of each family id the
/// coverage table names ([`coverage`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Kits {
    pub default: KitId,
    by_culture: Vec<(String, KitId)>,
    by_family: Vec<(String, KitId)>,
}

impl Kits {
    /// One kit for every culture.
    pub fn single() -> Kits {
        Kits {
            default: KitId(0),
            by_culture: Vec::new(),
            by_family: Vec::new(),
        }
    }

    /// Kits by culture name, `default` for the rest.
    pub fn new(default: KitId, by_culture: Vec<(String, KitId)>) -> Kits {
        Kits {
            default,
            by_culture,
            by_family: Vec::new(),
        }
    }

    /// The same, with the kit of each family id (a family the table lacks takes the default).
    pub fn with_families(mut self, by_family: Vec<(String, KitId)>) -> Kits {
        self.by_family = by_family;
        self
    }

    /// The kit of the family `id` names (the default for one not built yet).
    pub fn for_family(&self, id: &str) -> KitId {
        self.by_family
            .iter()
            .find(|(name, _)| name == id)
            .map_or(self.default, |&(_, k)| k)
    }

    /// The kit of `culture` (the default for an unknown or missing one).
    pub fn for_culture(&self, culture: Option<&str>) -> KitId {
        culture
            .and_then(|c| self.by_culture.iter().find(|(name, _)| name == c))
            .map_or(self.default, |&(_, k)| k)
    }
}

/// Where a site comes from.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SiteOrigin {
    Lattice(LatticeCell),
    /// The index of a documented site in [`SiteInputs::documented`].
    Documented(usize),
    /// A district of a chosen skyline ([`city::skyline`]).
    Skyline(city::SkylineDistrict),
    /// A district of a recorded city's fabric ([`city::fabric`]).
    Fabric(city::FabricDistrict),
}

/// One settlement.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Site {
    pub origin: SiteOrigin,
    pub tier: Tier,
    pub kit: KitId,
    /// Its centre (unit, era frame).
    pub centre: RenderDir,
    /// For its layout.
    pub seed: u32,
    /// How many buildings its layout holds.
    pub buildings: u32,
    /// A chosen city: laid out on the Harappan cities' plan ([`city`]) until M6 gives each its
    /// own.
    pub city: bool,
    /// Whether people here farm (fields go round it).
    pub farming: bool,
    /// The top (m, the grid's heights) of the raised platform its buildings stand on: the flood
    /// margin, where the ground lies under it within the flood reach ([`MAX_PLATFORM_M`]);
    /// `None` on ground above it.
    pub platform_top_m: Option<f32>,
    /// How the ground round it shapes its layout.
    pub setting: Setting,
    /// How its culture lays it out.
    pub style: Style,
    /// How far (m) from its centre its field tracks may run: half the distance to the nearest
    /// neighbouring site, so two sites' tracks never cross ([`farms::fit_farm`]). `None` (no
    /// tracks) for a documented site, and for a lattice site from [`TRACKS_UNTIL_CE`] on.
    pub room_m: Option<f64>,
}

/// How a culture lays out its settlements (the styles the owner approved on 2026-12-03;
/// [`styles::style_for_culture`] picks one).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// The Harappan plan: streets in a grid near the cardinal directions with blocks of four
    /// courtyard houses (towns), or rows of plots along lanes (villages).
    Grid,
    /// Flat-roofed houses wall to wall in terraces two deep, narrow lanes between (the early
    /// farming villages of the Near East, Çatalhöyük, the pueblos).
    Packed,
    /// Long houses all turned the same way in loose rows along tracks (Linear Pottery, and the
    /// timber halls of northern Europe and the Pacific Northwest after it).
    Longhouses,
    /// Bark longhouses in loose rows, each turned a little its own way, inside a palisade of
    /// posts (the Iroquoian towns: the Haudenosaunee and the St Lawrence Iroquoians; Snow 1994).
    Stockade,
    /// Houses in rings round an open centre (Cucuteni–Trypillia, Bantu homesteads round the
    /// cattle pen, Amazonian and Caribbean villages, Yangshao).
    Ring,
    /// Mud-brick houses packed along crooked lanes on a rising mound, blocks turned a little
    /// each, the odd plot left open, a temple at the centre of a town (Mesopotamia, the Levant,
    /// Anatolia, Egypt, Iran and the Indus before the planned towns, and the Sahel after).
    Tell,
    /// Streets square to the compass in long blocks round an open agora (the planned Greek
    /// towns, Carthage, the Etruscans).
    Hippodamian,
    /// Square blocks square to the compass, the forum where the two main streets cross (the
    /// Roman camp town).
    Castrum,
    /// Large square wards on broad streets laid square to the compass, the palace just north
    /// of the centre (the Chinese capitals and those that followed them; walled by `walls`).
    Wards,
    /// House lots with yards round an open plaza, a stepped pyramid or platform mound on its
    /// north side (Mesoamerica, the Andes, the Mississippian towns).
    Plaza,
    /// Medieval Europe: villages along one street or round a green, market towns of narrow
    /// burgage plots on their streets with a market place and church off the main street.
    Medieval,
    /// The Islamic town: courtyard houses wall to wall on narrow, wandering lanes round the
    /// great mosque.
    Medina,
    /// The colonial grid on the compass: lots with detached gabled houses set back from wide
    /// streets, round a central square with its church or courthouse.
    Colonial,
    /// The modern town: dense blocks of three to six storeys wall to wall along the streets.
    Modern,
    /// The present-day town: low blocks of shops and flats at the centre and suburbs of detached
    /// houses with gardens round them. Only a city's own districts and skylines have towers
    /// ([`city`]).
    Metro,
    /// Round houses in rings round an open plaza, as [`Style::Ring`], with stone spheres set in
    /// a line across the plaza (the Diquís chiefdoms of southern Costa Rica, Finca 6).
    Spheres,
    /// Round houses each on its own level terrace walled in stone, in rows along the slope
    /// joined by stone paths (the Tairona towns of the Sierra Nevada de Santa Marta, Ciudad
    /// Perdida).
    Terraces,
    /// The lagoon city: small islands of houses wall to wall, each block turned its own way,
    /// its quays, squares and calli paved in stone (Venice; [`styles::PLACE_STYLES`]); the rii
    /// between them are its surveyed canals (`landmarks::canals`), which keep the houses off.
    Lagoon,
    /// The Tamil temple town: the temple in its court square to the compass, its gateway on
    /// the east, and rings of car streets round it lined with row houses wall to wall, the
    /// axial streets running out from the gates (the Cholas, Vijayanagara; [`temple_town`]).
    TempleTown,
    /// Madagascar's villages and towns: gabled houses each on its own plot along lanes, no
    /// courtyard blocks; in the highlands every house turned north–south with its door to the
    /// west, as Malagasy cosmology set it (Kus & Raharijaona 2000; [`madagascar`]).
    Malagasy,
    /// Southeast Asia's villages and towns: houses on piles (or on the ground in Vietnam and
    /// Java) each on its own plot among gardens, along the rivers, canals and shore; from 1850
    /// a town's centre of shophouses wall to wall ([`southeast_asia`]).
    Kampong,
    /// Africa south of the Sahara: homesteads of round houses and a granary round a swept
    /// yard, scattered on a loose lattice of lots among gardens, paths wandering between them
    /// ([`africa::homesteads`]).
    Homesteads,
    /// Japan from 1500: towns of *machiya* wall to wall along the streets on deep narrow lots,
    /// villages of *minka* each on its own plot among the paddies ([`japan`]).
    Machi,
    /// The American West's towns of timber: false-fronted stores and saloons on boardwalks along
    /// one wide main street, houses on lots behind ([`frontier_town`]).
    Frontier,
    /// No plan is known for the place and date ([`styles::style_rule_at`] has no rule): plain
    /// houses each on its own plot along lanes, never another culture's town.
    Plain,
}

/// How the ground round a site shapes its layout: read once, where the site is placed, from the
/// drawn ground in the site's own tangent frame ([`sites::setting_at`]), so the layout itself
/// still reads no ground (R18) and overlapping regions agree to their interpolation.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Setting {
    /// The yaw (radians, as [`OrientedRect`]'s) of the layout's long axis: along the shore or
    /// bank of the water nearby, else along the contour of a slope, else along a valley or a
    /// spur; `None` on open, level ground, where the site's seed turns it.
    pub axis_yaw: Option<f64>,
    /// How many times longer than wide the layout is (at least 1).
    pub stretch: f64,
}

impl Setting {
    /// Open, level ground: no axis, no stretch.
    pub const OPEN: Setting = Setting {
        axis_yaw: None,
        stretch: 1.0,
    };
}

/// What site placement reads. Every input is global, apart from the grid's heights, water and
/// ice, which overlapping regions share to their interpolation.
pub struct SiteInputs<'a> {
    pub grid: &'a RegionGrid,
    /// The era's hydrology, for bankfull depths; without it a default depth is taken.
    pub hydro: Option<&'a EraHydrology>,
    /// The land use at a place, at the grid's snapshot age ([`crate::landuse::sample`]).
    pub landuse: &'a dyn Fn(GeoDir) -> LandUseSample,
    pub kits: &'a Kits,
    pub documented: &'a [DocumentedSite],
    /// The age of the region's first farming entry, if any.
    pub first_farming: Option<YearsBp>,
}

impl SiteInputs<'_> {
    /// The age sites are placed at: the grid's snapshot.
    pub fn age(&self) -> YearsBp {
        self.grid.spec.snapshot
    }
}

/// A region-local square that site placement covers, as plant tiles are ([`TileRect`]).
pub type SiteTile = TileRect;

/// Crop and herd words that mark a chronology `Technology` entry as the start of farming, besides
/// any name containing "farming".
const FARMING_WORDS: [&str; 8] = [
    "barley", "corn", "crops", "millet", "rice", "sorghum", "squash", "wheat",
];

/// Whether a chronology entry starts farming where it captions.
fn starts_farming(kind: EntryKind, name: &str) -> bool {
    match kind {
        // The Saladoid chronology row marks the spread of horticultural settlements.
        EntryKind::Civilization => name.eq_ignore_ascii_case("saladoid"),
        EntryKind::Technology => {
            let name = name.to_lowercase();
            name.contains("farming") || FARMING_WORDS.contains(&name.as_str())
        }
        _ => false,
    }
}

/// When farming starts in each region that a farming entry captions over, for reading at many
/// places ([`FarmingStarts::at`]).
pub struct FarmingStarts<'a> {
    regions: &'a Regions,
    arctic: Option<crate::culture::RegionId>,
    /// Each region once, at its oldest entry, oldest first.
    starts: Vec<(crate::culture::RegionId, YearsBp)>,
}

impl<'a> FarmingStarts<'a> {
    pub fn new(chron: &Chronology, regions: &'a Regions) -> Self {
        let mut starts: Vec<(crate::culture::RegionId, YearsBp)> = Vec::new();
        // The chronology runs oldest first.
        for e in chron.entries() {
            if starts_farming(e.kind, &e.name)
                && let Some(r) = regions.id(&e.polygon)
                && !starts.iter().any(|s| s.0 == r)
            {
                starts.push((r, e.game_age));
            }
        }
        FarmingStarts {
            regions,
            arctic: regions.id("arctic"),
            starts,
        }
    }

    /// The age of the oldest farming entry captioned over a region containing `geo`, if any
    /// (D7's "the region's first farming entry"). Older ages there have only camps unless the
    /// land use shows cropland.
    pub fn at(&self, geo: GeoDir) -> Option<YearsBp> {
        if self.arctic.is_some_and(|r| self.regions.contains(r, geo)) {
            return None;
        }
        self.starts
            .iter()
            .find(|(r, _)| self.regions.contains(*r, geo))
            .map(|s| s.1)
    }
}

/// [`FarmingStarts::at`] one place.
pub fn first_farming(chron: &Chronology, regions: &Regions, geo: GeoDir) -> Option<YearsBp> {
    FarmingStarts::new(chron, regions).at(geo)
}

/// Boats moored by a village, a market town and a town.
pub const VILLAGE_BERTHS: u32 = 2;
pub const MARKET_TOWN_BERTHS: u32 = 4;
pub const TOWN_BERTHS: u32 = 6;
/// How many boats a settlement of `tier` moors.
pub fn berths_for(tier: Tier) -> u32 {
    match tier {
        Tier::Camp | Tier::Hamlet => 0,
        Tier::Village => VILLAGE_BERTHS,
        Tier::MarketTown => MARKET_TOWN_BERTHS,
        Tier::Town => TOWN_BERTHS,
    }
}

#[test]
fn villages_and_towns_moor_boats_camps_and_hamlets_none() {
    assert_eq!(berths_for(Tier::Camp), 0);
    assert_eq!(berths_for(Tier::Hamlet), 0);
    assert!(berths_for(Tier::Village) > 0);
    assert!(berths_for(Tier::MarketTown) > berths_for(Tier::Village));
    assert!(berths_for(Tier::Town) > berths_for(Tier::MarketTown));
}
