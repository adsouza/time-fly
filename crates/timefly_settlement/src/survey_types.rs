//! Shared tile-survey data types below the settlement builder passes (`survey`, `roads`,
//! `frontages`, `street_detail`, `street_signs`, `street_trees`, `climbers`, `troughs`, `wind`,
//! `power`, `industry`, `marina`, `mapped_roofs`, and `golf`).
//!
//! Each owning module keeps its inherent `impl` blocks and re-exports these types so external
//! paths stay unchanged.

use std::collections::HashMap;
use std::sync::Arc;

use bevy_math::{DVec2, Vec2, Vec3};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use timefly_core::cell_map::{CellMap, CellSet};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::biome::BiomeClass;
use timefly_core::settlement::city::bike_racks::{Cycling, Lay, Rack};
use timefly_core::settlement::city::dumpsters::DumpsterPaint;
use timefly_core::settlement::city::hydrants::{HydrantDesign, HydrantPaint};
use timefly_core::settlement::city::link_kiosks::LinkMake;
use timefly_core::settlement::city::mailboxes::{MailPaint, MailboxDesign};
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_core::settlement::city::street_bins::{Bin, BinPaint};
use timefly_core::settlement::city::street_detail::{LampStyle, Style};
use timefly_core::settlement::city::street_trees::{Guard, StreetTreeKind};
use timefly_core::settlement::city::survey::{MappedBlocks, SurveyGround};
use timefly_core::settlement::marinas::Craft;
use timefly_core::settlement::power::{Pylon, Voltage};
use timefly_core::settlement::troughs::{Holds, Make, Size};
use timefly_core::settlement::wind::Engine;
use timefly_core::vegetation::flowers::Climber;
use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};
use timefly_wording::street_signs::{HighwayPaint, StreetPaint, StreetVoice};

use crate::meshes::SurveyWalls;
use crate::reach::SITE_REACH_M;
use crate::tile_types::{SettlementSource, SettlementTileKey};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::survey::{MAPPED_CELL_M, MAPPED_SUPPORT_M};

/// Side (m) of one survey chunk.
pub const CHUNK_M: f64 = 400.;

/// Reach (m) around a tile inspected by survey packs.
pub(crate) const SURVEY_REACH_M: f64 = SITE_REACH_M + MAPPED_SUPPORT_M + MAPPED_CELL_M;

/// Centre latitude/longitude (deg), half-extent (deg), and calendar year around tile `key`.
pub fn neighbourhood(source: &SettlementSource, key: SettlementTileKey) -> (f64, f64, f64, YearCe) {
    let rect = key.rect();
    let mid = DVec2::from(rect.min_m) + rect.size_m / 2.;
    let dir = source.grid.spec.frame().local_to_dir(mid.x, mid.y);
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let year = source.grid.spec.snapshot.date();
    // Circumscribe the tile plus the sites that can extend into its neighbours.
    let dy = (rect.size_m / 2. + SURVEY_REACH_M + 80.) * std::f64::consts::SQRT_2 / 110_000.;
    (lat, lon, dy, year)
}

/// Whether `p` lies in a city of canals ([`timefly_core::settlement::city::venice`]).
pub fn in_canal_city(source: &SettlementSource, p: DVec2) -> bool {
    let spec = &source.grid.spec;
    let geo = render_to_geo(spec.frame().basis().local_to_dir(p.x, p.y));
    let (lat, lon) = geo_to_latlon(geo);
    timefly_core::settlement::city::venice::on_foot(lat, lon, spec.snapshot.date())
}

// ---------------------------------------------------------------------------
// frontages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Street {
    pub(crate) a: DVec2,
    pub(crate) b: DVec2,
    pub(crate) half: f64,
    pub(crate) id: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StreetFrontages {
    pub(crate) streets: Vec<Street>,
    pub(crate) cells: CellMap<(i32, i32), Vec<usize>>,
}

// ---------------------------------------------------------------------------
// roads
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Strip {
    pub corners: [Vec3; 4],
    pub colour: [u8; 3],
}

