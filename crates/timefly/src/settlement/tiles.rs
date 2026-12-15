//! Streaming settlement tiles around the fly (M5 plan D7, Task 12): the shell over
//! [`timefly_core::settlement`].
//!
//! - **What is needed.** Square tiles of [`SETTLEMENT_TILE_M`] on a grid from the region's
//!   centre, every one whose nearest point is within [`BUILDING_BLOCK_RANGE_M`] of the camera
//!   along the ground ([`needed_settlement_tiles`]), nearest first.
//! - **Placing** ([`place_settlement_tile`], pure): the tile's sites ([`sites_in`]), each laid out
//!   ([`layout`]) and turned into the region's frame ([`SettlementField`]), each building seated
//!   on the drawn ground (the lowest of its centre and corners, less [`BUILDING_EMBED_M`]).
//!   Natively one [`AsyncComputeTaskPool`] task per tile, at most [`MAX_SETTLEMENT_TILES_IN_FLIGHT`]
//!   at once; on the web the nearest tile is placed on the main thread while the frame's
//!   [`WEB_SETTLEMENT_BUDGET_MS`] lasts (a tile is a few sites, so one tile is the smallest step).
//! - **Stale results.** Every placement carries the generation it was started in; clearing
//!   (a new grid, a snapshot change, leaving the region) starts a new generation, and a result of
//!   another generation is dropped ([`SettlementTiles::accepts`]).
//! - **Drawing** ([`super::pools`]): a placed tile gets one entity anchored at its corner and, under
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

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};
use std::time::Duration;
use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::params::Params;

use bevy::math::{DVec2, DVec3};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::culture::{Chronology, Regions};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::render_to_geo;
use timefly_core::landuse::{Arrival, LandUseSteps, sample};

use crate::landuse::LandUse;
use timefly_core::settlement::city::playgrounds::Playground;
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::city::{footprint, harappan, skyline};
use timefly_core::settlement::layout::{FORM_HOUSE, FORM_MOUND, FORM_SPHERE, MATERIAL_MONUMENT};
use timefly_core::settlement::{
    Building, Climate, DocumentedSite, Layout, SettlementField, Site, SiteCarry, SiteInputs,
    SiteOrigin, SiteScan, SiteTile, Style, WaterFit, add_landing, architecture::regional_layout,
    climate_at, first_farming, shipped_sites,
};
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_core::worldgen::generate::RegionGrid;

use super::frontages::StreetFit;
use super::kits::{KitTable, shipped_kits};
use super::meshes::{carthage_court, courtyard_share, height_scale};
use super::{BUILDING_FULL_RANGE_M, CITY_BAND_M, CITY_NEAR_RANGE_M, TIER_BAND_M};
use crate::region::RegionSnapshotChanged;
use crate::scene::BUILDING_BLOCK_RANGE_M;
use crate::scene::PlantView;
use crate::scene::{SETTLEMENT_TILE_M, SITE_REACH_M};
use crate::terrain::clearings::{CLEARING_BUCKET_M, TerrainClearings};

/// How far (m) from a region's centre its mapped playgrounds are read.
pub const MAPPED_PLAYGROUND_REACH_M: f64 = 200_000.0;
/// The share of a mapped playground's halves that must be clear of mapped buildings: a mapped
/// play area may touch the buildings round it, but not stand on them.
pub const MAPPED_PLAYGROUND_CORE: f64 = 0.6;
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
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SettlementTileKey {
    pub ix: i64,
    pub iz: i64,
}

impl SettlementTileKey {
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
/// kit's mesh for its form in its site's climate, [`super::kits::KitFamily::mesh`]). On a raised
/// site ([`Site::platform_top_m`](timefly_core::settlement::Site)) it stands on a mud-brick
/// platform from `platform_base_m` up to `ground_m`, [`PLATFORM_MARGIN_M`] wider all round.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PlacedBuilding {
    pub building: Building,
    pub ground_m: f32,
    pub seed: u32,
    pub kit: timefly_core::settlement::KitId,
    /// Its mesh's index in [`super::meshes::MESHES`].
    pub mesh: u16,
    pub platform_base_m: Option<f32>,
    /// Its platform is faced in stone (the kit's baked brick), not mud brick: a Tairona
    /// terrace ([`terrace_levels`]) or a Diquís house mound faced with river cobbles.
    pub stone_platform: bool,
    /// Site climate permits climbing ivy on masonry.
    pub temperate: bool,
    /// Which tiers draw it, and how far.
    pub band: Band,
}

/// Which tiers draw a placed building, and how far ([`Band::block_reach`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Band {
    /// Full, then block, out to [`BUILDING_BLOCK_RANGE_M`].
    #[default]
    Any,
    /// An individually mapped skyline roof, preferred for full meshes and comparable block sizes.
    Mapped,
    /// A detached house keeps its own roof beyond the city block transition.
    Detached,
    /// A city district's house: full, then block, out to [`CITY_NEAR_RANGE_M`].
    CityHouse,
    /// A city street block's box ([`Layout::masses`]): block only, from [`CITY_NEAR_RANGE_M`]
    /// out to [`BUILDING_BLOCK_RANGE_M`].
    CityBlock,
}

impl Band {
    /// Whether the full tier draws it.
    pub fn full(self) -> bool {
        self != Band::CityBlock
    }

    /// The distances (m) between which the block tier draws it: its start and end crossfades'
    /// middles.
    pub fn block_reach(self) -> (f32, f32) {
        match self {
            Band::Any | Band::Mapped | Band::Detached => {
                (BUILDING_FULL_RANGE_M, BUILDING_BLOCK_RANGE_M)
            }
            Band::CityHouse => (BUILDING_FULL_RANGE_M, CITY_NEAR_RANGE_M),
            Band::CityBlock => (CITY_NEAR_RANGE_M, BUILDING_BLOCK_RANGE_M),
        }
    }
}

