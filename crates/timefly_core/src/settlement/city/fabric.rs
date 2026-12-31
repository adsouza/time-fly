//! A recorded city's houses near the camera (the dense city fabric's fourth step): its
//! footprint ([`super::footprint`]) cut into districts, each one [`Site`] whose layout lays
//! blocks of houses wall to wall along the streets in the city's style, as many as the city's
//! people need.
//!
//! - **Districts** are [`DISTRICT_CELLS`] × [`DISTRICT_CELLS`] footprint cells (500 m for a
//!   city on [`CELL_M`] cells), on the footprint's own grid in the city's frame, so every region
//!   cuts the same districts. A district with a built cell is a site at its centre; it carries
//!   which of its cells are built ([`District::mask`]), how near the core it lies, its cells'
//!   side and the turn from its own frame to the city's.
//! - **Streets**: a main street runs along every district edge (the shader's roofscape draws its
//!   main streets on districts too), and the style's lanes cut the rest into blocks
//!   ([`grain`]): long medieval blocks of burgage plots, the wards' hutong strips, a medina's
//!   small blocks on narrow lanes, the colonial cuadra.
//! - **Houses**: either rows along every side of a block, wall to wall, the yards behind them
//!   left open ([`Fill::Rows`]), or plots filling the whole block ([`Fill::Packed`], courtyard
//!   houses). A house stands only on a built cell. The district keeps as many as its people
//!   need ([`District::houses_wanted`]), the rest left open as gardens and waste ground, more
//!   of them toward the edge; the core's houses stand taller.
//! - **Outskirts** from 1955: a thin city in a country that built garden suburbs lays them away
//!   from its centres ([`suburbs`]); anywhere else its districts are rows of narrow houses and
//!   shophouses ([`District::compact`]).
//! - **Surfaces** ([`surfaces`]): packed earth, cobbles, setts, Roman stone, macadam or lime
//!   plaster on the main streets and on the lanes, by style and year; the terrain paint lays them
//!   under the district's houses near the camera ([`crate::settlement::SettlementField::paved`]).
//! - **Landmarks**: a parish church in about one medieval district in three, in its middle
//!   block's yard. From [`SQUARES_FROM_CE`] a Modern, Metro or Grid city's central districts
//!   often give their middle block to a paved square with trees, benches and a fountain (the
//!   plaza kit, [`super::playgrounds::Era::Plaza`]), and a few of its districts give a block
//!   to a hospital: wards of brick round a lawn court before [`WARD_HOSPITALS_UNTIL_CE`], a
//!   pale block of wards after (Tony, 2026-12-18, "hospitals plus town-centre squares" for
//!   the past stops). From [`schools::SCHOOLS_FROM_CE`] they give some to schools in their yards,
//!   built as schools of its place and period were ([`schools`]; Tony, 2026-12-30).
//! - **Temple cities**: a temple town whose car streets ring its great temple (Madurai,
//!   Thanjavur, Kanchipuram, Kumbakonam: [`temple_town::CITY_TEMPLES`]) lays its houses in the
//!   rings instead ([`rings`]): blocks of row houses back to back between car streets that
//!   follow the temple court's walls out to the city's edge, cut by the four axial streets
//!   and by cross lanes, the temple and its gateway in the district that holds it.
//! - **Homestead cities**: Africa's homestead and ring towns before 1900 (Great Zimbabwe, Axum,
//!   Oyo, Benin, Ibadan, Kano: [`District::homesteads`]) lay no streets of blocks: their
//!   districts are homesteads of round houses round swept yards on the built ground
//!   ([`compounds`]), with no block boxes, so each house draws out to the block range as a
//!   village's does, and no paved district or roofscape under them (owner, 2026-12-21).
//!
//! Like every layout it reads no ground: the shell seats each house, and the water fit leaves
//! out those in drawn water, never the whole district. Lattice sites already keep
//! [`super::footprint::CITY_CLEARANCE_M`] off the footprint.

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use super::footprint::{CELL_M, CityFootprint, region_footprints};
use crate::deep_time::YearCe;
use crate::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::frame::{FrameBasis, RegionFrame};
use crate::region::noise::hash3;
use crate::settlement::architecture::Design;
use crate::settlement::europe::{self, TownHouses};
use crate::settlement::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, FORM_STEPPED, FormId, Layout,
    MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MaterialId, OrientedRect,
    house_height,
};
use crate::settlement::sites::seed_unit_at;
use crate::settlement::temple_town;
use crate::settlement::{Setting, Site, SiteInputs, SiteOrigin, Style, Tier};
use crate::spatial::TileRect;

/// The densest city (people a hectare of its built cells, GHS-POP 2025) whose outskirts are
/// garden suburbs at the Present stop ([`District::suburban`]): New York (103) and the thinner
/// Western metros (London 84, Houston 26), not Tokyo (109), Beijing (117) or Karachi (462).
pub const SUBURB_MAX_PER_HA: f32 = 105.0;
/// The year from which a thin Western city's outskirts are garden suburbs
/// ([`District::suburban`]): the car suburbs of the post-war boom, so the 1991 stop has them as
/// the Present does (Atlanta's Sandy Springs drew almost no houses at 1991, 2026-12-16). From
/// 1955, so the 1950 stop draws the compact pre-war city (Berlin-Mitte round the Reichstag drew
/// detached houses on lawns at 1950, owner 2026-12-17).
pub const GARDEN_SUBURBS_FROM_CE: YearCe = YearCe(1955.0);
/// The years whose cities have post-war outskirts, garden suburbs or not.
const SUBURBAN_YEARS: std::ops::Range<YearCe> = GARDEN_SUBURBS_FROM_CE..YearCe(2027.0);
/// Whether a city in `style` at `per_ha` people a built hectare in calendar `year` has garden
/// suburbs: a thin post-war Metro, Modern or Grid city ([`GARDEN_SUBURBS_FROM_CE`],
/// [`SUBURB_MAX_PER_HA`]). Its districts away from the core are laid as them
/// ([`District::suburban`]), and the terrain paints its far built ground as their lawns.
pub fn garden_suburbs(style: Style, year: YearCe, per_ha: f32) -> bool {
    SUBURBAN_YEARS.contains(&year)
        && matches!(
            style,
            Style::Metro | Style::Modern | Style::Grid | Style::Plain
        )
        && per_ha <= SUBURB_MAX_PER_HA.max(super::footprint::density_per_ha(style) as f32)
}

/// How near (m) its city's point a district is of the centre, which stays built up whatever its
/// size.
const CENTRE_M: f64 = 1_200.0;
/// The fewest districts, side against side, that stay built up beside a city's centre without
/// touching it, and how near it (m) they must come ([`suburbs`]). Fewer, or farther out, read as
/// a slab of terraces dropped among the lawns (13 districts 10 km out in Toronto's suburbs,
/// 1991); a real town out there is a recorded city with a footprint of its own.
const INNER_KNOT_DISTRICTS: usize = 5;
const INNER_KNOT_M: f64 = 3_000.0;
/// How far (m) from its point a city with garden suburbs is built up at most ([`suburbs`]): about
/// the pre-war city, inside the first car suburbs. GHSL's coreness runs on along works and
/// highways: an arm of Toronto's reached 10 km out in 1991 as a slab of terraces.
const INNER_CITY_M: f64 = 7_000.0;

/// The countries whose cities grew by garden suburbs after the war, as the recorded cities name
/// them (Prague is in "Austria" there). Everywhere else a thin modern city's outskirts are
/// built up along their streets ([`District::compact`]): Bangkok's shophouses, Nairobi's
/// Eastlands, Athens's and Moscow's flats. Until 2026-12-23 density alone decided, so Bangkok
/// (80 people a hectare in 1991) drew detached houses on lawns like Houston's.
const GARDEN_SUBURB_COUNTRIES: [&str; 21] = [
    "Australia",
    "Austria",
    "Belgium",
    "Britain",
    "Canada",
    "Denmark",
    "Finland",
    "France",
    "Germany",
    "Ireland",
    "Netherlands",
    "New Zealand",
    "Norway",
    "Puerto Rico",
    "South Africa",
    "Sweden",
    "Switzerland",
    "United Kingdom",
    "United States of America",
    "Wales",
    "Zimbabwe",
];

/// Whether `country`'s modern cities have garden suburbs ([`GARDEN_SUBURB_COUNTRIES`]).
pub fn builds_garden_suburbs(country: &str) -> bool {
    GARDEN_SUBURB_COUNTRIES.contains(&country)
}

/// The people a built hectare from which a present-day district is dense ([`District::dense`]):
/// above every Western metro's GHS-POP density (New York 103, Paris 92, Tokyo 109, Beijing 117
/// in 2020), below Delhi's (252) and Karachi's (213 in 1990).
pub const DENSE_MIN_PER_HA: f32 = 200.0;
/// The kit family a dense district builds with: rendered concrete in pale paint under flat
/// roof terraces (`data/culture/kits.json`).
pub const DENSE_FAMILY: &str = "metro-dense";
/// The share of a dense district's blocks painted in the family's second colour
/// ([`MATERIAL_MUD_BRICK`]), the rest in its first ([`MATERIAL_BAKED_BRICK`]).
pub const DENSE_PAINT_SHARE: f64 = 0.45;
/// The share of a dense block's houses painted the other way from their block.
pub const DENSE_ODD_PAINT_SHARE: f64 = 0.15;
/// A district's side, in footprint cells.
pub const DISTRICT_CELLS: u32 = 5;
/// People to a house: a household with its servants, lodgers and apprentices (London had about
/// seven a house in 1801), more in a courtyard house of the wards.
pub const PEOPLE_PER_HOUSE: f64 = 7.0;
pub const PEOPLE_PER_COURTYARD: f64 = 12.0;
/// People to a building of a compact outer district ([`District::compact`]): a narrow house or
/// shophouse whose ground floor is often a shop or a workshop, so its rows stand mostly built.
pub const PEOPLE_PER_SHOPHOUSE: f64 = 3.0;
/// How much taller the core's houses stand than the edge's (a share of the style's height).
pub const CORE_RISE: f32 = 0.6;
/// The share of medieval districts that hold a parish church.
pub const CHURCH_SHARE: f64 = 0.35;
/// A parish church: length, width and ridge height (m).
const CHURCH_M: [f64; 3] = [32.0, 13.0, 17.0];
/// The core's share in a city of town houses, and its church: length, width, and its spire's
/// least height and how much taller it may stand (m). The City of London had about fifty
/// churches on 2.6 km² after Wren, and their steeples stood over every roof.
pub const TOWN_CHURCH_SHARE: f64 = 0.95;
const TOWN_CHURCH_M: [f64; 4] = [34.0, 15.0, 34.0, 24.0];
/// [`CORE_RISE`] where the houses are already several storeys tall.
pub const TOWN_CORE_RISE: f32 = 0.22;
/// Where a town-house district's coreness passes this, alleys cut most of its blocks up
/// ([`GridLay::cut`]): courts behind the streets.
const COURTS_CORE: u8 = 80;
const ALLEY_M: f64 = 4.0;
/// The share of a town-house block's houses that stand on its emptier blocks: one long row of
/// the four.
const ONE_ROW_SHARE: f64 = 0.37;
/// The least share of its lots a town-house district builds on: at the city's edge, and how
/// much more at its centre. The people alone would leave gaps in every terrace.
const TOWN_KEEP: [f64; 2] = [0.32, 0.68];
/// The first year a Modern, Metro or Grid city's central districts lay a paved square
/// ([`District::play`] [`super::playgrounds::Era::Plaza`]): the civic squares of the
/// late-19th-century and 20th-century town.
pub const SQUARES_FROM_CE: YearCe = YearCe(1880.0);
/// The share of central districts (coreness at least [`SQUARE_CORE`]) with a square.
pub const SQUARE_SHARE: f64 = 0.3;
pub const SQUARE_CORE: u8 = 192;
/// The first year a Modern, Metro or Grid city's districts lay a hospital ([`District::hospital`]).
pub const HOSPITALS_FROM_CE: YearCe = YearCe(1880.0);
/// The share of a city's districts with a hospital: about one in twenty-five, a hospital for
/// each six square kilometres or so.
pub const HOSPITAL_SHARE: f64 = 0.04;
/// Until then a hospital is the pavilion plan's brick wards round a lawn court
/// ([`Design::WardHospital`]); from then the pale block of wards ([`Design::Hospital`]).
pub const WARD_HOSPITALS_UNTIL_CE: YearCe = YearCe(1960.0);
/// A hospital's footprint: at least, and at most (m), its block less a margin round it.
const HOSPITAL_MIN_M: [f64; 2] = [44.0, 34.0];
const HOSPITAL_MAX_M: [f64; 2] = [96.0, 72.0];
const HOSPITAL_MARGIN_M: f64 = 3.0;
/// A square's least side (m), within its block's edge.
const SQUARE_MIN_M: f64 = 24.0;
/// The share of eligible districts from [`super::worship::WORSHIP_FROM_CE`] that hold a place of
/// worship (church, mosque, temple or synagogue).
pub const WORSHIP_SHARE: f64 = 0.24;
/// The first year a Modern, Metro or Grid city lays fire and police stations.
pub const STATIONS_FROM_CE: YearCe = YearCe(1855.0);
/// The shares of districts from [`STATIONS_FROM_CE`] that lay a fire or police station.
pub const FIRE_STATION_SHARE: f64 = 0.06;
pub const POLICE_STATION_SHARE: f64 = 0.04;
/// The share of outer districts in eligible regions that hold a freestanding municipal water tower.
pub const MUNICIPAL_WATER_TOWER_SHARE: f64 = 0.03;
/// Maximum district coreness for a freestanding municipal water tower.
pub const WATER_TOWER_MAX_CORE: u8 = 180;
/// The gap (m) between neighbouring houses in a row: party walls, read as one terrace.
const PARTY_GAP_M: f64 = 0.4;

const SEED: u32 = 0xFAB1_7C17;
const STREAM_KEEP: u32 = 1;
const STREAM_HEIGHT: u32 = 2;
const STREAM_TURN: u32 = 3;
const STREAM_SHIFT: u32 = 4;
const STREAM_WIDTH: u32 = 5;
const STREAM_CHURCH: u32 = 6;
const STREAM_HOUSE_TYPE: u32 = 8;
const STREAM_PARAPET: u32 = 9;
const STREAM_PLASTER: u32 = 10;
const STREAM_FRONTAGE: u32 = 11;
const STREAM_DEPTH: u32 = 12;
const STREAM_BLOCK_HEIGHT: u32 = 13;
const STREAM_GRID: u32 = 14;
const STREAM_PLAY: u32 = 15;
const STREAM_SQUARE: u32 = 16;
const STREAM_HOSPITAL: u32 = 17;
const STREAM_WORSHIP: u32 = 18;
const STREAM_STATION: u32 = 19;
const STREAM_WATER_TOWER: u32 = 20;
const STREAM_COURTS: u32 = 21;
const STREAM_ROWS: u32 = 22;
const STREAM_BACKS: u32 = 23;
const STREAM_SCHOOL: u32 = 24;
/// The buildings behind a town-house block's streets ([`GridLay::back_ranges`]): a frontage and
/// a depth, the least clear ground on each side of a range, and their height as a share of a
/// house's where houses are narrow (mews and workshops) and where they are wide (tenements).
const BACK_M: [f64; 2] = [6.0, 7.0];
const BACK_CLEAR_M: f64 = 4.0;
const BACK_RISE: [f32; 2] = [0.52, 0.78];
/// The share of blocks with ranges behind, at the city's edge and how much more at its centre.
const BACK_SHARE: [f64; 2] = [0.3, 0.6];
/// The seed indices between a block and the parts it is cut into ([`GridLay::cut`]): past every
/// block of a district.
const CUT_STRIDE: u64 = 1 << 12;