/// A road surface that raised roads' walls and edge lines keep off.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Carriageway {
    /// As [`Span::corners`]: start and end of one side, then end and start of the other.
    pub corners: [DVec2; 4],
    pub lifts: [f32; 2],
    /// Whether all its traffic runs from its start to its end.
    pub one_way: bool,
}

/// A stretch of a road without its wall and edge line: the side, and shares of its length.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Opening {
    pub side: u8,
    pub from: f32,
    pub to: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Span {
    pub corners: [Vec3; 4],
    pub(crate) lanes: u8,
    pub(crate) colour: [u8; 3],
    pub(crate) two_way: bool,
    pub(crate) station: f32,
    pub(crate) length: f32,
    pub(crate) deck: bool,
    pub(crate) parapets: bool,
    /// Where its parapets and edge lines are left out: on another road's surface.
    pub(crate) openings: Vec<Opening>,
    /// The lifts over the ground at its start and end.
    pub(crate) lifts: [f32; 2],
    pub(crate) column: Option<Column>,
}

// The shaft extends to the bed, but the level used to reject columns
// crossing a lower road is measured above the surface (including water).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Column {
    pub top: Vec3,
    pub floor: f32,
    pub lift: f32,
}

// ---------------------------------------------------------------------------
// industry
// ---------------------------------------------------------------------------

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct FactoryZones {
    pub area: Arc<SurveyGround>,
    pub(crate) boundary: Arc<SurveyGround>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Surface {
    pub(crate) face: [Vec3; 3],
    // Surveyed banks use the region terrain material.
    pub(crate) colour: Option<[u8; 3]>,
}

// ---------------------------------------------------------------------------
// mapped_roofs
// ---------------------------------------------------------------------------

pub const ROOF_PAGE: i32 = 16;
pub type PageKey = (i32, i32);
pub type Page = [u32; (ROOF_PAGE * ROOF_PAGE) as usize];

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RoofPages {
    #[serde(with = "packed_pages")]
    pub pages: CellMap<PageKey, Box<Page>>,
    // Only a directory flag per 192 m page. Streets need no roof samples
    // and must not claim a roof cell or evict crops from open countryside.
    pub(crate) streets: CellSet<PageKey>,
}

/// [`RoofPages::pages`] as a list: serde has no arrays as long as a [`Page`].
mod packed_pages {
    use super::{CellMap, Deserialize, Deserializer, Error, Page, PageKey, Serializer};

    pub fn serialize<S: Serializer>(
        pages: &CellMap<PageKey, Box<Page>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        s.collect_seq(pages.iter().map(|(key, page)| (key, page.as_slice())))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<CellMap<PageKey, Box<Page>>, D::Error> {
        Vec::<(PageKey, Vec<u32>)>::deserialize(d)?
            .into_iter()
            .map(|(key, page)| {
                let page = page
                    .into_boxed_slice()
                    .try_into()
                    .map_err(|_| D::Error::custom("a roof page's length"))?;
                Ok((key, page))
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// marina
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moored {
    pub at: Vec3,
    /// The bow's bearing about the vertical, from `+x`.
    pub yaw: f32,
    pub length_m: f32,
    pub beam_m: f32,
    pub craft: Craft,
    pub seed: u32,
}

// ---------------------------------------------------------------------------
// wind & power
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindPlaced {
    /// Its foot. One at sea has the water's level.
    pub at: Vec3,
    pub engine: Engine,
    /// A turbine's hub height and rotor diameter (m).
    pub hub_m: f32,
    pub rotor_m: f32,
    pub at_sea: bool,
    /// Turned by this about y, its +X looks into the wind.
    pub yaw: f32,
    /// Whether a turbine's blades have red bands for aircraft to see, as the tall ones of
    /// Germany and its neighbours do.
    pub banded: bool,
    /// Which of its kind's models a windmill has.
    pub look: usize,
    pub seed: u32,
}

/// How a pylon stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stood {
    /// Its foot on the drawn ground, or the water's level (region-local).
    pub at: Vec3,
    pub height: f32,
    /// Turned by this about y, its +X looks along the line.
    pub yaw: f32,
    /// It is the gantry of a yard at the line's end, and no pylon.
    pub gantry: bool,
}

/// What all of a line's pylons share.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Line {
    pub pylon: Pylon,
    pub voltage: Voltage,
    pub one_side: bool,
}

/// A pylon of the tile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PowerPlaced {
    pub line: Line,
    pub stood: Stood,
    /// Another line's pylon stands here and holds these wires too.
    pub shared: bool,
    /// The next one, if wires go on to it.
    pub next: Option<Stood>,
    /// The yard behind it, if it is a gantry.
    pub yard: Option<Yard>,
}

/// The end of a line in a substation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Yard {
    /// Turned by this about y, its +X looks away from the line.
    pub yaw: f32,
    /// How far (m) its gravel lies over the gantry's foot, if the ground is level enough for more
    /// of it than the gantry.
    pub level: Option<f32>,
}

// ---------------------------------------------------------------------------
// street_signs & canopies
// ---------------------------------------------------------------------------

/// A street leaving a crossing: its direction, half its width (m) and its name's cell.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Way {
    pub dir: DVec2,
    pub half: f64,
    pub cell: u8,
}

/// The corner between two streets of a crossing: where their kerbs meet, and the way from the
/// middle of the crossing to it.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corner {
    pub kerb: DVec2,
    pub out: DVec2,
    pub ways: [Way; 2],
}

