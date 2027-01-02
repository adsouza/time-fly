//! The settlement coverage table (M5 plan, Task 16): for each culture region and era band where
//! people lived, the kit family its settlements are built with.
//!
//! - **Combinations.** Every region of the shipped table × every [`EraBand`] in which the arrival
//!   table says people lived somewhere in the region ([`region_profile`]). The band before
//!   farming runs until the region's first farming entry or 4000 BCE, whichever is older; the
//!   band of early farming runs from that entry to 4000 BCE, and exists only where farming
//!   began before then. Foraging after 4000 BCE falls in the fixed bands.
//! - **Entries** ([`COVERAGE`]): a [`Cover::Family`] built for that place and time, a
//!   [`Cover::Fallback`] to the nearest family by climate and era, with the reason and a
//!   citation, or a recorded [`Cover::Gap`]. The families are Task 17's ([`KIT_FAMILIES`]).
//! - **Tiers.** A camp is always built from the camps family, whatever the band's entry: the
//!   entry is what a hamlet, village or town builds. In the band from 1500 CE, a market town or
//!   town where the style rules give modern blocks ([`super::styles::REGION_ERA_STYLES`]) builds
//!   from the modern family. From 1950 the villages of the timber-and-thatch rows build modern
//!   houses too ([`MODERN_VILLAGES_FROM`]).
//!
//! `docs/testing/m5/coverage.md` is the readable table, written from this one.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::culture::{Chronology, RegionId, Regions};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon, latlon_to_geo};
use crate::landuse::Arrival;

use super::styles::{style_cell, style_regions};
use super::{FarmingStarts, Style, Tier};

/// An era band of the coverage table (Task 16).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EraBand {
    /// Before the region's first farming entry, or 4000 BCE if that is sooner: foragers'
    /// camps. Foraging after 4000 BCE falls in the fixed bands.
    BeforeFarming,
    /// From the region's first farming entry to 4000 BCE.
    EarlyFarming,
    /// 4000 to 1000 BCE.
    Bce4000,
    /// 1000 BCE to 500 CE.
    Bce1000,
    /// 500 to 1500 CE.
    Ce500,
    /// 1500 CE to the present.
    Ce1500,
}

/// Game ages (years before 2026 CE) of the fixed band edges.
const BCE_4000: YearsBp = YearsBp(6025.0);
const BCE_1000: YearsBp = YearsBp(3025.0);
const CE_500: YearsBp = YearsBp(1526.0);
const CE_1500: YearsBp = YearsBp(526.0);

impl EraBand {
    /// Every band, oldest first.
    pub const ALL: [EraBand; 6] = [
        EraBand::BeforeFarming,
        EraBand::EarlyFarming,
        EraBand::Bce4000,
        EraBand::Bce1000,
        EraBand::Ce500,
        EraBand::Ce1500,
    ];

    /// The band holding `age` in a region whose first farming entry is `first_farming`: before
    /// farming until it (and until 4000 BCE), early farming from it to 4000 BCE, then the
    /// fixed bands, which hold any foraging after 4000 BCE too.
    pub fn at(age: YearsBp, first_farming: Option<YearsBp>) -> EraBand {
        if age > BCE_4000 {
            return match first_farming {
                Some(f) if age <= f => EraBand::EarlyFarming,
                _ => EraBand::BeforeFarming,
            };
        }
        if age > BCE_1000 {
            EraBand::Bce4000
        } else if age > CE_500 {
            EraBand::Bce1000
        } else if age > CE_1500 {
            EraBand::Ce500
        } else {
            EraBand::Ce1500
        }
    }

    /// The band's heading in the readable table.
    pub fn label(self) -> &'static str {
        match self {
            EraBand::BeforeFarming => "before farming",
            EraBand::EarlyFarming => "early farming",
            EraBand::Bce4000 => "4000–1000 BCE",
            EraBand::Bce1000 => "1000 BCE–500 CE",
            EraBand::Ce500 => "500–1500 CE",
            EraBand::Ce1500 => "1500 CE–present",
        }
    }

    /// The band's (oldest, youngest) game ages in a region whose first farming entry is
    /// `first_farming`; `None` when the band doesn't exist there (no early farming before
    /// 4000 BCE).
    pub fn ages(self, first_farming: Option<YearsBp>) -> Option<(f64, f64)> {
        let farming = first_farming.map(|f| f.0);
        match self {
            EraBand::BeforeFarming => Some((f64::INFINITY, farming.unwrap_or(0.0).max(BCE_4000.0))),
            EraBand::EarlyFarming => farming.filter(|&f| f > BCE_4000.0).map(|f| (f, BCE_4000.0)),
            EraBand::Bce4000 => Some((BCE_4000.0, BCE_1000.0)),
            EraBand::Bce1000 => Some((BCE_1000.0, CE_500.0)),
            EraBand::Ce500 => Some((CE_500.0, CE_1500.0)),
            EraBand::Ce1500 => Some((CE_1500.0, 0.0)),
        }
    }
}

/// What a region and band's settlements are built with.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Cover {
    /// A family built for this place and time.
    Family(&'static str),
    /// The nearest family by climate and era, standing in; the row's note says why, and
    /// `source` is the citation.
    Fallback {
        family: &'static str,
        source: &'static str,
    },
    /// No family fits yet; the reason.
    Gap { reason: &'static str },
}

impl Cover {
    /// The family the settlements are built with (`None` for a gap).
    pub fn family(self) -> Option<&'static str> {
        match self {
            Cover::Family(f) | Cover::Fallback { family: f, .. } => Some(f),
            Cover::Gap { .. } => None,
        }
    }
}

/// One row: a region, a band, its cover, and what the archaeology says was built there.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CoverageRow {
    pub region: &'static str,
    pub band: EraBand,
    pub cover: Cover,
    pub note: &'static str,
}

/// The kit families (Task 17's list, in build order, with the Indus family of Task 12): id and
/// name.
pub const KIT_FAMILIES: &[(&str, &str)] = &[
    ("indus", "Harappan baked and mud brick"),
    ("camps", "Pre-farming camps"),
    (
        "near-east-mud-brick",
        "Mesopotamian and Levantine mud brick",
    ),
    ("mediterranean-stone", "Mediterranean stone"),
    (
        "ottoman-timber",
        "Ottoman timber-framed upper storeys (ahşap) under tile",
    ),
    ("european-timber", "Temperate European timber and thatch"),
    (
        "georgian-brick",
        "Brick terraces of Britain and its settlers",
    ),
    (
        "canal-brick",
        "Gabled brick of the Low Countries and the Baltic",
    ),
    (
        "european-town",
        "European town houses of stone, render and timber",
    ),
    ("egyptian-mud-brick", "Egyptian riverside mud brick"),
    ("chinese-earth-timber", "Chinese rammed earth and timber"),
    ("african-round-house", "Sub-Saharan thatch round houses"),
    (
        "american-adobe-stone",
        "Mesoamerican and Andean adobe and stone",
    ),
    (
        "north-american",
        "North American longhouse, pueblo and earth lodge",
    ),
    ("steppe-yurt", "Steppe yurts"),
    ("asian-stilts", "South and Southeast Asian timber on stilts"),
    ("pacific-islands", "Pacific islands"),
    ("pacific-villages", "Pacific island villages after 1900"),
    ("pacific-colonial", "Pacific colonial weatherboard and iron"),
    ("frontier-timber", "American West boards and false fronts"),
    ("caribbean-timber", "Caribbean timber, thatch and iron"),
    ("northern-arctic", "Northern and Arctic forms"),
    ("modern", "Modern towns"),
    ("chibchan", "Chibchan stone, cane and thatch"),
    ("metro", "Present-day towns"),
    ("metro-dense", "Present-day dense cities"),
    ("venetian-plaster", "Venice's plastered houses"),
    ("malagasy-highland", "Malagasy highland earth and timber"),
    ("malagasy-highland-brick", "Malagasy highland brick"),
    ("malagasy-east", "Malagasy east coast palm on piles"),
    ("malagasy-west", "Malagasy west and south cob and planks"),
    (
        "southeast-asian-ground",
        "Southeast Asian houses on the ground",
    ),
    (
        "southeast-asian-town",
        "Southeast Asian shophouse towns on piles",
    ),
    (
        "southeast-asian-town-ground",
        "Southeast Asian shophouse towns on the ground",
    ),
    ("african-homestead", "African homesteads of round houses"),
    ("ethiopian-highland", "Ethiopian highland tukuls"),
    (
        "african-forest",
        "African forest houses under gabled thatch",
    ),
    ("russian-izba", "Russian log houses"),
    (
        "east-slavic-khata",
        "Whitewashed houses of the forest-steppe and steppe",
    ),
    ("japanese-timber", "Japanese machiya and minka"),
    (
        "eastern-woodlands",
        "Eastern Woodlands bark longhouses and wigwams",
    ),
    ("plains", "Plains earth lodges and tipis"),
    ("northwest-plank", "Northwest Coast cedar plank houses"),
    ("pueblo", "Pueblo masonry room blocks"),
    ("tropical-lowlands", "Caribbean palm and thatch houses"),
    (
        "lowland-longhouse",
        "Lowland South American communal houses",
    ),
    ("mapuche-ruka", "Mapuche ruka"),
    ("south-asian-brick", "South Asian brick, tile and iron"),
    (
        "south-asian-brick-wet",
        "South Asian brick, tile and iron, thatched kutcha",
    ),
    (
        "south-asian-village",
        "South Asian mud, thatch and country tile",
    ),
];

/// Where and when people lived in a region: the oldest arrival over its ground, and its first
/// farming entry.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RegionProfile {
    /// The oldest age at which the arrival table has people somewhere in the region.
    pub arrival: Option<YearsBp>,
    /// The oldest farming entry captioned over any of its ground ([`FarmingStarts`]).
    pub first_farming: Option<YearsBp>,
}

impl RegionProfile {
    /// The bands in which people lived in the region, oldest first.
    pub fn inhabited_bands(&self) -> Vec<EraBand> {
        let Some(arrival) = self.arrival else {
            return Vec::new();
        };
        EraBand::ALL
            .into_iter()
            .filter(|b| {
                b.ages(self.first_farming)
                    .is_some_and(|(_, young)| arrival.0 > young)
            })
            .collect()
    }
}

/// Sample points over a region (lat, lon in degrees): its polygons' vertices, and a grid inside
/// them, finer for a small region.
pub struct RegionSamples {
    pub vertices: Vec<(f64, f64)>,
    pub interior: Vec<(f64, f64)>,
}

/// The region's [`RegionSamples`].
pub fn region_samples(regions: &Regions, region: RegionId) -> RegionSamples {
    use crate::geo::geo_to_latlon;
    let r = regions.get(region);
    let step = (regions.area_km2(region).sqrt() / 111.0 / 10.0).clamp(0.25, 1.0);
    let mut out = RegionSamples {
        vertices: Vec::new(),
        interior: Vec::new(),
    };
    for poly in &r.polygons {
        let verts: Vec<(f64, f64)> = poly
            .vertices()
            .iter()
            .map(|v| geo_to_latlon(crate::geo::GeoDir(*v)))
            .collect();
        out.vertices.extend(verts.iter().copied());
        let (mut s, mut n, mut w, mut e) = (90.0f64, -90.0f64, 180.0f64, -180.0f64);
        for &(lat, lon) in &verts {
            s = s.min(lat);
            n = n.max(lat);
            w = w.min(lon);
            e = e.max(lon);
        }
        let before = out.interior.len();
        let mut lat = (s / step).floor() * step + step / 2.0;
        while lat < n {
            let mut lon = (w / step).floor() * step + step / 2.0;
            while lon < e {
                if poly.contains(latlon_to_geo(lat, lon)) {
                    out.interior.push((lat, lon));
                }
                lon += step;
            }
            lat += step;
        }
        if out.interior.len() == before {
            let (lat, lon) = ((s + n) / 2.0, (w + e) / 2.0);
            if poly.contains(latlon_to_geo(lat, lon)) {
                out.interior.push((lat, lon));
            }
        }
    }
    out
}

