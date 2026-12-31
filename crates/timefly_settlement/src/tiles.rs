//! Streaming settlement tiles around the fly (M5 plan D7, Task 12): the shell over
//! [`timefly_core::settlement`].
//!
//! - **What is needed.** Square tiles of [`SETTLEMENT_TILE_M`] on a grid from the region's
//!   centre, every one whose nearest point is within [`BUILDING_BLOCK_RANGE_M`] of the camera
//!   along the ground ([`needed_settlement_tiles`]), nearest first.
//! - **Placing** ([`place_settlement_tile`], pure): the tile's sites ([`sites_in`]), each laid out
//!   ([`layout`]) and turned into the region's frame ([`SettlementField`]), each building seated
//!   on the drawn ground (the lowest of its centre and corners, less [`BUILDING_EMBED_M`], or a
//!   level foundation where the ground climbs its walls: [`PlatformFace::Foundation`]).
//!   Natively one [`AsyncComputeTaskPool`] task per tile, at most [`MAX_SETTLEMENT_TILES_IN_FLIGHT`]
//!   at once; on the web the nearest tile is placed on the main thread while the frame's
//!   [`WEB_SETTLEMENT_BUDGET_MS`] lasts (a tile is a few sites, so one tile is the smallest step).
//! - **Stale results.** Every placement carries the generation it was started in; clearing
//!   (a new grid, a snapshot change, leaving the region) starts a new generation, and a result of
//!   another generation is dropped ([`SettlementTiles::accepts`]).
//! - **Drawing** ([`crate::pools`]): a placed tile gets one entity anchored at its corner and, under
//!   it, each building twice: its form's full mesh out to [`BUILDING_FULL_RANGE_M`] and the block
//!   tier's box from there to [`BUILDING_BLOCK_RANGE_M`], crossfading over [`TIER_BAND_M`]. A
//!   recorded city's district ([`Band`]) draws its houses out to [`CITY_NEAR_RANGE_M`] only, and
//!   one box per street block ([`Layout::masses`]) from there out, crossfading over
//!   [`CITY_BAND_M`].
//! - **Reservation.** Plants keep off footprints and paths: a plant tile is placed with the
//!   [`SettlementField`] of every settlement tile whose sites can reach it
//!   ([`SettlementTiles::field_for`]), and waits until those are placed.
//! - **Clearing.** A new grid, a [`RegionSnapshotChanged`] or no region despawns every tile, so
//!   no building of the old region or era survives; tiles no longer needed are despawned.
//! - **Reporting.** [`SettlementsReady`] once each time every needed tile is placed after a change.

use std::collections::HashSet;
use std::sync::{Arc, RwLock};
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::landmarks::params::Params;

use crate::prelude::*;
use bevy_math::{DVec2, DVec3};
use timefly_core::culture::{Chronology, Regions};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::render_to_geo;
use timefly_core::landuse::{Arrival, LandUseSteps, sample};

use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::civic::{Ground, Marks};
use timefly_core::settlement::city::courts::Courts;
use timefly_core::settlement::city::playgrounds::Playground;
use timefly_core::settlement::city::street_rows::{
    GAPS_OPEN_FROM, SURVEYED_REACH_M, gaps_known, moved_lots, street_rows,
};
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::city::{footprint, harappan, skyline};
use timefly_core::settlement::layout::{
    FORM_HOUSE, FORM_MOUND, FORM_SPHERE, MATERIAL_MONUMENT, OrientedRect,
};
use timefly_core::settlement::{
    Building, Climate, DocumentedSite, Layout, Site, SiteCarry, SiteInputs, SiteOrigin, SiteScan,
    SiteTile, Style, WaterFit, add_landing, architecture::regional_layout, climate_at,
    first_farming, frontier_town, shipped_sites,
};
use timefly_core::terrain::{LodSettings, drawn_ground_m};

use crate::frontages::StreetFit;
use crate::kits::{KitTable, shipped_kits};
use crate::meshes::{carthage_court, courtyard_share, height_scale};
use crate::reach::BUILDING_BLOCK_RANGE_M;
use crate::reach::{BUILDING_FULL_RANGE_M, CITY_NEAR_RANGE_M};
pub use crate::reach::{
    CHUNK_KEEP_M, CHUNK_LOAD_M, STREET_BLOCK_DETAIL_M, STREET_KEEP_M, STREET_LOAD_M, TileDetail,
    wanted_detail,
};
use crate::reach::{SETTLEMENT_TILE_M, SITE_REACH_M};
use crate::street_signs::seat::BlockEdge;

/// How far (m) from a region's centre its mapped playgrounds are read.
pub const MAPPED_PLAYGROUND_REACH_M: f64 = 200_000.0;
/// The share of a mapped playground's halves that must be clear of mapped buildings: a mapped
/// play area may touch the buildings round it, but not stand on them.
pub const MAPPED_PLAYGROUND_CORE: f64 = 0.6;
/// Two ball fields whose plates are nearer (m) are the same one.
const DIAMONDS_APART_M: f64 = 12.0;

/// How near (m) a seated building's centre stands to where its layout laid it, for its
/// grounds to count it as seated ([`TileJob::seat_grounds`]).
pub const GROUND_SEATED_M: f64 = 1.0;
/// How far (m) past a tile's edge a mapped playground's park still keeps the tile's generated
/// houses off it: as far as the tile's sites reach (Les Halles' houses came from a city district
/// of the tile to the south, 150–190 m past its edge).
pub const MAPPED_PLAYGROUND_KEEP_OFF_M: f64 = SITE_REACH_M;

/// A building's base sits this far (m) below the lowest drawn ground under it.
pub const BUILDING_EMBED_M: f32 = 0.3;
/// At most this many tiles are being placed at once (natively).
pub const MAX_SETTLEMENT_TILES_IN_FLIGHT: usize = 4;
/// The web's settlement placement budget per frame (ms; plan constants).
pub const WEB_SETTLEMENT_BUDGET_MS: f64 = 1.0;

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

/// A raised building's platform reaches this far (m) beyond its footprint on every side.
pub const PLATFORM_MARGIN_M: f64 = 1.0;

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
    pub chimney: Option<crate::chimneys::Chimney>,
}

/// What the platform under a building is, which decides its surface and how far it reaches past
/// the walls.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlatformFace {
    /// A raised site's platform, of the building's own walls (mud brick).
    #[default]
    Walls,
    /// One faced in stone (the kit's baked brick): a Tairona terrace ([`terrace_levels`]) or a
    /// Diquís house mound faced with river cobbles.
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

/// How far (m) a foundation stands out from the walls over it.
const FOUNDATION_MARGIN_M: f64 = 0.1;

/// How far (m) the ground may climb a building's walls before it is stood on a foundation
/// ([`Standing`]): to about its ground floor's window sills.
pub const SILL_M: f32 = 0.75;
/// As [`SILL_M`], for a building whose floor stands in the open ([`Standing::Floored`]): less than
/// a boardwalk is over the ground.
const FLOOR_SILL_M: f32 = 0.15;

/// The steepest ground (rise over run, corner to corner) a generated house is built on, about
/// 35 degrees: on a cliff its foundation would stand several storeys tall. A surveyed building
/// is known to be there, so it stays.
const CLIFF_GRADE: f64 = 0.7;

/// Whether the ground under `f`, climbing from `lowest` to `highest`, is a cliff
/// ([`CLIFF_GRADE`]).
fn on_cliff(f: &timefly_core::settlement::OrientedRect, lowest: f32, highest: f32) -> bool {
    let across = 2.0 * f.half[0].hypot(f.half[1]);
    f64::from(highest - lowest) > CLIFF_GRADE * across
}

/// How a building stands on a slope. Seated at the lowest ground under it, as on the level, its
/// ground floor's windows, doors and balconies went into the hill on every other side: a block
/// by the Golden Gate Bridge had two of its storeys buried at its uphill corners (Tony,
/// 2026-12-27).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Standing {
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
    fn of(mesh: u16, band: Band) -> Standing {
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
    fn floor_m(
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
    /// A city street block's box ([`Layout::masses`]): block only, from [`CITY_NEAR_RANGE_M`]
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

/// A terrace's least height (m) above the highest ground under its house: the Tairona's
/// terrace walls rise from under a metre to several (Giraldo 2010).
pub const TERRACE_MIN_M: f32 = 0.6;

/// A Tairona house's seat on its terrace: (its base, the terrace's foot). The terrace is
/// level at least [`TERRACE_MIN_M`] over the highest ground under the house (`ground_at` a
/// point's drawn height), and walled down to [`BUILDING_EMBED_M`] below the lowest under the
/// terrace's edge, [`PLATFORM_MARGIN_M`] beyond the house.
pub fn terrace_levels(b: &Building, ground_at: impl Fn([f64; 2]) -> f32) -> (f32, Option<f32>) {
    let f = b.footprint;
    let high = std::iter::once(f.centre)
        .chain(f.corners())
        .map(&ground_at)
        .fold(f32::MIN, f32::max);
    let edge = timefly_core::settlement::OrientedRect {
        half: [f.half[0] + PLATFORM_MARGIN_M, f.half[1] + PLATFORM_MARGIN_M],
        ..f
    };
    let low = edge
        .corners()
        .into_iter()
        .chain(f.corners())
        .map(&ground_at)
        .fold(f32::MAX, f32::min);
    (high + TERRACE_MIN_M, Some(low - BUILDING_EMBED_M))
}

/// A Franciscan friary's seat: (its base, the foot of the platform under it, on a slope). It is
/// far wider than a house, so at the lowest ground under it a gentle slope would bury the
/// church's door. It is seated by the highest instead, as on level ground, and walled down to the
/// lowest.
fn friary_levels(b: &Building, ground_at: impl Fn([f64; 2]) -> f32) -> (f32, Option<f32>) {
    let (terrace, foot) = terrace_levels(b, ground_at);
    let base = terrace - TERRACE_MIN_M - BUILDING_EMBED_M;
    (base, foot.filter(|foot| base - foot > BUILDING_EMBED_M))
}

/// The least (m) a bay-and-gable house is drawn tall: two storeys under its gable. The survey
/// guesses most of Toronto's heights from their surroundings, gardens and all.
const BAY_LEAST_M: f32 = 9.;

fn is_friary(b: &Building) -> bool {
    use timefly_core::settlement::architecture::Design;
    matches!(
        Design::from_form(b.form),
        Some(Design::Friary | Design::Greyfriars)
    )
}

impl PlacedBuilding {
    fn style_mapped_house(&mut self, source: &SettlementSource, survey: &crate::survey::Survey) {
        let spec = &source.grid.spec;
        // The low wing of a tower is no house.
        if self.building.form == FORM_HOUSE
            && self.building.material != MATERIAL_MONUMENT
            && let Some((lot, design)) = survey.streets.brownstone(
                self.building.footprint,
                self.building.height_m,
                &spec.frame().basis(),
                spec.snapshot.date(),
            )
        {
            self.building.footprint = lot;
            self.building.form = design.form();
            self.mesh = crate::meshes::regional_index(design);
            if design.is_bay_and_gable() {
                self.building.material = timefly_core::settlement::layout::MATERIAL_BAKED_BRICK;
                self.building.height_m = self.building.height_m.max(BAY_LEAST_M);
            }
        }
    }

    /// The mean colour (linear) of its roof in its kit `family`.
    fn roof_mean(&self, family: &crate::kits::KitFamily) -> bevy_math::Vec3 {
        let flat = crate::meshes::rooftop_seat_frac(self.mesh).is_some();
        crate::finishes::roof_mean(family.material(self.building.material), self.seed, flat)
    }

    /// Its colliders: a box over its footprint from its base to its top, and its platform's.
    /// A hall whose roof overhangs its walls ([`crate::meshes::eaves`]) has two instead: its
    /// walls up to the eaves' underside and its roof over the whole footprint above that, so
    /// the fly reaches the walls under the eaves.
    /// A mesh with a courtyard ([`courtyard_share`]) has four, one per wing of rooms, so its
    /// courtyard stays open to the sky as drawn. That goes by the mesh, not the layout's form:
    /// a kit may draw the courtyard house's role as a hut, which is roofed over its middle.
    pub fn obstacles(&self) -> impl Iterator<Item = Obstacle> {
        let f = self.building.footprint;
        let h = self.building.height_m;
        let (s, c) = f.yaw.sin_cos();
        // A part `half` about `at` in the footprint's own axes, turned with it (as the drawn
        // mesh's `Quat::from_rotation_y`).
        let part = move |(at, half): ([f64; 2], [f64; 2]), height: f32| Obstacle::OrientedBox {
            centre_m: DVec3::new(
                f.centre[0] + c * at[0] + s * at[1],
                f64::from(self.ground_m + height / 2.),
                f.centre[1] - s * at[0] + c * at[1],
            ),
            half_m: Vec3::new(half[0] as f32, height / 2.0, half[1] as f32),
            yaw: f.yaw as f32,
        };
        let [hx, hz] = f.half;
        use timefly_core::settlement::architecture::Design;
        // The passage is open below the lintel. Match the two wings or
        // posts independently and keep a separate box for the roof.
        let passage = match Design::from_form(self.building.form) {
            Some(Design::Torii) => Some((0.62, 0.15, 0.29, 0.65)),
            Some(Design::Gatehouse) => Some((0.73, 0.27, 1., 0.54)),
            Some(Design::PalaceGate) => Some((0.73, 0.27, 1., 0.47)),
            Some(Design::Pylon) => Some((0.61, 0.39, 1., 0.52)),
            Some(Design::SplitGate) => Some((0.67, 0.33, 1., 1.)),
            Some(Design::BallCourt) => Some((0.76, 0.24, 1., 1.)),
            _ => None,
        };
        // The unbuilt part of the front garden stays flyable beside and
        // above the stoop. The garden is still reserved for plant placement.
        let stoop = Design::from_form(self.building.form).and_then(crate::meshes::stoop);
        let stilts = crate::meshes::MESHES[usize::from(self.mesh)] == "stilt_house";
        let aqueduct = self.mesh == crate::meshes::regional_index(Design::Aqueduct);
        // A hall whose roof overhangs its walls: the walls below its eaves, the roof above
        // ([`crate::meshes::eaves`]). Every other form fills its footprint up to its top.
        // A form open between its parts (a fence's rails, a raised granary, a colonnade, an
        // arena): a box per part ([`crate::meshes::open_solids`]) instead.
        let open = crate::meshes::open_solids(self.mesh);
        let eaves = crate::meshes::eaves(self.mesh).filter(|_| {
            !(stilts || aqueduct || stoop.is_some() || passage.is_some() || open.is_some())
                && courtyard_share(self.mesh).is_none()
                && ![Design::Stockyard, Design::Factory]
                    .into_iter()
                    .any(|d| self.mesh == crate::meshes::regional_index(d))
        });
        let parts = if open.is_some() {
            [None; 4]
        } else if stilts {
            use crate::meshes::{STILT_POST, STILT_POST_INSET};
            let side = f64::from(STILT_POST);
            let k = 1. - 2. * f64::from(STILT_POST_INSET) - side;
            [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)]
                .map(|(x, z)| Some(([x * k * hx, z * k * hz], [side * hx, side * hz])))
        } else if aqueduct {
            [-0.87, -0.29, 0.29, 0.87].map(|x| Some(([x * hx, 0.], [0.13 * hx, 0.29 * hz])))
        } else if let Some(stoop) = stoop {
            let end = f64::from(stoop.front);
            [
                Some(([0., (end - 0.5) * hz], [hx, (end + 0.5) * hz])),
                None,
                None,
                None,
            ]
        } else if let Some((offset, width, depth, _)) = passage {
            let side = |x| Some(([x, 0.], [hx * width, hz * depth]));
            [side(hx * offset), side(-hx * offset), None, None]
        } else if let Some(share) = courtyard_share(self.mesh) {
            // The rooms round the open square: two wings the full width along ±z, two between
            // them along ±x.
            let k = f64::from(share);
            let (mid, wing) = ((1.0 + k) / 2.0, (1.0 - k) / 2.0);
            [
                Some(([0.0, hz * mid], [hx, hz * wing])),
                Some(([0.0, -hz * mid], [hx, hz * wing])),
                Some(([hx * mid, 0.0], [hx * wing, hz * k])),
                Some(([-hx * mid, 0.0], [hx * wing, hz * k])),
            ]
        } else if let Some(e) = eaves {
            // The walls alone up to the eaves' underside: the fly reaches them under the eaves.
            let half = [
                hx * 2.0 * f64::from(e.walls_half[0]),
                hz * 2.0 * f64::from(e.walls_half[1]),
            ];
            [Some(([0.0, 0.0], half)), None, None, None]
        } else {
            [Some(([0.0, 0.0], f.half)), None, None, None]
        };
        let factory = self.building.form == Design::Factory.form();
        let roof = if stilts {
            h * crate::meshes::STILT_FLOOR
        } else if aqueduct {
            h * 0.78
        } else if factory {
            h * crate::meshes::FACTORY_ROOF
        } else if let Some(e) = eaves {
            h * e.underside
        } else {
            h
        };
        let building = parts
            .into_iter()
            .flatten()
            .map(move |rect| part(rect, roof));
        let ground = self.ground_m;
        let solids = open
            .into_iter()
            .flatten()
            .map(move |s| solid_box(s, &f, ground, h));
        let stack = factory.then(|| part(([0.68 * hx, -0.70 * hz], [0.12 * hx, 0.12 * hz]), h));
        let platform = self.platform_base_m.map(|base| {
            let half_h = (self.ground_m - base) / 2.0;
            Obstacle::OrientedBox {
                centre_m: DVec3::new(f.centre[0], f64::from(base + half_h), f.centre[1]),
                half_m: Vec3::new(
                    (f.half[0] + self.platform.margin_m()) as f32,
                    half_h,
                    (f.half[1] + self.platform.margin_m()) as f32,
                ),
                yaw: f.yaw as f32,
            }
        });
        // The raised room or aqueduct channel, above the open bays.
        let overhead = if stilts {
            Some((crate::meshes::STILT_FLOOR, 1.))
        } else if aqueduct {
            Some((0.77, 0.36))
        } else {
            passage.filter(|p| p.3 < 1.).map(|p| (p.3, 1.))
        };
        // The roof over the whole footprint, from the eaves' underside up.
        let canopy = eaves.map(|e| {
            let half = h * (1. - e.underside) / 2.;
            Obstacle::OrientedBox {
                centre_m: DVec3::new(
                    f.centre[0],
                    f64::from(self.ground_m + h - half),
                    f.centre[1],
                ),
                half_m: Vec3::new(hx as f32, half, hz as f32),
                yaw: f.yaw as f32,
            }
        });
        let lintel = overhead.map(|(bottom, depth)| {
            let half = h * (1. - bottom) / 2.;
            Obstacle::OrientedBox {
                centre_m: DVec3::new(
                    f.centre[0],
                    f64::from(self.ground_m + h - half),
                    f.centre[1],
                ),
                half_m: Vec3::new(hx as f32, half, hz as f32 * depth),
                yaw: f.yaw as f32,
            }
        });
        let stoop = stoop.map(|stoop| {
            let end = f64::from(stoop.front);
            part(
                (
                    [-2. * hx / 3., (end + 0.5) * hz],
                    [0.28 * hx, (0.5 - end) * hz],
                ),
                h * (stoop.rise + if stoop.railed { 0.08 } else { 0. }),
            )
        });
        // Carry the inclined soffit into the solid channel at y=0.77.
        // Even the lowest corner reaches it, and the highest stays below the roof.
        let shoulders = aqueduct
            .then(|| crate::meshes::building_transform(&self.building, self.ground_m))
            .into_iter()
            .flat_map(move |world| {
                crate::meshes::arch_soffits().flat_map(move |face| {
                    let depth = 0.27 * h;
                    let p = face.map(|v| world.transform_point(v) + Vec3::Y * depth);
                    [[0, 1, 2], [0, 2, 3]].map(|indices| Obstacle::Slab {
                        top: indices.map(|i| p[i]),
                        bottom: timefly_core::flight::obstacles::SlabBottom::Depth(depth),
                    })
                })
            });
        building
            .chain(solids)
            .chain(shoulders)
            .chain(stoop)
            .chain(stack)
            .chain(lintel)
            .chain(canopy)
            .chain(platform)
            .chain(self.chimney_obstacle())
    }
}

/// The collider of an open form's solid `s` ([`crate::meshes::open_solids`]) on footprint `f`,
/// standing on `ground_m` and `height_m` tall. The mesh is scaled to the footprint and then
/// turned with it, so a solid turned within the form is a parallelogram on an oblong
/// footprint: the box holds it, along the solid's scaled long axis.
fn solid_box(
    s: &crate::meshes::Solid,
    f: &timefly_core::settlement::OrientedRect,
    ground_m: f32,
    height_m: f32,
) -> Obstacle {
    let scale = DVec2::new(2. * f.half[0], 2. * f.half[1]);
    let (st, ct) = f64::from(s.turn).sin_cos();
    // The solid's own axes in the footprint's frame, scaled with it, out to its faces.
    let a = DVec2::new(ct, -st) * scale * f64::from(s.half[0]);
    let b = DVec2::new(st, ct) * scale * f64::from(s.half[1]);
    let along = a.normalize();
    let across = along.perp();
    let half = [
        a.length() + b.dot(along).abs(),
        b.dot(across).abs() + a.dot(across).abs(),
    ];
    let at = DVec2::from(s.centre.map(f64::from)) * scale;
    let (sy, cy) = f.yaw.sin_cos();
    let [bottom, top] = s.y.map(|y| ground_m + height_m * y);
    Obstacle::OrientedBox {
        centre_m: DVec3::new(
            f.centre[0] + cy * at.x + sy * at.y,
            f64::from((bottom + top) / 2.),
            f.centre[1] - sy * at.x + cy * at.y,
        ),
        half_m: Vec3::new(half[0] as f32, (top - bottom) / 2., half[1] as f32),
        // The local x axis (cos, −sin) along `a`.
        yaw: (f.yaw + (-along.y).atan2(along.x)) as f32,
    }
}

/// A placed tile: its sites and layouts (for the plants' reservation) and its buildings.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct TileLayout {
    pub survey: crate::survey::Survey,
    pub sites: Vec<(Site, Layout)>,
    pub buildings: Vec<PlacedBuilding>,
    /// Its sites' and its mapped playgrounds that stand (region-local, [`crate::playgrounds`]).
    pub playgrounds: Vec<crate::playgrounds::PlacedPlayground>,
    /// Its mapped playgrounds' parks, which belong to no site, for the paint
    /// ([`SettlementField::with_playgrounds`]).
    pub mapped_playgrounds: Vec<Playground>,
    /// Its mapped car parks, pitches and schoolyards, for the paint
    /// ([`SettlementField::with_grounds`]).
    pub mapped_grounds: Vec<Ground>,
    /// The nets, hoops, walls and fences of its mapped courts ([`crate::courts`]).
    pub courts: Vec<crate::courts::PlacedCourts>,
    /// Its ball fields, mapped and of its schools ([`crate::baseball`]).
    pub diamonds: Vec<crate::baseball::Diamond>,
    /// The advertisements round Times Square ([`crate::billboards`]).
    pub billboards: Vec<crate::billboards::Billboard>,
    /// Scattered onshore oilfield pads inside this tile ([`crate::oilfields`]).
    pub oil_pads: Vec<crate::oilfields::PlacedOilPad>,
}

impl TileLayout {
    pub fn pier_decks(&self) -> &timefly_core::settlement::city::survey::SurveyGround {
        &self.survey.decks
    }
    pub fn industrial_ports(&self) -> &[(u64, timefly_core::maritime::harbours::Shore)] {
        &self.survey.ports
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
    pub escalators: Arc<[timefly_core::transport::aerial::Footprint]>,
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
    mapped_skyline: Arc<RwLock<SkylineFootprints>>,
    pub first_farming: Option<timefly_core::deep_time::YearsBp>,
    pub landuse: LandUseSteps,
    /// The region's mapped playgrounds ([`timefly_core::settlement::city::mapped_playgrounds`]), read
    /// when a tile first streams present-day buildings. Shared by the source's clones, one a
    /// tile job, so the region projects them once.
    mapped_playgrounds: Arc<std::sync::OnceLock<Vec<Playground>>>,
    /// The region's mapped grounds and courts ([`timefly_core::settlement::city::mapped_grounds`],
    /// [`timefly_core::settlement::city::courts`]), read
    /// with its mapped playgrounds.
    mapped_grounds: Arc<std::sync::OnceLock<Vec<Ground>>>,
    /// Active onshore oilfields projected into this region.
    oilfields: Arc<std::sync::OnceLock<Vec<timefly_core::settlement::oilfields::RegionOilField>>>,
    /// The stone quays of the region's walled canals (Venice's side canals).
    pub canal_quays: Arc<[timefly_core::landmarks::canals::Quay]>,
}

impl SettlementSource {
    /// The source for `grid`: the shipped kits and sites, the first farming entry over its
    /// centre, and `landuse`.
    pub fn of(
        grid: Arc<RegionGrid>,
        settings: LodSettings,
        landuse: LandUseSteps,
        walls: Option<&timefly_core::landmarks::lines::Sections>,
    ) -> SettlementSource {
        let centre = render_to_geo(grid.spec.center);
        // The region's city walls keep houses off their courses as the Great Wall does.
        let city_walls = timefly_core::settlement::city::walls::region_walls(&grid);
        let loaded_walls = walls
            .is_some_and(|w| !timefly_core::landmarks::lines::for_region(w, &grid.spec).is_empty());
        let walls: Vec<&timefly_core::landmarks::lines::Sections> =
            walls.into_iter().chain([&*city_walls]).collect();
        // Painted canals (Amsterdam's) and every other canal keep houses and plants off
        // their water and banks.
        let supports = timefly_core::transport::supports(
            &grid.spec,
            timefly_core::settlement::city::in_building_window,
        )
        .map(|f| timefly_core::landmarks::Area {
            centre: f.centre,
            axis: f.axis,
            half: f.half,
        });
        // So do the subway's stairs, which open in the sidewalk, and those up to its elevated
        // stations.
        let reach_m = timefly_core::region::REGION_SIZE_M * std::f64::consts::FRAC_1_SQRT_2;
        let (basis, year) = (grid.spec.frame().basis(), grid.spec.snapshot.year());
        let down = timefly_core::transport::subway::openings(&basis, year, DVec2::ZERO, reach_m);
        let up = timefly_core::transport::elevated::stairs_near(&basis, year, DVec2::ZERO, reach_m);
        let area =
            |[centre, axis, half]: [DVec2; 3]| timefly_core::landmarks::Area { centre, axis, half };
        let forecourts: Vec<_> = down.iter().map(|o| area(o.forecourt())).collect();
        let stairs = down.iter().map(|o| o.ground()).chain(up).map(area);
        // And the ferry houses, at the head of their slips.
        let houses = timefly_core::maritime::ferries::house_grounds(&grid.spec)
            .into_iter()
            .map(area);
        let works = timefly_core::works::Works::for_region_with(&grid.spec, &walls)
            .with_canals(
                timefly_core::landmarks::canals::shipped_courses(),
                &grid.spec,
            )
            .with_supports(supports)
            .with_stairs(stairs.chain(houses))
            .with_forecourts(forecourts);
        let terrace_slopes = works
            .landmarks()
            .filter(|p| matches!(p.stage.params, Params::TerracedWater(_)))
            .map(|p| (p.centre, p.half.length() + 150.))
            .collect();
        let canal_quays = {
            use timefly_core::landmarks::canals;
            canals::quays(&canals::for_region(canals::shipped_courses(), &grid.spec)).into()
        };
        SettlementSource {
            paved: crate::roads::sights::paved(&works).into(),
            works: Arc::new(works),
            loaded_walls,
            terrace_slopes,
            escalators: crate::roads::escalators::standing(&grid, &settings).into(),
            rails: None,
            landuse,
            first_farming: first_farming(Chronology::shipped(), Regions::shipped(), centre),
            city_footprints: footprint::region_footprints(&grid),
            paving: Arc::new(timefly_core::settlement::city::paving::Paving::near(
                timefly_core::settlement::recorded::shipped_cities(),
                centre,
                reach_m,
                grid.spec.snapshot.date(),
            )),
            mapped_skyline: Default::default(),
            grid,
            settings,
            kits: shipped_kits(),
            documented: shipped_sites(),
            mapped_playgrounds: Default::default(),
            mapped_grounds: Default::default(),
            oilfields: Default::default(),
            canal_quays,
        }
    }

    /// The region's mapped playgrounds (region-local).
    fn mapped_playgrounds(&self) -> &[Playground] {
        self.mapped_playgrounds.get_or_init(|| {
            timefly_core::settlement::city::mapped_playgrounds::region_playgrounds(
                timefly_core::settlement::city::mapped_playgrounds::shipped(),
                &self.grid.spec.frame().basis(),
                MAPPED_PLAYGROUND_REACH_M,
            )
        })
    }

    /// The region's mapped grounds, then its mapped courts (region-local). No cemetery's lawn in a
    /// wild precinct: the Valley of the Queens is mapped as one, and lay green round Nefertari's
    /// tomb where the real valley is bare rock and dust.
    fn mapped_grounds(&self) -> &[Ground] {
        self.mapped_grounds.get_or_init(|| {
            use timefly_core::settlement::city::{courts, mapped_grounds};
            let basis = self.grid.spec.frame().basis();
            let mut grounds = mapped_grounds::region_grounds(
                mapped_grounds::shipped(),
                &basis,
                MAPPED_PLAYGROUND_REACH_M,
            );
            grounds.retain(|g| {
                g.surface != timefly_core::settlement::city::Surface::Graves
                    || !self.works.in_wild_precinct(g.rect.centre.into())
            });
            grounds.extend(courts::region_courts(
                courts::shipped(),
                &basis,
                MAPPED_PLAYGROUND_REACH_M,
            ));
            grounds
        })
    }

    /// Active onshore oilfields intersecting this region.
    pub fn oilfields(&self) -> &[timefly_core::settlement::oilfields::RegionOilField] {
        self.oilfields
            .get_or_init(|| timefly_core::settlement::oilfields::region_oilfields(&self.grid.spec))
    }
}

/// Shared by all tile jobs in this dated region. Only active source districts near a
/// generated layout are projected; candidates later query the 64 m triangle index.
#[derive(Default)]
struct SkylineFootprints {
    districts: HashSet<skyline::District>,
    roofs: SurveyGround<f32>,
}

impl SkylineFootprints {
    fn add(&mut self, district: skyline::District, buildings: &[Building]) {
        if self.districts.insert(district) {
            for building in buildings {
                let [a, b, c, d] = building.footprint.corners().map(DVec2::from);
                self.roofs.insert_with([a, b, c], building.height_m);
                self.roofs.insert_with([a, c, d], building.height_m);
            }
        }
    }
}

impl SettlementSource {
    fn mapped_neighbours(&self, key: SettlementTileKey) -> Vec<Site> {
        let tile = key.rect();
        // A generated lot and a source roof each can extend SITE_REACH_M from their
        // own site. A district beyond the owner tile can therefore still meet this lot.
        let reach = 2. * SITE_REACH_M;
        let search = SiteTile {
            min_m: tile.min_m.map(|v| v - reach),
            size_m: tile.size_m + 2. * reach,
        };
        let nearby = skyline::sites_in(
            &self.kits.kits,
            &self.grid.spec.frame().basis(),
            search,
            self.grid.spec.snapshot,
        );
        let guard = self.mapped_skyline.read().unwrap();
        nearby.into_iter()
            .filter(|s| matches!(s.origin, SiteOrigin::Skyline(d) if skyline::has_mapped_footprints(d) && !guard.districts.contains(&d)))
            .collect()
    }