/// A crossing of named streets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crossing {
    pub at: DVec2,
    pub corners: Vec<Corner>,
}

/// A spot for a sign over a highway.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub at: DVec2,
    pub dir: DVec2,
    pub lanes: u8,
    pub after_exit: bool,
}

/// A sign's plate: which way it faces (yaw), its middle's height over the sign's foot (m), what
/// it says and its paint; a `finger` ends in a point.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plate {
    pub facing: f32,
    pub up: f32,
    pub cell: u8,
    pub paint: StreetPaint,
    pub finger: bool,
}

/// What holds a street sign.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stand {
    /// A post, its plates lettered on both sides.
    Post,
    /// Two short legs.
    Board,
    /// A house's wall.
    Wall,
}

/// A street sign with its foot (or its place on the wall) at `at`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreetSign {
    pub at: Vec3,
    pub stand: Stand,
    pub plates: Vec<Plate>,
    pub voice: StreetVoice,
}

/// A sign on a beam across a highway: `at` is the middle of the road under it, `facing` the
/// yaw toward the traffic it is read by, `legs` how far (m) out from the middle its legs stand
/// on the reader's right and left, where they do, and how far (m) below the road their feet are.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HighwaySign {
    pub at: Vec3,
    pub facing: f32,
    pub legs: [Option<[f32; 2]>; 2],
    pub cell: u8,
    pub voice: StreetVoice,
    pub paint: HighwayPaint,
}

/// What an awning is made of.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanopyMake {
    /// Canvas over a frame, in one of `street_signs::canopies::CANVAS`'s colours.
    Canvas(u8),
    /// A flat roof of metal with lights along its edge.
    Marquee,
}

/// An awning over the door at `at`, on the wall that faces `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Canopy {
    pub at: Vec3,
    pub facing: f32,
    pub width: f32,
    pub depth: f32,
    pub make: CanopyMake,
}

// ---------------------------------------------------------------------------
// street_trees & climbers
// ---------------------------------------------------------------------------

/// A street tree, standing at `at` (the pavement's top) in a railed bed along the street
/// (`facing`, yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreetTree {
    pub at: Vec3,
    pub facing: f32,
    pub kind: StreetTreeKind,
    pub height: f32,
    pub seed: u32,
    pub guard: Guard,
    /// The biome round it.
    pub biome: BiomeClass,
}

/// What a row's trees stand on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Footing {
    /// The raised sidewalk of a mapped street, or of a generated block.
    Sidewalk,
    BlockSidewalk,
    /// The ground beside the carriageway.
    Ground,
    /// The ground by a canal's stone edge.
    Quay,
}

/// A stretch of kerb: from `a` to `b`, `out` pointing off the carriageway (unit), with `walk_m`
/// of pavement.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Kerb {
    pub(crate) a: DVec2,
    pub(crate) b: DVec2,
    pub(crate) out: DVec2,
    pub(crate) walk_m: f64,
}

