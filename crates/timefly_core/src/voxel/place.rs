//! Where rock features stand (voxel plan, Task 1, placement rules): a pure function of the
//! lattice cells, the era, the region grid's fields at each point and the seed.
//!
//! Each kind has its own cube-face lattice ([`KIND_CELL_M`], salted per kind,
//! [`spatial::lattice_cells_salted`](crate::spatial::lattice_cells_salted)), so overlapping
//! regions list the same candidates with the same directions and seeds, as plants do (ruling
//! R2). A cell keeps a feature where its keep value is below the kind's probability at its
//! point; most cells are turned away by the keep value before anything is read.
//!
//! **What every kind needs.** No feature stands on more ice than [`ROCK_MAX_ICE`], on an ice
//! cap, above [`ROCK_MAX_HEIGHT_M`], in a river or a lake, or on a settlement's reserved,
//! cultivated or built-up ground. The biome is the cell's picked texel's (as plants pick it),
//! made effective for the era.
//!
//! - **Sea stacks** stand in the sea 0.5–14 m deep, the drawn ground under their whole foot
//!   at least 0.5 m under the water, within [`COAST_SEARCH_M`] of land rising at least
//!   [`CLIFF_MIN_M`] (a cliffed coast); likelier the higher the cliff. Any era: they
//!   follow the era's own coast and sea level.
//! - **Arches** stand across a cliffed coast (the sea 0–6 m deep, the ring's plane running from
//!   the sea toward the land, so its hole runs along the shore and its landward leg merges into
//!   the cliff), or on rough dry ground in a hot or cold desert or a steppe (sandstone arches).
//! - **Overhangs** jut downhill out of dry slopes of at least [`OVERHANG_MIN_SLOPE`], and
//!   **ledges** step up slopes of at least [`LEDGE_MIN_SLOPE`], both where rock shows (the
//!   biome's rock exposure or the texel's roughness at least [`MIN_ROCK`]). The slope is the
//!   drawn ground's, relief included, over [`SLOPE_SPAN_M`]. Each shelf of a ledge is set where
//!   the drawn ground uphill reaches its height.
//! - **Karst towers** stand on dry ground or in the sea under 14 m deep, in a humid warm biome
//!   (rainforest, monsoon savanna, temperate broadleaf), from the first forests on (rooted
//!   plants' soil CO₂ drives the dissolution), and only where tower karst is
//!   ([`tower_karst`]): while the map is today's geography, inside one of the real tower-karst
//!   districts ([`super::karst::AREAS`]); before that, inside the carbonate province
//!   ([`carbonate_province`]), a planet-fixed noise mask standing in for the limestone the data
//!   does not record (call C7).
//!
//! **Seating.** A stack, an arch or a tower is seated on the lowest drawn ground (LOD 0, with its
//! relief) under its footprint, its foot [`ROCK_FOOT_M`] below that, so no edge of it floats
//! where the ground falls away or a coarser LOD draws the ground lower (at most about 0.3 m
//! within the window). Overhangs and ledges sit on the drawn ground at their cell's point and
//! are buried uphill by the slope itself.

use bevy_math::{DVec2, DVec3};

use super::karst::{
    AREA_FLOOR, MACROSTRAT_CARBONATE_FLOOR, PRESENT_GEOGRAPHY_YEARS, TowerKarstSite,
    slope_rock_bias, tower_karst_site,
};
use super::{MAX_FEATURE_HEIGHT_M, RockFeature, RockKind};
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::hydrology::params::RIBBON_NONE_M;
use crate::region::biome::{
    BiomeClass, VegetationEra, effective_biome, rock_exposure, vegetation_era,
};
use crate::region::frame::{EARTH_RADIUS_M, FrameBasis};
use crate::region::grid::{ECOLOGY_ROUGHNESS, RegionGrid};
use crate::region::ground_feature::GroundFeature;
use crate::region::noise::{fbm, hash3};
use crate::settlement::SettlementField;
use crate::spatial::{
    LATTICE_SEED, LatticeCell, TileRect, blended_byte, lattice_cells_salted, pick_texel, seed_unit,
};
use crate::terrain::{LodSettings, WaterSample, blended_height_m, blended_water, drawn_ground_m};

/// What placement reads: the region grid, its frame, the terrain's LOD lattice (for the drawn
/// ground), the era's age and the settlements whose ground rock keeps off.
#[derive(Copy, Clone, Debug)]
pub struct RockField<'a> {
    pub grid: &'a RegionGrid,
    pub basis: FrameBasis,
    pub settings: LodSettings,
    pub age: YearsBp,
    pub settlements: Option<&'a SettlementField>,
}