/// Houses along one block share a modest rise or fall. This survives averaging
/// their heights into a single distant box, even on a densely built block.
fn block_rise(seed: u32, block: u64) -> f32 {
    0.88 + 0.24 * seed_unit_at(seed, STREAM_BLOCK_HEIGHT, block) as f32
}

/// A dense district's block rise: from two-thirds of the grain's height to half as much again,
/// so the far boxes of a crowded city step up and down block by block.
fn dense_block_rise(seed: u32, block: u64) -> f32 {
    0.65 + 0.85 * seed_unit_at(seed, STREAM_BLOCK_HEIGHT, block) as f32
}

/// Block statistics for the period when this part of a city was developed.
#[derive(Copy, Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct BlockSurvey {
    pub hectares: f32,
    pub grid_percent: u8,
}

/// One district of a recorded city (module docs).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct District {
    /// Bit `jj × DISTRICT_CELLS + ii` set where cell `(ii, jj)` (east, south from its
    /// north-west corner) is built.
    pub mask: u32,
    /// Its built cells' mean coreness (255 the city's centre, 1 its edge).
    pub core: u8,
    /// Its cells' side (m).
    pub cell_m: f32,
    /// The turn (radians) from the site's own frame to the city's: the city's east, as the
    /// site's frame sees it, is `(cos, −sin)` of it (an [`OrientedRect`]'s yaw).
    pub turn: f32,
    /// The city's people per built hectare ([`super::footprint::density_per_ha`]).
    pub per_ha: f32,
    /// Its streets' surfaces ([`surfaces`]): the main streets' and the lanes'.
    pub main: Surface,
    pub lanes: Surface,
    /// Where its city's car streets ring a great temple ([`temple_town::CITY_TEMPLES`]), the
    /// temple's point east and south of the district's centre (m, in the city's axes): its
    /// houses then stand in the rings ([`rings`]), not in blocks.
    pub temple: Option<[f32; 2]>,
    /// Where its city's temples open onto long straight bazaar streets
    /// ([`temple_town::BAZAAR_STREETS`]), a bit for each street laid out by the district's date:
    /// its blocks then keep off the streets, their colonnades and their temples' courts, and it
    /// raises the temples and colonnades that stand in it ([`bazaars`]).
    pub bazaars: u8,
    /// This district serves the dated port on the city’s waterfront.
    pub port: bool,
    /// The Punic and Roman districts around Byrsa have mixed courtyard plots.
    pub carthage: bool,
    /// None leaves the regional style in charge of the street layout.
    pub atlas: Option<BlockSurvey>,
    /// A playground in one of its blocks, and how it is built ([`super::playgrounds`]); or,
    /// [`super::playgrounds::Era::Plaza`], its middle block a paved square.
    pub play: Option<super::playgrounds::Era>,
    /// A hospital in one of its blocks, and its design ([`Design::WardHospital`] or
    /// [`Design::Hospital`]).
    pub hospital: Option<Design>,
    /// Its schools: their design, and how many of its blocks have one ([`schools`]).
    pub school: Option<(Design, u8)>,
    /// A place of worship in one of its blocks (church, mosque, temple or synagogue).
    pub worship: Option<Design>,
    /// A fire or police station in one of its blocks.
    pub station: Option<Design>,
    /// Whether this district holds a freestanding municipal water tower.
    pub water_tower: bool,
    /// Whether it is laid as homesteads, not streets of blocks
    /// ([`crate::settlement::maya::lays_no_streets`]).
    pub homesteads: bool,
    /// Whether it is a thin modern city's district in a country that built no garden suburbs
    /// ([`GARDEN_SUBURB_COUNTRIES`]): rows of narrow houses along its streets
    /// ([`compact_grain`]).
    pub compact: bool,
    /// The town houses a European city's streets are lined with
    /// ([`crate::settlement::europe`]).
    pub town: Option<TownHouses>,
}

/// What a city's streets are laid with (Tony asked for cobbles, 2026-12-09), drawn by the
/// terrain paint under the district's houses near the camera.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Surface {
    /// Packed earth: most streets of most cities before the 1800s, and every hutong and medina
    /// lane.
    Earth = 0,
    /// Rounded cobbles: Europe's main streets from the Middle Ages.
    Cobbles = 1,
    /// Squared setts: London's Westminster Paving Act of 1762 and the European cities after it.
    Setts = 2,
    /// Fitted stone slabs: the Roman street.
    Stone = 3,
    /// Macadam and then asphalt, from the late 1800s.
    Macadam = 4,
    /// Lime plaster: the Mesoamerican plaza and causeway.
    Plaster = 5,
    /// Ground between detached houses. Street strips have their own geometry.
    Garden = 6,
    /// A green street: pale paving with planting beds where the cars have gone (Barcelona's
    /// superblocks and green axes, [`super::skyline`]).
    Greenway = 7,
    /// A park's mown lawn, a pale path along its edge ([`super::playgrounds`]).
    Lawn = 8,
    /// A playground's sand and gravel, before painted steel.
    Sand = 9,
    /// A playground's rubber safety surface, poured or in tiles.
    Rubber = 10,
    /// A car park's asphalt, its bays marked ([`super::civic`]).
    Asphalt = 11,
    /// A school's playing field: mown turf, a white line round it.
    Pitch = 12,
    /// Poured concrete: a filling station's forecourt, a school's playground.
    Concrete = 13,
    /// A cemetery's lawn in rows of headstones ([`super::mapped_grounds`]).
    Graves = 14,
    /// A city core's plaza where a car park was ([`super::mapped_grounds`]): stone slabs in a
    /// warm mid grey, a few planting beds.
    Plaza = 15,
}

/// The year cobbled main streets give way to setts in Europe and its colonies (London's
/// Westminster Paving Act), and setts to macadam.
pub const SETTS_FROM_CE: YearCe = YearCe(1762.0);
pub const MACADAM_FROM_CE: YearCe = YearCe(1880.0);

/// The surfaces of a city of `style`'s main streets and lanes in calendar `year`.
pub fn surfaces(style: Style, year: YearCe) -> (Surface, Surface) {
    use Surface::*;
    let european = |cobbled_from: f64| {
        if year >= MACADAM_FROM_CE {
            (Macadam, Setts)
        } else if year >= SETTS_FROM_CE {
            (Setts, Cobbles)
        } else if year >= YearCe(cobbled_from) {
            (Cobbles, Earth)
        } else {
            (Earth, Earth)
        }
    };
    match style {
        Style::Medieval | Style::Modern | Style::Metro => european(f64::MIN),
        Style::Colonial => european(1800.0),
        Style::Castrum => (Stone, Stone),
        Style::Plaza => (Plaster, Earth),
        // Stone quays, squares and calli. The canals between the blocks are the city's own rii,
        // painted at their true width from their survey (`landmarks::canals::water_marks`).
        Style::Lagoon => (Stone, Stone),
        Style::Wards if year >= YearCe(1900.0) => (Macadam, Earth),
        // A plan of no one culture's: earth until the paved modern road.
        Style::Grid | Style::Plain if year >= MACADAM_FROM_CE => (Macadam, Earth),
        _ => (Earth, Earth),
    }
}

impl Surface {
    /// The paint's code for a district's surfaces and its main streets' width (m): the main
    /// streets' surface in bits 0–3, the lanes' in 4–7, the width in 8–15.
    pub fn code(main: Surface, lanes: Surface, main_m: f64) -> u32 {
        main as u32 | (lanes as u32) << 4 | (main_m.round().clamp(0.0, 255.0) as u32) << 8
    }
}

/// A paved rect's code bit (above [`Surface::code`]'s) that lays it over the district it lies
/// in: the paint keeps it wherever the rect reaches, not the rect the pixel lies deepest in (a
/// green street through a skyline district).
pub const STREET_OVER: u32 = 1 << 16;

impl District {
    /// Whether it is a crowded present-day district ([`DENSE_MIN_PER_HA`] people a hectare or
    /// more, as GHS-POP counts Karachi, Mumbai, Dhaka or Delhi): packed plots of rendered
    /// concrete walk-ups under flat roofs ([`dense_grain`], [`DENSE_FAMILY`]), not the
    /// terraces of brick under dark roofs that a Metro or Modern city's thinner districts keep.
    pub fn dense(&self, style: Style) -> bool {
        matches!(style, Style::Metro | Style::Modern)
            && self.town.is_none()
            && self.per_ha >= DENSE_MIN_PER_HA
    }

    /// Whether its houses are painted concrete under flat roofs ([`DENSE_FAMILY`]): a dense
    /// district's walk-ups, a compact one's rows.
    fn painted(&self, style: Style) -> bool {
        self.dense(style) || self.compact
    }

    /// Whether it lays garden suburbs, which leave compact centres and authored plans alone.
    /// GHSL built fraction often saturates even kilometres outside downtown,
    /// so it is combined with distance from the recorded city centre. A city whose real density
    /// raised it past its style's and past [`SUBURB_MAX_PER_HA`] lays none: Karachi's and
    /// Dhaka's outskirts are as crowded as their centres.
    fn suburban(&self, style: Style, year: YearCe, distance: f64) -> bool {
        garden_suburbs(style, year, self.per_ha)
            && (self.core < 160 || (distance > CENTRE_M && self.core < 200))
    }

    /// Its side (m).
    pub fn side_m(&self) -> f64 {
        f64::from(self.cell_m) * f64::from(DISTRICT_CELLS)
    }

    /// The area of its built cells (km²).
    pub fn built_km2(&self) -> f64 {
        f64::from(self.mask.count_ones()) * f64::from(self.cell_m).powi(2) / 1e6
    }

    /// Whether cell `(ii, jj)` is built.
    pub fn built(&self, ii: i64, jj: i64) -> bool {
        let n = i64::from(DISTRICT_CELLS);
        (0..n).contains(&ii) && (0..n).contains(&jj) && self.mask >> (jj * n + ii) & 1 == 1
    }

    /// Whether the district-local point `(u, v)` (east and south of its centre, m) lies on a
    /// built cell.
    pub fn built_at(&self, u: f64, v: f64) -> bool {
        let half = self.side_m() / 2.0;
        let c = f64::from(self.cell_m);
        self.built(
            ((u + half) / c).floor() as i64,
            ((v + half) / c).floor() as i64,
        )
    }

    /// Whether its city's great temple stands in it (its rings' centre, on the half-open
    /// square of its ground).
    pub fn holds_temple(&self) -> bool {
        let half = self.side_m() / 2.0;
        self.temple
            .is_some_and(|t| t.iter().all(|&c| (-half..half).contains(&f64::from(c))))
    }

    /// How many houses its people need: its built area at the city's density, denser toward
    /// the core.
    pub fn houses_wanted(&self, style: Style) -> f64 {
        let ha = f64::from(self.mask.count_ones()) * f64::from(self.cell_m).powi(2) / 1e4;
        let core = 0.6 + 0.8 * f64::from(self.core) / 255.0;
        let per_house = if style == Style::Wards {
            PEOPLE_PER_COURTYARD
        } else if self.compact {
            PEOPLE_PER_SHOPHOUSE
        } else {
            PEOPLE_PER_HOUSE
        };
        ha * f64::from(self.per_ha) * core / per_house
    }
}

/// How a block's houses stand.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Fill {
    /// In rows along the block's sides, wall to wall, the yards behind them open.
    Rows,
    /// Plots filling the whole block.
    Packed,
}

/// A style's city grain: its blocks, streets and houses.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Grain {
    /// A block's length along the city's east and its depth (m, before the district's span
    /// spreads them evenly).
    pub block_m: [f64; 2],
    pub street_m: f64,
    /// The main streets along the district's edges.
    pub main_m: f64,
    /// A house's frontage on its street and its depth (m).
    pub house_m: [f64; 2],
    pub fill: Fill,
    /// The most a block turns off the grid (radians), and its row's cross lanes shift along it
    /// (m): the crooked lanes.
    pub block_turn: f64,
    pub block_shift_m: f64,
    pub height_m: [f32; 2],
    pub form: FormId,
    pub material: MaterialId,
    /// Whether the core's houses rise above the edge's ([`CORE_RISE`]).
    pub rises: bool,
}

/// A dense district's grain ([`District::dense`]): small blocks packed with plots, each a
/// walk-up of two to six storeys under a flat roof, wall to wall on narrow lanes.
pub fn dense_grain() -> Grain {
    Grain {
        block_m: [80.0, 50.0],
        street_m: 6.0,
        main_m: 14.0,
        house_m: [10.0, 14.0],
        fill: Fill::Packed,
        block_turn: 0.0,
        block_shift_m: 0.0,
        height_m: [6.0, 19.0],
        form: FORM_HOUSE,
        material: MATERIAL_BAKED_BRICK,
        rises: true,
    }
}

/// A compact district's grain ([`District::compact`]): rows of narrow houses and shophouses of
/// one to five storeys, three on the whole, under flat roofs, wall to wall along their streets, yards behind them.
pub fn compact_grain() -> Grain {
    Grain {
        block_m: [90.0, 50.0],
        street_m: 8.0,
        main_m: 16.0,
        house_m: [6.5, 13.0],
        fill: Fill::Rows,
        height_m: [5.0, 12.0],
        rises: false,
        ..dense_grain()
    }
}

