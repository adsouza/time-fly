//! Shared settlement tile data types, constants, and placement inputs used across tile layout,
//! survey, chimneys, street detail, roads, and downstream crates.

use std::collections::HashSet;
use std::sync::{Arc, RwLock};

use bevy_math::DVec2;
use timefly_core::landuse::LandUseSteps;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::civic::Ground;
use timefly_core::settlement::city::playgrounds::Playground;
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::city::{footprint, skyline};
use timefly_core::settlement::layout::MATERIAL_MONUMENT;
use timefly_core::settlement::{Building, DocumentedSite, SiteTile};
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_core::transport::aerial::Footprint;

use crate::finishes::Finish;
use crate::kits::KitTable;
pub use crate::reach::{
    BUILDING_BLOCK_RANGE_M, BUILDING_FULL_RANGE_M, CITY_NEAR_RANGE_M, SETTLEMENT_TILE_M,
    STREET_BLOCK_DETAIL_M,
};

pub use timefly_core::settlement::chimneys::Smoke;

/// A building's base sits this far (m) below the lowest drawn ground under it.
pub const BUILDING_EMBED_M: f32 = 0.3;

/// Number of buildings placed per cooperative step.
pub const BUILDINGS_PER_STEP: usize = 24;

/// A raised building's platform reaches this far (m) beyond its footprint on every side.
pub const PLATFORM_MARGIN_M: f64 = 1.0;

/// How far (m) a foundation stands out from the walls over it.
const FOUNDATION_MARGIN_M: f64 = 0.1;

/// How far (m) the ground may climb a building's walls before it is stood on a foundation
/// ([`Standing`]): to about its ground floor's window sills.
pub const SILL_M: f32 = 0.75;
/// As [`SILL_M`], for a building whose floor stands in the open ([`Standing::Floored`]): less than
/// a boardwalk is over the ground.
pub(crate) const FLOOR_SILL_M: f32 = 0.15;

/// How far (m) an escalator flight's clearance extends around its footprint for poles and signs.
pub(crate) const POLE_CLEAR_M: f64 = 0.5;

/// Whether a point lies beneath one of the outdoor escalator flights (with pole clearance).
pub(crate) fn escalator_under(p: DVec2, flights: &[Footprint]) -> bool {
    flights.iter().any(|f| {
        let off = p - f.centre;
        off.dot(f.axis).abs() < f.half.x + POLE_CLEAR_M
            && off.perp_dot(f.axis).abs() < f.half.y + POLE_CLEAR_M
    })
}

/// What a stack is built of.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Masonry {
    Brick,
    /// Brick under limewash or render.
    White,
    /// Fieldstone.
    Stone,
}

impl Masonry {
    /// The finish it is drawn in on a building of the settlement's own.
    pub fn finish(self) -> Finish {
        match self {
            Masonry::Brick => Finish::Brick,
            Masonry::White => Finish::Lime,
            Masonry::Stone => Finish::Granite,
        }
    }

    /// Its colour (sRGB) on a mapped one, whose plain parts are painted.
    pub fn colour(self) -> [u8; 3] {
        match self {
            Masonry::Brick => [136, 78, 62],
            Masonry::White => [212, 208, 198],
            Masonry::Stone => [128, 124, 116],
        }
    }
}

/// A part of a stack that is a metre wide, deep and high: its middle, its size, and whether it is a
/// clay pot, which is not of the stack's own masonry.
pub(crate) type ChimneyPart = ([f32; 3], [f32; 3], bool);

/// The shaft, the course of bricks that stands out near its top, and the pot over its flue.
pub const PARTS: [ChimneyPart; 3] = [
    ([0.0, 0.45, 0.0], [1.0, 0.9, 1.0], false),
    ([0.0, 0.82, 0.0], [1.2, 0.08, 1.2], false),
    ([0.0, 0.94, 0.0], [0.5, 0.12, 0.5], true),
];

/// A house's chimney. Its place is the way from its building's middle and foot, along the
/// building's own axes (m); a mapped building's are the region's.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Chimney {
    /// The middle of its foot, within the roof, and half its sides.
    pub foot: [f32; 3],
    pub half: [f32; 2],
    pub height_m: f32,
    pub masonry: Masonry,
    /// `false` where the building's own mesh has it.
    pub drawn: bool,
    pub smoke: Smoke,
}