impl<'a> RockField<'a> {
    /// The field of `grid` at its own snapshot, drawn on `settings`, with no settlements.
    pub fn new(grid: &'a RegionGrid, settings: LodSettings) -> RockField<'a> {
        RockField {
            grid,
            basis: grid.spec.frame().basis(),
            settings,
            age: grid.spec.snapshot,
            settlements: None,
        }
    }
}

/// Each kind's lattice cell (m at a cube-face centre), in [`RockKind::ALL`]'s order.
pub const KIND_CELL_M: [f64; 5] = [160.0, 400.0, 96.0, 64.0, 128.0];
/// The highest keep probability each kind's rules can give (a cell whose keep value is at
/// least this is turned away unread).
pub const KIND_MAX_P: [f64; 5] = [0.55, 0.3, 0.4, 0.45, 0.5];

/// Nothing stands on more ice than this.
pub const ROCK_MAX_ICE: f32 = 0.3;
/// ...or higher than this (m).
pub const ROCK_MAX_HEIGHT_M: f32 = 6_000.0;
/// A point whose water stands more than this over the ground is wet (m).
pub const WET_M: f32 = 0.05;
/// The sea's level is within this of 0 (m); standing water elsewhere is a lake.
pub const SEA_LEVEL_TOLERANCE_M: f32 = 1.0;
/// A cliffed coast rises at least this high (m)...
pub const CLIFF_MIN_M: f32 = 12.0;
/// ...within this far of a stack or a coastal arch (m), searched on [`COAST_RINGS_M`] in
/// [`COAST_DIRECTIONS`] directions.
pub const COAST_SEARCH_M: f64 = 360.0;
pub const COAST_RINGS_M: [f64; 5] = [60.0, 120.0, 200.0, 280.0, 360.0];
pub const COAST_DIRECTIONS: usize = 12;
/// Stacks stand in water this deep (m).
pub const STACK_DEPTH_M: [f32; 2] = [0.5, 14.0];
/// Coastal arches stand in water this deep (m).
pub const ARCH_DEPTH_M: [f32; 2] = [0.0, 6.0];
/// Karst towers in the sea stand in water at most this deep (m)...
pub const TOWER_MAX_DEPTH_M: f32 = 14.0;
/// ...and none stands higher than this (m).
pub const TOWER_MAX_HEIGHT_M: f32 = 2_500.0;
/// Desert arches need at least this roughness.
pub const ARCH_MIN_ROUGHNESS: f32 = 0.35;
/// Overhangs need a slope of at least this; ledges at least [`LEDGE_MIN_SLOPE`].
pub const OVERHANG_MIN_SLOPE: f32 = 0.55;
pub const LEDGE_MIN_SLOPE: f32 = 0.35;
/// The slope is read across this span of drawn ground (m).
pub const SLOPE_SPAN_M: f64 = 12.0;
/// Overhangs and ledges need rock exposure or roughness of at least this.
pub const MIN_ROCK: f32 = 0.3;
/// A seated feature's foot lies this far below the lowest drawn ground under it (m).
pub const ROCK_FOOT_M: f32 = 1.0;
/// Overhangs and ledges are never cut at a foot: theirs lies this far down.
pub const NO_FOOT_M: f32 = 100.0;
/// The carbonate province's noise cell (m) and the noise values over which it fades in.
pub const PROVINCE_CELL_M: f64 = 60_000.0;
pub const PROVINCE_EDGES: [f32; 2] = [0.2, 0.42];
const PROVINCE_SEED: u32 = 0xCA7B_0A7E;

/// The seed streams of a cell's decisions ([`seed_unit`]; the jitter uses 0 and 1, the picked
/// texel 6 and 7).
const STREAM_KEEP: u32 = 2;
const STREAM_YAW: u32 = 3;
/// Sizes take streams `STREAM_SIZE + k`.
const STREAM_SIZE: u32 = 8;

/// The salt of `kind`'s lattice: one per kind, uncorrelated with the plants' and settlements'.
pub fn kind_salt(kind: RockKind) -> u32 {
    hash3([kind as i32, 0x60C4, 0x0A11], LATTICE_SEED)
}

/// Every feature whose cell's point lies in the region-local `tile`, kind by kind in
/// [`RockKind::ALL`]'s order, each kind's in lattice order.
pub fn features_in(field: &RockField, tile: TileRect) -> Vec<RockFeature> {
    RockKind::ALL
        .iter()
        .flat_map(|&kind| {
            let cell_m = KIND_CELL_M[kind as usize];
            lattice_cells_salted(&field.basis, tile, cell_m, kind_salt(kind))
                .filter_map(move |cell| decide(field, kind, &cell))
        })
        .collect()
}

/// Every feature that may cover a point of `tile`: those whose cells lie within
/// [`MAX_FEATURE_REACH_M`](super::MAX_FEATURE_REACH_M) of it, less those whose footprint does
/// not reach it.
pub fn features_near(field: &RockField, tile: TileRect) -> Vec<RockFeature> {
    let m = super::MAX_FEATURE_REACH_M;
    let wide = TileRect {
        min_m: [tile.min_m[0] - m, tile.min_m[1] - m],
        size_m: tile.size_m + 2.0 * m,
    };
    features_in(field, wide)
        .into_iter()
        .filter(|f| f.over_square(DVec2::from(tile.min_m), tile.size_m, 0.5))
        .collect()
}

/// How strongly the carbonate province holds at era-frame direction `dir` (0 to 1).
pub fn carbonate_province(dir: DVec3) -> f32 {
    let n = fbm(
        dir.normalize() * EARTH_RADIUS_M,
        PROVINCE_CELL_M,
        2,
        2.0,
        0.5,
        PROVINCE_SEED,
    );
    let [a, b] = PROVINCE_EDGES;
    let t = ((n - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How strongly tower karst holds at era-frame direction `dir` at `age` (0 to 1): while the map
/// is today's geography, the province inside a curated tower-karst district (at least
/// [`AREA_FLOOR`]) or a tropical Macrostrat carbonate polygon (at least
/// [`MACROSTRAT_CARBONATE_FLOOR`]), and none outside them; earlier, the province alone.
pub fn tower_karst(dir: RenderDir, age: YearsBp) -> f32 {
    let province = carbonate_province(dir.0);
    if age.0 > PRESENT_GEOGRAPHY_YEARS {
        return province;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    match tower_karst_site(lat, lon) {
        Some(TowerKarstSite::Curated) => province.max(AREA_FLOOR),
        Some(TowerKarstSite::MacrostratCarbonate) => province.max(MACROSTRAT_CARBONATE_FLOOR),
        None => 0.0,
    }
}

/// Where the land is highest within [`COAST_SEARCH_M`] of `(x, z)`: its height (m) and the
/// unit direction toward it.
fn cliff(grid: &RegionGrid, x: f64, z: f64) -> (f32, DVec2) {
    let mut best = (f32::NEG_INFINITY, DVec2::X);
    for &r in &COAST_RINGS_M {
        for k in 0..COAST_DIRECTIONS {
            let a = std::f64::consts::TAU * k as f64 / COAST_DIRECTIONS as f64;
            let d = DVec2::new(a.cos(), a.sin());
            let h = blended_height_m(grid, x + r * d.x, z + r * d.y);
            if h > best.0 {
                best = (h, d);
            }
        }
    }
    best
}

/// The lowest drawn ground (LOD 0) at `(x, z)` and at eight points `r_m` round it.
fn lowest_ground(field: &RockField, x: f64, z: f64, r_m: f64) -> f32 {
    let at = |x: f64, z: f64| drawn_ground_m(field.grid, &field.settings, x, z, 0);
    (0..8).fold(at(x, z), |low, k| {
        let a = std::f64::consts::TAU * f64::from(k) / 8.0;
        low.min(at(x + r_m * a.cos(), z + r_m * a.sin()))
    })
}

/// The highest drawn ground (LOD 0) at `(x, z)` and at eight points `r_m` round it.
fn highest_ground(field: &RockField, x: f64, z: f64, r_m: f64) -> f32 {
    let at = |x: f64, z: f64| drawn_ground_m(field.grid, &field.settings, x, z, 0);
    (0..8).fold(at(x, z), |high, k| {
        let a = std::f64::consts::TAU * f64::from(k) / 8.0;
        high.max(at(x + r_m * a.cos(), z + r_m * a.sin()))
    })
}

/// A size uniformly in `[lo, hi]` from the cell's stream `STREAM_SIZE + k`.
fn size(seed: u32, k: u32, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * seed_unit(seed, STREAM_SIZE + k) as f32
}

/// Decides one cell of `kind` (module docs): its feature, or `None`.
pub fn decide(field: &RockField, kind: RockKind, cell: &LatticeCell) -> Option<RockFeature> {
    let site = Site::read(field, kind, cell)?;
    match kind {
        RockKind::SeaStack => site.sea_stack(),
        RockKind::Arch => site.arch(),
        RockKind::Overhang | RockKind::Ledges => site.on_slope(),
        RockKind::KarstTower => site.karst_tower(),
    }
}

/// What one cell offers any kind of rock: its ground, water and cover.
struct Site<'f> {
    field: &'f RockField<'f>,
    kind: RockKind,
    dir: RenderDir,
    seed: u32,
    /// The cell's draw against the kind's chance.
    keep: f64,
    x: f64,
    z: f64,
    ground: f32,
    water: WaterSample,
    wet: bool,
    /// Standing sea water rather than a river or lake.
    sea: bool,
    depth: f32,
    rough: f32,
    rock: f32,
    biome: BiomeClass,
    era: VegetationEra,
    base: RockFeature,
}

impl<'f> Site<'f> {
    /// The cell's site, or `None` where no rock of any kind may stand.
    fn read(field: &'f RockField<'f>, kind: RockKind, cell: &LatticeCell) -> Option<Self> {
        let seed = cell.seed;
        let keep = seed_unit(seed, STREAM_KEEP);
        if keep >= KIND_MAX_P[kind as usize] {
            return None;
        }
        let (x, z) = field.basis.dir_to_local(cell.dir)?;
        let settled = field
            .settlements
            .is_some_and(|s| s.reserved(x, z) || s.urban(x, z) || s.cultivated(x, z));
        // Nor on the open or wild ground kept round a landmark (white Cosquer among brown stacks).
        let kept = field
            .settlements
            .and_then(|s| s.works())
            .is_some_and(|w| w.in_precinct(x, z));
        let grid = field.grid;
        let ground = blended_height_m(grid, x, z);
        // Nor in a lava lake or on ground an active vent buries.
        let fresh = grid.volcanic_at(x, z).excluded();
        if settled || kept || fresh || ground > ROCK_MAX_HEIGHT_M {
            return None;
        }
        if blended_byte(grid, x, z, |f, i| f.surface()[i][2]) > ROCK_MAX_ICE {
            return None;
        }
        let era = vegetation_era(field.age);
        let (texel, i) = pick_texel(grid, x, z, seed);
        let biome = effective_biome(era, BiomeClass::from_u8(texel.surface()[i][0])?);
        if biome == BiomeClass::IceCap {
            return None;
        }
        let water = blended_water(grid, x, z);
        let wet = water.thickness_m > WET_M;
        let standing = water.ribbon_m >= RIBBON_NONE_M as f32;
        // Level tidal channels such as the Thames can look exactly like
        // shallow sea beside steep banks. Keep their navigable water clear.
        let sea = wet
            && standing
            && water.level_m.abs() < SEA_LEVEL_TOLERANCE_M
            && GroundFeature::gorge_water_at(grid.ground_features(), x as f32, z as f32).is_none();
        if wet && !sea {
            return None;
        }
        let rough = blended_byte(grid, x, z, |f, i| f.ecology()[i][ECOLOGY_ROUGHNESS]);
        let yaw = (std::f64::consts::TAU * seed_unit(seed, STREAM_YAW)) as f32;
        Some(Site {
            field,
            kind,
            dir: cell.dir,
            seed,
            keep,
            x,
            z,
            ground,
            depth: water.level_m - ground,
            water,
            wet,
            sea,
            rough,
            rock: rock_exposure(era, biome).max(rough),
            biome,
            era,
            base: RockFeature {
                kind,
                seat_m: DVec3::new(x, f64::from(ground), z),
                yaw,
                dims: [0.0; 9],
                foot_m: ROCK_FOOT_M,
                seed,
                biome,
                era,
                water_m: None,
            },
        })
    }

    /// A size from the cell's stream `k` (see [`size`]).
    fn size(&self, k: u32, lo: f32, hi: f32) -> f32 {
        size(self.seed, k, lo, hi)
    }

    /// A cliff of at least [`CLIFF_MIN_M`] behind the cell: its chance at `top` and the
    /// direction to land.
    fn cliff_chance(&self, top: f64) -> Option<(f64, DVec2)> {
        let (cliff_m, land) = cliff(self.field.grid, self.x, self.z);
        if cliff_m < CLIFF_MIN_M {
            return None;
        }
        Some((
            top * f64::from(((cliff_m - CLIFF_MIN_M) / 30.0).clamp(0.25, 1.0)),
            land,
        ))
    }

    fn sea_stack(&self) -> Option<RockFeature> {
        if !self.sea || !(STACK_DEPTH_M[0]..=STACK_DEPTH_M[1]).contains(&self.depth) {
            return None;
        }
        let (p, _) = self.cliff_chance(0.55)?;
        if self.keep >= p {
            return None;
        }
        let (x, z, level) = (self.x, self.z, self.water.level_m);
        let above = self.size(0, 6.0, 22.0);
        let rb = self.size(1, 2.5, 6.0);
        let rt = rb * self.size(2, 0.55, 0.9);
        let squash = self.size(3, 0.7, 1.0);
        // The whole foot stands in the water as drawn: the grid's water reaches a little
        // past the drawn shore (bilinear blending, the relief), and a stack straddling the
        // shoreline stood among the trees (Manhattan's Hudson shore, 1526).
        if level - highest_ground(self.field, x, z, f64::from(rb)) < STACK_DEPTH_M[0] {
            return None;
        }
        let seat = lowest_ground(self.field, x, z, f64::from(rb));
        let under = level - seat;
        let h = (under + above).min(MAX_FEATURE_HEIGHT_M);
        if h - under < 4.0 {
            return None;
        }
        Some(RockFeature {
            seat_m: DVec3::new(x, f64::from(seat), z),
            dims: [rb, rt, h, squash, 0.0, 0.0, 0.0, 0.0, 0.0],
            water_m: Some(level),
            ..self.base
        })
    }

    /// An arch's chance, and for a sea arch the direction to land.
    fn arch_chance(&self) -> Option<(f64, Option<DVec2>)> {
        if self.sea {
            if !(ARCH_DEPTH_M[0]..=ARCH_DEPTH_M[1]).contains(&self.depth) {
                return None;
            }
            let (p, land) = self.cliff_chance(0.3)?;
            return Some((p, Some(land)));
        }
        let desert = matches!(
            self.biome,
            BiomeClass::HotDesert | BiomeClass::ColdDesert | BiomeClass::Steppe
        );
        (desert && self.rough >= ARCH_MIN_ROUGHNESS).then(|| (0.3 * f64::from(self.rough), None))
    }

    fn arch(&self) -> Option<RockFeature> {
        let (p, land) = self.arch_chance()?;
        if self.keep >= p {
            return None;
        }
        let (l, mut h, t) = if land.is_some() {
            (
                self.size(0, 8.0, 18.0),
                self.size(1, 9.0, 20.0),
                self.size(4, 2.0, 4.5),
            )
        } else {
            (
                self.size(0, 6.0, 16.0),
                self.size(1, 6.0, 16.0),
                self.size(4, 1.5, 3.5),
            )
        };
        let a = l * self.size(2, 0.45, 0.62);
        let mut b = h * self.size(3, 0.5, 0.7);
        // The coastal ring's plane runs toward the land, its hole along the shore.
        let yaw = land.map_or(self.base.yaw, |d| (-d.y).atan2(d.x) as f32);
        let seat = lowest_ground(self.field, self.x, self.z, f64::from(a));
        let mut water_m = None;
        if land.is_some() {
            let under = (self.water.level_m - seat).max(0.0);
            b = b.max(under + 3.0);
            h = h.max(b + 2.5).min(MAX_FEATURE_HEIGHT_M);
            water_m = Some(self.water.level_m);
            if h - b < 1.5 {
                return None;
            }
        }
        Some(RockFeature {
            seat_m: DVec3::new(self.x, f64::from(seat), self.z),
            yaw,
            dims: [l, h, a, b, t, 0.0, 0.0, 0.0, 0.0],
            water_m,
            ..self.base
        })
    }

    /// The drawn ground (LOD 0) at a local point.
    fn drawn(&self, x: f64, z: f64) -> f32 {
        drawn_ground_m(self.field.grid, &self.field.settings, x, z, 0)
    }

    /// An overhang or a flight of ledges on a steep dry slope.
    fn on_slope(&self) -> Option<RockFeature> {
        if self.wet || self.rock < MIN_ROCK {
            return None;
        }
        let (x, z) = (self.x, self.z);
        let e = SLOPE_SPAN_M / 2.0;
        let g = DVec2::new(
            f64::from(self.drawn(x + e, z) - self.drawn(x - e, z)),
            f64::from(self.drawn(x, z + e) - self.drawn(x, z - e)),
        ) / SLOPE_SPAN_M;
        let slope = g.length() as f32;
        let overhang = self.kind == RockKind::Overhang;
        let (default_min, top) = if overhang {
            (OVERHANG_MIN_SLOPE, 0.4)
        } else {
            (LEDGE_MIN_SLOPE, 0.45)
        };
        let (min, mult) = if self.field.age.0 <= PRESENT_GEOGRAPHY_YEARS {
            let (lat, lon) = geo_to_latlon(render_to_geo(self.dir));
            slope_rock_bias(lat, lon, overhang, default_min)
        } else {
            (default_min, 1.0)
        };
        if slope < min {
            return None;
        }
        let p = (top * f64::from(((slope - min) / 0.5).clamp(0.2, 1.0)) * mult)
            .min(KIND_MAX_P[self.kind as usize]);
        if self.keep >= p {
            return None;
        }
        // Local +z downhill.
        let down = -g / g.length();
        let base = RockFeature {
            seat_m: DVec3::new(x, f64::from(self.drawn(x, z)), z),
            yaw: down.x.atan2(down.y) as f32,
            foot_m: NO_FOOT_M,
            ..self.base
        };
        if overhang {
            let dims = [
                self.size(0, 3.0, 8.0),
                self.size(1, 2.5, 7.0),
                self.size(2, 1.5, 3.5),
                self.size(3, 0.3, 1.5),
                slope,
                0.0,
                0.0,
                0.0,
                0.0,
            ];
            return Some(RockFeature { dims, ..base });
        }
        let dims = self.ledges(down, base.seat_m.y as f32)?;
        Some(RockFeature { dims, ..base })
    }

    /// A flight of ledges from `seat`: each shelf where the drawn ground uphill (local −z)
    /// reaches its height. `None` with fewer than two.
    fn ledges(&self, down: DVec2, seat: f32) -> Option<[f32; 9]> {
        let rise = self.size(3, 1.8, 3.5);
        let wanted = 2 + (3.0 * seed_unit(self.seed, STREAM_SIZE + 4)).floor() as usize;
        let mut dims = [
            self.size(0, 3.0, 10.0),
            self.size(1, 1.0, 2.8),
            self.size(2, 0.5, 1.1),
            rise,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ];
        let mut n = 1;
        for k in 1..wanted {
            let target = seat + k as f32 * rise;
            let found = (1..=60)
                .map(|i| 0.5 * f64::from(i))
                .find(|&s| self.drawn(self.x - down.x * s, self.z - down.y * s) >= target);
            let Some(s) = found else { break };
            dims[5 + k] = -s as f32;
            n = k + 1;
        }
        if n < 2 {
            return None;
        }
        dims[4] = n as f32;
        Some(dims)
    }

    fn karst_tower(&self) -> Option<RockFeature> {
        let humid = matches!(
            self.biome,
            BiomeClass::TropicalRainforest
                | BiomeClass::MonsoonSavanna
                | BiomeClass::TemperateBroadleaf
        );
        if !humid || !self.era.has_forests() || self.ground > TOWER_MAX_HEIGHT_M {
            return None;
        }
        if self.sea && self.depth > TOWER_MAX_DEPTH_M {
            return None;
        }
        let p = 0.5 * f64::from(tower_karst(self.dir, self.field.age));
        if self.keep >= p {
            return None;
        }
        let above = self.size(0, 10.0, 32.0);
        let rb = self.size(1, 3.5, 9.0).min(above / 2.2);
        let rt = rb * self.size(2, 0.35, 0.6);
        let flutes = self.size(3, 8.0, 14.0).round();
        let phase = self.size(4, 0.0, std::f32::consts::TAU);
        let seat = lowest_ground(self.field, self.x, self.z, f64::from(rb));
        let under = if self.sea {
            self.water.level_m - seat
        } else {
            0.0
        };
        let h = (under + above).min(MAX_FEATURE_HEIGHT_M);
        Some(RockFeature {
            seat_m: DVec3::new(self.x, f64::from(seat), self.z),
            dims: [rb, rt, h, flutes, phase, 0.0, 0.0, 0.0, 0.0],
            water_m: self.sea.then_some(self.water.level_m),
            ..self.base
        })
    }
}

#[cfg(test)]
mod tests;