/// The region's [`RegionProfile`]: the arrival table at all its samples (a small island may hold
/// no grid point), the chronology's farming at its interior ones (a border vertex would take
/// the neighbour's).
pub fn region_profile(
    chron: &Chronology,
    regions: &Regions,
    arrival: &Arrival,
    region: RegionId,
) -> RegionProfile {
    let mut profile = RegionProfile {
        arrival: None,
        first_farming: None,
    };
    let older = |a: Option<YearsBp>, b: Option<YearsBp>| match (a, b) {
        (Some(x), Some(y)) => Some(if y.0 > x.0 { y } else { x }),
        (x, None) => x,
        (None, y) => y,
    };
    let samples = region_samples(regions, region);
    for &(lat, lon) in samples.vertices.iter().chain(&samples.interior) {
        let geo = latlon_to_geo(lat, lon);
        profile.arrival = older(profile.arrival, arrival.landmass_at(geo).map(|m| m.age));
    }
    let farm = if samples.interior.is_empty() {
        &samples.vertices
    } else {
        &samples.interior
    };
    let farming = FarmingStarts::new(chron, regions);
    for &(lat, lon) in farm {
        profile.first_farming = older(profile.first_farming, farming.at(latlon_to_geo(lat, lon)));
    }
    profile
}

/// The shipped regions' profiles, in the regions table's order, worked out once.
pub fn shipped_profiles() -> &'static [RegionProfile] {
    static PROFILES: OnceLock<Vec<RegionProfile>> = OnceLock::new();
    PROFILES.get_or_init(|| {
        let (chron, regions, arrival) = (
            Chronology::shipped(),
            Regions::shipped(),
            Arrival::shipped(),
        );
        (0..regions.all().len())
            .map(|i| {
                let id = regions.id(&regions.all()[i].id).expect("a shipped region");
                region_profile(chron, regions, arrival, id)
            })
            .collect()
    })
}

/// The kit family a site of `tier` and `style` at `geo` and `age` builds with: camps for a
/// camp, unless its row (or, while its people still build there, its contact area: see
/// [`super::contact`]) names one of the [`CAMP_FAMILIES`]; a native contact area's family in
/// place of a colonial row's; from 1000 BCE South Asia's villages of mud, thatch and country
/// tile, and from 1858 its brick, in place of the Indus family ([`super::south_asia`]); the modern family for a market town or town in modern blocks from 1500 CE (the present-day family for one in [`Style::Metro`]); else the
/// coverage row of the smallest region holding the centre of the site's
/// [`STYLE_CELL_DEG`](super::styles::STYLE_CELL_DEG) cell (or, off a simplified shore, its
/// coarser cell's, or the nearest settled region's: `styles::style_regions`) that has one for
/// its band; camps where no region does. From 1500 the towns of Europe and its settlers' lands
/// build their own houses ([`super::europe`]).
pub fn family_at(geo: GeoDir, age: YearsBp, tier: Tier, style: Style) -> &'static str {
    let row = regional_family(geo, age, tier, style);
    if matches!(tier, Tier::MarketTown | Tier::Town) {
        super::families::europe::family_for(row, geo, age, style)
    } else {
        row
    }
}

/// [`family_at`] before Europe's towns take their own houses' ([`super::europe`]).
fn regional_family(geo: GeoDir, age: YearsBp, tier: Tier, style: Style) -> &'static str {
    if style == Style::Frontier {
        return super::families::frontier_town::FAMILY;
    }
    if tier == Tier::Camp {
        let row = row_family(geo, age);
        if MODERN_VILLAGE_ROWS.contains(&row) && age <= MODERN_VILLAGES_FROM {
            return if age <= super::styles::METRO_FROM {
                "metro"
            } else {
                "modern"
            };
        }
        if let Some(native) = super::contact::native_family(geo, age, row)
            && CAMP_FAMILIES.contains(&native)
        {
            return native;
        }
        return if CAMP_FAMILIES.contains(&row) {
            row
        } else {
            "camps"
        };
    }
    if matches!(style, Style::Modern | Style::Metro)
        && matches!(tier, Tier::MarketTown | Tier::Town)
        && EraBand::at(age, None) == EraBand::Ce1500
    {
        return if style == Style::Metro {
            "metro"
        } else {
            "modern"
        };
    }
    let row = super::families::south_asia::family_for(row_family(geo, age), geo, age);
    let row = super::families::madagascar::family_for(row, geo, age);
    let row = super::families::southeast_asia::family_for(row, geo, age);
    let row = super::families::africa::family_for(row, geo);
    let row = place_family(row, geo, age);
    let row = super::families::steppe::family_for(row, geo, age);
    let row = super::families::pacific::family_for(row, geo, age, style);
    let town = matches!(tier, Tier::MarketTown | Tier::Town);
    let row = african_savanna_village(row, geo, town);
    let row = super::families::caribbean::family_for(row, geo, style, town);
    // Spanish colonial towns in Central Mexico, Mesoamerica and the Andes built whitewashed
    // masonry and tile roofs round the plaza, while pre-1521, Nahua plaza towns and rural
    // villages keep adobe and stone.
    let row = match row {
        "american-adobe-stone" | "african-homestead" | "african-forest"
            if style == Style::Colonial && town =>
        {
            "mediterranean-stone"
        }
        // The settlers' own towns beside the native villages (Portland, Salt Lake City).
        "north-american" if style == Style::Colonial && town => "european-timber",
        _ => row,
    };
    if let Some(native) = super::contact::native_family(geo, age, row) {
        return native;
    }
    if MODERN_VILLAGE_ROWS.contains(&row) && age <= MODERN_VILLAGES_FROM {
        return if age <= super::styles::METRO_FROM {
            "metro"
        } else {
            "modern"
        };
    }
    row
}

/// Rural villages south of the Sahara's mud-brick town belt build round houses of mud or wattle
/// and daub under conical thatch (Oliver 1997; Denyer 1978), while towns (Sennar, Timbuktu,
/// Djenné, Gao, Kano, Bornu) and Mali's Niger-bend flat-roofed *banco* zone keep mud brick.
fn african_savanna_village(row: &'static str, geo: GeoDir, town: bool) -> &'static str {
    if town {
        return row;
    }
    let (lat, lon) = geo_to_latlon(geo);
    let south_sudan =
        row == "egyptian-mud-brick" && (2.0..14.5).contains(&lat) && (22.0..=36.0).contains(&lon);
    let savanna_sahel = row == "near-east-mud-brick"
        && (10.0..14.5).contains(&lat)
        && ((-17.5..-10.0).contains(&lon) || (-2.0..=22.0).contains(&lon));
    if south_sudan || savanna_sahel {
        "african-homestead"
    } else {
        row
    }
}

/// Places whose houses differ from their region's row: name, the row replaced, latitude and
/// longitude ranges, `[from, until)` calendar years, family.
type PlaceFamily = (
    &'static str,
    &'static str,
    [f64; 2],
    [f64; 2],
    [f64; 2],
    &'static str,
);

/// - The Mediterranean south, which built in stone and tile while the row Europe shares builds
///   in timber and thatch: Iberia, Languedoc and Provence, the Dalmatian coast, Greece and
///   Epirus, and the shores of Sicily and Campania that Italy's simplified outline leaves out.
/// - The Greek cities on the Kerch strait, until the Huns.
/// - The Island of Mozambique, Swahili coral stone then Portuguese.
/// - Hohhot and Baotou, walled Chinese brick towns on the steppe's edge from Altan Khan's Köke
///   Qota (1575).
/// - Acoma, Taos and their neighbours, still in their pueblos after the Spanish came, and the
///   adobe of northern Mexico.
const PLACE_FAMILIES: &[PlaceFamily] = &[
    (
        "Iberia",
        TIMBER_ROW,
        [35.9, 43.1],
        [-9.7, 0.0],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Aragon and Catalonia",
        TIMBER_ROW,
        [38.0, 42.7],
        [0.0, 4.5],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Toulouse",
        TIMBER_ROW,
        [42.7, 44.1],
        [1.0, 2.5],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Languedoc and Provence",
        TIMBER_ROW,
        [42.3, 44.3],
        [2.5, 7.7],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Italy's shores",
        TIMBER_ROW,
        [35.0, 42.5],
        [8.0, 18.6],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Dalmatia",
        TIMBER_ROW,
        [42.5, 44.9],
        [14.8, 16.6],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Ragusa",
        TIMBER_ROW,
        [41.8, 43.0],
        [16.6, 19.2],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Greece and Epirus",
        TIMBER_ROW,
        [34.0, 41.3],
        [19.0, 29.0],
        STONE_AGES,
        STONE_ROW,
    ),
    (
        "Kerch strait",
        TIMBER_ROW,
        [44.4, 45.8],
        [33.0, 37.9],
        [-600.0, 375.0],
        STONE_ROW,
    ),
    (
        "Island of Mozambique",
        "african-homestead",
        [-15.1, -14.95],
        [40.65, 40.8],
        [1000.0, f64::INFINITY],
        "mediterranean-stone",
    ),
    (
        "The pueblos",
        "north-american",
        [34.7, 37.0],
        [-108.9, -105.3],
        [1500.0, f64::INFINITY],
        "pueblo",
    ),
    (
        "Chihuahua and Sonora",
        "north-american",
        [22.0, 31.3],
        [-116.0, -104.5],
        [1550.0, f64::INFINITY],
        "american-adobe-stone",
    ),
    (
        "Hohhot and Baotou",
        "steppe-yurt",
        [40.4, 41.0],
        [109.5, 112.0],
        [1575.0, f64::INFINITY],
        "chinese-earth-timber",
    ),
];
const TIMBER_ROW: &str = "european-timber";
const STONE_ROW: &str = "mediterranean-stone";
/// From the Bronze Age's stone villages on.
const STONE_AGES: [f64; 2] = [-2000.0, f64::INFINITY];

/// The [`PLACE_FAMILIES`] family at `geo` and `age` in place of the row's `row`.
fn place_family(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
    let ((lat, lon), year) = (geo_to_latlon(geo), age.date());
    PLACE_FAMILIES
        .iter()
        .find(|&&(_, from_row, la, lo, [from, until], _)| {
            row == from_row
                && (la[0]..=la[1]).contains(&lat)
                && (lo[0]..=lo[1]).contains(&lon)
                && year >= YearCe(from)
                && year < YearCe(until)
        })
        .map_or(row, |&(.., family)| family)
}

/// From 1950 (game years before present), when the timber-and-thatch family's era ends, a
/// hamlet or village (any site the town rule above leaves) whose row builds with one of
/// [`MODERN_VILLAGE_ROWS`] builds modern houses
/// instead: the modern family's porch houses, and from
/// [`METRO_FROM`](super::styles::METRO_FROM) the present-day family's suburban houses in their
/// gardens (owner's Natick bug shot, 2026-12-06: present-day Massachusetts drawn as thatched
/// cottages of wattle and daub).
pub const MODERN_VILLAGES_FROM: YearsBp = YearsBp(76.0);

/// The rows whose villages build modern houses from [`MODERN_VILLAGES_FROM`]: Europe, North
/// America, Australia, southern Chile and northern Eurasia, where houses of brick and frame
/// under tile, slate or shingle had replaced thatched cottages by then, and the Arctic, where
/// post-war towns replaced sod houses and tents from 1950. Elsewhere rural building keeps its own
/// family.
pub const MODERN_VILLAGE_ROWS: [&str; 2] = ["european-timber", "northern-arctic"];

/// The families whose people live in camps: a camp in a band one of these names builds with
/// it (the herders' yurts, the Arctic's tents and winter houses, the Plains' and Pampas'
/// tipis and toldos), not the foragers' camps.
pub const CAMP_FAMILIES: [&str; 3] = ["steppe-yurt", "northern-arctic", "plains"];

/// The family the coverage row at `geo` and `age` names (the smallest region holding the
/// site's cell with a row for its band), camps where none does.
fn row_family(geo: GeoDir, age: YearsBp) -> &'static str {
    row_rule(geo, age).unwrap_or("camps")
}

/// The row's family by the cell and the age's bits.
type FamilyCache = HashMap<(i32, i32, u64), Option<&'static str>>;