/// A tile: its index on the grid of [`SETTLEMENT_TILE_M`] squares.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct SettlementTileKey {
    pub ix: i64,
    pub iz: i64,
}

impl SettlementTileKey {
    /// The tile whose square holds `at` (region-local `(x, z)` metres).
    pub fn containing(at: DVec2) -> Self {
        let k = (at / SETTLEMENT_TILE_M).floor();
        SettlementTileKey {
            ix: k.x as i64,
            iz: k.y as i64,
        }
    }

    /// Its square, in region-local metres.
    pub fn rect(&self) -> SiteTile {
        SiteTile {
            min_m: [
                self.ix as f64 * SETTLEMENT_TILE_M,
                self.iz as f64 * SETTLEMENT_TILE_M,
            ],
            size_m: SETTLEMENT_TILE_M,
        }
    }

    /// 0 or 1, as the squares of a chessboard: what a tile and its neighbours tell apart by.
    pub fn checker(&self) -> usize {
        (self.ix + self.iz).rem_euclid(2) as usize
    }

    /// The distance (m, along the ground) from `at` to its square's nearest point.
    pub fn distance_m(&self, at: DVec2) -> f64 {
        let r = self.rect();
        let min = DVec2::from(r.min_m);
        let d = (min - at).max(at - (min + r.size_m)).max(DVec2::ZERO);
        d.length()
    }
}

/// The tiles within `range_m` of `camera` (region-local `(x, z)`), nearest first (ties by
/// index).
pub fn needed_settlement_tiles(camera: DVec2, range_m: f64) -> Vec<(SettlementTileKey, f64)> {
    let lo = ((camera - range_m) / SETTLEMENT_TILE_M).floor();
    let hi = ((camera + range_m) / SETTLEMENT_TILE_M).floor();
    let mut out = Vec::new();
    for iz in lo.y as i64..=hi.y as i64 {
        for ix in lo.x as i64..=hi.x as i64 {
            let key = SettlementTileKey { ix, iz };
            let d = key.distance_m(camera);
            if d <= range_m {
                out.push((key, d));
            }
        }
    }
    out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    out
}

/// A building as drawn: region-local, seated at `ground_m`, with its seed, kit and mesh (its
/// kit's mesh for its form in its site's climate, [`crate::kits::KitFamily::mesh`]). On a raised
/// site ([`Site::platform_top_m`](timefly_core::settlement::Site)) it stands on a mud-brick
/// platform from `platform_base_m` up to `ground_m`, [`PLATFORM_MARGIN_M`] wider all round; on a
/// slope, on a foundation ([`PlatformFace::Foundation`]).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlacedBuilding {
    pub building: Building,
    pub ground_m: f32,
    pub seed: u32,
    pub kit: timefly_core::settlement::KitId,
    /// Its mesh's index in [`crate::meshes::MESHES`].
    pub mesh: u16,
    pub platform_base_m: Option<f32>,
    /// What the platform is, where it has one.
    pub platform: PlatformFace,
    /// Site climate permits climbing ivy on masonry.
    pub temperate: bool,
    /// Which tiers draw it, and how far.
    pub band: Band,
    /// Offset from this house's origin to its parent `CityBlock` origin (region-local m),
    /// non-zero only for `Band::CityHouse` so far-end fade stays synchronized with the block.
    #[serde(default)]
    pub block_offset: [f32; 3],
    /// Its chimney, where the winters are cold ([`crate::chimneys`]).
    pub chimney: Option<Chimney>,
}

/// What the platform under a building is, which decides its surface and how far it reaches past
/// the walls.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlatformFace {
    /// A raised site's platform, of the building's own walls (mud brick).
    #[default]
    Walls,
    /// One faced in stone (the kit's baked brick): a Tairona terrace or a Diquís house mound
    /// faced with river cobbles.
    Stone,
    /// The foundation under a building on a slope ([`Standing::floor_m`]): plain walls from its
    /// level floor down to the lowest ground, in concrete under a modern kit's building.
    Foundation,
}

impl PlatformFace {
    /// How far (m) it reaches beyond the footprint on every side.
    pub fn margin_m(self) -> f64 {
        match self {
            PlatformFace::Walls | PlatformFace::Stone => PLATFORM_MARGIN_M,
            PlatformFace::Foundation => FOUNDATION_MARGIN_M,
        }
    }
}