    fn index_mapped_district(&self, site: &Site) {
        let SiteOrigin::Skyline(district) = site.origin else {
            return;
        };
        if self
            .mapped_skyline
            .read()
            .unwrap()
            .districts
            .contains(&district)
        {
            return;
        }
        let basis = self.grid.spec.frame().basis();
        let Some(carry) = SiteCarry::new(&basis, site) else {
            return;
        };
        // Use the renderer's actual rectangle and rigid transform, including its angle
        // correction for skewed street grids. This also preserves gaps between source wings.
        let buildings = skyline::layout(district, site.centre)
            .buildings
            .iter()
            .filter_map(|b| carry.building(&basis, b))
            .collect::<Vec<_>>();
        self.mapped_skyline
            .write()
            .unwrap()
            .add(district, &buildings);
    }
}

/// A city street block's seed (its tag's low 24 bits; `settlement.wesl`'s `city_roofs`): its
/// houses' depth and frontage in quarter metres (bits 0 to 7 and 8 to 15), whether they fill the block
/// (bit 16), whether their walls have storeys of glazed windows (bit 17), and six bits of `seed`
/// for its colour's jitter.
pub fn city_block_seed(seed: u32, house_m: [f64; 2], packed: bool, glazed: bool) -> u32 {
    let quarter = |m: f64| (m * 4.0).round().clamp(0.0, 255.0) as u32;
    quarter(house_m[1])
        | quarter(house_m[0]) << 8
        | u32::from(packed) << 16
        | u32::from(glazed) << 17
        | (seed & 0x3F) << 18
}

/// Whether the houses of the street block with `seed` ([`city_block_seed`]) fill it.
pub fn city_block_packed(seed: u32) -> bool {
    seed >> 16 & 1 == 1
}

/// A hash of a building's place, its seed (the texture's offset and weathering).
fn building_seed(b: &Building) -> u32 {
    let q = |v: f64| (v * 10.0).round() as i64 as u64;
    let mut h = q(b.footprint.centre[0]).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ q(b.footprint.centre[1]).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (h >> 32) as u32
}

/// The seed of the `i`th building `b` of a site, where it is not its own: a piece of a mapped
/// building looks like the building's tallest piece, and the saloons of a town take turns at
/// their names.
fn look_of(
    (site, laid): (&Site, &Layout),
    i: usize,
    b: &Building,
    carried: impl Fn(&Building) -> Option<Building>,
) -> Option<u32> {
    use timefly_core::settlement::architecture::Design;
    let saloon = |b: &Building| b.form == Design::Saloon.form();
    if site.style == Style::Frontier && saloon(b) {
        let before = laid.buildings.iter().take(i).filter(|b| saloon(b)).count();
        let own = building_seed(&carried(b)?);
        return Some(frontier_town::saloon_look(site, before as u32, own));
    }
    let mut tallest = *b;
    tallest.footprint.centre = *laid.wholes.get(i)?;
    Some(building_seed(&carried(&tallest)?))
}

/// Places tile `key` (module docs): pure, so a tile is the same whenever and wherever it is
/// placed. [`TileJob`]'s steps, run to the end.
pub fn place_settlement_tile(source: &SettlementSource, key: SettlementTileKey) -> TileLayout {
    let mut job = TileJob::new(source, key);
    while !job.step(source) {}
    job.finish()
}

/// Buildings tested against the water, or seated on the ground, in one [`TileJob::step`]: a few
/// hundredths of a millisecond each.
pub const BUILDINGS_PER_STEP: usize = 24;
/// The narrowest (m) of a generated town's paths that is a street.
const TOWN_STREET_LEAST_M: f64 = 3.0;

/// The time-boxed placement stops before a step while the longest step of late would overrun
/// the budget; that estimate keeps this share of itself from one frame to the next, so one long
/// step makes the next frames careful and then fades.
pub const STEP_ESTIMATE_DECAY: f64 = 0.95;
/// A further step runs only while the time spent plus this many times the longest step of late
/// fits the budget: a step may run somewhat longer than any before it.
pub const STEP_HEADROOM: f64 = 1.5;

impl SettlementSource {
    /// The sites whose centres fall in the region-local `tile` ([`SiteScan`]).
    pub fn sites_in(&self, tile: SiteTile) -> Vec<Site> {
        with_inputs(self, |inputs| {
            timefly_core::settlement::sites_in(inputs, tile)
        })
    }
}

/// [`SiteInputs`] over `source`, for `f`.
fn with_inputs<R>(source: &SettlementSource, f: impl FnOnce(&SiteInputs) -> R) -> R {
    let age = source.grid.spec.snapshot;
    let landuse = |g| sample(&source.landuse, Arrival::shipped(), g, age);
    f(&SiteInputs {
        grid: &source.grid,
        hydro: None,
        landuse: &landuse,
        kits: &source.kits.kits,
        documented: source.documented,
        first_farming: source.first_farming,
    })
}

/// A tile being placed a step at a time (M5 Task 18): the web places the nearest tile on the
/// main thread for as long as [`WEB_SETTLEMENT_BUDGET_MS`] lasts, and a dense tile of today
/// (thousands of buildings) takes tens of milliseconds, so it is placed over several frames.
/// Each [`TileJob::step`] is one lattice cell ([`SiteScan`]), one site's layout, up to
/// [`BUILDINGS_PER_STEP`] buildings tested against the water or seated on the ground, one path,
/// or one site's field.
#[derive(Clone)]
pub struct TileJob {
    pub inputs: crate::survey::Inputs,
    survey: crate::survey::Survey,
    // Accepted ground-level parts that supersede a lower skyline proxy.
    // This index lives only while fitting the tile's existing districts.
    replacements: SurveyGround,
    key: SettlementTileKey,
    stage: Stage,
    /// The sites found, last first (popped in the scan's order).
    found: Vec<Site>,
    /// The sites fitted to the water, with their layouts.
    sites: Vec<(Site, Layout)>,
    /// Where each seated site's buildings begin among `buildings`.
    starts: Vec<usize>,
    buildings: Vec<PlacedBuilding>,
    playgrounds: Vec<crate::playgrounds::PlacedPlayground>,
    mapped_playgrounds: Vec<Playground>,
    mapped_grounds: Vec<Ground>,
    courts: Vec<crate::courts::PlacedCourts>,
    diamonds: Vec<crate::baseball::Diamond>,
    billboards: Vec<crate::billboards::Billboard>,
    oil_pads: Vec<crate::oilfields::PlacedOilPad>,
    oilfields_laid: bool,
    wind_laid: bool,
    paddocks_laid: bool,
    moorings: crate::marina::Moorings,
    modern_coverage: Option<Vec<[DVec2; 2]>>,
    placed_modern_ground: SurveyGround,
    /// The ground a historical plan's lots and rows stand on ([`RowFit`]).
    plan_ground: SurveyGround,
    /// How densely the present-day survey builds the ground round the tile.
    surveyed_roofs: crate::surveyed_city::SurveyedRoofs,
    /// World-space roof tops of accepted modern buildings, used to verify elevated `base > 0`
    /// parts actually have a supporting structure beneath them.
    placed_modern_tops: SurveyGround<f32>,
    /// Elevated `base > 0` modern parts deferred until all ground-level buildings are seated.
    pending_modern_elevated: Vec<PendingElevated>,
}

#[derive(Clone)]
struct PendingElevated {
    building: Building,
    base: f32,
    prior: Option<f32>,
    pad: Option<Building>,
    tank: Option<Building>,
}

#[derive(Clone)]
enum Stage {
    Scan(Box<SiteScan>),
    /// Prepare one neighboring source district per step before seating any generated roofs.
    MappedNeighbours(Vec<Site>),
    /// Laying out the next found site.
    Layout,
    Frontages(Box<StreetFit>),
    Infill(Box<crate::suburbs::Infill>),
    Fit(Site, Box<WaterFit>),
    /// Trading the last fitted site's lots that real houses or streets share for rows of houses.
    Rows(Box<RowFit>),
    /// Seating site `next` (its field next).
    Field {
        next: usize,
    },
    Seat(Seating),
    /// Laying shopfronts on the walls left in the list, once every site is seated.
    Shops(ShopFit),
    Done,
}

/// The walls of a tile's buildings that shops may stand on, the tops of its utility poles, the
/// ground under its troughs, the doors of its tall buildings under their awnings, the sides of its
/// blocks, and the `bare` ones among those, which have no pavement.
#[derive(Clone)]
struct ShopFit {
    walls: Vec<crate::street_detail::ShopWall>,
    poles: Vec<Vec3>,
    troughs: SurveyGround,
    doors: Vec<crate::street_signs::canopies::Canopy>,
    gen_edges: Vec<BlockEdge>,
    bare: Vec<BlockEdge>,
}

/// A historical plan's lots being fitted round the real houses and streets that lie on them
/// ([`timefly_core::settlement::city::street_rows`]): the lots left to try and those kept,
/// carried into the region's frame by `carry`.
#[derive(Clone)]
struct RowFit {
    carry: SiteCarry,
    lots: Vec<Building>,
    next: usize,
    kept: Vec<Building>,
    /// The ground of those kept and of the sites' before, in the region's frame: a lot that moved
    /// may stand on another's.
    taken: SurveyGround,
}

impl RowFit {
    /// Keeps `b`, standing at `room` in the region's frame.
    fn stand(
        &mut self,
        basis: &timefly_core::region::frame::FrameBasis,
        b: Building,
        room: &timefly_core::settlement::OrientedRect,
    ) {
        let Some(footprint) = self.carry.local_footprint(basis, room) else {
            return;
        };
        self.kept.push(Building { footprint, ..b });
        let [a, b, c, d] = room.corners().map(DVec2::from);
        self.taken.insert([a, b, c]);
        self.taken.insert([a, c, d]);
    }
}

/// Lots a [`RowFit`] tries per step: each blocked one asks after some sixty houses.
const LOTS_PER_STEP: usize = 4;
/// A lot's end faces an avenue where no other lot stands this far (m) past it.
const AVENUE_PROBE_M: f64 = 3.0;

/// Site `index`'s buildings being seated, carried into the region's frame by `carry`.
#[derive(Clone)]
struct Seating {
    index: usize,
    carry: SiteCarry,
    climate: Climate,
    /// Its first building in the tile's list, and its next to seat.
    first: usize,
    next: usize,
    /// Its next driveway or patio ([`Layout::hard_standing`], in its houses' order).
    next_pad: usize,
    /// Its street blocks' boxes ([`Layout::masses`]) that a town wall or water runs through.
    walled: Vec<usize>,
    /// Region-local `[x, ground_m, z]` of each seated mass in [`Layout::masses`], indexed by
    /// mass index (`None` if walled or rejected by `seat_one`).
    seated_masses: Vec<Option<[f64; 3]>>,
}

/// The street style of the city that the site of `seat` is in.
fn street_style_at(
    source: &SettlementSource,
    basis: &timefly_core::region::frame::FrameBasis,
    seat: &Seating,
) -> timefly_core::settlement::city::street_detail::Style {
    seat.carry
        .point(basis, [0.0, 0.0])
        .and_then(|(x, z)| {
            timefly_core::settlement::city::footprint::covering(
                &source.city_footprints,
                basis.local_to_dir(x, z),
                0.,
            )
        })
        .map_or_else(Default::default, |c| c.street_style)
}

/// Common seating for site layouts and streamed, region-local metro wings.
struct Placement {
    kit: timefly_core::settlement::KitId,
    climate: Climate,
    style: Style,
    platform_top_m: Option<f32>,
    urban: bool,
    /// A district generated for a recorded city.
    city: bool,
    carthage: bool,
    /// How its street blocks' houses stand ([`timefly_core::settlement::city::fabric`]).
    grain: timefly_core::settlement::city::fabric::Grain,
}

impl Placement {
    /// The seating of `site`'s layout in `climate`.
    fn of_site(site: &Site, climate: Climate) -> Placement {
        Placement {
            grain: timefly_core::settlement::city::site_grain(site),
            kit: site.kit,
            climate,
            style: site.style,
            platform_top_m: site.platform_top_m,
            carthage: matches!(site.origin, SiteOrigin::Fabric(d) if d.carthage),
            city: matches!(site.origin, SiteOrigin::Fabric(_)),
            urban: site.tier >= timefly_core::settlement::Tier::MarketTown,
        }
    }

    fn seat(
        &self,
        source: &SettlementSource,
        survey: &crate::survey::Survey,
        skyline: &SurveyGround<f32>,
        b: Building,
        band: Band,
    ) -> Option<PlacedBuilding> {
        let (b, band) = if band == Band::Mapped {
            (b, band)
        } else {
            survey.factory_zones.fit(b, band, self.urban)?
        };
        if blocked(source, survey, skyline, &b, band) {
            return None;
        }
        let ground_at = |[x, z]: [f64; 2]| {
            let ground = drawn_ground_m(&source.grid, &source.settings, x, z, 0);
            if band == Band::Mapped {
                survey
                    .shore
                    .height_near(x, z, 0.)
                    .map_or(ground, |h| ground.max(h))
            } else {
                ground
            }
        };
        let corners = b.footprint.corners().map(ground_at);
        let (ground, highest) = std::iter::once(ground_at(b.footprint.centre))
            .chain(corners)
            .fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(h), hi.max(h)));
        // A measured wing straddling the join needs its roof above both
        // surfaces. Only extend the wall down to the dry side of the join.
        let grade = if band == Band::Mapped {
            survey
                .shore
                .roof_height(&b.footprint)
                .map_or(highest, |h| highest.max(h))
        } else {
            ground
        };
        let base = ground - BUILDING_EMBED_M;
        let terrace = self.style == Style::Terraces;
        let mesh = self.mesh(source, &b, band);
        // A raised site's buildings stand on platforms up to its flood margin, where
        // the ground under them lies below it; a Tairona house on its own terrace,
        // level with the highest ground under it, walled down to the lowest under
        // the terrace's edge. A friary on a slope has a platform in its own finish. A stone
        // sphere rests on the ground itself. Any other on a slope has a foundation, so that
        // the hill buries no windows or door of its ground floor.
        let floor = || Standing::of(mesh, band).floor_m(&b.footprint, ground, corners, ground_at);
        let mut platform = if matches!(self.style, Style::Terraces | Style::Spheres) {
            PlatformFace::Stone
        } else {
            PlatformFace::Walls
        };
        let (ground_m, platform_base_m) = match self.platform_top_m {
            _ if b.form == FORM_SPHERE => (base, None),
            Some(top) if top > ground => (top, Some(base)),
            _ if terrace => terrace_levels(&b, ground_at),
            _ if is_friary(&b) => friary_levels(&b, ground_at),
            _ => match floor() {
                Some(_) if band != Band::Mapped && on_cliff(&b.footprint, ground, highest) => {
                    return None;
                }
                Some(floor) => {
                    platform = PlatformFace::Foundation;
                    (floor - BUILDING_EMBED_M, Some(base))
                }
                None => (base, None),
            },
        };
        // Drawn (and collided) at its mesh's height: a house on stilts stands taller
        // than the layout's house.
        let b = Building {
            height_m: drawn_height_m(
                &b,
                band,
                mesh,
                grade - (ground_m + BUILDING_EMBED_M),
                highest - ground_m,
            ),
            ..b
        };
        Some(PlacedBuilding {
            building: b,
            ground_m,
            seed: self.seed(source, &b, band),
            kit: self.kit,
            mesh,
            platform_base_m,
            platform,
            temperate: self.climate == Climate::Temperate,
            band,
            block_offset: [0.0; 3],
            chimney: None,
        })
    }

    /// The mesh `b` draws with. Each measured wing is already solid: a kit's porch or
    /// courtyard house would cut a second courtyard or add a porch outside that footprint.
    fn mesh(&self, source: &SettlementSource, b: &Building, band: Band) -> u16 {
        if matches!(band, Band::Mapped | Band::StreetRow) && b.form == FORM_HOUSE {
            if self.style == Style::Lagoon {
                crate::meshes::HIPPED_MESH
            } else {
                crate::meshes::LOW_RISE_MESH
            }
        } else if self.carthage
            && band != Band::CityBlock
            && b.form == timefly_core::settlement::layout::FORM_COURTYARD_HOUSE
        {
            carthage_court(
                b.material == timefly_core::settlement::layout::MATERIAL_MUD_BRICK,
                b.footprint.half[0] < 8.0,
            )
        } else {
            let mesh = source.kits.family(self.kit).mesh(b.form, self.climate);
            crate::meshes::at_height(mesh, b.height_m)
        }
    }

    /// `b`'s seed: a street block's box carries its houses' grain in its seed.
    fn seed(&self, source: &SettlementSource, b: &Building, band: Band) -> u32 {
        match band {
            Band::CityBlock => {
                let packed =
                    self.grain.fill == timefly_core::settlement::city::fabric::Fill::Packed;
                let walls = source.kits.family(self.kit).material(b.material);
                let glazed = timefly_core::settlement::europe::town_house(b.form)
                    || walls.facade != crate::kits::Facade::Plain;
                city_block_seed(building_seed(b), self.grain.house_m, packed, glazed)
            }
            _ => building_seed(b),
        }
    }
}

/// The ground under a generated city's streets, whose carriageway is the terrain's paint
/// ([`crate::street_detail::Ground`]).
pub(crate) struct PaintedGround<'a>(pub(crate) &'a SettlementSource);

impl crate::street_detail::Ground for PaintedGround<'_> {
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

impl SettlementSource {
    /// Whether a canal's water lies within `reach_m` of `p`.
    pub(crate) fn canal_within(&self, p: DVec2, reach_m: f64) -> bool {
        self.works.canal_near(p, reach_m)
    }

    /// Whether an outdoor escalator stands at `p`, or so near that a pole would be in its way.
    pub(crate) fn escalator_at(&self, p: DVec2) -> bool {
        crate::roads::escalators::under(p, &self.escalators)
    }
}

/// The height `b` draws (and collides) at with `mesh`: a surveyed height is measured from
/// grade (`above_ground_m` over the ground), so its foundation extends down without lowering
/// the roof that supports a raised part; a round house's floor is embedded downhill, so its
/// walls allow for the `uphill_m` ground and a doorway still fits below the eaves.
fn drawn_height_m(b: &Building, band: Band, mesh: u16, above_ground_m: f32, uphill_m: f32) -> f32 {
    if band == Band::Mapped {
        let least_m = if mesh == crate::meshes::HIPPED_MESH {
            crate::meshes::HIPPED_LEAST_M
        } else {
            0.0
        };
        b.height_m.max(least_m) + BUILDING_EMBED_M + above_ground_m
    } else if crate::meshes::MESHES[usize::from(mesh)] == "round_house" {
        crate::meshes::round_house_height(b.height_m, uphill_m)
    } else if matches!(b.form, FORM_MOUND | FORM_SPHERE) {
        b.height_m * height_scale(mesh)
    } else {
        b.height_m * height_scale(mesh) + (uphill_m - BUILDING_EMBED_M).max(0.0)
    }
}

/// Finds the region-local `[x, ground_m, z]` of the closest seated `CityBlock` containing
/// `centre` (or within 12 m of its edge, to match `StreetFronts` rowhouses lined along a curb
/// just outside a `StreetFit`-shrunk block).
fn enclosing_seated_mass(
    masses: &[Building],
    seated: &[Option<[f64; 3]>],
    centre: [f64; 2],
) -> Option<[f64; 3]> {
    let mut best: Option<(f64, [f64; 3])> = None;
    for (j, mass) in masses.iter().enumerate() {
        let Some(pos) = seated[j] else {
            continue;
        };
        let block = &mass.footprint;
        let [u, v] = block.to_local(centre[0], centre[1]);
        let du = (u.abs() - block.half[0]).max(0.0);
        let dv = (v.abs() - block.half[1]).max(0.0);
        let dist = du.hypot(dv);
        if dist == 0.0 {
            return Some(pos);
        }
        if dist <= 12.0 && best.is_none_or(|(d, _)| dist < d) {
            best = Some((dist, pos));
        }
    }
    best.map(|(_, pos)| pos)
}

/// Whether `b` is one of today's churches or a part of one.
fn is_church(b: &Building) -> bool {
    use timefly_core::settlement::architecture::Design;
    Design::from_form(b.form).is_some_and(Design::is_church)
}

/// The roof of a skyline plan's block where the surveyed building `f` stands, if there is one.
/// None where the plan's block stays: only an explicit `part` can improve on it, or a church, which
/// the plan has no shape for.
fn prior_roof(
    roofs: &SurveyGround<f32>,
    f: &OrientedRect,
    part: bool,
    church: bool,
    base: f32,
) -> Option<Option<f32>> {
    if church && base > 0. {
        Some(None)
    } else if part || church {
        Some(roofs.roof_height(f))
    } else {
        (!roofs.overlaps(f)).then_some(None)
    }
}

/// The ground that a surveyed part or church `f` clears of a skyline plan's blocks: none if it is
/// slight. The plan's survey is another one, so the houses against a church lie a little over it.
fn displaced_ground(f: &OrientedRect, church: bool) -> Option<OrientedRect> {
    let substantial = 2.0 * f.half[0].min(f.half[1]) >= 4.0 && 4.0 * f.half[0] * f.half[1] >= 25.0;
    let slack = if church { 1. } else { 0. };
    substantial.then(|| OrientedRect {
        half: f.half.map(|h| h - slack),
        ..*f
    })
}

/// Whether a building footprint spanning `base_m..top_m` above ground intersects an elevated
/// road or viaduct deck recorded in `survey.viaduct_levels` (positive lift values only).
fn hits_viaduct(
    survey: &crate::survey::Survey,
    f: &timefly_core::settlement::OrientedRect,
    base_m: f32,
    top_m: f32,
) -> bool {
    if survey.viaduct_levels.is_empty() {
        return false;
    }
    std::iter::once(f.centre)
        .chain(f.corners())
        .filter_map(|[x, z]| survey.viaduct_levels.height_near(x, z, 2.0))
        .any(|lift| lift > 0.3 && base_m < lift + 3.0 && top_m > lift - 1.5)
}

/// Whether `f` reaches the ground kept open outside a town's wall, while walls still kept it.
fn on_open_ground(source: &SettlementSource, f: &timefly_core::settlement::OrientedRect) -> bool {
    source.grid.spec.snapshot.year() < timefly_core::works::WALL_OPEN_GROUND_UNTIL
        && std::iter::once(f.centre)
            .chain(f.corners())
            .any(|p| source.works.on_open_ground(p.into()))
}

/// Whether `b` (seated in `band`) can't stand where it is: on a railway, a mapped roof, a
/// surveyed block or generated-only ground (unless mapped), a town wall's open ground, surveyed ground, an elevated viaduct,
/// reserved works, a precinct, non-urban surveyed land (unless mapped), a factory on drawn water,
/// a landmark or a canal (its banks too, unless mapped: Venice's and Amsterdam's houses rise
/// from the water's edge).
fn blocked(
    source: &SettlementSource,
    survey: &crate::survey::Survey,
    skyline: &SurveyGround<f32>,
    b: &Building,
    band: Band,
) -> bool {
    let f = &b.footprint;
    let mapped = band == Band::Mapped;
    let generated_blocked = || {
        source
            .rails
            .as_ref()
            .is_some_and(|rails| rails.overlaps_footprint(f.centre, f.half, f.yaw))
            || skyline.overlaps(f)
            || (if band == Band::StreetRow {
                survey.blocks.overlaps_outline(f)
            } else {
                survey.blocks.overlaps(f)
            })
            || survey.generated_only.overlaps(f)
            || survey.planted_only.overlaps(f)
            || survey.wayleaves.overlaps(f)
            || hits_viaduct(survey, f, 0.0, b.height_m)
    };
    let factory = b.form == timefly_core::settlement::architecture::Design::Factory.form();
    let point_blocked = |[x, z]: [f64; 2]| {
        (if mapped {
            source.works.reserved_ashore(x, z, 0.0)
        } else {
            source.works.reserved(x, z)
        }) || (!mapped
            && source
                .grid
                .surveyed_land()
                .at(x, z)
                .is_some_and(|cover| cover != timefly_core::region::land_cover::Cover::Urban))
            || source.works.in_precinct(x, z)
            || (factory
                && timefly_core::maritime::harbours::drawn_water_depth(
                    &source.grid,
                    DVec2::new(x, z),
                )
                .1 > 0.)
    };
    let centre = DVec2::from(f.centre);
    let axis = DVec2::new(f.yaw.cos(), -f.yaw.sin());
    let half = DVec2::from(f.half);
    let bank_m = if mapped {
        MAPPED_QUAY_M
    } else {
        timefly_core::landmarks::canals::BANK_M
    };
    (!mapped && (generated_blocked() || on_open_ground(source, f)))
        || survey.ground.overlaps(f)
        || (band != Band::CityBlock && survey.lanes.overlaps(f))
        || std::iter::once(f.centre)
            .chain(f.corners())
            .any(point_blocked)
        || source.works.overlaps_landmark(centre, axis, half)
        || source.works.overlaps_stair(centre, axis, half)
        || (!mapped && source.works.overlaps_forecourt(centre, axis, half))
        || source.works.within_canal(centre, axis, half, bank_m)
}

/// Whether something `height_m` tall may stand on the open ground `rect` of a street.
pub(crate) fn open_spot(
    source: &SettlementSource,
    survey: &crate::survey::Survey,
    rect: &timefly_core::settlement::OrientedRect,
    height_m: f32,
) -> bool {
    let thing = Building {
        footprint: *rect,
        height_m,
        form: FORM_HOUSE,
        material: MATERIAL_MONUMENT,
    };
    let skyline = source.mapped_skyline.read().unwrap();
    // As a house of a street's row: it keeps off the mapped outlines, not the ground between.
    !blocked(source, survey, &skyline.roofs, &thing, Band::StreetRow)
        && !timefly_core::settlement::sites::water_crosses(&source.grid, rect)
}

/// The most of a surveyed house's side [`trim_to_street`] takes off it.
const QUAY_TRIM: f64 = 0.45;

/// Cuts a surveyed house that reaches over a canal's drawn water back to its quay, from the side
/// that loses least: a house bent along a canal is surveyed as a rectangle round its bend. One
/// that would lose more than [`QUAY_TRIM`] of a side is left as it is, to be refused. So is one
/// drawn over a subway stair, which its real outline goes round.
fn trim_to_street(
    works: &timefly_core::works::Works,
    f: &mut timefly_core::settlement::OrientedRect,
) {
    let axis = DVec2::new(f.yaw.cos(), -f.yaw.sin());
    let over = |centre: DVec2, half: DVec2| {
        works.within_canal(centre, axis, half, MAPPED_QUAY_M)
            || works.overlaps_stair(centre, axis, half)
    };
    let (centre, half) = (DVec2::from(f.centre), DVec2::from(f.half));
    if !over(centre, half) {
        return;
    }
    // Each side in turn, by steps of a metre: the share of the plan it costs, then the plan.
    let cut = |k: usize, sign: f64| {
        let side = 2.0 * half[k];
        let across = if k == 0 { axis } else { axis.perp() };
        (1..=(side * QUAY_TRIM) as usize).find_map(|m| {
            let m = m as f64;
            let mut left = half;
            left[k] -= m / 2.0;
            let at = centre + across * (sign * m / 2.0);
            (!over(at, left)).then_some((m / side, at, left))
        })
    };
    let best = [(0, 1.), (0, -1.), (1, 1.), (1, -1.)]
        .into_iter()
        .filter_map(|(k, sign)| cut(k, sign))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, at, left)) = best {
        f.centre = at.into();
        f.half = left.into();
    }
}

/// How far (m) a surveyed house stands clear of a canal's drawn water: its wall rises from the
/// quay's edge, never from the water (Tony's note on Venice's rio, 2026-12-23: two metres over
/// it showed).
const MAPPED_QUAY_M: f64 = 0.3;

/// Small downward embed (m) so rooftop water tank legs never show a gap above the roof deck.
const ROOF_TANK_EMBED_M: f32 = 0.05;

/// Seats rooftop attachments (hospital helipad, cedar water tank) directly from their seated host
/// building rather than re-sampling the terrain under the attachment's own corner.
fn modern_host_style(
    source: &SettlementSource,
    basis: &timefly_core::region::frame::FrameBasis,
    default_kit: timefly_core::settlement::KitId,
    material: timefly_core::settlement::layout::MaterialId,
    x: f64,
    z: f64,
) -> (timefly_core::settlement::KitId, Style) {
    use timefly_core::settlement::city::{alexandria, badgir, cairo, damascus, venice};
    use timefly_core::settlement::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK};
    if !matches!(material, MATERIAL_MUD_BRICK | MATERIAL_BAKED_BRICK) {
        return (default_kit, Style::Metro);
    }
    let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
        basis.local_to_dir(x, z),
    ));
    if venice::on_foot(lat, lon, source.grid.spec.snapshot.date()) {
        (source.kits.kits.for_family(venice::FAMILY), Style::Lagoon)
    } else if material == MATERIAL_MUD_BRICK
        && (badgir::in_yazd_historic_core(lat, lon) || damascus::in_damascus_old_city(lat, lon))
    {
        (
            source.kits.kits.for_family("near-east-mud-brick"),
            Style::Medina,
        )
    } else if material == MATERIAL_BAKED_BRICK
        && (cairo::in_cairo_historic_core(lat, lon)
            || alexandria::in_alexandria_turkish_town(lat, lon))
    {
        (
            source.kits.kits.for_family("egyptian-mud-brick"),
            Style::Medina,
        )
    } else {
        (default_kit, Style::Metro)
    }
}

fn seat_roof_attachments(
    host: &PlacedBuilding,
    host_top_m: f32,
    pad: Option<Building>,
    tank: Option<Building>,
) -> Vec<PlacedBuilding> {
    let mut out = Vec::new();
    let Some(seat_frac) = crate::meshes::rooftop_seat_frac(host.mesh) else {
        return out;
    };
    let roof_y = host.ground_m + host.building.height_m * seat_frac;
    if let Some(mut pad) = pad {
        pad.height_m = (pad.height_m - host_top_m).max(0.1);
        out.push(PlacedBuilding {
            building: pad,
            ground_m: roof_y,
            seed: host.seed ^ 0x4E11_0001,
            kit: host.kit,
            mesh: crate::meshes::regional_index(
                timefly_core::settlement::architecture::Design::Helipad,
            ),
            platform_base_m: None,
            platform: PlatformFace::Walls,
            temperate: host.temperate,
            band: Band::Mapped,
            block_offset: [0.0; 3],
            chimney: None,
        });
    }
    if let Some(mut tank) = tank {
        let is_badgir =
            tank.form == timefly_core::settlement::architecture::Design::RoofBadgir.form();
        tank.height_m = (tank.height_m - host_top_m).max(0.5);
        out.push(PlacedBuilding {
            building: tank,
            ground_m: roof_y - ROOF_TANK_EMBED_M,
            seed: host.seed ^ if is_badgir { 0xBAD9_1201 } else { 0x7A17_0001 },
            kit: host.kit,
            mesh: crate::meshes::regional_index(if is_badgir {
                timefly_core::settlement::architecture::Design::RoofBadgir
            } else {
                timefly_core::settlement::architecture::Design::RoofWaterTower
            }),
            platform_base_m: None,
            platform: PlatformFace::Walls,
            temperate: host.temperate,
            band: Band::CityHouse,
            block_offset: [0.0; 3],
            chimney: None,
        });
    }
    out
}

impl TileJob {
    /// The job placing `key` at full detail ([`TileDetail::Street`]).
    pub fn new(source: &SettlementSource, key: SettlementTileKey) -> TileJob {
        Self::with_detail(source, key, TileDetail::Street)
    }

    /// The job placing `key`, generating only the close-range survey geometry required by `detail`.
    pub fn with_detail(
        source: &SettlementSource,
        key: SettlementTileKey,
        detail: TileDetail,
    ) -> TileJob {
        let scan = with_inputs(source, |inputs| SiteScan::new(inputs, key.rect()));
        let mut survey = crate::survey::Survey::default();
        survey.detail = detail;
        TileJob {
            inputs: Default::default(),
            survey,
            replacements: SurveyGround::default(),
            key,
            stage: Stage::Scan(Box::new(scan)),
            found: Vec::new(),
            sites: Vec::new(),
            starts: Vec::new(),
            buildings: Vec::new(),
            playgrounds: Vec::new(),
            mapped_playgrounds: Vec::new(),
            mapped_grounds: Vec::new(),
            courts: Vec::new(),
            diamonds: Vec::new(),
            billboards: Vec::new(),
            oil_pads: Vec::new(),
            oilfields_laid: false,
            wind_laid: false,
            paddocks_laid: false,
            moorings: Default::default(),
            modern_coverage: None,
            placed_modern_ground: SurveyGround::default(),
            plan_ground: SurveyGround::default(),
            surveyed_roofs: crate::surveyed_city::SurveyedRoofs::default(),
            placed_modern_tops: SurveyGround::default(),
            pending_modern_elevated: Vec::new(),
        }
    }