/// [`row_family`]'s row, or `None` where no region holding `geo` has one that names a family.
pub(super) fn row_rule(geo: GeoDir, age: YearsBp) -> Option<&'static str> {
    thread_local! {
        static CACHE: RefCell<FamilyCache> = RefCell::new(HashMap::new());
    }
    let cell = style_cell(geo);
    let key = (cell.0, cell.1, age.0.to_bits());
    if let Some(f) = CACHE.with(|c| c.borrow().get(&key).copied()) {
        return f;
    }
    let regions = Regions::shipped();
    let profiles = shipped_profiles();
    let (_, mut holding) = style_regions(regions, cell);
    holding.sort_by(|&a, &b| regions.area_km2(a).total_cmp(&regions.area_km2(b)));
    let island = holding
        .iter()
        .any(|&r| regions.get(r).id == "greater-antilles");
    let family = holding.into_iter().find_map(|r| {
        let band = EraBand::at(age, profiles[r.0].first_farming);
        coverage(&regions.get(r).id, band).and_then(|row| row.cover.family())
    });
    let family = if island && family == Some("lowland-longhouse") {
        Some("tropical-lowlands")
    } else {
        family
    };
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= 4096 {
            c.clear();
        }
        c.insert(key, family);
    });
    family
}

/// The row for `region` and `band`, if the table has one.
pub fn coverage(region: &str, band: EraBand) -> Option<&'static CoverageRow> {
    COVERAGE
        .iter()
        .find(|r| r.region == region && r.band == band)
}

// The citations the fallbacks lean on.
const PHILLIPSON_AKSUM: &str = "Phillipson, D. W. (2012). Foundations of an African Civilisation: Aksum and the Northern Horn, 1000 BC–AD 1300. James Currey.";
const OLIVER: &str = "Oliver, P. (ed.) (1997). Encyclopedia of Vernacular Architecture of the World. Cambridge University Press.";
const EDWARDS: &str =
    "Edwards, D. N. (2004). The Nubian Past: An Archaeology of the Sudan. Routledge.";
const HODDER: &str = "Hodder, I. (2006). The Leopard's Tale: Revealing the Mysteries of Çatalhöyük. Thames & Hudson.";
const POSSEHL: &str =
    "Possehl, G. L. (2002). The Indus Civilization: A Contemporary Perspective. AltaMira Press.";
const ALLCHIN: &str = "Allchin, F. R. (1995). The Archaeology of Early Historic South Asia. Cambridge University Press.";
const BIANCA: &str =
    "Bianca, S. (2000). Urban Form in the Arab World: Past and Present. Thames & Hudson.";
const MCINTOSH: &str = "McIntosh, S. K. (ed.) (1995). Excavations at Jenné-Jeno, Hambarketolo, and Kaniana (Inland Niger Delta, Mali). University of California Press.";
const HARRIS: &str = "Harris, D. R. (2010). Origins of Agriculture in Western Central Asia. University of Pennsylvania Museum.";
const MAGEE: &str =
    "Magee, P. (2014). The Archaeology of Prehistoric Arabia. Cambridge University Press.";
const STEINHARDT: &str =
    "Steinhardt, N. S. (1990). Chinese Imperial City Planning. University of Hawai'i Press.";
const NELSON: &str = "Nelson, S. M. (1993). The Archaeology of Korea. Cambridge University Press.";
const BELLWOOD: &str = "Bellwood, P. (1997). Prehistory of the Indo-Malaysian Archipelago (rev. ed.). University of Hawai'i Press.";
const ROUSE: &str = "Rouse, I. (1992). The Tainos: Rise and Decline of the People Who Greeted Columbus. Yale University Press.";
const HORTON: &str = "Horton, M. & Middleton, J. (2000). The Swahili: The Social Landscape of a Mercantile Society. Blackwell.";
const DILLEHAY: &str = "Dillehay, T. D. (2007). Monuments, Empires, and Resistance: The Araucanian Polity and Ritual Narratives. Cambridge University Press.";
const COOKE: &str = "Cooke, R. (2005). Prehistory of Native Americans on the Central American land bridge. Journal of Archaeological Research 13, 129–187.";

/// The works the rows' notes cite by author and year.
pub const NOTE_REFERENCES: &[&str] = &[
    ROUSE,
    "Ames, K. M. & Maschner, H. D. G. (1999). Peoples of the Northwest Coast: Their Archaeology and Prehistory. Thames & Hudson.",
    "Anthony, D. W. (2007). The Horse, the Wheel, and Language. Princeton University Press.",
    "Bickle, P. & Whittle, A. (eds.) (2013). The First Farmers of Central Europe. Oxbow Books.",
    "Broodbank, C. (2013). The Making of the Middle Sea. Thames & Hudson.",
    "Evans, S. T. (2013). Ancient Mexico and Central America: Archaeology and Culture History (3rd ed.). Thames & Hudson.",
    "Habu, J. (2004). Ancient Jomon of Japan. Cambridge University Press.",
    "Higham, C. (2002). Early Cultures of Mainland Southeast Asia. River Books.",
    "Huffman, T. N. (2001). The Central Cattle Pattern and interpreting the past. Southern African Humanities 13, 19–35.",
    "Kemp, B. J. (2006). Ancient Egypt: Anatomy of a Civilization (2nd ed.). Routledge.",
    "Kenoyer, J. M. (1998). Ancient Cities of the Indus Valley Civilization. Oxford University Press.",
    "Kirch, P. V. (2000). On the Road of the Winds: An Archaeological History of the Pacific Islands. University of California Press.",
    "Liu, L. & Chen, X. (2012). The Archaeology of China. Cambridge University Press.",
    "McGhee, R. (1996). Ancient People of the Arctic. UBC Press.",
    "McIntosh, S. K. (ed.) (1995). Excavations at Jenné-Jeno, Hambarketolo, and Kaniana (Inland Niger Delta, Mali). University of California Press.",
    "Memmott, P. (2007). Gunyah, Goondie and Wurley: The Aboriginal Architecture of Australia. University of Queensland Press.",
    "Moseley, M. E. (2001). The Incas and Their Ancestors (rev. ed.). Thames & Hudson.",
    "Nabokov, P. & Easton, R. (1989). Native American Architecture. Oxford University Press.",
    "Nelson, S. M. (1993). The Archaeology of Korea. Cambridge University Press.",
    "Phillipson, D. W. (2005). African Archaeology (3rd ed.). Cambridge University Press.",
    "Vansina, J. (1990). Paths in the Rainforests. University of Wisconsin Press.",
];

macro_rules! fam {
    ($region:literal, $band:ident, $family:literal, $note:literal) => {
        CoverageRow {
            region: $region,
            band: EraBand::$band,
            cover: Cover::Family($family),
            note: $note,
        }
    };
}

macro_rules! fallback {
    ($region:literal, $band:ident, $family:literal, $source:expr, $note:literal) => {
        CoverageRow {
            region: $region,
            band: EraBand::$band,
            cover: Cover::Fallback {
                family: $family,
                source: $source,
            },
            note: $note,
        }
    };
}