/// How a building stands on a slope. Seated at the lowest ground under it, as on the level, its
/// ground floor's windows, doors and balconies went into the hill on every other side: a block
/// by the Golden Gate Bridge had two of its storeys buried at its uphill corners (Tony,
/// 2026-12-27).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Standing {
    /// Sunk to the lowest ground: earthworks and solid monuments, tents and huts, walls, gates
    /// and anything on posts. Nothing on them is lost in the ground.
    Sunk,
    /// Level with the highest ground along its front (+z), where its door is. The hill may climb
    /// its back, as it does behind a real house.
    Front,
    /// Level with the highest ground along any of its walls, which all have rows of windows.
    AllRound,
    /// As [`Self::AllRound`], and on any slope: its floor can be seen, on a boardwalk or through
    /// an open door, and no ground may come through it.
    Floored,
}

impl Standing {
    /// How a building drawn with `mesh` in `band` stands.
    pub(crate) fn of(mesh: u16, band: Band) -> Standing {
        use timefly_core::settlement::architecture::Design;
        if band == Band::CityBlock {
            // A distant box, whose top alone has to meet its houses'.
            return Standing::Sunk;
        }
        if let Some(design) = crate::meshes::mesh_design(mesh) {
            use Design::*;
            return match design {
                Torii | Obelisk | Stele | Aqueduct | Enclosure | Stockyard | Hayrick | Granary
                | Silo | Pyramid | Borobudur | Mound | Stupa | Bagan | EarthLodge | Turf
                | RockChurch | SplitGate | PalaceGate | Gatehouse | Pylon | BallCourt | Theatre
                | Arena | WaterTower | RoofWaterTower | RoofBadgir | Helipad | ConicalTower
                | Friary | Greyfriars | HitchingRail => Standing::Sunk,
                Factory | StripMall | School | Hospital | WardHospital | ParkHouse
                | FireStation | PoliceStation | FuelStation | SlabFlats | BoardSchool
                | WoodenSchool | SchoolFront | SchoolWing | ChurchWall | ChurchHall
                | ChurchTower => Standing::AllRound,
                FalseFront | FrontierHotel | Saloon => Standing::Floored,
                _ => Standing::Front,
            };
        }
        match crate::meshes::MESHES[usize::from(mesh)] {
            "low_rise" | "flats" | "tower" | "hipped_house" => Standing::AllRound,
            "courtyard_house" | "house" | "small_court" | "lime_terrace" | "gabled_house"
            | "thatched_house" | "porch_house" | "plank_house" | "pueblo_block"
            | "pueblo_court" | "veranda_house" => Standing::Front,
            _ => Standing::Sunk,
        }
    }

    /// The level (m) of the floor of a building over `f`, where it stands on a foundation:
    /// `None` where the ground climbs its walls no higher than its sill ([`SILL_M`]) over
    /// `lowest`, the lowest ground under it. `ground_at` is a point's drawn height, `corners` the
    /// corners'.
    pub(crate) fn floor_m(
        self,
        f: &timefly_core::settlement::OrientedRect,
        lowest: f32,
        corners: [f32; 4],
        ground_at: impl Fn([f64; 2]) -> f32,
    ) -> Option<f32> {
        // The centre's ground is hidden by the building, so only its walls' counts.
        let sill = if self == Standing::Floored {
            FLOOR_SILL_M
        } else {
            SILL_M
        };
        let steep = |floor: f32| floor - lowest > sill;
        if self == Standing::Sunk || !steep(corners.into_iter().fold(f32::MIN, f32::max)) {
            return None;
        }
        let c = f.corners();
        let (s, cos) = f.yaw.sin_cos();
        let side = |k: usize| {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            // Its outward direction's share along the front's (+z turned by the yaw).
            let out = [mid[0] - f.centre[0], mid[1] - f.centre[1]];
            let front = (out[0] * s + out[1] * cos) > 0.9 * f.half[1];
            (
                front,
                corners[k].max(corners[(k + 1) % 4]).max(ground_at(mid)),
            )
        };
        let floor = (0..4)
            .map(side)
            .filter(|&(front, _)| front || self != Standing::Front)
            .map(|(_, high)| high)
            .fold(f32::MIN, f32::max);
        steep(floor).then_some(floor)
    }
}