    /// The tile it places.
    pub fn key(&self) -> SettlementTileKey {
        self.key
    }

    /// What its next step does (for reports).
    pub fn stage(&self) -> &'static str {
        if self.inputs.pending() {
            return "OHM buildings";
        }
        match self.stage {
            Stage::Scan(_) => "scan",
            Stage::MappedNeighbours(_) => "mapped building footprints",
            Stage::Layout => "layout",
            Stage::Frontages(..) | Stage::Infill(..) => "street frontages",
            Stage::Fit(..) => "water",
            Stage::Field { .. } => "field",
            Stage::Seat(_) => "seat",
            Stage::Shops(_) => "shops",
            Stage::Rows(..) => "rows",
            Stage::Done => "done",
        }
    }

    /// One step of finding its sites, before anything else of it; `true` once they are found.
    pub fn scan(&mut self, source: &SettlementSource) -> bool {
        self.stage = match std::mem::replace(&mut self.stage, Stage::Done) {
            Stage::Scan(scan) => self.step_scan(source, scan),
            stage => stage,
        };
        !matches!(self.stage, Stage::Scan(_))
    }

    /// The centres (region-local) of the towns and city districts among the sites just found
    /// ([`TileJob::scan`]).
    pub fn towns(&self, source: &SettlementSource) -> Vec<DVec2> {
        let basis = source.grid.spec.frame().basis();
        self.found
            .iter()
            .filter(|s| {
                s.city
                    || s.tier >= timefly_core::settlement::Tier::MarketTown
                    || matches!(s.origin, SiteOrigin::Skyline(_) | SiteOrigin::Fabric(_))
            })
            .filter_map(|s| basis.dir_to_local(s.centre).map(DVec2::from))
            .collect()
    }

    /// One step; `true` once the tile is placed ([`TileJob::finish`]).
    pub fn step(&mut self, source: &SettlementSource) -> bool {
        // Before the mapped buildings, some of which are the windmills.
        if !self.wind_laid {
            self.wind_laid = true;
            crate::wind::lay_mapped(source, self.key, &mut self.survey);
        }
        if self.inputs.pending() {
            self.inputs
                .step(source, self.key, &mut self.survey, &mut self.buildings);
            return false;
        }
        // Before the layouts, whose houses and lanes keep off them.
        if !self.paddocks_laid {
            self.paddocks_laid = true;
            crate::paddocks::lay(source, self.key, &mut self.survey);
            crate::tank_circuits::lay(source, self.key, &mut self.survey);
            crate::power::settle(&mut self.survey);
        }
        let basis = source.grid.spec.frame().basis();
        let stage = std::mem::replace(&mut self.stage, Stage::Done);
        self.stage = match stage {
            Stage::Scan(scan) => self.step_scan(source, scan),
            Stage::MappedNeighbours(sites) => self.step_mapped_neighbours(source, sites),
            Stage::Layout => self.step_layout(source, &basis),
            Stage::Infill(job) => step_infill(job),
            Stage::Frontages(fit) => self.step_frontages(fit, &basis),
            Stage::Fit(site, fit) => self.step_fit(source, &basis, site, fit),
            Stage::Rows(fit) => self.step_rows(source, &basis, fit),
            Stage::Field { next } => self.step_field(source, &basis, next),
            Stage::Seat(seat) => self.step_seat(source, &basis, seat),
            Stage::Shops(fit) => self.step_shops(source, &basis, fit),
            Stage::Done => Stage::Done,
        };
        if matches!(self.stage, Stage::Done) && !self.oilfields_laid {
            self.oilfields_laid = true;
            crate::wind::lay_villages(source, &self.sites, &mut self.survey);
            crate::wind::lay_pumps(source, self.key, &self.sites, &mut self.survey);
            self.oil_pads =
                crate::oilfields::lay(source, self.key, &mut self.survey, source.oilfields());
        }
        // The marinas' boats last, when all they keep off stands.
        matches!(self.stage, Stage::Done)
            && self
                .moorings
                .step(source, self.key, &self.inputs, &mut self.survey)
    }

    /// One batch of a street fit's frontages; the water fit next once they are all placed.
    fn step_frontages(
        &mut self,
        mut fit: Box<StreetFit>,
        basis: &timefly_core::region::frame::FrameBasis,
    ) -> Stage {
        if fit.step(&self.survey, basis, BUILDINGS_PER_STEP) {
            let StreetFit { site, layout, .. } = *fit;
            Stage::Fit(site, Box::new(WaterFit::new(&site, layout)))
        } else {
            Stage::Frontages(fit)
        }
    }

    /// One lattice cell of the site scan; once it ends, the mapped neighbours next when any
    /// site (or the tile's present-day survey) needs them, else the layouts.
    fn step_scan(&mut self, source: &SettlementSource, mut scan: Box<SiteScan>) -> Stage {
        if !with_inputs(source, |inputs| scan.step(inputs)) {
            return Stage::Scan(scan);
        }
        self.found = scan.into_sites();
        self.found.reverse();
        let has_generated = self.found.iter().any(|s| {
            !matches!(s.origin,
            SiteOrigin::Skyline(d) if skyline::has_mapped_footprints(d))
        });
        if has_generated || self.inputs.has_modern() {
            Stage::MappedNeighbours(source.mapped_neighbours(self.key))
        } else {
            Stage::Layout
        }
    }

    /// Indexes one neighbouring mapped district, then seats the tile's present-day buildings
    /// a batch at a time, then moves on to the layouts.
    fn step_mapped_neighbours(&mut self, source: &SettlementSource, mut sites: Vec<Site>) -> Stage {
        match sites.pop() {
            Some(site) => {
                source.index_mapped_district(&site);
                Stage::MappedNeighbours(sites)
            }
            None if self.inputs.has_modern() => {
                self.step_modern(source);
                if !self.inputs.has_modern() {
                    // Seat deferred elevated `base > 0` parts in ascending order now that all
                    // ground-level hosts are placed, rejecting orphan floating pieces.
                    self.seat_pending_modern_elevated(source);
                    // The tile's present-day buildings are in: its mapped playgrounds,
                    // car parks and pitches lie between them.
                    self.seat_mapped_playgrounds(source);
                    self.seat_mapped_grounds(source);
                    crate::roads::sidewalks_to_walls(source, &mut self.survey);
                }
                Stage::MappedNeighbours(sites)
            }
            None => {
                // Before today, no present-day buildings: the region's mapped cemeteries alone,
                // which rarely move, from [`MAPPED_CEMETERIES_FROM`].
                if past_cemeteries(source.grid.spec.snapshot.year()) {
                    self.seat_mapped_grounds_where(source, |g| {
                        g.surface == timefly_core::settlement::city::Surface::Graves
                    });
                }
                Stage::Layout
            }
        }
    }

    /// Starts laying out the next found site: a suburb's infill, a street-fitted layout or a
    /// plain one fitted to the water; the field stage once none are left.
    fn step_layout(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
    ) -> Stage {
        let Some(site) = self.found.pop() else {
            crate::survey::lay_canal_quays(source, self.key, &mut self.survey);
            return Stage::Field { next: 0 };
        };
        let age = source.grid.spec.snapshot;
        let site = self.as_surveyed(basis, site, age.date());
        if let Some(d) = crate::suburbs::district(&site)
            && let Some(carry) = SiteCarry::new(basis, &site)
        {
            return Stage::Infill(Box::new(
                crate::suburbs::Infill::new(
                    d,
                    site,
                    basis,
                    &carry,
                    &self.survey,
                    age.year() == CalendarYear::PRESENT,
                    age.date(),
                )
                .with_modern_coverage(
                    self.modern_coverage.as_deref().unwrap_or(&[]),
                    DVec2::from(basis.dir_to_local(site.centre).unwrap_or_default()),
                    carry.turn,
                ),
            ));
        }
        let laid = regional_layout(&site, age);
        if self.made_up_among_surveyed(source, basis, &site, &laid) {
            return Stage::Layout;
        }
        let year = age.date();
        if StreetFit::eligible(&site, &self.survey.streets, year)
            && let Some(carry) = SiteCarry::new(basis, &site)
        {
            Stage::Frontages(Box::new(StreetFit::new(
                site,
                laid,
                carry,
                &self.survey.streets,
                basis,
                year,
            )))
        } else {
            Stage::Fit(site, Box::new(WaterFit::new(&site, laid)))
        }
    }

    /// `site`, laid as densely as the present-day survey builds its ground, where there is one.
    fn as_surveyed(
        &self,
        basis: &timefly_core::region::frame::FrameBasis,
        site: Site,
        year: YearCe,
    ) -> Site {
        let Some(centre) = basis.dir_to_local(site.centre) else {
            return site;
        };
        let (lat, lon) =
            timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(site.centre));
        crate::surveyed_city::as_surveyed(
            site,
            &self.surveyed_roofs,
            DVec2::from(centre),
            [lat, lon],
            year,
        )
    }

    /// Fits a batch of `site`'s buildings to the water; once fitted, adds its landing and farm
    /// and keeps it for seating.
    fn step_fit(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        site: Site,
        mut fit: Box<WaterFit>,
    ) -> Stage {
        let Some(fitted) = with_inputs(source, |inputs| fit.step(inputs, BUILDINGS_PER_STEP))
        else {
            return Stage::Fit(site, fit);
        };
        if let Some(mut l) = fitted {
            with_inputs(source, |inputs| {
                add_landing(inputs, &site, &mut l);
                timefly_core::settlement::farms::fit_farm(inputs, &site, &mut l);
            });
            let rows = matches!(site.origin, SiteOrigin::Skyline(d) if skyline::has_street_rows(d));
            let carry = rows.then(|| SiteCarry::new(basis, &site)).flatten();
            let lots = if carry.is_some() {
                std::mem::take(&mut l.buildings)
            } else {
                Vec::new()
            };
            self.sites.push((site, l));
            if let Some(carry) = carry {
                return Stage::Rows(Box::new(RowFit {
                    carry,
                    lots,
                    next: 0,
                    kept: Vec::new(),
                    taken: std::mem::take(&mut self.plan_ground),
                }));
            }
        }
        Stage::Layout
    }

    /// Fits a few of a plan's lots round the real houses and streets: a lot that can stand, there
    /// or a little way off, is kept whole; any other becomes the rows of houses its streets have
    /// room for. The site's layout takes them once all are tried.
    fn step_rows(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        mut fit: Box<RowFit>,
    ) -> Stage {
        let end = (fit.next + LOTS_PER_STEP).min(fit.lots.len());
        let gaps_open = source.grid.spec.snapshot.year() >= GAPS_OPEN_FROM;
        let skyline = source.mapped_skyline.read().unwrap();
        let site = self.sites.last().map(|(site, _)| site);
        let survey_knows = |lot: &Building, placed: &timefly_core::settlement::OrientedRect| {
            let mapped = self.survey.blocks.share_round(placed, SURVEYED_REACH_M);
            let planned = site.map_or(0.0, |site| {
                skyline::cover_round(site, &lot.footprint, SURVEYED_REACH_M)
            });
            gaps_known(mapped, planned)
        };
        for i in fit.next..end {
            let lot = fit.lots[i];
            let Some(placed) = fit.carry.building(basis, &lot) else {
                continue;
            };
            let stands = |footprint: &timefly_core::settlement::OrientedRect, band: Band| {
                let b = Building {
                    footprint: *footprint,
                    ..placed
                };
                !blocked(source, &self.survey, &skyline.roofs, &b, band)
            };
            let apart = |footprint: &timefly_core::settlement::OrientedRect| {
                !fit.taken.overlaps(footprint) && stands(footprint, Band::Any)
            };
            if apart(&placed.footprint) {
                fit.stand(basis, lot, &placed.footprint);
                continue;
            }
            // The survey knows the gaps of a block it has mapped.
            if gaps_open && survey_knows(&lot, &placed.footprint) {
                continue;
            }
            // A block with a real house on it keeps its place, and its houses' size.
            let vacant = self.survey.blocks.share_round(&placed.footprint, 0.0) == 0.0;
            if vacant && let Some(room) = moved_lots(&placed).into_iter().find(apart) {
                fit.stand(basis, lot, &room);
                continue;
            }
            let avenues = [-1.0, 1.0].map(|side| {
                let reach = lot.footprint.half[0] + AVENUE_PROBE_M;
                let (s, c) = lot.footprint.yaw.sin_cos();
                let [x, z] = lot.footprint.centre;
                let past = [x + side * reach * c, z - side * reach * s];
                !fit.lots
                    .iter()
                    .any(|o| o.footprint.contains(past[0], past[1], 0.0))
            });
            let rows = street_rows(&placed, avenues, |f| {
                !fit.taken.overlaps(f) && stands(f, Band::StreetRow)
            });
            for b in rows {
                fit.stand(basis, b, &b.footprint);
            }
        }
        fit.next = end;
        if end < fit.lots.len() {
            return Stage::Rows(fit);
        }
        if let Some((_, laid)) = self.sites.last_mut() {
            laid.buildings = fit.kept;
        }
        self.plan_ground = fit.taken;
        Stage::Layout
    }

    /// Starts seating site `next` in its climate; a site with no place in the region seats
    /// nothing. Done once every site is seated.
    fn step_field(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        next: usize,
    ) -> Stage {
        let Some(pair) = self.sites.get(next) else {
            return if self.survey.detail.street() {
                self.seat_troughs(source, basis);
                self.find_fronts(source, basis)
            } else {
                Stage::Done
            };
        };
        let Some(carry) = SiteCarry::new(basis, &pair.0) else {
            return Stage::Field { next: next + 1 };
        };
        let age = source.grid.spec.snapshot;
        let climate = basis
            .dir_to_local(pair.0.centre)
            .map_or(Climate::Temperate, |(x, z)| {
                climate_at(&source.grid, age, x, z, pair.0.seed)
            });
        // A block box a documented tower stands in gives way to its houses, which keep off the
        // tower one by one.
        let skyline = source.mapped_skyline.read().unwrap();
        let walled = pair
            .1
            .masses
            .iter()
            .enumerate()
            .filter(|(_, mass)| {
                carry.building(basis, mass).is_some_and(|b| {
                    let f = b.footprint;
                    let axis = DVec2::new(f.yaw.cos(), -f.yaw.sin());
                    source
                        .works
                        .overlaps_wall(f.centre.into(), axis, f.half.into())
                        || on_open_ground(source, &f)
                        || skyline.roofs.overlaps(&f)
                        || timefly_core::settlement::sites::water_crosses(&source.grid, &f)
                })
            })
            .map(|(j, _)| j)
            .collect();
        let seated_masses = vec![None; pair.1.masses.len()];
        self.starts.push(self.buildings.len());
        Stage::Seat(Seating {
            index: next,
            walled,
            seated_masses,
            carry,
            climate,
            first: self.buildings.len(),
            next: 0,
            next_pad: 0,
        })
    }

    /// Seats up to [`BUILDINGS_PER_STEP`] of a site's structures (houses, then a city
    /// district's block boxes, then a suburb's access lanes); once all are in, stands them on
    /// their mounds and seats the site's playgrounds.
    fn step_seat(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        mut seat: Seating,
    ) -> Stage {
        let site = &self.sites[seat.index].0;
        let placement = Placement::of_site(site, seat.climate);
        let structures =
            self.sites[seat.index].1.buildings.len() + self.sites[seat.index].1.masses.len();
        let detached = crate::suburbs::district(site).is_some() || self.lays_streets(basis, &seat);
        let skyline = source.mapped_skyline.read().unwrap();
        let count = structures
            + if detached {
                self.sites[seat.index].1.paths.len()
            } else {
                0
            };
        let end = (seat.next + BUILDINGS_PER_STEP).min(count);
        self.seat_structures(
            source,
            basis,
            &mut seat,
            &placement,
            &skyline.roofs,
            end.min(structures),
        );
        self.seat_access_lanes(source, basis, &seat, &skyline.roofs, structures, end);
        seat.next = end;
        if end < count {
            return Stage::Seat(seat);
        }
        stand_on_mounds(&mut self.buildings[seat.first..]);
        self.stand_rooftop_water_towers(source, basis, seat.first);
        self.stand_rooftop_badgirs(source, basis, seat.first);
        self.seat_playgrounds(source, basis, &seat, &placement, &skyline.roofs);
        self.seat_main_streets(source, basis, &seat);
        self.seat_street_detail(source, basis, &seat);
        self.seat_grounds(source, basis, &seat);
        Stage::Field {
            next: seat.index + 1,
        }
    }

    /// Seats site `seat.index`'s structures from `seat.next` up to `end`, each in its band:
    /// a suburb's detached house, a city house, a mapped house, any other house, or a city
    /// district's block box. A city district seats its block boxes first so every house can track
    /// its enclosing block (`PlacedBuilding::block_offset`); houses whose block is in `seat.walled`
    /// draw as [`Band::BesideWall`], while houses whose block is absent or rejected stay in
    /// [`Band::CityHouse`] (with zero `block_offset`). A district's landmark (its parish church,
    /// a ringed city's temple) has no box of its own, so it draws as any building does, out to
    /// the block range, not only as near as the houses.
    fn seat_structures(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &mut Seating,
        placement: &Placement,
        roofs: &SurveyGround<f32>,
        end: usize,
    ) {
        let (masses, city, detached, mapped, rows, patios) = {
            let (site, laid) = &self.sites[seat.index];
            let masses = laid.masses.len();
            // A city district whose houses no street-block box stands in for past the near band (a
            // homestead city's) draws them as any village's are, out to the block range.
            let city = matches!(site.origin, SiteOrigin::Fabric(_)) && masses > 0;
            let detached = crate::suburbs::district(site).is_some();
            let mapped = matches!(site.origin, SiteOrigin::Skyline(d)
                if skyline::has_mapped_footprints(d));
            let rows = matches!(site.origin, SiteOrigin::Skyline(d) if skyline::has_street_rows(d));
            let patios = timefly_core::settlement::maya::patios(site);
            (masses, city, detached, mapped, rows, patios)
        };
        if city && seat.next < masses {
            let mass_list: Vec<(usize, Option<Building>)> = {
                let (_, laid) = &self.sites[seat.index];
                (seat.next..end.min(masses))
                    .filter(|j| !seat.walled.contains(j))
                    .map(|j| (j, seat.carry.building(basis, &laid.masses[j])))
                    .collect()
            };
            for (j, b) in mass_list {
                if b.is_some_and(|b| {
                    self.seat_one(source, placement, roofs, b, Band::CityBlock, None)
                }) {
                    let p = self.buildings.last().expect("just pushed");
                    seat.seated_masses[j] = Some([
                        p.building.footprint.centre[0],
                        f64::from(p.ground_m),
                        p.building.footprint.centre[1],
                    ]);
                }
            }
        }
        let house_start = if city {
            seat.next.max(masses)
        } else {
            seat.next
        };
        if house_start >= end {
            return;
        }
        let houses: Vec<_> = {
            let (site, laid) = &self.sites[seat.index];
            let beside_wall = |b: &Building| {
                seat.walled.iter().any(|&j| {
                    let block = &laid.masses[j].footprint;
                    let [u, v] = block.to_local(b.footprint.centre[0], b.footprint.centre[1]);
                    u.abs() <= block.half[0] && v.abs() <= block.half[1]
                })
            };
            (house_start..end)
                .map(|i| {
                    let b = laid.buildings[if city { i - masses } else { i }];
                    let (band, mass_pos) = if city {
                        if city_landmark(&b) {
                            (Band::Any, None)
                        } else if beside_wall(&b) {
                            (Band::BesideWall, None)
                        } else {
                            (
                                Band::CityHouse,
                                enclosing_seated_mass(
                                    &laid.masses,
                                    &seat.seated_masses,
                                    b.footprint.centre,
                                ),
                            )
                        }
                    } else if detached {
                        (Band::Detached, None)
                    } else if mapped {
                        (Band::Mapped, None)
                    } else if patios && !city_landmark(&b) {
                        // Its houses keep their own roofs afar, as no block stands in for them.
                        (Band::BesideWall, None)
                    } else if rows && b.form == FORM_HOUSE {
                        (Band::StreetRow, None)
                    } else {
                        (Band::Any, None)
                    };
                    let look = look_of((site, laid), i, &b, |b| seat.carry.building(basis, b));
                    (
                        seat.carry.building(basis, &b),
                        band,
                        b.footprint.centre,
                        mass_pos,
                        look,
                    )
                })
                .collect()
        };
        for (b, band, house, mass_pos, look) in houses {
            let seated = b.is_some_and(|b| self.seat_one(source, placement, roofs, b, band, look));
            if seated && let Some(pos) = mass_pos {
                let p = self.buildings.last_mut().expect("just pushed");
                p.block_offset = [
                    (pos[0] - p.building.footprint.centre[0]) as f32,
                    (pos[1] - f64::from(p.ground_m)) as f32,
                    (pos[2] - p.building.footprint.centre[1]) as f32,
                ];
            }
            if band == Band::Detached {
                self.seat_hard_standing(source, basis, seat, house, seated);
            }
        }
    }

    /// Lays the driveway and patio of a suburb's house at `house` (site-local), if it was
    /// `seated`, and moves past them. They follow their houses in the layout's order.
    fn seat_hard_standing(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &mut Seating,
        house: [f64; 2],
        seated: bool,
    ) {
        let pads = &self.sites[seat.index].1.hard_standing;
        let Some(first) = pads[seat.next_pad.min(pads.len())..]
            .iter()
            .position(|p| p.house == house)
            .map(|i| seat.next_pad + i)
        else {
            return;
        };
        let end = first
            + pads[first..]
                .iter()
                .take_while(|p| p.house == house)
                .count();
        seat.next_pad = end;
        if !seated {
            return;
        }
        for i in first..end {
            let rect = self.sites[seat.index].1.hard_standing[i].rect;
            let corners = rect
                .corners()
                .map(|q| seat.carry.point(basis, q).map(|(x, z)| DVec2::new(x, z)));
            if let [Some(a), Some(b), Some(c), Some(d)] = corners {
                crate::roads::hard_standing(source, &mut self.survey, [a, b, c, d]);
            }
        }
    }

    /// Seats one structure, unless it is a mapped house a ground-level part replaces; a seated
    /// mapped house takes its surveyed style and paints its roof into the skyline. It takes the
    /// seed `look`, if any, in place of its own.
    fn seat_one(
        &mut self,
        source: &SettlementSource,
        placement: &Placement,
        roofs: &SurveyGround<f32>,
        b: Building,
        band: Band,
        look: Option<u32>,
    ) -> bool {
        if band == Band::Mapped && self.replacements.overlaps(&b.footprint) {
            return false;
        }
        if placement.city
            && !matches!(band, Band::Mapped | Band::Detached)
            && self.survey_speaks_for(source, b.footprint.centre)
        {
            return false;
        }
        let Some(mut placed) = placement.seat(source, &self.survey, roofs, b, band) else {
            return false;
        };
        if let Some(seed) = look {
            placed.seed = seed;
        }
        if placed.band == Band::Mapped {
            placed.style_mapped_house(source, &self.survey);
            let family = source.kits.family(placed.kit);
            let roof = placed.roof_mean(family);
            self.survey
                .paint_skyline_roof(&placed.building.footprint, roof);
        }
        self.buildings.push(placed);
        true
    }

    /// Whether the present-day survey knows what stands at `p`: a surveyed building is near, and
    /// `p` lies in the window the survey was cut to.
    fn survey_speaks_for(&self, source: &SettlementSource, p: [f64; 2]) -> bool {
        self.surveyed_roofs.near(p) && {
            let dir = source.grid.spec.frame().local_to_dir(p[0], p[1]);
            let (lat, lon) = timefly_core::geo::geo_to_latlon(render_to_geo(dir));
            timefly_core::settlement::city::survey::in_building_window(lat, lon)
        }
    }

    /// Whether `site` is a generated camp, village or town with a house, as `laid`, on ground whose
    /// real buildings the present-day survey knows. It goes whole, with its paths and fields: the
    /// houses past the survey's edge alone would leave half a village.
    fn made_up_among_surveyed(
        &self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        site: &Site,
        laid: &Layout,
    ) -> bool {
        matches!(site.origin, SiteOrigin::Lattice(_))
            && SiteCarry::new(basis, site).is_some_and(|carry| {
                laid.buildings
                    .iter()
                    .filter_map(|b| carry.point(basis, b.footprint.centre))
                    .any(|(x, z)| self.survey_speaks_for(source, [x, z]))
            })
    }

    /// Whether the site of `seat` is a small modern town whose houses line its own streets: no
    /// mapped street comes near, or the houses would have turned to it ([`StreetFit`]). A frontier
    /// town's houses keep to its own plan, and it has its streets wherever others run.
    fn lays_streets(
        &self,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &Seating,
    ) -> bool {
        let (site, laid) = &self.sites[seat.index];
        let generated = matches!(
            site.origin,
            SiteOrigin::Lattice(_) | SiteOrigin::Documented(_)
        );
        if !generated || site.city || site.tier < timefly_core::settlement::Tier::MarketTown {
            return false;
        }
        match site.style {
            Style::Frontier => true,
            Style::Modern | Style::Metro => seat.carry.point(basis, [0.0; 2]).is_some_and(|at| {
                let reach = timefly_core::settlement::layout_radius_m(laid);
                let mut near = self.survey.streets.nearby(DVec2::from(at), reach);
                near.next().is_none()
            }),
            _ => false,
        }
    }

    /// Draws a suburb's access lanes, or a small modern town's streets,
    /// `seat.next.max(structures)..end` (numbered after its structures) into the survey.
    fn seat_access_lanes(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &Seating,
        roofs: &SurveyGround<f32>,
        structures: usize,
        end: usize,
    ) {
        let laid = &self.sites[seat.index].1;
        let town = self.lays_streets(basis, seat);
        let year = source.grid.spec.snapshot.date();
        let made = crate::roads::TownStreet::of(self.sites[seat.index].0.style, year);
        for i in seat.next.max(structures)..end {
            let path = &laid.paths[i - structures];
            // A town house's own few steps to its street are not a street.
            if town && path.width_m < TOWN_STREET_LEAST_M {
                continue;
            }
            let region = |p| seat.carry.point(basis, p).map(DVec2::from);
            for pair in path.points.windows(2) {
                if let (Some(a), Some(b)) = (region(pair[0]), region(pair[1])) {
                    if town {
                        let survey = &mut self.survey;
                        let width = path.width_m;
                        crate::roads::town_street(source, survey, roofs, [a, b], width, made);
                        continue;
                    }
                    crate::roads::access_lane(source, &mut self.survey, roofs, a, b, path.width_m);
                }
            }
        }
    }

    /// Stands site `seat.index`'s playgrounds where a house of the site could stand (off mapped
    /// buildings, works, railways and factory yards), on the drawn ground; the rest are left
    /// out of its layout too, so the paint lays no lawn for them.
    fn seat_playgrounds(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &Seating,
        placement: &Placement,
        roofs: &SurveyGround<f32>,
    ) {
        let plays = std::mem::take(&mut self.sites[seat.index].1.playgrounds);
        let mut kept = Vec::new();
        for p in plays {
            let Some((x, z)) = seat.carry.point(basis, p.park.centre) else {
                continue;
            };
            let region = p.moved([x, z], seat.carry.turn);
            let probe = Building {
                footprint: region.park,
                height_m: 3.0,
                form: timefly_core::settlement::layout::FORM_SHELTER,
                material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
            };
            if placement
                .seat(source, &self.survey, roofs, probe, Band::CityHouse)
                .is_none()
            {
                continue;
            }
            let placed = crate::playgrounds::PlacedPlayground::new(region, |x, z| {
                drawn_ground_m(&source.grid, &source.settings, x, z, 0)
            });
            let (statues, sprinkler) = extras(source, basis, &region);
            self.playgrounds.push(placed.with(statues, sprinkler));
            kept.push(p);
        }
        self.sites[seat.index].1.playgrounds = kept;
    }

    /// Keeps the site's civic grounds that stand (a ward hospital's court, a suburb lot's
    /// forecourt and garden): those off the railways, and inside a building only where that
    /// building was seated: a court with no hospital round it would be a lone lawn (renders,
    /// 2026-12-18: a 1950 hospital and its court stood across Footscray's railway).
    fn seat_grounds(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &Seating,
    ) {
        let laid = &self.sites[seat.index].1;
        if laid.grounds.is_empty() {
            return;
        }
        let placed = &self.buildings[seat.first..];
        let region = |rect: timefly_core::settlement::layout::OrientedRect| {
            let (x, z) = seat.carry.point(basis, rect.centre)?;
            Some(timefly_core::settlement::layout::OrientedRect {
                centre: [x, z],
                yaw: rect.yaw + seat.carry.turn,
                ..rect
            })
        };
        let seated = |b: &Building| {
            region(b.footprint).is_some_and(|f| {
                placed.iter().any(|p| {
                    DVec2::from(p.building.footprint.centre).distance(DVec2::from(f.centre))
                        < GROUND_SEATED_M
                })
            })
        };
        let kept: Vec<Ground> =
            laid.grounds
                .iter()
                .filter(|g| {
                    let Some(rect) = region(g.rect) else {
                        return false;
                    };
                    let [x, z] = g.rect.centre;
                    !source.rails.as_ref().is_some_and(|rails| {
                        rails.overlaps_footprint(rect.centre, rect.half, rect.yaw)
                    }) && laid
                        .buildings
                        .iter()
                        .filter(|b| b.footprint.contains(x, z, 0.0))
                        .all(seated)
                })
                .copied()
                .collect();
        for g in kept.iter().filter(|g| g.is_ball_field()) {
            if let Some(rect) = region(g.rect) {
                self.lay_diamond(&g.moved(rect.centre, seat.carry.turn));
            }
        }
        self.sites[seat.index].1.grounds = kept;
    }

    /// Places wooden rooftop water tanks on tall flat-roofed buildings in cities where they belong
    /// (e.g. NYC / US Northeast from 1880 onward). They draw in `Band::CityHouse` so they never
    /// consume distant skyline block slots.
    fn stand_rooftop_water_towers(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        first: usize,
    ) {
        use timefly_core::geo::geo_to_latlon;
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::city::water_tower;
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_STEPPED};

        let year = source.grid.spec.snapshot.date();
        if year < water_tower::WATER_TOWERS_FROM_CE {
            return;
        }
        let tank_mesh = crate::meshes::regional_index(Design::RoofWaterTower);
        let mut added = Vec::new();
        for placed in &self.buildings[first..] {
            if matches!(placed.band, Band::CityBlock | Band::Detached)
                || !matches!(
                    placed.building.form,
                    FORM_HOUSE | FORM_COURTYARD_HOUSE | FORM_STEPPED
                )
            {
                continue;
            }
            let Some((seat_frac, roof_share)) = crate::meshes::water_tank_roof(placed.mesh) else {
                continue;
            };
            let [x, z] = placed.building.footprint.centre;
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(x, z)));
            let mut roof = placed.building;
            roof.footprint.half = roof.footprint.half.map(|h| h * roof_share);
            if let Some(mut tank) = water_tower::rooftop_on(&roof, lat, lon, year, placed.seed) {
                tank.height_m -= placed.building.height_m;
                added.push(PlacedBuilding {
                    building: tank,
                    ground_m: placed.ground_m + placed.building.height_m * seat_frac
                        - ROOF_TANK_EMBED_M,
                    seed: placed.seed ^ 0x7A17_0001,
                    kit: placed.kit,
                    mesh: tank_mesh,
                    platform_base_m: None,
                    platform: PlatformFace::Walls,
                    temperate: placed.temperate,
                    band: Band::CityHouse,
                    block_offset: [0.0; 3],
                    chimney: None,
                });
            }
        }
        self.buildings.extend(added);
    }

    /// Places custom rooftop windcatchers (*badgirs*) across historic Yazd and nearby Iranian
    /// desert towns from `BADGIRS_FROM_CE` onward. Seated in `Band::CityHouse` so they read
    /// across the old city without consuming distant skyline block slots.
    fn stand_rooftop_badgirs(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        first: usize,
    ) {
        use timefly_core::geo::geo_to_latlon;
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::city::badgir;
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_STEPPED};

        let year = source.grid.spec.snapshot.date();
        if year < badgir::BADGIRS_FROM_CE {
            return;
        }
        let badgir_mesh = crate::meshes::regional_index(Design::RoofBadgir);
        let mut added = Vec::new();
        for placed in &self.buildings[first..] {
            if matches!(placed.band, Band::CityBlock | Band::Detached)
                || !matches!(
                    placed.building.form,
                    FORM_HOUSE | FORM_COURTYARD_HOUSE | FORM_STEPPED
                )
            {
                continue;
            }
            let Some((seat_frac, is_courtyard)) = crate::meshes::badgir_seat_frac(placed.mesh)
            else {
                continue;
            };
            let [x, z] = placed.building.footprint.centre;
            let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(x, z)));
            if let Some(mut tower) =
                badgir::rooftop_on(&placed.building, is_courtyard, lat, lon, year, placed.seed)
            {
                tower.height_m -= placed.building.height_m;
                added.push(PlacedBuilding {
                    building: tower,
                    ground_m: placed.ground_m + placed.building.height_m * seat_frac
                        - ROOF_TANK_EMBED_M,
                    seed: placed.seed ^ 0xBAD6_1201,
                    kit: placed.kit,
                    mesh: badgir_mesh,
                    platform_base_m: None,
                    platform: PlatformFace::Walls,
                    temperate: placed.temperate,
                    band: Band::CityHouse,
                    block_offset: [0.0; 3],
                    chimney: None,
                });
            }
        }
        self.buildings.extend(added);
    }

    /// Notes the main streets round a city district that no map shows, for the carts of the year
    /// ([`crate::roads::ways`]): those clear of what stands there.
    fn seat_main_streets(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &Seating,
    ) {
        use crate::roads::ways;
        let (site, _) = &self.sites[seat.index];
        let year = source.grid.spec.snapshot.date();
        if !self.survey.detail.street() || !ways::made_up(site, year) {
            return;
        }
        let style = street_style_at(source, basis, seat);
        let driven = ways::driven_in(source, self.key);
        let ridden = timefly_core::settlement::city::bike_racks::ridden(year, style.cycling());
        if !driven && !ridden {
            return;
        }
        let survey = &self.survey;
        let clear = |[a, b]: [DVec2; 2]| {
            const LOOK_EVERY_M: f64 = 10.0;
            let (way, length) = (b - a).normalize_and_length();
            let (middle, half) = ((a + b) * 0.5, DVec2::new(length * 0.5, 1.5));
            let strip = timefly_core::settlement::layout::OrientedRect {
                centre: middle.into(),
                half: half.into(),
                yaw: -way.y.atan2(way.x),
            };
            let n = (length / LOOK_EVERY_M).ceil() as usize;
            let taken = |k| {
                let p = a.lerp(b, k as f64 / n as f64);
                source.works.reserved(p.x, p.y)
                    || source.works.in_precinct(p.x, p.y)
                    || timefly_core::settlement::sites::drawn_water(&source.grid, p.x, p.y)
                        .is_some()
            };
            !survey.blocks.overlaps(&strip)
                && !source.works.overlaps_landmark(middle, way, half)
                && !source.works.within_canal(middle, way, half, 0.0)
                && !(0..=n).any(taken)
        };
        let carry = |p| seat.carry.point(basis, p).map(DVec2::from);
        let ways: Vec<_> = ways::main_streets(site, year, carry)
            .into_iter()
            .filter(|w| clear(w.ends))
            .collect();
        if ridden {
            let kerbs = (ways.iter()).flat_map(|w| crate::roads::grades::along_painted(w, style));
            Arc::make_mut(&mut self.survey.rides).extend(kerbs);
        }
        if driven {
            Arc::make_mut(&mut self.survey.ways).extend(ways);
        }
    }

    /// Lays a paved city district's era street detail
    /// ([`timefly_core::settlement::city::street_detail`]): the pavements round its blocks
    /// from [`timefly_core::settlement::city::street_detail::SIDEWALKS_FROM_CE`], those clear of
    /// the tile's surveyed ground, and the signals at its corner junction
    /// ([`timefly_core::settlement::city::fabric::corner_signal`]).
    fn seat_street_detail(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        seat: &Seating,
    ) {
        if !self.survey.detail.street() {
            return;
        }
        use timefly_core::settlement::city::{fabric, street_detail as detail};
        let (site, laid) = &self.sites[seat.index];
        let SiteOrigin::Fabric(d) = site.origin else {
            return;
        };
        let year = source.grid.spec.snapshot.date();
        if !detail::sidewalks_in(year) {
            return;
        }
        let ground = PaintedGround(source);
        let mut pieces = Vec::new();
        let style = street_style_at(source, basis, seat);
        if let Some((at, dirs, half)) = fabric::corner_signal(d, site, year)
            && let Some((x, z)) = seat.carry.point(basis, at)
            && !source.canal_within(DVec2::new(x, z), crate::street_detail::CANAL_CLEAR_M)
            && !self.survey.ground.near(x, z, 1.0)
            && !self.survey.lanes.near(x, z, 1.0)
            && !self
                .survey
                .blocks
                .overlaps(&timefly_core::settlement::layout::OrientedRect {
                    centre: [x, z],
                    half: [1.0, 1.0],
                    yaw: 0.0,
                })
        {
            let at = DVec2::new(x, z);
            // The streets' directions carried into the region's frame.
            let arms = dirs
                .iter()
                .filter_map(|&[u, v]| {
                    let (px, pz) = seat.carry.point(basis, [u * 10.0, v * 10.0])?;
                    let (ox, oz) = seat.carry.point(basis, [0.0, 0.0])?;
                    Some(crate::street_detail::Arm {
                        dir: DVec2::new(px - ox, pz - oz).try_normalize()?,
                        half,
                        inbound: true,
                    })
                })
                .collect();
            let junction = crate::street_detail::Junction { at, arms };
            let city = timefly_core::settlement::city::footprint::covering(
                &source.city_footprints,
                basis.local_to_dir(x, z),
                0.,
            );
            let signal_style = city.map_or(style, |c| c.street_style);
            crate::street_detail::signal_junction(
                &mut pieces,
                &ground,
                &junction,
                signal_style,
                &[],
                detail::crossing_markings(year, signal_style),
            );
        }
        let mut occupied: Vec<DVec2> = pieces
            .iter()
            .filter_map(|p| match p {
                crate::street_detail::Piece::Signal { at, .. } => {
                    Some(DVec2::new(f64::from(at.x), f64::from(at.z)))
                }
                _ => None,
            })
            .collect();
        let spec = crate::street_detail::GenericSpec { year, style };
        let mut paved = Vec::new();
        for block in &laid.street_blocks {
            let reach = block.sidewalk_m.iter().copied().fold(0.0, f32::max);
            let Some((x, z)) = seat.carry.point(basis, block.rect.centre) else {
                continue;
            };
            let outer = timefly_core::settlement::layout::OrientedRect {
                centre: [x, z],
                half: block.rect.half.map(|h| h + f64::from(reach)),
                yaw: block.rect.yaw + seat.carry.turn,
            };
            if self.survey.ground.overlaps(&outer)
                || self.survey.lanes.overlaps(&outer)
                || self.survey.blocks.overlaps(&outer)
            {
                continue;
            }
            let corners = block
                .rect
                .corners()
                .map(|q| seat.carry.point(basis, q).map(|(x, z)| DVec2::new(x, z)));
            if let [Some(a), Some(b), Some(c), Some(e)] = corners {
                paved.push(([a, b, c, e], block.sidewalk_m));
                let dir = render_to_geo(basis.local_to_dir(x, z));
                let paint = crate::paving::walk_paint(source.paving.walk(dir, None));
                crate::street_detail::block_sidewalks(
                    &mut pieces,
                    &ground,
                    [a, b, c, e],
                    block.sidewalk_m,
                    paint,
                );
                crate::street_detail::furnish_block(
                    &mut pieces,
                    &ground,
                    [a, b, c, e],
                    block.sidewalk_m,
                    spec,
                    &mut occupied,
                );
            }
        }
        let crossings = crate::street_signs::corners::of_blocks(&paved, self.key.checker());
        self.survey.crossings.extend(crossings);
        let mut kerbs = Vec::new();
        for (corners, walk_m) in &paved {
            push_outlined_block(*corners, *walk_m, &mut kerbs);
        }
        let rows = crate::street_trees::rows_of_blocks(&kerbs, year);
        self.survey.tree_rows.extend(rows);
        for piece in pieces {
            self.survey.lay_street_piece(piece);
        }
    }

    /// Stands the tile's troughs ([`crate::troughs`]), clear of all that is placed by now.
    fn seat_troughs(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
    ) {
        let pieces = crate::troughs::pieces(&crate::troughs::Placed {
            source,
            basis,
            survey: &self.survey,
            buildings: &self.buildings,
            starts: &self.starts,
            sites: &self.sites,
        });
        for piece in pieces {
            self.survey.lay_street_piece(piece);
        }
    }

    /// Finds where what hangs on the walls and stands by them goes, once every building stands:
    /// the awnings over tall buildings' doors, and the walls for the shops round them.
    fn find_fronts(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
    ) -> Stage {
        let (mut gen_edges, bare) = collect_gen_block_edges(&self.sites, &self.survey, basis);
        gen_edges.extend(&bare);
        let doors = crate::street_signs::seat::canopies(
            &self.survey,
            &self.buildings,
            &gen_edges,
            source,
            &PaintedGround(source),
        );
        let walls = self.shop_walls(source, basis, &gen_edges);
        if walls.is_empty() {
            self.seat_signs(source, doors, &gen_edges, &bare);
            return Stage::Done;
        }
        Stage::Shops(ShopFit {
            walls,
            poles: collect_pole_tops(&self.survey.chunks),
            troughs: crate::troughs::stood(self.survey.chunks.values().flat_map(|c| &c.street)),
            doors,
            gen_edges,
            bare,
        })
    }

    /// The street-facing walls of this tile's mapped and generated urban buildings, some of
    /// which stand over its edge, that ground-floor shops may stand on.
    fn shop_walls(
        &self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        gen_edges: &[BlockEdge],
    ) -> Vec<crate::street_detail::ShopWall> {
        let mut walls = Vec::new();
        let year = source.grid.spec.snapshot.date();
        if year < timefly_core::settlement::city::sign_language::SHOPFRONTS_FROM_CE {
            return walls;
        }
        let rect = self.key.rect();
        let edges = BlockEdges::of(gen_edges);
        let runs = crate::shop_runs::ShopRuns::round(basis, &self.survey.blocks, &rect, year);
        collect_mapped_shop_walls(
            &self.survey.chunks,
            &self.survey.streets,
            &edges,
            &runs,
            &mut walls,
        );
        collect_placed_shop_walls(
            &self.buildings,
            &self.survey.streets,
            &edges,
            &runs,
            &mut walls,
        );
        walls
    }

    /// Lays the shopfronts of one batch of walls, but for where tall buildings have their doors,
    /// and the awnings and signs after the last.
    fn step_shops(
        &mut self,
        source: &SettlementSource,
        basis: &timefly_core::region::frame::FrameBasis,
        mut fit: ShopFit,
    ) -> Stage {
        let rest = fit.walls.len().saturating_sub(BUILDINGS_PER_STEP);
        let mut pieces = Vec::new();
        crate::street_detail::place_shopfronts(
            &mut pieces,
            &PaintedGround(source),
            basis,
            &fit.walls.split_off(rest),
            &fit.poles,
            source.grid.spec.snapshot.date(),
        );
        crate::street_signs::canopies::clear_doors(&mut pieces, &fit.doors);
        pieces.retain(|front| !crate::troughs::hides(&fit.troughs, front));
        for piece in pieces {
            self.survey.lay_street_piece(piece);
        }
        if fit.walls.is_empty() {
            self.seat_signs(source, fit.doors, &fit.gen_edges, &fit.bare);
            Stage::Done
        } else {
            Stage::Shops(fit)
        }
    }

    /// Raises the chimneys of the houses, now that all stand as they will.
    fn raise_chimneys(&mut self, source: &SettlementSource) {
        let rect = self.key.rect();
        let middle = DVec2::from(rect.min_m) + rect.size_m / 2.0;
        if let Some(raising) = crate::chimneys::Raising::at(source, middle) {
            for b in &mut self.buildings {
                b.chimney = raising.of_placed(b);
            }
        }
    }

    /// Lays the awnings over tall buildings' `doors`, the street and highway signs
    /// ([`crate::street_signs`]), the mailboxes and bins near the corners, those of blocks with a
    /// `bare` side too, the hydrants along the kerbs, the climbers up the walls of houses
    /// ([`crate::climbers`]), and the street trees between them all.
    fn seat_signs(
        &mut self,
        source: &SettlementSource,
        doors: Vec<crate::street_signs::canopies::Canopy>,
        gen_edges: &[BlockEdge],
        bare: &[BlockEdge],
    ) {
        use crate::street_detail::{bike_racks, street_bins};
        self.raise_chimneys(source);
        let ground = PaintedGround(source);
        bike_racks::clear(&mut self.survey, source.rails.as_deref(), &ground, &doors);
        for door in doors {
            self.survey
                .lay_street_piece(crate::street_detail::Piece::Canopy(door));
        }
        let crossings = self.survey.crossings.clone();
        crate::street_signs::seat::put_up(&mut self.survey, &self.buildings, source, &ground);
        let rect = self.key.rect();
        self.billboards =
            crate::billboards::hang(&self.survey, &self.buildings, source, &rect, &ground);
        street_bins::put_out(
            &mut self.survey,
            &crossings,
            bare,
            &self.buildings,
            rect,
            source,
            &ground,
        );
        crate::street_detail::hydrants::put_out(&mut self.survey, source, &rect);
        crate::street_detail::dumpsters::put_out(
            &mut self.survey,
            gen_edges,
            (&self.buildings, &self.courts),
            &|p| rect.contains(p.x, p.y),
            source,
            &ground,
        );
        crate::climbers::grow(&mut self.survey, &self.buildings, source, &ground);
        crate::street_trees::plant(
            &mut self.survey,
            (&self.buildings, &self.courts),
            gen_edges,
            source,
            &rect,
        );
    }
}