/// The coverage table (Task 16), by region in the regions table's order, oldest band first.
/// Every inhabited combination has a row and every row is inhabited (`coverage_tests`).
pub const COVERAGE: &[CoverageRow] = &[
    // Nile–Sahara: Sudan and Lower Nubia.
    fam!(
        "nilo-saharan",
        BeforeFarming,
        "camps",
        "Foragers and fishers of the Nile and the green Sahara (Early Khartoum)."
    ),
    fallback!(
        "nilo-saharan",
        EarlyFarming,
        "african-round-house",
        EDWARDS,
        "Neolithic Sudan's herders (Kadero, Esh Shaheinab) lived in round huts of posts, reed and mats."
    ),
    fallback!(
        "nilo-saharan",
        Bce4000,
        "egyptian-mud-brick",
        EDWARDS,
        "Kerma's town of mud-brick houses and round huts round the Western Deffufa; A- and C-Group villages in Lower Nubia."
    ),
    fallback!(
        "nilo-saharan",
        Bce1000,
        "egyptian-mud-brick",
        EDWARDS,
        "Napata and Meroë: mud-brick and red-brick towns with Egyptian-style temples."
    ),
    fallback!(
        "nilo-saharan",
        Ce500,
        "egyptian-mud-brick",
        EDWARDS,
        "Christian Nubia (Makuria, Old Dongola): vaulted mud-brick houses."
    ),
    fallback!(
        "nilo-saharan",
        Ce1500,
        "egyptian-mud-brick",
        OLIVER,
        "The Funj towns (Sennar) and Nile villages of flat-roofed mud brick; the tukul round huts south of Khartoum are left to the round-house family's villages in Africa."
    ),
    // West Africa.
    fam!(
        "west-africa",
        BeforeFarming,
        "camps",
        "Foragers of the savanna and the green Sahara (Gobero's Kiffians and Tenerians)."
    ),
    fam!(
        "west-africa",
        EarlyFarming,
        "african-round-house",
        "Saharan and Sahelian cattle herders' camps of round huts."
    ),
    fam!(
        "west-africa",
        Bce4000,
        "african-round-house",
        "Dhar Tichitt's stone-walled compounds of round houses; Kintampo villages in Ghana."
    ),
    fam!(
        "west-africa",
        Bce1000,
        "african-round-house",
        "Nok villages; Jenne-jeno's first round houses of puddled mud (McIntosh 1995)."
    ),
    fam!(
        "west-africa",
        Ce500,
        "african-round-house",
        "Compounds of round and rectangular houses of mud under thatch; Igbo-Ukwu and Ife."
    ),
    fam!(
        "west-africa",
        Ce1500,
        "african-round-house",
        "Compounds of round houses under conical thatch across the savanna; rectangular courtyard houses in the forest towns."
    ),
    // Southern Africa.
    fam!(
        "southern-africa",
        BeforeFarming,
        "camps",
        "San foragers' brush shelters (Blombos Cave, the Drakensberg)."
    ),
    fam!(
        "southern-africa",
        Bce4000,
        "camps",
        "San foragers; no farming yet."
    ),
    fam!(
        "southern-africa",
        Bce1000,
        "african-round-house",
        "Khoe herders from about 2,000 years ago, then the first Bantu farmers' villages of round houses (about 200 CE)."
    ),
    fam!(
        "southern-africa",
        Ce500,
        "african-round-house",
        "The Central Cattle Pattern of Schroda, Toutswe and Mapungubwe; Great Zimbabwe's stone enclosures round round houses (Huffman 2001)."
    ),
    fam!(
        "southern-africa",
        Ce1500,
        "african-round-house",
        "Homesteads of round houses round a cattle byre; Cape Dutch and colonial towns from 1652, modern towns from 1935."
    ),
    // Egypt.
    fam!(
        "egypt",
        BeforeFarming,
        "camps",
        "Foragers of the Nile valley and the desert oases (Qadan, Isnan)."
    ),
    fam!(
        "egypt",
        EarlyFarming,
        "egyptian-mud-brick",
        "The first farming villages (Fayum, Merimde, Badari): huts of mud and reed, oval houses of mud."
    ),
    fam!(
        "egypt",
        Bce4000,
        "egyptian-mud-brick",
        "Naqada and the kingdoms: mud-brick houses and towns (Kemp 2006), Deir el-Medina and Amarna."
    ),
    fam!(
        "egypt",
        Bce1000,
        "egyptian-mud-brick",
        "Late Period, Ptolemaic and Roman Egypt: mud-brick tower houses (Karanis)."
    ),
    fam!(
        "egypt",
        Ce500,
        "egyptian-mud-brick",
        "Coptic and Islamic Egypt: mud-brick villages, Fustat and Cairo's courtyard houses."
    ),
    fam!(
        "egypt",
        Ce1500,
        "egyptian-mud-brick",
        "Mud-brick villages of the valley and the delta; modern towns from 1955."
    ),
    // Levant.
    fam!(
        "levant",
        BeforeFarming,
        "camps",
        "Natufian foragers' round pit houses (Ain Mallaha)."
    ),
    fam!(
        "levant",
        EarlyFarming,
        "near-east-mud-brick",
        "Pre-Pottery Neolithic Jericho and its round, then rectangular, mud-brick houses."
    ),
    fam!(
        "levant",
        Bce4000,
        "near-east-mud-brick",
        "Chalcolithic and Canaanite towns of mud brick on stone footings."
    ),
    fam!(
        "levant",
        Bce1000,
        "near-east-mud-brick",
        "Israelite four-room houses and Phoenician towns: stone footings, mud-brick walls, flat roofs."
    ),
    fam!(
        "levant",
        Ce500,
        "near-east-mud-brick",
        "Byzantine and Islamic towns; courtyard houses round the mosque from 636."
    ),
    fam!(
        "levant",
        Ce1500,
        "near-east-mud-brick",
        "Ottoman villages and towns of stone and mud brick under flat roofs; modern towns from 1955."
    ),
    // Maghreb.
    fam!(
        "maghreb",
        BeforeFarming,
        "camps",
        "Iberomaurusian and Capsian foragers."
    ),
    fam!(
        "maghreb",
        Bce4000,
        "camps",
        "Neolithic herders of the Capsian tradition; few of their houses are known."
    ),
    fam!(
        "maghreb",
        Bce1000,
        "mediterranean-stone",
        "Carthage, the Numidian kingdoms and Roman Africa: towns of stone."
    ),
    fallback!(
        "maghreb",
        Ce500,
        "near-east-mud-brick",
        BIANCA,
        "The Islamic towns (Kairouan, Fez) and the Berber ksour, built in rammed earth and mud brick round courtyards."
    ),
    fallback!(
        "maghreb",
        Ce1500,
        "near-east-mud-brick",
        BIANCA,
        "Medinas and ksour of rammed earth and mud brick; modern towns from 1955."
    ),
    // Sahel.
    fam!(
        "sahel",
        BeforeFarming,
        "camps",
        "Foragers and fishers of the green Sahara's lakes."
    ),
    fam!(
        "sahel",
        EarlyFarming,
        "african-round-house",
        "Cattle herders' camps of round huts."
    ),
    fam!(
        "sahel",
        Bce4000,
        "african-round-house",
        "Herders and the first millet farmers' villages of round huts."
    ),
    fam!(
        "sahel",
        Bce1000,
        "african-round-house",
        "Jenne-jeno's round houses of puddled mud (McIntosh 1995); the Kanem and Nubian borderlands."
    ),
    fallback!(
        "sahel",
        Ce500,
        "near-east-mud-brick",
        MCINTOSH,
        "Ghana, Kanem and Mali: flat-roofed houses and mosques of mud brick (banco), as built round the Mediterranean's Islamic towns; round huts in the villages."
    ),
    fallback!(
        "sahel",
        Ce1500,
        "near-east-mud-brick",
        OLIVER,
        "Songhai, Bornu and the Hausa towns of flat-roofed mud brick; round huts of mud and thatch in the villages."
    ),
    // South Asia.
    fam!(
        "india",
        BeforeFarming,
        "camps",
        "Mesolithic foragers' shelters (Bhimbetka)."
    ),
    fallback!(
        "india",
        EarlyFarming,
        "indus",
        POSSEHL,
        "Mehrgarh's compartmented mud-brick houses, the Indus family's village material."
    ),
    fam!(
        "india",
        Bce4000,
        "indus",
        "The Harappan towns and villages; Chalcolithic villages of the Deccan and the Ganga."
    ),
    fallback!(
        "india",
        Bce1000,
        "indus",
        ALLCHIN,
        "The early historic towns of the Ganga plain, Mauryan and Gupta, rebuilt in baked brick and mud brick; their villages of mud, the roof by the rains: flat in the arid north-west, thatch or country tile elsewhere."
    ),
    fallback!(
        "india",
        Ce500,
        "indus",
        OLIVER,
        "Villages of mud brick and mud plaster under flat or thatched roofs across the north; timber and thatch in the wet south and east; drawn so, the roof by the rains: flat in the arid north-west, thatch or country tile elsewhere."
    ),
    fallback!(
        "india",
        Ce1500,
        "indus",
        OLIVER,
        "Mughal and later villages of mud and brick round courtyards; from 1858 pucca houses of burnt brick under tile or lime and sheds under corrugated iron among them; modern towns from 1960."
    ),
    // China.
    fam!(
        "china",
        BeforeFarming,
        "camps",
        "Foragers with the world's oldest pottery (Xianrendong)."
    ),
    fam!(
        "china",
        EarlyFarming,
        "chinese-earth-timber",
        "Peiligang, Cishan and Yangshao villages of round and square half-sunken houses of earth and timber (Liu & Chen 2012)."
    ),
    fam!(
        "china",
        Bce4000,
        "chinese-earth-timber",
        "Longshan's rammed-earth walls; Erlitou's palaces."
    ),
    fam!(
        "china",
        Bce1000,
        "chinese-earth-timber",
        "Zhou, Qin and Han: rammed-earth walls, timber halls on platforms, walled wards."
    ),
    fam!(
        "china",
        Ce500,
        "chinese-earth-timber",
        "Sui, Tang and Song: Chang'an's wards, courtyard houses of timber and tile."
    ),
    fam!(
        "china",
        Ce1500,
        "chinese-earth-timber",
        "Ming and Qing courtyard houses of brick, earth and timber; modern towns from 1960."
    ),
    // Mesopotamia.
    fam!(
        "mesopotamia",
        BeforeFarming,
        "camps",
        "Zarzian foragers of the Zagros foothills."
    ),
    fam!(
        "mesopotamia",
        EarlyFarming,
        "near-east-mud-brick",
        "Jarmo, Hassuna, Samarra and Halaf villages of mud brick and pisé."
    ),
    fam!(
        "mesopotamia",
        Bce4000,
        "near-east-mud-brick",
        "Uruk and the Sumerian, Akkadian and Babylonian towns of mud brick."
    ),
    fam!(
        "mesopotamia",
        Bce1000,
        "near-east-mud-brick",
        "Assyrian, Neo-Babylonian, Parthian and Sasanian towns of mud brick."
    ),
    fam!(
        "mesopotamia",
        Ce500,
        "near-east-mud-brick",
        "Islamic Iraq: Baghdad, Samarra, courtyard houses of mud and baked brick."
    ),
    fam!(
        "mesopotamia",
        Ce1500,
        "near-east-mud-brick",
        "Ottoman villages and towns of mud brick; modern towns from 1955."
    ),
    // Anatolia.
    fam!(
        "anatolia",
        BeforeFarming,
        "camps",
        "Epipalaeolithic foragers (Öküzini)."
    ),
    fallback!(
        "anatolia",
        EarlyFarming,
        "near-east-mud-brick",
        HODDER,
        "Çatalhöyük and the Anatolian Neolithic built in mud brick, as the Levant did."
    ),
    fallback!(
        "anatolia",
        Bce4000,
        "near-east-mud-brick",
        OLIVER,
        "Hittite and earlier towns of mud brick on stone footings (Hattusa, Troy)."
    ),
    fam!(
        "anatolia",
        Bce1000,
        "mediterranean-stone",
        "Phrygians, Lydians, Ionian Greeks and Romans: stone towns in the west (Priene, Miletus)."
    ),
    fam!(
        "anatolia",
        Ce500,
        "mediterranean-stone",
        "Byzantine towns of stone and brick; Seljuk towns after Manzikert."
    ),
    fam!(
        "anatolia",
        Ce1500,
        "ottoman-timber",
        "Ottoman timber-framed upper storeys (ahşap) over stone ground floors under tile roofs; modern towns from 1940."
    ),
    // Persia: Iran and the Caucasus.
    fam!(
        "persia",
        BeforeFarming,
        "camps",
        "Zagros foragers (Shanidar, Ganj Dareh before farming)."
    ),
    fallback!(
        "persia",
        EarlyFarming,
        "near-east-mud-brick",
        OLIVER,
        "Ganj Dareh, Ali Kosh and the Caucasus's Shulaveri villages of mud brick and pisé."
    ),
    fallback!(
        "persia",
        Bce4000,
        "near-east-mud-brick",
        OLIVER,
        "Susa, Godin Tepe and the Elamite towns of mud brick."
    ),
    fallback!(
        "persia",
        Bce1000,
        "near-east-mud-brick",
        OLIVER,
        "Median, Achaemenid, Parthian and Sasanian towns of mud brick."
    ),
    fallback!(
        "persia",
        Ce500,
        "near-east-mud-brick",
        BIANCA,
        "Islamic Iran's courtyard houses of mud brick round the mosque."
    ),
    fallback!(
        "persia",
        Ce1500,
        "near-east-mud-brick",
        OLIVER,
        "Safavid and Qajar towns and villages of mud brick under domes and flat roofs; modern towns from 1940."
    ),
    // North America.
    fam!(
        "north-america",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers."
    ),
    fam!(
        "north-america",
        EarlyFarming,
        "camps",
        "Archaic foragers; farming only in the far south-west."
    ),
    fam!(
        "north-america",
        Bce4000,
        "north-american",
        "Late Archaic: Watson Brake, Poverty Point and the first pit-house villages."
    ),
    fam!(
        "north-america",
        Bce1000,
        "north-american",
        "Woodland villages of pit houses and wigwams; Adena and Hopewell."
    ),
    fam!(
        "north-america",
        Ce500,
        "north-american",
        "Mississippian towns, Iroquoian longhouses, Plains earth lodges and pueblos (Nabokov & Easton 1989)."
    ),
    fallback!(
        "north-america",
        Ce1500,
        "european-timber",
        OLIVER,
        "Colonial farms and towns of timber frame and log from 1607; Native longhouses and earth lodges until the removals; modern towns from 1850."
    ),
    // Mesoamerica.
    fam!(
        "mesoamerica",
        BeforeFarming,
        "camps",
        "Archaic foragers (Guilá Naquitz)."
    ),
    fam!(
        "mesoamerica",
        EarlyFarming,
        "american-adobe-stone",
        "The first villages of wattle and daub on stone footings."
    ),
    fam!(
        "mesoamerica",
        Bce4000,
        "american-adobe-stone",
        "Early Formative villages; the Olmecs (Evans 2013)."
    ),
    fam!(
        "mesoamerica",
        Bce1000,
        "american-adobe-stone",
        "Olmec, Maya and Zapotec centres of stone and adobe round plazas."
    ),
    fam!(
        "mesoamerica",
        Ce500,
        "american-adobe-stone",
        "Classic and Postclassic Maya, Toltec and Mixtec towns."
    ),
    fam!(
        "mesoamerica",
        Ce1500,
        "american-adobe-stone",
        "Aztec, then Spanish colonial towns of adobe and stone round a square; modern towns from 1945."
    ),
    // The Andes.
    fam!(
        "andes",
        BeforeFarming,
        "camps",
        "Foragers of the puna and the coast."
    ),
    fam!(
        "andes",
        Bce4000,
        "american-adobe-stone",
        "Caral's platform mounds and sunken plazas; stone and adobe houses (Moseley 2001)."
    ),
    fam!(
        "andes",
        Bce1000,
        "american-adobe-stone",
        "Chavín, Paracas, Nazca and Moche: adobe and stone."
    ),
    fam!(
        "andes",
        Ce500,
        "american-adobe-stone",
        "Wari, Tiwanaku, Chimú and the Inca: stone and adobe."
    ),
    fam!(
        "andes",
        Ce1500,
        "american-adobe-stone",
        "Inca, then Spanish colonial towns of adobe and stone round a square; modern towns from 1945."
    ),
    // Europe.
    fam!(
        "frangistan",
        BeforeFarming,
        "camps",
        "Upper Palaeolithic and Mesolithic foragers: hide tents, mammoth-bone huts, pit houses."
    ),
    fam!(
        "frangistan",
        EarlyFarming,
        "european-timber",
        "Linear Pottery longhouses of timber and wattle (Bickle & Whittle 2013)."
    ),
    fam!(
        "frangistan",
        Bce4000,
        "european-timber",
        "Neolithic and Bronze Age timber longhouses and roundhouses; Trypillia's towns."
    ),
    fam!(
        "frangistan",
        Bce1000,
        "european-timber",
        "Iron Age roundhouses, Hallstatt and La Tène farmsteads; Roman towns in the south and west."
    ),
    fam!(
        "frangistan",
        Ce500,
        "european-timber",
        "Medieval villages and towns of timber frame and thatch."
    ),
    fam!(
        "frangistan",
        Ce1500,
        "european-timber",
        "Early modern villages of timber, brick and thatch; modern towns from 1850."
    ),
    // Steppes.
    fam!(
        "steppes",
        BeforeFarming,
        "camps",
        "Palaeolithic and Mesolithic foragers."
    ),
    fam!(
        "steppes",
        EarlyFarming,
        "camps",
        "Foragers; farming only on the Chinese and Caspian margins."
    ),
    fam!(
        "steppes",
        Bce4000,
        "camps",
        "Botai and Sintashta: pit houses; Yamnaya herders' wagons (Anthony 2007)."
    ),
    fam!(
        "steppes",
        Bce1000,
        "steppe-yurt",
        "Scythian, Saka and Xiongnu herders' felt tents and wagons (Anthony 2007)."
    ),
    fam!("steppes", Ce500, "steppe-yurt", "Turkic and Mongol yurts."),
    fam!(
        "steppes",
        Ce1500,
        "steppe-yurt",
        "Kazakh and Mongol yurts; Russian log villages in the north from the 1700s."
    ),
    // Southeast Asia.
    fam!(
        "southeast-asia",
        BeforeFarming,
        "camps",
        "Hoabinhian foragers."
    ),
    fam!(
        "southeast-asia",
        Bce4000,
        "asian-stilts",
        "Neolithic houses on piles (Khok Phanom Di, Ban Chiang; Higham 2002)."
    ),
    fam!(
        "southeast-asia",
        Bce1000,
        "asian-stilts",
        "Dong Son and Funan: timber houses on stilts."
    ),
    fam!(
        "southeast-asia",
        Ce500,
        "asian-stilts",
        "Khmer, Srivijaya and Pagan: timber houses on stilts round brick and stone temples."
    ),
    fam!(
        "southeast-asia",
        Ce1500,
        "asian-stilts",
        "Villages of timber and bamboo on stilts, on the ground in Vietnam's lowlands and Java (`southeast_asia::family_for`); shophouse towns from 1850; modern towns from 1960, present-day from 1970."
    ),
    // Japan.
    fam!(
        "japan-and-korea",
        BeforeFarming,
        "camps",
        "Palaeolithic and early Jōmon foragers."
    ),
    fam!(
        "japan-and-korea",
        Bce4000,
        "camps",
        "Jōmon pit-house villages (Sannai-Maruyama; Habu 2004)."
    ),
    fam!(
        "japan-and-korea",
        Bce1000,
        "camps",
        "Jōmon and Yayoi pit houses with raised granaries, in moated villages (Yoshinogari)."
    ),
    fallback!(
        "japan-and-korea",
        Ce500,
        "chinese-earth-timber",
        STEINHARDT,
        "Nara and Heian laid out on Chang'an's plan, in timber on stone bases."
    ),
    fam!(
        "japan-and-korea",
        Ce1500,
        "japanese-timber",
        "Machiya wall to wall in the castle towns, under boards and then tile; minka farmhouses under thatch, more under tile each century (`japan::mix`); modern towns from 1955."
    ),
    // Australia.
    fam!(
        "australia",
        BeforeFarming,
        "camps",
        "Aboriginal foragers' shelters (Memmott 2007)."
    ),
    fam!(
        "australia",
        Bce4000,
        "camps",
        "Aboriginal shelters of bark, brush and grass."
    ),
    fam!(
        "australia",
        Bce1000,
        "camps",
        "Aboriginal shelters; domed huts in the south-east."
    ),
    fam!(
        "australia",
        Ce500,
        "camps",
        "Aboriginal shelters; Budj Bim's stone-based huts."
    ),
    fallback!(
        "australia",
        Ce1500,
        "european-timber",
        OLIVER,
        "Aboriginal shelters until 1788, then colonial weatherboard, brick and stone; modern towns from 1880."
    ),
    // Oceania.
    fam!(
        "oceania",
        BeforeFarming,
        "camps",
        "Foragers of New Guinea and the Bismarcks."
    ),
    fam!(
        "oceania",
        EarlyFarming,
        "pacific-islands",
        "Kuk Swamp's highland gardeners in houses of poles and thatch."
    ),
    fam!(
        "oceania",
        Bce4000,
        "pacific-islands",
        "New Guinea's villages; Lapita's houses on stilts from about 1350 BCE (Kirch 2000)."
    ),
    fam!(
        "oceania",
        Bce1000,
        "pacific-islands",
        "Lapita and its successors across Remote Oceania."
    ),
    fam!(
        "oceania",
        Ce500,
        "pacific-islands",
        "Polynesian, Micronesian and Melanesian houses of timber and thatch; Māori whare in New Zealand."
    ),
    fam!(
        "oceania",
        Ce1500,
        "pacific-islands",
        "Island villages of timber and thatch; colonial towns from the 1800s."
    ),
    // New Zealand.
    fam!(
        "new-zealand",
        Ce500,
        "pacific-islands",
        "Māori whare and pā from the islands' settlement (about 1280 CE)."
    ),
    fallback!(
        "new-zealand",
        Ce1500,
        "european-timber",
        OLIVER,
        "Māori kāinga and pā until the settlements and the wars (1840–1883), then colonial weatherboard towns; modern towns from 1880."
    ),
    // Arabia.
    fam!(
        "arabia",
        BeforeFarming,
        "camps",
        "Foragers of the green Arabian interior."
    ),
    fallback!(
        "arabia",
        EarlyFarming,
        "near-east-mud-brick",
        MAGEE,
        "Neolithic herders' stone huts and the first oasis villages."
    ),
    fallback!(
        "arabia",
        Bce4000,
        "near-east-mud-brick",
        MAGEE,
        "Umm an-Nar towers and Dilmun's towns of stone and mud brick."
    ),
    fallback!(
        "arabia",
        Bce1000,
        "near-east-mud-brick",
        MAGEE,
        "Saba's and the Nabataeans' towns of stone and mud brick; Yemen's tower houses."
    ),
    fallback!(
        "arabia",
        Ce500,
        "near-east-mud-brick",
        BIANCA,
        "Medinas of mud brick and stone round the mosque from 632."
    ),
    fallback!(
        "arabia",
        Ce1500,
        "near-east-mud-brick",
        BIANCA,
        "Oasis towns of mud brick; modern towns from 1965."
    ),
    // East Africa.
    fam!(
        "east-africa",
        BeforeFarming,
        "camps",
        "Foragers of the Rift and the Horn."
    ),
    fam!(
        "east-africa",
        Bce4000,
        "camps",
        "Foragers, then Pastoral Neolithic herders' camps (Phillipson 2005)."
    ),
    fam!(
        "east-africa",
        Bce1000,
        "african-round-house",
        "Bantu villages of round houses round the lakes; Aksum's stone and timber in the north."
    ),
    fam!(
        "east-africa",
        Ce500,
        "african-round-house",
        "Round houses under conical thatch; Ethiopia's round tukuls and stone churches."
    ),
    fam!(
        "east-africa",
        Ce1500,
        "african-round-house",
        "Homesteads of round houses; modern towns from 1965."
    ),
    // Central Asia.
    fam!(
        "central-asia",
        BeforeFarming,
        "camps",
        "Palaeolithic and Mesolithic foragers."
    ),
    fallback!(
        "central-asia",
        EarlyFarming,
        "near-east-mud-brick",
        HARRIS,
        "Jeitun's mud-brick houses at the foot of the Kopet Dag."
    ),
    fallback!(
        "central-asia",
        Bce4000,
        "near-east-mud-brick",
        HARRIS,
        "Namazga and the Oxus civilization (Gonur Tepe): mud-brick towns."
    ),
    fallback!(
        "central-asia",
        Bce1000,
        "near-east-mud-brick",
        OLIVER,
        "Sogdian and Bactrian towns of mud brick and pakhsa."
    ),
    fallback!(
        "central-asia",
        Ce500,
        "near-east-mud-brick",
        BIANCA,
        "Samarkand and Bukhara: courtyard houses of mud brick round the mosque from 712."
    ),
    fallback!(
        "central-asia",
        Ce1500,
        "near-east-mud-brick",
        OLIVER,
        "Towns and villages of mud brick; yurts in the hills; modern towns from 1935."
    ),
    // Arctic.
    fam!(
        "arctic",
        BeforeFarming,
        "northern-arctic",
        "Palaeo-Inuit and earlier Arctic foragers' tents and snow houses (McGhee 1996)."
    ),
    fam!(
        "arctic",
        Bce4000,
        "northern-arctic",
        "Pre-Dorset and Saqqaq: skin tents and snow houses."
    ),
    fam!(
        "arctic",
        Bce1000,
        "northern-arctic",
        "Dorset: semi-subterranean houses and tents."
    ),
    fam!(
        "arctic",
        Ce500,
        "northern-arctic",
        "Thule sod and whalebone houses; the Norse farms in Greenland."
    ),
    fam!(
        "arctic",
        Ce1500,
        "northern-arctic",
        "Inuit sod houses, snow houses and tents; small modern settlements."
    ),
    // Amazonia and the Caribbean.
    fam!(
        "amazonia-and-caribbean",
        BeforeFarming,
        "camps",
        "Foragers of the forest and the coasts (Pedra Pintada)."
    ),
    fam!(
        "amazonia-and-caribbean",
        Bce4000,
        "camps",
        "Shell-mound foragers and early pottery makers (Taperinha); Archaic Caribbean."
    ),
    fam!(
        "amazonia-and-caribbean",
        Bce1000,
        "lowland-longhouse",
        "Forest villages of pole and thatch. The islands use the Caribbean house family."
    ),
    fam!(
        "amazonia-and-caribbean",
        Ce500,
        "lowland-longhouse",
        "Marajoara and upper Xingu settlements of pole and palm thatch."
    ),
    fallback!(
        "amazonia-and-caribbean",
        Ce1500,
        "mediterranean-stone",
        OLIVER,
        "Portuguese and Spanish colonial towns of whitewashed stone and brick (Salvador, Havana); forest villages of thatch inland."
    ),
    // Island settlements outside the simplified mainland and Greater Antillean outlines.
    fam!(
        "lesser-antilles",
        BeforeFarming,
        "camps",
        "Foragers on the islands."
    ),
    fam!(
        "lesser-antilles",
        Bce4000,
        "camps",
        "Archaic fishing camps."
    ),
    fam!(
        "lesser-antilles",
        Bce1000,
        "tropical-lowlands",
        "Saladoid horticultural villages."
    ),
    fam!(
        "lesser-antilles",
        Ce500,
        "tropical-lowlands",
        "Island villages of palm and thatch."
    ),
    fallback!(
        "lesser-antilles",
        Ce1500,
        "mediterranean-stone",
        OLIVER,
        "Colonial towns after settlement; Kalinago villages retain palm and thatch until local contact."
    ),
    // The Aegean.
    fam!(
        "aegean",
        BeforeFarming,
        "camps",
        "Foragers (Franchthi Cave)."
    ),
    fam!(
        "aegean",
        EarlyFarming,
        "mediterranean-stone",
        "Sesklo and Dimini: houses on stone footings (Broodbank 2013)."
    ),
    fam!(
        "aegean",
        Bce4000,
        "mediterranean-stone",
        "Cycladic, Minoan and Mycenaean towns of stone."
    ),
    fam!(
        "aegean",
        Bce1000,
        "mediterranean-stone",
        "Greek villages and towns of stone and mud brick on stone footings."
    ),
    fam!(
        "aegean",
        Ce500,
        "mediterranean-stone",
        "Byzantine and Venetian towns of stone."
    ),
    fam!(
        "aegean",
        Ce1500,
        "mediterranean-stone",
        "Whitewashed stone villages; modern towns from 1850."
    ),
    // Pacific Northwest.
    fam!(
        "pacific-northwest",
        BeforeFarming,
        "camps",
        "Foragers of the coast and the plateau."
    ),
    fam!(
        "pacific-northwest",
        Bce4000,
        "north-american",
        "Cedar plank houses from about 3000 BCE (Ames & Maschner 1999)."
    ),
    fam!(
        "pacific-northwest",
        Bce1000,
        "north-american",
        "Plank-house villages along the beaches; plateau pit houses."
    ),
    fam!(
        "pacific-northwest",
        Ce500,
        "north-american",
        "Haida and Makah plank houses in rows along the beach."
    ),
    fam!(
        "pacific-northwest",
        Ce1500,
        "north-american",
        "Plank-house villages until the 1800s; colonial towns from 1785, modern from 1880."
    ),
    // South-west US.
    fam!(
        "southwest-us",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers."
    ),
    fam!(
        "southwest-us",
        EarlyFarming,
        "camps",
        "Archaic foragers; maize comes about 2100 BCE."
    ),
    fam!(
        "southwest-us",
        Bce4000,
        "north-american",
        "The first maize farmers' pit houses."
    ),
    fam!(
        "southwest-us",
        Bce1000,
        "north-american",
        "Basketmaker pit houses; Hohokam villages."
    ),
    fam!(
        "southwest-us",
        Ce500,
        "north-american",
        "Ancestral Puebloan room blocks and Hohokam platform mounds (Nabokov & Easton 1989)."
    ),
    fam!(
        "southwest-us",
        Ce1500,
        "north-american",
        "Pueblos of adobe and stone and Spanish missions; colonial towns from 1785, modern from 1880."
    ),
    // Ohio valley.
    fam!(
        "ohio-valley",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers."
    ),
    fam!(
        "ohio-valley",
        Bce4000,
        "north-american",
        "Late Archaic base camps and the first gardens."
    ),
    fam!(
        "ohio-valley",
        Bce1000,
        "north-american",
        "Adena and Hopewell hamlets round earthworks."
    ),
    fam!(
        "ohio-valley",
        Ce500,
        "north-american",
        "Fort Ancient and Mississippian villages of wattle and daub round a plaza."
    ),
    fallback!(
        "ohio-valley",
        Ce1500,
        "european-timber",
        OLIVER,
        "Colonial farms and towns of timber frame and log; modern towns from 1850."
    ),
    // Mississippi.
    fam!(
        "mississippi",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers."
    ),
    fam!(
        "mississippi",
        Bce4000,
        "north-american",
        "Watson Brake and Poverty Point's concentric ridges."
    ),
    fam!(
        "mississippi",
        Bce1000,
        "north-american",
        "Woodland villages; Hopewell."
    ),
    fam!(
        "mississippi",
        Ce500,
        "north-american",
        "Mississippian towns of wattle and daub round mounds and plazas (Cahokia)."
    ),
    fallback!(
        "mississippi",
        Ce1500,
        "european-timber",
        OLIVER,
        "Colonial farms and towns of timber frame and log; modern towns from 1850."
    ),
    // Madagascar: the highlands' family, which `madagascar::family_for` turns to the east
    // coast's and the west's by zone and to brick in the highlands from 1869.
    fam!(
        "madagascar",
        Ce500,
        "malagasy-highland",
        "Rectangular houses of earth, timber and plant fibre under steep thatch; on short piles on the east coast."
    ),
    fam!(
        "madagascar",
        Ce1500,
        "malagasy-highland",
        "Merina and Betsileo houses of earth and timber under thatch, two-storey brick with verandas from 1869; palm houses on piles on the east coast; cob, reed and planks in the west and south."
    ),
    // Taiwan.
    fam!(
        "taiwan",
        BeforeFarming,
        "camps",
        "Palaeolithic foragers (Changbin)."
    ),
    fallback!(
        "taiwan",
        Bce4000,
        "asian-stilts",
        BELLWOOD,
        "Dabenkeng's Austronesian villages of timber houses, some on piles."
    ),
    fallback!(
        "taiwan",
        Bce1000,
        "asian-stilts",
        BELLWOOD,
        "Austronesian villages of timber and thatch; slate houses in the south."
    ),
    fallback!(
        "taiwan",
        Ce500,
        "asian-stilts",
        BELLWOOD,
        "Austronesian villages of timber and thatch."
    ),
    fallback!(
        "taiwan",
        Ce1500,
        "chinese-earth-timber",
        OLIVER,
        "Han settlers' courtyard houses of brick and timber from the 1600s."
    ),
    // Southern Chile.
    fam!(
        "southern-chile",
        BeforeFarming,
        "camps",
        "Monte Verde's hide-covered huts."
    ),
    fam!(
        "southern-chile",
        Bce4000,
        "camps",
        "Foragers of the forest and the fjords."
    ),
    fam!(
        "southern-chile",
        Bce1000,
        "camps",
        "Foragers; the first pottery makers late in the band (Pitrén)."
    ),
    fallback!(
        "southern-chile",
        Ce500,
        "european-timber",
        DILLEHAY,
        "The Mapuche ruka: a timber-framed house under thatch to the ground, as temperate Europe built."
    ),
    fallback!(
        "southern-chile",
        Ce1500,
        "european-timber",
        DILLEHAY,
        "Mapuche ruka; Spanish forts and towns of timber."
    ),
    // Sumer.
    fam!(
        "sumer",
        BeforeFarming,
        "camps",
        "Foragers of the marshes and the Gulf shore."
    ),
    fam!(
        "sumer",
        EarlyFarming,
        "near-east-mud-brick",
        "Ubaid villages of mud brick and reed (Eridu)."
    ),
    fam!(
        "sumer",
        Bce4000,
        "near-east-mud-brick",
        "Uruk, Ur and the Sumerian cities of mud brick."
    ),
    fam!(
        "sumer",
        Bce1000,
        "near-east-mud-brick",
        "Neo-Babylonian, Achaemenid and Sasanian towns of mud brick."
    ),
    fam!(
        "sumer",
        Ce500,
        "near-east-mud-brick",
        "Islamic towns (Basra, Kufa) of mud and baked brick; reed houses in the marshes."
    ),
    fam!(
        "sumer",
        Ce1500,
        "near-east-mud-brick",
        "Villages of mud brick and the marshes' reed mudhif; modern towns from 1955."
    ),
    // Upper Mesopotamia.
    fam!(
        "upper-mesopotamia",
        BeforeFarming,
        "camps",
        "Foragers (Göbekli Tepe's builders before farming)."
    ),
    fam!(
        "upper-mesopotamia",
        EarlyFarming,
        "near-east-mud-brick",
        "Pre-Pottery Neolithic villages; Halaf's round tholoi."
    ),
    fam!(
        "upper-mesopotamia",
        Bce4000,
        "near-east-mud-brick",
        "Tell Brak, Tell Leilan and the Mitanni towns."
    ),
    fam!(
        "upper-mesopotamia",
        Bce1000,
        "near-east-mud-brick",
        "Assyrian, Hellenistic and Roman frontier towns."
    ),
    fam!(
        "upper-mesopotamia",
        Ce500,
        "near-east-mud-brick",
        "Islamic towns and villages of mud brick."
    ),
    fam!(
        "upper-mesopotamia",
        Ce1500,
        "near-east-mud-brick",
        "Beehive-domed mud-brick villages; modern towns from 1955."
    ),
    // Italy.
    fam!(
        "italy",
        BeforeFarming,
        "camps",
        "Palaeolithic and Mesolithic foragers."
    ),
    fam!(
        "italy",
        EarlyFarming,
        "mediterranean-stone",
        "Impressed Ware villages; ditched villages of the Tavoliere."
    ),
    fam!(
        "italy",
        Bce4000,
        "mediterranean-stone",
        "Copper and Bronze Age villages; the nuraghi of Sardinia."
    ),
    fam!(
        "italy",
        Bce1000,
        "mediterranean-stone",
        "Etruscan, Greek and Roman towns of stone and brick."
    ),
    fam!(
        "italy",
        Ce500,
        "mediterranean-stone",
        "Medieval hill towns of stone."
    ),
    fam!(
        "italy",
        Ce1500,
        "mediterranean-stone",
        "Stone towns and villages; modern towns from 1850."
    ),
    // Central Mexico.
    fam!(
        "central-mexico",
        BeforeFarming,
        "camps",
        "Archaic foragers of the Basin of Mexico."
    ),
    fam!(
        "central-mexico",
        EarlyFarming,
        "american-adobe-stone",
        "The first villages of wattle and daub."
    ),
    fam!(
        "central-mexico",
        Bce4000,
        "american-adobe-stone",
        "Early Formative villages (Tlatilco)."
    ),
    fam!(
        "central-mexico",
        Bce1000,
        "american-adobe-stone",
        "Cuicuilco and Teotihuacan's apartment compounds of stone and adobe."
    ),
    fam!(
        "central-mexico",
        Ce500,
        "american-adobe-stone",
        "Teotihuacan, Tula and the Aztec towns."
    ),
    fam!(
        "central-mexico",
        Ce1500,
        "american-adobe-stone",
        "Tenochtitlan, then Spanish colonial towns round a square; modern towns from 1945."
    ),
    // Korea.
    fam!("korea", BeforeFarming, "camps", "Palaeolithic foragers."),
    fam!(
        "korea",
        Bce4000,
        "camps",
        "Chulmun pit-house villages (Nelson 1993)."
    ),
    fallback!(
        "korea",
        Bce1000,
        "chinese-earth-timber",
        NELSON,
        "Mumun pit houses, then the Three Kingdoms' walled towns of timber and tile from the first century BCE."
    ),
    fallback!(
        "korea",
        Ce500,
        "chinese-earth-timber",
        NELSON,
        "Silla's Gyeongju laid out in wards; timber halls on stone bases."
    ),
    fallback!(
        "korea",
        Ce1500,
        "chinese-earth-timber",
        OLIVER,
        "Joseon hanok of timber, earth and tile; modern towns from 1960."
    ),
    // Indus Valley.
    fam!(
        "indus-valley",
        BeforeFarming,
        "camps",
        "Mesolithic foragers."
    ),
    fallback!(
        "indus-valley",
        EarlyFarming,
        "indus",
        POSSEHL,
        "Mehrgarh's compartmented mud-brick houses, the Indus family's village material."
    ),
    fam!(
        "indus-valley",
        Bce4000,
        "indus",
        "Kot Diji, then the Harappan towns and villages (Kenoyer 1998)."
    ),
    fallback!(
        "indus-valley",
        Bce1000,
        "indus",
        ALLCHIN,
        "Early historic towns of the valley in baked and mud brick (Taxila's Sirkap); villages of mud under flat roofs, a few under thatch and a few of brick and lime."
    ),
    fallback!(
        "indus-valley",
        Ce500,
        "indus",
        OLIVER,
        "Villages of mud brick and mud plaster under flat roofs, a few under thatch and a few pucca houses of brick and lime among them."
    ),
    fallback!(
        "indus-valley",
        Ce1500,
        "indus",
        OLIVER,
        "Villages of mud brick round courtyards; from 1858 pucca houses of burnt brick under tile or lime and sheds under corrugated iron among them; modern towns from 1960."
    ),
    // Western Sahel.
    fam!(
        "western-sahel",
        BeforeFarming,
        "camps",
        "Foragers and fishers of the green Sahara's lakes."
    ),
    fam!(
        "western-sahel",
        EarlyFarming,
        "african-round-house",
        "Cattle herders' camps of round huts."
    ),
    fam!(
        "western-sahel",
        Bce4000,
        "african-round-house",
        "Dhar Tichitt's stone-walled compounds of round houses."
    ),
    fam!(
        "western-sahel",
        Bce1000,
        "african-round-house",
        "Jenne-jeno's round houses of puddled mud (McIntosh 1995)."
    ),
    fallback!(
        "western-sahel",
        Ce500,
        "near-east-mud-brick",
        MCINTOSH,
        "Ghana and Mali: flat-roofed houses and mosques of mud brick (banco); round huts in the villages."
    ),
    fallback!(
        "western-sahel",
        Ce1500,
        "near-east-mud-brick",
        OLIVER,
        "Djenné and Timbuktu's flat-roofed mud brick; round huts of mud and thatch in the villages."
    ),
    // Swahili Coast.
    fam!(
        "swahili-coast",
        BeforeFarming,
        "camps",
        "Foragers of the coast."
    ),
    fam!(
        "swahili-coast",
        Bce4000,
        "camps",
        "Foragers and the first herders."
    ),
    fam!(
        "swahili-coast",
        Bce1000,
        "african-round-house",
        "Early Iron Age villages (Kwale ware) of round houses."
    ),
    fallback!(
        "swahili-coast",
        Ce500,
        "mediterranean-stone",
        HORTON,
        "The Swahili stone towns: coral-rag houses under flat roofs, whitewashed, beside timber and thatch."
    ),
    fallback!(
        "swahili-coast",
        Ce1500,
        "mediterranean-stone",
        HORTON,
        "Stone towns (Lamu, Zanzibar) and villages of thatch; modern towns from 1965."
    ),
    // Northern Eurasia.
    fam!(
        "northern-eurasia",
        BeforeFarming,
        "camps",
        "Palaeolithic foragers (Mal'ta, Yana)."
    ),
    fam!(
        "northern-eurasia",
        Bce4000,
        "camps",
        "Neolithic foragers' pit houses of the taiga and the Amur."
    ),
    fam!(
        "northern-eurasia",
        Bce1000,
        "northern-arctic",
        "Taiga hunters, fishers and the first reindeer herders: conical tents and log huts."
    ),
    fam!(
        "northern-eurasia",
        Ce500,
        "northern-arctic",
        "Evenki and Khanty conical tents; Yakut log balagans."
    ),
    fallback!(
        "northern-eurasia",
        Ce1500,
        "european-timber",
        OLIVER,
        "Russian log izbas and ostrog towns from Yermak's conquest (1582); tents of the reindeer herders in the north; modern towns from 1935."
    ),
    // Southern Cone.
    fam!(
        "southern-cone",
        BeforeFarming,
        "camps",
        "Patagonian foragers (Fell's Cave)."
    ),
    fam!(
        "southern-cone",
        Bce4000,
        "camps",
        "Guanaco hunters of the Pampas and Patagonia."
    ),
    fam!(
        "southern-cone",
        Bce1000,
        "camps",
        "Foragers; the first Guaraní farmers late in the band."
    ),
    fallback!(
        "southern-cone",
        Ce500,
        "north-american",
        OLIVER,
        "The Guaraní's communal longhouses of poles and thatch, the longhouse form."
    ),
    fallback!(
        "southern-cone",
        Ce1500,
        "mediterranean-stone",
        OLIVER,
        "Spanish colonial towns of whitewashed adobe and brick round a square (Asunción, Buenos Aires) from 1537; modern towns from 1935."
    ),
    // Central Africa.
    fam!(
        "central-africa",
        BeforeFarming,
        "camps",
        "Forest and savanna foragers."
    ),
    fam!(
        "central-africa",
        Bce4000,
        "camps",
        "Forest foragers' domed leaf huts."
    ),
    fam!(
        "central-africa",
        Bce1000,
        "african-round-house",
        "Bantu villages (Vansina 1990): rectangular gabled houses in the forest, round ones on the savanna."
    ),
    fam!(
        "central-africa",
        Ce500,
        "african-round-house",
        "Villages of the forest and the savanna; the Upemba depression's towns."
    ),
    fam!(
        "central-africa",
        Ce1500,
        "african-round-house",
        "Kongo, Luba and Lunda villages of thatch; modern towns from 1965."
    ),
    // Lower Central America.
    fam!(
        "isthmus",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers."
    ),
    fallback!(
        "isthmus",
        Bce4000,
        "african-round-house",
        COOKE,
        "Villages of round pole-and-thatch houses."
    ),
    fallback!(
        "isthmus",
        Bce1000,
        "african-round-house",
        COOKE,
        "Chibchan villages of round houses on low mounds."
    ),
    fam!(
        "isthmus",
        Ce500,
        "chibchan",
        "Gran Coclé, Diquís and Tairona: round houses of cane and daub under conical thatch, on stone-faced platforms and terraces (Cooke 2005)."
    ),
    fallback!(
        "isthmus",
        Ce1500,
        "mediterranean-stone",
        OLIVER,
        "Spanish colonial towns of stone and adobe (Panamá Viejo, Cartagena) from 1519; modern towns from 1945."
    ),
    // Great Lakes.
    fam!(
        "great-lakes",
        BeforeFarming,
        "camps",
        "Foragers round Lake Victoria."
    ),
    fam!(
        "great-lakes",
        Bce4000,
        "camps",
        "Foragers and the first herders."
    ),
    fam!(
        "great-lakes",
        Bce1000,
        "african-round-house",
        "Urewe ironworkers' villages of round houses; the Haya furnaces of Kagera (Katuruka)."
    ),
    fam!(
        "great-lakes",
        Ce500,
        "african-round-house",
        "Banana gardens and homesteads of round houses; the Bigo and Ntusi earthworks."
    ),
    fam!(
        "great-lakes",
        Ce1500,
        "african-round-house",
        "Buganda, Bunyoro and Rwanda: beehive and round houses under thatch; modern towns from 1965."
    ),
    // Ethiopian Highlands.
    fam!(
        "ethiopian-highlands",
        BeforeFarming,
        "camps",
        "Foragers of the highlands."
    ),
    fam!(
        "ethiopian-highlands",
        Bce4000,
        "camps",
        "Foragers and the first herders."
    ),
    fallback!(
        "ethiopian-highlands",
        Bce1000,
        "mediterranean-stone",
        PHILLIPSON_AKSUM,
        "D'mt and Aksum: houses and palaces of dressed stone laced with timber (Yeha, Dungur)."
    ),
    fallback!(
        "ethiopian-highlands",
        Ce500,
        "mediterranean-stone",
        PHILLIPSON_AKSUM,
        "Late Aksum and Zagwe: stone and timber churches and houses (Lalibela)."
    ),
    fam!(
        "ethiopian-highlands",
        Ce1500,
        "african-round-house",
        "Villages of round tukuls of stone or wattle under conical thatch; Gondar's castles; modern towns from 1965."
    ),
    // Central Panama (Gran Coclé).
    fam!(
        "central-panama",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers (Cueva de los Vampiros, Aguadulce)."
    ),
    fallback!(
        "central-panama",
        Bce4000,
        "african-round-house",
        COOKE,
        "Villages of round pole-and-thatch houses (Monagrillo)."
    ),
    fallback!(
        "central-panama",
        Bce1000,
        "african-round-house",
        COOKE,
        "Villages of round houses round the Gulf of Parita."
    ),
    fam!(
        "central-panama",
        Ce500,
        "chibchan",
        "Gran Coclé: villages of round houses round a plaza (El Caño, Cerro Juan Díaz; Cooke 2005)."
    ),
    fallback!(
        "central-panama",
        Ce1500,
        "mediterranean-stone",
        OLIVER,
        "Spanish colonial towns of stone and adobe (Natá) from 1519; modern towns from 1945."
    ),
    // Southern Costa Rica (Diquís).
    fam!(
        "southern-costa-rica",
        BeforeFarming,
        "camps",
        "Paleoindian and Archaic foragers."
    ),
    fallback!(
        "southern-costa-rica",
        Bce4000,
        "african-round-house",
        COOKE,
        "Villages of round pole-and-thatch houses."
    ),
    fallback!(
        "southern-costa-rica",
        Bce1000,
        "african-round-house",
        COOKE,
        "Aguas Buenas villages of round houses."
    ),
    fam!(
        "southern-costa-rica",
        Ce500,
        "chibchan",
        "Diquís: round houses on cobble-faced mounds round plazas with stone spheres (Finca 6, Batambal; Cooke 2005)."
    ),
    fallback!(
        "southern-costa-rica",
        Ce1500,
        "mediterranean-stone",
        OLIVER,
        "Spanish colonial towns of stone and adobe from 1519; modern towns from 1945."
    ),
    // The Sierra Nevada de Santa Marta (Tairona).
    fam!(
        "sierra-nevada",
        BeforeFarming,
        "camps",
        "Archaic foragers of the Caribbean coast."
    ),
    fallback!(
        "sierra-nevada",
        Bce4000,
        "african-round-house",
        COOKE,
        "Shell-midden villages of round pole-and-thatch houses (Puerto Hormiga, Monsú)."
    ),
    fallback!(
        "sierra-nevada",
        Bce1000,
        "african-round-house",
        COOKE,
        "Nahuange villages of round houses on the coast and the lower slopes."
    ),
    fam!(
        "sierra-nevada",
        Ce500,
        "chibchan",
        "Tairona: round houses on stone-walled terraces joined by stone paths and stairs (Ciudad Perdida, Pueblito; Cooke 2005)."
    ),
    fam!(
        "sierra-nevada",
        Ce1500,
        "chibchan",
        "Tairona towns until the conquest of 1600, then colonial grids; the Kogi and Arhuaco villages of round thatched houses in the Sierra; modern towns from 1945."
    ),
];