/// The city grain of `style` (the plan's table; the town grids' houses).
pub fn grain(style: Style) -> Grain {
    let base = Grain {
        block_m: [90.0, 60.0],
        street_m: 6.0,
        main_m: 12.0,
        house_m: [10.0, 12.0],
        fill: Fill::Rows,
        block_turn: 0.0,
        block_shift_m: 0.0,
        height_m: [6.0, 9.0],
        form: FORM_HOUSE,
        material: MATERIAL_BAKED_BRICK,
        rises: true,
    };
    match style {
        // Burgage plots: narrow frontages wall to wall on crooked streets, long yards behind.
        Style::Medieval => Grain {
            block_m: [120.0, 70.0],
            street_m: 6.0,
            main_m: 11.0,
            house_m: [8.5, 12.0],
            block_turn: 0.03,
            block_shift_m: 30.0,
            height_m: [6.5, 9.0],
            form: FORM_SHELTER,
            material: MATERIAL_MUD_BRICK,
            ..base
        },
        // Venice: small blocks of houses wall to wall, three or four storeys, each block turned
        // its own way (the islands of the parishes), narrow stone calli between them; the rii are
        // the surveyed canals, painted.
        Style::Lagoon => Grain {
            block_m: [60.0, 45.0],
            street_m: 8.0,
            main_m: 12.0,
            house_m: [9.0, 11.0],
            fill: Fill::Packed,
            block_turn: 0.45,
            block_shift_m: 25.0,
            height_m: [9.0, 14.0],
            rises: false,
            ..base
        },
        // Hutong strips between lanes running east to west, single-storey courtyard houses
        // back to back; the broad avenues on the district edges.
        Style::Wards => Grain {
            block_m: [180.0, 70.0],
            street_m: 6.0,
            main_m: 28.0,
            house_m: [22.0, 30.0],
            fill: Fill::Packed,
            height_m: [4.0, 5.5],
            form: FORM_COURTYARD_HOUSE,
            rises: false,
            ..base
        },
        // Small blocks of courtyard houses wall to wall on narrow, wandering lanes.
        Style::Medina => Grain {
            block_m: [60.0, 45.0],
            street_m: 3.0,
            main_m: 7.0,
            house_m: [13.0, 13.0],
            fill: Fill::Packed,
            block_turn: 0.06,
            block_shift_m: 20.0,
            height_m: [5.0, 7.0],
            form: FORM_COURTYARD_HOUSE,
            material: MATERIAL_MUD_BRICK,
            rises: false,
        },
        // Mud-brick houses packed along crooked lanes.
        Style::Tell | Style::Packed => Grain {
            block_m: [50.0, 40.0],
            street_m: 3.0,
            main_m: 7.0,
            house_m: [9.0, 9.0],
            fill: Fill::Packed,
            block_turn: 0.06,
            block_shift_m: 15.0,
            height_m: [3.5, 6.0],
            form: FORM_COURTYARD_HOUSE,
            material: MATERIAL_MUD_BRICK,
            rises: false,
        },
        // Long blocks of houses back to back on the compass.
        Style::Hippodamian => Grain {
            block_m: [90.0, 36.0],
            street_m: 5.0,
            main_m: 9.0,
            house_m: [17.0, 17.0],
            fill: Fill::Packed,
            height_m: [5.0, 7.0],
            form: FORM_COURTYARD_HOUSE,
            rises: false,
            ..base
        },
        // Insulae.
        Style::Castrum => Grain {
            block_m: [75.0, 75.0],
            street_m: 6.0,
            main_m: 10.0,
            house_m: [15.0, 15.0],
            fill: Fill::Packed,
            height_m: [6.0, 10.0],
            form: FORM_COURTYARD_HOUSE,
            ..base
        },
        // A temple town's districts: long blocks of row houses back to back between car
        // streets, square to the compass; in rings round the temple where the city's car
        // streets ring one ([`rings`]).
        Style::TempleTown => Grain {
            block_m: [120.0, 34.0],
            street_m: 9.0,
            main_m: 12.0,
            house_m: [7.5, 15.0],
            height_m: [4.0, 6.5],
            material: MATERIAL_MUD_BRICK,
            rises: false,
            ..base
        },
        // House lots with yards, loosely aligned.
        Style::Plaza
        | Style::Ring
        | Style::Homesteads
        | Style::Spheres
        | Style::Terraces
        | Style::Longhouses
        | Style::Stockade => Grain {
            block_m: [60.0, 60.0],
            street_m: 4.0,
            main_m: 8.0,
            house_m: [12.0, 10.0],
            fill: Fill::Packed,
            block_turn: 0.05,
            block_shift_m: 15.0,
            height_m: [3.0, 5.0],
            material: MATERIAL_MUD_BRICK,
            rises: false,
            ..base
        },
        // Edo, Kyoto and Osaka: machiya wall to wall on narrow frontages along a grid of
        // streets, two storeys under tile (`japan::mix` keeps them under tile from 1720).
        Style::Machi => Grain {
            block_m: [120.0, 60.0],
            street_m: 5.0,
            main_m: 9.0,
            house_m: [7.5, 14.0],
            fill: Fill::Packed,
            block_turn: 0.0,
            block_shift_m: 0.0,
            height_m: [6.0, 8.0],
            form: FORM_SHELTER,
            material: MATERIAL_BAKED_BRICK,
            rises: false,
        },
        // Madagascar's towns: gabled houses on their own plots on the hills, gardens and
        // rice terraces between (Antananarivo); each house's way of building is mixed by
        // `madagascar::mix`.
        Style::Malagasy | Style::Kampong => Grain {
            block_m: [70.0, 50.0],
            street_m: 4.0,
            main_m: 8.0,
            house_m: [13.0, 11.0],
            fill: Fill::Packed,
            block_turn: 0.05,
            block_shift_m: 12.0,
            height_m: [7.0, 10.0],
            material: MATERIAL_MUD_BRICK,
            rises: false,
            ..base
        },
        // The cuadra: square blocks on wide streets, houses round their sides.
        Style::Colonial | Style::Frontier => Grain {
            block_m: [100.0, 100.0],
            street_m: 10.0,
            main_m: 14.0,
            house_m: [12.0, 14.0],
            height_m: [6.0, 8.5],
            form: FORM_SHELTER,
            material: MATERIAL_MUD_BRICK,
            ..base
        },
        // Terraced rows on long blocks, several storeys toward the centre.
        Style::Modern | Style::Metro => Grain {
            block_m: [130.0, 60.0],
            street_m: 12.0,
            main_m: 20.0,
            house_m: [7.0, 11.0],
            height_m: [8.0, 12.0],
            ..base
        },
        Style::Grid | Style::Plain => base,
    }
}

/// Give the built district nearest a documented harbour the city's landing.
fn port_district(
    fp: &CityFootprint,
    inputs: &SiteInputs,
    basis: &FrameBasis,
    districts: &[([i32; 2], District)],
) -> Option<[i32; 2]> {
    #[derive(serde::Deserialize)]
    struct Port {
        landing_for: Option<String>,
        at: [f64; 2],
        era: [String; 2],
    }
    #[derive(serde::Deserialize)]
    struct Table {
        ports: Vec<Port>,
    }
    type DatedPort = (String, [f64; 2], std::ops::Range<YearCe>);
    static PORTS: std::sync::LazyLock<Vec<DatedPort>> = std::sync::LazyLock::new(|| {
        let table: Table =
            serde_json::from_str(include_str!("../../../../../data/culture/ports.json"))
                .expect("port catalogue");
        table
            .ports
            .into_iter()
            .filter_map(|p| {
                let city = p.landing_for?;
                let [from, to] = p
                    .era
                    .map(|s| crate::maritime::parse_year(&s).expect("port era"));
                Some((city, p.at, from.date()..to.date() + 1.0))
            })
            .collect()
    });
    let (_, [lat, lon], _) = PORTS
        .iter()
        .find(|(city, _, years)| *city == fp.name && years.contains(&inputs.age().date()))?;
    let (x, z) = fp
        .frame
        .dir_to_local(geo_to_render(latlon_to_geo(*lat, *lon)))?;
    // A surveyed district can contain built cells even when its centre is in
    // the basin. Start the path on dry ground within reach of this harbour.
    districts
        .iter()
        .filter_map(|&(ab, _)| {
            let [cx, cz] = district_local(fp, ab);
            let distance = (cx - x).hypot(cz - z);
            if distance > crate::maritime::harbours::SHORE_REACH_M {
                return None;
            }
            let (east, south) = basis.dir_to_local(district_centre(fp, ab))?;
            let water = crate::maritime::drawn::drawn_water_at(
                inputs.grid,
                bevy_math::DVec2::new(east, south),
            );
            matches!(water, crate::maritime::drawn::DrawnWater::Dry).then_some((distance, ab))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, ab)| ab)
}

/// The last count of a city's people before its garden suburbs ([`GARDEN_SUBURBS_FROM_CE`]).
const BEFORE_SUBURBS_CE: YearCe = YearCe(1950.0);
/// How near (km) its recorded city's point a footprint of the same name stands.
const SAME_CITY_KM: f64 = 20.0;

/// A step over ground nobody built on costs this many times one through the city. The broad river
/// off Montreal kept Longueuil a village until its bridges filled with commuters.
const GAP_FACTOR: u32 = 10;

/// The districts `fp`'s city covered before its garden suburbs: those nearest its point by the way
/// through the city ([`way_from_centre`]), until they hold its people of [`BEFORE_SUBURBS_CE`] at
/// the density its own outline had then ([`super::footprint::density_per_ha`]). Montreal's Plateau
/// and Rosemont stood as detached houses on lawns in 1991, and the city looked smaller than in
/// 1929 (Tony, 2026-12-30).
///
/// Found once a footprint and kept with it: each tile of a region asks for all of them, and
/// walking a big city's cells again made Lower Manhattan's tiles take three times as long.
fn before_suburbs<'a>(
    fp: &'a CityFootprint,
    districts: &[([i32; 2], District)],
) -> &'a BTreeSet<[i32; 2]> {
    fp.before_suburbs
        .0
        .get_or_init(|| find_before_suburbs(fp, districts))
}

/// What [`before_suburbs`] found of a footprint. A copy starts without it, as its cells may be
/// changed.
#[derive(Debug, Default)]
pub struct BeforeSuburbs(std::sync::OnceLock<BTreeSet<[i32; 2]>>);