/// One side of a street from corner to corner, where trees could stand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub(crate) kerbs: Vec<Kerb>,
    pub(crate) footing: Footing,
    pub(crate) wide: bool,
    pub(crate) corner_m: f64,
    /// Tells its street from others, the same for both sides of a straight one.
    pub(crate) line: DVec2,
}

/// A climber on a wall: its foot at the wall's at `at`, facing out from it (`facing`, yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WallClimber {
    pub at: Vec3,
    pub facing: f32,
    pub width: f32,
    pub height: f32,
    pub kind: Climber,
    pub seed: u32,
}

// ---------------------------------------------------------------------------
// street_detail sub-types & shop patio geometry
// ---------------------------------------------------------------------------

/// How far (m) a patio's railing stands out from its shop's wall.
pub(crate) const PATIO_OUT_M: f32 = 1.92;

/// The ends of the patio of a shop `width` m wide, along its wall from the shop's middle.
pub(crate) fn patio_ends(width: f32) -> [f32; 2] {
    let lo = -width * 0.5 + 0.18;
    [lo, (width * 0.5 - 1.26).max(lo + 1.2)]
}

/// All that decides a rack's mesh: racks alike in it share one.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RackKind {
    pub rack: Rack,
    pub lay: Lay,
    pub cycling: Cycling,
    /// The calendar year (CE), which its bicycles are of.
    pub year: i16,
    /// Which arrangement, below `street_detail::bike_racks::VARIANTS`.
    pub variant: u8,
}

/// A bin with its foot at `at`, its opening toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreetBin {
    pub at: Vec3,
    pub facing: f32,
    pub bin: Bin,
    pub paint: BinPaint,
    pub recycling: bool,
}

/// A mailbox with its foot at `at`, its slot toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mailbox {
    pub at: Vec3,
    pub facing: f32,
    pub design: MailboxDesign,
    pub paint: MailPaint,
}

/// A hydrant with its foot at `at`, its front toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hydrant {
    pub at: Vec3,
    pub facing: f32,
    pub design: HydrantDesign,
    pub body: HydrantPaint,
    pub top: HydrantPaint,
}

/// A dumpster with its middle at `at` on the ground, its front toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dumpster {
    pub at: Vec3,
    pub facing: f32,
    pub paint: DumpsterPaint,
    /// A number (0 to 1) of its own: whether raccoons are in it, and how many.
    pub own: f32,
}

/// A kiosk with its foot at `at`, its tablet toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkKiosk {
    pub at: Vec3,
    pub facing: f32,
    pub make: LinkMake,
}

/// One street detail piece, region-local.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Piece {
    Slab {
        edge: [Vec3; 2],
        rise: f32,
        outer: [Vec3; 2],
        back: f32,
        quay: bool,
        colour: [u8; 3],
    },
    Paint {
        corners: [Vec3; 4],
        colour: [u8; 3],
    },
    Signal {
        at: Vec3,
        arm: f32,
        reach: f32,
        faces: Vec<f32>,
        pedestrian: Vec<f32>,
        style: Style,
    },
    BusStop {
        at: Vec3,
        facing: f32,
        shelter: bool,
        bench: bool,
    },
    StreetLamp {
        at: Vec3,
        facing: f32,
        reach: f32,
        style: LampStyle,
    },
    UtilityPole {
        at: Vec3,
        crossarm: f32,
        height: f32,
        concrete: bool,
    },
    Wire {
        a: Vec3,
        b: Vec3,
        sag: f32,
    },
    SewerLid {
        at: Vec3,
        yaw: f32,
        grate: bool,
    },
    CurbRamp {
        edge: [Vec3; 2],
        lip: [Vec3; 2],
        back: [Vec3; 2],
        tactile: bool,
    },
    Bumpout {
        edge: [Vec3; 2],
        base: [Vec3; 2],
        rise: f32,
        planter: bool,
    },
    Shopfront {
        at: Vec3,
        facing: f32,
        width: f32,
        height: f32,
        shop_id: u16,
        lang: Option<SignLanguage>,
        era: ShopEra,
        emblem: PharmacyEmblem,
        wire_to: Option<Vec3>,
        patio: bool,
    },
    BikeRack {
        ends: [Vec3; 2],
        kind: RackKind,
    },
    StreetBin(StreetBin),
    Mailbox(Mailbox),
    Hydrant(Hydrant),
    Dumpster(Dumpster),
    LinkKiosk(LinkKiosk),
    StreetSign(StreetSign),
    HighwaySign(HighwaySign),
    Canopy(Canopy),
    StreetTree(StreetTree),
    Climber(WallClimber),
    Flag {
        at: Vec3,
    },
    Fence {
        ends: [Vec3; 2],
    },
    Trough {
        at: Vec3,
        yaw: f32,
        size: Size,
        make: Make,
        holds: Holds,
        horses: Vec<Vec3>,
    },
}