/// Whether a city district's building is one of its landmarks (a parish church, a ringed
/// city's temple and gateway: [`timefly_core::settlement::city::fabric`]), which no block box stands
/// in for, rather than a house.
pub fn city_landmark(b: &Building) -> bool {
    b.material == MATERIAL_MONUMENT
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

impl PlacedBuilding {
    fn style_mapped_house(&mut self, source: &SettlementSource, survey: &super::survey::Survey) {
        use timefly_core::settlement::architecture::Design;
        let spec = &source.grid.spec;
        if self.building.form == FORM_HOUSE
            && let Some(lot) = survey.streets.brownstone(
                self.building.footprint,
                self.building.height_m,
                &spec.frame().basis(),
                spec.snapshot.calendar_year(),
            )
        {
            self.building.footprint = lot;
            self.building.form = Design::Brownstone.form();
            self.mesh = super::meshes::regional_index(Design::Brownstone);
        }
    }

    /// Its colliders: a box over its footprint from its base to its top, and its platform's.
    /// A hall whose roof overhangs its walls ([`super::meshes::eaves`]) has two instead: its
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
        let brownstone = self.building.form == Design::Brownstone.form();
        let stilts = super::meshes::MESHES[usize::from(self.mesh)] == "stilt_house";
        let aqueduct = self.mesh == super::meshes::regional_index(Design::Aqueduct);
        // A hall whose roof overhangs its walls: the walls below its eaves, the roof above
        // ([`super::meshes::eaves`]). Every other form fills its footprint up to its top.
        let eaves = super::meshes::eaves(self.mesh).filter(|_| {
            !(stilts || aqueduct || brownstone || passage.is_some())
                && courtyard_share(self.mesh).is_none()
                && ![Design::Stockyard, Design::Factory]
                    .into_iter()
                    .any(|d| self.mesh == super::meshes::regional_index(d))
        });
        let parts = if stilts {
            use super::meshes::{STILT_POST, STILT_POST_INSET};
            let side = f64::from(STILT_POST);
            let k = 1. - 2. * f64::from(STILT_POST_INSET) - side;
            [(1., 1.), (-1., 1.), (1., -1.), (-1., -1.)]
                .map(|(x, z)| Some(([x * k * hx, z * k * hz], [side * hx, side * hz])))
        } else if aqueduct {
            [-0.87, -0.29, 0.29, 0.87].map(|x| Some(([x * hx, 0.], [0.13 * hx, 0.29 * hz])))
        } else if brownstone {
            let end = f64::from(super::meshes::FRONT);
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
        // The stockyard is open at the gate and throughout its interior.
        let pen = Design::from_form(self.building.form) == Some(Design::Stockyard);
        let parts = if pen {
            [
                Some(([0., -0.96 * hz], [hx, 0.04 * hz])),
                Some(([0., 0.96 * hz], [hx, 0.04 * hz])),
                Some(([0.96 * hx, 0.], [0.04 * hx, 0.94 * hz])),
                Some(([-0.96 * hx, -0.6 * hz], [0.04 * hx, 0.34 * hz])),
            ]
        } else {
            parts
        };
        let gate = pen.then_some(([-0.96 * hx, 0.6 * hz], [0.04 * hx, 0.34 * hz]));
        let factory = self.building.form == Design::Factory.form();
        let roof = if stilts {
            h * super::meshes::STILT_FLOOR
        } else if aqueduct {
            h * 0.78
        } else if factory {
            h * super::meshes::FACTORY_ROOF
        } else if let Some(e) = eaves {
            h * e.underside
        } else {
            h
        };
        let building = parts
            .into_iter()
            .flatten()
            .chain(gate)
            .map(move |rect| part(rect, roof));
        let stack = factory.then(|| part(([0.68 * hx, -0.70 * hz], [0.12 * hx, 0.12 * hz]), h));
        let platform = self.platform_base_m.map(|base| {
            let half_h = (self.ground_m - base) / 2.0;
            Obstacle::OrientedBox {
                centre_m: DVec3::new(f.centre[0], f64::from(base + half_h), f.centre[1]),
                half_m: Vec3::new(
                    (f.half[0] + PLATFORM_MARGIN_M) as f32,
                    half_h,
                    (f.half[1] + PLATFORM_MARGIN_M) as f32,
                ),
                yaw: f.yaw as f32,
            }
        });
        // The raised room or aqueduct channel, above the open bays.
        let overhead = if stilts {
            Some((super::meshes::STILT_FLOOR, 1.))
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
        let stoop = brownstone.then(|| {
            let end = f64::from(super::meshes::FRONT);
            part(
                (
                    [-2. * hx / 3., (end + 0.5) * hz],
                    [0.28 * hx, (0.5 - end) * hz],
                ),
                h * (super::meshes::STOOP + 0.08),
            )
        });
        // Carry the inclined soffit into the solid channel at y=0.77.
        // Even the lowest corner reaches it, and the highest stays below the roof.
        let shoulders = aqueduct
            .then(|| super::meshes::building_transform(&self.building, self.ground_m))
            .into_iter()
            .flat_map(move |world| {
                super::meshes::arch_soffits().flat_map(move |face| {
                    let depth = 0.27 * h;
                    let p = face.map(|v| world.transform_point(v) + Vec3::Y * depth);
                    [[0, 1, 2], [0, 2, 3]].map(|indices| Obstacle::Slab {
                        top: indices.map(|i| p[i]),
                        bottom: timefly_core::flight::obstacles::SlabBottom::Depth(depth),
                    })
                })
            });
        building
            .chain(shoulders)
            .chain(stoop)
            .chain(stack)
            .chain(lintel)
            .chain(canopy)
            .chain(platform)
    }
}

/// A placed tile: its sites and layouts (for the plants' reservation) and its buildings.
#[derive(Clone, Debug, Default)]
pub struct TileLayout {
    pub(super) survey: super::survey::Survey,
    pub sites: Vec<(Site, Layout)>,
    pub buildings: Vec<PlacedBuilding>,
    /// Its sites' and its mapped playgrounds that stand (region-local, [`super::playgrounds`]).
    pub playgrounds: Vec<super::playgrounds::PlacedPlayground>,
    /// Its mapped playgrounds' parks, which belong to no site, for the paint
    /// ([`SettlementField::with_playgrounds`]).
    pub mapped_playgrounds: Vec<Playground>,
}

impl TileLayout {
    pub(crate) fn pier_decks(&self) -> &timefly_core::settlement::city::survey::SurveyGround {
        &self.survey.decks
    }
    pub(crate) fn industrial_ports(&self) -> &[(u64, timefly_core::maritime::harbours::Shore)] {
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
    // Only these local slopes need the finer road mesh. Cache them once
    // per region rather than searching all landmarks for every road.
    pub(super) terrace_slopes: Arc<[(DVec2, f64)]>,
    rails: Option<Arc<crate::railways::RailClearance>>,
    pub grid: Arc<RegionGrid>,
    pub settings: LodSettings,
    pub kits: &'static KitTable,
    pub documented: &'static [DocumentedSite],
    city_footprints: Arc<Vec<footprint::CityFootprint>>,
    mapped_skyline: Arc<RwLock<SkylineFootprints>>,
    pub first_farming: Option<timefly_core::deep_time::YearsBp>,
    pub landuse: LandUseSteps,
    /// The region's mapped playgrounds ([`timefly_core::settlement::city::mapped_playgrounds`]), read
    /// when a tile first streams present-day buildings.
    mapped_playgrounds: std::sync::OnceLock<Vec<Playground>>,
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
        let walls: Vec<&timefly_core::landmarks::lines::Sections> =
            walls.into_iter().chain([&*city_walls]).collect();
        // Painted canals (Amsterdam's) and every other canal keep houses and plants off
        // their water and banks.
        let works = timefly_core::works::Works::for_region_with(&grid.spec, &walls)
            .with_canals(crate::region::canals::courses(), &grid.spec);
        let terrace_slopes = works
            .landmarks()
            .filter(|p| matches!(p.stage.params, Params::TerracedWater(_)))
            .map(|p| (p.centre, p.half.length() + 150.))
            .collect();
        SettlementSource {
            works: Arc::new(works),
            terrace_slopes,
            rails: None,
            landuse,
            first_farming: first_farming(Chronology::shipped(), Regions::shipped(), centre),
            city_footprints: footprint::region_footprints(&grid),
            mapped_skyline: Default::default(),
            grid,
            settings,
            kits: shipped_kits(),
            documented: shipped_sites(),
            mapped_playgrounds: std::sync::OnceLock::new(),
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

/// A hash of a building's place, its seed (the texture's offset and weathering).
fn building_seed(b: &Building) -> u32 {
    let q = |v: f64| (v * 10.0).round() as i64 as u64;
    let mut h = q(b.footprint.centre[0]).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ q(b.footprint.centre[1]).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (h >> 32) as u32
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

/// The time-boxed placement stops before a step while the longest step of late would overrun
/// the budget; that estimate keeps this share of itself from one frame to the next, so one long
/// step makes the next frames careful and then fades.
pub const STEP_ESTIMATE_DECAY: f64 = 0.95;
/// A further step runs only while the time spent plus this many times the longest step of late
/// fits the budget: a step may run somewhat longer than any before it.
pub const STEP_HEADROOM: f64 = 1.5;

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
    inputs: super::survey::Inputs,
    survey: super::survey::Survey,
    // Accepted ground-level parts that supersede a lower skyline proxy.
    // This index lives only while fitting the tile's existing districts.
    replacements: SurveyGround,
    key: SettlementTileKey,
    stage: Stage,
    /// The sites found, last first (popped in the scan's order).
    found: Vec<Site>,
    /// The sites fitted to the water, with their layouts.
    sites: Vec<(Site, Layout)>,
    buildings: Vec<PlacedBuilding>,
    playgrounds: Vec<super::playgrounds::PlacedPlayground>,
    mapped_playgrounds: Vec<Playground>,
}

#[derive(Clone)]
enum Stage {
    Scan(SiteScan),
    /// Prepare one neighboring source district per step before seating any generated roofs.
    MappedNeighbours(Vec<Site>),
    /// Laying out the next found site.
    Layout,
    Frontages(Box<StreetFit>),
    Infill(Box<super::suburbs::Infill>),
    Fit(Site, WaterFit),
    /// Seating site `next` (its field next).
    Field {
        next: usize,
    },
    Seat(Seating),
    Done,
}

/// Site `index`'s buildings being seated, carried into the region's frame by `carry`.
#[derive(Clone)]
struct Seating {
    index: usize,
    carry: SiteCarry,
    climate: Climate,
    /// Its first building in the tile's list, and its next to seat.
    first: usize,
    next: usize,
}

/// Common seating for site layouts and streamed, region-local metro wings.
struct Placement {
    kit: timefly_core::settlement::KitId,
    climate: Climate,
    style: Style,
    platform_top_m: Option<f32>,
    urban: bool,
    carthage: bool,
}

impl Placement {
    fn seat(
        &self,
        source: &SettlementSource,
        survey: &super::survey::Survey,
        skyline: &SurveyGround<f32>,
        b: Building,
        band: Band,
    ) -> Option<PlacedBuilding> {
        let family = source.kits.family(self.kit);
        let (b, band) = if band == Band::Mapped {
            (b, band)
        } else {
            survey.factory_zones.fit(b, band, self.urban)?
        };
        let f = &b.footprint;
        if (band != Band::Mapped
            && (source
                .rails
                .as_ref()
                .is_some_and(|rails| rails.overlaps_footprint(f.centre, f.half, f.yaw))
                || skyline.overlaps(f)
                || survey.blocks.overlaps(f)
                || survey.generated_only.overlaps(f)))
            || survey.ground.overlaps(f)
            || std::iter::once(f.centre).chain(f.corners()).any(|[x, z]| {
                source.works.reserved(x, z)
                    || (band != Band::Mapped
                        && source.grid.surveyed_land().at(x, z).is_some_and(|cover| {
                            cover != timefly_core::region::land_cover::Cover::Urban
                        }))
                    || source.works.in_precinct(x, z)
                    || (b.form == timefly_core::settlement::architecture::Design::Factory.form()
                        && timefly_core::maritime::harbours::drawn_water_depth(
                            &source.grid,
                            DVec2::new(x, z),
                        )
                        .1 > 0.)
            })
            || source.works.overlaps_landmark(
                DVec2::from(f.centre),
                DVec2::new(f.yaw.cos(), -f.yaw.sin()),
                DVec2::from(f.half),
            )
            || source.works.overlaps_canal(
                DVec2::from(f.centre),
                DVec2::new(f.yaw.cos(), -f.yaw.sin()),
                DVec2::from(f.half),
            )
        {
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
        let (ground, highest) = std::iter::once(b.footprint.centre)
            .chain(b.footprint.corners())
            .map(ground_at)
            .fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(h), hi.max(h)));
        // A measured wing straddling the join needs its roof above both
        // surfaces. Only extend the wall down to the dry side of the join.
        let grade = if band == Band::Mapped {
            survey
                .shore
                .roof_height(f)
                .map_or(ground, |h| ground.max(h))
        } else {
            ground
        };
        let base = ground - BUILDING_EMBED_M;
        let terrace = self.style == Style::Terraces;
        // Each measured wing is already solid. A kit's porch or courtyard house
        // would cut a second courtyard or add a porch outside that footprint.
        let mesh = if band == Band::Mapped && b.form == FORM_HOUSE {
            super::meshes::LOW_RISE_MESH
        } else if self.carthage
            && band != Band::CityBlock
            && b.form == timefly_core::settlement::layout::FORM_COURTYARD_HOUSE
        {
            carthage_court(
                b.material == timefly_core::settlement::layout::MATERIAL_MUD_BRICK,
                b.footprint.half[0] < 8.0,
            )
        } else {
            family.mesh(b.form, self.climate)
        };
        // A raised site's buildings stand on platforms up to its flood margin, where
        // the ground under them lies below it; a Tairona house on its own terrace,
        // level with the highest ground under it, walled down to the lowest under
        // the terrace's edge. A stone sphere rests on the ground itself.
        let (ground_m, platform_base_m) = match self.platform_top_m {
            _ if b.form == FORM_SPHERE => (base, None),
            Some(top) if top > ground => (top, Some(base)),
            _ if terrace => terrace_levels(&b, ground_at),
            _ => (base, None),
        };
        let stone_platform = matches!(self.style, Style::Terraces | Style::Spheres);
        // Drawn (and collided) at its mesh's height: a house on stilts stands taller
        // than the layout's house.
        let b = Building {
            height_m: if band == Band::Mapped {
                // Survey heights are measured from grade. Extend the foundation
                // down without lowering the roof that supports a raised part.
                b.height_m + BUILDING_EMBED_M + (grade - ground)
            } else if super::meshes::MESHES[usize::from(mesh)] == "round_house" {
                // The floor is embedded downhill. Allow for the uphill ground
                // when scaling the walls, so a doorway still fits below the eaves.
                super::meshes::round_house_height(b.height_m, highest - ground_m)
            } else {
                b.height_m * height_scale(mesh)
            },
            ..b
        };
        // A street block's box carries its houses' grain in its seed.
        let seed = match band {
            Band::CityBlock => {
                let g = timefly_core::settlement::city::fabric::grain(self.style);
                let packed = g.fill == timefly_core::settlement::city::fabric::Fill::Packed;
                super::material::city_block_seed(building_seed(&b), g.house_m, packed)
            }
            _ => building_seed(&b),
        };
        Some(PlacedBuilding {
            building: b,
            ground_m,
            seed,
            kit: self.kit,
            mesh,
            platform_base_m,
            stone_platform,
            temperate: self.climate == Climate::Temperate,
            band,
        })
    }
}

impl TileJob {
    /// The job placing `key`.
    pub fn new(source: &SettlementSource, key: SettlementTileKey) -> TileJob {
        let scan = with_inputs(source, |inputs| SiteScan::new(inputs, key.rect()));
        TileJob {
            inputs: Default::default(),
            survey: Default::default(),
            replacements: SurveyGround::default(),
            key,
            stage: Stage::Scan(scan),
            found: Vec::new(),
            sites: Vec::new(),
            buildings: Vec::new(),
            playgrounds: Vec::new(),
            mapped_playgrounds: Vec::new(),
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
            Stage::Done => "done",
        }
    }

    /// One step; `true` once the tile is placed ([`TileJob::finish`]).
    pub fn step(&mut self, source: &SettlementSource) -> bool {
        if self.inputs.pending() {
            self.inputs
                .step(source, self.key, &mut self.survey, &mut self.buildings);
            return false;
        }
        let basis = source.grid.spec.frame().basis();
        let stage = std::mem::replace(&mut self.stage, Stage::Done);
        self.stage = match stage {
            Stage::Scan(mut scan) => {
                if with_inputs(source, |inputs| scan.step(inputs)) {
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
                } else {
                    Stage::Scan(scan)
                }
            }
            Stage::MappedNeighbours(mut sites) => match sites.pop() {
                Some(site) => {
                    source.index_mapped_district(&site);
                    Stage::MappedNeighbours(sites)
                }
                None if self.inputs.has_modern() => {
                    self.step_modern(source);
                    if !self.inputs.has_modern() {
                        // The tile's present-day buildings are in: its mapped playgrounds
                        // stand between them.
                        self.seat_mapped_playgrounds(source);
                    }
                    Stage::MappedNeighbours(sites)
                }
                None => Stage::Layout,
            },
            Stage::Layout => match self.found.pop() {
                Some(site) => {
                    let age = source.grid.spec.snapshot;
                    if let Some(d) = super::suburbs::district(&site)
                        && let Some(carry) = SiteCarry::new(&basis, &site)
                    {
                        Stage::Infill(Box::new(super::suburbs::Infill::new(
                            d,
                            site,
                            &basis,
                            &carry,
                            &self.survey,
                        )))
                    } else {
                        let laid = regional_layout(&site, age);
                        if StreetFit::eligible(&site, &self.survey.streets)
                            && let Some(carry) = SiteCarry::new(&basis, &site)
                        {
                            Stage::Frontages(Box::new(StreetFit::new(site, laid, carry)))
                        } else {
                            Stage::Fit(site, WaterFit::new(&site, laid))
                        }
                    }
                }
                None => Stage::Field { next: 0 },
            },
            Stage::Infill(mut job) => match job.step(BUILDINGS_PER_STEP / 4) {
                Some(layout) => Stage::Fit(job.site, WaterFit::new(&job.site, layout)),
                None => Stage::Infill(job),
            },
            Stage::Frontages(mut fit) => {
                if fit.step(&self.survey, &basis, BUILDINGS_PER_STEP) {
                    let StreetFit { site, layout, .. } = *fit;
                    Stage::Fit(site, WaterFit::new(&site, layout))
                } else {
                    Stage::Frontages(fit)
                }
            }
            Stage::Fit(site, mut fit) => {
                match with_inputs(source, |inputs| fit.step(inputs, BUILDINGS_PER_STEP)) {
                    Some(fitted) => {
                        if let Some(mut l) = fitted {
                            with_inputs(source, |inputs| {
                                add_landing(inputs, &site, &mut l);
                                timefly_core::settlement::farms::fit_farm(inputs, &site, &mut l);
                            });
                            self.sites.push((site, l));
                        }
                        Stage::Layout
                    }
                    None => Stage::Fit(site, fit),
                }
            }
            Stage::Field { next } => match self.sites.get(next) {
                // A site with no place in the region seats nothing.
                Some(pair) => match SiteCarry::new(&basis, &pair.0) {
                    None => Stage::Field { next: next + 1 },
                    Some(carry) => {
                        let age = source.grid.spec.snapshot;
                        let climate = basis
                            .dir_to_local(pair.0.centre)
                            .map_or(Climate::Temperate, |(x, z)| {
                                climate_at(&source.grid, age, x, z, pair.0.seed)
                            });
                        Stage::Seat(Seating {
                            index: next,
                            carry,
                            climate,
                            first: self.buildings.len(),
                            next: 0,
                        })
                    }
                },
                None => Stage::Done,
            },
            Stage::Seat(mut seat) => {
                let (site, laid) = &self.sites[seat.index];
                let placement = Placement {
                    kit: site.kit,
                    climate: seat.climate,
                    style: site.style,
                    platform_top_m: site.platform_top_m,
                    carthage: matches!(site.origin, SiteOrigin::Fabric(d) if d.carthage),
                    urban: site.tier >= timefly_core::settlement::Tier::MarketTown,
                };
                // The houses, then a city district's block boxes. A district's landmark (its
                // parish church, a ringed city's temple) has no box of its own, so it draws as
                // any building does, out to the block range, not only as near as the houses.
                let houses = laid.buildings.len();
                let structures = houses + laid.masses.len();
                let city = matches!(site.origin, SiteOrigin::Fabric(_));
                let detached = super::suburbs::district(site).is_some();
                let mapped = matches!(site.origin, SiteOrigin::Skyline(d)
                    if timefly_core::settlement::city::skyline::has_mapped_footprints(d));
                let skyline = source.mapped_skyline.read().unwrap();
                let count = structures + if detached { laid.paths.len() } else { 0 };
                let end = (seat.next + BUILDINGS_PER_STEP).min(count);
                for (b, band) in (seat.next..end.min(structures))
                    .map(|i| match i.checked_sub(houses) {
                        None if detached => (&laid.buildings[i], Band::Detached),
                        None if city && !city_landmark(&laid.buildings[i]) => {
                            (&laid.buildings[i], Band::CityHouse)
                        }
                        None if mapped => (&laid.buildings[i], Band::Mapped),
                        None => (&laid.buildings[i], Band::Any),
                        Some(j) => (&laid.masses[j], Band::CityBlock),
                    })
                    .filter_map(|(b, band)| Some((seat.carry.building(&basis, b)?, band)))
                {
                    if band == Band::Mapped && self.replacements.overlaps(&b.footprint) {
                        continue;
                    }
                    if let Some(mut placed) =
                        placement.seat(source, &self.survey, &skyline.roofs, b, band)
                    {
                        if placed.band == Band::Mapped {
                            placed.style_mapped_house(source, &self.survey);
                            let family = source.kits.family(placed.kit);
                            self.survey.paint_skyline_roof(
                                &placed.building.footprint,
                                family.material(placed.building.material),
                            );
                        }
                        self.buildings.push(placed);
                    }
                }
                for i in seat.next.max(structures)..end {
                    let path = &laid.paths[i - structures];
                    let region = |p| seat.carry.point(&basis, p).map(DVec2::from);
                    for pair in path.points.windows(2) {
                        if let (Some(a), Some(b)) = (region(pair[0]), region(pair[1])) {
                            super::roads::access_lane(
                                source,
                                &mut self.survey,
                                &skyline.roofs,
                                a,
                                b,
                                path.width_m,
                            );
                        }
                    }
                }
                seat.next = end;
                if end < count {
                    Stage::Seat(seat)
                } else {
                    stand_on_mounds(&mut self.buildings[seat.first..]);
                    self.seat_playgrounds(source, &basis, &seat, &placement, &skyline.roofs);
                    Stage::Field {
                        next: seat.index + 1,
                    }
                }
            }
            Stage::Done => Stage::Done,
        };
        matches!(self.stage, Stage::Done)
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
            self.playgrounds
                .push(super::playgrounds::PlacedPlayground::new(region, |x, z| {
                    drawn_ground_m(&source.grid, &source.settings, x, z, 0)
                }));
            kept.push(p);
        }
        self.sites[seat.index].1.playgrounds = kept;
    }

    /// Stands the region's mapped playgrounds whose centres lie in this tile, where the
    /// middle of each is clear of the mapped buildings, railways, landmarks and water, and keeps
    /// every generated house and road off the parks of those in and near it (Paris's and Tokyo's
    /// first renders had generated houses standing on mapped play areas).
    fn seat_mapped_playgrounds(&mut self, source: &SettlementSource) {
        let tile = self.key.rect();
        let [x0, z0] = tile.min_m;
        let (x1, z1) = (x0 + SETTLEMENT_TILE_M, z0 + SETTLEMENT_TILE_M);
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
            self.playgrounds
                .push(super::playgrounds::PlacedPlayground::new(*p, |x, z| {
                    drawn_ground_m(&source.grid, &source.settings, x, z, 0)
                }));
            self.mapped_playgrounds.push(*p);
        }
    }

    fn step_modern(&mut self, source: &SettlementSource) {
        let skyline = source.mapped_skyline.read().unwrap();
        let basis = source.grid.spec.frame().basis();
        let kit = source.kits.kits.for_family("metro");
        let survey = &mut self.survey;
        self.inputs
            .step_modern(&basis, self.key, |b, owns, part, base| {
                let f = &b.footprint;
                let corners = f.corners().map(DVec2::from);
                if base == 0. {
                    // As with OHM, even across tile edges, reserve the measured outline
                    // and support short enclosed gaps. Elevated decks leave ground open.
                    Arc::make_mut(&mut survey.blocks).insert_outline(&corners);
                }
                if !owns && (!part || base > 0. || skyline.roofs.is_empty()) {
                    return;
                }
                // Only an explicit part can improve a lower district proxy. Preserve
                // controls of equal or greater height, including in adjacent tiles.
                let prior = if part {
                    skyline.roofs.roof_height(f)
                } else if skyline.roofs.overlaps(f) {
                    return;
                } else {
                    None
                };
                if (!owns && prior.is_none())
                    || prior.is_some_and(|h| h >= b.height_m)
                    || std::iter::once(f.centre).chain(f.corners()).any(|[x, z]| {
                        timefly_core::settlement::sites::drawn_water(&source.grid, x, z).is_some()
                            && !survey.shore.near(x, z, 0.)
                    })
                {
                    return;
                }
                let [x, z] = f.centre;
                let placement = Placement {
                    kit,
                    style: Style::Metro,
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
                    placement.seat(source, survey, &skyline.roofs, b, Band::Mapped)
                else {
                    return;
                };
                if base > 0. {
                    // The building's measured height is its top above ground, including
                    // the podium. Only the volume above its support is solid.
                    let bottom = base.max(prior.unwrap_or_default());
                    placed.ground_m += (placed.building.height_m - b.height_m) + bottom;
                    placed.building.height_m = b.height_m - bottom;
                } else {
                    let [a, b, c, d] = corners;
                    if prior.is_some() {
                        // Only a part that passed the same water, OHM and landmark
                        // checks as its owner may displace a neighbouring proxy.
                        self.replacements.insert([a, b, c]);
                        self.replacements.insert([a, c, d]);
                    }
                    if !owns {
                        return;
                    }
                    // Keep podiums, annexes and stacked parts intact.
                    if !part {
                        placed.style_mapped_house(source, survey);
                    }
                    let ground = Arc::make_mut(&mut survey.generated_only);
                    ground.insert([a, b, c]);
                    ground.insert([a, c, d]);
                    survey.paint_mapped_roof(
                        corners,
                        source.kits.family(kit).material(placed.building.material),
                    );
                }
                self.buildings.push(placed);
            });
    }

    /// The placed tile (all of it once [`TileJob::step`] has said it is done).
    pub fn finish(mut self) -> TileLayout {
        // Street bearings are needed only while laying out the tile; reservations persist.
        self.survey.finish_roof_paint();
        self.survey.streets = Default::default();
        self.survey.shore = Default::default();
        TileLayout {
            survey: self.survey,
            sites: self.sites,
            buildings: self.buildings,
            playgrounds: self.playgrounds,
            mapped_playgrounds: self.mapped_playgrounds,
        }
    }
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

/// How settlements are placed.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct SettlementSettings {
    /// Natively async tasks; on the web (or in tests) time-boxed placement on the main thread.
    pub budgeted: Option<Duration>,
    /// The most full meshes drawn, preferring mapped buildings and then distance.
    pub full_cap: usize,
    /// The most blocks drawn, ranked by apparent size with a mapped preference.
    pub block_cap: usize,
}

impl Default for SettlementSettings {
    fn default() -> Self {
        let web = cfg!(target_arch = "wasm32");
        SettlementSettings {
            budgeted: web.then(|| Duration::from_secs_f64(WEB_SETTLEMENT_BUDGET_MS / 1000.0)),
            full_cap: if web { 3_000 } else { 6_000 },
            block_cap: if web { 10_000 } else { 20_000 },
        }
    }
}

/// Domain event: every needed settlement tile is placed after a change, drawing `buildings`.
#[derive(Message, Copy, Clone, Debug, PartialEq, Eq)]
pub struct SettlementsReady {
    pub tiles: u32,
    pub buildings: u32,
}

/// A placed tile and its entity.
pub struct ShownTile {
    /// Full-detail buildings with a kite launch point in unit mesh space.
    pub kite_roofs: std::collections::BTreeMap<usize, Vec3>,
    /// Stockyards and the livestock each keeps.
    pub pens: std::collections::BTreeMap<usize, timefly_core::settlement::farms::Livestock>,
    pub layout: Arc<TileLayout>,
    /// Its reservation field (its sites' footprints and paths).
    pub field: Arc<SettlementField>,
    /// Its buildings' colliders, one chunk of [`crate::scene::obstacles::BoxObstacles`].
    pub obstacles: Arc<[timefly_core::flight::obstacles::Obstacle]>,
    pub entity: Entity,
    /// Each building's full and block entities, in the layout's order: only while drawn in that
    /// tier (`super::pools::apply_caps`).
    pub full: Vec<Option<Entity>>,
    pub block: Vec<Option<Entity>>,
}

/// The streamed settlement tiles (module docs).
#[derive(Resource, Default)]
pub struct SettlementTiles {
    pub(super) grid: Option<Arc<RegionGrid>>,
    /// Bumped by every clear: a placement of another generation is stale.
    pub generation: u64,
    pub(super) shown: HashMap<SettlementTileKey, ShownTile>,
    placing: HashMap<SettlementTileKey, Task<(u64, TileLayout)>>,
    /// Placed but not yet drawn (time-boxed, or a task's result before the install).
    pub(super) ready: Vec<(u64, SettlementTileKey, TileLayout)>,
    /// The tile being placed a step at a time (time-boxed placement), with its generation.
    job: Option<(u64, TileJob)>,
    /// How long the last frame's time-boxed placement took.
    pub frame_placing: Duration,
    /// The longest time-boxed step of late, decaying by [`STEP_ESTIMATE_DECAY`] a frame.
    longest_step: Duration,
    awaiting: Option<timefly_core::worldgen::generate::RegionSpec>,
    source: Option<SettlementSource>,
    /// [`SettlementTiles::field_for`]'s fields by the settlement tiles they read and whether
    /// they carry the works ([`FieldKey`]), until one of those tiles changes.
    fields: std::sync::Mutex<HashMap<FieldKey, Arc<SettlementField>>>,
    /// Whether the needed tiles have all been placed since the last change.
    settled: bool,
    pub(super) dirty: bool,
}

impl SettlementTiles {
    /// Follows the region: drops the tiles when the snapshot changes or a new grid arrives
    /// (reading the new grid's land-use steps and the Great Wall's course into a fresh source),
    /// and waits (false) while the changed snapshot's grid is not yet the view's.
    fn follow(
        &mut self,
        view: &PlantView,
        changed_to: Option<timefly_core::worldgen::generate::RegionSpec>,
        landuse: Option<&LandUse>,
        wall: &crate::landmarks::wall_scene::WallData,
        commands: &mut Commands,
    ) -> bool {
        if let Some(spec) = changed_to
            && self.grid.as_ref().is_none_or(|g| g.spec != spec)
        {
            info!(
                tiles = self.shown.len(),
                "settlement tiles cleared: a snapshot change"
            );
            self.clear(commands);
            self.awaiting = (view.grid.spec != spec).then_some(spec);
        }
        if self.awaiting.is_some_and(|spec| view.grid.spec != spec) {
            return false;
        }
        self.awaiting = None;
        if !self
            .grid
            .as_ref()
            .is_some_and(|g| Arc::ptr_eq(g, &view.grid))
        {
            if self.grid.is_some() {
                info!(
                    tiles = self.shown.len(),
                    "settlement tiles cleared: a new region grid"
                );
            }
            self.clear(commands);
            self.grid = Some(view.grid.clone());
            // The region waited for the steps its age reads, so they are loaded now unless they
            // failed (then the settlements, like the region, read no HYDE).
            let age = view.grid.spec.snapshot;
            let steps = landuse.map_or_else(Default::default, |l| l.steps_for(age));
            // The Great Wall keeps houses off its course once it has loaded (it loads at start).
            let wall_sections = wall.sections();
            self.source = Some(SettlementSource::of(
                view.grid.clone(),
                view.settings,
                steps,
                wall_sections,
            ));
        }
        true
    }

    /// Despawns the shown tiles not in `keep` and drops their placements.
    fn evict(
        &mut self,
        keep: &std::collections::HashSet<SettlementTileKey>,
        commands: &mut Commands,
    ) {
        let evicted: Vec<SettlementTileKey> = self
            .shown
            .keys()
            .filter(|k| !keep.contains(k))
            .copied()
            .collect();
        for k in evicted {
            if let Some(t) = self.shown.remove(&k) {
                self.forget_fields_reading(k);
                commands.entity(t.entity).despawn();
                self.dirty = true;
            }
        }
        self.placing.retain(|k, _| keep.contains(k));
        self.ready.retain(|(_, k, _)| keep.contains(k));
    }

    /// Whether a result of `generation` belongs to the current one.
    pub fn accepts(&self, generation: u64) -> bool {
        generation == self.generation
    }

    /// Whether every needed tile has been placed and drawn since the last change.
    pub fn settled(&self) -> bool {
        self.settled
    }

    /// The region grid the tiles are placed from.
    pub fn grid(&self) -> Option<&Arc<RegionGrid>> {
        self.grid.as_ref()
    }

    /// The tiles shown.
    pub fn shown(&self) -> impl Iterator<Item = (&SettlementTileKey, &ShownTile)> {
        self.shown.iter()
    }

    /// Name the closest documented settlement under the fly, or the city whose built cells it crosses.
    pub fn settlement_name_near(
        &self,
        place: &crate::application::position::Place,
    ) -> Option<&str> {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::settlement::sites::angle_m;
        let source = self.source.as_ref()?;
        let age = source.grid.spec.snapshot;
        if age.0 != place.era_years {
            return None;
        }
        let here = geo_to_render(latlon_to_geo(place.lat_deg, place.lon_deg));
        self.shown
            .values()
            .flat_map(|tile| &tile.layout.sites)
            .filter_map(|(site, _)| {
                let SiteOrigin::Documented(index) = site.origin else {
                    return None;
                };
                let record = &source.documented[index];
                let distance = angle_m(here.0, site.centre.0);
                (distance <= record.radius_m() + 100.).then_some((distance, index, record))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, _, r)| r.name_at(age))
            .or_else(|| {
                source
                    .city_footprints
                    .iter()
                    .find(|city| footprint::covers(std::slice::from_ref(city), here, 0.0))
                    .map(|city| city.name.as_str())
            })
    }

    /// The reservation for plant tile `rect` (region-local) on `grid`: the sites of every shown
    /// tile within [`SITE_REACH_M`] of it, or `None` while one of those tiles is not yet placed,
    /// or while the settlements are not yet placed from `grid` itself (after a snapshot change
    /// they wait for the new grid, and plants placed meanwhile would keep off nothing: the Fiji
    /// render's trees stood among the houses).
    ///
    /// The field depends only on the settlement tiles that reach `rect` and on whether the works
    /// touch it, and thousands of plant tiles share those (a 4 km settlement tile holds 62,500
    /// ground tiles), so it is built once per [`FieldKey`] and kept until one of its tiles
    /// changes. Building it for each plant tile cloned every site of a city's tiles each time and
    /// stalled the frame for hundreds of milliseconds while a city loaded (checkpoint B,
    /// 2026-12-10: 372 ms at Paris in 1929).
    pub fn field_for(
        &self,
        rect: timefly_core::vegetation::lattice::TileRect,
        grid: &Arc<RegionGrid>,
    ) -> Option<Option<Arc<SettlementField>>> {
        let source = self
            .source
            .as_ref()
            .filter(|s| Arc::ptr_eq(&s.grid, grid))?;
        let (k0, k1) = reaching_range(rect);
        let mut any_sites = false;
        for key in tiles_in(k0, k1) {
            let layout = &self.shown.get(&key)?.layout;
            any_sites |= !layout.sites.is_empty() || layout.survey.reservations().next().is_some();
        }
        let lo = DVec2::from(rect.min_m);
        let works = source.works.touches(lo - 20.0, lo + rect.size_m + 20.0);
        if !any_sites && !works {
            return Some(None);
        }
        let key = FieldKey { k0, k1, works };
        let mut fields = self
            .fields
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(field) = fields.get(&key) {
            return Some(Some(field.clone()));
        }
        let mut sites = Vec::new();
        for k in tiles_in(k0, k1) {
            sites.extend(self.shown.get(&k)?.layout.sites.iter().cloned());
        }
        let basis = source.grid.spec.frame().basis();
        let surveys = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.survey.reservations().cloned())
            .collect();
        let mapped = tiles_in(k0, k1)
            .filter_map(|k| self.shown.get(&k))
            .flat_map(|tile| tile.layout.mapped_playgrounds.iter());
        let field = SettlementField::new(&basis, &sites)
            .with_land_cover(source.grid.surveyed_land())
            .with_surveys(surveys)
            .with_playgrounds(mapped);
        let field = Arc::new(if works {
            field.with_works(source.works.clone())
        } else {
            field
        });
        fields.insert(key, field.clone());
        Some(Some(field))
    }

    /// Forgets the kept fields ([`SettlementTiles::field_for`]) that read tile `key`: it was
    /// shown or taken away.
    pub(super) fn forget_fields_reading(&mut self, key: SettlementTileKey) {
        self.fields
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .retain(|k, _| !k.reads(key));
    }

    /// Whether [`SettlementTiles::field_for`] would answer for `rect` (every settlement tile that
    /// can reach it is placed, for `grid`), without building the field.
    pub fn placed_for(
        &self,
        rect: timefly_core::vegetation::lattice::TileRect,
        grid: &Arc<RegionGrid>,
    ) -> bool {
        self.source
            .as_ref()
            .is_some_and(|s| Arc::ptr_eq(&s.grid, grid))
            && reaching_tiles(rect).all(|key| self.shown.contains_key(&key))
    }

    /// Despawns every tile and starts a new generation.
    pub(super) fn clear(&mut self, commands: &mut Commands) {
        for (_, t) in self.shown.drain() {
            commands.entity(t.entity).despawn();
        }
        self.placing.clear();
        self.ready.clear();
        self.job = None;
        self.generation += 1;
        self.grid = None;
        self.source = None;
        self.fields
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.settled = false;
        self.dirty = true;
    }
}

/// A kept reservation field's key ([`SettlementTiles::field_for`]): the corner tiles of the
/// settlement tiles it reads, and whether it carries the works.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
struct FieldKey {
    k0: SettlementTileKey,
    k1: SettlementTileKey,
    works: bool,
}

impl FieldKey {
    /// Whether the field reads tile `key`.
    fn reads(&self, key: SettlementTileKey) -> bool {
        (self.k0.ix..=self.k1.ix).contains(&key.ix) && (self.k0.iz..=self.k1.iz).contains(&key.iz)
    }
}

/// The corner tiles of the settlement tiles whose sites can reach `rect` (within
/// [`SITE_REACH_M`] of it).
fn reaching_range(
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
fn tiles_in(
    k0: SettlementTileKey,
    k1: SettlementTileKey,
) -> impl Iterator<Item = SettlementTileKey> {
    (k0.iz..=k1.iz).flat_map(move |iz| (k0.ix..=k1.ix).map(move |ix| SettlementTileKey { ix, iz }))
}

/// The settlement tiles whose sites can reach `rect` (within [`SITE_REACH_M`] of it).
pub(super) fn reaching_tiles(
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
type ClearingSignature = (u64, Vec<SettlementTileKey>, [f64; 2]);

/// Hands the shown tiles' clearings to the terrain's paint ([`TerrainClearings`]), so no field
/// parcel or painted forest runs under a settlement (as no tree stands in its clearing), with
/// the paint's window round the camera, snapped to its buckets. Rebuilt only when the shown
/// tiles, their generation or the window change.
pub(super) fn paint_clearings(
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    clearings: Option<ResMut<TerrainClearings>>,
    mut last: Local<Option<ClearingSignature>>,
) {
    let Some(mut clearings) = clearings else {
        return;
    };
    let Some(view) = view else {
        *last = None;
        clearings.set(Vec::new(), [0.0; 2]);
        return;
    };
    let side = f64::from(CLEARING_BUCKET_M);
    let centre = [view.camera_local_m.x, view.camera_local_m.z].map(|c| (c / side).round() * side);
    let mut keys: Vec<SettlementTileKey> = tiles.shown.keys().copied().collect();
    keys.sort_unstable();
    let signature = (tiles.generation, keys, centre);
    if last.as_ref() == Some(&signature) {
        return;
    }
    // Landmarks first: their footprints and shoulders carry no field or painted canopy either.
    // Their wide edges wander, where a village's stays near its houses. A wild precinct is no
    // clearing: the works grade took its fields out of the land use, and its forest stays.
    let landmarks = tiles.source.iter().flat_map(|s| s.works.landmarks());
    let mut rects: Vec<_> = landmarks
        .flat_map(|l| {
            let open = l.precinct.filter(|_| !l.wild_precinct());
            landmark_clearings(l)
                .into_iter()
                .chain(open.map(|a| area_clearing(&a)))
        })
        .chain(
            tiles
                .source
                .iter()
                .flat_map(|s| s.works.open_areas().map(area_clearing)),
        )
        .collect();
    let wandering = rects.len();
    // The Great Wall's verge near the camera: the ground its crops and houses keep off
    // (`WALL_RESERVE_M`) carries no field paint either, so no ploughed strip or lane runs on
    // under the wall (Tony, 2026-12-08). Farther off the strip is under a few pixels, and the
    // paint's rect budget is shared with the villages.
    rects.extend(
        tiles
            .source
            .iter()
            .flat_map(|s| wall_verges(&s.works, &s.grid, centre)),
    );
    // A skyline's open ground (Central Park) is grass, not the land use's fields, which no
    // building hides there.
    rects.extend(tiles.source.iter().flat_map(|s| {
        timefly_core::settlement::city::skyline::open_ground(
            &s.grid.spec.frame().basis(),
            s.grid.spec.snapshot,
        )
    }));
    let verges = rects.len() - wandering;
    // The city districts' paved ground, which the paint lays under their houses.
    let paved: Vec<u32> = signature
        .1
        .iter()
        .flat_map(|k| tiles.shown[k].field.paved().iter())
        .filter(|(r, _)| (r.centre[0] - centre[0]).hypot(r.centre[1] - centre[1]) < PAVED_RANGE_M)
        .map(|&(r, code)| {
            rects.push(r);
            code
        })
        .collect();
    // The ringed temple cities' rings, one square each on its temple, however many tiles its
    // districts lie in.
    let mut rings = Vec::new();
    for k in &signature.1 {
        for &r in tiles.shown[k].field.rings() {
            timefly_core::settlement::field::add_ring(&mut rings, r);
        }
    }
    let ring_count = rings.len();
    rects.extend(rings);
    // The bazaar streets, one rect each, however many districts they cross.
    let mut bazaars = Vec::new();
    for k in &signature.1 {
        for &r in tiles.shown[k].field.bazaars() {
            timefly_core::settlement::field::add_ring(&mut bazaars, r);
        }
    }
    let bazaar_count = bazaars.len();
    rects.extend(bazaars);
    rects.extend(
        signature
            .1
            .iter()
            .flat_map(|k| tiles.shown[k].field.painted_clearings().copied()),
    );
    let farms = signature
        .1
        .iter()
        .flat_map(|k| tiles.shown[k].field.farms().iter().copied())
        .collect();
    clearings.set_land(
        rects,
        wandering,
        verges,
        paved,
        [ring_count, bazaar_count],
        farms,
        centre,
    );
    *last = Some(signature);
}

/// The paint's clearings along the wall near `centre` (region-local x, z): the ground within
/// [`timefly_core::works::WALL_RESERVE_M`] of the course, in straight runs, where the paint
/// would lay fields, out to [`WALL_VERGE_RANGE_M`] and at most [`MAX_WALL_VERGES`] runs, the
/// nearest kept, so the wall never crowds the villages' clearings out of the paint's budget.
pub(super) fn wall_verges(
    works: &timefly_core::works::Works,
    grid: &RegionGrid,
    centre: [f64; 2],
) -> Vec<timefly_core::settlement::OrientedRect> {
    use timefly_core::vegetation::place::{NO_FIELDS_SHARE, farmland_share};
    let near = bevy::math::DVec2::from(centre);
    let farmed = |p: bevy::math::DVec2| farmland_share(grid, p.x, p.y) > NO_FIELDS_SHARE;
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
/// entry clears less) and its shoulder.
pub(super) fn landmark_clearing(
    l: &timefly_core::landmarks::Placed,
) -> timefly_core::settlement::OrientedRect {
    let shoulder = l.entry.ground.shoulder_m;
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
pub(super) fn landmark_clearings(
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
                half: bevy::math::DVec2::splat(r),
            })
        })
        .collect()
}

/// A region-frame rectangle (a precinct, or a pad widened by its shoulder) as a clearing.
pub(super) fn area_clearing(
    a: &timefly_core::landmarks::Area,
) -> timefly_core::settlement::OrientedRect {
    timefly_core::settlement::OrientedRect {
        centre: a.centre.to_array(),
        half: a.half.to_array(),
        // `OrientedRect::to_local`'s first axis is the rectangle's length axis.
        yaw: (-a.axis.y).atan2(a.axis.x),
    }
}

/// The streaming's set (in `PostUpdate`, before the anchors are placed).
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SettlementTileSystems;

/// Lists, places and evicts the settlement tiles (module docs); [`super::pools`] draws them.
pub(super) fn stream_settlement_tiles(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    settings: Res<SettlementSettings>,
    mut tiles: ResMut<SettlementTiles>,
    mut snapshots: MessageReader<RegionSnapshotChanged>,
    mut ready: MessageWriter<SettlementsReady>,
    (landuse, wall, mut packs, rails): (
        Option<Res<LandUse>>,
        crate::landmarks::wall_scene::WallData,
        super::survey::SurveyPacks,
        Option<Res<crate::railways::RailReservations>>,
    ),
) {
    let changed_to = snapshots.read().last().map(|m| m.spec);
    let tiles = &mut *tiles;
    let Some(view) = view else {
        tiles.awaiting = None;
        packs.clear();
        if tiles.grid.is_some() {
            info!(
                tiles = tiles.shown.len(),
                "settlement tiles cleared: no region"
            );
            tiles.clear(&mut commands);
        }
        return;
    };
    if !tiles.follow(&view, changed_to, landuse.as_deref(), &wall, &mut commands) {
        return;
    }
    let Some(mut source) = tiles.source.clone() else {
        return;
    };
    if let Some(rails) = rails
        && waits_for_rails(
            view.grid.spec.snapshot.year(),
            source
                .works
                .landmarks()
                .any(crate::railways::carries_tracks),
        )
    {
        // Wait for the same tile resolution as the tree stream so new
        // procedural houses cannot be cached across a surveyed right of way.
        let Some(field) = rails.for_grid(&view.grid) else {
            return;
        };
        source.rails = Some(field);
    }
    let camera = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let needed = needed_settlement_tiles(camera, f64::from(BUILDING_BLOCK_RANGE_M));
    // Evict what is no longer needed (and its placement).
    let keep: std::collections::HashSet<SettlementTileKey> = needed.iter().map(|n| n.0).collect();
    packs.retain(tiles.generation, &keep);
    tiles.evict(&keep, &mut commands);

    // Finished tasks.
    let mut finished = Vec::new();
    for (k, task) in tiles.placing.iter_mut() {
        if let Some(result) = block_on(poll_once(task)) {
            finished.push((*k, result));
        }
    }
    for (k, (g, layout)) in finished {
        tiles.placing.remove(&k);
        tiles.ready.push((g, k, layout));
    }

    // Start or step placements, nearest first.
    match settings.budgeted {
        Some(budget) => step_budgeted(tiles, &mut packs, &source, &needed, &keep, budget),
        None => start_tasks(tiles, &mut packs, &source, &needed),
    }

    // Report once every needed tile is placed after a change.
    let all = needed.iter().all(|(k, _)| tiles.shown.contains_key(k))
        && tiles.ready.is_empty()
        && tiles.placing.is_empty()
        && tiles.job.is_none();
    if tiles.dirty {
        tiles.settled = false;
        tiles.dirty = false;
    }
    if all && !tiles.settled {
        tiles.settled = true;
        let buildings = tiles
            .shown
            .values()
            .map(|t| t.layout.buildings.len())
            .sum::<usize>();
        ready.write(SettlementsReady {
            tiles: tiles.shown.len() as u32,
            buildings: buildings as u32,
        });
    }
}

/// Whether the settlements wait for the rail reservations before placing: at the present (its
/// surveyed rights of way) and wherever a landmark carries tracks, so procedural houses are
/// never cached across a right of way.
fn waits_for_rails(year: CalendarYear, landmark_carries_tracks: bool) -> bool {
    year == CalendarYear::PRESENT || landmark_carries_tracks
}

/// A tile no step or task has started on, and not yet shown.
fn pending(tiles: &SettlementTiles, k: &SettlementTileKey) -> bool {
    !tiles.shown.contains_key(k)
        && !tiles.placing.contains_key(k)
        && !tiles.ready.iter().any(|(_, r, _)| r == k)
}

/// Steps the nearest pending tile's job while `budget` lasts, stopping before a further step
/// as long as the longest of late would overrun it.
fn step_budgeted(
    tiles: &mut SettlementTiles,
    packs: &mut super::survey::SurveyPacks,
    source: &SettlementSource,
    needed: &[(SettlementTileKey, f64)],
    keep: &std::collections::HashSet<SettlementTileKey>,
    budget: Duration,
) {
    let generation = tiles.generation;
    // Steps of the nearest pending tile's job while the budget lasts, stopping before a
    // further step as long as the longest of late would overrun it.
    let start = Instant::now();
    let window = crate::work::FrameWindow::new(start, budget);
    let mut longest = tiles.longest_step.mul_f64(STEP_ESTIMATE_DECAY);
    if tiles
        .job
        .as_ref()
        .is_some_and(|(g, j)| *g != generation || !keep.contains(&j.key()))
    {
        tiles.job = None;
    }
    let mut stepped = false;
    'tiles: for (k, _) in needed {
        let current = tiles.job.as_ref().is_some_and(|(_, j)| j.key() == *k);
        if !current && (tiles.job.is_some() || !pending(tiles, k)) {
            continue;
        }
        loop {
            let spent = start.elapsed();
            // The frame's first step always runs (unless the budget is nothing).
            let reserve = if stepped {
                longest.mul_f64(STEP_HEADROOM)
            } else {
                Duration::ZERO
            };
            if !window.permits(spent, reserve) {
                break 'tiles;
            }
            if tiles.job.is_none() {
                let Some(inputs) = packs.for_tile(source, *k) else {
                    continue 'tiles;
                };
                let mut job = TileJob::new(source, *k);
                job.inputs = inputs;
                tiles.job = Some((generation, job));
            }
            stepped = true;
            let (_, job) = tiles.job.as_mut().expect("pending tile has a job");
            let done = job.step(source);
            longest = longest.max(start.elapsed() - spent);
            if done {
                let (_, job) = tiles.job.take().expect("the job just stepped");
                tiles.ready.push((generation, *k, job.finish()));
                continue 'tiles;
            }
        }
    }
    tiles.frame_placing = start.elapsed();
    tiles.longest_step = longest;
}

/// Starts a placement task for each pending needed tile, nearest first, up to
/// [`MAX_SETTLEMENT_TILES_IN_FLIGHT`].
fn start_tasks(
    tiles: &mut SettlementTiles,
    packs: &mut super::survey::SurveyPacks,
    source: &SettlementSource,
    needed: &[(SettlementTileKey, f64)],
) {
    let generation = tiles.generation;
    for (k, _) in needed {
        if tiles.placing.len() >= MAX_SETTLEMENT_TILES_IN_FLIGHT {
            break;
        }
        if pending(tiles, k) {
            let Some(inputs) = packs.for_tile(source, *k) else {
                continue;
            };
            let source = source.clone();
            let key = *k;
            let task = AsyncComputeTaskPool::get().spawn(async move {
                let mut job = TileJob::new(&source, key);
                job.inputs = inputs;
                while !job.step(&source) {}
                (generation, job.finish())
            });
            tiles.placing.insert(key, task);
        }
    }
}

/// The full tier's range and the block tier's for a building of `band`: they share the band at
/// [`BUILDING_FULL_RANGE_M`], so one fades in as the other fades out, with no gap. A city
/// district's houses and its block boxes share the band at [`CITY_NEAR_RANGE_M`] the same way.
pub fn tier_ranges(
    band: Band,
) -> (
    bevy::camera::visibility::VisibilityRange,
    bevy::camera::visibility::VisibilityRange,
) {
    use bevy::camera::visibility::VisibilityRange;
    let f = BUILDING_FULL_RANGE_M;
    let half = TIER_BAND_M / 2.0;
    let city = CITY_BAND_M / 2.0;
    let (start, end) = band.block_reach();
    let start_margin = if start == f {
        f - half..f + half
    } else {
        start - city..start + city
    };
    let end_margin = if end == BUILDING_BLOCK_RANGE_M {
        end - 2.0 * TIER_BAND_M..end
    } else {
        end - city..end + city
    };
    (
        VisibilityRange {
            start_margin: 0.0..0.0,
            end_margin: f - half..f + half,
            use_aabb: false,
        },
        VisibilityRange {
            start_margin,
            end_margin,
            use_aabb: false,
        },
    )
}

#[cfg(test)]
pub(super) mod mapped_neighbour_tests {
    use super::*;
    use timefly_core::{
        deep_time::YearsBp,
        geo::{geo_to_render, latlon_to_geo},
        region::grid::{Field, RegionSpec},
    };

    fn dry_source(lat: f64, lon: f64) -> SettlementSource {
        flat_source_at(lat, lon, 30.)
    }

    pub(in crate::settlement) fn flat_source_at(
        lat: f64,
        lon: f64,
        height: f32,
    ) -> SettlementSource {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let field = || {
            let mut field = Field::dry(3, 30_000., vec![height; 9], vec![[0; 4]; 9]);
            if height < 0. {
                field.water_level_m_mut().fill(0.);
            }
            field
        };
        SettlementSource::of(
            Arc::new(RegionGrid {
                spec: RegionSpec {
                    inner_res: 3,
                    apron_res: 3,
                    ..RegionSpec::new(centre, YearsBp::of_year(2026), 1)
                },
                inner: field(),
                apron: field(),
                boulders: Vec::new(),
            }),
            LodSettings::region(),
            Default::default(),
            None,
        )
    }

    fn modern_job(source: &SettlementSource, ix: i64, part_base_dm: Option<u16>) -> TileJob {
        let mut job = TileJob::new(source, SettlementTileKey { ix, iz: 0 });
        job.inputs = super::super::survey::Inputs::with_modern_test_rows(&[(part_base_dm, 120)]);
        job.stage = Stage::MappedNeighbours(Vec::new());
        job
    }

    #[test]
    fn suburban_access_cannot_cut_through_a_mapped_roof() {
        let source = dry_source(0., 0.);
        let mut survey = super::super::survey::Survey::default();
        let a = DVec2::new(10., 30.);
        let b = DVec2::new(32., 30.);
        let mut roofs = SurveyGround::<f32>::default();
        super::super::roads::access_lane(&source, &mut survey, &roofs, a, b, 6.);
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
        super::super::roads::access_lane(&source, &mut survey, &roofs, a, b, 6.);
        assert!(survey.chunks.is_empty());
    }

    #[test]
    fn surveyed_banks_keep_their_grade_and_use_the_ground_paint() {
        use super::super::industry::{self, PIER_SHORE};
        use crate::scene::SHORE_HEIGHT_M;
        use timefly_landmarks::geometry::Builder;

        let key = SettlementTileKey { ix: 0, iz: 0 };
        let origin = DVec2::new(400., 0.);
        let points = [
            DVec2::new(410., 10.),
            DVec2::new(420., 10.),
            DVec2::new(410., 20.),
        ];
        for (form, ground) in [(PIER_SHORE, -5.), (7, 30.)] {
            let mut survey = super::super::survey::Survey::default();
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
                assert!(colours.is_empty());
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

    fn road_obstacles(source: &SettlementSource, ix: i64, rows: &[&str]) -> Vec<Obstacle> {
        use super::super::{roads, survey::Survey};
        let mut survey = Survey::default();
        let mut network = roads::Network::default();
        let key = SettlementTileKey { ix, iz: 0 };
        for row in rows {
            let road: roads::Road = serde_json::from_str(row).unwrap();
            road.project(source, key, &mut survey, &mut network, false, None);
        }
        while network.pending() {
            network.step(source, key, &mut survey);
        }
        survey.finish_roof_paint();
        let mut obstacles = Vec::new();
        let mut meshes = HashMap::new();
        for (&(x, z), chunk) in survey.chunks.iter() {
            let origin = DVec2::new(x as f64, z as f64) * super::super::survey::CHUNK_M;
            for span in &chunk.freeways {
                if let Some(support) = span.draw(
                    origin,
                    &mut meshes,
                    &mut timefly_landmarks::geometry::Builder::default(),
                    &mut obstacles,
                ) {
                    support.draw(
                        origin,
                        &mut timefly_landmarks::geometry::Builder::default(),
                        &mut obstacles,
                    );
                }
            }
        }
        obstacles
    }

    #[test]
    fn bridge_flight_clears_water_hits_the_deck_and_avoids_the_piers() {
        use crate::fly_camera::{FlyState, sweep_fly};
        use timefly_core::flight::obstacles::sweep_share;
        // Equatorial, east-west over twelve metres of water. The 16 m grid
        // station falls on a very short row. The next bay is open.
        let source = flat_source_at(0., 0., -12.);
        let boxes = road_obstacles(
            &source,
            0,
            &[
                "[1,1900,2027,8,1,1,0,0,[[1000,-1000],[1300,-1000]]]",
                "[1,1900,2027,8,1,1,0,0,[[1300,-1000],[1800,-1000]]]",
                "[1,1900,2027,8,1,1,0,0,[[1800,-1000],[9000,-1000]]]",
            ],
        );
        let fly = |p, velocity| {
            sweep_fly(
                FlyState {
                    pos_m: p,
                    ..default()
                },
                velocity,
                1.,
                false,
                |_, _| 0.,
                &boxes,
            )
        };
        let start = DVec3::new(31., 2., 2.);
        let through = DVec3::Z * 18.;
        let (end, hit) = fly(start, through);
        assert!(hit.is_none() && end.pos_m.distance(start + through) < 1e-5);
        assert_eq!(sweep_share(start, start + through, 0.3, &boxes), 1.);
        for (p, v) in [
            (DVec3::new(16., 2., 2.), through),
            (DVec3::new(31., 2., 11.), DVec3::Y * 8.),
            (DVec3::new(31., 10., 11.), -DVec3::Y * 8.),
            (DVec3::new(31., 7., 2.), through),
        ] {
            assert!(fly(p, v).1.is_some(), "missed {p} {v}");
            assert!(sweep_share(p, p + v, 0.3, &boxes) < 1.);
        }
        assert!(
            boxes
                .iter()
                .any(|o| o.holds(DVec3::new(16., -11., 11.), 0.1))
        );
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
        use super::super::{roads, survey::Survey};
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
                &mut timefly_landmarks::geometry::Builder::default(),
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
        let mut survey = super::super::survey::Survey::default();
        let road: super::super::roads::Road =
            serde_json::from_str("[42,2026,2027,4,1,0,0,0,[[1000,-1000],[4000,-1000]]]").unwrap();
        let mut network = super::super::roads::Network::default();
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
        let mut network = super::super::roads::Network::default();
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
            job.step(&source);
            let placed = job.buildings[0];
            let grade = 77.;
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
        assert_eq!(placed.mesh, super::super::meshes::LOW_RISE_MESH);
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
        let ground = grounded.buildings[0].ground_m + BUILDING_EMBED_M;
        assert_eq!(
            grounded.buildings[0].building.height_m,
            12. + BUILDING_EMBED_M
        );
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
            job.inputs = super::super::survey::Inputs::with_modern_test_rows(&rows);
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

    #[test]
    fn houses_wait_for_rail_reservations_only_where_rails_cross_them() {
        assert!(waits_for_rails(CalendarYear::PRESENT, false));
        assert!(waits_for_rails(CalendarYear(1929), true));
        assert!(!waits_for_rails(CalendarYear(1929), false));
    }
}