impl Clone for BeforeSuburbs {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// It follows from the footprint's other fields.
impl PartialEq for BeforeSuburbs {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

fn find_before_suburbs(
    fp: &CityFootprint,
    districts: &[([i32; 2], District)],
) -> BTreeSet<[i32; 2]> {
    let point = render_to_geo(RenderDir(fp.frame.center)).0;
    let near = (SAME_CITY_KM / crate::geo::EARTH_RADIUS_KM).cos();
    let people = crate::settlement::recorded::shipped_cities()
        .iter()
        .filter(|c| c.name == fp.name && c.centre.0.dot(point) > near)
        // A city that moved has a record for each of its centres; only the last has this year.
        .find_map(|c| c.people_in(BEFORE_SUBURBS_CE));
    people.map_or_else(BTreeSet::new, |people| {
        nearest_holding(fp, districts, people)
    })
}

/// The districts of `fp` nearest its point that hold `people` at a pre-war city's density.
fn nearest_holding(
    fp: &CityFootprint,
    districts: &[([i32; 2], District)],
    people: f64,
) -> BTreeSet<[i32; 2]> {
    let ways = way_from_centre(fp);
    let mut outward: Vec<_> = districts
        .iter()
        .map(|&([a, b], d)| {
            let cells = (0..DISTRICT_CELLS.pow(2)).filter(|bit| d.mask >> bit & 1 == 1);
            let way: u64 = cells
                .map(|bit| {
                    let i = a as u32 * DISTRICT_CELLS + bit % DISTRICT_CELLS;
                    let j = b as u32 * DISTRICT_CELLS + bit / DISTRICT_CELLS;
                    u64::from(ways[(j * fp.side() + i) as usize])
                })
                .sum();
            let built = d.mask.count_ones();
            (way / u64::from(built.max(1)), [a, b], built)
        })
        .collect();
    outward.sort_unstable();
    let cell_ha = fp.cell_m.powi(2) / 1e4;
    let mut left_ha = people / super::footprint::density_per_ha(Style::Modern);
    outward
        .into_iter()
        .take_while(|&(_, _, built)| {
            let ha = f64::from(built) * cell_ha;
            let whole = left_ha >= 0.5 * ha;
            left_ha -= ha;
            whole
        })
        .map(|(_, ab, _)| ab)
        .collect()
}

/// How far each cell of `fp` lies from its point by the easiest way, in tenths of a cell: straight
/// or slantwise from cell to cell, [`GAP_FACTOR`] times as far where nothing is built.
fn way_from_centre(fp: &CityFootprint) -> Vec<u32> {
    let side = fp.side();
    let mut ways = vec![u32::MAX; fp.cells.len()];
    let mut heap = BinaryHeap::from([Reverse((0, fp.half, fp.half))]);
    while let Some(Reverse((way, i, j))) = heap.pop() {
        if i >= side || j >= side || way >= ways[(j * side + i) as usize] {
            continue;
        }
        ways[(j * side + i) as usize] = way;
        for (di, dj) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            let (Some(i), Some(j)) = (i.checked_add_signed(di), j.checked_add_signed(dj)) else {
                continue;
            };
            if i >= side || j >= side {
                continue;
            }
            let cell = (j * side + i) as usize;
            let step = if di != 0 && dj != 0 { 14 } else { 10 };
            let step = if fp.cells[cell] == 0 {
                step * GAP_FACTOR
            } else {
                step
            };
            if way + step < ways[cell] {
                heap.push(Reverse((way + step, i, j)));
            }
        }
    }
    ways
}

/// The districts of `fp` laid as garden suburbs in `year`, by their index: those that
/// [`District::suburban`] says and no tower of a survey stands in, all those past
/// [`INNER_CITY_M`], and any knot of built-up districts out among them that isn't the city's
/// centre or close to it ([`INNER_KNOT_DISTRICTS`]). What the city covered before the suburbs
/// stays built up ([`before_suburbs`]). A single district just past the cut-off stood as a square of
/// terraces a kilometre or two wide in the middle of the houses (Nairobi in 1991, 2026-12-23;
/// 2,600 such squares round 263 cities at that stop).
fn suburbs(
    fp: &CityFootprint,
    districts: &[([i32; 2], District)],
    age: crate::deep_time::YearsBp,
) -> BTreeSet<[i32; 2]> {
    let year = age.date();
    if !fp.garden_suburbs || !garden_suburbs(fp.style, year, fp.people_per_ha as f32) {
        return BTreeSet::new();
    }
    let from_centre = |ab: [i32; 2]| {
        let [u, v] = district_local(fp, ab);
        u.hypot(v)
    };
    let old = before_suburbs(fp, districts);
    let (mut suburbs, mut built_up) = (BTreeSet::new(), BTreeSet::new());
    for &(ab, district) in districts {
        if old.contains(&ab) {
            continue;
        }
        let distance = from_centre(ab);
        // Office towers stand downtown, however low their district's coreness.
        let downtown = || {
            let half_diagonal = district.side_m() * std::f64::consts::FRAC_1_SQRT_2;
            super::skyline::towers_near(district_centre(fp, ab), age, half_diagonal)
        };
        if distance > INNER_CITY_M || (district.suburban(fp.style, year, distance) && !downtown()) {
            suburbs.insert(ab);
        } else {
            built_up.insert(ab);
        }
    }
    while let Some(first) = built_up.pop_first() {
        let mut knot = vec![first];
        let mut next = 0;
        while let Some(&[a, b]) = knot.get(next) {
            next += 1;
            for beside in [[a - 1, b], [a + 1, b], [a, b - 1], [a, b + 1]] {
                if built_up.remove(&beside) {
                    knot.push(beside);
                }
            }
        }
        let nearest = knot
            .iter()
            .map(|&ab| from_centre(ab))
            .fold(f64::MAX, f64::min);
        // What touches the old city is more of it.
        let joined = knot.iter().any(|&[a, b]| {
            nearest <= INNER_CITY_M
                && [[a - 1, b], [a + 1, b], [a, b - 1], [a, b + 1]]
                    .iter()
                    .any(|beside| old.contains(beside))
        });
        let central = joined
            || nearest <= CENTRE_M
            || (nearest <= INNER_KNOT_M && knot.len() >= INNER_KNOT_DISTRICTS);
        if !central {
            suburbs.extend(knot);
        }
    }
    suburbs
}

/// The districts of the region's recorded cities whose centres lie in `tile`, as sites.
pub fn sites_in(inputs: &SiteInputs, basis: &FrameBasis, tile: TileRect) -> Vec<Site> {
    let fps = region_footprints(inputs.grid);
    let age = inputs.age();
    let mut out = Vec::new();
    for fp in fps.iter() {
        let temple = temple_of(fp);
        let bazaars = if fp.style == Style::TempleTown {
            temple_town::city_bazaars(&fp.name, age.date())
        } else {
            0
        };
        let districts = districts(fp);
        let port = port_district(fp, inputs, basis, &districts);
        let suburbs = suburbs(fp, &districts, age);
        for (ab, district) in districts {
            let centre = district_centre(fp, ab);
            let Some((x, z)) = basis.dir_to_local(centre) else {
                continue;
            };
            if !tile.contains(x, z) {
                continue;
            }
            let Some(turn) = turn_at(fp, centre) else {
                continue;
            };
            let year = age.date();
            let (lat, lon) = geo_to_latlon(render_to_geo(centre));
            // Toronto's bay-and-gable houses have gardens, as its suburbs do.
            let has_brownstones = {
                use crate::settlement::architecture::{brownstone_share, rowhouse_at};
                brownstone_share(lat, lon, year) > 0.0 && !rowhouse_at(lat, lon).is_bay_and_gable()
            };
            let override_style = historic_district_override(fp.style, year, lat, lon);
            let (style, main, lanes) = if let Some((ov_style, _)) = override_style {
                let (main, lanes) = surfaces(ov_style, year);
                (ov_style, main, lanes)
            } else if !has_brownstones && suburbs.contains(&ab) {
                (Style::Metro, Surface::Garden, Surface::Garden)
            } else {
                let (main, lanes) = surfaces(fp.style, year);
                (fp.style, main, lanes)
            };
            let compact = override_style.is_none()
                && !fp.garden_suburbs
                && matches!(style, Style::Metro | Style::Modern)
                && SUBURBAN_YEARS.contains(&year)
                && !district.dense(style);
            let seed = hash3([ab[0], ab[1], fp.seed as i32], SEED);
            let port = port == Some(ab);
            // A ringed temple city's districts are rings, a bazaar city's its streets, and the
            // port's its quays.
            let plain = temple.is_none() && bazaars == 0 && !port && !district.carthage;
            let suburban = main == Surface::Garden;
            let district = District {
                turn,
                main,
                lanes,
                temple: temple.map(|t| temple_from(fp, ab, t)),
                bazaars,
                port,
                play: if plain && square(style, year, district.core, seed) {
                    Some(super::playgrounds::Era::Plaza)
                } else {
                    plain
                        .then(|| super::playgrounds::hosts(style, year, seed))
                        .flatten()
                },
                hospital: plain.then(|| hospital(style, year, seed)).flatten(),
                school: (plain && !suburban)
                    .then(|| schools::schools(style, year, [lat, lon], district.built_km2(), seed))
                    .flatten(),
                worship: (plain && !suburban)
                    .then(|| worship(style, year, lat, lon, seed))
                    .flatten(),
                station: (plain && !suburban)
                    .then(|| station(style, year, seed))
                    .flatten(),
                water_tower: plain
                    && !suburban
                    && district_water_tower(style, year, district.core, lat, lon, seed),
                homesteads: crate::settlement::maya::lays_no_streets(
                    style,
                    render_to_geo(centre),
                    age,
                ),
                ..district
            };
            let geo = render_to_geo(centre);
            let family = override_style.map_or_else(
                || crate::settlement::coverage::family_at(geo, age, Tier::Town, style),
                |(_, family)| family,
            );
            // Streets of town houses where the family is theirs, and still in the present-day
            // city that grew round them. A suburb has its own houses.
            let kept = style == Style::Metro && override_style.is_none();
            let town = if kept {
                europe::kept_at(lat, lon, year)
            } else {
                europe::kind_at(lat, lon, year).filter(|kind| kind.family() == family)
            }
            .filter(|_| !suburban);
            let family = town.map_or(family, europe::TownHouses::family);
            let district = District {
                town,
                compact: compact && town.is_none(),
                ..district
            };
            let family = match family {
                "metro" | "modern" if district.painted(style) => DENSE_FAMILY,
                family => family,
            };
            out.push(Site {
                origin: SiteOrigin::Fabric(district),
                tier: Tier::Town,
                kit: inputs.kits.for_family(family),
                centre,
                seed,
                buildings: district.houses_wanted(style).round() as u32,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: Setting::OPEN,
                style,
                room_m: None,
            });
        }
    }
    out
}

/// Whether a district of `style` in `year` whose built cells' mean coreness is `core` gives its
/// middle block to a paved square ([`SQUARES_FROM_CE`]).
pub fn square(style: Style, year: YearCe, core: u8, seed: u32) -> bool {
    matches!(
        style,
        Style::Modern | Style::Metro | Style::Grid | Style::Plain
    ) && year >= SQUARES_FROM_CE
        && core >= SQUARE_CORE
        && seed_unit_at(seed, STREAM_SQUARE, 0) < SQUARE_SHARE
}

/// The hospital a district of `style` in `year` gives a block to, if any ([`HOSPITAL_SHARE`]).
pub fn hospital(style: Style, year: YearCe, seed: u32) -> Option<Design> {
    (matches!(
        style,
        Style::Modern | Style::Metro | Style::Grid | Style::Plain
    ) && year >= HOSPITALS_FROM_CE
        && seed_unit_at(seed, STREAM_HOSPITAL, 0) < HOSPITAL_SHARE)
        .then_some(if year < WARD_HOSPITALS_UNTIL_CE {
            Design::WardHospital
        } else {
            Design::Hospital
        })
}

mod historic;
pub mod schools;

pub(in crate::settlement) fn has_historic_quarter_at(year: YearCe, lat: f64, lon: f64) -> bool {
    historic::district(year, lat, lon).is_some()
}

/// City-specific historic core preservation, classical stone grid, and 19th/20th-century
/// boulevard transitions (Yazd, Cairo, Alexandria, and Damascus).
fn historic_district_override(
    base_style: Style,
    year: YearCe,
    lat: f64,
    lon: f64,
) -> Option<(Style, &'static str)> {
    let modern = matches!(base_style, Style::Modern | Style::Metro);
    if modern && super::badgir::in_yazd_historic_core(lat, lon) {
        return Some((Style::Medina, "near-east-mud-brick"));
    }
    if modern && super::cairo::in_cairo_historic_core(lat, lon) {
        return Some((Style::Medina, "egyptian-mud-brick"));
    }
    if base_style == Style::Medina
        && year >= super::cairo::KHEDIVIAL_DOWNTOWN_FROM_CE
        && super::cairo::in_cairo_khedivial_downtown(lat, lon)
    {
        return Some((Style::Metro, DENSE_FAMILY));
    }
    if let Some(ov) = alexandria_district_override(base_style, year, lat, lon) {
        return Some(ov);
    }
    damascus_district_override(base_style, year, lat, lon)
        .or_else(|| historic::district(year, lat, lon))
}

fn alexandria_district_override(
    base_style: Style,
    year: YearCe,
    lat: f64,
    lon: f64,
) -> Option<(Style, &'static str)> {
    use super::alexandria as alx;
    if (alx::HELLENISTIC_ROMAN_FROM_CE..alx::HELLENISTIC_ROMAN_UNTIL_CE).contains(&year)
        && alx::in_alexandria_ancient_city(lat, lon)
    {
        let st = if year < alx::ROMAN_FROM_CE {
            Style::Hippodamian
        } else {
            Style::Castrum
        };
        return Some((st, "mediterranean-stone"));
    }
    if matches!(base_style, Style::Modern | Style::Metro)
        && alx::in_alexandria_turkish_town(lat, lon)
    {
        return Some((Style::Medina, "egyptian-mud-brick"));
    }
    if base_style == Style::Medina
        && year >= alx::CORNICHE_BELLE_EPOQUE_FROM_CE
        && alx::in_alexandria_corniche_downtown(lat, lon)
    {
        return Some((Style::Metro, DENSE_FAMILY));
    }
    None
}

fn damascus_district_override(
    base_style: Style,
    year: YearCe,
    lat: f64,
    lon: f64,
) -> Option<(Style, &'static str)> {
    use super::damascus as dam;
    if (dam::CLASSICAL_FROM_CE..dam::CLASSICAL_UNTIL_CE).contains(&year)
        && dam::in_damascus_old_city(lat, lon)
    {
        let st = if year < dam::ROMAN_FROM_CE {
            Style::Hippodamian
        } else {
            Style::Castrum
        };
        return Some((st, "mediterranean-stone"));
    }
    if matches!(base_style, Style::Modern | Style::Metro) && dam::in_damascus_old_city(lat, lon) {
        return Some((Style::Medina, "near-east-mud-brick"));
    }
    if base_style == Style::Medina
        && year >= dam::MANDATE_NEW_TOWN_FROM_CE
        && dam::in_damascus_modern_boulevards(lat, lon)
    {
        return Some((Style::Metro, DENSE_FAMILY));
    }
    None
}

/// The place of worship a district of `style` in `year` at `(lat, lon)` gives a block to, if any
/// ([`WORSHIP_SHARE`]).
pub fn worship(style: Style, year: YearCe, lat: f64, lon: f64, seed: u32) -> Option<Design> {
    if super::cairo::in_cairo_historic_core(lat, lon)
        && year >= super::cairo::THOUSAND_MINARETS_FROM_CE
        && matches!(style, Style::Medina | Style::Modern | Style::Metro)
    {
        return (seed_unit_at(seed, STREAM_WORSHIP, 0) < super::cairo::CAIRO_MOSQUE_SHARE)
            .then_some(Design::Mosque);
    }
    if super::damascus::in_damascus_old_city(lat, lon)
        && year >= super::damascus::HISTORIC_MOSQUES_FROM_CE
        && matches!(style, Style::Medina | Style::Modern | Style::Metro)
    {
        return (seed_unit_at(seed, STREAM_WORSHIP, 0) < super::damascus::DAMASCUS_MOSQUE_SHARE)
            .then_some(Design::Mosque);
    }
    (matches!(
        style,
        Style::Modern | Style::Metro | Style::Grid | Style::Plain | Style::Colonial | Style::Medina
    ) && year >= super::worship::WORSHIP_FROM_CE
        && seed_unit_at(seed, STREAM_WORSHIP, 0) < WORSHIP_SHARE)
        .then(|| {
            super::worship::design_for(super::worship::faith_at(lat, lon, year, seed), lat, lon)
        })
}

/// The fire or police station a district of `style` in `year` gives a block to, if any
/// ([`STATIONS_FROM_CE`]).
pub fn station(style: Style, year: YearCe, seed: u32) -> Option<Design> {
    if !matches!(
        style,
        Style::Modern | Style::Metro | Style::Grid | Style::Plain
    ) || year < STATIONS_FROM_CE
    {
        return None;
    }
    let draw = seed_unit_at(seed, STREAM_STATION, 0);
    if draw < FIRE_STATION_SHARE {
        Some(Design::FireStation)
    } else if draw < FIRE_STATION_SHARE + POLICE_STATION_SHARE {
        Some(Design::PoliceStation)
    } else {
        None
    }
}

/// Whether a district of `style` in `year` with `core` at `(lat, lon)` holds a freestanding
/// municipal water tower ([`MUNICIPAL_WATER_TOWER_SHARE`]).
pub fn district_water_tower(
    style: Style,
    year: YearCe,
    core: u8,
    lat: f64,
    lon: f64,
    seed: u32,
) -> bool {
    matches!(
        style,
        Style::Modern | Style::Metro | Style::Grid | Style::Plain
    ) && core < WATER_TOWER_MAX_CORE
        && super::water_tower::municipal_region(lat, lon, year)
        && seed_unit_at(seed, STREAM_WATER_TOWER, 0) < MUNICIPAL_WATER_TOWER_SHARE
}

/// `fp`'s districts with a built cell, by their index `(a, b)` (east, south), their turn not
/// yet found.
pub fn districts(fp: &CityFootprint) -> Vec<([i32; 2], District)> {
    let side = fp.side();
    let n = DISTRICT_CELLS;
    let count = side.div_ceil(n);
    let mut out = Vec::new();
    for b in 0..count {
        for a in 0..count {
            let (mut mask, mut core, mut built) = (0u32, 0u32, 0u32);
            for jj in 0..n {
                for ii in 0..n {
                    let (i, j) = (a * n + ii, b * n + jj);
                    if i >= side || j >= side {
                        continue;
                    }
                    let c = fp.cells[(j * side + i) as usize];
                    if c > 0 {
                        mask |= 1 << (jj * n + ii);
                        core += u32::from(c);
                        built += 1;
                    }
                }
            }
            if built == 0 {
                continue;
            }
            let core = (core / built) as u8;
            out.push((
                [a as i32, b as i32],
                District {
                    mask,
                    core,
                    atlas: fp.atlas[usize::from(core < crate::settlement::atlas::MIDPOINT)],
                    cell_m: fp.cell_m as f32,
                    turn: 0.0,
                    per_ha: fp.people_per_ha as f32,
                    main: Surface::Earth,
                    lanes: Surface::Earth,
                    temple: None,
                    bazaars: 0,
                    port: false,
                    carthage: fp.name == "Carthage"
                        && matches!(fp.style, Style::Hippodamian | Style::Castrum),
                    play: None,
                    hospital: None,
                    school: None,
                    worship: None,
                    station: None,
                    water_tower: false,
                    homesteads: false,
                    compact: false,
                    town: None,
                },
            ));
        }
    }
    out
}

/// District `ab`'s centre.
pub fn district_centre(fp: &CityFootprint, ab: [i32; 2]) -> RenderDir {
    let [x, z] = district_local(fp, ab);
    fp.frame.local_to_dir(x, z)
}

/// District `ab`'s centre in its city's frame (m, east and south of the city's point).
fn district_local(fp: &CityFootprint, ab: [i32; 2]) -> [f64; 2] {
    let n = f64::from(DISTRICT_CELLS);
    let at = |k: i32| (f64::from(k) * n + n / 2.0 - f64::from(fp.half)) * fp.cell_m;
    [at(ab[0]), at(ab[1])]
}

/// The point of `fp`'s great temple in its frame, where it is a temple town whose car streets
/// ring one ([`temple_town::city_temple`]).
pub fn temple_of(fp: &CityFootprint) -> Option<[f64; 2]> {
    if fp.style != Style::TempleTown {
        return None;
    }
    let [lat, lon] = temple_town::city_temple(&fp.name)?;
    let (x, z) = fp
        .frame
        .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
    Some([x, z])
}

/// The temple at `temple` in `fp`'s frame, from district `ab`'s centre ([`District::temple`]).
pub fn temple_from(fp: &CityFootprint, ab: [i32; 2], temple: [f64; 2]) -> [f32; 2] {
    let [x, z] = district_local(fp, ab);
    [(temple[0] - x) as f32, (temple[1] - z) as f32]
}

/// The turn from the tangent frame at `centre` to `fp`'s frame (see [`District::turn`]).
fn turn_at(fp: &CityFootprint, centre: RenderDir) -> Option<f32> {
    let (x, z) = fp.frame.dir_to_local(centre)?;
    let east = fp.frame.local_to_dir(x + 50.0, z);
    let local = RegionFrame { center: centre }.basis();
    let (ex, ez) = local.dir_to_local(east)?;
    Some((-ez).atan2(ex) as f32)
}

/// The layout of a district `site` (module docs), in its own tangent frame.
pub fn layout(d: District, site: &Site) -> Layout {
    layout_with_brownstones(d, site, 0.)
}

pub(in crate::settlement) fn layout_with_brownstones(
    d: District,
    site: &Site,
    share: f64,
) -> Layout {
    if let Some(t) = d.temple {
        return rings(d, site, t);
    }
    if d.homesteads {
        return compounds(d, site);
    }
    let (houses, block_of, blocks, play) = grid(d, site, share);
    if d.bazaars != 0 {
        let (houses, block_of) = bazaars(d, site, houses, block_of);
        return finish(d, site, houses, block_of, &blocks);
    }
    let mut layout = finish(d, site, houses, block_of, &blocks);
    layout.playgrounds.extend(play);
    for b in &layout.buildings {
        if schools::is_school(b.form) {
            layout.grounds.push(schools::yard(b, schools::YARD_M));
            continue;
        }
        match Design::from_form(b.form) {
            Some(Design::WardHospital) => layout.grounds.push(ward_court(b)),
            Some(Design::FireStation | Design::PoliceStation) => {
                layout.grounds.push(station_apron(b))
            }
            Some(Design::WaterTower) => layout.grounds.push(civic_yard(b, Surface::Lawn, 14.0)),
            Some(
                Design::Chapel
                | Design::Mosque
                | Design::Synagogue
                | Design::TempleHall
                | Design::Shikhara
                | Design::Vimana,
            ) => layout.grounds.push(civic_yard(b, Surface::Plaza, 4.0)),
            _ => {}
        }
    }
    layout
}

/// A district of a homestead city (Great Zimbabwe, Mengo, Ibadan): its homesteads on its built
/// ground ([`crate::settlement::africa::homestead_district`]), turned with the district. A Maya
/// city's patio groups the same way ([`crate::settlement::maya::patio_district`]).
fn compounds(d: District, site: &Site) -> Layout {
    use crate::settlement::{africa, maya};
    let (s, c) = f64::from(d.turn).sin_cos();
    let n = d.houses_wanted(site.style).round() as usize;
    let half_m = d.side_m() / 2.0;
    let built_at = |u, v| d.built_at(u, v);
    let to_site = |u: f64, v: f64| [u * c + v * s, -u * s + v * c];
    if maya::patios(site) {
        let ground = maya::Ground {
            half_m,
            core: d.core,
            built_at,
            to_site,
        };
        return maya::patio_district(site, n, &ground);
    }
    africa::homestead_district(site, n, half_m, built_at, to_site)
}

/// A fire or police station's concrete forecourt/apron along its front (`+z`).
fn station_apron(b: &Building) -> super::civic::Ground {
    let f = &b.footprint;
    let depth = 4.0;
    let (s, c) = f.yaw.sin_cos();
    let dz = f.half[1] + depth;
    super::civic::Ground {
        rect: OrientedRect {
            centre: [f.centre[0] + dz * s, f.centre[1] + dz * c],
            half: [f.half[0] + 2.0, depth],
            yaw: f.yaw,
        },
        surface: Surface::Concrete,
        verge_m: 1.0,
        marks: None,
    }
}

/// A yard or plaza surround around a place of worship or municipal water tower.
fn civic_yard(b: &Building, surface: Surface, margin: f64) -> super::civic::Ground {
    let f = &b.footprint;
    super::civic::Ground {
        rect: OrientedRect {
            centre: f.centre,
            half: [f.half[0] + margin, f.half[1] + margin],
            yaw: f.yaw,
        },
        surface,
        verge_m: 1.5,
        marks: None,
    }
}

/// A ward hospital's court: the lawn its ranges stand round (the shell's mesh, `regional`:
/// across the middle 0.70 of its width, from 0.32 of its depth behind its middle to 0.26 in
/// front), painted over the district's paving.
pub fn ward_court(b: &Building) -> super::civic::Ground {
    let f = &b.footprint;
    let [w, d] = f.half.map(|h| 2.0 * h);
    // `OrientedRect`'s local z is (sin yaw, cos yaw).
    let (s, c) = f.yaw.sin_cos();
    let dz = -0.03 * d;
    super::civic::Ground {
        rect: OrientedRect {
            centre: [f.centre[0] + dz * s, f.centre[1] + dz * c],
            half: [0.34 * w, 0.28 * d],
            yaw: f.yaw,
        },
        surface: Surface::Lawn,
        verge_m: 0.0,
        marks: None,
    }
}

/// A district's houses in blocks between its streets (module docs), each one's block (`None`
/// for a landmark), the blocks, and its playground's park, if it has one.
type Blocks = (
    Vec<Building>,
    Vec<Option<usize>>,
    Vec<OrientedRect>,
    Option<super::playgrounds::Playground>,
);

// Keep the region's aspect ratio, materials, lots and street widths. The Atlas
// reports mean block area and the fraction of built-up land on a regular grid.
// Sample the latter once per district so adjacent rows on a grid line up.
pub fn district_grain(d: District, site: &Site) -> Grain {
    let mut g = if d.dense(site.style) {
        dense_grain()
    } else if let Some(town) = d.town {
        town.grain(grain(site.style), site.style)
    } else if d.compact {
        compact_grain()
    } else {
        grain(site.style)
    };
    if let Some(survey) = d.atlas {
        let ratio = g.block_m[0] / g.block_m[1];
        let area = f64::from(survey.hectares) * 10_000.;
        g.block_m = [(area * ratio).sqrt(), (area / ratio).sqrt()];
        if seed_unit_at(site.seed, STREAM_GRID, 0) < f64::from(survey.grid_percent) / 100. {
            g.block_turn = 0.;
            g.block_shift_m = 0.;
        } else {
            g.block_turn = 0.035;
            g.block_shift_m = 0.18 * g.block_m[0];
        }
    }
    g
}

/// The grain of a district site's blocks as its distant forms read it: how its houses fill
/// them, their frontage and their depth.
pub fn site_grain(site: &Site) -> Grain {
    match site.origin {
        SiteOrigin::Fabric(d) => district_grain(d, site),
        _ => grain(site.style),
    }
}

fn grid(d: District, site: &Site, share: f64) -> Blocks {
    let g = district_grain(d, site);
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let turn = f64::from(d.turn);
    let side = d.side_m();
    let lo = -side / 2.0 + g.main_m / 2.0;
    let span = side - g.main_m;
    let count = |block: f64| {
        ((span + g.street_m) / (block + g.street_m))
            .round()
            .max(1.0)
    };
    let (nu, nv) = (count(g.block_m[0]), count(g.block_m[1]));
    let pitch = [(span + g.street_m) / nu, (span + g.street_m) / nv];
    let core = f32::from(d.core) / 255.0;
    // The old parishes' churches crowd a town's core; the streets built since 1850 and the
    // settlers' towns have fewer.
    let church_share = match (d.town, site.style) {
        (Some(_), Style::Medieval) => {
            CHURCH_SHARE + (TOWN_CHURCH_SHARE - CHURCH_SHARE) * f64::from(core)
        }
        (Some(_), _) | (None, Style::Medieval | Style::Lagoon) => CHURCH_SHARE,
        _ => 0.0,
    };
    let church_row = (unit(STREAM_CHURCH, 0) < church_share).then_some((nv / 2.0).floor() as u64);
    // The playground's park: in a block of a row the seed picks (not the church's), the one
    // holding a point the seed picks along the row ([`super::playgrounds`]).
    // A square takes the district's middle block.
    let play = d.play.map(|era| {
        if era == super::playgrounds::Era::Plaza {
            return (era, (nv / 2.0).floor() as u64, lo + span * 0.5);
        }
        let row = (unit(STREAM_PLAY, 0) * nv).floor() as u64;
        let row = if church_row == Some(row) {
            (row + 1) % nv as u64
        } else {
            row
        };
        (era, row, lo + span * (0.25 + 0.5 * unit(STREAM_PLAY, 1)))
    });
    let nv_u64 = (nv as u64).max(1);
    let mut used_rows: Vec<u64> = Vec::new();
    if let Some((_, r, _)) = play {
        used_rows.push(r);
    }
    let pick_row = |pref: u64, used: &mut Vec<u64>| {
        let mut r = pref % nv_u64;
        for _ in 0..nv_u64 {
            if !used.contains(&r) {
                break;
            }
            r = (r + 1) % nv_u64;
        }
        used.push(r);
        r
    };
    // The hospital's row: one of the first half the seed picks (the rows after it are its
    // fallbacks), not the playground's or square's.
    let hospital = d.hospital.map(|design| {
        let pref = (unit(STREAM_HOSPITAL, 1) * (nv / 2.0).ceil()).floor() as u64;
        (design, pick_row(pref, &mut used_rows))
    });
    let worship = d.worship.map(|design| {
        let pref = (unit(STREAM_WORSHIP, 1) * nv).floor() as u64;
        (design, pick_row(pref, &mut used_rows))
    });
    let station = d.station.map(|design| {
        let pref = (unit(STREAM_STATION, 1) * nv).floor() as u64;
        (design, pick_row(pref, &mut used_rows))
    });
    let water_tower = d.water_tower.then(|| {
        let pref = (unit(STREAM_WATER_TOWER, 1) * nv).floor() as u64;
        (Design::WaterTower, pick_row(pref, &mut used_rows))
    });
    let mut lay = GridLay {
        d,
        site,
        share,
        rowhouse: {
            let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
            crate::settlement::architecture::rowhouse_at(lat, lon)
        },
        turn,
        sin_cos: turn.sin_cos(),
        lo,
        span,
        pitch,
        block: [pitch[0] - g.street_m, pitch[1] - g.street_m],
        rise: match (g.rises, d.town) {
            (true, Some(_)) => 1.0 + TOWN_CORE_RISE * core,
            (true, None) => 1.0 + CORE_RISE * core,
            _ => 1.0,
        },
        painted: d.painted(site.style),
        g,
        church_row,
        play,
        hospital,
        schools: schools::spots(d, site, nv, lo, span),
        worship,
        station,
        water_tower,
        out: (Vec::new(), Vec::new(), Vec::new(), None),
    };
    for bj in 0..nv as u64 {
        lay.row(bj, nu as i64);
    }
    lay.out
}

/// A district's grid as it is laid out, row by row (see [`grid`]).
struct GridLay<'s> {
    d: District,
    site: &'s Site,
    /// The share of its blocks that are rows of `rowhouse`s.
    share: f64,
    rowhouse: Design,
    g: Grain,
    turn: f64,
    sin_cos: (f64, f64),
    lo: f64,
    span: f64,
    pitch: [f64; 2],
    block: [f64; 2],
    rise: f32,
    painted: bool,
    /// The row whose middle block still waits for its parish church.
    church_row: Option<u64>,
    /// The playground still to place: its era, row and point along the row.
    play: Option<(super::playgrounds::Era, u64, f64)>,
    /// The hospital still to place: its design and row (the first block it fits from there).
    hospital: Option<(Design, u64)>,
    /// The schools still to place: the row each takes a block from, and how far along it (m).
    schools: Vec<(u64, f64)>,
    /// The place of worship still to place: its design and preferred row.
    worship: Option<(Design, u64)>,
    /// The fire or police station still to place: its design and preferred row.
    station: Option<(Design, u64)>,
    /// The municipal water tower still to place: its design and preferred row.
    water_tower: Option<(Design, u64)>,
    out: Blocks,
}