impl Piece {
    /// A point of the piece, which places it in a chunk.
    pub fn anchor(&self) -> Vec3 {
        match self {
            Piece::Slab { edge, .. }
            | Piece::CurbRamp { edge, .. }
            | Piece::Bumpout { edge, .. } => (edge[0] + edge[1]) * 0.5,
            Piece::Paint { corners, .. } => (corners[0] + corners[2]) * 0.5,
            Piece::Wire { a, b, .. } => (*a + *b) * 0.5,
            Piece::BikeRack { ends, .. } | Piece::Fence { ends } => (ends[0] + ends[1]) * 0.5,
            Piece::Signal { at, .. }
            | Piece::BusStop { at, .. }
            | Piece::StreetLamp { at, .. }
            | Piece::UtilityPole { at, .. }
            | Piece::SewerLid { at, .. }
            | Piece::Shopfront { at, .. }
            | Piece::Trough { at, .. }
            | Piece::Flag { at }
            | Piece::StreetBin(StreetBin { at, .. })
            | Piece::Mailbox(Mailbox { at, .. })
            | Piece::Hydrant(Hydrant { at, .. })
            | Piece::Dumpster(Dumpster { at, .. })
            | Piece::LinkKiosk(LinkKiosk { at, .. })
            | Piece::StreetSign(StreetSign { at, .. })
            | Piece::HighwaySign(HighwaySign { at, .. })
            | Piece::Canopy(Canopy { at, .. })
            | Piece::StreetTree(StreetTree { at, .. })
            | Piece::Climber(WallClimber { at, .. }) => *at,
        }
    }
}

// ---------------------------------------------------------------------------
// survey (Survey, Chunk, Solid, Facade, Attic)
// ---------------------------------------------------------------------------

/// A sloping roof round a house's outline.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Attic {
    pub(crate) mansard: bool,
    /// How far in each point of its rings moves on the way up (m); empty until it is cut
    /// and where the outline has no room.
    pub(crate) shifts: Vec<Vec2>,
}

/// A mapped building's windowed walls: the seed they vary by, their material, and the kit whose
/// town houses they belong with (`None`: the metro's modern facades).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Facade {
    pub(crate) seed: u32,
    pub(crate) material: u16,
    pub(crate) kit: Option<timefly_core::settlement::KitId>,
}