fn collect_pole_tops(
    chunks: &timefly_core::cell_map::CellMap<(i32, i32), crate::survey::Chunk>,
) -> Vec<Vec3> {
    let mut poles = Vec::new();
    for chunk in chunks.values() {
        for piece in &chunk.street {
            if let crate::street_detail::Piece::UtilityPole { at, height, .. } = piece {
                poles.push(*at + Vec3::Y * (*height - 0.5));
            }
        }
    }
    poles
}

/// The sides of the generated blocks along streets with pavements, and of those along streets
/// with none.
fn collect_gen_block_edges(
    sites: &[(Site, Layout)],
    survey: &crate::survey::Survey,
    basis: &timefly_core::region::frame::FrameBasis,
) -> (Vec<BlockEdge>, Vec<BlockEdge>) {
    use timefly_core::settlement::city::Surface;
    let (mut paved, mut bare) = (Vec::new(), Vec::new());
    for (site, laid) in sites {
        let SiteOrigin::Fabric(d) = site.origin else {
            continue;
        };
        let Some(carry) = SiteCarry::new(basis, site) else {
            continue;
        };
        if !laid.street_blocks.is_empty() {
            for block in &laid.street_blocks {
                push_block_edges(block, &carry, basis, &mut paved);
            }
            continue;
        }
        let urban_style = matches!(
            site.style,
            Style::Castrum
                | Style::Hippodamian
                | Style::Tell
                | Style::Wards
                | Style::Medina
                | Style::Medieval
                | Style::Lagoon
                | Style::TempleTown
                | Style::Machi
                | Style::Colonial
                | Style::Modern
                | Style::Metro
                | Style::Grid
                | Style::Plain
        );
        if urban_style && !d.homesteads && d.main != Surface::Garden {
            push_mass_block_edges(
                d,
                site.style,
                &laid.masses,
                survey,
                &carry,
                basis,
                &mut bare,
            );
        }
    }
    (paved, bare)
}

fn push_mass_block_edges(
    d: timefly_core::settlement::city::fabric::District,
    style: Style,
    masses: &[Building],
    survey: &crate::survey::Survey,
    carry: &SiteCarry,
    basis: &timefly_core::region::frame::FrameBasis,
    out_edges: &mut Vec<(DVec2, DVec2, DVec2, f64)>,
) {
    let g = timefly_core::settlement::city::fabric::grain(style);
    let edge = d.side_m() / 2.0 - g.main_m / 2.0 - g.street_m / 2.0;
    let (s, c) = f64::from(d.turn).sin_cos();
    for mass in masses {
        let Some((x, z)) = carry.point(basis, mass.footprint.centre) else {
            continue;
        };
        let outer = timefly_core::settlement::layout::OrientedRect {
            centre: [x, z],
            half: mass.footprint.half,
            yaw: mass.footprint.yaw + carry.turn,
        };
        if survey.ground.overlaps(&outer)
            || survey.lanes.overlaps(&outer)
            || survey.blocks.overlaps(&outer)
        {
            continue;
        }
        let site_corners = mass.footprint.corners();
        let corners = site_corners.map(|q| carry.point(basis, q).map(|(x, z)| DVec2::new(x, z)));
        let [Some(c0), Some(c1), Some(c2), Some(c3)] = corners else {
            continue;
        };
        let pts = [c0, c1, c2, c3];
        let centre = (c0 + c1 + c2 + c3) * 0.25;
        for k in 0..4 {
            let (a, b) = (pts[k], pts[(k + 1) % 4]);
            let Some(axis) = (b - a).try_normalize() else {
                continue;
            };
            let mut out = axis.perp();
            if out.dot((a + b) * 0.5 - centre) < 0.0 {
                out = -out;
            }
            let (sa, sb) = (site_corners[k], site_corners[(k + 1) % 4]);
            let (mx, mz) = ((sa[0] + sb[0]) * 0.5, (sa[1] + sb[1]) * 0.5);
            let (u, v) = (mx * c - mz * s, mx * s + mz * c);
            let sw = if u.abs().max(v.abs()) >= edge {
                2.4
            } else {
                1.4
            };
            out_edges.push((a, b, out, sw));
        }
    }
}

fn push_block_edges(
    block: &timefly_core::settlement::city::StreetBlock,
    carry: &SiteCarry,
    basis: &timefly_core::region::frame::FrameBasis,
    out_edges: &mut Vec<(DVec2, DVec2, DVec2, f64)>,
) {
    let corners = block
        .rect
        .corners()
        .map(|q| carry.point(basis, q).map(|(x, z)| DVec2::new(x, z)));
    if let [Some(c0), Some(c1), Some(c2), Some(c3)] = corners {
        push_outlined_block([c0, c1, c2, c3], block.sidewalk_m, out_edges);
    }
}

/// The sides of the block with corners `pts` that have a pavement.
fn push_outlined_block(pts: [DVec2; 4], sidewalk_m: [f32; 4], out_edges: &mut Vec<BlockEdge>) {
    let centre = pts.iter().sum::<DVec2>() * 0.25;
    for (k, &sw) in sidewalk_m.iter().enumerate() {
        if sw <= 0.0 {
            continue;
        }
        let (a, b) = (pts[k], pts[(k + 1) % 4]);
        let Some(axis) = (b - a).try_normalize() else {
            continue;
        };
        let mut out = axis.perp();
        if out.dot((a + b) * 0.5 - centre) < 0.0 {
            out = -out;
        }
        out_edges.push((a, b, out, f64::from(sw)));
    }
}

/// The sides of the generated blocks by where they lie. A big city's tile has tens of thousands
/// of them and as many walls.
struct BlockEdges<'a> {
    edges: &'a [BlockEdge],
    cells: timefly_core::cell_map::CellMap<(i32, i32), Vec<u32>>,
}

impl<'a> BlockEdges<'a> {
    /// How far (m) from a side the middle of a wall that stands on it may be.
    const REACH_M: f64 = 2.5;
    const CELL_M: f64 = 32.0;

    fn of(edges: &'a [BlockEdge]) -> Self {
        let mut cells = timefly_core::cell_map::CellMap::<_, Vec<u32>>::default();
        for (i, (a, b, ..)) in (0..).zip(edges) {
            let lo = Self::cell(a.min(*b) - Self::REACH_M);
            let hi = Self::cell(a.max(*b) + Self::REACH_M);
            for x in lo.0..=hi.0 {
                for z in lo.1..=hi.1 {
                    cells.entry((x, z)).or_default().push(i);
                }
            }
        }
        Self { edges, cells }
    }

    fn cell(p: DVec2) -> (i32, i32) {
        let cell = (p / Self::CELL_M).floor().as_ivec2();
        (cell.x, cell.y)
    }

    /// The sides that may be within reach of `p`, in the order they were laid.
    fn beside(&self, p: DVec2) -> impl Iterator<Item = BlockEdge> {
        let found = self.cells.get(&Self::cell(p)).into_iter().flatten();
        timefly_core::lookup::examined("block sides beside", found).map(|&i| self.edges[i as usize])
    }
}

fn collect_mapped_shop_walls(
    chunks: &timefly_core::cell_map::CellMap<(i32, i32), crate::survey::Chunk>,
    streets: &crate::frontages::StreetFrontages,
    edges: &BlockEdges,
    runs: &crate::shop_runs::ShopRuns,
    walls: &mut Vec<crate::street_detail::ShopWall>,
) {
    for chunk in chunks.values() {
        for solid in &chunk.buildings {
            let Some((ring, ground_m, top)) = solid.streetfront_outline() else {
                continue;
            };
            let area: f64 = (0..ring.len())
                .map(|i| {
                    let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                    p.x * q.y - q.x * p.y
                })
                .sum();
            let sign = if area >= 0.0 { 1.0 } else { -1.0 };
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if a.distance(b) < 4.5 {
                    continue;
                }
                let Some(axis) = (b - a).try_normalize() else {
                    continue;
                };
                let out = DVec2::new(axis.y * sign, -axis.x * sign);
                let wall = crate::street_detail::ShopWall {
                    a,
                    b,
                    out,
                    base_y: ground_m,
                    height: top,
                    commercial_chance: 1.0,
                    sidewalk_m: 0.0,
                };
                walls.extend(shop_parts(wall, streets, edges, runs, false));
            }
        }
    }
}

fn collect_placed_shop_walls(
    buildings: &[PlacedBuilding],
    streets: &crate::frontages::StreetFrontages,
    edges: &BlockEdges,
    runs: &crate::shop_runs::ShopRuns,
    walls: &mut Vec<crate::street_detail::ShopWall>,
) {
    for placed in buildings {
        let eligible = matches!(
            placed.band,
            Band::CityHouse | Band::BesideWall | Band::StreetRow | Band::Mapped
        ) && placed.building.height_m >= 3.4
            && !city_landmark(&placed.building)
            && !timefly_core::settlement::architecture::Design::from_form(placed.building.form)
                .is_some_and(timefly_core::settlement::architecture::Design::is_rowhouse);
        // A surveyed tower's foot has shops only where they are mapped.
        let tower = placed.band == Band::Mapped
            && placed.building.form == timefly_core::settlement::layout::FORM_STEPPED;
        if !eligible && !tower {
            continue;
        }
        let c = placed.building.footprint.corners().map(DVec2::from);
        let centre = DVec2::from(placed.building.footprint.centre);
        for k in 0..4 {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let mid = (a + b) * 0.5;
            if a.distance(b) < 4.5 {
                continue;
            }
            let Some(axis) = (b - a).try_normalize() else {
                continue;
            };
            let mut out = axis.perp();
            if out.dot(mid - centre) < 0.0 {
                out = -out;
            }
            let wall = crate::street_detail::ShopWall {
                a,
                b,
                out,
                base_y: placed.ground_m + BUILDING_EMBED_M,
                height: placed.building.height_m,
                commercial_chance: 1.0,
                sidewalk_m: 0.0,
            };
            walls.extend(shop_parts(wall, streets, edges, runs, tower));
        }
    }
}

/// Estimates available sidewalk clearance (m) in front of a recorded shopping wall segment,
/// defaulting to `3.5 m` when the avenue centreline lies beyond `24 m`.
fn recorded_sidewalk_m(
    a: DVec2,
    b: DVec2,
    out: DVec2,
    streets: &crate::frontages::StreetFrontages,
) -> f32 {
    let Some(axis) = (b - a).try_normalize() else {
        return 3.5;
    };
    let mid = (a + b) * 0.5;
    let mut best: Option<(f64, f32)> = None;
    for (sa, sb, half) in streets.beside(mid, 24.0) {
        let Some(saxis) = (sb - sa).try_normalize() else {
            continue;
        };
        if saxis.dot(axis).abs() < 0.85 {
            continue;
        }
        let len = sa.distance(sb);
        let along = (mid - sa).dot(saxis).clamp(0.0, len);
        let to_street = (sa + saxis * along) - mid;
        if to_street.dot(out) <= 0.0 {
            continue;
        }
        let dist = to_street.length();
        if best.is_none_or(|(d, _)| dist < d) {
            best = Some((dist, (dist - half).max(0.0) as f32));
        }
    }
    best.map_or(3.5, |(_, sw)| sw)
}

/// The parts of `wall` where shops may stand: where the city's shops are mapped, those along its
/// shopping streets; elsewhere, unless `mapped_only`, the whole of a wall that faces a street.
fn shop_parts(
    wall: crate::street_detail::ShopWall,
    streets: &crate::frontages::StreetFrontages,
    edges: &BlockEdges,
    runs: &crate::shop_runs::ShopRuns,
    mapped_only: bool,
) -> Vec<crate::street_detail::ShopWall> {
    use crate::street_detail::ShopWall;
    if let Some(parts) = runs.on(wall.a, wall.b, wall.out) {
        return parts
            .into_iter()
            .map(|(a, b)| ShopWall {
                a,
                b,
                sidewalk_m: recorded_sidewalk_m(a, b, wall.out, streets),
                ..wall
            })
            .collect();
    }
    let guess = || {
        let axis = (wall.b - wall.a).normalize();
        let mid = (wall.a + wall.b) * 0.5;
        match_shop_edge(mid, axis, wall.out, streets, edges)
    };
    let hit = if mapped_only { None } else { guess() };
    hit.map(|(commercial_chance, sidewalk_m)| ShopWall {
        commercial_chance,
        sidewalk_m,
        ..wall
    })
    .into_iter()
    .collect()
}

/// Returns `(commercial_chance, sidewalk_m)` for a building wall edge if it faces a mapped
/// street or generated block sidewalk with at least `0.8 m` clearance from the carriageway.
fn match_shop_edge(
    mid: DVec2,
    axis: DVec2,
    out: DVec2,
    streets: &crate::frontages::StreetFrontages,
    edges: &BlockEdges,
) -> Option<(f64, f32)> {
    let mut best: Option<(f64, f64, f32)> = None;
    for (a, b, half) in streets.beside(mid, 12.0) {
        let Some(sa) = (b - a).try_normalize() else {
            continue;
        };
        if sa.dot(axis).abs() < 0.85 {
            continue;
        }
        let len = a.distance(b);
        let along = (mid - a).dot(sa);
        if along < -1.0 || along > len + 1.0 {
            continue;
        }
        let to_street = (a + sa * along.clamp(0.0, len)) - mid;
        let dist = to_street.length();
        let clearance = dist - half;
        if (0.8..=7.0).contains(&clearance) && to_street.dot(out) > 0.0 {
            let chance = if half >= 3.5 { 0.80 } else { 0.50 };
            if best.is_none_or(|(d, _, _)| dist < d) {
                best = Some((dist, chance, clearance as f32));
            }
        }
    }
    if let Some((_, chance, sw)) = best {
        return Some((chance, sw));
    }
    for (a, b, edge_out, sw) in edges.beside(mid) {
        let Some(ea) = (b - a).try_normalize() else {
            continue;
        };
        if ea.dot(axis).abs() < 0.85 || edge_out.dot(out) < 0.85 {
            continue;
        }
        let len = a.distance(b);
        let along = (mid - a).dot(ea);
        if along < -1.0 || along > len + 1.0 {
            continue;
        }
        let proj = a + ea * along.clamp(0.0, len);
        if mid.distance(proj) <= BlockEdges::REACH_M {
            let inset = (proj - mid).dot(edge_out);
            let avail = (sw + inset).clamp(0.0, 7.0) as f32;
            let chance = if sw >= 2.2 { 0.80 } else { 0.50 };
            return Some((chance, avail));
        }
    }
    None
}

/// The animals to climb on in playground `p` (region-local), and its sprinkler.
fn extras(
    source: &SettlementSource,
    basis: &timefly_core::region::frame::FrameBasis,
    p: &Playground,
) -> (
    Vec<timefly_core::settlement::city::play_statues::Animal>,
    Option<timefly_core::settlement::city::spray_showers::Sprinkler>,
) {
    use timefly_core::settlement::city::{play_statues::statues, spray_showers::sprinkler};
    let [x, z] = p.park.centre;
    let geo = render_to_geo(basis.local_to_dir(x, z));
    let year = source.grid.spec.snapshot.year().into();
    (statues(geo, year, p.seed), sprinkler(basis, p, year))
}

impl TileJob {
    /// Stands the region's mapped playgrounds whose centres lie in this tile, where the
    /// middle of each is clear of the mapped buildings, railways, landmarks and water, and keeps
    /// every generated house and road off the parks of those in and near it (Paris's and Tokyo's
    /// first renders had generated houses standing on mapped play areas).
    fn seat_mapped_playgrounds(&mut self, source: &SettlementSource) {
        let tile = self.key.rect();
        let [x0, z0] = tile.min_m;
        let (x1, z1) = (x0 + SETTLEMENT_TILE_M, z0 + SETTLEMENT_TILE_M);
        let basis = source.grid.spec.frame().basis();
        for p in source.mapped_playgrounds() {
            let [x, z] = p.park.centre;
            let reach = MAPPED_PLAYGROUND_KEEP_OFF_M + p.park.half[0].hypot(p.park.half[1]);
            if x < x0 - reach || x > x1 + reach || z < z0 - reach || z > z1 + reach {
                continue;
            }
            let [a, b, c, d] = p.park.corners().map(DVec2::from);
            let ground = Arc::make_mut(&mut self.survey.generated_only);
            ground.insert([a, b, c]);
            ground.insert([a, c, d]);
            if !tile.contains(x, z) {
                continue;
            }
            let core = timefly_core::settlement::layout::OrientedRect {
                half: p.park.half.map(|h| h * MAPPED_PLAYGROUND_CORE),
                ..p.park
            };
            let axis = DVec2::new(core.yaw.cos(), -core.yaw.sin());
            if self.survey.blocks.overlaps(&core)
                || source
                    .rails
                    .as_ref()
                    .is_some_and(|rails| rails.overlaps_footprint(core.centre, core.half, core.yaw))
                || source.works.reserved(x, z)
                || source
                    .works
                    .overlaps_landmark(DVec2::new(x, z), axis, DVec2::from(core.half))
                || timefly_core::settlement::sites::drawn_water(&source.grid, x, z).is_some()
            {
                continue;
            }
            let Some(p) = clear_of_paths(p, &self.survey.paths) else {
                continue;
            };
            let blocks = &self.survey.blocks;
            let (statues, sprinkler) = extras(source, &basis, &p);
            let placed = crate::playgrounds::PlacedPlayground::new(p, |x, z| {
                drawn_ground_m(&source.grid, &source.settings, x, z, 0)
            })
            .with(statues, sprinkler)
            .with_tree_clearance(|tx, tz| {
                !blocks.overlaps(&timefly_core::settlement::layout::OrientedRect {
                    centre: [tx, tz],
                    half: [3.0, 3.0],
                    yaw: 0.0,
                })
            });
            self.playgrounds.push(placed);
            self.mapped_playgrounds.push(p);
        }
    }