/// One block of a row, in the district's axes.
#[derive(Copy, Clone)]
struct GridBlock {
    row: u64,
    /// The block's seed index.
    k: u64,
    centre: [f64; 2],
    size: [f64; 2],
    /// Its turn off the grid, and that turn's sine and cosine.
    yaw: f64,
    sin: f64,
    cos: f64,
    brownstones: bool,
    scale: f32,
    paint: bool,
}

impl GridLay<'_> {
    fn unit(&self, stream: u32, k: u64) -> f64 {
        seed_unit_at(self.site.seed, stream, k)
    }

    /// District-local (east, south of the centre, in the city's axes) to the site's frame.
    fn to_site(&self, u: f64, v: f64) -> [f64; 2] {
        let (s, c) = self.sin_cos;
        [u * c + v * s, -u * s + v * c]
    }

    /// A block-local point in the district's axes.
    fn in_district(&self, b: &GridBlock, p: [f64; 2]) -> [f64; 2] {
        [
            b.centre[0] + p[0] * b.cos + p[1] * b.sin,
            b.centre[1] - p[0] * b.sin + p[1] * b.cos,
        ]
    }

    /// The row's cross lanes jog: its cuts shift along it, the blocks at its ends clipped to
    /// the district.
    fn row(&mut self, bj: u64, nu: i64) {
        let g = &self.g;
        let shift = g.block_shift_m * (2.0 * self.unit(STREAM_SHIFT, bj * 64 + 63) - 1.0);
        let v = self.lo + (bj as f64 + 0.5) * self.pitch[1] - g.street_m / 2.0;
        for bi in -1..=nu {
            let start = (self.lo + bi as f64 * self.pitch[0] + shift).max(self.lo);
            let end = (self.lo + bi as f64 * self.pitch[0] + shift + self.block[0])
                .min(self.lo + self.span);
            if let Some(b) = self.block_at(bj, bj * 64 + (bi + 1) as u64, start..end, v) {
                for (b, along) in self.cut(b, start..end) {
                    self.fill_block(&b, along);
                }
            }
        }
    }

    /// `b` whole, or where a city of town houses is old and dense, cut by an alley across it, or
    /// by one across and one along: smaller blocks round narrow courts. The block that waits for
    /// the church, a square or a public building keeps its ground whole.
    fn cut(
        &self,
        b: GridBlock,
        along: std::ops::Range<f64>,
    ) -> Vec<(GridBlock, std::ops::Range<f64>)> {
        let waiting = [
            self.church_row,
            self.play.map(|(_, row, _)| row),
            self.hospital.map(|(_, row)| row),
            self.worship.map(|(_, row)| row),
            self.station.map(|(_, row)| row),
            self.water_tower.map(|(_, row)| row),
        ];
        let depth = self.g.house_m[1];
        let roll = self.unit(STREAM_COURTS, b.k);
        let parts = |axis: usize| {
            if b.size[axis] >= 4.0 * depth + ALLEY_M {
                2u32
            } else {
                1
            }
        };
        if self.d.town.is_none()
            || self.d.core < COURTS_CORE
            || b.brownstones
            || waiting.contains(&Some(b.row))
            || self.schools.iter().any(|&(row, _)| row == b.row)
            || roll < 0.3
        {
            return vec![(b, along)];
        }
        let cuts = [parts(0), if roll < 0.6 { 1 } else { parts(1) }];
        let size = [0, 1].map(|a| {
            let n = f64::from(cuts[a]);
            (b.size[a] - ALLEY_M * (n - 1.0)) / n
        });
        let mut out = Vec::new();
        for (i, j) in (0..cuts[1]).flat_map(|j| (0..cuts[0]).map(move |i| (i, j))) {
            let at = [(i, 0), (j, 1)]
                .map(|(n, a)| (f64::from(n) - f64::from(cuts[a] - 1) / 2.0) * (size[a] + ALLEY_M));
            let centre = self.in_district(&b, at);
            let k = b.k + CUT_STRIDE * (1 + u64::from(i) + 2 * u64::from(j));
            let part = GridBlock {
                k,
                centre,
                size,
                scale: self.rise * block_rise(self.site.seed, k),
                ..b
            };
            let half = size[0] / 2.0;
            out.push((part, centre[0] - half..centre[0] + half));
        }
        out
    }

    /// The block between `along` on row `row` at `v`, or `None` where it is too small.
    fn block_at(&self, row: u64, k: u64, along: std::ops::Range<f64>, v: f64) -> Option<GridBlock> {
        let g = &self.g;
        if along.end - along.start < 2.0 * g.house_m[0].min(g.house_m[1]) {
            return None;
        }
        let full = [along.end - along.start, self.block[1]];
        // A turned block shrinks to stay inside its own ground, so it never meets its
        // neighbours across the lanes.
        let yaw = g.block_turn * (2.0 * self.unit(STREAM_TURN, k) - 1.0);
        let sin = yaw.sin().abs();
        let size = [full[0] - full[1] * sin, full[1] - full[0] * sin];
        if size[1] < g.house_m[1] {
            return None;
        }
        // Pick whole blocks. Reserve the stoop within each lot and
        // compute the far mass from the same houses and roof heights.
        let brownstones = self.share > 0. && self.unit(7, k) < self.share && size[1] >= 32.;
        // A dense district's blocks differ more in height than a terrace's, and each is
        // painted as a whole, so its far box keeps both (the houses within a kilometre).
        let scale = if self.painted {
            self.rise * dense_block_rise(self.site.seed, k)
        } else {
            self.rise * block_rise(self.site.seed, k)
        };
        let (bs, bc) = yaw.sin_cos();
        Some(GridBlock {
            row,
            k,
            centre: [(along.start + along.end) / 2.0, v],
            size,
            yaw,
            sin: bs,
            cos: bc,
            brownstones,
            scale,
            paint: self.painted && self.unit(STREAM_PLASTER, k) < DENSE_PAINT_SHARE,
        })
    }

    fn slots(&self, b: &GridBlock) -> Vec<Slot> {
        let g = &self.g;
        match g.fill {
            Fill::Rows if b.brownstones => rows(
                b.size,
                match self.rowhouse {
                    Design::MarbleRowhouse => [5., 14.],
                    Design::BayHouse => [5.6, 15.],
                    _ => [6.3, 16.],
                },
            ),
            Fill::Rows => rows(b.size, g.house_m),
            Fill::Packed if self.d.carthage => {
                carthage_plots(b.size, g.house_m, self.site.seed, b.k)
            }
            Fill::Packed => packed(b.size, g.house_m),
        }
    }

    /// Lays out one block: its frame, its playground's park, its houses and its church.
    fn fill_block(&mut self, b: &GridBlock, along: std::ops::Range<f64>) {
        let slots = self.slots(b);
        let index = self.out.2.len();
        let frame = OrientedRect {
            centre: self.to_site(b.centre[0], b.centre[1]),
            half: [b.size[0] / 2.0, b.size[1] / 2.0],
            yaw: self.turn + b.yaw,
        };
        self.out.2.push(frame);
        let kept_off = self.playground(b, along);
        // A hospital or civic landmark takes its whole block: no houses round it.
        if kept_off.is_none()
            && (self.hospital(b)
                || self.place_school(b)
                || self.place_worship(b)
                || self.place_station(b)
                || self.place_water_tower(b))
        {
            return;
        }
        for (n, slot) in slots.into_iter().enumerate() {
            if let Some(local) = &kept_off {
                let house = OrientedRect {
                    centre: slot.centre,
                    half: slot.half,
                    yaw: slot.yaw,
                };
                if super::playgrounds::overlaps(local, &house, super::playgrounds::PARK_CLEAR_M) {
                    continue;
                }
            }
            let [u, v] = self.in_district(b, slot.centre);
            if !self.d.built_at(u, v) {
                continue;
            }
            let house = if b.brownstones {
                self.brownstone(b, &slot, [u, v])
            } else {
                self.house(b, &slot, [u, v], b.k * 4096 + n as u64)
            };
            self.out.0.push(house);
            self.out.1.push(Some(index));
        }
        if kept_off.is_none() {
            let held = self.out.0.len();
            self.church(b);
            if self.out.0.len() == held {
                self.back_ranges(b);
            }
        }
    }

    /// One or two rows of mews, workshops or back tenements in the yard of a block of town
    /// houses: no two yards are alike. They belong to its block, so they stand where all of it
    /// does; its distant form draws a range of its own in the yard.
    fn back_ranges(&mut self, b: &GridBlock) {
        let [front, depth] = BACK_M;
        let yard = b.size.map(|s| s - 2.0 * (self.g.house_m[1] + BACK_CLEAR_M));
        let share = BACK_SHARE[0] + BACK_SHARE[1] * f64::from(self.d.core) / 255.0;
        let roll = |n: u64| self.unit(STREAM_BACKS, 8 * b.k + n);
        if self.d.town.is_none()
            || b.brownstones
            || yard[0] < 3.0 * front
            || yard[1] < depth
            || roll(0) >= share
        {
            return;
        }
        let two = yard[1] >= 2.0 * depth + BACK_CLEAR_M && roll(1) < 0.6;
        let ranges: Vec<(f64, f64, f64)> = (0..if two { 2 } else { 1 })
            .map(|n| {
                let length = (yard[0] * (0.45 + 0.55 * roll(2 + n))).max(3.0 * front);
                let u = (yard[0] - length) * (roll(4 + n) - 0.5);
                let room = yard[1] - depth;
                let v = if two {
                    room * (n as f64 - 0.5)
                } else {
                    room * (roll(6) - 0.5)
                };
                (length, u, v)
            })
            .collect();
        let block = self.out.2.len() - 1;
        let rise = BACK_RISE[usize::from(self.g.house_m[0] > 9.0)];
        for (n, (length, u, v)) in ranges.into_iter().enumerate() {
            let size = [length, depth];
            let range = GridBlock {
                centre: self.in_district(b, [u, v]),
                size,
                scale: b.scale * rise,
                ..*b
            };
            for (k, slot) in rows(size, BACK_M).into_iter().enumerate() {
                let at = self.in_district(&range, slot.centre);
                if self.d.built_at(at[0], at[1]) {
                    let h = b.k * 4096 + (1024 * (n + 2) + k) as u64;
                    let house = self.town_house(&range, &slot, at, h);
                    self.out.0.push(house);
                    self.out.1.push(Some(block));
                }
            }
        }
    }

    /// This block's park, in its own axes, where it holds the playground.
    fn playground(&mut self, b: &GridBlock, along: std::ops::Range<f64>) -> Option<OrientedRect> {
        let (era, row, at) = self.play?;
        if row != b.row || !along.contains(&at) {
            return None;
        }
        self.play = None;
        let room = [b.size[0] / 2.0, b.size[1] / 2.0];
        let (half, lawn_m) = if era == super::playgrounds::Era::Plaza {
            // A square: the whole block within its edge, all of it paved.
            let half = room.map(|h| h - super::playgrounds::PARK_CLEAR_M);
            (half[0].min(half[1]) * 2.0 >= SQUARE_MIN_M).then_some((half, 0.0))?
        } else {
            super::playgrounds::fit(era, room)?
        };
        let local = OrientedRect {
            centre: [0.0, 0.0],
            half,
            yaw: 0.0,
        };
        let built = std::iter::once(local.centre)
            .chain(local.corners())
            .all(|p| {
                let [u, v] = self.in_district(b, p);
                self.d.built_at(u, v)
            });
        if !built {
            return None;
        }
        self.out.3 = Some(super::playgrounds::Playground {
            park: OrientedRect {
                centre: self.to_site(b.centre[0], b.centre[1]),
                half,
                yaw: self.turn + b.yaw,
            },
            lawn_m,
            era,
            seed: self.site.seed ^ b.k as u32,
        });
        Some(local)
    }

    fn brownstone(&self, b: &GridBlock, slot: &Slot, [u, v]: [f64; 2]) -> Building {
        let flip = slot.to_street();
        Building {
            footprint: OrientedRect {
                centre: self.to_site(u, v),
                half: [slot.half[0] + PARTY_GAP_M * 0.5 - 0.01, slot.half[1]],
                yaw: self.turn + b.yaw + flip,
            },
            height_m: match self.rowhouse {
                // Two storeys or three to a street.
                Design::MarbleRowhouse => 7.6 + 3.6 * self.unit(STREAM_HEIGHT, b.k) as f32,
                // Two storeys and an attic in the gable.
                Design::BayHouse => 9.4 + 1.6 * self.unit(STREAM_HEIGHT, b.k) as f32,
                _ => 11.5 + 1.5 * self.unit(STREAM_HEIGHT, b.k) as f32,
            },
            form: self.rowhouse.form(),
            material: MATERIAL_BAKED_BRICK,
        }
    }

    /// The town house in `slot`, its front to the street and its party walls shared, its height
    /// near its neighbours' (a terrace's builder kept one cornice line over a few houses).
    fn town_house(&self, b: &GridBlock, slot: &Slot, [u, v]: [f64; 2], h: u64) -> Building {
        let own = self.unit(STREAM_HEIGHT, h);
        let terrace = self.unit(STREAM_HEIGHT, h / 4 * 4 + (1 << 40));
        Building {
            footprint: OrientedRect {
                centre: self.to_site(u, v),
                half: [slot.half[0] + PARTY_GAP_M * 0.5 - 0.01, slot.half[1]],
                yaw: self.turn + b.yaw + slot.to_street(),
            },
            height_m: house_height(self.g.height_m, 0.25 * own + 0.75 * terrace) * b.scale,
            form: self.g.form,
            material: self.g.material,
        }
    }

    /// The house in `slot`, `h` its seed index.
    fn house(&self, b: &GridBlock, slot: &Slot, [u, v]: [f64; 2], h: u64) -> Building {
        let g = &self.g;
        if self.d.town.is_some() {
            return self.town_house(b, slot, [u, v], h);
        }
        let width = 0.92 + 0.08 * self.unit(STREAM_WIDTH, h);
        let draw = self.unit(STREAM_HEIGHT, h);
        let mut height = house_height(g.height_m, draw) * b.scale;
        let mut form = g.form;
        let mut material = g.material;
        // Most of a dense block's walk-ups take its paint, a few the other one.
        if self.painted && (b.paint != (self.unit(STREAM_PLASTER, h) < DENSE_ODD_PAINT_SHARE)) {
            material = MATERIAL_MUD_BRICK;
        }
        if self.d.carthage {
            (form, height, material) = self.carthage_house(slot, h, draw as f32, (form, material));
        }
        Building {
            footprint: OrientedRect {
                centre: self.to_site(u, v),
                half: [slot.half[0] * width, slot.half[1]],
                yaw: self.turn + b.yaw + slot.yaw,
            },
            height_m: height,
            form,
            material,
        }
    }

    /// An illustrative mix of low workshops, courtyard houses and occasional upper floors.
    /// Keep the busier Roman centre taller.
    fn carthage_house(
        &self,
        slot: &Slot,
        h: u64,
        draw: f32,
        (mut form, mut material): (FormId, MaterialId),
    ) -> (FormId, f32, MaterialId) {
        let narrow = slot.half[0] < 0.42 * self.g.house_m[0];
        let height = if self.unit(STREAM_HOUSE_TYPE, h) < if narrow { 0.68 } else { 0.14 } {
            form = FORM_HOUSE;
            (3.8 + draw * 2.4) * self.rise
        } else {
            let floors = if draw < 0.22 {
                1.
            } else if draw < 0.82 {
                2.
            } else {
                3.
            };
            (floors * 3.1 + self.unit(STREAM_PARAPET, h) as f32) * self.rise
        };
        if self.unit(STREAM_PLASTER, h) < 0.32 {
            material = MATERIAL_MUD_BRICK;
        }
        (form, height, material)
    }

    /// The hospital takes the first block from its row on that holds it, on built ground: true
    /// if it took this one.
    fn hospital(&mut self, b: &GridBlock) -> bool {
        let Some((design, row)) = self.hospital else {
            return false;
        };
        let half = [
            (b.size[0] / 2.0 - HOSPITAL_MARGIN_M).min(HOSPITAL_MAX_M[0] / 2.0),
            (b.size[1] / 2.0 - HOSPITAL_MARGIN_M).min(HOSPITAL_MAX_M[1] / 2.0),
        ];
        let local = OrientedRect {
            centre: [0.0, 0.0],
            half,
            yaw: 0.0,
        };
        let built = std::iter::once(local.centre)
            .chain(local.corners())
            .all(|p| {
                let [u, v] = self.in_district(b, p);
                self.d.built_at(u, v)
            });
        if b.row < row
            || 2.0 * half[0] < HOSPITAL_MIN_M[0]
            || 2.0 * half[1] < HOSPITAL_MIN_M[1]
            || !built
        {
            return false;
        }
        self.hospital = None;
        let draw = self.unit(STREAM_HOSPITAL, 2 + b.k) as f32;
        let (height_m, material) = if design == Design::WardHospital {
            // Its entrance tower's top: the ranges' eaves stand about two-fifths as tall
            // (three storeys).
            (26.0 + 6.0 * draw, MATERIAL_BAKED_BRICK)
        } else {
            (20.0 + 10.0 * draw, MATERIAL_MUD_BRICK)
        };
        self.out.0.push(Building {
            footprint: OrientedRect {
                centre: self.to_site(b.centre[0], b.centre[1]),
                half,
                yaw: self.turn + b.yaw,
            },
            height_m,
            form: design.form(),
            material,
        });
        self.out.1.push(None);
        true
    }

    fn built_rect(&self, b: &GridBlock, half: [f64; 2]) -> bool {
        if b.size[0] < 2.0 * half[0] + 4.0 || b.size[1] < 2.0 * half[1] + 4.0 {
            return false;
        }
        let local = OrientedRect {
            centre: [0.0, 0.0],
            half,
            yaw: 0.0,
        };
        std::iter::once(local.centre)
            .chain(local.corners())
            .all(|p| {
                let [u, v] = self.in_district(b, p);
                self.d.built_at(u, v)
            })
    }

    fn push_civic(
        &mut self,
        b: &GridBlock,
        design: Design,
        half: [f64; 2],
        height_m: f32,
        material: MaterialId,
    ) {
        self.out.0.push(Building {
            footprint: OrientedRect {
                centre: self.to_site(b.centre[0], b.centre[1]),
                half,
                yaw: self.turn + b.yaw,
            },
            height_m,
            form: design.form(),
            material,
        });
        self.out.1.push(None);
    }

    fn place_worship(&mut self, b: &GridBlock) -> bool {
        let Some((design, row)) = self.worship else {
            return false;
        };
        if b.row < row {
            return false;
        }
        let draw = self.unit(STREAM_WORSHIP, 2 + b.k) as f32;
        let (half, height_m): ([f64; 2], f32) = match design {
            Design::Chapel => ([10.0, 18.0], 22.0 + 6.0 * draw),
            Design::Mosque => ([18.0, 15.0], 20.0 + 8.0 * draw),
            Design::Synagogue => ([15.0, 14.0], 14.0 + 4.0 * draw),
            _ => ([16.0, 14.0], 16.0 + 8.0 * draw),
        };
        let half = [
            half[0].min(b.size[0] / 2.0 - 5.0),
            half[1].min(b.size[1] / 2.0 - 5.0),
        ];
        if half[0] < 7.0 || half[1] < 7.0 || !self.built_rect(b, half) {
            return false;
        }
        self.worship = None;
        self.push_civic(b, design, half, height_m, MATERIAL_MONUMENT);
        true
    }

    fn place_station(&mut self, b: &GridBlock) -> bool {
        let Some((design, row)) = self.station else {
            return false;
        };
        if b.row < row {
            return false;
        }
        let draw = self.unit(STREAM_STATION, 2 + b.k) as f32;
        let (half, height_m, mat) = if design == Design::FireStation {
            ([18.0, 11.0], 17.0 + 4.0 * draw, MATERIAL_BAKED_BRICK)
        } else {
            ([16.0, 10.0], 10.0 + 3.0 * draw, MATERIAL_MUD_BRICK)
        };
        if !self.built_rect(b, [half[0], half[1] + 8.0]) {
            return false;
        }
        self.station = None;
        self.push_civic(b, design, half, height_m, mat);
        true
    }

    fn place_water_tower(&mut self, b: &GridBlock) -> bool {
        let Some((design, row)) = self.water_tower else {
            return false;
        };
        if b.row < row {
            return false;
        }
        let half = [6.0, 6.0];
        if !self.built_rect(b, [18.0, 18.0]) {
            return false;
        }
        self.water_tower = None;
        let draw = self.unit(STREAM_WATER_TOWER, 2 + b.k) as f32;
        self.push_civic(b, design, half, 30.0 + 10.0 * draw, MATERIAL_MUD_BRICK);
        true
    }

    /// The parish church stands in the yard of the district's middle block.
    fn church(&mut self, b: &GridBlock) {
        let (form, [l, w, h]) = if self.d.town.is_some() {
            let [l, w, least, more] = TOWN_CHURCH_M;
            let h = least + more * self.unit(STREAM_CHURCH, 1);
            (Design::ParishChurch.form(), [l, w, h])
        } else {
            (FORM_SHELTER, CHURCH_M)
        };
        let (g, centre, size) = (&self.g, b.centre, b.size);
        if self.church_row == Some(b.row)
            && centre[0] - 0.5 * self.pitch[0] <= 0.0
            && 0.0 < centre[0] + 0.5 * self.pitch[0]
            && size[0] >= l + 2.0 * g.house_m[1] + 4.0
            && size[1] >= w + 2.0 * g.house_m[1] + 4.0
            && self.d.built_at(centre[0], centre[1])
        {
            self.church_row = None;
            self.out.0.push(Building {
                footprint: OrientedRect {
                    centre: self.to_site(centre[0], centre[1]),
                    half: [l / 2.0, w / 2.0],
                    yaw: self.turn + b.yaw,
                },
                height_m: h as f32,
                form,
                material: MATERIAL_MONUMENT,
            });
            self.out.1.push(None);
        }
    }
}