/// The windowed walls of a chunk's mapped buildings, by the kit that draws them ([`Facade`]).
pub type Facades = HashMap<Option<timefly_core::settlement::KitId>, SurveyWalls>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Solid {
    pub(crate) rings: Vec<Vec<DVec2>>,
    pub(crate) triangles: Vec<[usize; 3]>,
    pub(crate) base: f32,
    pub(crate) top: f32,
    pub(crate) ground_m: f32,
    pub(crate) foundation_m: f32,
    pub(crate) form: u8,
    pub(crate) point: bool,
    pub(crate) roof_shape: u8,
    pub(crate) roof_rise: f32,
    /// Its sloping roof round any outline, before every other roof.
    pub(crate) attic: Option<Attic>,
    pub(crate) facade: Option<Facade>,
    pub(crate) wall: [u8; 3],
    pub(crate) roof: [u8; 3],
    pub(crate) chimney: Option<crate::chimneys::Mapped>,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Chunk {
    pub buildings: Vec<Solid>,
    pub surfaces: Vec<Surface>,
    pub roads: Vec<Strip>,
    pub freeways: Vec<Span>,
    /// The present-day streets' close detail ([`crate::street_detail`]).
    pub street: Vec<Piece>,
    /// The small craft of the marinas ([`crate::marina`]).
    pub boats: Vec<Moored>,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Survey {
    pub streets: Arc<StreetFrontages>,
    pub ground: Arc<SurveyGround>,
    // Today's narrow streets before the Present, which houses keep off but distant blocks don't.
    pub lanes: Arc<SurveyGround>,
    // Reserve these for vegetation and generated lots, without displacing mapped skylines.
    pub generated_only: Arc<SurveyGround>,
    // Reserve these for generated lots and roads only: ground that keeps its trees (a mapped
    // cemetery, `Surface::Graves`). Not a vegetation reservation ([`Self::reservations`]).
    pub planted_only: Arc<SurveyGround>,
    /// The turbines and windmills that stand in the tile ([`crate::wind`]).
    pub wind: Vec<WindPlaced>,
    /// The pylons that stand in the tile, with their wires ([`crate::power`]).
    pub power: Vec<PowerPlaced>,
    /// The ground of the tile under wires, where no tree grows.
    pub under_lines: Vec<timefly_core::settlement::field::Round>,
    /// The strips under the wires, where no made-up house stands but a road may pass, until the
    /// tile is laid out.
    pub wayleaves: Arc<SurveyGround>,
    /// The windmills' ground, until the mapped buildings are placed: one there is the mill.
    pub mills: Arc<SurveyGround>,
    // The mapped footways, tracks and steps alone (also reserved above), which a mapped
    // playground's play area keeps off.
    pub paths: Arc<SurveyGround>,
    // Temporary column clearance index, released before streaming meshes.
    pub freeway_levels: Arc<SurveyGround<f32>>,
    /// Retained copy of elevated road levels (`-lift`) for vertical building-viaduct checks;
    /// cleared in `TileJob::finish()` once modern buildings have been seated.
    pub viaduct_levels: Arc<SurveyGround<f32>>,
    // The road surfaces that raised roads' walls and edge lines keep off, released before streaming meshes.
    pub carriageways: Arc<Vec<Carriageway>>,
    /// The named streets' crossings and the places for signs over highways, until the signs
    /// go up ([`crate::street_signs`]).
    pub crossings: Vec<Crossing>,
    pub highway_spots: Vec<Spot>,
    /// The highways and slip roads drawn, for the trucks.
    pub highways: Arc<Vec<timefly_core::transport::trucks::Stretch>>,
    /// The sides of streets with room for trees, until they are planted
    /// ([`crate::street_trees`]).
    pub tree_rows: Vec<Row>,
    /// The streets that carts drive, where the year had any ([`crate::roads::ways`]).
    pub ways: Arc<Vec<timefly_core::transport::buses::laid::Way>>,
    /// Where people ride bicycles: today's cycle lanes, tracks and paths, near the fly.
    pub rides: Arc<Vec<timefly_core::transport::bikes::Lane>>,
    /// Sidewalk stretches where kids ride kick scooters in both directions.
    pub sidewalks: Arc<Vec<timefly_core::transport::scooters::Walk>>,
    pub blocks: Arc<MappedBlocks>,
    pub factory_zones: FactoryZones,
    pub decks: Arc<SurveyGround>,
    // Pier deck top elevations (m) for suppressing ground footpaths and seating pier roads.
    pub pier_decks: Arc<SurveyGround<f32>>,
    // Only the rendered land triangles, never the deck or its bounding box.
    pub shore: Arc<SurveyGround<f32>>,
    pub ports: Arc<Vec<(u64, timefly_core::maritime::harbours::Shore)>>,
    pub chunks: Arc<CellMap<(i32, i32), Chunk>>,
    pub detail: crate::reach::TileDetail,
    pub roofs: Arc<RoofPages>,
    /// The golf courses' strokes whose middles lie in the tile, for the ground's paint.
    pub golf: Arc<Vec<timefly_core::settlement::city::golf::Stroke>>,
    pub(crate) painted_blocks: timefly_core::settlement::city::survey::MappedCoverage,
    /// The roofs whose ground is paved however thinly they stand ([`Self::pave_round`]).
    pub(crate) paved_blocks: timefly_core::settlement::city::survey::MappedCoverage,
}