/// The seat of a works building of `mesh` over `f`: its base (m) and, on a slope, its
/// foundation's foot.
pub(crate) fn works_levels(
    mesh: u16,
    f: &timefly_core::settlement::OrientedRect,
    ground_at: impl Fn([f64; 2]) -> f32,
) -> (f32, Option<f32>) {
    let corners = f.corners().map(&ground_at);
    let lowest = corners.into_iter().fold(ground_at(f.centre), f32::min);
    let foot = lowest - BUILDING_EMBED_M;
    match Standing::of(mesh, Band::Any).floor_m(f, lowest, corners, ground_at) {
        Some(floor) => (floor - BUILDING_EMBED_M, Some(foot)),
        None => (foot, None),
    }
}

/// Which tiers draw a placed building, and how far ([`Band::block_reach`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Band {
    /// Full, then block, out to [`BUILDING_BLOCK_RANGE_M`].
    #[default]
    Any,
    /// An individually mapped skyline roof, preferred for full meshes and comparable block sizes.
    Mapped,
    /// A detached house keeps its own roof beyond the city block transition.
    Detached,
    /// A row of houses filling a gap between a street block's surveyed ones: flat-roofed as
    /// they are, and standing off their outlines alone, not off the ground between them.
    StreetRow,
    /// A city district's house: full, then block, out to [`CITY_NEAR_RANGE_M`].
    CityHouse,
    /// A city district's house whose street block's box would stand across a town wall or over
    /// water: the house itself draws out to [`BUILDING_BLOCK_RANGE_M`] in the box's place.
    BesideWall,
    /// A city street block's box (`Layout::masses`): block only, from [`CITY_NEAR_RANGE_M`]
    /// out to [`BUILDING_BLOCK_RANGE_M`].
    CityBlock,
}

impl Band {
    /// Every band, each at its own number.
    pub const ALL: [Band; 7] = [
        Band::Any,
        Band::Mapped,
        Band::Detached,
        Band::StreetRow,
        Band::CityHouse,
        Band::BesideWall,
        Band::CityBlock,
    ];

    /// Whether the full tier draws it.
    pub fn full(self) -> bool {
        self != Band::CityBlock
    }

    /// The distances (m) between which the block tier draws it: its start and end crossfades'
    /// middles.
    pub fn block_reach_scaled(self, lod_scale: f32) -> (f32, f32) {
        let s = lod_scale.clamp(0.0, 1.0);
        match self {
            Band::Any | Band::Mapped | Band::Detached | Band::StreetRow | Band::BesideWall => {
                (BUILDING_FULL_RANGE_M * s, BUILDING_BLOCK_RANGE_M)
            }
            Band::CityHouse => (BUILDING_FULL_RANGE_M * s, CITY_NEAR_RANGE_M * s),
            Band::CityBlock => (CITY_NEAR_RANGE_M * s, BUILDING_BLOCK_RANGE_M),
        }
    }

    pub fn block_reach(self) -> (f32, f32) {
        self.block_reach_scaled(1.0)
    }
}

/// Whether a city district's building is one of its landmarks (a parish church, a ringed
/// city's temple and gateway: [`timefly_core::settlement::city::fabric`]), which no block box stands
/// in for, rather than a house.
pub fn city_landmark(b: &Building) -> bool {
    b.material == MATERIAL_MONUMENT
        || timefly_core::settlement::architecture::Design::from_form(b.form)
            .is_some_and(timefly_core::settlement::architecture::Design::is_civic_landmark)
}

/// Shared by all tile jobs in this dated region. Only active source districts near a
/// generated layout are projected; candidates later query the 64 m triangle index.
#[derive(Default)]
pub(crate) struct SkylineFootprints {
    pub(crate) districts: HashSet<skyline::District>,
    pub(crate) roofs: SurveyGround<f32>,
}

impl SkylineFootprints {
    pub(crate) fn add(&mut self, district: skyline::District, buildings: &[Building]) {
        if self.districts.insert(district) {
            for building in buildings {
                let [a, b, c, d] = building.footprint.corners().map(DVec2::from);
                self.roofs.insert_with([a, b, c], building.height_m);
                self.roofs.insert_with([a, c, d], building.height_m);
            }
        }
    }
}