/// A bazaar street of `site`'s city in the site's frame (m east and south of its centre): its
/// temple's shrine and gateway, its way (a unit vector) and its length and open width.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SiteBazaar {
    pub sanctum: [f64; 2],
    pub gate: [f64; 2],
    pub way: [f64; 2],
    pub length_m: f64,
    pub width_m: f64,
}

impl SiteBazaar {
    /// `p` in the street's axes: m along it from the gate, and across it (positive on its
    /// right).
    pub fn along_across(&self, p: [f64; 2]) -> [f64; 2] {
        let [dx, dz] = [p[0] - self.gate[0], p[1] - self.gate[1]];
        let [wx, wz] = self.way;
        [dx * wx + dz * wz, -dx * wz + dz * wx]
    }

    /// The point `along` the street and `across` it, in the site's frame.
    pub fn at(&self, along: f64, across: f64) -> [f64; 2] {
        let [wx, wz] = self.way;
        [
            self.gate[0] + along * wx - across * wz,
            self.gate[1] + along * wz + across * wx,
        ]
    }

    /// Whether the houses keep off `p`: on the street, under its colonnades or near them, or in
    /// its temple's court (round the shrine, the gateway and between them).
    pub fn keeps_clear(&self, p: [f64; 2]) -> bool {
        let [along, across] = self.along_across(p);
        let reach = self.width_m / 2.0 + temple_town::COLONNADE_M[1] + temple_town::BAZAAR_CLEAR_M;
        if (-temple_town::BAZAAR_CLEAR_M..=self.length_m + temple_town::BAZAAR_CLEAR_M)
            .contains(&along)
            && across.abs() < reach
        {
            return true;
        }
        crate::settlement::field::segment_distance(self.sanctum, self.gate, p)
            < temple_town::BAZAAR_COURT_M
    }
}