    /// Paints the region's mapped grounds whose centres lie in this tile, where the middle of
    /// each is clear of the railways, landmarks and water (a stadium's pitch is its landmark's,
    /// but a ball field in Central Park is marked out on the park's lawn),
    /// and keeps every generated house and road off those in and near it. The mapped buildings
    /// may stand on them: a multi-storey car park is mapped as both.
    fn seat_mapped_grounds(&mut self, source: &SettlementSource) {
        self.seat_mapped_grounds_where(source, |_| true);
    }

    /// [`Self::seat_mapped_grounds`], only the grounds `keep` says.
    fn seat_mapped_grounds_where(
        &mut self,
        source: &SettlementSource,
        keep: impl Fn(&Ground) -> bool,
    ) {
        let tile = self.key.rect();
        let [x0, z0] = tile.min_m;
        let (x1, z1) = (x0 + SETTLEMENT_TILE_M, z0 + SETTLEMENT_TILE_M);
        for g in source.mapped_grounds().iter().filter(|g| keep(g)) {
            let [x, z] = g.rect.centre;
            let reach = MAPPED_PLAYGROUND_KEEP_OFF_M + g.rect.half[0].hypot(g.rect.half[1]);
            if x < x0 - reach || x > x1 + reach || z < z0 - reach || z > z1 + reach {
                continue;
            }
            let [a, b, c, d] = g.rect.corners().map(DVec2::from);
            // A cemetery keeps generated houses off but not its trees.
            let ground = Arc::make_mut(
                if g.surface == timefly_core::settlement::city::Surface::Graves {
                    &mut self.survey.planted_only
                } else {
                    &mut self.survey.generated_only
                },
            );
            ground.insert([a, b, c]);
            ground.insert([a, c, d]);
            if !tile.contains(x, z) {
                continue;
            }
            let core = timefly_core::settlement::layout::OrientedRect {
                half: g.rect.half.map(|h| h * MAPPED_PLAYGROUND_CORE),
                ..g.rect
            };
            let axis = DVec2::new(core.yaw.cos(), -core.yaw.sin());
            let (at, half) = (DVec2::new(x, z), DVec2::from(core.half));
            // Of a park's pitches only the ball fields and the courts are painted: the plain ones
            // overlap them.
            let on_lawn = g.marks.is_some() && source.works.on_park_lawn(at, axis, half);
            // A church stands in its own churchyard: the graves go round it.
            let churchyard = g.surface == timefly_core::settlement::city::Surface::Graves
                && source.works.stands_in(at, axis, g.rect.half.into());
            let taken = !(on_lawn || churchyard)
                && (source.works.reserved(x, z) || source.works.overlaps_landmark(at, axis, half));
            if taken
                || source
                    .rails
                    .as_ref()
                    .is_some_and(|rails| rails.overlaps_footprint(core.centre, core.half, core.yaw))
                || timefly_core::settlement::sites::drawn_water(&source.grid, x, z).is_some()
            {
                continue;
            }
            self.mapped_grounds.push(*g);
            self.stand_courts(source, g, &core);
            self.lay_diamond(g);
            // A city core's plaza (a mapped car park, `mapped_grounds::Kind::Plaza`) has its
            // trees and benches, unless a mapped building stands on it (a multi-storey car park).
            if g.surface == timefly_core::settlement::city::Surface::Plaza
                && !self.survey.blocks.overlaps(&core)
            {
                let plaza = timefly_core::settlement::city::playgrounds::Playground {
                    park: g.rect,
                    lawn_m: 0.0,
                    era: timefly_core::settlement::city::playgrounds::Era::Plaza,
                    seed: plaza_seed(g.rect.centre),
                };
                self.playgrounds
                    .push(crate::playgrounds::PlacedPlayground::new(plaza, |x, z| {
                        drawn_ground_m(&source.grid, &source.settings, x, z, 0)
                    }));
            }
        }
    }

    /// Keeps `g` as a ball field to play on, if it is one, unless a building of the survey stands
    /// on its middle or it is another's double.
    fn lay_diamond(&mut self, g: &Ground) {
        let Some(diamond) = crate::baseball::Diamond::new(g) else {
            return;
        };
        let middle = OrientedRect {
            half: g.rect.half.map(|h| h * MAPPED_PLAYGROUND_CORE),
            ..g.rect
        };
        let double =
            |d: &crate::baseball::Diamond| d.home.distance(diamond.home) < DIAMONDS_APART_M;
        if !self.survey.blocks.overlaps_outline(&middle) && !self.diamonds.iter().any(double) {
            self.diamonds.push(diamond);
        }
    }

    /// Stands the nets, hoops, walls and fences of `g`'s courts, if it has any, unless a mapped
    /// building stands on their `core` (a covered court, a stadium's).
    fn stand_courts(&mut self, source: &SettlementSource, g: &Ground, core: &OrientedRect) {
        let Some(Marks::Courts(courts)) = g.marks else {
            return;
        };
        let blocks = &self.survey.blocks;
        let mut middle = *core;
        if courts.layout.water_m().is_some() {
            // Changing rooms are often mapped, or drawn, a little over the edge.
            middle.half = middle.half.map(|h| h * MAPPED_PLAYGROUND_CORE);
        }
        if blocks.overlaps_outline(&middle) || !dug_out(source, g.rect, courts) {
            return;
        }
        let reach = |r: &OrientedRect| r.half[0].hypot(r.half[1]);
        let near: Vec<&OrientedRect> = source
            .mapped_grounds()
            .iter()
            // Two fenced blocks side by side share the ground between them, as a park's rows of
            // tennis courts do. An unfenced one is outside the other's fence.
            .filter(|o| matches!(o.marks, Some(Marks::Courts(c)) if c.has_fence()))
            .filter(|o| o.rect != g.rect)
            .map(|o| &o.rect)
            .filter(|r| {
                let apart = DVec2::from(r.centre).distance(g.rect.centre.into());
                apart < reach(r) + reach(&g.rect) + 2.0
            })
            .collect();
        self.courts.push(crate::courts::PlacedCourts::new(
            g.rect,
            courts,
            |x, z| drawn_ground_m(&source.grid, &source.settings, x, z, 0),
            |x, z| {
                near.iter().any(|r| r.contains(x, z, 0.0))
                    || blocks.overlaps_outline(&OrientedRect {
                        centre: [x, z],
                        half: [0.5; 2],
                        yaw: g.rect.yaw,
                    })
            },
        ));
    }

    fn step_modern(&mut self, source: &SettlementSource) {
        let basis = source.grid.spec.frame().basis();
        if self.modern_coverage.is_none() {
            self.modern_coverage = Some(self.inputs.modern_coverage(&basis));
        }
        let skyline = source.mapped_skyline.read().unwrap();
        let kit = source.kits.kits.for_family("metro");
        let survey = &mut self.survey;
        let placed_ground = &mut self.placed_modern_ground;
        let surveyed_roofs = &mut self.surveyed_roofs;
        self.inputs
            .step_modern(&basis, self.key, |mut b, owns, part, base, pad, tank| {
                trim_to_street(&source.works, &mut b.footprint);
                let f = &b.footprint;
                if source.works.in_ruins(f.centre.into()) {
                    return;
                }
                let corners = f.corners().map(DVec2::from);
                let lo = corners.into_iter().fold(DVec2::INFINITY, DVec2::min);
                let hi = corners.into_iter().fold(DVec2::NEG_INFINITY, DVec2::max);
                if crate::wind::is_a_mills(survey, lo, hi) {
                    return;
                }
                if base == 0. {
                    // As with OHM, even across tile edges, reserve the measured outline
                    // and support short enclosed gaps. Elevated decks leave ground open.
                    Arc::make_mut(&mut survey.blocks).insert_outline(&corners);
                    surveyed_roofs.insert(f);
                }
                // A church stands in place of the plain blocks that a skyline plan has there.
                let church = is_church(&b);
                if !owns && (!(part || church) || base > 0. || skyline.roofs.is_empty()) {
                    return;
                }
                if base == 0. && !part {
                    let core = timefly_core::settlement::layout::OrientedRect {
                        half: f.half.map(|h| h * 0.7),
                        ..*f
                    };
                    if placed_ground.overlaps(&core) {
                        return;
                    }
                }
                let Some(prior) = prior_roof(&skyline.roofs, f, part, church, base) else {
                    return;
                };
                let [x, z] = f.centre;
                let hits_viaduct = hits_viaduct(survey, f, base, b.height_m);
                let hits_rail = base < 6.0
                    && source
                        .rails
                        .as_ref()
                        .is_some_and(|r| r.overlaps_footprint(f.centre, f.half, f.yaw));
                if (!owns && prior.is_none())
                    || hits_viaduct
                    || hits_rail
                    || !church && prior.is_some_and(|h| h >= b.height_m)
                    || std::iter::once(f.centre).chain(f.corners()).any(|[x, z]| {
                        timefly_core::settlement::sites::washes_over(&source.grid, x, z)
                            && !survey.shore.near(x, z, 0.)
                    })
                {
                    return;
                }
                if base > 0. {
                    if !owns {
                        return;
                    }
                    self.pending_modern_elevated.push(PendingElevated {
                        building: b,
                        base,
                        prior,
                        pad,
                        tank,
                    });
                    return;
                }
                let (host_kit, host_style) =
                    modern_host_style(source, &basis, kit, b.material, x, z);
                let placement = Placement {
                    city: false,
                    kit: host_kit,
                    style: host_style,
                    grain: timefly_core::settlement::city::fabric::grain(host_style),
                    urban: true,
                    carthage: false,
                    platform_top_m: None,
                    climate: climate_at(
                        &source.grid,
                        source.grid.spec.snapshot,
                        x,
                        z,
                        building_seed(&b),
                    ),
                };
                let host_height_m = b.height_m;
                let Some(mut placed) =
                    placement.seat(source, survey, &skyline.roofs, b, Band::Mapped)
                else {
                    return;
                };
                let [a, b, c, d] = corners;
                let top_world = placed.ground_m + placed.building.height_m;
                self.placed_modern_tops.insert_with([a, b, c], top_world);
                self.placed_modern_tops.insert_with([a, c, d], top_world);
                if let Some(cleared) = prior.and_then(|_| displaced_ground(f, church)) {
                    // Only a substantial part that passed the same water, OHM and landmark
                    // checks as its owner may displace a neighbouring proxy.
                    let [a, b, c, d] = cleared.corners().map(DVec2::from);
                    self.replacements.insert([a, b, c]);
                    self.replacements.insert([a, c, d]);
                }
                if !owns {
                    return;
                }
                // Keep podiums, annexes and stacked parts intact.
                if !part {
                    placed.style_mapped_house(source, survey);
                    placed_ground.insert([a, b, c]);
                    placed_ground.insert([a, c, d]);
                }
                let ground = Arc::make_mut(&mut survey.generated_only);
                ground.insert([a, b, c]);
                ground.insert([a, c, d]);
                if host_style == Style::Lagoon {
                    survey.pave_round(corners);
                }
                survey.paint_mapped_roof(corners, placed.roof_mean(source.kits.family(host_kit)));
                let attachments = seat_roof_attachments(&placed, host_height_m, pad, tank);
                self.buildings.push(placed);
                self.buildings.extend(attachments);
            });
    }

    /// Seats deferred `base > 0` modern building parts in ascending elevation order, verifying
    /// each part sits on a surviving lower building/roof and embedding it slightly to avoid gaps.
    fn seat_pending_modern_elevated(&mut self, source: &SettlementSource) {
        if self.pending_modern_elevated.is_empty() {
            return;
        }
        let mut pending = std::mem::take(&mut self.pending_modern_elevated);
        pending.sort_by(|a, b| a.base.total_cmp(&b.base));
        let skyline = source.mapped_skyline.read().unwrap();
        let kit = source.kits.kits.for_family("metro");
        for item in pending {
            let PendingElevated {
                building: b,
                base,
                prior,
                pad,
                tank,
            } = item;
            let f = &b.footprint;
            let corners = f.corners().map(DVec2::from);
            let [x, z] = f.centre;
            let host_height_m = b.height_m;
            let placement = Placement {
                city: false,
                kit,
                style: Style::Metro,
                grain: timefly_core::settlement::city::fabric::grain(Style::Metro),
                urban: true,
                carthage: false,
                platform_top_m: None,
                climate: climate_at(
                    &source.grid,
                    source.grid.spec.snapshot,
                    x,
                    z,
                    building_seed(&b),
                ),
            };
            let Some(mut placed) =
                placement.seat(source, &self.survey, &skyline.roofs, b, Band::Mapped)
            else {
                continue;
            };
            let ground_ref = placed.ground_m + BUILDING_EMBED_M;
            let placed_support = std::iter::once(f.centre)
                .chain(f.corners())
                .filter_map(|[cx, cz]| self.placed_modern_tops.height_near(cx, cz, 1.0))
                .reduce(f32::max);
            let prior_support = prior.map(|h| ground_ref + h);
            let Some(support_y) = (match (placed_support, prior_support) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            }) else {
                // No ground-level, lower-tier, or skyline roof host survived beneath this part.
                continue;
            };
            let bottom = base.max(prior.unwrap_or_default());
            let base_world = ground_ref + bottom;
            let top_world = placed.ground_m + placed.building.height_m;
            // Reject orphan parts whose base floats well above the highest supporting roof.
            if base_world > support_y + 2.0 || top_world <= base_world + 0.5 {
                continue;
            }
            let seated_base = base_world.min(support_y);
            placed.ground_m = seated_base;
            placed.platform_base_m = None;
            placed.building.height_m = (top_world - seated_base).max(0.5);
            // Elevated rooftop parts should never grow climbing vines starting in mid-air.
            placed.temperate = false;
            let [a, b, c, d] = corners;
            self.placed_modern_tops.insert_with([a, b, c], top_world);
            self.placed_modern_tops.insert_with([a, c, d], top_world);
            let attachments = seat_roof_attachments(&placed, host_height_m, pad, tank);
            self.buildings.push(placed);
            self.buildings.extend(attachments);
        }
    }

    /// The placed tile (all of it once [`TileJob::step`] has said it is done).
    pub fn finish(mut self) -> TileLayout {
        // Street bearings are needed only while laying out the tile; reservations persist.
        self.placed_modern_tops = Default::default();
        self.pending_modern_elevated.clear();
        self.survey.finish_roof_paint();
        self.survey.streets = Default::default();
        self.survey.shore = Default::default();
        self.survey.viaduct_levels = Default::default();
        self.survey.paths = Default::default();
        self.survey.mills = Default::default();
        self.survey.planted_only = Default::default();
        self.survey.wayleaves = Default::default();
        self.survey.pier_decks = Default::default();
        self.survey.factory_zones.clear_boundary();
        let rect = self.key.rect();
        let lo = DVec2::from(rect.min_m) - 64.0;
        let hi = DVec2::from(rect.min_m) + rect.size_m + 64.0;
        for ground in [
            &mut self.survey.ground,
            &mut self.survey.lanes,
            &mut self.survey.generated_only,
            &mut self.survey.factory_zones.area,
            &mut self.survey.decks,
        ] {
            if !ground.is_empty() {
                Arc::make_mut(ground).compact_to_rect(lo, hi);
            }
        }
        TileLayout {
            survey: self.survey,
            sites: self.sites,
            buildings: self.buildings,
            playgrounds: self.playgrounds,
            mapped_playgrounds: self.mapped_playgrounds,
            mapped_grounds: self.mapped_grounds,
            courts: self.courts,
            diamonds: self.diamonds,
            billboards: self.billboards,
            oil_pads: self.oil_pads,
        }
    }
}

/// Whether the ground under a pool on `rect` is dug out for its water: by the shore, or beside a
/// landmark, it may not be. True of courts.
fn dug_out(source: &SettlementSource, rect: OrientedRect, courts: Courts) -> bool {
    let Some(deep) = courts.layout.water_m() else {
        return true;
    };
    let ground = |[x, z]: [f64; 2]| drawn_ground_m(&source.grid, &source.settings, x, z, 0);
    let floor = f64::from(ground(rect.centre)) + deep;
    (rect.corners().into_iter()).all(|c| f64::from(ground(c)) > floor)
}

/// A city's buildings on its citadel mound stand on the mound's top.
fn stand_on_mounds(site_buildings: &mut [PlacedBuilding]) {
    let mounds: Vec<(Building, f32)> = site_buildings
        .iter()
        .filter(|p| p.building.form == FORM_MOUND)
        .map(|p| (p.building, p.ground_m + p.building.height_m))
        .collect();
    for placed in site_buildings.iter_mut() {
        if let Some(&(_, top)) = mounds
            .iter()
            .find(|(m, _)| harappan::stands_on(m, &placed.building))
        {
            placed.ground_m = top;
            placed.platform_base_m = None;
        }
    }
}

/// A kept reservation field's key ([`SettlementTiles::field_for`]): the corner tiles of the
/// settlement tiles it reads, and whether it carries the works.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FieldKey {
    pub k0: SettlementTileKey,
    pub k1: SettlementTileKey,
    pub works: bool,
}

impl FieldKey {
    /// Whether the field reads tile `key`.
    pub fn reads(&self, key: SettlementTileKey) -> bool {
        (self.k0.ix..=self.k1.ix).contains(&key.ix) && (self.k0.iz..=self.k1.iz).contains(&key.iz)
    }
}

/// The corner tiles of the settlement tiles whose sites can reach `rect` (within
/// [`SITE_REACH_M`] of it).
pub fn reaching_range(
    rect: timefly_core::vegetation::lattice::TileRect,
) -> (SettlementTileKey, SettlementTileKey) {
    let lo = DVec2::from(rect.min_m) - SITE_REACH_M;
    let hi = DVec2::from(rect.min_m) + rect.size_m + SITE_REACH_M;
    let (k0, k1) = (
        (lo / SETTLEMENT_TILE_M).floor(),
        (hi / SETTLEMENT_TILE_M).floor(),
    );
    (
        SettlementTileKey {
            ix: k0.x as i64,
            iz: k0.y as i64,
        },
        SettlementTileKey {
            ix: k1.x as i64,
            iz: k1.y as i64,
        },
    )
}

/// The tiles from corner `k0` to corner `k1`, inclusive.
pub fn tiles_in(
    k0: SettlementTileKey,
    k1: SettlementTileKey,
) -> impl Iterator<Item = SettlementTileKey> {
    (k0.iz..=k1.iz).flat_map(move |iz| (k0.ix..=k1.ix).map(move |ix| SettlementTileKey { ix, iz }))
}

/// The settlement tiles whose sites can reach `rect` (within [`SITE_REACH_M`] of it).
pub fn reaching_tiles(
    rect: timefly_core::vegetation::lattice::TileRect,
) -> impl Iterator<Item = SettlementTileKey> {
    let (k0, k1) = reaching_range(rect);
    tiles_in(k0, k1)
}

/// How far (m) from the paint's window centre the Great Wall's verge is cleared of fields
/// ([`paint_clearings`]).
pub const WALL_VERGE_RANGE_M: f64 = 4_000.0;
/// How far (m) from the paint's window centre a city district's paved ground is sent: past the
/// paint's own fade (`TOWN_NEAR_M` in `terrain.wesl`), where its houses give way to the
/// roofscape.
pub const PAVED_RANGE_M: f64 = 2_500.0;
/// The most wall verge runs handed to the paint (of its 1,024 clearings).
pub const MAX_WALL_VERGES: usize = 256;

/// What the clearings handed to the terrain were made from: the tiles' generation, the shown
/// tiles and the window's centre.
pub type ClearingSignature = (u64, Vec<SettlementTileKey>, [f64; 2]);

/// The paint's clearings along the wall near `centre` (region-local x, z): the ground within
/// [`timefly_core::works::WALL_RESERVE_M`] of the course, in straight runs, where the paint
/// would lay fields, out to [`WALL_VERGE_RANGE_M`] and at most [`MAX_WALL_VERGES`] runs, the
/// nearest kept, so the wall never crowds the villages' clearings out of the paint's budget.
pub fn wall_verges(
    works: &timefly_core::works::Works,
    grid: &RegionGrid,
    centre: [f64; 2],
) -> Vec<timefly_core::settlement::OrientedRect> {
    use timefly_core::vegetation::place::{NO_FIELDS_SHARE, farmland_share};
    let near = bevy_math::DVec2::from(centre);
    let farmed = |p: bevy_math::DVec2| farmland_share(grid, p.x, p.y) > NO_FIELDS_SHARE;
    let mut runs: Vec<_> = works
        .walls()
        .filter(|p| {
            let (lo, hi) = p.bounds(0.0);
            near.clamp(lo, hi).distance(near) < WALL_VERGE_RANGE_M
        })
        .flat_map(|p| p.verges(timefly_core::works::WALL_RESERVE_M))
        .filter(|a| {
            let along = a.axis * (a.half.x - timefly_core::works::WALL_RESERVE_M);
            [a.centre - along, a.centre, a.centre + along]
                .into_iter()
                .any(farmed)
        })
        .map(|a| (a.centre.distance(near), a))
        .filter(|(d, _)| *d < WALL_VERGE_RANGE_M)
        .collect();
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    runs.truncate(MAX_WALL_VERGES);
    runs.iter().map(|(_, a)| area_clearing(a)).collect()
}

/// The ground a landmark's pad takes in the paint: its cleared ground (the footprint unless the
/// entry clears less) and its shoulder. In a wild precinct the shoulder keeps the land's own
/// cover: cleared, it was a pale frame of grass round the model in dark forest.
pub fn landmark_clearing(
    l: &timefly_core::landmarks::Placed,
) -> timefly_core::settlement::OrientedRect {
    let shoulder = if l.wild_precinct() {
        0.0
    } else {
        l.entry.ground.shoulder_m
    };
    area_clearing(&timefly_core::landmarks::Area {
        centre: l.centre,
        axis: l.axis,
        half: l.clear_half() + shoulder,
    })
}

/// The smallest cleared spot (radius, m) a field of monuments clears in the paint: the great
/// temples' grounds carry no field, while the lesser ones' are too small to read and the paint's
/// rect budget is shared with the villages.
const PAINTED_SPOT_M: f64 = 20.0;

/// The ground a landmark takes in the paint: [`landmark_clearing`], or for a field of monuments
/// ([`timefly_core::landmarks::table::Footprint::spots_m`]) a square round each large spot.
pub fn landmark_clearings(
    l: &timefly_core::landmarks::Placed,
) -> Vec<timefly_core::settlement::OrientedRect> {
    // These meshes cover their own clearings. A surrounding rectangular
    // patch of grass would expose the footprint's corners beyond the rim.
    if matches!(
        l.stage.params,
        Params::Reflector(_) | Params::OpenPit(_) | Params::TerracedWater(_)
    ) {
        return Vec::new();
    }
    let Some(spots) = l.cleared_spots() else {
        return vec![landmark_clearing(l)];
    };
    spots
        .iter()
        .filter(|s| s[2] >= PAINTED_SPOT_M)
        .map(|&[a, c, r]| {
            area_clearing(&timefly_core::landmarks::Area {
                centre: l.point(a, c),
                axis: l.axis,
                half: bevy_math::DVec2::splat(r),
            })
        })
        .collect()
}

/// A region-frame rectangle (a precinct, or a pad widened by its shoulder) as a clearing.
pub fn area_clearing(a: &timefly_core::landmarks::Area) -> timefly_core::settlement::OrientedRect {
    timefly_core::settlement::OrientedRect {
        centre: a.centre.to_array(),
        half: a.half.to_array(),
        // `OrientedRect::to_local`'s first axis is the rectangle's length axis.
        yaw: (-a.axis.y).atan2(a.axis.x),
    }
}

/// The first stop that draws the mapped cemeteries (headstone rows and their trees) without
/// the present-day buildings: Tony, 2026-12-18, "cemeteries at 1950 and 1991", then "we should
/// cover 1929 too". The maps carry no founding year; most large cemeteries are a century old
/// or more (Green-Wood, 1838).
pub const MAPPED_CEMETERIES_FROM: CalendarYear = CalendarYear(1929);

/// Whether a region at `year` seats its mapped cemeteries on their own, before today (today's
/// come with every other mapped ground, after the present-day buildings).
pub fn past_cemeteries(year: CalendarYear) -> bool {
    year >= MAPPED_CEMETERIES_FROM && year != CalendarYear::PRESENT
}

/// The shares of a mapped playground's park tried, largest first, where a mapped path
/// crosses its play area ([`clear_of_paths`]).
pub const PATH_FREE_SCALES: [f64; 3] = [0.75, 0.6, 0.5];

/// The least half-width (m) of a mapped playground's play area moved off a path.
pub const PATH_FREE_MIN_HALF_M: f64 = 3.0;

/// Mapped playground `p` with its play area clear of the mapped `paths`: as mapped where none
/// crosses it, else the largest smaller park ([`PATH_FREE_SCALES`]) slid to the middle, an end
/// or a corner of the mapped one whose play area none crosses; none where paths cross them all
/// (Governors Island bug shot, 2026-12-18: a footpath ran corner to corner through a play
/// area, under its play tower; the maps draw some play areas over the paths through them).
pub fn clear_of_paths(p: &Playground, paths: &SurveyGround) -> Option<Playground> {
    if paths.is_empty() || !paths.overlaps(&p.pad()) {
        return Some(*p);
    }
    const SLIDES: [[f64; 2]; 9] = [
        [0., 0.],
        [-1., 0.],
        [1., 0.],
        [0., -1.],
        [0., 1.],
        [-1., -1.],
        [1., -1.],
        [-1., 1.],
        [1., 1.],
    ];
    PATH_FREE_SCALES
        .iter()
        .map(|s| p.park.half.map(|h| h * s))
        .take_while(|half| half[0].min(half[1]) - p.lawn_m >= PATH_FREE_MIN_HALF_M)
        .flat_map(|half| {
            SLIDES.iter().map(move |[i, j]| {
                let off = [
                    i * (p.park.half[0] - half[0]),
                    j * (p.park.half[1] - half[1]),
                ];
                Playground {
                    park: timefly_core::settlement::layout::OrientedRect {
                        centre: crate::playgrounds::at(&p.park, off),
                        half,
                        ..p.park
                    },
                    ..*p
                }
            })
        })
        .find(|q| !paths.overlaps(&q.pad()))
}

/// Whether the settlements wait for the rail reservations before placing: from the first
/// trains (the present's surveyed rights of way, the dated lines before it) and wherever a
/// landmark carries tracks, so generated buildings are never cached across a right of way
/// (renders, 2026-12-18: a 1950 hospital stood across Footscray's railway).
pub fn waits_for_rails(year: CalendarYear, landmark_carries_tracks: bool) -> bool {
    year >= timefly_core::transport::FIRST_TRAINS || landmark_carries_tracks
}

/// One batch of a suburb's infill; the water fit next once its layout is done.
fn step_infill(mut job: Box<crate::suburbs::Infill>) -> Stage {
    match job.step(BUILDINGS_PER_STEP / 4) {
        Some(layout) => Stage::Fit(job.site, Box::new(WaterFit::new(&job.site, layout))),
        None => Stage::Infill(job),
    }
}