/// What a settlement tile is placed from, owned (for a task): the grid, its LOD lattice, the kit
/// table, the documented sites, the region's first farming age and the land-use steps its age
/// reads (HYDE's population density; empty where nothing is known).
#[derive(Clone)]
pub struct SettlementSource {
    /// The region's built works (airport strips, landmarks), which houses keep off.
    pub works: Arc<timefly_core::works::Works>,
    /// Whether [`Self::works`] holds any of the loaded walls (the Great Wall's course, Hadrian's
    /// Wall), which the web's worker does not have ([`crate::remote`]).
    pub loaded_walls: bool,
    // Only these local slopes need the finer road mesh. Cache them once
    // per region rather than searching all landmarks for every road.
    pub terrace_slopes: Arc<[(DVec2, f64)]>,
    /// The outdoor escalators' flights, which stand in place of their mapped footpaths.
    pub escalators: Arc<[Footprint]>,
    /// The ground of Central Park's sights, which lay their own paths.
    pub paved: Arc<[timefly_core::landmarks::Area]>,
    pub rails: Option<Arc<timefly_core::works::RailClearance>>,
    pub grid: Arc<RegionGrid>,
    pub settings: LodSettings,
    pub kits: &'static KitTable,
    pub documented: &'static [DocumentedSite],
    pub city_footprints: Arc<Vec<footprint::CityFootprint>>,
    /// What its cities' pavements and stone streets are laid with.
    pub paving: Arc<timefly_core::settlement::city::paving::Paving>,
    pub(crate) mapped_skyline: Arc<RwLock<SkylineFootprints>>,
    pub first_farming: Option<timefly_core::deep_time::YearsBp>,
    pub landuse: LandUseSteps,
    /// The region's mapped playgrounds ([`timefly_core::settlement::city::mapped_playgrounds`]), read
    /// when a tile first streams present-day buildings. Shared by the source's clones, one a
    /// tile job, so the region projects them once.
    pub(crate) mapped_playgrounds: Arc<std::sync::OnceLock<Vec<Playground>>>,
    /// The region's mapped grounds and courts ([`timefly_core::settlement::city::mapped_grounds`],
    /// [`timefly_core::settlement::city::courts`]), read
    /// with its mapped playgrounds.
    pub(crate) mapped_grounds: Arc<std::sync::OnceLock<Vec<Ground>>>,
    /// Active onshore oilfields projected into this region.
    pub(crate) oilfields:
        Arc<std::sync::OnceLock<Vec<timefly_core::settlement::oilfields::RegionOilField>>>,
    /// The stone quays of the region's walled canals (Venice's side canals).
    pub canal_quays: Arc<[timefly_core::landmarks::canals::Quay]>,
}

impl SettlementSource {
    /// Active onshore oilfields intersecting this region.
    pub fn oilfields(&self) -> &[timefly_core::settlement::oilfields::RegionOilField] {
        self.oilfields
            .get_or_init(|| timefly_core::settlement::oilfields::region_oilfields(&self.grid.spec))
    }

    /// Whether a canal's water lies within `reach_m` of `p`.
    pub(crate) fn canal_within(&self, p: DVec2, reach_m: f64) -> bool {
        self.works.canal_near(p, reach_m)
    }

    /// Whether an outdoor escalator stands at `p`, or so near that a pole would be in its way.
    pub(crate) fn escalator_at(&self, p: DVec2) -> bool {
        escalator_under(p, &self.escalators)
    }
}

/// The ground under a generated city's streets, whose carriageway is the terrain's paint
/// ([`crate::street_kit::Ground`]).
pub(crate) struct PaintedGround<'a>(pub(crate) &'a SettlementSource);

impl crate::street_kit::Ground for PaintedGround<'_> {
    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(&self.0.grid, &self.0.settings, p.x, p.y, 0)
    }
    fn road(&self, p: DVec2) -> f32 {
        self.ground(p) + 0.02
    }
    fn road_and_ground(&self, p: DVec2) -> (f32, f32) {
        let g = self.ground(p);
        (g + 0.02, g)
    }
    fn canal_within(&self, p: DVec2, reach_m: f64) -> bool {
        self.0.canal_within(p, reach_m)
    }
    fn escalator_at(&self, p: DVec2) -> bool {
        self.0.escalator_at(p)
    }
}