/// The bazaar streets of `d` (its [`District::bazaars`] bits) in `site`'s frame.
pub fn site_bazaars(d: District, site: &Site) -> Vec<SiteBazaar> {
    let frame = RegionFrame {
        center: site.centre,
    }
    .basis();
    let local = |[lat, lon]: [f64; 2]| {
        frame
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .map(|(x, z)| [x, z])
    };
    temple_town::BAZAAR_STREETS
        .iter()
        .enumerate()
        .filter(|(k, _)| d.bazaars & (1 << k) != 0)
        .filter_map(|(_, b)| {
            let (s, c) = b.bearing_deg.to_radians().sin_cos();
            Some(SiteBazaar {
                sanctum: local(b.sanctum)?,
                gate: local(b.gate)?,
                way: [s, -c],
                length_m: b.length_m,
                width_m: b.width_m,
            })
        })
        .collect()
}

/// Whether `p` (in `site`'s frame) lies on district `d`'s own ground: its square in the city's
/// axes, half open, so neighbouring districts never both take a point.
pub fn on_ground(d: District, p: [f64; 2]) -> bool {
    let (s, c) = f64::from(d.turn).sin_cos();
    // The inverse of the layouts' `to_site`.
    let [u, v] = [p[0] * c - p[1] * s, p[0] * s + p[1] * c];
    let half = d.side_m() / 2.0;
    (-half..half).contains(&u) && (-half..half).contains(&v)
}

/// How many of its bazaar streets' temples stand on district `d`'s ground: it raises a vimana
/// and a gopuram for each ([`crate::settlement::architecture::regional_layout`]).
pub fn temples_held(d: District, site: &Site) -> usize {
    site_bazaars(d, site)
        .iter()
        .filter(|b| on_ground(d, b.sanctum))
        .count()
}

/// A district of a city whose temples open onto bazaar streets ([`temple_town::BAZAAR_STREETS`]):
/// the shrine and gateway of each temple on its ground first, in pairs, so
/// [`crate::settlement::architecture::regional_layout`] makes them a vimana and a gopuram; then the
/// colonnaded pavilions on its ground facing each other across each street; then its blocks'
/// houses, those on a street, under or beside its colonnades or in a temple's court left out.
pub fn bazaars(
    d: District,
    site: &Site,
    houses: Vec<Building>,
    block_of: Vec<Option<usize>>,
) -> (Vec<Building>, Vec<Option<usize>>) {
    let streets = site_bazaars(d, site);
    let mut out: Vec<Building> = Vec::new();
    let yaw_of = |[wx, wz]: [f64; 2]| (-wz).atan2(wx);
    for b in streets.iter().filter(|b| on_ground(d, b.sanctum)) {
        let [gl, gd] = temple_town::CITY_GATE_HALF_M;
        let into = [b.sanctum[0] - b.gate[0], b.sanctum[1] - b.gate[1]];
        let yaw = if into[0].hypot(into[1]) > 1.0 {
            yaw_of([-into[0], -into[1]])
        } else {
            yaw_of(b.way)
        };
        for (at, half, height) in [
            (b.sanctum, [temple_town::CITY_SANCTUM_HALF_M; 2], 14.0),
            (b.gate, [gd, gl], 10.0),
        ] {
            out.push(Building {
                footprint: OrientedRect {
                    centre: at,
                    half,
                    yaw,
                },
                height_m: height,
                form: FORM_STEPPED,
                material: MATERIAL_MONUMENT,
            });
        }
    }
    for b in &streets {
        let (length, rows) = temple_town::colonnades(b.length_m, b.width_m);
        for [along, across] in rows {
            let centre = b.at(along, across);
            if !on_ground(d, centre) {
                continue;
            }
            out.push(Building {
                footprint: OrientedRect {
                    centre,
                    half: [length / 2.0, temple_town::COLONNADE_M[1] / 2.0],
                    yaw: yaw_of(b.way),
                },
                height_m: temple_town::COLONNADE_HEIGHT_M,
                form: FORM_HOUSE,
                material: MATERIAL_MONUMENT,
            });
        }
    }
    let mut out_blocks = vec![None; out.len()];
    for (h, k) in houses.into_iter().zip(block_of) {
        if streets.iter().any(|b| b.keeps_clear(h.footprint.centre)) {
            continue;
        }
        out.push(h);
        out_blocks.push(k);
    }
    (out, out_blocks)
}

/// The layout of a district of a city whose car streets ring its great temple, `temple` east and
/// south of the district's centre ([`temple_town`]): the temple and its east gateway where it
/// stands in the district, first, so [`crate::settlement::architecture::regional_layout`] makes them its
/// vimana and gopuram; then the rings' blocks of row houses back to back between the car
/// streets, each house kept by the district whose ground holds its centre, so the city's
/// districts share the rings without a gap or a house twice.
pub fn rings(d: District, site: &Site, temple: [f32; 2]) -> Layout {
    let g = grain(site.style);
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let turn = f64::from(d.turn);
    let (s, c) = turn.sin_cos();
    let to_site = |u: f64, v: f64| [u * c + v * s, -u * s + v * c];
    let [tu, tv] = temple.map(f64::from);
    let half = d.side_m() / 2.0;
    let mut houses: Vec<Building> = Vec::new();
    let mut block_of: Vec<Option<usize>> = Vec::new();
    let mut blocks: Vec<OrientedRect> = Vec::new();
    if d.holds_temple() {
        let [gl, gd] = temple_town::CITY_GATE_HALF_M;
        for (at, half, height) in [
            ([tu, tv], [temple_town::CITY_SANCTUM_HALF_M; 2], 14.0),
            (
                [tu + temple_town::CITY_COURT_HALF_M - gd, tv],
                [gd, gl],
                10.0,
            ),
        ] {
            houses.push(Building {
                footprint: OrientedRect {
                    centre: to_site(at[0], at[1]),
                    half,
                    yaw: turn,
                },
                height_m: height,
                form: FORM_STEPPED,
                material: MATERIAL_MONUMENT,
            });
            block_of.push(None);
        }
    }
    // The district's ground from the temple: its nearest and farthest reach along the larger
    // axis, which picks the rings that cross it.
    let lo = [-half - tu, -half - tv];
    let hi = [half - tu, half - tv];
    let reach = |a: f64, b: f64| {
        if a <= 0.0 && 0.0 <= b {
            0.0
        } else {
            a.abs().min(b.abs())
        }
    };
    let near = reach(lo[0], hi[0]).max(reach(lo[1], hi[1]));
    let far = lo.iter().chain(&hi).map(|x| x.abs()).fold(0.0, f64::max);
    let rise = if g.rises {
        1.0 + CORE_RISE * f32::from(d.core) / 255.0
    } else {
        1.0
    };
    for (k, block) in temple_town::city_ring_blocks(near, far)
        .into_iter()
        .enumerate()
    {
        let (bl, bh) = block.bounds();
        if bh[0] < lo[0] || bl[0] >= hi[0] || bh[1] < lo[1] || bl[1] >= hi[1] {
            continue;
        }
        let yaw = if block.north_south {
            std::f64::consts::FRAC_PI_2
        } else {
            0.0
        };
        let (bs, bc) = yaw.sin_cos();
        let centre = [block.centre[0] + tu, block.centre[1] + tv];
        let scale = rise * block_rise(site.seed, k as u64);
        let this_block = blocks.len();
        let mut any = false;
        for (n, slot) in rows(block.size, g.house_m).into_iter().enumerate() {
            let [u, v] = [
                centre[0] + slot.centre[0] * bc + slot.centre[1] * bs,
                centre[1] - slot.centre[0] * bs + slot.centre[1] * bc,
            ];
            if !d.built_at(u, v) {
                continue;
            }
            let h = k as u64 * 4096 + n as u64;
            let width = 0.92 + 0.08 * unit(STREAM_WIDTH, h);
            let height = house_height(g.height_m, unit(STREAM_HEIGHT, h)) * scale;
            houses.push(Building {
                footprint: OrientedRect {
                    centre: to_site(u, v),
                    half: [slot.half[0] * width, slot.half[1]],
                    yaw: turn + yaw + slot.yaw,
                },
                height_m: height,
                form: g.form,
                material: g.material,
            });
            block_of.push(Some(this_block));
            any = true;
        }
        if any {
            blocks.push(OrientedRect {
                centre: to_site(centre[0], centre[1]),
                half: [0.0, 0.0],
                yaw: turn + yaw,
            });
        }
    }
    finish(d, site, houses, block_of, &blocks)
}