/// "Surname year" for a citation written "Surname, I. ... (year)".
fn short_cite(source: &str) -> String {
    let surname = source.split(',').next().unwrap_or(source);
    let year = source
        .match_indices('(')
        .map(|(i, _)| &source[i + 1..])
        .find(|t| t.len() >= 4 && t[..4].bytes().all(|b| b.is_ascii_digit()))
        .map_or("", |t| &t[..4]);
    format!("{surname} {year}")
}

/// The readable table for `docs/testing/m5/coverage.md`: one row per region and inhabited band,
/// in the regions table's order, with the counts and the citations.
pub fn coverage_markdown(chron: &Chronology, regions: &Regions, arrival: &Arrival) -> String {
    let family_name = |id: &'static str| -> &'static str {
        KIT_FAMILIES
            .iter()
            .find(|(f, _)| *f == id)
            .map_or(id, |&(_, n)| n)
    };
    let mut out = String::from(
        "| Region | Era | Built with | How | What was built |\n|---|---|---|---|---|\n",
    );
    let (mut families, mut fallbacks, mut gaps) = (0, 0, 0);
    for region in regions.all() {
        let id = regions.id(&region.id).expect("a shipped region");
        for band in region_profile(chron, regions, arrival, id).inhabited_bands() {
            let Some(row) = coverage(&region.id, band) else {
                continue;
            };
            let (built, how) = match row.cover {
                Cover::Family(f) => {
                    families += 1;
                    (family_name(f), "family".to_string())
                }
                Cover::Fallback { family, source } => {
                    fallbacks += 1;
                    (
                        family_name(family),
                        format!("fallback ({})", short_cite(source)),
                    )
                }
                Cover::Gap { reason } => {
                    gaps += 1;
                    ("—", format!("gap: {reason}"))
                }
            };
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                region.name,
                band.label(),
                built,
                how,
                row.note
            ));
        }
    }
    out.push_str(&format!(
        "\n{} combinations: {families} with their own family, {fallbacks} with a fallback, \
         {gaps} gaps.\n",
        families + fallbacks + gaps
    ));
    let mut cited: Vec<&str> = COVERAGE
        .iter()
        .filter_map(|r| match r.cover {
            Cover::Fallback { source, .. } => Some(source),
            _ => None,
        })
        .chain(NOTE_REFERENCES.iter().copied())
        .collect();
    cited.sort_unstable();
    cited.dedup();
    out.push_str("\n### References\n\n");
    for c in cited {
        out.push_str(&format!("- {c}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn shipped() -> (&'static Chronology, &'static Regions, &'static Arrival) {
        (
            Chronology::shipped(),
            Regions::shipped(),
            Arrival::shipped(),
        )
    }

    /// Every region's inhabited bands, by region id, but the caption regions', whose sites
    /// take the rows of the larger regions holding them.
    fn inhabited() -> Vec<(String, Vec<EraBand>)> {
        let (c, r, a) = shipped();
        r.all()
            .iter()
            .filter(|region| !super::super::styles::CAPTION_REGIONS.contains(&region.id.as_str()))
            .map(|region| {
                let id = r.id(&region.id).unwrap();
                (
                    region.id.clone(),
                    region_profile(c, r, a, id).inhabited_bands(),
                )
            })
            .collect()
    }

    /// A caption region has no rows of its own, and every one lies in a region that has them:
    /// a site in the Thirteen Colonies, Mutapa or Java builds as its larger region's do.
    #[test]
    fn caption_regions_keep_their_parents_rows() {
        let r = Regions::shipped();
        let mut orphans = Vec::new();
        for id in super::super::styles::CAPTION_REGIONS {
            assert!(
                COVERAGE.iter().all(|row| row.region != *id),
                "{id} has a row"
            );
            let region = r
                .id(id)
                .unwrap_or_else(|| panic!("{id} is not a shipped region"));
            let samples = region_samples(r, region);
            let parent = samples.interior.iter().any(|&(lat, lon)| {
                let (_, holding) = style_regions(r, style_cell(latlon_to_geo(lat, lon)));
                holding
                    .iter()
                    .any(|&q| COVERAGE.iter().any(|row| row.region == r.get(q).id))
            });
            if !parent {
                orphans.push(*id);
            }
        }
        assert!(
            orphans.is_empty(),
            "{orphans:?} lie in no region with coverage rows"
        );
    }

    #[test]
    fn every_inhabited_combination_has_an_entry() {
        let missing: Vec<String> = inhabited()
            .iter()
            .flat_map(|(region, bands)| {
                bands
                    .iter()
                    .filter(|b| coverage(region, **b).is_none())
                    .map(move |b| format!("{region} × {}", b.label()))
            })
            .collect();
        assert!(missing.is_empty(), "no coverage entry for {missing:#?}");
    }

    #[test]
    fn every_entry_is_an_inhabited_combination_named_once() {
        let inhabited = inhabited();
        let mut seen = HashSet::new();
        for row in COVERAGE {
            assert!(
                seen.insert((row.region, row.band)),
                "{} × {:?} twice",
                row.region,
                row.band
            );
            let bands = inhabited
                .iter()
                .find(|(r, _)| r == row.region)
                .unwrap_or_else(|| panic!("{} is not a shipped region", row.region));
            assert!(
                bands.1.contains(&row.band),
                "{} × {} is not inhabited",
                row.region,
                row.band.label()
            );
        }
    }

    #[test]
    fn every_entry_names_a_family_and_cites_a_fallback() {
        for row in COVERAGE {
            assert!(
                row.note.ends_with('.'),
                "{} × {:?}: {}",
                row.region,
                row.band,
                row.note
            );
            if let Some(f) = row.cover.family() {
                assert!(
                    KIT_FAMILIES.iter().any(|(id, _)| *id == f),
                    "{} × {:?}: unknown family {f}",
                    row.region,
                    row.band
                );
            }
            match row.cover {
                Cover::Fallback { source, .. } => assert!(source.contains('(')),
                Cover::Gap { reason } => assert!(!reason.is_empty()),
                Cover::Family(_) => {}
            }
        }
        // A forager band builds camps, so every region's band before farming is camps or the
        // Arctic's own forms.
        for row in COVERAGE.iter().filter(|r| r.band == EraBand::BeforeFarming) {
            assert!(
                matches!(row.cover.family(), Some("camps" | "northern-arctic")),
                "{}",
                row.region
            );
        }
    }

    #[test]
    fn the_band_edges_follow_the_first_farming_entry() {
        let f = Some(YearsBp(9025.0));
        assert_eq!(
            EraBand::BeforeFarming.ages(f),
            Some((f64::INFINITY, 9025.0))
        );
        assert_eq!(EraBand::EarlyFarming.ages(f), Some((9025.0, 6025.0)));
        assert_eq!(EraBand::EarlyFarming.ages(Some(YearsBp(3825.0))), None);
        assert_eq!(EraBand::EarlyFarming.ages(None), None);
        assert_eq!(
            EraBand::BeforeFarming.ages(None),
            Some((f64::INFINITY, 6025.0))
        );
        assert_eq!(
            EraBand::BeforeFarming.ages(Some(YearsBp(3825.0))),
            Some((f64::INFINITY, 6025.0))
        );
        // Madagascar: people from about 500 CE, no farming entry.
        let p = RegionProfile {
            arrival: Some(YearsBp(1526.0)),
            first_farming: None,
        };
        assert_eq!(p.inhabited_bands(), vec![EraBand::Ce500, EraBand::Ce1500]);
    }

    #[test]
    fn every_inhabited_band_is_found_again_from_an_age_in_it() {
        for (i, p) in shipped_profiles().iter().enumerate() {
            let region = &Regions::shipped().all()[i].id;
            for band in p.inhabited_bands() {
                let (old, young) = band.ages(p.first_farming).unwrap();
                let old = old.min(p.arrival.unwrap().0);
                let age = YearsBp(0.5 * (old.min(young + 20_000.0) + young));
                assert_eq!(EraBand::at(age, p.first_farming), band, "{region} {age:?}");
            }
        }
    }

    #[test]
    fn a_site_builds_with_its_places_family() {
        let at = |lat: f64, lon: f64, bce: f64, tier: Tier, style: Style| {
            family_at(
                latlon_to_geo(lat, lon),
                YearsBp(2026.0 + bce - 1.0),
                tier,
                style,
            )
        };
        // Mohenjo-daro at the Mature Harappan stop: the Indus Valley's own row.
        assert_eq!(
            at(27.33, 68.14, 2260.0, Tier::Village, Style::Grid),
            "indus"
        );
        // A camp is a forager camp, but for the herders' yurts on the steppe and the
        // Arctic's tents and winter houses.
        assert_eq!(at(27.33, 68.14, 2260.0, Tier::Camp, Style::Grid), "camps");
        assert_eq!(
            at(47.9, 106.9, -1300.0, Tier::Camp, Style::Grid),
            "steppe-yurt"
        );
        assert_eq!(
            at(67.0, -50.7, -1300.0, Tier::Camp, Style::Grid),
            "northern-arctic"
        );
        assert_eq!(at(-25.0, 134.0, -1300.0, Tier::Camp, Style::Grid), "camps");
        // Medieval England, Egypt under the pharaohs, Heian Kyoto.
        assert_eq!(
            at(51.5, -0.1, -1100.0, Tier::Village, Style::Medieval),
            "european-timber"
        );
        assert_eq!(
            at(30.0, 31.2, 2000.0, Tier::Village, Style::Tell),
            "egyptian-mud-brick"
        );
        assert_eq!(
            at(35.0, 135.8, -900.0, Tier::Village, Style::Wards),
            "chinese-earth-timber"
        );
        // A modern town builds modern blocks; its villages keep the band's family until 1950,
        // then build modern houses where that family is timber and thatch (Natick, today:
        // suburban houses), but not where rural building kept its own (the Nile delta).
        assert_eq!(at(35.7, 51.4, -1900.0, Tier::Town, Style::Modern), "modern");
        assert_eq!(
            at(51.5, -0.1, -1900.0, Tier::Town, Style::Modern),
            "georgian-brick"
        );
        assert_eq!(at(51.5, -0.1, -2000.0, Tier::Town, Style::Metro), "metro");
        assert_eq!(
            at(51.5, -0.1, -1900.0, Tier::Village, Style::Grid),
            "european-timber"
        );
        assert_eq!(
            at(51.5, -0.1, -1955.0, Tier::Village, Style::Grid),
            "modern"
        );
        assert_eq!(
            at(42.26, -71.37, -2025.0, Tier::Hamlet, Style::Colonial),
            "metro"
        );
        assert_eq!(
            at(30.9, 31.0, -2025.0, Tier::Village, Style::Grid),
            "egyptian-mud-brick"
        );
        // South Asia keeps the Indus family's mud until 1300 BCE, builds its villages of mud,
        // thatch and country tile until 1858, then the Raj's brick, tile and iron (the owner's
        // Sindh bug shot, 1929), and still does today.
        for (lat, lon) in [(23.94, 68.22), (25.6, 85.1)] {
            assert_eq!(
                at(lat, lon, 1400.0, Tier::Village, Style::Grid),
                "indus",
                "{lat},{lon}"
            );
            for year in [1100.0, 1000.0, -320.0, -1000.0, -1526.0, -1776.0] {
                assert_eq!(
                    at(lat, lon, year, Tier::Village, Style::Grid),
                    "south-asian-village",
                    "{lat},{lon} {year}"
                );
            }
            // The Raj's family, its kutcha houses thatched where the rains thatched them before.
            let raj = if lat < 24.0 {
                "south-asian-brick"
            } else {
                "south-asian-brick-wet"
            };
            for year in [-1929.0, -2025.0] {
                assert_eq!(
                    at(lat, lon, year, Tier::Village, Style::Grid),
                    raj,
                    "{lat},{lon} {year}"
                );
            }
        }
        // The Nile Delta's coast, past Egypt's simplified outline (the 7:58 bug shot at Rosetta,
        // 1929: villages of 15 m brush huts), and Damietta and Lake Burullus's shore: the
        // nearest region's family, never the foragers'.
        for (lat, lon) in [(31.47, 30.37), (31.42, 31.81), (31.55, 31.0)] {
            assert_eq!(
                at(lat, lon, -1929.0, Tier::Village, Style::Grid),
                "egyptian-mud-brick",
                "{lat}, {lon}"
            );
        }
        // Mid-Pacific, in no region: camps.
        assert_eq!(
            at(10.0, -150.0, -1900.0, Tier::Village, Style::Grid),
            "camps"
        );
    }

    #[test]
    fn a_short_citation_is_surname_and_year() {
        assert_eq!(short_cite(OLIVER), "Oliver 1997");
        assert_eq!(short_cite(BELLWOOD), "Bellwood 1997");
    }

    #[test]
    fn mexico_city_switches_to_colonial_stone_then_modern_and_metro() {
        let at = |lat, lon, year, tier, style| {
            family_at(latlon_to_geo(lat, lon), YearsBp::of_year(year), tier, style)
        };
        assert_eq!(
            at(19.433, -99.133, 1520, Tier::Town, Style::Plaza),
            "american-adobe-stone"
        );
        for year in [1526, 1776, 1857, 1929] {
            assert_eq!(
                at(19.433, -99.133, year, Tier::Town, Style::Colonial),
                "mediterranean-stone",
                "{year}"
            );
        }
        assert_eq!(
            at(19.433, -99.133, 1950, Tier::Town, Style::Modern),
            "modern"
        );
        for year in [1991, 2026] {
            assert_eq!(
                at(19.433, -99.133, year, Tier::Town, Style::Metro),
                "metro",
                "{year}"
            );
        }
        // Nahua plaza towns at 1526 retain adobe and stone.
        assert_eq!(
            at(19.50, -98.89, 1526, Tier::Town, Style::Plaza),
            "american-adobe-stone"
        );
    }

    #[test]
    fn the_coverage_doc_holds_the_current_table() {
        let (c, r, a) = shipped();
        let doc = include_str!("../../../../docs/testing/m5/coverage.md");
        let table = coverage_markdown(c, r, a);
        assert!(
            doc.contains(&table),
            "docs/testing/m5/coverage.md is out of date; paste this in:\n{table}"
        );
    }

    #[test]
    fn african_savanna_villages_use_round_houses_while_towns_keep_mud_brick() {
        let at = |lat, lon, year, tier| {
            family_at(
                latlon_to_geo(lat, lon),
                YearsBp::of_year(year),
                tier,
                Style::Tell,
            )
        };
        // South Sudan / Nuba Mountains / Darfur rural villages -> round homesteads; towns keep mud brick.
        assert_eq!(at(8.0, 29.0, 1526, Tier::Village), "african-homestead");
        assert_eq!(at(12.0, 31.0, 1526, Tier::Hamlet), "african-homestead");
        assert_eq!(at(13.57, 33.57, 1526, Tier::Town), "egyptian-mud-brick");
        // Southern/central Sahel rural villages -> round homesteads; Mali's Niger-bend & towns keep mud brick.
        assert_eq!(at(12.5, -1.5, 1526, Tier::Village), "african-homestead");
        assert_eq!(at(11.0, 17.0, 1526, Tier::Village), "african-homestead");
        assert_eq!(at(13.0, -4.0, 1526, Tier::Village), "near-east-mud-brick");
        assert_eq!(at(12.0, 8.5, 1526, Tier::Town), "near-east-mud-brick");
    }
}