/// A plaza's seed for its trees and benches, from its region-local centre (decimetres).
fn plaza_seed([x, z]: [f64; 2]) -> u32 {
    let h = ((x * 10.0).round() as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ ((z * 10.0).round() as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    (h ^ (h >> 32)) as u32
}

#[cfg(test)]
mod mapped_neighbour_tests {
    use super::*;
    use crate::test_support::{flat_source_at, road_obstacles};
    use std::collections::HashMap;

    /// Each tile job has its own clone of the region's source. Projecting a region's mapped
    /// grounds reads the whole table, so the clones must share the first one's work.
    #[test]
    fn a_sources_clones_share_its_mapped_places() {
        let source = flat_source_at(40.75, -73.98, 10.);
        let job = source.clone();
        assert!(!job.mapped_grounds().is_empty());
        assert!(!job.mapped_playgrounds().is_empty());
        assert!(std::ptr::eq(source.mapped_grounds(), job.mapped_grounds()));
        assert!(std::ptr::eq(
            source.mapped_playgrounds(),
            job.mapped_playgrounds()
        ));
    }

    /// No house that the game makes up crowds a stair of Paris's first line: they stood at both
    /// sides of some in 1900, and across the way to others. A mapped one stands where it did.
    #[test]
    fn made_up_houses_leave_the_ground_about_a_subway_stair_open() {
        use timefly_core::deep_time::CalendarYear;
        use timefly_core::settlement::{Building, OrientedRect};
        let year = CalendarYear(1900);
        let source = crate::test_support::flat_source_in(48.8575, 2.3514, 30., year);
        let basis = source.grid.spec.frame().basis();
        let stairs = timefly_core::transport::subway::openings(&basis, year, DVec2::ZERO, 1_000.0);
        assert!(stairs.len() > 4);
        let survey = crate::survey::Survey::default();
        let stands = |at: DVec2, along: DVec2, band| {
            let house = Building {
                footprint: OrientedRect {
                    centre: at.into(),
                    half: [4.0, 4.0],
                    yaw: (-along.y).atan2(along.x),
                },
                height_m: 12.0,
                form: FORM_HOUSE,
                material: MATERIAL_MONUMENT,
            };
            !blocked(&source, &survey, &SurveyGround::default(), &house, band)
        };
        for s in stairs {
            let side = s.top + s.along * 2.0 + s.along.perp() * 6.5;
            let across = s.top - s.along * 10.0;
            for at in [side, across] {
                assert!(!stands(at, s.along, Band::CityHouse) && !stands(at, s.along, Band::Any));
                assert!(stands(at, s.along, Band::Mapped), "{at}");
            }
            let beyond = s.top - s.along * 13.5;
            assert!(stands(beyond, s.along, Band::CityHouse), "{beyond}");
        }
    }

    /// The fly passes under a house's eaves to its walls, between a porch's posts, between a
    /// fence's rails, under a raised granary, between a temple's columns and into an arena's
    /// bowl, and still hits the walls, posts, rails, columns and seating.
    /// Each form stands on an oblong, turned footprint, as placed.
    #[test]
    fn open_forms_let_the_fly_between_their_parts() {
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::{Building, KitId, MaterialId, OrientedRect};
        // (form, footprint half, height, open points, solid points), points in the unit form.
        type Points = &'static [[f32; 3]];
        let mesh = |name| crate::meshes::mesh_index(name).unwrap() as u16;
        let cases: [(u16, [f64; 2], f32, Points, Points); 9] = [
            // Houses whose roofs overhang their walls: under the eaves beside the walls.
            (
                mesh("gabled_house"),
                [4., 5.],
                6.,
                &[[0., 0.5, 0.47], [0.47, 0.5, 0.], [0., 0.5, -0.47]],
                &[[0., 0.5, 0.43], [0.43, 0.2, 0.], [0.49, 0.72, 0.49]],
            ),
            (
                mesh("thatched_house"),
                [4., 5.],
                5.,
                &[[0., 0.2, 0.47], [-0.47, 0.2, 0.]],
                &[[0., 0.2, 0.43], [0.49, 0.4, 0.49]],
            ),
            (
                mesh("porch_house"),
                [4., 5.],
                6.,
                // Between the posts, under the porch roof by the front wall, under the back
                // eaves by the back wall.
                &[
                    [0., 0.4, 0.465],
                    [-0.28, 0.4, 0.465],
                    [0., 0.4, 0.3],
                    [0.2, 0.6, 0.3],
                    [0., 0.5, -0.47],
                ],
                // The house, a post, the deck and the roof over the porch.
                &[
                    [0., 0.4, 0.2],
                    [0.4375, 0.4, 0.4562],
                    [0., 0.02, 0.4],
                    [0., 0.73, 0.49],
                ],
            ),
            (
                mesh("veranda_house"),
                [4., 5.],
                9.,
                // Between the posts below and above the balcony, under the veranda by the
                // front wall, under the back eaves by the back wall.
                &[
                    [0., 0.15, 0.465],
                    [0., 0.45, 0.465],
                    [0., 0.2, 0.3],
                    [0.2, 0.45, 0.3],
                    [0., 0.5, -0.47],
                ],
                // The house, a post, the balcony and the roof over the veranda.
                &[
                    [0., 0.4, 0.2],
                    [0.4375, 0.4, 0.4562],
                    [0., 0.325, 0.4],
                    [0., 0.8, 0.45],
                ],
            ),
            (
                crate::meshes::regional_index(Design::Stockyard),
                [7., 6.],
                1.6,
                // Between the rails on each side, under the lower rail, inside the pen.
                &[
                    [0., 0.69, 0.48],
                    [0., 0.69, -0.48],
                    [0.48, 0.69, 0.],
                    [-0.48, 0.69, 0.2],
                    [0.3, 0.2, 0.48],
                    [0., 0.5, 0.],
                ],
                // The rails and a post.
                &[
                    [0., 0.49, 0.48],
                    [0.2, 0.89, -0.48],
                    [-0.48, 0.49, -0.3],
                    [0.48, 0.3, 0.48],
                ],
            ),
            (
                crate::meshes::regional_index(Design::Granary),
                [3., 2.5],
                4.,
                &[[0., 0.13, 0.], [0.32, 0.13, 0.]],
                &[[0.32, 0.1, 0.32], [0., 0.5, 0.], [0.47, 0.85, 0.47]],
            ),
            (
                crate::meshes::regional_index(Design::GreekTemple),
                [15., 10.],
                14.,
                // Between two columns, and in the colonnade beside the hall.
                &[[0.265, 0.4, 0.41], [0.4, 0.4, 0.], [-0.4, 0.4, 0.2]],
                &[
                    [0.4, 0.4, 0.41],
                    [0., 0.4, 0.],
                    [0.45, 0.85, 0.45],
                    [0.45, 0.05, 0.],
                ],
            ),
            (
                crate::meshes::regional_index(Design::Arena),
                [40., 32.],
                26.,
                &[[0., 0.5, 0.], [0.15, 0.9, -0.1]],
                &[[0., 0.5, 0.367], [0.18, 0.5, -0.32], [-0.367, 0.9, 0.]],
            ),
            (
                crate::meshes::regional_index(Design::Theatre),
                [30., 24.],
                18.,
                // Its open side.
                &[[0., 0.5, 0.], [-0.367, 0.5, 0.]],
                &[[0.367, 0.5, 0.], [0., 0.5, -0.367]],
            ),
        ];
        for (mesh, half, height_m, open, solid) in cases {
            let design = crate::meshes::MESHES[usize::from(mesh)];
            let b = PlacedBuilding {
                building: Building {
                    footprint: OrientedRect {
                        centre: [7., 9.],
                        half,
                        yaw: 0.77,
                    },
                    height_m,
                    form: FORM_HOUSE,
                    material: MaterialId(3),
                },
                ground_m: 50.,
                seed: 1,
                kit: KitId(0),
                mesh,
                platform_base_m: None,
                platform: PlatformFace::Walls,
                temperate: true,
                band: Band::Any,
                block_offset: [0.0; 3],
                chimney: None,
            };
            let world = crate::meshes::building_transform(&b.building, b.ground_m);
            let blocked = |[x, y, z]: [f32; 3], radius| {
                let p = world.transform_point(Vec3::new(x, y, z)).as_dvec3();
                b.obstacles().any(|o| o.holds(p, radius))
            };
            for &p in open {
                assert!(!blocked(p, 0.1), "{design:?} closed at {p:?}");
            }
            for &p in solid {
                assert!(blocked(p, 0.), "{design:?} open at {p:?}");
            }
        }
    }

    const DRY_GROUND_M: f32 = 30.;

    fn dry_source(lat: f64, lon: f64) -> SettlementSource {
        flat_source_at(lat, lon, DRY_GROUND_M)
    }

    fn modern_job(source: &SettlementSource, ix: i64, part_base_dm: Option<u16>) -> TileJob {
        let mut job = TileJob::new(source, SettlementTileKey { ix, iz: 0 });
        job.inputs = crate::survey::Inputs::with_modern_test_rows(&[(part_base_dm, 120)]);
        job.stage = Stage::MappedNeighbours(Vec::new());
        job
    }

    /// `flat_source_at` with its ground climbing east by `grade`.
    fn hillside(grade: f32) -> SettlementSource {
        let mut source = flat_source_at(0., 0., 30.);
        let mut grid = (*source.grid).clone();
        for field in [&mut grid.inner, &mut grid.apron] {
            *field = timefly_core::region::grid::Field::dry(
                3,
                2_000.,
                (0..9)
                    .map(|i| 2_000. + grade * 1_000. * ((i % 3) as f32 - 1.))
                    .collect(),
                vec![[0; 4]; 9],
            );
        }
        source.grid = Arc::new(grid);
        source
    }

    /// Tony's shot of 2026-12-27: a block of flats by the Golden Gate Bridge had its ground
    /// floor at its lowest corner and two storeys of windows in the hill at the others.
    #[test]
    fn a_surveyed_building_on_a_hillside_stands_on_a_foundation() {
        for (grade, steep) in [(0.01, false), (0.3, true)] {
            let source = hillside(grade);
            let mut job = modern_job(&source, 0, None);
            job.step(&source);
            let placed = job.buildings[0];
            let f = placed.building.footprint;
            let at = |[x, z]: [f64; 2]| drawn_ground_m(&source.grid, &source.settings, x, z, 0);
            let walls = f.corners().map(at);
            let (low, high) = walls
                .into_iter()
                .fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
            assert_eq!(high - low > SILL_M, steep, "{low} to {high}");
            let floor = placed.ground_m + BUILDING_EMBED_M;
            let roof = placed.ground_m + placed.building.height_m;
            assert!((roof - (high + 12.)).abs() < 0.05, "{roof} over {high}");
            if steep {
                assert!((floor - high).abs() < 0.05, "{floor} not {high}");
                assert_eq!(placed.platform, PlatformFace::Foundation);
                let foot = placed.platform_base_m.expect("a foundation");
                assert!((foot - (low - BUILDING_EMBED_M)).abs() < 1e-3);
                // The fly can't pass through it.
                assert_eq!(placed.obstacles().count(), 2);
            } else {
                assert!((floor - low).abs() < 1e-3);
                assert!(placed.platform_base_m.is_none());
            }
        }
    }

    #[test]
    fn suburban_access_cannot_cut_through_a_mapped_roof() {
        let source = dry_source(0., 0.);
        let mut survey = crate::survey::Survey::default();
        let a = DVec2::new(10., 30.);
        let b = DVec2::new(32., 30.);
        let mut roofs = SurveyGround::<f32>::default();
        crate::roads::access_lane(&source, &mut survey, &roofs, a, b, 6.);
        assert_eq!(survey.chunks.len(), 1);
        survey.chunks = Default::default();
        roofs.insert_with(
            [
                DVec2::new(15., 25.),
                DVec2::new(25., 25.),
                DVec2::new(20., 35.),
            ],
            8.,
        );
        crate::roads::access_lane(&source, &mut survey, &roofs, a, b, 6.);
        assert!(survey.chunks.is_empty());
    }

    #[test]
    fn surveyed_banks_keep_their_grade_and_use_the_ground_paint() {
        use crate::industry::{self, PIER_SHORE};
        use crate::reach::SHORE_HEIGHT_M;
        use timefly_geom::Builder;

        let key = SettlementTileKey { ix: 0, iz: 0 };
        let origin = DVec2::new(400., 0.);
        let points = [
            DVec2::new(410., 10.),
            DVec2::new(420., 10.),
            DVec2::new(410., 20.),
        ];
        for (form, ground) in [(PIER_SHORE, -5.), (7, 30.)] {
            let mut survey = crate::survey::Survey::default();
            industry::project(
                &flat_source_at(0., 0., ground),
                key,
                &mut survey,
                form,
                false,
                true,
                0,
                &[points.to_vec()],
                &points,
                &[[0, 1, 2]],
            );
            let mut colours = HashMap::new();
            let mut bank = Builder::default();
            for face in &survey.chunks[&(1, 0)].surfaces {
                face.draw(origin, &mut colours, &mut bank);
            }
            if form == PIER_SHORE {
                assert!(colours.keys().all(|&c| c == [92, 88, 82]));
                assert_eq!(bank.positions().len(), 3);
                for p in bank.positions() {
                    assert_eq!(p.y, SHORE_HEIGHT_M);
                    assert!(points.contains(&(origin + DVec2::new(p.x.into(), p.z.into()))));
                }
            } else {
                assert!(bank.is_empty());
                assert_eq!(colours.len(), 1);
            }
        }
    }

    #[test]
    fn bridge_grades_cross_tile_edges_and_reversed_rows_but_leave_cross_streets_open() {
        let source = flat_source_at(0., 0., 30.);
        let rows = [
            "[1,1900,2027,8,1,0,0,0,[[1000,-1000],[-2000,-1000]]]",
            "[2,1900,2027,8,1,0,0,0,[[-9000,-1000],[-2000,-1000]]]",
            "[3,1900,2027,8,1,1,0,0,[[1000,-1000],[9000,-1000]]]",
            "[4,1900,2027,6,1,0,0,0,[[4300,-100],[4300,-2400]]]",
        ];
        let left = road_obstacles(&source, -1, &rows);
        let right = road_obstacles(&source, 0, &rows);
        let at =
            |boxes: &[Obstacle], x, y, z| boxes.iter().any(|o| o.holds(DVec3::new(x, y, z), 0.1));
        for side in [&left, &right] {
            assert!(at(side, 0., 35.4, 11.));
        }
        assert!(at(&left, -40., 32.1, 11.));
        assert!(!at(&left, -80., 31., 11.));
        assert!(at(&right, 48., 36.3, 11.));
        assert!(
            !at(&right, 48., 32., 11.),
            "a column blocks the lower street"
        );
        assert!(!at(&right, 48., 32., 22.), "the cross street rose too");
    }

    #[test]
    fn a_surveyed_bank_joins_the_bridge_and_fords_and_tunnels_stay_clear() {
        use crate::{roads, survey::Survey};
        let source = flat_source_at(0., 0., -5.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut survey = Survey::default();
        Arc::make_mut(&mut survey.shore).insert_with(
            [DVec2::ZERO, DVec2::new(200., 0.), DVec2::new(0., 100.)],
            2.,
        );
        let mut network = roads::Network::default();
        for row in [
            "[1,1900,2027,6,1,1,0,0,[[9000,-1000],[16000,-1000]]]",
            "[2,1900,2027,6,1,0,0,0,[[1000,-1000],[9000,-1000]]]",
        ] {
            let road: roads::Road = serde_json::from_str(row).unwrap();
            road.project(&source, key, &mut survey, &mut network, false, None);
        }
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        let mut meshes = HashMap::new();
        for span in &survey.chunks[&(0, 0)].freeways {
            span.draw(
                DVec2::ZERO,
                &mut meshes,
                &mut timefly_geom::Builder::default(),
                &mut Vec::new(),
            );
        }
        let seam: Vec<_> = meshes[&[91, 91, 89]]
            .positions()
            .iter()
            .filter(|p| (p.x - 100.).abs() < 0.5)
            .collect();
        assert_eq!(seam.len(), 4);
        assert!(seam.iter().all(|p| (p.y - 6.63).abs() < 0.01));
        assert!(
            road_obstacles(
                &source,
                0,
                &[
                    "[3,1900,2027,6,1,2,0,0,[[1000,-1000],[9000,-1000]]]",
                    "[4,1900,2027,6,1,3,0,0,[[1000,-1000],[9000,-1000]]]"
                ]
            )
            .is_empty()
        );
    }

    #[test]
    fn surface_road_only_continues_across_mapped_shore() {
        let source = flat_source_at(0., 0., -5.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut survey = crate::survey::Survey::default();
        let road: crate::roads::Road =
            serde_json::from_str("[42,2026,2027,4,1,0,0,0,[[1000,-1000],[4000,-1000]]]").unwrap();
        let mut network = crate::roads::Network::default();
        road.project(&source, key, &mut survey, &mut network, false, None);
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        assert!(survey.chunks.is_empty());
        Arc::make_mut(&mut survey.shore).insert_with(
            [
                DVec2::new(-10., -50.),
                DVec2::new(30., -50.),
                DVec2::new(30., 100.),
            ],
            2.,
        );
        let mut network = crate::roads::Network::default();
        road.project(&source, key, &mut survey, &mut network, false, None);
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        let strips = survey.chunks.values().flat_map(|c| &c.roads).count();
        assert!((1..7).contains(&strips));
    }

    #[test]
    fn mapped_wings_and_parts_keep_their_heights_on_restored_land() {
        let source = flat_source_at(0., 0., -5.);
        let mut water = modern_job(&source, 0, None);
        water.step(&source);
        assert!(water.buildings.is_empty());
        for base in [None, Some(50)] {
            let mut job = modern_job(&source, 0, base);
            Arc::make_mut(&mut job.survey.shore).insert_with(
                [
                    DVec2::new(-1000., -1000.),
                    DVec2::new(1000., -1000.),
                    DVec2::new(0., 1000.),
                ],
                77.,
            );
            if base.is_some() {
                job.inputs =
                    crate::survey::Inputs::with_modern_test_rows(&[(Some(0), 50), (base, 120)]);
            }
            job.step(&source);
            let grade = 77.;
            let placed = if base.is_some() {
                *job.buildings
                    .iter()
                    .max_by(|a, b| a.ground_m.total_cmp(&b.ground_m))
                    .unwrap()
            } else {
                job.buildings[0]
            };
            let bottom = base.map_or(-BUILDING_EMBED_M, |_| 5.);
            assert!((placed.ground_m - (grade + bottom)).abs() < 1e-4);
            assert!((placed.ground_m + placed.building.height_m - (grade + 12.)).abs() < 1e-4);
        }
    }

    #[test]
    fn streamed_wings_have_one_owner_and_yield_to_ohm_and_prior_skyline_roofs() {
        let source = dry_source(0., 0.);
        let job = |ix| modern_job(&source, ix, None);
        let mut owner = job(0);
        owner.step(&source);
        assert_eq!(owner.buildings.len(), 1);
        let placed = owner.buildings[0];
        assert_eq!(placed.band, Band::Mapped);
        assert_eq!(placed.mesh, crate::meshes::LOW_RISE_MESH);
        assert_eq!(placed.obstacles().count(), 1);
        assert!(placed.ground_m.is_finite());
        let f = placed.building.footprint;
        assert!(owner.survey.reservations().any(|g| g.overlaps(&f)));
        let mut neighbour = job(-1);
        neighbour.step(&source);
        assert!(neighbour.buildings.is_empty());
        assert!(neighbour.survey.blocks.overlaps(&f));
        assert!(neighbour.finish().survey.roofs.is_empty());
        assert!(!owner.finish().survey.roofs.is_empty());
        let [a, b, c, _] = f.corners().map(DVec2::from);
        let mut prior = job(0);
        Arc::make_mut(&mut prior.survey.ground).insert([a, b, c]);
        prior.step(&source);
        assert!(prior.buildings.is_empty());
        assert!(prior.survey.blocks.overlaps(&f));
        assert!(prior.finish().survey.roofs.is_empty());
        source
            .mapped_skyline
            .write()
            .unwrap()
            .roofs
            .insert_with([a, b, c], 6.);
        let mut prior = job(0);
        prior.step(&source);
        assert!(prior.buildings.is_empty());
    }

    #[test]
    fn elevated_parts_leave_ground_open_and_collide_only_between_base_and_top() {
        let source = dry_source(0., 0.);
        let mut grounded = modern_job(&source, 0, Some(0));
        grounded.step(&source);
        let f = grounded.buildings[0].building.footprint;
        let [a, b, c, _] = f.corners().map(DVec2::from);
        let ground = grounded.buildings[0].ground_m + BUILDING_EMBED_M;
        assert_eq!(
            grounded.buildings[0].building.height_m,
            12. + BUILDING_EMBED_M
        );
        source
            .mapped_skyline
            .write()
            .unwrap()
            .roofs
            .insert_with([a, b, c], 5.);
        let mut job = modern_job(&source, 0, Some(50));
        let roofs = job.survey.roofs.clone();
        job.step(&source);
        let placed = job.buildings[0];
        assert!((placed.ground_m - (ground + 5.)).abs() < 1e-4);
        assert_eq!(placed.building.height_m, 7.);
        let Obstacle::OrientedBox {
            centre_m, half_m, ..
        } = placed.obstacles().next().unwrap()
        else {
            panic!("expected a solid wing");
        };
        assert!((centre_m.y - f64::from(half_m.y) - f64::from(ground + 5.)).abs() < 1e-4);
        assert!((centre_m.y + f64::from(half_m.y) - f64::from(ground + 12.)).abs() < 1e-4);
        assert!(job.survey.reservations().next().is_none());
        assert!(!job.survey.blocks.overlaps(&placed.building.footprint));
        assert!(Arc::ptr_eq(&job.survey.roofs, &roofs));
    }

    #[test]
    fn mapped_podium_and_tower_meet_at_surveyed_height_in_either_row_order() {
        let source = dry_source(0., 0.);
        let podium = (Some(0), 50);
        let tower = (Some(50), 120);
        for rows in [[podium, tower], [tower, podium]] {
            let mut job = modern_job(&source, 0, None);
            job.inputs = crate::survey::Inputs::with_modern_test_rows(&rows);
            job.step(&source);
            assert_eq!(job.buildings.len(), 2);
            job.buildings
                .sort_by(|a, b| a.ground_m.total_cmp(&b.ground_m));
            let lower = job.buildings[0];
            let upper = job.buildings[1];
            let ground = lower.ground_m + BUILDING_EMBED_M;
            assert!((lower.ground_m + lower.building.height_m - upper.ground_m).abs() < 1e-4);
            assert!((upper.ground_m - (ground + 5.)).abs() < 1e-4);
            assert!((upper.ground_m + upper.building.height_m - (ground + 12.)).abs() < 1e-4);
        }
    }

    #[test]
    fn only_accepted_taller_grounded_parts_replace_skyline_roofs_on_both_sides_of_a_tile_edge() {
        let source = dry_source(0., 0.);
        let mut reference = modern_job(&source, 0, None);
        reference.step(&source);
        let f = reference.buildings[0].building.footprint;
        let [a, b, c, _] = f.corners().map(DVec2::from);
        let prior = |height| {
            source
                .mapped_skyline
                .write()
                .unwrap()
                .roofs
                .insert_with([a, b, c], height)
        };
        prior(8.);
        let mut elevated = modern_job(&source, 0, Some(50));
        elevated.step(&source);
        assert_eq!(elevated.buildings[0].building.height_m, 4.);
        assert!(elevated.replacements.is_empty());
        for ix in [0, -1] {
            let mut job = modern_job(&source, ix, Some(0));
            job.step(&source);
            assert_eq!(job.buildings.len(), usize::from(ix == 0));
            assert!(job.replacements.overlaps(&f));
            let mut blocked = modern_job(&source, ix, Some(0));
            Arc::make_mut(&mut blocked.survey.ground).insert([a, b, c]);
            blocked.step(&source);
            assert!(blocked.buildings.is_empty());
            assert!(blocked.replacements.is_empty());
        }
        for height in [12., 20.] {
            prior(height);
            for ix in [0, -1] {
                let mut job = modern_job(&source, ix, Some(0));
                job.step(&source);
                assert!(job.buildings.is_empty());
                assert!(job.replacements.is_empty());
            }
        }
    }

    /// Grace Cathedral stood inside a glass block: a skyline plan's own survey has its towers'
    /// height over the whole of it.
    #[test]
    fn a_church_stands_in_place_of_a_skylines_block() {
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::city::building_uses::{self, BuildingUse};
        for (kind, part, design) in [
            (BuildingUse::ChurchHall, Some(0), Design::ChurchHall),
            (BuildingUse::Church, None, Design::Chapel),
        ] {
            let laid = |source: &SettlementSource, at| {
                let mut job = modern_job(source, 0, part);
                job.inputs = crate::survey::Inputs::with_modern_test_rows_at(at, &[(part, 120)]);
                job.step(source);
                job
            };
            // The first one clear of today's landmarks and streets.
            let (source, at, f) = building_uses::shipped()
                .iter()
                .filter(|([lat, lon], k)| *k == kind && *lat > 0 && *lon > 0)
                .take(20)
                .find_map(|&([lat, lon], _)| {
                    let at = [lat + 100, lon - 100].map(|v| (f64::from(v) + 0.5) * 1e-7);
                    let source = dry_source(at[0], at[1]);
                    let f = laid(&source, at).buildings.first()?.building.footprint;
                    Some((source, at, f))
                })
                .expect("a church on clear ground");
            let [a, b, c, d] = f.corners().map(DVec2::from);
            for t in [[a, b, c], [a, c, d]] {
                let mut skyline = source.mapped_skyline.write().unwrap();
                skyline.roofs.insert_with(t, 53.);
            }
            let job = laid(&source, at);
            assert_eq!(job.buildings.len(), 1, "{kind:?}");
            assert_eq!(job.buildings[0].building.form, design.form());
            assert!(job.replacements.overlaps(&f));
        }
    }

    /// Cut at every lane, a city's distant blocks fell into about eight pieces each and used up
    /// the drawn blocks a kilometre out (Bangkok 1991 renders, 2026-12-23).
    #[test]
    fn a_distant_block_stands_over_a_lane_its_houses_keep_off() {
        let source = dry_source(0., 0.);
        let mut job = modern_job(&source, 0, None);
        job.step(&source);
        let b = job.buildings[0].building;
        let [p, q, r, _] = b.footprint.corners().map(DVec2::from);
        let mut survey = crate::survey::Survey::default();
        Arc::make_mut(&mut survey.lanes).insert([p, q, r]);
        let stopped = |survey: &crate::survey::Survey, band| {
            blocked(&source, survey, &SurveyGround::default(), &b, band)
        };
        assert!(!stopped(&survey, Band::CityBlock));
        assert!(stopped(&survey, Band::CityHouse));
        assert!(survey.reservations().any(|g| g.overlaps(&b.footprint)));
        survey.ground = std::mem::take(&mut survey.lanes);
        assert!(stopped(&survey, Band::CityBlock));
    }

    /// The pieces of one mapped building look like one: at Broadway and West 96th Street a tower,
    /// its podium and the two parts of its wing along Broadway each had their own walls
    /// (bug shot, 2026-12-27). That building has a model of its own since, so this one is
    /// three blocks south.
    #[test]
    fn the_pieces_of_a_mapped_building_share_its_look() {
        let source = dry_source(40.7927, -73.9737);
        let roof_dm = |b: &PlacedBuilding| {
            ((b.ground_m + b.building.height_m - DRY_GROUND_M) * 10.).round() as i32
        };
        let pieces = [(0, 0), (0, -1), (-1, 0), (-1, -1)]
            .into_iter()
            .find_map(|(ix, iz)| {
                let laid = place_settlement_tile(&source, SettlementTileKey { ix, iz });
                let tower = laid.buildings.iter().find(|b| {
                    let [x, z] = b.building.footprint.centre;
                    roof_dm(b) == 643 && x.hypot(z) < 30.
                })?;
                let mut pieces = laid.buildings.clone();
                pieces.retain(|b| b.seed == tower.seed);
                Some(pieces)
            })
            .expect("the tower");
        let mut roofs: Vec<_> = pieces.iter().map(roof_dm).collect();
        roofs.sort_unstable();
        assert_eq!(roofs, [105, 105, 111, 433, 643]);
        for b in &pieces {
            assert_eq!(b.building.material, pieces[0].building.material);
            assert_eq!(b.kit, pieces[0].kit);
        }
    }

    #[test]
    fn a_generated_neighbours_final_position_yields_to_another_tiles_mapped_wing() {
        let source = dry_source(40.754, -73.985);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let basis = source.grid.spec.frame().basis();
        let site = source
            .mapped_neighbours(key)
            .into_iter()
            .find(|s| {
                let (x, z) = basis.dir_to_local(s.centre).unwrap();
                let distance = key.distance_m(DVec2::new(x, z));
                distance > 0. && distance < SITE_REACH_M / 2.
            })
            .expect("active mapped Manhattan district across the owner tile edge");
        let SiteOrigin::Skyline(d) = site.origin else {
            unreachable!()
        };
        let local = skyline::layout(d, site.centre);
        let placed = SiteCarry::new(&basis, &site)
            .unwrap()
            .building(&basis, &local.buildings[0])
            .unwrap();
        source.index_mapped_district(&site);
        assert!(
            source
                .mapped_skyline
                .read()
                .unwrap()
                .roofs
                .overlaps(&placed.footprint)
        );
        let [x, z] = placed.footprint.centre;
        assert!(
            !source
                .mapped_skyline
                .read()
                .unwrap()
                .roofs
                .near(x + SITE_REACH_M * 2., z, 3.)
        );
        // The same neighbor is ready when a second owner asks, without re-projecting it.
        assert!(
            !source
                .mapped_neighbours(key)
                .iter()
                .any(|s| s.origin == site.origin)
        );
    }
}

#[cfg(test)]
mod stream_tests {
    use super::*;
    use timefly_core::deep_time::CalendarYear;

    fn playground(x: f64, z: f64) -> Playground {
        Playground {
            park: timefly_core::settlement::layout::OrientedRect {
                centre: [x, z],
                half: [20., 15.],
                yaw: 0.3,
            },
            lawn_m: 4.,
            era: timefly_core::settlement::city::playgrounds::Era::Painted,
            seed: 7,
        }
    }

    /// A mapped play area a path crosses moves to the largest part of its park the paths leave
    /// clear, or is dropped where they cross it all; one no path crosses stays as mapped.
    #[test]
    fn a_mapped_play_area_keeps_off_the_paths_through_its_park() {
        let p = playground(0., 0.);
        let mut paths = SurveyGround::default();
        let strip = |paths: &mut SurveyGround, a: DVec2, b: DVec2| {
            let side = (b - a).normalize().perp() * 1.5;
            paths.insert([a + side, b - side, a - side]);
            paths.insert([a + side, b + side, b - side]);
        };
        assert_eq!(clear_of_paths(&p, &paths), Some(p));
        // A path well clear of the park.
        strip(&mut paths, DVec2::new(-200., 60.), DVec2::new(200., 60.));
        assert_eq!(clear_of_paths(&p, &paths), Some(p));
        // A path across one end of the play area: the play area slides off it, smaller.
        let end = crate::playgrounds::at(&p.park, [14., 0.]);
        let across = crate::playgrounds::at(&p.park, [0., 1.]);
        let (end, across) = (
            DVec2::from(end),
            DVec2::from(across) - DVec2::from(p.park.centre),
        );
        strip(&mut paths, end - across * 40., end + across * 40.);
        let moved = clear_of_paths(&p, &paths).expect("room beside the path");
        assert!(moved.park.half[0] < p.park.half[0]);
        assert!(!paths.overlaps(&moved.pad()));
        for [x, z] in moved.park.corners() {
            assert!(p.park.contains(x, z, 1e-6));
        }
        // Paths every few metres: no room for a play area.
        for k in -8..=8 {
            let c = DVec2::from(crate::playgrounds::at(&p.park, [f64::from(k) * 3., 0.]));
            strip(&mut paths, c - across * 40., c + across * 40.);
        }
        assert_eq!(clear_of_paths(&p, &paths), None);
    }

    /// A tile with no sites scans, lays out nothing, seats no field and is done; a job
    /// indexing its mapped neighbours says so.
    #[test]
    fn a_job_reports_each_stage_it_passes() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut job = TileJob::new(&source, key);
        let mut stages = vec![job.stage()];
        while !job.step(&source) {
            stages.push(job.stage());
        }
        stages.push(job.stage());
        stages.dedup();
        assert_eq!(stages, ["scan", "layout", "field", "done"]);
        job.stage = Stage::MappedNeighbours(Vec::new());
        assert_eq!(job.stage(), "mapped building footprints");
        assert_eq!(job.key(), key);
    }

    /// A mapped playground whose middle lies in the tile on clear ground stands there; one just
    /// outside the tile keeps generated houses off its park but stands with its own tile; a far
    /// one does neither.
    #[test]
    fn mapped_playgrounds_stand_in_their_own_tile_and_keep_houses_off_near_ones() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let inside = playground(1_000., 1_000.);
        let near = playground(-100., 1_000.);
        let far = playground(-10_000., 1_000.);
        assert!(
            source
                .mapped_playgrounds
                .set(vec![inside, near, far])
                .is_ok()
        );
        let mut job = TileJob::new(&source, key);
        job.seat_mapped_playgrounds(&source);
        assert_eq!(job.mapped_playgrounds, [inside]);
        assert_eq!(job.playgrounds.len(), 1);
        let ground = &job.survey.generated_only;
        assert!(ground.overlaps(&inside.park));
        assert!(ground.overlaps(&near.park));
        assert!(!ground.overlaps(&far.park));
    }

    /// A mapped cemetery keeps generated houses and roads off it but not its trees: its ground
    /// is no vegetation reservation, and the field plants it (Green-Wood stood treeless in the
    /// round 3 renders, 2026-12-18, its ground reserved as a car park's is).
    #[test]
    fn a_mapped_cemetery_keeps_houses_off_but_not_its_trees() {
        use timefly_core::settlement::field::{Planting, SettlementField};
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let graves = Ground {
            rect: timefly_core::settlement::layout::OrientedRect {
                centre: [1_000., 1_000.],
                half: [120., 80.],
                yaw: 0.3,
            },
            surface: timefly_core::settlement::city::Surface::Graves,
            verge_m: 0.,
            marks: None,
        };
        assert!(source.mapped_grounds.set(vec![graves]).is_ok());
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        job.seat_mapped_grounds(&source);
        assert_eq!(job.mapped_grounds, [graves]);
        assert!(job.survey.planted_only.overlaps(&graves.rect));
        assert!(!job.survey.generated_only.overlaps(&graves.rect));
        let field = SettlementField::default()
            .with_surveys(job.survey.reservations().cloned().collect())
            .with_grounds(&job.mapped_grounds);
        for [x, z] in [[1_000., 1_000.], [1_060., 1_030.], [950., 980.]] {
            assert!(!field.reserved(x, z), "{x} {z}");
            assert!(!field.in_crown_reach(x, z), "{x} {z}");
            assert_eq!(field.planting(x, z), Some(Planting::Cemetery), "{x} {z}");
        }
    }

    /// La Paz's cable cars stand over the city: no house or plant on a station or tower once
    /// the lines opened, and nothing kept clear before.
    #[test]
    fn a_ropeways_towers_stand_on_kept_ground() {
        use timefly_core::transport::aerial::supports;
        let source = crate::test_support::flat_source_at(-16.50, -68.14, 3_600.);
        let feet = supports(&source.grid.spec);
        assert!(feet.len() > 100, "{}", feet.len());
        for f in &feet {
            assert!(source.works.reserved(f.centre.x, f.centre.y), "{f:?}");
        }
        for year in [1850, 2010] {
            let mut before = source.grid.spec;
            before.snapshot = timefly_core::deep_time::YearsBp::of_year(year);
            assert!(supports(&before).is_empty(), "{year}");
        }
    }

    /// No house or plant stands on Hong Kong's hillside escalators once they opened. Andoain,
    /// in the Basque hills, has none until its streets are surveyed.
    #[test]
    fn outdoor_escalators_run_over_kept_ground() {
        use timefly_core::{settlement::city::in_building_window, transport::escalator::supports};
        let source = crate::test_support::flat_source_at(22.2805, 114.1517, 3_600.);
        let runs = supports(&source.grid.spec, in_building_window);
        assert!(runs.len() > 50, "{}", runs.len());
        for r in &runs {
            assert!(source.works.reserved(r.centre.x, r.centre.y), "{r:?}");
        }
        let mut before = source.grid.spec;
        before.snapshot = timefly_core::deep_time::YearsBp::of_year(1991);
        assert!(supports(&before, in_building_window).is_empty());
        let andoain = crate::test_support::flat_source_at(43.2194, -2.0219, 3_600.);
        let near = |surveyed| {
            let all = supports(&andoain.grid.spec, surveyed);
            all.iter().filter(|r| r.centre.length() < 3_000.).count()
        };
        assert_eq!(near(in_building_window), 0);
        assert!(near(|_, _| true) > 5);
    }

    /// The Sedlec Ossuary stands among its graves; a cemetery it is only at the edge of, or a
    /// car park all round it, is not painted under it.
    #[test]
    fn a_churchyard_goes_round_its_church() {
        let source = crate::test_support::flat_source_at(49.9618, 15.2882, 230.);
        let church = source
            .works
            .landmarks()
            .find(|l| l.entry.id == "sedlec-ossuary")
            .expect("the ossuary");
        let ground = |off: f64, surface| Ground {
            rect: timefly_core::settlement::layout::OrientedRect {
                centre: church.point(off, 5.).into(),
                half: [34., 30.],
                yaw: (-church.axis.y).atan2(church.axis.x) + 0.2,
            },
            surface,
            verge_m: 0.,
            marks: None,
        };
        use timefly_core::settlement::city::Surface::{Asphalt, Graves};
        let painted = |g: Ground| {
            let source = crate::test_support::flat_source_at(49.9618, 15.2882, 230.);
            assert!(source.mapped_grounds.set(vec![g]).is_ok());
            let [x, z] = g.rect.centre;
            let [ix, iz] = [x, z].map(|v| (v / SETTLEMENT_TILE_M).floor() as i64);
            let mut job = TileJob::new(&source, SettlementTileKey { ix, iz });
            job.seat_mapped_grounds(&source);
            job.mapped_grounds.len()
        };
        assert_eq!(painted(ground(4., Graves)), 1);
        assert_eq!(painted(ground(25., Graves)), 0);
        assert_eq!(painted(ground(4., Asphalt)), 0);
    }

    /// The Valley of the Queens is mapped as a cemetery, and its lawn lay green over the bare
    /// desert round Nefertari's tomb (2026-12-31 renders).
    #[test]
    fn no_cemetery_s_lawn_lies_in_the_valley_of_the_queens() {
        use timefly_core::settlement::city::{Surface, mapped_grounds};
        let source = crate::test_support::flat_source_at(25.727861, 32.592611, 170.);
        let lawns = |grounds: &[Ground]| {
            let at = |g: &Ground| DVec2::from(g.rect.centre);
            grounds
                .iter()
                .filter(|g| g.surface == Surface::Graves && source.works.in_wild_precinct(at(g)))
                .count()
        };
        let mapped = mapped_grounds::region_grounds(
            mapped_grounds::shipped(),
            &source.grid.spec.frame().basis(),
            MAPPED_PLAYGROUND_REACH_M,
        );
        assert!(lawns(&mapped) > 0);
        assert_eq!(lawns(source.mapped_grounds()), 0);
        // Cemeteries elsewhere in the region keep theirs.
        let graves = |g: &&Ground| g.surface == Surface::Graves;
        assert!(source.mapped_grounds().iter().filter(graves).count() > 0);
    }

    /// A mapped car park whose middle lies in the tile on clear ground is painted there; one
    /// just outside the tile keeps generated houses off it but is painted with its own tile; a
    /// far one does neither.
    #[test]
    fn mapped_grounds_paint_in_their_own_tile_and_keep_houses_off_near_ones() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let ground = |x: f64, z: f64| Ground {
            rect: timefly_core::settlement::layout::OrientedRect {
                centre: [x, z],
                half: [40., 25.],
                yaw: 0.3,
            },
            surface: timefly_core::settlement::city::Surface::Asphalt,
            verge_m: 0.,
            marks: None,
        };
        let (inside, near, far) = (
            ground(1_000., 1_000.),
            ground(-100., 1_000.),
            ground(-10_000., 1_000.),
        );
        assert!(source.mapped_grounds.set(vec![inside, near, far]).is_ok());
        let mut job = TileJob::new(&source, key);
        job.seat_mapped_grounds(&source);
        assert_eq!(job.mapped_grounds, [inside]);
        let reserved = &job.survey.generated_only;
        assert!(reserved.overlaps(&inside.rect));
        assert!(reserved.overlaps(&near.rect));
        assert!(!reserved.overlaps(&far.rect));
        assert!(job.playgrounds.is_empty(), "a car park has no benches");
    }

    /// A city core's plaza is painted as a mapped ground and stands its trees and benches.
    #[test]
    fn a_mapped_plaza_has_its_furniture() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let plaza = Ground {
            rect: timefly_core::settlement::layout::OrientedRect {
                centre: [1_000., 1_000.],
                half: [40., 25.],
                yaw: 0.3,
            },
            surface: timefly_core::settlement::city::Surface::Plaza,
            verge_m: 0.,
            marks: None,
        };
        assert!(source.mapped_grounds.set(vec![plaza]).is_ok());
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        job.seat_mapped_grounds(&source);
        assert_eq!(job.mapped_grounds, [plaza]);
        assert_eq!(job.playgrounds.len(), 1);
        let p = &job.playgrounds[0].play;
        assert_eq!(
            p.era,
            timefly_core::settlement::city::playgrounds::Era::Plaza
        );
        assert_eq!(p.park, plaza.rect);
    }

    use timefly_core::region::{ground_feature::GroundFeature, level_ground::LevelGround};

    /// Mapped courts are painted and have their nets and fences, but for a block with a mapped
    /// building on it, which is painted alone.
    #[test]
    fn mapped_courts_stand_unless_a_building_does() {
        use timefly_core::settlement::city::courts::{Courts, Layout as Game, Look};
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let courts = |x: f64| Ground {
            rect: OrientedRect {
                centre: [x, 1_000.],
                half: [18., 17.],
                yaw: 0.3,
            },
            surface: timefly_core::settlement::city::Surface::Concrete,
            verge_m: 0.,
            marks: Some(Marks::Courts(Courts {
                layout: Game::Tennis,
                look: Look::Green,
                count: [1, 2],
                fenced: false,
            })),
        };
        let (open, covered) = (courts(1_000.), courts(1_200.));
        assert!(source.mapped_grounds.set(vec![open, covered]).is_ok());
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        let hall = covered.rect.corners().map(DVec2::from);
        Arc::make_mut(&mut job.survey.blocks).insert_outline(&hall);
        job.seat_mapped_grounds(&source);
        assert_eq!(job.mapped_grounds, [open, covered]);
        let stood: Vec<_> = job.courts.iter().map(|c| c.rect).collect();
        assert_eq!(stood, [open.rect]);
    }

    /// Ball fields can be played on, but for one with a mapped building on it, and one that is
    /// mapped twice is one.
    #[test]
    fn ball_fields_are_played_on_once() {
        use timefly_core::settlement::city::civic::HomePlate;
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let field = |x: f64| Ground {
            rect: OrientedRect {
                centre: [x, 1_000.],
                half: [45., 42.],
                yaw: 0.3,
            },
            surface: timefly_core::settlement::city::Surface::Pitch,
            verge_m: 0.,
            marks: Some(Marks::Ball(HomePlate {
                far_end: true,
                right: false,
            })),
        };
        let (open, again, covered) = (field(1_000.), field(1_003.), field(1_200.));
        let all = vec![open, again, covered];
        assert!(source.mapped_grounds.set(all.clone()).is_ok());
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        let hall = covered.rect.corners().map(DVec2::from);
        Arc::make_mut(&mut job.survey.blocks).insert_outline(&hall);
        job.seat_mapped_grounds(&source);
        assert_eq!(job.mapped_grounds, all);
        assert_eq!(
            job.diamonds,
            [crate::baseball::Diamond::new(&open).unwrap()]
        );
    }

    /// A pool stands where its ground is dug out, also with a building over its edge.
    #[test]
    fn a_pool_stands_where_it_is_dug_out() {
        use timefly_core::settlement::city::courts::{Courts, Layout as Game, Look};
        let pool = Ground {
            rect: OrientedRect {
                centre: [1_000., 1_000.],
                half: [27.5, 13.],
                yaw: 0.3,
            },
            surface: timefly_core::settlement::city::Surface::Concrete,
            verge_m: 0.,
            marks: Some(Marks::Courts(Courts {
                layout: Game::Pool,
                look: Look::Concrete,
                count: [1, 1],
                fenced: false,
            })),
        };
        let pit =
            |deep: f32| GroundFeature::level([1_000., 1_000.], [25.3, 10.8], -0.3, 30. - deep, 1.);
        for (deep, side, stands) in [(1.8, 7., true), (0.5, 7., false), (1.8, 2., false)] {
            let mut source = crate::test_support::flat_source_at(0., 0., 30.);
            let grid = Arc::get_mut(&mut source.grid).unwrap();
            grid.inner
                .set_level_ground(LevelGround::new(vec![pit(deep)]));
            assert!(source.mapped_grounds.set(vec![pool]).is_ok());
            let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
            let rooms = [[-9., side], [9., side], [9., 20.], [-9., 20.]]
                .map(|p| DVec2::from(crate::playgrounds::at(&pool.rect, p)));
            Arc::make_mut(&mut job.survey.blocks).insert_outline(&rooms);
            job.seat_mapped_grounds(&source);
            assert_eq!(job.courts.len() == 1, stands, "{deep} {side}");
        }
    }

    #[test]
    fn a_cage_keeps_its_fence_beside_an_open_court() {
        use timefly_core::settlement::city::courts::{Courts, Layout as Game, Look};
        let runs = |neighbour_fenced: bool| {
            let source = crate::test_support::flat_source_at(0., 0., 30.);
            let court = |x: f64, fenced: bool| Ground {
                rect: OrientedRect {
                    centre: [x, 1_000.],
                    half: [11., 7.],
                    yaw: 0.,
                },
                surface: timefly_core::settlement::city::Surface::Concrete,
                verge_m: 0.,
                marks: Some(Marks::Courts(Courts {
                    layout: Game::Basketball,
                    look: Look::Asphalt,
                    count: [1, 1],
                    fenced,
                })),
            };
            let cage = court(1_000., true);
            let grounds = vec![cage, court(1_022., neighbour_fenced)];
            assert!(source.mapped_grounds.set(grounds).is_ok());
            let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
            job.seat_mapped_grounds(&source);
            let cage = job.courts.iter().find(|c| c.rect == cage.rect).unwrap();
            cage.fence_m()
        };
        assert!(runs(false) > runs(true) + 10.);
    }

    /// 1929, 1950 and 1991 draw the mapped cemeteries alone; earlier stops none (today's come
    /// with the other mapped grounds).
    #[test]
    fn past_stops_from_1929_draw_their_cemeteries_alone() {
        assert!(past_cemeteries(CalendarYear(1929)));
        assert!(past_cemeteries(CalendarYear(1950)));
        assert!(past_cemeteries(CalendarYear(1991)));
        assert!(!past_cemeteries(CalendarYear(1857)));
        assert!(!past_cemeteries(CalendarYear::PRESENT));
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let rect = |x: f64| timefly_core::settlement::layout::OrientedRect {
            centre: [x, 1_000.],
            half: [60., 40.],
            yaw: 0.2,
        };
        let graves = Ground {
            rect: rect(1_000.),
            surface: timefly_core::settlement::city::Surface::Graves,
            verge_m: 0.,
            marks: None,
        };
        let car_park = Ground {
            rect: rect(2_000.),
            surface: timefly_core::settlement::city::Surface::Asphalt,
            verge_m: 0.,
            marks: None,
        };
        assert!(source.mapped_grounds.set(vec![graves, car_park]).is_ok());
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        job.seat_mapped_grounds_where(&source, |g| {
            g.surface == timefly_core::settlement::city::Surface::Graves
        });
        assert_eq!(job.mapped_grounds, [graves]);
        assert!(job.survey.planted_only.overlaps(&graves.rect));
        assert!(!job.survey.generated_only.overlaps(&car_park.rect));
    }

    #[test]
    fn houses_wait_for_rail_reservations_from_the_first_trains_or_under_tracked_landmarks() {
        assert!(waits_for_rails(CalendarYear::PRESENT, false));
        assert!(waits_for_rails(CalendarYear(1950), false));
        assert!(waits_for_rails(CalendarYear(1857), false));
        assert!(waits_for_rails(CalendarYear(1776), true));
        assert!(!waits_for_rails(CalendarYear(1776), false));
    }

    #[test]
    fn a_point_lies_in_the_tile_whose_square_holds_it() {
        for at in [
            DVec2::new(0.0, 0.0),
            DVec2::new(3_999.0, 10.0),
            DVec2::new(-1.0, -4_000.0),
            DVec2::new(-8_000.5, 12_345.0),
        ] {
            let key = SettlementTileKey::containing(at);
            assert_eq!(key.distance_m(at), 0.0, "{at} in {key:?}");
            let min = DVec2::from(key.rect().min_m);
            assert!(at.x < min.x + SETTLEMENT_TILE_M && at.y < min.y + SETTLEMENT_TILE_M);
        }
        assert_eq!(
            SettlementTileKey::containing(DVec2::new(-1.0, 4_000.0)),
            SettlementTileKey { ix: -1, iz: 1 }
        );
    }

    /// A city's few documented towers stand among its streets, which keep off their outlines: each
    /// cleared the ground 70 m round it, and Montreal's of 1991 stood on a kilometre of grass.
    #[test]
    fn documented_towers_stand_among_the_citys_streets() {
        // Place Ville Marie and the towers round it.
        let source = crate::test_support::flat_source_in(45.5015, -73.567, 30., CalendarYear(1991));
        let (mut towers, mut houses) = (Vec::new(), Vec::new());
        for (ix, iz) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
            let mut job = TileJob::new(&source, SettlementTileKey { ix, iz });
            while !job.step(&source) {}
            for b in job.buildings.iter() {
                let f = b.building.footprint;
                if DVec2::from(f.centre).length() > 700. {
                } else if b.band == Band::Mapped {
                    towers.push(f);
                } else {
                    houses.push(f);
                }
            }
        }
        assert!(towers.len() >= 15, "{} towers", towers.len());
        for t in &towers {
            let nearest = houses
                .iter()
                .map(|h| DVec2::from(h.centre).distance(t.centre.into()))
                .fold(f64::INFINITY, f64::min);
            assert!(nearest < 80., "{:?}: {nearest} m", t.centre);
        }
    }

    #[test]
    fn city_landmark_recognizes_civic_and_worship_designs() {
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::layout::{FORM_HOUSE, MATERIAL_BAKED_BRICK, OrientedRect};
        let b = |form| Building {
            footprint: OrientedRect {
                centre: [0.0, 0.0],
                half: [10.0, 10.0],
                yaw: 0.0,
            },
            height_m: 18.0,
            form,
            material: MATERIAL_BAKED_BRICK,
        };
        for d in [
            Design::Chapel,
            Design::Mosque,
            Design::Synagogue,
            Design::TempleHall,
            Design::FireStation,
            Design::PoliceStation,
            Design::WaterTower,
            Design::Hospital,
            Design::WardHospital,
            Design::Friary,
            Design::Greyfriars,
            Design::BoardSchool,
            Design::WoodenSchool,
            Design::SchoolFront,
            Design::SchoolWing,
            Design::ChurchWall,
            Design::ChurchTower,
        ] {
            assert!(city_landmark(&b(d.form())), "{d:?}");
        }
        assert!(!city_landmark(&b(FORM_HOUSE)));
        assert!(!city_landmark(&b(Design::RoofWaterTower.form())));
        assert!(!city_landmark(&b(Design::Brownstone.form())));
    }

    #[test]
    fn manhattan_skyline_places_rooftop_water_towers_on_host_roofs() {
        use timefly_core::settlement::architecture::Design;
        let source = crate::test_support::flat_source_at(40.75, -73.98, 10.0);
        let basis = source.grid.spec.frame().basis();
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        for i in 0..80 {
            job.buildings.push(PlacedBuilding {
                building: Building {
                    footprint: timefly_core::settlement::layout::OrientedRect {
                        centre: [f64::from(i) * 30.0, 0.0],
                        half: [12.0, 10.0],
                        yaw: 0.0,
                    },
                    height_m: 32.0,
                    form: FORM_HOUSE,
                    material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
                },
                ground_m: 10.0,
                seed: i * 31 + 7,
                kit: timefly_core::settlement::KitId(0),
                mesh: 1,
                platform_base_m: None,
                platform: PlatformFace::Walls,
                temperate: true,
                band: Band::Mapped,
                block_offset: [0.0; 3],
                chimney: None,
            });
        }
        job.stand_rooftop_water_towers(&source, &basis, 0);
        let tanks: Vec<_> = job
            .buildings
            .iter()
            .filter(|b| b.building.form == Design::RoofWaterTower.form())
            .collect();
        assert!(!tanks.is_empty());
        let expected_y =
            10.0 + 32.0 * crate::meshes::rooftop_seat_frac(1).unwrap() - ROOF_TANK_EMBED_M;
        for t in tanks {
            assert!((t.ground_m - expected_y).abs() < 1e-4);
            assert_eq!(t.band, Band::CityHouse);
        }
    }

    /// A prewar tower's tank stands on its plant floor's roof, clear of its edges, and a glass
    /// tower of the same size has none (Tony's shot of lower Manhattan, 2026-12-27).
    #[test]
    fn prewar_towers_carry_tanks_on_their_plant_floors_and_glass_towers_none() {
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::layout::{FORM_STEPPED, MATERIAL_STONE};
        let source = crate::test_support::flat_source_at(40.703, -74.013, 10.0);
        let basis = source.grid.spec.frame().basis();
        let tower = crate::meshes::mesh_index("tower").unwrap() as u16;
        let tanks = |material| {
            let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
            for i in 0..80 {
                job.buildings.push(PlacedBuilding {
                    building: Building {
                        footprint: timefly_core::settlement::layout::OrientedRect {
                            centre: [f64::from(i) * 40.0, 0.0],
                            half: [14.0, 11.0],
                            yaw: 0.0,
                        },
                        height_m: 80.0,
                        form: FORM_STEPPED,
                        material,
                    },
                    ground_m: 10.0,
                    seed: i * 31 + 7,
                    kit: timefly_core::settlement::KitId(0),
                    mesh: tower,
                    platform_base_m: None,
                    platform: PlatformFace::Walls,
                    temperate: true,
                    band: Band::Mapped,
                    block_offset: [0.0; 3],
                    chimney: None,
                });
            }
            job.stand_rooftop_water_towers(&source, &basis, 0);
            job.buildings.split_off(80)
        };
        assert!(tanks(MATERIAL_MONUMENT).is_empty());
        let stone = tanks(MATERIAL_STONE);
        assert!(!stone.is_empty());
        for t in stone {
            assert_eq!(t.building.form, Design::RoofWaterTower.form());
            assert!((t.ground_m - (10.0 + 80.0 - ROOF_TANK_EMBED_M)).abs() < 1e-4);
            let [x, z] = t.building.footprint.centre;
            let [hx, hz] = t.building.footprint.half;
            let from_centre = x - (x / 40.0).round() * 40.0;
            assert!(from_centre.abs() + hx < 14.0 * 0.76, "{from_centre}");
            assert!(z.abs() + hz < 11.0 * 0.76, "{z}");
        }
    }

    #[test]
    fn rooftop_water_tower_seats_on_actual_mesh_roof_and_skips_unsuitable_meshes() {
        use timefly_core::settlement::architecture::Design;
        let seat = |mesh: u16, height_m: f32, ground_m: f32| {
            let host = PlacedBuilding {
                building: Building {
                    footprint: timefly_core::settlement::layout::OrientedRect {
                        centre: [0.0, 0.0],
                        half: [15.0, 12.0],
                        yaw: 0.0,
                    },
                    height_m,
                    form: FORM_HOUSE,
                    material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
                },
                ground_m,
                seed: 42,
                kit: timefly_core::settlement::KitId(0),
                mesh,
                platform_base_m: None,
                platform: PlatformFace::Walls,
                temperate: true,
                band: Band::Mapped,
                block_offset: [0.0; 3],
                chimney: None,
            };
            let tank = Building {
                footprint: timefly_core::settlement::layout::OrientedRect {
                    centre: [10.0, -8.0],
                    half: [2.1, 2.1],
                    yaw: 0.0,
                },
                height_m: height_m + 7.5,
                form: Design::RoofWaterTower.form(),
                material: timefly_core::settlement::layout::MATERIAL_REED,
            };
            seat_roof_attachments(&host, height_m, None, Some(tank))
        };
        let tower_idx = crate::meshes::mesh_index("tower").unwrap() as u16;
        let house_idx = crate::meshes::mesh_index("house").unwrap() as u16;
        let porch_idx = crate::meshes::mesh_index("porch_house").unwrap() as u16;
        let stepped_idx = crate::meshes::mesh_index("stepped").unwrap() as u16;

        let on_tower = seat(tower_idx, 60.0, 10.0);
        assert_eq!(on_tower.len(), 1);
        assert!((on_tower[0].ground_m - (10.0 + 60.0 * 0.95 - ROOF_TANK_EMBED_M)).abs() < 1e-4);
        assert!((on_tower[0].building.height_m - 7.5).abs() < 1e-4);
        assert_eq!(on_tower[0].band, Band::CityHouse);

        let on_house = seat(house_idx, 25.0, 4.0);
        assert_eq!(on_house.len(), 1);
        assert!((on_house[0].ground_m - (4.0 + 25.0 * 0.88 - ROOF_TANK_EMBED_M)).abs() < 1e-4);

        let on_low_rise = seat(crate::meshes::LOW_RISE_MESH, 20.0, 5.0);
        assert_eq!(on_low_rise.len(), 1);
        assert!((on_low_rise[0].ground_m - (5.0 + 20.0 - ROOF_TANK_EMBED_M)).abs() < 1e-4);

        assert!(seat(porch_idx, 20.0, 5.0).is_empty());
        assert!(seat(stepped_idx, 20.0, 5.0).is_empty());
    }

    #[test]
    fn stand_rooftop_badgirs_seats_windcatchers_on_yazd_courtyard_houses() {
        use timefly_core::settlement::architecture::Design;
        use timefly_core::settlement::layout::FORM_COURTYARD_HOUSE;
        let source = crate::test_support::flat_source_at(31.9005, 54.3685, 1200.0);
        let basis = source.grid.spec.frame().basis();
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        for i in 0..40u32 {
            job.buildings.push(PlacedBuilding {
                building: Building {
                    footprint: timefly_core::settlement::layout::OrientedRect {
                        centre: [f64::from(i) * 20.0 - 400.0, 0.0],
                        half: [9.0, 9.0],
                        yaw: 0.0,
                    },
                    height_m: 6.5,
                    form: FORM_COURTYARD_HOUSE,
                    material: timefly_core::settlement::layout::MATERIAL_MUD_BRICK,
                },
                ground_m: 1200.0,
                seed: i * 17 + 3,
                kit: timefly_core::settlement::KitId(0),
                mesh: 0,
                platform_base_m: None,
                platform: PlatformFace::Walls,
                temperate: false,
                band: Band::CityHouse,
                block_offset: [0.0; 3],
                chimney: None,
            });
        }
        job.stand_rooftop_badgirs(&source, &basis, 0);
        let badgirs: Vec<_> = job
            .buildings
            .iter()
            .filter(|b| b.building.form == Design::RoofBadgir.form())
            .collect();
        assert!(!badgirs.is_empty());
        let expected_y = 1200.0 + 6.5 - ROOF_TANK_EMBED_M;
        for b in badgirs {
            assert!((b.ground_m - expected_y).abs() < 1e-4);
            assert_eq!(b.band, Band::CityHouse);
        }
    }

    #[test]
    fn finish_clears_placement_only_survey_indices() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        let tri = [[10.0, 10.0], [20.0, 10.0], [10.0, 20.0]].map(DVec2::from);
        Arc::make_mut(&mut job.survey.ground).insert(tri);
        Arc::make_mut(&mut job.survey.generated_only).insert(tri);
        Arc::make_mut(&mut job.survey.viaduct_levels).insert_with(tri, 5.0);
        Arc::make_mut(&mut job.survey.paths).insert(tri);
        Arc::make_mut(&mut job.survey.planted_only).insert(tri);
        Arc::make_mut(&mut job.survey.pier_decks).insert_with(tri, 2.0);
        job.survey.factory_zones.insert_boundary_for_test(tri);

        let layout = job.finish();
        assert!(layout.survey.viaduct_levels.is_empty());
        assert!(layout.survey.paths.is_empty());
        assert!(layout.survey.planted_only.is_empty());
        assert!(layout.survey.pier_decks.is_empty());
        assert!(layout.survey.factory_zones.boundary_is_empty());
        assert!(!layout.survey.ground.is_empty());
        assert!(!layout.survey.generated_only.is_empty());
    }

    #[test]
    fn elevated_viaduct_levels_populate_during_survey_and_block_buildings() {
        use crate::roads;
        let source = crate::test_support::flat_source_at(0., 0., 10.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut survey = crate::survey::Survey::default();
        let mut network = roads::Network::default();
        // Elevated roadway (lift 8 m) over a ground-level cross street (lift 0 m).
        let viaduct_row: roads::Road =
            serde_json::from_str("[1,1950,2027,10,1,1,0,0,[[0,0],[20000,0]]]").unwrap();
        let ground_row: roads::Road =
            serde_json::from_str("[2,1950,2027,8,1,0,0,0,[[0,0],[20000,0]]]").unwrap();
        network.add(
            [DVec2::new(-30.0, 0.0), DVec2::new(30.0, 0.0)],
            &viaduct_row,
            [70, 74, 78],
            [DVec2::splat(-500.0), DVec2::splat(500.0)],
            timefly_core::works::Clearance::default(),
            None,
        );
        network.add(
            [DVec2::new(0.0, -30.0), DVec2::new(0.0, 30.0)],
            &ground_row,
            [120, 120, 120],
            [DVec2::splat(-500.0), DVec2::splat(500.0)],
            timefly_core::works::Clearance::default(),
            None,
        );
        network.seed(DVec2::new(-30.0, 0.0), 8.0);
        network.seed(DVec2::new(30.0, 0.0), 8.0);
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        // `viaduct_levels` must be populated BEFORE `finish()` with positive lifts only,
        // so the 0 m ground street does NOT mask the elevated viaduct.
        assert!(!survey.viaduct_levels.is_empty());
        let b_rect = timefly_core::settlement::OrientedRect {
            centre: [0.0, 0.0],
            half: [8.0, 8.0],
            yaw: 0.0,
        };
        assert!(
            hits_viaduct(&survey, &b_rect, 0.0, 20.0),
            "building passing through 8 m viaduct must be rejected despite 0 m street underneath"
        );
        assert!(
            !hits_viaduct(&survey, &b_rect, 0.0, 4.0),
            "low structure clearly below 8 m viaduct should remain allowed"
        );
    }

    /// A surveyed house stands on a canal's quay, cut back to it where its rectangle reaches
    /// over the water; one astride the canal stays whole, to be refused.
    #[test]
    fn surveyed_houses_stand_on_the_quay() {
        use timefly_core::landmarks::canals::{Course, Courses};
        let source = crate::test_support::flat_source_at(52.37, 4.89, 2.);
        let spec = &source.grid.spec;
        let basis = spec.frame().basis();
        let at = |x: f64| {
            let g = timefly_core::geo::render_to_geo(basis.local_to_dir(x, 0.0));
            let (lat, lon) = timefly_core::geo::geo_to_latlon(g);
            [lat, lon]
        };
        // 25 m of water along x.
        let courses = Courses::new(vec![Course {
            id: "amsterdam-herengracht-2".into(),
            points: vec![at(-400.0), at(400.0)],
        }]);
        let works = timefly_core::works::Works::for_region(spec).with_canals(&courses, spec);
        let trimmed = |z: f64, half: [f64; 2]| {
            let mut f = timefly_core::settlement::OrientedRect {
                centre: [0., z],
                half,
                yaw: 0.,
            };
            trim_to_street(&works, &mut f);
            (f.centre, f.half)
        };
        assert_eq!(trimmed(19., [6., 6.]), ([0., 19.], [6., 6.]));
        let (centre, half) = trimmed(17., [6., 8.]);
        assert_eq!(half[0], 6.);
        let wall = centre[1] - half[1];
        assert!((12.5..13.9).contains(&wall), "{wall} m from mid-canal");
        assert!(
            (centre[1] + half[1] - 25.).abs() < 1e-9,
            "its far wall moved"
        );
        assert_eq!(trimmed(0., [6., 30.]), ([0., 0.], [6., 30.]));
    }

    #[test]
    fn one_real_house_leaves_the_rest_of_its_midtown_block_built_up() {
        // The Midtown of 1900 stood half empty: one mapped house dropped its block's whole lot
        // (Tony's report, 2026-12-23).
        let laid = |year: i32, real: &[timefly_core::settlement::OrientedRect]| {
            let mut source = crate::test_support::flat_source_at(40.7484, -73.9857, 10.);
            let mut grid = (*source.grid).clone();
            grid.spec = timefly_core::region::grid::RegionSpec {
                inner_res: 3,
                apron_res: 3,
                ..timefly_core::region::grid::RegionSpec::new(
                    grid.spec.center,
                    timefly_core::deep_time::YearsBp::of_year(year),
                    1,
                )
            };
            source = SettlementSource::of(
                Arc::new(grid),
                LodSettings::region(),
                Default::default(),
                None,
            );
            let mut job = TileJob::new(&source, SettlementTileKey { ix: -1, iz: 0 });
            for real in real {
                let ring = real.corners().map(DVec2::from);
                Arc::make_mut(&mut job.survey.blocks).insert_outline(&ring);
                let ground = Arc::make_mut(&mut job.survey.ground);
                ground.insert([ring[0], ring[1], ring[2]]);
                ground.insert([ring[0], ring[2], ring[3]]);
            }
            while !job.step(&source) {}
            job.finish().buildings
        };
        let lots = laid(1900, &[]);
        // Where the plan has most of the ground built over.
        let plan = skyline::shipped().iter().find(|s| s.id == "manhattan");
        let plan = plan.expect("Manhattan's plan");
        let frame = timefly_core::region::frame::RegionFrame {
            center: timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(
                40.7484, -73.9857,
            )),
        }
        .basis();
        let planned = |f: &timefly_core::settlement::OrientedRect| {
            let [u, v] = plan.uv(frame.local_to_dir(f.centre[0], f.centre[1]))?;
            plan.cell(u, v).map(|c| c.cover)
        };
        let lot = lots
            .iter()
            .map(|b| b.building)
            .filter(|b| {
                b.form == timefly_core::settlement::layout::FORM_COURTYARD_HOUSE
                    && b.footprint.half[0] > 40.0
            })
            .map(|b| b.footprint)
            .max_by(|a, b| planned(a).partial_cmp(&planned(b)).unwrap())
            .expect("a whole lot in Midtown");
        // One real house in the middle of the lot's north side.
        let (s, c) = lot.yaw.sin_cos();
        let v = 10.0 - lot.half[1];
        let real = timefly_core::settlement::OrientedRect {
            centre: [lot.centre[0] + v * s, lot.centre[1] + v * c],
            half: [4.0, 9.0],
            yaw: lot.yaw,
        };
        let on_lot = |buildings: &[PlacedBuilding]| -> Vec<Building> {
            buildings
                .iter()
                .map(|b| b.building)
                .filter(|b| {
                    let [x, z] = b.footprint.centre;
                    lot.contains(x, z, 0.0)
                        && b.form
                            != timefly_core::settlement::architecture::Design::RoofWaterTower.form()
                })
                .collect()
        };
        let rows = on_lot(&laid(1900, &[real]));
        let front =
            |rows: &[Building]| -> f64 { rows.iter().map(|b| 2.0 * b.footprint.half[0]).sum() };
        let long = front(&rows);
        assert!(long > 3.0 * lot.half[0], "{long} m of houses");
        let mut ground = SurveyGround::<()>::default();
        let [p, q, r, t] = real.corners().map(DVec2::from);
        ground.insert([p, q, r]);
        ground.insert([p, r, t]);
        assert!(rows.iter().all(|b| !ground.overlaps(&b.footprint)));
        // In 1950 a lone house still says nothing of its block (Harlem stood bare, Tony's report,
        // 2026-12-28).
        let long = front(&on_lot(&laid(1950, &[real])));
        assert!(long > 3.0 * lot.half[0], "{long} m of houses in 1950");
        let beside = |across: [f64; 2], half: [f64; 2]| {
            let [u, v] = across;
            timefly_core::settlement::OrientedRect {
                centre: [lot.centre[0] + u * c + v * s, lot.centre[1] - u * s + v * c],
                half,
                yaw: lot.yaw,
            }
        };
        let [hu, hv] = lot.half;
        // Nor does the one big block still standing today of all those round it (Midtown's lots
        // lay empty, Tony's report, 2026-12-30).
        let big = beside([0.0, -hv - 25.0], [0.7 * hu, 14.0]);
        let long = front(&on_lot(&laid(1950, &[real, big])));
        assert!(
            long > 3.0 * lot.half[0],
            "{long} m of houses beside a big block"
        );
        // Among well mapped streets open ground is as often a housing estate's lawn.
        let [west, east] =
            [-1.0, 1.0].map(|side| beside([side * (hu + 22.0), 0.0], [16.0, hv + 38.0]));
        let [north, south] = [-1.0, 1.0].map(|side| beside([0.0, side * (hv + 25.0)], [hu, 14.0]));
        let mapped = [real, north, south, west, east];
        assert!(on_lot(&laid(1950, &mapped)).is_empty());
    }

    #[test]
    fn no_street_block_stands_across_delhis_wall() {
        // The far blocks of 1820 Delhi stood on both sides of its wall and over it: only their
        // corners were tested (Tony's report, 2026-12-23).
        let flat = crate::test_support::flat_source_at(28.647, 77.2165, 200.);
        let mut grid = (*flat.grid).clone();
        grid.spec = timefly_core::region::grid::RegionSpec {
            inner_res: 3,
            apron_res: 3,
            ..timefly_core::region::grid::RegionSpec::new(
                grid.spec.center,
                timefly_core::deep_time::YearsBp::of_year(1820),
                1,
            )
        };
        let source = SettlementSource::of(
            Arc::new(grid),
            LodSettings::region(),
            Default::default(),
            None,
        );
        let mut seen = [0; 2];
        for (ix, iz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            let mut job = TileJob::new(&source, SettlementTileKey { ix, iz });
            while !job.step(&source) {}
            for b in job.finish().buildings {
                let f = b.building.footprint;
                let axis = DVec2::new(f.yaw.cos(), -f.yaw.sin());
                let on_wall = source
                    .works
                    .overlaps_wall(f.centre.into(), axis, f.half.into());
                // The wall ran through a strip of houses one block deep outside it (Tony's
                // second report): that ground stays open.
                assert!(!on_wall && !super::on_open_ground(&source, &f), "{f:?}");
                match b.band {
                    Band::CityBlock => seen[0] += 1,
                    Band::BesideWall => seen[1] += 1,
                    _ => {}
                }
            }
        }
        assert!(seen[0] > 50 && seen[1] > 50, "{seen:?}");
        // The houses themselves stand in for the blocks left out, as far as those would.
        assert_eq!(
            Band::BesideWall.block_reach().1,
            Band::CityBlock.block_reach().1
        );
    }

    #[test]
    fn no_street_block_stands_over_a_river() {
        // The far blocks of 1950 Nanjing stood over the Qinhuai, 25 m wide: only their centres
        // and corners were tested (2026-12-25 renders).
        let flat = crate::test_support::flat_source_at(32.05, 118.77, 20.);
        let mut grid = (*flat.grid).clone();
        grid.spec = timefly_core::region::grid::RegionSpec {
            inner_res: 3,
            apron_res: 3,
            ..timefly_core::region::grid::RegionSpec::new(
                grid.spec.center,
                timefly_core::deep_time::YearsBp::of_year(1950),
                1,
            )
        };
        // A river north to south through the centre, where the grids have a row of points.
        let half_width = 12.5;
        for field in [&mut grid.inner, &mut grid.apron] {
            for i in 0..field.elevation_m().len() {
                let res = field.res() as usize;
                let (x, _) = field.local_of((i / res) as u32, (i % res) as u32);
                let ribbon = half_width - x.abs();
                field.river_mut()[i] =
                    timefly_core::region::grid::encode_river(ribbon as f32, 0.0, -0.3, x as f32);
                field.water_level_m_mut()[i] = field.elevation_m()[i] + 1.0;
            }
        }
        let source = SettlementSource::of(
            Arc::new(grid),
            LodSettings::region(),
            Default::default(),
            None,
        );
        let mut seen = [0; 2];
        for (ix, iz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
            let mut job = TileJob::new(&source, SettlementTileKey { ix, iz });
            while !job.step(&source) {}
            for b in job.finish().buildings {
                let f = b.building.footprint;
                let xs = f.corners().map(|[x, _]| x);
                let clear =
                    xs.iter().all(|&x| x > half_width) || xs.iter().all(|&x| x < -half_width);
                match b.band {
                    Band::CityBlock => {
                        assert!(clear, "a block over the river: {f:?}");
                        seen[0] += 1;
                    }
                    Band::BesideWall => seen[1] += 1,
                    _ => {}
                }
            }
        }
        // The houses on the banks stand in for the blocks left out.
        assert!(seen[0] > 50 && seen[1] > 20, "{seen:?}");
    }

    #[test]
    fn delphi_s_dug_out_walls_are_no_houses_today() {
        // Beside the temple of Apollo, where the treasuries came out as brick houses
        // (2026-12-23 renders).
        let at = [38.4818, 22.4985];
        let mut source = crate::test_support::flat_source_at(at[0], at[1], 10.);
        let raised = |source: &SettlementSource| {
            let mut job = TileJob::new(source, SettlementTileKey { ix: 0, iz: 0 });
            job.inputs = crate::survey::Inputs::with_modern_test_rows_at(at, &[(None, 60)]);
            job.step_modern(source);
            job.buildings.len()
        };
        assert_eq!(raised(&source), 0);
        source.works = Default::default();
        assert_eq!(raised(&source), 1);
    }

    #[test]
    fn the_survey_speaks_only_inside_the_window_it_was_cut_to() {
        // On the west edge of a window of Lucknow's survey.
        let source = crate::test_support::flat_source_in(26.835, 80.9248, 30., CalendarYear(2026));
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        assert!(!job.survey_speaks_for(&source, [60., 0.]));
        job.surveyed_roofs
            .insert(&timefly_core::settlement::OrientedRect {
                centre: [10., 0.],
                half: [5., 5.],
                yaw: 0.,
            });
        assert!(job.survey_speaks_for(&source, [60., 0.]));
        assert!(!job.survey_speaks_for(&source, [-60., 0.]));
    }

    /// Bagan's temples and real houses stood round a made-up low town (Tony, 2026-12-24).
    #[test]
    fn no_made_up_village_stands_where_the_survey_knows_the_buildings() {
        use timefly_core::settlement::{KitId, OrientedRect, Setting, Tier};
        // On the west edge of a window of Lucknow's survey, which lies to the east.
        let source = crate::test_support::flat_source_in(26.835, 80.9248, 30., CalendarYear(2026));
        let basis = source.grid.spec.frame().basis();
        // Whether a village at `x` is laid, with a surveyed house `roof` metres along.
        let laid = |generated: bool, x: f64, roof: Option<f64>| {
            let dir = source.grid.spec.frame().local_to_dir(x, 0.);
            let cell = timefly_core::spatial::LatticeCell {
                face: 0,
                ij: [0; 2],
                dir,
                seed: 7,
            };
            let site = Site {
                origin: if generated {
                    SiteOrigin::Lattice(cell)
                } else {
                    SiteOrigin::Documented(0)
                },
                tier: Tier::Village,
                kit: KitId(0),
                centre: dir,
                seed: 5,
                buildings: 40,
                city: false,
                farming: true,
                platform_top_m: None,
                setting: Setting::OPEN,
                style: Style::Grid,
                room_m: None,
            };
            let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
            if let Some(roof) = roof {
                job.surveyed_roofs.insert(&OrientedRect {
                    centre: [roof, 0.],
                    half: [5., 5.],
                    yaw: 0.,
                });
            }
            job.found = vec![site];
            !matches!(job.step_layout(&source, &basis), Stage::Layout)
        };
        assert!(laid(true, 1_000., None), "no surveyed house at all");
        assert!(!laid(true, 1_000., Some(1_050.)), "among surveyed houses");
        assert!(laid(true, 1_000., Some(2_000.)), "in a hole in the survey");
        assert!(!laid(true, 0., Some(50.)), "across the window's edge");
        assert!(laid(true, -1_000., Some(-1_050.)), "past the window's edge");
        assert!(laid(false, 1_000., Some(1_050.)), "a recorded place");
    }

    #[test]
    fn modern_buildings_clear_ground_level_rails_only_below_six_metres() {
        let mut source = crate::test_support::flat_source_at(0., 0., 10.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let basis = source.grid.spec.frame().basis();
        let mut probe = crate::survey::Inputs::with_modern_test_rows(&[(None, 120)]);
        let mut centre = None;
        probe.step_modern(&basis, key, |b, _, _, _, _, _| {
            centre = Some(b.footprint.centre);
        });
        let [cx, cz] = centre.expect("fixture modern building");
        let mut rails = timefly_core::works::RailClearance::default();
        rails.add(DVec2::new(cx - 50.0, cz), DVec2::new(cx + 50.0, cz), true);
        source.rails = Some(Arc::new(rails));

        let mut ground = TileJob::new(&source, key);
        ground.inputs = crate::survey::Inputs::with_modern_test_rows(&[(None, 120)]);
        ground.step_modern(&source);
        assert!(
            ground.buildings.is_empty(),
            "ground-level modern building must clear surveyed rail"
        );

        let mut elevated = TileJob::new(&source, key);
        elevated.inputs = crate::survey::Inputs::with_modern_test_rows(&[(Some(80), 200)]);
        elevated.step_modern(&source);
        assert_eq!(
            elevated.pending_modern_elevated.len(),
            1,
            "elevated part >= 6 m above track should remain eligible"
        );
    }

    #[test]
    fn elevated_modern_parts_require_support_and_disable_vines() {
        let source = crate::test_support::flat_source_at(40.685, -73.982, 10.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let make_part = |x: f64, z: f64, base: f32, height: f32| PendingElevated {
            building: Building {
                form: FORM_HOUSE,
                material: MATERIAL_MONUMENT,
                height_m: height,
                footprint: timefly_core::settlement::OrientedRect {
                    centre: [x, z],
                    half: [6.0, 6.0],
                    yaw: 0.0,
                },
            },
            base,
            prior: None,
            pad: None,
            tank: None,
        };
        let mut job = TileJob::new(&source, key);
        // Orphan elevated part at (100, 100) with no host beneath it.
        job.pending_modern_elevated
            .push(make_part(100.0, 100.0, 20.0, 35.0));
        // Supported elevated part at (0, 0) over a host whose roof stands at world y = 30.0 (10 + 20).
        let host_corners = [
            DVec2::new(-10.0, -10.0),
            DVec2::new(10.0, -10.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(-10.0, 10.0),
        ];
        job.placed_modern_tops
            .insert_with([host_corners[0], host_corners[1], host_corners[2]], 30.0);
        job.placed_modern_tops
            .insert_with([host_corners[0], host_corners[2], host_corners[3]], 30.0);
        job.pending_modern_elevated
            .push(make_part(0.0, 0.0, 20.0, 35.0));

        job.seat_pending_modern_elevated(&source);
        assert_eq!(
            job.buildings.len(),
            1,
            "orphan elevated part must be dropped"
        );
        let placed = &job.buildings[0];
        assert!(!placed.temperate, "elevated part must not grow vines");
        assert!(
            (placed.ground_m - 30.0).abs() < 1e-4,
            "part should seat flush onto supporting roof"
        );
        assert!((placed.ground_m + placed.building.height_m - 45.0).abs() < 0.5);
    }

    /// A house stands level with the ground at its door, with the hill up its back; a block with
    /// windows all round, level with the highest ground.
    #[test]
    fn a_house_on_a_slope_stands_level_with_its_door() {
        let mesh = |name| crate::meshes::mesh_index(name).unwrap() as u16;
        // It climbs one in five the way local +z faces for `yaw`, or away from it.
        for yaw in [0.0, 0.7, 2.5] {
            let f = timefly_core::settlement::OrientedRect {
                centre: [0.0, 0.0],
                half: [5.0, 6.0],
                yaw,
            };
            for uphill in [1.0, -1.0] {
                let (s, c) = f64::sin_cos(yaw);
                let ground = |[x, z]: [f64; 2]| (0.2 * uphill * (x * s + z * c)) as f32;
                let floor = |name| {
                    Standing::of(mesh(name), Band::CityHouse).floor_m(
                        &f,
                        -1.2,
                        f.corners().map(ground),
                        ground,
                    )
                };
                let near = |a: Option<f32>, b: f32| a.is_some_and(|a| (a - b).abs() < 1e-3);
                assert!(near(floor("low_rise"), 1.2));
                if uphill > 0.0 {
                    assert!(near(floor("porch_house"), 1.2));
                } else {
                    // The door is at the lowest ground already.
                    assert_eq!(floor("porch_house"), None);
                }
                for sunk in ["mound", "stepped", "hide_tent", "stilt_house", "Aqueduct"] {
                    assert_eq!(floor(sunk), None, "{sunk}");
                }
            }
        }
    }

    #[test]
    fn only_a_cliff_is_too_steep_for_a_generated_house() {
        let plot = timefly_core::settlement::OrientedRect {
            centre: [0.0, 0.0],
            half: [3.3, 5.5],
            yaw: 0.0,
        };
        // San Francisco's steepest streets climb about one in three; the plot is 12.8 m
        // corner to corner.
        assert!(!on_cliff(&plot, 0.0, 4.5));
        assert!(!on_cliff(&plot, 100.0, 108.0));
        assert!(on_cliff(&plot, 0.0, 10.0));
    }

    #[test]
    fn a_friary_on_a_slope_stands_on_a_base_and_never_sinks() {
        use timefly_core::settlement::architecture::Design;
        let b = Building {
            form: Design::Friary.form(),
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
            height_m: 20.0,
            footprint: timefly_core::settlement::OrientedRect {
                centre: [0.0, 0.0],
                half: [18.0, 17.0],
                yaw: 0.0,
            },
        };
        assert!(is_friary(&b));
        // One in ten, up to the east: the uphill wall is embedded no deeper than on the level.
        let (seat, foot) = friary_levels(&b, |[x, _]| (0.1 * x) as f32);
        assert!((seat - (1.8 - BUILDING_EMBED_M)).abs() < 1e-4, "{seat}");
        let edge = -0.1 * (18.0 + PLATFORM_MARGIN_M as f32);
        assert!((foot.expect("a base") - (edge - BUILDING_EMBED_M)).abs() < 1e-4);
        // On level ground it is seated as any other building, with no base.
        let (seat, foot) = friary_levels(&b, |_| 60.0);
        assert!((seat - (60.0 - BUILDING_EMBED_M)).abs() < 1e-4 && foot.is_none());
    }

    #[test]
    fn sloped_hillside_buildings_lift_roofs_above_highest_corner() {
        let b = Building {
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
            height_m: 8.0,
            footprint: timefly_core::settlement::OrientedRect {
                centre: [0.0, 0.0],
                half: [6.0, 6.0],
                yaw: 0.0,
            },
        };
        let mesh = 0; // non-round_house procedural mesh
        let flat_h = drawn_height_m(&b, Band::Any, mesh, 0.0, BUILDING_EMBED_M);
        let slope_h = drawn_height_m(&b, Band::Any, mesh, 0.0, 5.0 + BUILDING_EMBED_M);
        assert!(
            (slope_h - flat_h - 5.0).abs() < 1e-4,
            "procedural hillside building must rise by uphill delta above embed"
        );
        let mapped_h = drawn_height_m(&b, Band::Mapped, mesh, 5.0, 5.0 + BUILDING_EMBED_M);
        assert!(
            (mapped_h - (8.0 + BUILDING_EMBED_M + 5.0)).abs() < 1e-4,
            "mapped hillside building roof must clear highest corner"
        );
    }

    /// Venice's lowest surveyed house, 2.9 m tall, seemed a roof without walls (2026-12-23).
    #[test]
    fn a_low_hipped_house_still_has_a_floor_under_its_eaves() {
        let b = |height_m| Building {
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
            height_m,
            footprint: timefly_core::settlement::OrientedRect {
                centre: [0.0; 2],
                half: [13.0, 12.0],
                yaw: 0.0,
            },
        };
        let drawn = |h, mesh| drawn_height_m(&b(h), Band::Mapped, mesh, 0.0, 0.0);
        let hipped = crate::meshes::HIPPED_MESH;
        assert_eq!(
            drawn(2.9, hipped),
            drawn(crate::meshes::HIPPED_LEAST_M, hipped)
        );
        assert!(drawn(2.9, hipped) * 0.75 > 2.6);
        assert_eq!(drawn(12.0, hipped), 12.0 + BUILDING_EMBED_M);
        let flat = crate::meshes::LOW_RISE_MESH;
        assert_eq!(drawn(2.9, flat), 2.9 + BUILDING_EMBED_M);
    }

    #[test]
    fn detail_tiers_preserve_buildings_and_roofs_while_skipping_chunks_and_street_detail() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let run = |detail| {
            let mut job = TileJob::with_detail(&source, key, detail);
            job.inputs = crate::survey::Inputs::with_modern_test_rows(&[(None, 120)]);
            let lane = [DVec2::new(10., 30.), DVec2::new(32., 30.)];
            crate::roads::access_lane(
                &source,
                &mut job.survey,
                &SurveyGround::<f32>::default(),
                lane[0],
                lane[1],
                6.,
            );
            job.survey
                .lay_street_piece(crate::street_detail::Piece::Paint {
                    corners: [
                        Vec3::new(10., 30., 10.),
                        Vec3::new(12., 30., 10.),
                        Vec3::new(12., 30., 12.),
                        Vec3::new(10., 30., 12.),
                    ],
                    colour: [255, 255, 255],
                });
            while !job.step(&source) {}
            job.finish()
        };
        let far = run(TileDetail::Far);
        let chunks = run(TileDetail::Chunks);
        let street = run(TileDetail::Street);

        assert_eq!(far.survey.detail, TileDetail::Far);
        assert!(far.survey.chunks.is_empty());
        assert_eq!(chunks.survey.detail, TileDetail::Chunks);
        assert!(!chunks.survey.chunks.is_empty());
        assert!(chunks.survey.chunks.values().all(|c| c.street.is_empty()));
        assert_eq!(street.survey.detail, TileDetail::Street);
        assert!(street.survey.chunks.values().any(|c| !c.street.is_empty()));

        assert_eq!(far.buildings.len(), street.buildings.len());
        assert_eq!(chunks.buildings.len(), street.buildings.len());
        assert_eq!(
            far.survey.roofs.pages.len(),
            street.survey.roofs.pages.len()
        );
        assert_eq!(
            chunks.survey.roofs.pages.len(),
            street.survey.roofs.pages.len()
        );
    }

    #[test]
    fn finish_compacts_retained_survey_grounds_to_tile_margin() {
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        let inside = [[100.0, 100.0], [120.0, 100.0], [100.0, 120.0]].map(DVec2::from);
        let straddling = [[-20.0, 100.0], [20.0, 100.0], [0.0, 120.0]].map(DVec2::from);
        let far_outside =
            [[5_000.0, 5_000.0], [5_020.0, 5_000.0], [5_000.0, 5_020.0]].map(DVec2::from);
        for tri in [inside, straddling, far_outside] {
            Arc::make_mut(&mut job.survey.ground).insert(tri);
            Arc::make_mut(&mut job.survey.generated_only).insert(tri);
        }
        let layout = job.finish();
        for g in [&layout.survey.ground, &layout.survey.generated_only] {
            assert!(g.near(105.0, 105.0, 1.0));
            assert!(g.near(-10.0, 105.0, 1.0));
            assert!(!g.near(5_005.0, 5_005.0, 1.0));
        }
    }

    #[test]
    fn city_house_tracks_seated_block_offset_without_promoting_to_beside_wall() {
        use timefly_core::settlement::city::FabricDistrict;
        use timefly_core::settlement::city::fabric::{DISTRICT_CELLS, Surface};
        use timefly_core::settlement::{
            Building, Climate, KitId, OrientedRect, Setting, Site, SiteOrigin, Style, Tier,
        };
        let source = crate::test_support::flat_source_at(0., 0., 30.);
        let basis = source.grid.spec.frame().basis();
        let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
        let centre = basis.local_to_dir(0.0, 0.0);
        let district = FabricDistrict {
            mask: (1 << (DISTRICT_CELLS * DISTRICT_CELLS)) - 1,
            core: 60,
            cell_m: 100.0,
            turn: 0.0,
            per_ha: 30.0,
            main: Surface::Earth,
            lanes: Surface::Earth,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play: None,
            hospital: None,
            school: None,
            worship: None,
            station: None,
            water_tower: false,
            homesteads: false,
            compact: false,
            town: None,
        };
        let site = Site {
            origin: SiteOrigin::Fabric(district),
            tier: Tier::MarketTown,
            kit: KitId(0),
            centre,
            seed: 1,
            buildings: 3,
            city: true,
            farming: false,
            platform_top_m: None,
            setting: Setting {
                axis_yaw: None,
                stretch: 1.0,
            },
            style: Style::Grid,
            room_m: None,
        };
        let house_a = Building {
            footprint: OrientedRect {
                centre: [-10.0, 0.0],
                half: [4.0, 4.0],
                yaw: 0.0,
            },
            height_m: 8.0,
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let house_edge = Building {
            footprint: OrientedRect {
                centre: [-26.0, 0.0],
                half: [4.0, 4.0],
                yaw: 0.0,
            },
            height_m: 8.0,
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let house_b = Building {
            footprint: OrientedRect {
                centre: [40.0, 0.0],
                half: [4.0, 4.0],
                yaw: 0.0,
            },
            height_m: 8.0,
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let mass_ok = Building {
            footprint: OrientedRect {
                centre: [0.0, 0.0],
                half: [20.0, 20.0],
                yaw: 0.0,
            },
            height_m: 8.0,
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let mass_rejected = Building {
            footprint: OrientedRect {
                centre: [45.0, 0.0],
                half: [20.0, 20.0],
                yaw: 0.0,
            },
            height_m: 8.0,
            form: FORM_HOUSE,
            material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let laid = Layout {
            buildings: vec![house_a, house_edge, house_b],
            masses: vec![mass_ok, mass_rejected],
            ..Layout::default()
        };
        // Block the second mass's corner via survey ground so seat_one rejects it while
        // leaving house_b itself unblocked.
        Arc::make_mut(&mut job.survey.ground).insert([
            DVec2::new(60.0, -15.0),
            DVec2::new(64.0, -15.0),
            DVec2::new(62.0, -11.0),
        ]);
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let placement = Placement::of_site(&site, Climate::Temperate);
        job.sites.push((site, laid));
        let mut seat = Seating {
            index: 0,
            carry,
            climate: Climate::Temperate,
            first: 0,
            next: 0,
            next_pad: 0,
            walled: Vec::new(),
            seated_masses: vec![None; 2],
        };
        job.seat_structures(
            &source,
            &basis,
            &mut seat,
            &placement,
            &SurveyGround::default(),
            5,
        );
        assert!(seat.seated_masses[0].is_some());
        assert!(seat.seated_masses[1].is_none());
        let seated_a = job
            .buildings
            .iter()
            .find(|b| (b.building.footprint.centre[0] + 10.0).abs() < 1.0)
            .expect("house_a");
        let seated_edge = job
            .buildings
            .iter()
            .find(|b| (b.building.footprint.centre[0] + 26.0).abs() < 1.0)
            .expect("house_edge");
        let seated_b = job
            .buildings
            .iter()
            .find(|b| (b.building.footprint.centre[0] - 40.0).abs() < 1.0)
            .expect("house_b");
        assert_eq!(seated_a.band, Band::CityHouse);
        assert!((seated_a.block_offset[0] - 10.0).abs() < 1e-3);
        assert_eq!(seated_edge.band, Band::CityHouse);
        assert!((seated_edge.block_offset[0] - 26.0).abs() < 1e-3);
        assert_eq!(seated_b.band, Band::CityHouse);
        assert_eq!(seated_b.block_offset, [0.0; 3]);
    }

    /// The saloons of a town of the West, each with a name of its own there.
    #[test]
    fn the_saloons_of_a_town_have_different_names() {
        let source = crate::test_support::flat_source_at(39.4, -104.3, 30.);
        let basis = source.grid.spec.frame().basis();
        let mut most = 0;
        for seed in 0..60 {
            let site = Site {
                origin: SiteOrigin::Documented(0),
                tier: timefly_core::settlement::Tier::Town,
                kit: timefly_core::settlement::KitId(0),
                centre: basis.local_to_dir(0.0, 0.0),
                seed,
                buildings: 200,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: timefly_core::settlement::Setting::OPEN,
                style: Style::Frontier,
                room_m: None,
            };
            let laid = frontier_town::layout(&site);
            let looks = laid.buildings.iter().enumerate().filter_map(|(i, b)| {
                assert_eq!(look_of((&site, &laid), i, b, |_| None), None);
                look_of((&site, &laid), i, b, |b| Some(*b))
            });
            let names: Vec<u32> = looks.map(|s| s % frontier_town::SALOON_NAMES).collect();
            let apart: std::collections::HashSet<_> = names.iter().collect();
            assert_eq!(apart.len(), names.len());
            most = most.max(names.len());
        }
        assert!(most > 4, "{most}");
    }

    /// A small present-day town no mapped street comes near draws its own; one beside mapped
    /// streets, and one of an older style, draw none.
    #[test]
    fn small_modern_towns_off_the_mapped_streets_draw_their_own() {
        use timefly_core::settlement::{Climate, KitId, Setting, Site, SiteOrigin, Tier};
        let source = crate::test_support::flat_source_at(39.4, -76.3, 30.);
        let basis = source.grid.spec.frame().basis();
        let strips = |style, mapped: bool| {
            let mut job = TileJob::new(&source, SettlementTileKey { ix: 0, iz: 0 });
            let site = Site {
                origin: SiteOrigin::Documented(0),
                tier: Tier::Town,
                kit: KitId(0),
                centre: basis.local_to_dir(0.0, 0.0),
                seed: 7,
                buildings: 300,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: Setting::OPEN,
                style,
                room_m: None,
            };
            let age = source.grid.spec.snapshot;
            let laid = timefly_core::settlement::architecture::regional_layout(&site, age);
            let paths = laid.paths.len();
            let carry = SiteCarry::new(&basis, &site).unwrap();
            job.sites.push((site, laid));
            if mapped {
                let [a, b] = [DVec2::new(20., 10.), DVec2::new(60., 10.)];
                Arc::make_mut(&mut job.survey.streets).insert(1, a, b, 4.);
            }
            let seat = Seating {
                index: 0,
                carry,
                climate: Climate::Temperate,
                first: 0,
                next: 0,
                next_pad: 0,
                walled: Vec::new(),
                seated_masses: Vec::new(),
            };
            let roofs = SurveyGround::default();
            job.seat_access_lanes(&source, &basis, &seat, &roofs, 0, paths);
            let chunks = job.survey.chunks.values();
            (
                job.lays_streets(&basis, &seat),
                chunks.map(|c| c.roads.len()).sum::<usize>(),
            )
        };
        let (own, laid) = strips(Style::Metro, false);
        assert!(own && laid > 100, "{laid}");
        let (own, laid) = strips(Style::Frontier, false);
        assert!(own && laid > 10, "{laid}");
        assert!(strips(Style::Frontier, true).0);
        assert!(!strips(Style::Metro, true).0);
        assert!(!strips(Style::Plain, false).0);
    }

    /// A wall finds every block side it may stand on, in the order they were laid, and reads few
    /// others.
    #[test]
    fn a_wall_finds_the_block_sides_beside_it() {
        let edges: Vec<BlockEdge> = (0..40_000)
            .map(|k| {
                let turn = DVec2::from_angle(f64::from(k) * 2.4);
                let a = DVec2::new(f64::from(k % 200), f64::from(k / 200)) * 40.0 - 4_000.0;
                (a, a + turn * f64::from(k % 97 + 3), turn.perp(), 2.0)
            })
            .collect();
        let index = BlockEdges::of(&edges);
        let gap = |&(a, b, ..): &BlockEdge, p: DVec2| {
            let along = (p - a).dot(b - a) / (b - a).length_squared();
            p.distance(a.lerp(b, along.clamp(0.0, 1.0)))
        };
        let mut found = 0;
        for k in 0..200 {
            let (a, b, out, _) = edges[k * 199];
            let p = a.lerp(b, 0.3) + out * (k % 5) as f64 * 0.6;
            let near: Vec<_> = index.beside(p).collect();
            assert!(near.len() < 100, "{}", near.len());
            let touching = |e: &&BlockEdge| gap(e, p) <= BlockEdges::REACH_M;
            let all: Vec<_> = edges.iter().filter(touching).collect();
            found += all.len();
            assert_eq!(near.iter().filter(touching).collect::<Vec<_>>(), all);
        }
        assert!(found >= 200, "{found}");
    }

    #[test]
    fn unkerbed_urban_districts_emit_shop_block_edges_from_masses() {
        use timefly_core::settlement::city::fabric::{DISTRICT_CELLS, Surface};
        use timefly_core::settlement::{KitId, OrientedRect, Setting, Tier};
        let source = crate::test_support::flat_source_at(41.90, 12.50, 10.0);
        let basis = source.grid.spec.frame().basis();
        let centre = basis.local_to_dir(0.0, 0.0);
        let make_site = |style: Style, homesteads: bool| {
            let district = timefly_core::settlement::city::fabric::District {
                mask: (1u32 << (DISTRICT_CELLS * DISTRICT_CELLS)) - 1,
                core: 200,
                cell_m: 100.0,
                turn: 0.0,
                per_ha: 100.0,
                main: Surface::Stone,
                lanes: Surface::Stone,
                temple: None,
                bazaars: 0,
                port: false,
                carthage: false,
                atlas: None,
                play: None,
                hospital: None,
                school: None,
                worship: None,
                station: None,
                water_tower: false,
                homesteads,
                compact: false,
                town: None,
            };
            let site = Site {
                origin: SiteOrigin::Fabric(district),
                tier: Tier::MarketTown,
                kit: KitId(0),
                centre,
                seed: 1,
                buildings: 4,
                city: true,
                farming: false,
                platform_top_m: None,
                setting: Setting::OPEN,
                style,
                room_m: None,
            };
            let mass = Building {
                footprint: OrientedRect {
                    centre: [0.0, 0.0],
                    half: [20.0, 20.0],
                    yaw: 0.0,
                },
                height_m: 7.0,
                form: FORM_HOUSE,
                material: timefly_core::settlement::layout::MATERIAL_BAKED_BRICK,
            };
            let laid = Layout {
                masses: vec![mass],
                ..Layout::default()
            };
            (site, laid)
        };

        let empty_survey = crate::survey::Survey::default();
        // None of these towns has pavements.
        let bare = |site, survey: &crate::survey::Survey| {
            let (paved, bare) = collect_gen_block_edges(&[site], survey, &basis);
            assert!(paved.is_empty());
            bare
        };
        let castrum = bare(make_site(Style::Castrum, false), &empty_survey);
        assert_eq!(castrum.len(), 4);
        assert!(bare(make_site(Style::Castrum, true), &empty_survey).is_empty());
        assert!(bare(make_site(Style::Plaza, false), &empty_survey).is_empty());

        let mut covered_survey = crate::survey::Survey::default();
        Arc::make_mut(&mut covered_survey.ground).insert([
            DVec2::new(-5.0, -5.0),
            DVec2::new(5.0, -5.0),
            DVec2::new(0.0, 5.0),
        ]);
        assert!(bare(make_site(Style::Castrum, false), &covered_survey).is_empty());
    }
}