/// A district's layout from its houses, each one's block (`None` for a landmark) and the
/// blocks: as many houses as the people need, the rest gardens and waste ground chosen by the
/// seed (landmarks always stand), and the blocks' boxes.
fn finish(
    d: District,
    site: &Site,
    mut houses: Vec<Building>,
    mut block_of: Vec<Option<usize>>,
    blocks: &[OrientedRect],
) -> Layout {
    let g = district_grain(d, site);
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let wanted = d.houses_wanted(site.style);
    let total = houses.len() as f64;
    if total > wanted {
        let keep = wanted / total;
        // Town houses stand in unbroken terraces: a block keeps them all, or one long row with
        // its gardens behind, more of those toward the edge.
        let whole = d.town.map(|_| {
            let keep = keep.max(TOWN_KEEP[0] + TOWN_KEEP[1] * f64::from(d.core) / 255.0);
            (keep - ONE_ROW_SHARE) / (1.0 - ONE_ROW_SHARE)
        });
        let in_terrace = |b: &Building, block: usize, whole: f64| {
            let r = &blocks[block];
            let [_, v] = r.to_local(b.footprint.centre[0], b.footprint.centre[1]);
            let side = if unit(STREAM_ROWS, 2 * block as u64) < 0.5 {
                1.0
            } else {
                -1.0
            };
            unit(STREAM_ROWS, 2 * block as u64 + 1) < whole
                || side * v > r.half[1] - g.house_m[1]
                || r.half[1] < g.house_m[1]
        };
        let kept: Vec<bool> = houses
            .iter()
            .enumerate()
            .map(|(k, b)| {
                // Landmarks (a church, a hospital: no block of houses) always stand.
                b.material == MATERIAL_MONUMENT
                    || block_of[k].is_none_or(|block| match whole {
                        Some(whole) => in_terrace(b, block, whole),
                        None => unit(STREAM_KEEP, k as u64 + 1) < keep,
                    })
            })
            .collect();
        let mut i = 0;
        houses.retain(|_| {
            i += 1;
            kept[i - 1]
        });
        let mut i = 0;
        block_of.retain(|_| {
            i += 1;
            kept[i - 1]
        });
    }
    let masses = masses(
        &houses,
        &block_of,
        blocks,
        g.form,
        g.material,
        d.painted(site.style),
        d.town.is_some(),
    );
    let street_blocks = street_blocks(d, &g, blocks, &block_of);
    Layout {
        buildings: houses,
        masses,
        street_blocks,
        ..Layout::default()
    }
}

/// The least coreness ([`District::core`]) of a district whose corner junction has signals:
/// the centre's only before [`super::street_detail::SIGNALS_SPREAD_CE`], most of the built city
/// after.
const EARLY_SIGNAL_CORE: u8 = 160;
const LATE_SIGNAL_CORE: u8 = 96;

/// The signalled junction a district lays at its north-west corner in calendar `year`, where
/// its main streets cross the next districts' (Tony, 2026-12-18: signals from the 1920s): in a
/// district whose main streets are macadam, as central as the era's signals reach, its corner
/// cell built. Its point and the four main streets' directions from it (site frame), and their
/// half width (m). Each corner is laid by the district south-east of it only, so once.
pub fn corner_signal(
    d: District,
    site: &Site,
    year: YearCe,
) -> Option<([f64; 2], [[f64; 2]; 4], f64)> {
    use super::street_detail::{SIGNALS_SPREAD_CE, signals_in};
    let core = if year < SIGNALS_SPREAD_CE {
        EARLY_SIGNAL_CORE
    } else {
        LATE_SIGNAL_CORE
    };
    if !signals_in(year) || d.main != Surface::Macadam || d.core < core || !d.built(0, 0) {
        return None;
    }
    if d.temple.is_some() || d.bazaars != 0 {
        return None;
    }
    let (s, c) = f64::from(d.turn).sin_cos();
    let to_site = |u: f64, v: f64| [u * c + v * s, -u * s + v * c];
    let half = d.side_m() / 2.0;
    Some((
        to_site(-half, -half),
        [
            to_site(1.0, 0.0),
            to_site(0.0, 1.0),
            to_site(-1.0, 0.0),
            to_site(0.0, -1.0),
        ],
        district_grain(d, site).main_m / 2.0,
    ))
}

/// A paved city district's block with houses standing in it, and the width (m) of the pavement
/// along each of its sides outside it (in [`OrientedRect::corners`] order: side `k` runs from
/// corner `k` to the next), 0 for none: wider on the main streets along the district's edges
/// than on its lanes ([`super::street_detail::gap_sidewalk_m`]). The shell lays them from
/// [`super::street_detail::SIDEWALKS_FROM_CE`] (Tony, 2026-12-18: older years by era).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StreetBlock {
    pub rect: OrientedRect,
    pub sidewalk_m: [f32; 4],
}

/// Whether a street laid with `surface` has kerbed pavements beside it once they are built:
/// setts and macadam on a main street, cobbles too on a lane off one.
pub fn kerbed(surface: Surface, main: bool) -> bool {
    matches!(surface, Surface::Setts | Surface::Macadam) || (!main && surface == Surface::Cobbles)
}

/// The district's [`StreetBlock`]s: those of `blocks` (site frame) with a house in `block_of`,
/// where its main streets are paved ([`kerbed`]).
fn street_blocks(
    d: District,
    g: &Grain,
    blocks: &[OrientedRect],
    block_of: &[Option<usize>],
) -> Vec<StreetBlock> {
    if !kerbed(d.main, true) {
        return Vec::new();
    }
    let main = super::street_detail::gap_sidewalk_m(g.main_m).unwrap_or(0.0) as f32;
    let lane = if kerbed(d.lanes, false) {
        super::street_detail::gap_sidewalk_m(g.street_m).unwrap_or(0.0) as f32
    } else {
        0.0
    };
    let mut lived = vec![false; blocks.len()];
    for &k in block_of.iter().flatten() {
        if let Some(l) = lived.get_mut(k) {
            *l = true;
        }
    }
    // A side within a lane's half width of the district's main street faces it: the site's
    // frame turned back to the district's axes.
    let (s, c) = f64::from(d.turn).sin_cos();
    let edge = d.side_m() / 2.0 - g.main_m / 2.0 - g.street_m / 2.0;
    blocks
        .iter()
        .zip(lived)
        .filter(|(_, lived)| *lived)
        .map(|(rect, _)| {
            let corners = rect.corners();
            let sidewalk_m = std::array::from_fn(|k| {
                let [a, b] = [corners[k], corners[(k + 1) % 4]];
                let (x, z) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
                let (u, v) = (x * c - z * s, x * s + z * c);
                if u.abs().max(v.abs()) >= edge {
                    main
                } else {
                    lane
                }
            });
            StreetBlock {
                rect: *rect,
                sidewalk_m,
            }
        })
        .collect()
}

/// A block's least and greatest corner in its own axes, its houses' heights' sum, their count
/// how many are painted, and the form of the rowhouses if it is a row of them ([`masses`]).
type Span = ([f64; 2], [f64; 2], f64, u32, u32, Option<FormId>);

/// The middle band's stand-ins: for each block with a house standing, one box in the block's
/// axes over all its houses, as tall as their mean (the shell draws it as a block-tier box where
/// the houses themselves are too far to draw), of `material`, or where `by_paint` (a dense
/// district's painted blocks) of [`MATERIAL_MUD_BRICK`] where most of its houses are. Where
/// the houses stand `in_rows` on the streets, those behind them don't count.
fn masses(
    houses: &[Building],
    block_of: &[Option<usize>],
    blocks: &[OrientedRect],
    form: FormId,
    material: MaterialId,
    by_paint: bool,
    in_rows: bool,
) -> Vec<Building> {
    // Per block: its least and greatest corner in its own axes, the heights' sum and count,
    // and how many of its houses are painted.
    let mut spans: Vec<Span> = vec![([f64::MAX; 2], [f64::MIN; 2], 0.0, 0, 0, None); blocks.len()];
    for (b, &of) in houses.iter().zip(block_of) {
        let Some(k) = of else { continue };
        let span = &mut spans[k];
        let corners = b.footprint.corners().map(|[x, z]| blocks[k].to_local(x, z));
        let half = blocks[k].half;
        let on_street = |[u, v]: &[f64; 2]| u.abs() > half[0] - 0.5 || v.abs() > half[1] - 0.5;
        if in_rows && !corners.iter().any(on_street) {
            continue;
        }
        for [u, v] in corners {
            span.0 = [span.0[0].min(u), span.0[1].min(v)];
            span.1 = [span.1[0].max(u), span.1[1].max(v)];
        }
        span.2 += f64::from(b.height_m);
        span.3 += 1;
        span.4 += u32::from(b.material == MATERIAL_MUD_BRICK);
        // Rowhouses are chosen by block, before the houses are laid.
        if Design::from_form(b.form).is_some_and(|d| d.is_rowhouse() || d.is_bay_and_gable()) {
            span.5 = Some(b.form);
        }
    }
    blocks
        .iter()
        .zip(&spans)
        .filter(|(_, span)| span.3 > 0)
        .map(|(block, &(lo, hi, sum, n, painted, rowhouse))| {
            let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
            let (s, c) = block.yaw.sin_cos();
            Building {
                footprint: OrientedRect {
                    centre: [
                        block.centre[0] + mid[0] * c + mid[1] * s,
                        block.centre[1] - mid[0] * s + mid[1] * c,
                    ],
                    half: [(hi[0] - lo[0]) / 2.0, (hi[1] - lo[1]) / 2.0],
                    yaw: block.yaw,
                },
                height_m: (sum / f64::from(n)) as f32,
                form: rowhouse.unwrap_or(form),
                material: if by_paint && 2 * painted > n {
                    MATERIAL_MUD_BRICK
                } else {
                    material
                },
            }
        })
        .collect()
}

/// A house slot in a block's own axes: its centre, half-sides (along its frontage, then its
/// depth) and turn.
struct Slot {
    centre: [f64; 2],
    half: [f64; 2],
    yaw: f64,
}

impl Slot {
    /// The turn that faces a house's front (+z) to the street its row stands on.
    fn to_street(&self) -> f64 {
        if self.yaw != 0. {
            -self.yaw
        } else if self.centre[1] < 0. {
            std::f64::consts::PI
        } else {
            0.
        }
    }
}

/// Rows of houses along every side of a block `size` long and deep, wall to wall, `house`
/// frontage by depth; the long sides run the block's whole length, the short ones fill
/// between them. A block too shallow for two rows takes one along its middle.
fn rows(size: [f64; 2], house: [f64; 2]) -> Vec<Slot> {
    let [f, depth] = house;
    let mut out = Vec::new();
    let mut row = |along: f64, at: [f64; 2], axis_u: bool, flip: f64| {
        let n = (along / f).floor().max(0.0) as usize;
        if n == 0 {
            return;
        }
        let pitch = along / n as f64;
        for k in 0..n {
            let t = -along / 2.0 + (k as f64 + 0.5) * pitch;
            let (centre, yaw) = if axis_u {
                ([at[0] + t, at[1]], 0.0)
            } else {
                ([at[0], at[1] + t], flip * std::f64::consts::FRAC_PI_2)
            };
            out.push(Slot {
                centre,
                half: [(pitch - PARTY_GAP_M) / 2.0, depth / 2.0],
                yaw,
            });
        }
    };
    if size[1] < 2.0 * depth {
        row(size[0], [0.0, 0.0], true, 1.0);
        return out;
    }
    let edge_v = size[1] / 2.0 - depth / 2.0;
    row(size[0], [0.0, -edge_v], true, 1.0);
    row(size[0], [0.0, edge_v], true, 1.0);
    let inner = size[1] - 2.0 * depth;
    if size[0] >= 2.0 * depth + f {
        let edge_u = size[0] / 2.0 - depth / 2.0;
        row(inner, [-edge_u, 0.0], false, 1.0);
        row(inner, [edge_u, 0.0], false, -1.0);
    }
    out
}

/// Redistribute the same lots within a block. Adjacent rows share a back wall
/// and each row has its own frontages. The outer street lines stay fixed.
fn carthage_plots(size: [f64; 2], house: [f64; 2], seed: u32, block: u64) -> Vec<Slot> {
    let cols = (size[0] / house[0]).floor().max(1.) as usize;
    let rows = (size[1] / house[1]).floor().max(1.) as usize;
    let mut slots = Vec::with_capacity(cols * rows);
    let cut = |axis: usize, count: usize, i: usize, row: usize| {
        let key = block * 4096 + (row * 64 + i) as u64;
        let shift = if i == 0 || i == count {
            0.
        } else {
            let stream = [STREAM_FRONTAGE, STREAM_DEPTH][axis];
            (seed_unit_at(seed, stream, key) - 0.5) * 0.48
        };
        size[axis] * ((i as f64 + shift) / count as f64 - 0.5)
    };
    for j in 0..rows {
        let (back, front) = (cut(1, rows, j, 0), cut(1, rows, j + 1, 0));
        let mut left = cut(0, cols, 0, j);
        for i in 0..cols {
            let right = cut(0, cols, i + 1, j);
            slots.push(Slot {
                centre: [(left + right) / 2., (back + front) / 2.],
                half: [
                    (right - left - PARTY_GAP_M) / 2.,
                    (front - back - PARTY_GAP_M) / 2.,
                ],
                yaw: 0.,
            });
            left = right;
        }
    }
    slots
}

/// Plots filling a block `size` long and deep, `house` wide and deep, wall to wall.
fn packed(size: [f64; 2], house: [f64; 2]) -> Vec<Slot> {
    let nu = (size[0] / house[0]).floor().max(1.0);
    let nv = (size[1] / house[1]).floor().max(1.0);
    let pitch = [size[0] / nu, size[1] / nv];
    let mut out = Vec::new();
    for j in 0..nv as usize {
        for i in 0..nu as usize {
            out.push(Slot {
                centre: [
                    -size[0] / 2.0 + (i as f64 + 0.5) * pitch[0],
                    -size[1] / 2.0 + (j as f64 + 0.5) * pitch[1],
                ],
                half: [
                    (pitch[0] - PARTY_GAP_M) / 2.0,
                    (pitch[1] - PARTY_GAP_M) / 2.0,
                ],
                yaw: 0.0,
            });
        }
    }
    out
}

/// Whether `CELL_M`-celled districts are the documented 500 m.
const _: () = assert!(CELL_M as u32 * DISTRICT_CELLS == 500);

#[cfg(test)]
mod tests;
