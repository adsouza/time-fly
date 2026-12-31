//! Chosen skylines (`data/culture/skylines.json`): a present-day city drawn on its own street
//! grid, its towers where today's tall buildings stand and lower blocks between, its great park
//! left open. Manhattan came first (owner, 2026-12-09: "generic skyscrapers in the parts of
//! Manhattan where they really exist: downtown and midtown (but shorter buildings between
//! those) and leave a rectangular park area in the middle for the iconic central park"), then
//! downtown San Francisco (owner, 2026-12-10: "very urban, with a cluster of skyscrapers in the
//! downtown area at the east side"), as two plans meeting at Market Street: the grid north of
//! it and the South of Market grid, each kept to its own side by its clip.
//!
//! - **The frame:** the tangent plane at the plan's origin (as a region's frame), turned
//!   `yaw_deg` east of north: `v` runs along the avenues, `u` across them. A plan surveyed a
//!   little off square gives `skew_deg`, the cross streets' further turn (Barcelona's Eixample:
//!   its cross streets meet the avenues at 90.25°).
//! - **Lines:** the avenues at the plan's `avenues_u_m`, the streets at its `streets_v_m` or at a
//!   set pitch from the origin's; each line its own width where the plan lists them.
//! - **Blocks:** between the plan's avenue lines (past either end, more at a set pitch) and its
//!   numbered streets (a set pitch from the origin's street, wide streets wider). A block is cut
//!   across into lots, narrower where the bake says towers stand.
//! - **Present-day buildings:** each surveyed source polygon contributes oriented, inscribed
//!   building pieces at its recorded location and height. Holes stay open, including the
//!   courtyards of the Eixample. Earlier years retain the period layouts described below.
//! - **Historical heights** come from the bake (`tools/bakers/bake_skylines.py`): each 100 m cell's share
//!   under buildings and its footprint-weighted median, 90th-percentile and highest height. A
//!   lot draws its height between the median and the 90th percentile, now and then up to the
//!   highest. A lot in a cell buildings barely cover (the water, piers, parks, highways) stays
//!   empty, and so does one in the plan's open ground (Central Park).
//! - **Perimeter blocks** (a plan's `perimeter`, Barcelona's Eixample): each block an octagon,
//!   its corners chamfered, ringed with houses along every side round a courtyard, workshops
//!   built over the courtyard where the bake finds it covered; the old roads crossing the grid
//!   at a slant (`cuts`: the Diagonal, Passeig de Gràcia) cut blocks into pieces, each ringed in
//!   turn ([`super::perimeter`]).
//! - **Buildings:** a lot as tall as [`TOWER_M`] or more is a glass tower ([`FORM_STEPPED`] in
//!   the kit's concrete and glass; in an era before [`CURTAIN_WALL_FROM_CE`] pale stone or brick,
//!   [`masonry`])
//!   set back from the lot's sides; a lower one fills its lot round
//!   a yard ([`FORM_COURTYARD_HOUSE`]: the "flats"), brick up to [`BRICK_M`], steel and glass above.
//! - **Sites:** each district (`district_m`, edges along the park's) is one [`Site`] of the
//!   present-day kit, so its layout stays within a settlement tile's reach and its built
//!   ground never spans the park. A block belongs to the district holding its centre, and its
//!   lots are drawn from its own seed, so a block looks the same from every region.
//! - **Lattice:** no lattice site stands on the plan's built cells or its open ground, or within
//!   [`CLAIM_M`] of them.
//!
//! Like every layout it reads no ground: the shell seats each building, the water fit leaves out
//! those in drawn water (never the whole district), and landmarks' footprints keep their ground.

mod mapped;
pub use mapped::Whole;
mod survey;

use std::borrow::Cow;

use std::sync::OnceLock;

use super::perimeter;
use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use crate::region::frame::{FrameBasis, RegionFrame};
use crate::region::noise::hash3;
use crate::settlement::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, FORM_STEPPED, Layout,
    MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED, MATERIAL_STONE,
    MaterialId, OrientedRect,
};
use crate::settlement::sites::seed_unit_at;
use crate::settlement::{Kits, Setting, Site, SiteOrigin, Style, Tier};
use crate::spatial::TileRect;
use crate::table_read::{Fault, ReadError};

/// A lot this tall (m) or taller is a tower.
pub const TOWER_M: f32 = 45.0;

/// Whether a surveyed building or part rectangle is a thin sliver (facade fin, mullion, cornice
/// strip, or degenerate polygon-split artefact) rather than a real building or wing.
pub fn is_sliver_rect(half: [f64; 2], height_m: f32, base_m: f32) -> bool {
    let min_w = 2.0 * half[0].min(half[1]);
    if min_w < 2.2 {
        return true;
    }
    let elevated_spire = base_m >= 0.7 * height_m && height_m - base_m <= 80.0;
    if elevated_spire {
        return false;
    }
    let h = f64::from(height_m);
    let area = 4.0 * half[0] * half[1];
    (height_m >= 24.0 && min_w < 4.0)
        || (height_m >= 20.0 && min_w < 4.5 && h / min_w > 8.0)
        || (height_m >= 20.0 && area < 20.0)
        || (height_m >= TOWER_M && h / min_w > 18.0)
}

/// The year glass curtain walls took over towers (the Seagram Building, 1958, after Lever House
/// and the UN Secretariat in 1952). A tower built before it is masonry: brick or stone, not
/// steel and glass (Tony, 2026-12-17: "towers constructed before steel & glass was in vogue
/// should render as stone or brick").
pub const CURTAIN_WALL_FROM_CE: CalendarYear = CalendarYear(1958);

/// The share of masonry towers faced in pale stone rather than brick where no record names a
/// tower's facing: most of Manhattan's 1920s and 1930s towers were clad in limestone, granite or
/// pale terracotta and brick (the Empire State, Rockefeller Center, the Chrysler's white brick),
/// the rest in darker brick.
pub const STONE_SHARE: f64 = 0.6;

/// What a masonry tower is faced with: as its record names it, or [`Facing::Mixed`] when it
/// doesn't.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(from = "u8")]
pub enum Facing {
    /// Unrecorded: stone for [`STONE_SHARE`] of towers, brick for the rest.
    #[default]
    Mixed,
    /// Brick (Shanghai's Park Hotel and Broadway Mansions).
    Brick,
    /// Pale dressed stone, granite or terracotta (the Royal York, Moscow's high-rises).
    Stone,
}

impl From<u8> for Facing {
    fn from(code: u8) -> Facing {
        match code {
            1 => Facing::Brick,
            2 => Facing::Stone,
            _ => Facing::Mixed,
        }
    }
}

/// A masonry tower's material by its `facing`; a mixed one's by the hash of `key`, its position
/// (m) in its plan's or survey's own frame, so a tower keeps its stone or brick from every
/// region.
pub fn masonry(facing: Facing, key: [i32; 2]) -> MaterialId {
    let stone = match facing {
        Facing::Brick => false,
        Facing::Stone => true,
        Facing::Mixed => {
            f64::from(hash3([key[0], key[1], 0], STONE_SALT)) / f64::from(u32::MAX) < STONE_SHARE
        }
    };
    if stone {
        MATERIAL_STONE
    } else {
        MATERIAL_BAKED_BRICK
    }
}
const STONE_SALT: u32 = 0x570E_FACE;

/// [`mapped_building`] built in `built`: a tower from before [`CURTAIN_WALL_FROM_CE`] is
/// `masonry` ([`masonry`]: pale stone or brick), not glass.
pub fn dated_building(
    footprint: OrientedRect,
    height_m: f32,
    built: CalendarYear,
    masonry: MaterialId,
) -> Building {
    let mut b = mapped_building(footprint, height_m);
    if built < CURTAIN_WALL_FROM_CE && b.material == MATERIAL_MONUMENT {
        b.material = masonry;
    }
    b
}

/// A measured wing is solid, with its recorded dimensions. Both dated skyline
/// districts and streamed present-day surveys use the same forms and materials.
pub fn mapped_building(footprint: OrientedRect, height_m: f32) -> Building {
    let tower = height_m >= TOWER_M;
    Building {
        footprint,
        height_m,
        form: if tower { FORM_STEPPED } else { FORM_HOUSE },
        material: if tower {
            MATERIAL_MONUMENT
        } else {
            MATERIAL_BAKED_BRICK
        },
    }
}

/// A block of flats up to this tall (m) is brick (the walk-ups, tenements and prewar apartment
/// blocks, every building under a tower's height: owner, 2026-12-09, "brick for small ones &
/// steel+glass for tall ones"), taller concrete and glass.
pub const BRICK_M: f32 = TOWER_M;
/// The lowest building (m).
pub const MIN_HEIGHT_M: f32 = 8.0;
/// A lot in a cell less than this share under buildings stays empty.
pub const MIN_COVER: f32 = 0.12;
/// A cell whose 90th-percentile height reaches this (m) is cut into tower lots.
pub const TALL_CELL_M: f32 = 60.0;
/// Lot widths across the block (m): in a tall cell, and elsewhere.
const TOWER_LOT_M: [f64; 2] = [32.0, 58.0];
const BLOCK_LOT_M: [f64; 2] = [55.0, 110.0];
/// The narrowest lot (m): a shorter remainder joins the lot before it.
const MIN_LOT_M: f64 = 24.0;
/// A tower covers this share of its lot's width, and this share of the block's depth.
const TOWER_WIDTH: [f64; 2] = [0.7, 0.9];
const TOWER_DEPTH: [f64; 2] = [0.5, 0.9];
/// The gap (m) between neighbouring buildings of a block.
const PARTY_GAP_M: f64 = 0.6;
/// The chance a lot draws its height up toward its cell's highest.
const PEAK_CHANCE: f64 = 0.1;
/// Lattice sites keep this far (m) off a plan's built cells and open ground.
pub const CLAIM_M: f64 = 200.0;

/// How far (m) a perimeter plan's building reaches from the centre of the built cell it
/// stands for: a lot's half-diagonal, or a courtyard's (the Eixample's 113 m blocks less two
/// 26 m rings leave a 61 m yard, 43 m from its centre to a corner), with the cell's own
/// half-diagonal added by [`Skyline::claims_cell`].
pub const PERIMETER_REACH_M: f64 = 50.0;

const SEED: u32 = 0x5C71_14E5;
const STREAM_WIDTH: u32 = 1;
const STREAM_HEIGHT: u32 = 2;
const STREAM_PEAK: u32 = 3;
const STREAM_TOWER: u32 = 4;
const STREAM_PEAK_HEIGHT: u32 = 5;
const STREAM_TOWER_DEPTH: u32 = 6;
const STREAM_TOWER_SIDE: u32 = 7;
const STREAM_LOT: u32 = 8;
const STREAM_YARD: u32 = 9;
/// A piece of a perimeter block smaller than this (m²) is left as street or square.
const MIN_PIECE_M2: f64 = 300.0;

/// One of a plan's districts, the site that draws its blocks.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum District {
    Grid {
        plan: u16,
        ij: [i32; 2],
    },
    Survey {
        plan: u16,
        ij: [i32; 2],
        year: CalendarYear,
    },
}

/// A cell's buildings: the share of it under buildings and its median, 90th-percentile and
/// highest heights (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Cell {
    pub cover: f32,
    pub h50: f32,
    pub h90: f32,
    pub hmax: f32,
}

/// A chosen skyline's plan and its baked heights.
#[derive(Clone, Debug)]
pub struct Skyline {
    pub id: String,
    pub name: String,
    /// The age from which it stands (it stands at every younger age, to [`Self::until`]).
    pub from: YearsBp,
    /// The age at which it gives way to the next era's heights (none for today's).
    pub until: Option<YearsBp>,
    /// Whether it is an earlier era of another plan (`eras` in `skylines.json`): the same
    /// streets and lots with the heights of its year, so its open ground is the plan's own.
    pub era: bool,
    /// Whether its towers are masonry: an era from before [`CURTAIN_WALL_FROM_CE`], whose
    /// towers were all built before glass curtain walls.
    pub masonry: bool,
    origin: FrameBasis,
    yaw: (f64, f64),
    /// The sine and cosine of the cross streets' turn, `yaw_deg + skew_deg`.
    cross: (f64, f64),
    avenues_u_m: Vec<f64>,
    avenue_width_m: f64,
    /// Each avenue's own width (m), where the plan lists them.
    avenue_widths_m: Vec<f64>,
    /// The streets' centre lines (m along) and widths, where the plan lists them (else at
    /// `street_pitch_m` from the origin's street).
    streets_v_m: Vec<f64>,
    street_widths_m: Vec<f64>,
    perimeter: Option<Perimeter>,
    cuts: Vec<Cut>,
    /// Its green streets and squares.
    pub green: Vec<Green>,
    avenue_pitch_out_m: f64,
    street_pitch_m: f64,
    street_width_m: f64,
    wide_street_width_m: f64,
    street_at_origin: i32,
    wide_streets: Vec<i32>,
    district_m: [f64; 2],
    district_origin_m: [f64; 2],
    /// Open ground: `[u range, v range]` (m).
    pub open: Vec<[[f64; 2]; 2]>,
    /// The age from which each of [`Self::open`] is open ground (Central Park from 1858),
    /// whatever the skyline's own.
    pub open_from: Vec<YearsBp>,
    /// The ground its buildings keep within, as a ring of `(u, v)` (m); empty for no bound.
    /// Two plans on either side of a street (San Francisco's grids meeting at Market Street)
    /// each keep to their own side, so their buildings never overlap.
    clip: Vec<[f64; 2]>,
    cell_m: f64,
    grid_origin_m: [f64; 2],
    columns: usize,
    rows: usize,
    cells: Vec<[u8; 4]>,
    mapped: Option<mapped::Mapped>,
    /// Its districts holding any lot, by `ij`.
    districts: Vec<[i32; 2]>,
    /// Its blocks' seed salt (from its id).
    salt: u32,
}

/// How a plan's perimeter blocks stand (`perimeter` in `skylines.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct Perimeter {
    /// How far (m) each corner is cut back along both sides.
    pub chamfer_m: f64,
    /// The houses' depth (m) behind the street.
    pub depth_m: f64,
    /// The range of a house's frontage (m).
    pub lot_m: [f64; 2],
    /// A courtyard whose cell the bake finds at least this share covered is built over.
    pub yard_cover: f32,
    /// The courtyard workshops' height range (m).
    pub yard_height_m: [f32; 2],
    /// Whether the houses are rendered (stucco and stone, [`MATERIAL_MUD_BRICK`] in the kit),
    /// not brick.
    pub rendered: bool,
}

/// An old road across a plan's grid, cutting its blocks (`cuts` in `skylines.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    pub name: String,
    /// Half its width (m) between the house fronts.
    pub half_m: f64,
    /// Its centre line, `(u, v)` (m).
    pub line: Vec<[f64; 2]>,
}

/// A green street or square on a plan's grid (`green` in `skylines.json`): ground taken from the
/// cars and given to people and planting (Barcelona's superblocks from 2016 and the Eixample's
/// green axes of 2023), which the paint lays near the camera over the district's asphalt.
#[derive(Clone, Debug, PartialEq)]
pub struct Green {
    pub name: String,
    /// The age from which it is green.
    pub from: YearsBp,
    /// Its `[u range, v range]` (m): a street's whole width between the two crossings' centre
    /// lines, or a crossing's square out to its corners' chamfers.
    pub rect: [[f64; 2]; 2],
}

/// A block between two avenues and two streets: its `[u range, v range]` (m) and its seed.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Block {
    pub u: [f64; 2],
    pub v: [f64; 2],
    pub seed: u32,
}

impl Skyline {
    /// Whether it stands at `age`.
    pub fn standing(&self, age: YearsBp) -> bool {
        age.0 <= self.from.0 && self.until.is_none_or(|u| age.0 > u.0)
    }

    /// The plan's point `(u, v)` (m) as a direction.
    pub fn dir(&self, u: f64, v: f64) -> RenderDir {
        let (s, c) = self.yaw;
        let (sk, ck) = self.cross;
        let east = u * ck + v * s;
        let north = -u * sk + v * c;
        self.origin.local_to_dir(east, -north)
    }

    /// `d` in the plan's frame `(u, v)` (m), where it has a place.
    pub fn uv(&self, d: RenderDir) -> Option<[f64; 2]> {
        let (east, south) = self.origin.dir_to_local(d)?;
        let (s, c) = self.yaw;
        let (sk, ck) = self.cross;
        let north = -south;
        let det = ck * c + s * sk;
        Some([(c * east - s * north) / det, (sk * east + ck * north) / det])
    }

    /// The baked cell holding `(u, v)`, where the bake has one.
    fn cell_index(&self, u: f64, v: f64) -> Option<usize> {
        let i = ((u - self.grid_origin_m[0]) / self.cell_m).floor();
        let j = ((v - self.grid_origin_m[1]) / self.cell_m).floor();
        if i < 0.0 || j < 0.0 || i >= self.columns as f64 || j >= self.rows as f64 {
            return None;
        }
        Some(j as usize * self.columns + i as usize)
    }

    /// The coverage and height statistics of the cell at this point.
    pub fn cell(&self, u: f64, v: f64) -> Option<Cell> {
        let [cover, h50, h90, hmax] = self.cells[self.cell_index(u, v)?];
        Some(Cell {
            cover: f32::from(cover) / 250.0,
            h50: 2.0 * f32::from(h50),
            h90: 2.0 * f32::from(h90),
            hmax: 2.0 * f32::from(hmax),
        })
    }

    /// Whether `(u, v)` lies in the plan's open ground, widened by `margin` (m).
    pub fn in_open(&self, u: f64, v: f64, margin: f64) -> bool {
        self.open.iter().any(|[a, b]| {
            u >= a[0] - margin && u <= a[1] + margin && v >= b[0] - margin && v <= b[1] + margin
        })
    }

    /// Whether `(u, v)` lies within the plan's clip (everywhere, without one).
    pub fn in_clip(&self, u: f64, v: f64) -> bool {
        if self.clip.is_empty() {
            return true;
        }
        let mut inside = false;
        let n = self.clip.len();
        for i in 0..n {
            let [ua, va] = self.clip[i];
            let [ub, vb] = self.clip[(i + n - 1) % n];
            if (va > v) != (vb > v) && u < ua + (ub - ua) * (v - va) / (vb - va) {
                inside = !inside;
            }
        }
        inside
    }

    /// Can a search extending `reach` metres on each axis touch the baked grid?
    fn near_cells(&self, u: f64, v: f64, reach: f64) -> bool {
        let [left, bottom] = self.grid_origin_m;
        u >= left - reach
            && u <= left + self.columns as f64 * self.cell_m + reach
            && v >= bottom - reach
            && v <= bottom + self.rows as f64 * self.cell_m + reach
    }

    fn built_cell(&self, u: f64, v: f64) -> bool {
        self.cell_index(u, v).is_some_and(|i| {
            self.mapped.as_ref().is_some_and(|m| m.occupies(i))
                || f32::from(self.cells[i][0]) / 250. >= MIN_COVER
        })
    }

    /// Whether `(u, v)` lies on or within [`CLAIM_M`] of a built cell or the open ground.
    pub fn claims(&self, u: f64, v: f64) -> bool {
        if self.in_open(u, v, CLAIM_M) {
            return true;
        }
        let k = (CLAIM_M / self.cell_m).ceil() as i32;
        if !self.near_cells(u, v, f64::from(k) * self.cell_m) {
            return false;
        }
        (-k..=k).any(|dj| {
            (-k..=k).any(|di| {
                self.built_cell(
                    u + f64::from(di) * self.cell_m,
                    v + f64::from(dj) * self.cell_m,
                )
            })
        })
    }

    /// Whether a city's fabric cell `cell_m` across, centred at `(u, v)`, could reach one of
    /// the plan's buildings. A perimeter plan's buildings stand within [`PERIMETER_REACH_M`] of
    /// a built cell's centre, and the cell's houses within its half-diagonal of its centre, so
    /// it claims a cell only where the two reaches meet: the city's houses run on up to the
    /// plan's edge, not [`CLAIM_M`] short of it (a grey band round the Eixample of 1929,
    /// renders 2026-12-11). Other plans, whose lots can be whole blocks, claim as
    /// [`Self::claims`].
    pub fn claims_cell(&self, u: f64, v: f64, cell_m: f64) -> bool {
        if self.perimeter.is_none() {
            return self.claims(u, v);
        }
        let half_diagonal = std::f64::consts::FRAC_1_SQRT_2;
        let reach = (cell_m + self.cell_m) * half_diagonal + PERIMETER_REACH_M;
        if self.in_open(u, v, reach) {
            return true;
        }
        if !self.near_cells(u, v, reach) {
            return false;
        }
        let [gu, gv] = self.grid_origin_m;
        let (i0, j0) = (
            ((u - gu) / self.cell_m).floor(),
            ((v - gv) / self.cell_m).floor(),
        );
        let k = (reach / self.cell_m).ceil() as i32 + 1;
        (-k..=k).any(|dj| {
            (-k..=k).any(|di| {
                let cu = gu + (i0 + f64::from(di) + 0.5) * self.cell_m;
                let cv = gv + (j0 + f64::from(dj) + 0.5) * self.cell_m;
                (cu - u).hypot(cv - v) <= reach && self.built_cell(cu, cv)
            })
        })
    }

    /// Avenue `k`'s centre line (m across): the plan's lines, and past either end more at
    /// `avenue_pitch_out_m`.
    fn avenue(&self, k: i64) -> f64 {
        let n = self.avenues_u_m.len() as i64;
        if k < 0 {
            self.avenues_u_m[0] + k as f64 * self.avenue_pitch_out_m
        } else if k >= n {
            self.avenues_u_m[n as usize - 1] + (k - n + 1) as f64 * self.avenue_pitch_out_m
        } else {
            self.avenues_u_m[k as usize]
        }
    }

    /// Avenue `k`'s width (m).
    fn avenue_width(&self, k: i64) -> f64 {
        usize::try_from(k)
            .ok()
            .and_then(|k| self.avenue_widths_m.get(k))
            .copied()
            .unwrap_or(self.avenue_width_m)
    }

    /// Street `n`'s centre line (m along) and width (m): the plan's listed lines (past either
    /// end, more at `street_pitch_m`), or every `street_pitch_m` from the origin's street.
    fn street(&self, n: i64) -> (f64, f64) {
        let wide = i32::try_from(n).is_ok_and(|n| self.wide_streets.contains(&n));
        let mut width = if wide {
            self.wide_street_width_m
        } else {
            self.street_width_m
        };
        let len = self.streets_v_m.len() as i64;
        if len == 0 {
            let v = (n - i64::from(self.street_at_origin)) as f64 * self.street_pitch_m;
            return (v, width);
        }
        let v = if n < 0 {
            self.streets_v_m[0] + n as f64 * self.street_pitch_m
        } else if n >= len {
            self.streets_v_m[len as usize - 1] + (n - len + 1) as f64 * self.street_pitch_m
        } else {
            if let Some(&w) = self.street_widths_m.get(n as usize) {
                width = w;
            }
            self.streets_v_m[n as usize]
        };
        (v, width)
    }

    /// The street whose centre line lies at or just south of `v` (m along).
    fn street_at(&self, v: f64) -> i64 {
        let lines = &self.streets_v_m;
        let pitch = self.street_pitch_m;
        if lines.is_empty() {
            return i64::from(self.street_at_origin) + (v / pitch).floor() as i64;
        }
        let last = lines.len() - 1;
        if v < lines[0] {
            ((v - lines[0]) / pitch).floor() as i64
        } else if v >= lines[last] {
            last as i64 + ((v - lines[last]) / pitch).floor() as i64
        } else {
            lines.partition_point(|&l| l <= v) as i64 - 1
        }
    }

    /// District `ij`'s `[u range, v range]` (m).
    pub fn district_bounds(&self, ij: [i32; 2]) -> [[f64; 2]; 2] {
        let [w, h] = self.district_m;
        let [u0, v0] = self.district_origin_m;
        let u = u0 + f64::from(ij[0]) * w;
        let v = v0 + f64::from(ij[1]) * h;
        [[u, u + w], [v, v + h]]
    }

    fn district_of(&self, u: f64, v: f64) -> [i32; 2] {
        let [w, h] = self.district_m;
        let [u0, v0] = self.district_origin_m;
        [((u - u0) / w).floor() as i32, ((v - v0) / h).floor() as i32]
    }

    /// The blocks whose centres lie in district `ij`.
    pub fn blocks(&self, ij: [i32; 2]) -> Vec<Block> {
        let [[ua, ub], [va, vb]] = self.district_bounds(ij);
        // From the block whose east avenue lies just west of the district.
        let pitch = self.avenue_pitch_out_m;
        let mut k = ((ua - self.avenue(0)) / pitch).floor().min(0.0) as i64 - 1;
        while self.avenue(k + 1) < ua - pitch {
            k += 1;
        }
        let n0 = self.street_at(va) - 1;
        let n1 = self.street_at(vb) + 2;
        let mut out = Vec::new();
        while self.avenue(k) < ub {
            let (a, b) = (self.avenue(k), self.avenue(k + 1));
            let u = [
                a + self.avenue_width(k) / 2.0,
                b - self.avenue_width(k + 1) / 2.0,
            ];
            for n in n0..n1 {
                let ((s0, w0), (s1, w1)) = (self.street(n), self.street(n + 1));
                let v = [s0 + w0 / 2.0, s1 - w1 / 2.0];
                let c = [(u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0];
                if c[0] >= ua && c[0] < ub && c[1] >= va && c[1] < vb {
                    out.push(Block {
                        u,
                        v,
                        seed: hash3([k as i32, n as i32, 0], self.salt),
                    });
                }
            }
            k += 1;
        }
        out
    }

    /// Block `b`'s buildings, in the plan's frame: footprints as `(centre (u, v), half (u, v))`
    /// with their heights, forms and materials.
    pub fn block_buildings(&self, b: &Block) -> Vec<PlanBuilding> {
        if let Some(mapped) = &self.mapped {
            let [i0, j0] = self.district_of(b.u[0], b.v[0]);
            let [i1, j1] = self.district_of(b.u[1], b.v[1]);
            return (i0..=i1)
                .flat_map(|i| (j0..=j1).map(move |j| [i, j]))
                .filter_map(|ij| mapped.groups.get(&ij))
                .flatten()
                .filter(|p| {
                    (b.u[0]..b.u[1]).contains(&p.centre[0])
                        && (b.v[0]..b.v[1]).contains(&p.centre[1])
                })
                .copied()
                .collect();
        }
        if let Some(p) = &self.perimeter {
            return self.perimeter_buildings(b, p);
        }
        let unit = |stream: u32, k: u64| seed_unit_at(b.seed, stream, k);
        let range = |[lo, hi]: [f64; 2], x: f64| lo + (hi - lo) * x;
        let vc = (b.v[0] + b.v[1]) / 2.0;
        let depth = b.v[1] - b.v[0];
        let mut out = Vec::new();
        let mut cursor = b.u[0];
        let mut k = 0u64;
        while b.u[1] - cursor >= MIN_LOT_M {
            k += 1;
            let tall = self
                .cell(cursor + MIN_LOT_M / 2.0, vc)
                .is_some_and(|c| c.h90 >= TALL_CELL_M);
            let mut width = range(
                if tall { TOWER_LOT_M } else { BLOCK_LOT_M },
                unit(STREAM_WIDTH, k),
            );
            if b.u[1] - (cursor + width) < MIN_LOT_M {
                width = b.u[1] - cursor;
            }
            let lot = [cursor, cursor + width];
            cursor += width;
            let uc = (lot[0] + lot[1]) / 2.0;
            if self.in_open(uc, vc, 0.0)
                || [lot[0], lot[1]]
                    .iter()
                    .any(|&u| self.in_open(u, b.v[0], 0.0) || self.in_open(u, b.v[1], 0.0))
            {
                continue;
            }
            let Some(cell) = self.cell(uc, vc).filter(|c| c.cover >= MIN_COVER) else {
                continue;
            };
            let t = unit(STREAM_HEIGHT, k);
            let mut h = cell.h50 + (cell.h90 - cell.h50).max(0.0) * (t * t) as f32;
            if unit(STREAM_PEAK, k) < PEAK_CHANCE {
                h = cell.h90 + (cell.hmax - cell.h90).max(0.0) * unit(STREAM_PEAK_HEIGHT, k) as f32;
            }
            let h = h.max(MIN_HEIGHT_M);
            let gap = PARTY_GAP_M / 2.0;
            let building = if h >= TOWER_M {
                let w = width * range(TOWER_WIDTH, unit(STREAM_TOWER, k));
                let d = depth * range(TOWER_DEPTH, unit(STREAM_TOWER_DEPTH, k));
                // Against one street or the other.
                let v = if unit(STREAM_TOWER_SIDE, k) < 0.5 {
                    b.v[0] + d / 2.0
                } else {
                    b.v[1] - d / 2.0
                };
                PlanBuilding {
                    centre: [uc, v],
                    half: [w / 2.0 - gap, d / 2.0 - gap],
                    yaw: 0.0,
                    height_m: h,
                    tower: true,
                    yard: false,
                    whole: None,
                }
            } else {
                PlanBuilding {
                    centre: [uc, vc],
                    half: [width / 2.0 - gap, depth / 2.0 - gap],
                    yaw: 0.0,
                    height_m: h,
                    tower: false,
                    yard: false,
                    whole: None,
                }
            };
            if building.corners().iter().any(|&[u, v]| !self.in_clip(u, v)) {
                continue;
            }
            out.push(building);
        }
        out
    }

    /// A perimeter lot's height (m) in `cell`, drawn by `unit`: between the cell's median and
    /// 90th percentile, now and then up to its highest only where the cell stands tall (a
    /// steeple or a dome in a cell of six-storey houses raises no tower beside it).
    fn lot_height(cell: Cell, unit: impl Fn(u32) -> f64) -> f32 {
        let t = unit(STREAM_HEIGHT);
        let mut h = cell.h50 + (cell.h90 - cell.h50).max(0.0) * (t * t) as f32;
        if cell.h90 >= TALL_CELL_M && unit(STREAM_PEAK) < PEAK_CHANCE {
            h = cell.h90 + (cell.hmax - cell.h90).max(0.0) * unit(STREAM_PEAK_HEIGHT) as f32;
        }
        h.max(MIN_HEIGHT_M)
    }

    /// Block `b`'s houses as a perimeter block ([`super::perimeter`]): the octagon cut by the
    /// plan's old roads, each piece ringed with houses, the whole block's courtyard built over
    /// where its cell is covered.
    fn perimeter_buildings(&self, b: &Block, p: &Perimeter) -> Vec<PlanBuilding> {
        let unit = |stream: u32, k: u64| seed_unit_at(b.seed, stream, k);
        let block = perimeter::octagon(b.u, b.v, p.chamfer_m);
        let mut pieces = vec![block.clone()];
        for cut in &self.cuts {
            for leg in cut.line.windows(2) {
                pieces = pieces
                    .iter()
                    .flat_map(|q| perimeter::split(q, leg[0], leg[1], cut.half_m))
                    .collect();
            }
        }
        let whole = pieces.len() == 1 && pieces[0] == block;
        let mut out = Vec::new();
        let keep = |pb: PlanBuilding, out: &mut Vec<PlanBuilding>| {
            if !pb.corners().iter().any(|&[u, v]| !self.in_clip(u, v)) {
                out.push(pb);
            }
        };
        for (i, piece) in pieces.iter().enumerate() {
            if perimeter::area(piece) < MIN_PIECE_M2 {
                continue;
            }
            let base = (i as u64 + 1) << 16;
            let lots = perimeter::ring(piece, p.depth_m, p.lot_m, PARTY_GAP_M, |k| {
                unit(STREAM_LOT, base + k)
            });
            for (k, lot) in lots.iter().enumerate() {
                let [u, v] = lot.centre;
                if self.in_open(u, v, 0.0) {
                    continue;
                }
                let Some(cell) = self.cell(u, v).filter(|c| c.cover >= MIN_COVER) else {
                    continue;
                };
                let k = base + k as u64 + 1;
                let h = Self::lot_height(cell, |s| unit(s, k));
                keep(
                    PlanBuilding {
                        centre: lot.centre,
                        half: lot.half,
                        yaw: lot.yaw,
                        height_m: h,
                        tower: h >= TOWER_M,
                        yard: false,
                        whole: None,
                    },
                    &mut out,
                );
            }
        }
        let centre = [(b.u[0] + b.u[1]) / 2.0, (b.v[0] + b.v[1]) / 2.0];
        let built_over = self
            .cell(centre[0], centre[1])
            .is_some_and(|c| c.cover >= p.yard_cover);
        if whole
            && built_over
            && !self.in_open(centre[0], centre[1], 0.0)
            && let Some([yu, yv]) = perimeter::courtyard(&block, p.depth_m + PARTY_GAP_M)
        {
            let [lo, hi] = p.yard_height_m;
            keep(
                PlanBuilding {
                    centre: [(yu[0] + yu[1]) / 2.0, (yv[0] + yv[1]) / 2.0],
                    half: [(yu[1] - yu[0]) / 2.0, (yv[1] - yv[0]) / 2.0],
                    yaw: 0.0,
                    height_m: lo + (hi - lo) * unit(STREAM_YARD, 0) as f32,
                    tower: false,
                    yard: true,
                    whole: None,
                },
                &mut out,
            );
        }
        out
    }

    fn district_buildings(&self, ij: [i32; 2]) -> Cow<'_, [PlanBuilding]> {
        if let Some(mapped) = &self.mapped {
            return Cow::Borrowed(mapped.groups.get(&ij).map_or(&[], Vec::as_slice));
        }
        Cow::Owned(
            self.blocks(ij)
                .iter()
                .flat_map(|b| self.block_buildings(b))
                .collect(),
        )
    }

    /// Its districts that hold a lot.
    pub fn districts(&self) -> &[[i32; 2]] {
        &self.districts
    }

    /// The direction of district `ij`'s centre.
    pub fn district_centre(&self, ij: [i32; 2]) -> RenderDir {
        let [[u0, u1], [v0, v1]] = self.district_bounds(ij);
        self.dir((u0 + u1) / 2.0, (v0 + v1) / 2.0)
    }

    /// District `ij`'s cleared ground in the plan's frame, `[[u0, u1], [v0, v1]]` ([`clearing`]):
    /// its buildings' extent grown by [`CLEARED_REACH_M`], kept to the district but never
    /// inside the buildings (a block may run a little past the district's edge). `None`
    /// without buildings.
    pub fn cleared(&self, ij: [i32; 2]) -> Option<[[f64; 2]; 2]> {
        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for b in self.district_buildings(ij).iter() {
            for c in b.corners() {
                for k in 0..2 {
                    lo[k] = lo[k].min(c[k]);
                    hi[k] = hi[k].max(c[k]);
                }
            }
        }
        if lo[0] > hi[0] {
            return None;
        }
        let bounds = self.district_bounds(ij);
        Some([0, 1].map(|k| {
            [
                (lo[k] - CLEARED_REACH_M).max(bounds[k][0]).min(lo[k]),
                (hi[k] + CLEARED_REACH_M).min(bounds[k][1]).max(hi[k]),
            ]
        }))
    }
}

/// A building of a block in the plan's frame.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PlanBuilding {
    /// Its footprint's centre `(u, v)` and half sizes along `u` and `v` (m), turned `yaw`
    /// (radians, counter-clockwise from `u`: a perimeter block's chamfers and cut sides).
    pub centre: [f64; 2],
    pub half: [f64; 2],
    pub yaw: f64,
    pub height_m: f32,
    /// A tower (else a block of flats round a yard).
    pub tower: bool,
    /// The workshops over a perimeter block's courtyard.
    pub yard: bool,
    /// The mapped building it is a piece of.
    pub whole: Option<Whole>,
}

impl PlanBuilding {
    /// Its footprint's corners `(u, v)` (m).
    pub fn corners(&self) -> [[f64; 2]; 4] {
        perimeter::corners(self.centre, self.half, self.yaw)
    }
}

fn b64(text: &str) -> Option<Vec<u8>> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let bytes: Vec<u8> = text.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    let body = bytes
        .strip_suffix(b"==")
        .or_else(|| bytes.strip_suffix(b"="))
        .unwrap_or(&bytes);
    let mut out = Vec::with_capacity(body.len() * 3 / 4);
    for chunk in body.chunks(4) {
        let mut acc = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            acc |= u32::from(val(c)?) << (18 - 6 * i);
        }
        let n = chunk.len() * 6 / 8;
        out.extend(&acc.to_be_bytes()[1..1 + n]);
    }
    Some(out)
}

/// Parses a plan (an entry of `skylines.json`) and its baked heights.
pub fn skyline_from_json(plan: &serde_json::Value, baked: &str) -> Result<Skyline, ReadError> {
    let id = plan["id"].as_str().unwrap_or("?").to_string();
    let mut s = parsed(plan, baked, &id)?;
    s.districts = match &s.mapped {
        Some(mapped) => {
            s.from = YearsBp(s.from.0.min(mapped.year.age().0));
            mapped.groups.keys().copied().collect()
        }
        None => s.lot_districts(),
    };
    Ok(s)
}

/// Plan `plan`'s era `era` (an entry of its `eras`) with that era's baked heights: the plan's
/// streets, lots and seeds, standing from the era's `from_year` until its `until_year`.
pub fn era_from_json(
    plan: &serde_json::Value,
    era: &serde_json::Value,
    baked: &str,
) -> Result<Skyline, ReadError> {
    let id = plan["id"].as_str().unwrap_or("?");
    let year = era["year"].as_i64().unwrap_or(0);
    let era_id = format!("{id}-{year}");
    let bad = |what: &str| Fault::rule(what.to_owned()).at(&era_id);
    let year_of = |key: &str| {
        era[key]
            .as_i64()
            .map(|y| YearsBp::of_year(y as i32))
            .ok_or_else(|| bad(key))
    };
    let mut s = parsed(plan, baked, &era_id)?;
    s.from = year_of("from_year")?;
    s.until = Some(year_of("until_year")?);
    if s.until.is_some_and(|u| u.0 >= s.from.0) {
        return Err(bad("until_year not after from_year"));
    }
    s.era = true;
    s.masonry = year < i64::from(CURTAIN_WALL_FROM_CE.get());
    // An earlier era's ground is green only where it was green when the era began.
    let from = s.from;
    s.green.retain(|g| g.from.0 >= from.0);
    s.districts = s.lot_districts();
    Ok(s)
}

/// A plan's `green` list: each a street along an avenue (`avenue_m` with its `v_m` ends) or a
/// street (`street_m` with its `u_m` ends), as wide as the plan's line it names, or a crossing's
/// square (`square_m`, the two lines' crossing) out to the corners' chamfers; each `from_year`.
fn green_from_json(
    list: &serde_json::Value,
    avenues: &[f64],
    avenue_widths: &[f64],
    streets: &[f64],
    street_widths: &[f64],
    chamfer_m: f64,
) -> Result<Vec<Green>, ReadError> {
    let bad = |what: &str| Fault::rule(what.to_owned()).at("green");
    let Some(items) = list.as_array() else {
        return Ok(Vec::new());
    };
    // A listed line's width: green ground lies only on the plan's own lines.
    let width = |lines: &[f64], widths: &[f64], at: f64, what: &str| {
        lines
            .iter()
            .position(|&l| (l - at).abs() < 0.01)
            .and_then(|k| widths.get(k))
            .copied()
            .ok_or_else(|| {
                bad(&format!(
                    "{what} {at} is not one of the plan's listed lines"
                ))
            })
    };
    let span = |v: &serde_json::Value, what: &str| -> Result<[f64; 2], ReadError> {
        match v
            .as_array()
            .map(|a| a.iter().map(|x| x.as_f64()).collect::<Vec<_>>())
        {
            Some(a) if a.len() == 2 && a.iter().all(Option::is_some) => {
                let (x, y) = (a[0].unwrap_or(0.0), a[1].unwrap_or(0.0));
                if x < y {
                    Ok([x, y])
                } else {
                    Err(bad(&format!("{what} ends not in order")))
                }
            }
            _ => Err(bad(what)),
        }
    };
    items
        .iter()
        .map(|g| {
            let name = g["name"].as_str().unwrap_or("?").to_string();
            let year = g["from_year"].as_i64().ok_or_else(|| bad("from_year"))?;
            let rect = if let Some(u) = g["avenue_m"].as_f64() {
                let half = width(avenues, avenue_widths, u, "avenue")? / 2.0;
                [[u - half, u + half], span(&g["v_m"], "avenue's v_m")?]
            } else if let Some(v) = g["street_m"].as_f64() {
                let half = width(streets, street_widths, v, "street")? / 2.0;
                [span(&g["u_m"], "street's u_m")?, [v - half, v + half]]
            } else {
                let at = |k: usize| g["square_m"].get(k).and_then(serde_json::Value::as_f64);
                let (Some(u), Some(v)) = (at(0), at(1)) else {
                    return Err(bad(&format!("{name}: avenue_m, street_m or square_m")));
                };
                let hu = width(avenues, avenue_widths, u, "square's avenue")? / 2.0 + chamfer_m;
                let hv = width(streets, street_widths, v, "square's street")? / 2.0 + chamfer_m;
                [[u - hu, u + hu], [v - hv, v + hv]]
            };
            Ok(Green {
                name,
                from: YearsBp::of_year(year as i32),
                rect,
            })
        })
        .collect()
}

/// Plan `plan` with the heights baked under `baked_id`, its seeds from the plan's own id and
/// no districts yet.
fn parsed(plan: &serde_json::Value, baked: &str, baked_id: &str) -> Result<Skyline, ReadError> {
    let id = plan["id"].as_str().unwrap_or("?").to_string();
    let r = Reader { id: &id };
    let baked = r.baked(baked, baked_id)?;
    let [lat, lon] = r.pair(&plan["origin"], "origin")?;
    let (columns, rows, cells) = r.cells(&baked)?;
    let yaw = r.num(&plan["yaw_deg"], "yaw")?.to_radians();
    let skew = r.skew(plan)?;
    let (streets_v_m, street_widths_m) = r.streets(plan)?;
    let streets_listed = !streets_v_m.is_empty();
    let avenue_widths_m = r.list(plan, "avenue_widths_m")?;
    let perimeter = plan.get("perimeter").map(|p| r.perimeter(p)).transpose()?;
    let cuts = r.cuts(plan)?;
    let avenues_u_m = r.avenues(plan, &avenue_widths_m)?;
    let open = r.open(plan)?;
    let from = YearsBp::of_year(r.num(&plan["from_year"], "from_year")? as i32);
    let open_from = r.open_from(plan, from)?;
    let green = green_from_json(
        &plan["green"],
        &avenues_u_m,
        &avenue_widths_m,
        &streets_v_m,
        &street_widths_m,
        perimeter.as_ref().map_or(0.0, |p| p.chamfer_m),
    )?;
    let widths = r.widths(plan)?;
    let mut skyline = Skyline {
        name: plan["name"].as_str().unwrap_or(&id).to_string(),
        from,
        until: None,
        era: false,
        masonry: false,
        origin: RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis(),
        yaw: yaw.sin_cos(),
        cross: (yaw + skew).sin_cos(),
        avenues_u_m,
        avenue_width_m: widths.avenue_width_m,
        avenue_widths_m,
        streets_v_m,
        street_widths_m,
        perimeter,
        cuts,
        green,
        avenue_pitch_out_m: widths.avenue_pitch_out_m,
        street_pitch_m: widths.street_pitch_m,
        street_width_m: widths.street_width_m,
        wide_street_width_m: widths.wide_street_width_m,
        street_at_origin: r.street_at_origin(plan, streets_listed)?,
        wide_streets: wide_streets(plan),
        district_m: r.pair(&plan["district_m"], "district")?,
        district_origin_m: r.pair(&plan["district_origin_m"], "district origin")?,
        open,
        open_from,
        clip: r.clip(plan)?,
        cell_m: r.num(&baked["cell_m"], "cell")?,
        grid_origin_m: [r.num(&baked["u0_m"], "u0")?, r.num(&baked["v0_m"], "v0")?],
        columns,
        rows,
        cells,
        mapped: None,
        districts: Vec::new(),
        salt: id
            .bytes()
            .fold(SEED, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)),
        id: baked_id.to_string(),
    };
    if let Some(data) = baked.get("footprints") {
        skyline.mapped = Some(mapped::Mapped::parse(data, &skyline)?);
    }
    Ok(skyline)
}

/// The plan's wide streets, by number.
fn wide_streets(plan: &serde_json::Value) -> Vec<i32> {
    plan["wide_streets"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|n| n.as_i64())
                .map(|n| n as i32)
                .collect()
        })
        .unwrap_or_default()
}

/// A plan's street and avenue widths and pitches (m).
struct PlanWidths {
    avenue_width_m: f64,
    avenue_pitch_out_m: f64,
    street_pitch_m: f64,
    street_width_m: f64,
    wide_street_width_m: f64,
}

/// Reads a skyline plan's JSON, naming the plan in its errors.
struct Reader<'a> {
    id: &'a str,
}

impl Reader<'_> {
    fn bad(&self, what: &str) -> ReadError {
        Fault::rule(what.to_owned()).at(self.id)
    }

    fn num(&self, v: &serde_json::Value, what: &str) -> Result<f64, ReadError> {
        v.as_f64().ok_or_else(|| self.bad(what))
    }

    /// The baked heights file, which must be this plan's.
    fn baked(&self, baked: &str, baked_id: &str) -> Result<serde_json::Value, ReadError> {
        let baked: serde_json::Value =
            serde_json::from_str(baked).map_err(|e| self.bad(&format!("heights: {e}")))?;
        if baked["id"].as_str() != Some(baked_id) {
            return Err(self.bad("heights of another plan"));
        }
        Ok(baked)
    }

    /// The cross streets' skew from square (radians), none where the plan gives none.
    fn skew(&self, plan: &serde_json::Value) -> Result<f64, ReadError> {
        plan.get("skew_deg")
            .map_or(Ok(0.0), |k| Ok(self.num(k, "skew")?.to_radians()))
    }

    fn pair(&self, v: &serde_json::Value, what: &str) -> Result<[f64; 2], ReadError> {
        Ok([self.num(&v[0], what)?, self.num(&v[1], what)?])
    }

    /// The numbers listed under `key`, none when it is missing.
    fn list(&self, plan: &serde_json::Value, key: &str) -> Result<Vec<f64>, ReadError> {
        plan.get(key)
            .map(|a| {
                a.as_array()
                    .ok_or_else(|| self.bad(key))?
                    .iter()
                    .map(|x| self.num(x, key))
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()
            .map(Option::unwrap_or_default)
    }

    /// The points listed in `v`, at least `min` of them (else `few`).
    fn points(
        &self,
        v: &serde_json::Value,
        what: &str,
        point: &str,
        min: usize,
        few: &str,
    ) -> Result<Vec<[f64; 2]>, ReadError> {
        let points = v
            .as_array()
            .ok_or_else(|| self.bad(what))?
            .iter()
            .map(|q| self.pair(q, point))
            .collect::<Result<Vec<_>, _>>()?;
        if points.len() < min {
            return Err(self.bad(few));
        }
        Ok(points)
    }

    /// The baked heights' grid: columns, rows and cells.
    fn cells(&self, baked: &serde_json::Value) -> Result<(usize, usize, Vec<[u8; 4]>), ReadError> {
        let columns = baked["columns"]
            .as_u64()
            .ok_or_else(|| self.bad("columns"))? as usize;
        let rows = baked["rows"].as_u64().ok_or_else(|| self.bad("rows"))? as usize;
        let bytes = baked["cells"]
            .as_str()
            .and_then(b64)
            .ok_or_else(|| self.bad("cells"))?;
        if bytes.len() != columns * rows * 4 {
            return Err(self.bad("cells of the wrong size"));
        }
        Ok((columns, rows, bytes.as_chunks::<4>().0.to_vec()))
    }

    /// The listed streets (south to north) and their widths.
    fn streets(&self, plan: &serde_json::Value) -> Result<(Vec<f64>, Vec<f64>), ReadError> {
        let streets_v_m = self.list(plan, "streets_v_m")?;
        if streets_v_m.windows(2).any(|w| w[0] >= w[1]) {
            return Err(self.bad("streets not in order south to north"));
        }
        let street_widths_m = self.list(plan, "street_widths_m")?;
        if !street_widths_m.is_empty() && street_widths_m.len() != streets_v_m.len() {
            return Err(self.bad("a width for every street"));
        }
        Ok((streets_v_m, street_widths_m))
    }

    /// The avenues (west to east), checked against their listed widths.
    fn avenues(
        &self,
        plan: &serde_json::Value,
        avenue_widths_m: &[f64],
    ) -> Result<Vec<f64>, ReadError> {
        let avenues_u_m: Vec<f64> = plan["avenues_u_m"]
            .as_array()
            .ok_or_else(|| self.bad("avenues"))?
            .iter()
            .map(|a| self.num(a, "avenue"))
            .collect::<Result<_, _>>()?;
        if avenues_u_m.is_empty() || avenues_u_m.windows(2).any(|w| w[0] >= w[1]) {
            return Err(self.bad("avenues not in order west to east"));
        }
        if !avenue_widths_m.is_empty() && avenue_widths_m.len() != avenues_u_m.len() {
            return Err(self.bad("a width for every avenue"));
        }
        Ok(avenues_u_m)
    }

    fn perimeter(&self, p: &serde_json::Value) -> Result<Perimeter, ReadError> {
        Ok(Perimeter {
            chamfer_m: self.num(&p["chamfer_m"], "chamfer")?,
            depth_m: self.num(&p["depth_m"], "depth")?,
            lot_m: self.pair(&p["lot_m"], "lot")?,
            yard_cover: self.num(&p["yard_cover"], "yard cover")? as f32,
            yard_height_m: self
                .pair(&p["yard_height_m"], "yard_height_m")?
                .map(|h| h as f32),
            rendered: p["walls"].as_str() == Some("rendered"),
        })
    }

    fn cuts(&self, plan: &serde_json::Value) -> Result<Vec<Cut>, ReadError> {
        let Some(cuts) = plan["cuts"].as_array() else {
            return Ok(Vec::new());
        };
        cuts.iter()
            .map(|c| {
                let line = self.points(
                    &c["line_m"],
                    "cut line",
                    "cut point",
                    2,
                    "a cut needs two points or more",
                )?;
                Ok(Cut {
                    name: c["name"].as_str().unwrap_or("?").to_string(),
                    half_m: self.num(&c["width_m"], "cut width")? / 2.0,
                    line,
                })
            })
            .collect()
    }

    fn open(&self, plan: &serde_json::Value) -> Result<Vec<[[f64; 2]; 2]>, ReadError> {
        let Some(open) = plan["open"].as_array() else {
            return Ok(Vec::new());
        };
        open.iter()
            .map(|o| {
                Ok([
                    self.pair(&o["u_m"], "open u")?,
                    self.pair(&o["v_m"], "open v")?,
                ])
            })
            .collect()
    }

    /// Each open space's first year, the plan's own (`from`) unless it gives one.
    fn open_from(
        &self,
        plan: &serde_json::Value,
        from: YearsBp,
    ) -> Result<Vec<YearsBp>, ReadError> {
        let Some(open) = plan["open"].as_array() else {
            return Ok(Vec::new());
        };
        open.iter()
            .map(|o| match o.get("from_year") {
                None => Ok(from),
                Some(y) => y
                    .as_i64()
                    .map(|y| YearsBp::of_year(y as i32))
                    .ok_or_else(|| self.bad("open from_year")),
            })
            .collect()
    }

    fn widths(&self, plan: &serde_json::Value) -> Result<PlanWidths, ReadError> {
        Ok(PlanWidths {
            avenue_width_m: self.num(&plan["avenue_width_m"], "avenue width")?,
            avenue_pitch_out_m: self.num(&plan["avenue_pitch_out_m"], "avenue pitch")?,
            street_pitch_m: self.num(&plan["street_pitch_m"], "street pitch")?,
            street_width_m: self.num(&plan["street_width_m"], "street width")?,
            wide_street_width_m: self.num(&plan["wide_street_width_m"], "wide street width")?,
        })
    }

    fn street_at_origin(
        &self,
        plan: &serde_json::Value,
        streets_listed: bool,
    ) -> Result<i32, ReadError> {
        match plan.get("street_at_origin") {
            None if streets_listed => Ok(0),
            None => Err(self.bad("origin street")),
            Some(n) => Ok(self.num(n, "origin street")? as i32),
        }
    }

    fn clip(&self, plan: &serde_json::Value) -> Result<Vec<[f64; 2]>, ReadError> {
        match plan.get("clip_m") {
            None => Ok(Vec::new()),
            Some(c) => self.points(
                c,
                "clip",
                "clip point",
                3,
                "clip needs three points or more",
            ),
        }
    }
}

impl Skyline {
    /// Every district any lot-bearing cell's centre falls in that holds a lot.
    fn lot_districts(&self) -> Vec<[i32; 2]> {
        let s = self;
        let mut ds: Vec<[i32; 2]> = Vec::new();
        for j in 0..s.rows {
            for i in 0..s.columns {
                if f32::from(s.cells[j * s.columns + i][0]) / 250.0 < MIN_COVER {
                    continue;
                }
                let u = s.grid_origin_m[0] + (i as f64 + 0.5) * s.cell_m;
                let v = s.grid_origin_m[1] + (j as f64 + 0.5) * s.cell_m;
                let d = s.district_of(u, v);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        ds.push([d[0] + di, d[1] + dj]);
                    }
                }
            }
        }
        ds.sort_unstable();
        ds.dedup();
        ds.retain(|&ij| {
            s.blocks(ij)
                .iter()
                .any(|b| !s.block_buildings(b).is_empty())
        });
        ds
    }
}

include!(concat!(env!("OUT_DIR"), "/skylines.rs"));

/// The compiled-in skylines, parsed once.
pub fn shipped() -> &'static [Skyline] {
    static DATA: OnceLock<Vec<Skyline>> = OnceLock::new();
    DATA.get_or_init(|| {
        let plans: serde_json::Value =
            serde_json::from_str(include_str!("../../../../../data/culture/skylines.json"))
                .expect("the shipped skyline plans");
        plans["skylines"]
            .as_array()
            .expect("skylines")
            .iter()
            .flat_map(|p| {
                let id = p["id"].as_str().expect("an id");
                let mut now = skyline_from_json(p, baked(id)).expect("a shipped skyline");
                // A present survey gives no construction dates. Between the last dated
                // reconstruction and its release, retain the original statistical layout.
                let mapped = now.mapped.take();
                let preceding = mapped.as_ref().and_then(|_| {
                    let start =
                        YearsBp::of_year(p["from_year"].as_i64().expect("plan start") as i32);
                    if start.0 <= now.from.0 {
                        return None;
                    }
                    let mut prior = now.clone();
                    prior.districts = prior.lot_districts();
                    prior.from = start;
                    prior.until = Some(now.from);
                    prior.id = format!("{id}-before-survey");
                    prior.era = true;
                    Some(prior)
                });
                now.mapped = mapped;
                let eras = p["eras"].as_array().into_iter().flatten().map(move |e| {
                    let year = e["year"].as_i64().expect("an era's year");
                    era_from_json(p, e, baked(&format!("{id}-{year}")))
                        .expect("a shipped skyline era")
                });
                std::iter::once(now).chain(eras).chain(preceding)
            })
            .collect()
    })
}

/// The site's buildings stand at measured footprints rather than statistical lots.
pub fn has_mapped_footprints(d: District) -> bool {
    match d {
        District::Grid { plan, .. } => shipped()
            .get(usize::from(plan))
            .is_some_and(|s| s.mapped.is_some()),
        District::Survey { .. } => true,
    }
}

/// Whether the site's buildings are whole street-block lots, which give way to rows of houses
/// where a real street or a survey's real houses share their block ([`super::street_rows`]).
pub fn has_street_rows(d: District) -> bool {
    match d {
        District::Grid { plan, .. } => shipped()
            .get(usize::from(plan))
            .is_some_and(|s| s.mapped.is_none() && s.perimeter.is_none()),
        District::Survey { .. } => false,
    }
}

/// The share of the ground in and within `reach_m` of `lot` that buildings cover by the bake of
/// `site`'s plan: `lot` lies in the site's own frame, as [`layout`] lays it.
pub fn cover_round(site: &Site, lot: &OrientedRect, reach_m: f64) -> f64 {
    let SiteOrigin::Skyline(District::Grid { plan, .. }) = site.origin else {
        return 0.0;
    };
    let Some(s) = shipped().get(usize::from(plan)) else {
        return 0.0;
    };
    let local = RegionFrame {
        center: site.centre,
    }
    .basis();
    let (sin, cos) = lot.yaw.sin_cos();
    let steps = -COVER_STEPS..=COVER_STEPS;
    let shares = steps.clone().flat_map(|i| {
        steps.clone().map(move |j| {
            let u = (lot.half[0] + reach_m) * f64::from(i) / f64::from(COVER_STEPS);
            let v = (lot.half[1] + reach_m) * f64::from(j) / f64::from(COVER_STEPS);
            let x = lot.centre[0] + u * cos + v * sin;
            let z = lot.centre[1] - u * sin + v * cos;
            s.uv(local.local_to_dir(x, z))
                .and_then(|[u, v]| s.cell(u, v))
                .map_or(0.0, |cell| f64::from(cell.cover))
        })
    });
    shares.sum::<f64>() / f64::from((2 * COVER_STEPS + 1).pow(2))
}

/// Whether a lattice site at `d` stands down for a skyline standing at `age`
/// ([`Skyline::claims`]).
pub fn claims(d: RenderDir, age: YearsBp) -> bool {
    shipped()
        .iter()
        .any(|s| s.standing(age) && s.uv(d).is_some_and(|[u, v]| s.claims(u, v)))
        || survey::claims(d, age, CLAIM_M)
}

/// Whether a city's fabric cell `cell_m` across centred at `d` would reach a plan's buildings
/// standing at `age` ([`Skyline::claims_cell`]): the city's footprint leaves its houses out of
/// such a cell ([`super::footprint`]), the plan's own buildings stand there. A survey claims only
/// ground it saw whole: a few documented towers stand among the city's houses, which keep off
/// their outlines one by one. (Each tower took every cell within 70 m of it, so Montreal's 29 of
/// 1991 stood on a kilometre of grass; renders, 2026-12-30.)
pub fn claims_fabric(d: RenderDir, age: YearsBp, cell_m: f64) -> bool {
    shipped()
        .iter()
        .any(|s| s.standing(age) && s.uv(d).is_some_and(|[u, v]| s.claims_cell(u, v, cell_m)))
        || survey::surveyed_whole(d, age)
}

/// Whether a surveyed building standing at `age` comes within `margin` (m) of `d`.
pub fn towers_near(d: RenderDir, age: YearsBp, margin: f64) -> bool {
    survey::claims(d, age, margin)
}

/// [`cover_round`] reads this many points to each side of a lot's middle, both ways.
const COVER_STEPS: i32 = 2;

/// Open ground farther than this (m) from a region's centre is none of its business.
const OPEN_REACH_M: f64 = 200_000.0;

/// The plans' open ground (Central Park) open at `age`, as rects in the region-local frame of
/// `basis`: the terrain's paint lays no field parcel there (owner, 2026-12-09: "Why does
/// Central Park have a weird brown zigzag on it? It should just be all green").
pub fn open_ground(basis: &FrameBasis, age: YearsBp) -> Vec<OrientedRect> {
    let mut out = Vec::new();
    for s in shipped().iter().filter(|s| !s.era) {
        for (&[[u0, u1], [v0, v1]], from) in s.open.iter().zip(&s.open_from) {
            if age.0 > from.0 {
                continue;
            }
            let (uc, vc) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
            let (Some(c), Some(e)) = (
                basis.dir_to_local(s.dir(uc, vc)),
                basis.dir_to_local(s.dir(uc + 1.0, vc)),
            ) else {
                continue;
            };
            if c.0.hypot(c.1) > OPEN_REACH_M {
                continue;
            }
            out.push(OrientedRect {
                centre: [c.0, c.1],
                half: [(u1 - u0) / 2.0, (v1 - v0) / 2.0],
                yaw: (-(e.1 - c.1)).atan2(e.0 - c.0),
            });
        }
    }
    out
}

/// The sites of the skyline districts standing at `age` whose centres lie in the region-local
/// `tile` of the region framed by `basis`.
pub fn sites_in(kits: &Kits, basis: &FrameBasis, tile: TileRect, age: YearsBp) -> Vec<Site> {
    let mut out = Vec::new();
    let mut add = |district, ij: [i32; 2], p, centre| {
        if basis
            .dir_to_local(centre)
            .is_some_and(|(x, z)| tile.contains(x, z))
        {
            out.push(Site {
                origin: SiteOrigin::Skyline(district),
                tier: Tier::Town,
                kit: kits.for_family("metro"),
                centre,
                seed: hash3([ij[0], ij[1], p as i32], SEED),
                buildings: 0,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: Setting::OPEN,
                style: Style::Metro,
                room_m: None,
            });
        }
    };
    for (p, s) in shipped().iter().enumerate() {
        if s.standing(age) {
            for &ij in s.districts() {
                add(
                    District::Grid { plan: p as u16, ij },
                    ij,
                    p,
                    s.district_centre(ij),
                );
            }
        }
    }
    survey::districts(basis, tile, age, &mut add);
    out
}

/// How far (m) a district's cleared ground reaches past its outermost buildings, within the
/// district: across the streets and avenues between them and the district's edge, so the
/// paint's roofscape of the land use's built share never shows between districts or beside
/// the open ground (the brown wedges along Central Park, Tony 2026-12-09).
pub const CLEARED_REACH_M: f64 = 60.0;

/// The paint's street code for a skyline district's ground
/// ([`super::fabric::Surface::code`]): asphalt streets and avenues, the avenues about 30 m
/// across.
pub fn street_code() -> u32 {
    use super::fabric::Surface;
    Surface::code(Surface::Macadam, Surface::Macadam, AVENUE_PAINT_M)
}

/// The main streets' width (m) the paint draws along a skyline district's edges.
const AVENUE_PAINT_M: f64 = 30.0;

/// District `d`'s cleared ground in its site's own tangent frame (as [`layout`]): its
/// buildings' extent in the plan's frame grown by [`CLEARED_REACH_M`] but kept to the district,
/// so neighbouring districts and the open ground meet edge to edge, turned with the grid (an
/// extent squared to north would leave a wedge at every district's edge along the park).
/// `None` for a district without buildings.
pub fn clearing(d: District, centre: RenderDir) -> Option<OrientedRect> {
    let District::Grid { plan, ij } = d else {
        return None;
    };
    let s = shipped().get(usize::from(plan))?;
    let [[ua, ub], [va, vb]] = s.cleared(ij)?;
    let (uc, vc) = ((ua + ub) / 2.0, (va + vb) / 2.0);
    let local = RegionFrame { center: centre }.basis();
    let c = local.dir_to_local(s.dir(uc, vc))?;
    let e = local.dir_to_local(s.dir(uc + 10.0, vc))?;
    Some(OrientedRect {
        centre: [c.0, c.1],
        half: [(ub - ua) / 2.0, (vb - va) / 2.0],
        yaw: (-(e.1 - c.1)).atan2(e.0 - c.0),
    })
}

/// The paint's code for a plan's green streets and squares ([`Green`]): pale paving and
/// planting beds over the district's asphalt wherever they reach.
pub fn green_code() -> u32 {
    use super::fabric::{STREET_OVER, Surface};
    Surface::code(Surface::Greenway, Surface::Greenway, 255.0) | STREET_OVER
}

/// District `d`'s pieces of its plan's green streets and squares in its site's own tangent
/// frame (as [`clearing`]): each cut to the district, so a street across the city is laid only
/// by the districts it crosses, each rect turned along its own length.
pub fn green_ground(d: District, centre: RenderDir) -> Vec<OrientedRect> {
    let District::Grid { plan, ij } = d else {
        return Vec::new();
    };
    let Some(s) = shipped().get(usize::from(plan)) else {
        return Vec::new();
    };
    let [[da, db], [dc, dd]] = s.district_bounds(ij);
    let local = RegionFrame { center: centre }.basis();
    s.green
        .iter()
        .filter_map(|g| {
            let [[ua, ub], [va, vb]] = g.rect;
            let (ua, ub, va, vb) = (ua.max(da), ub.min(db), va.max(dc), vb.min(dd));
            if ub - ua < 1.0 || vb - va < 1.0 {
                return None;
            }
            let (uc, vc) = ((ua + ub) / 2.0, (va + vb) / 2.0);
            let c = local.dir_to_local(s.dir(uc, vc))?;
            // Along its length: the cross streets meet the avenues a hair off square.
            let along_u = ub - ua >= vb - va;
            let e = local.dir_to_local(if along_u {
                s.dir(uc + 10.0, vc)
            } else {
                s.dir(uc, vc + 10.0)
            })?;
            let half = if along_u {
                [(ub - ua) / 2.0, (vb - va) / 2.0]
            } else {
                [(vb - va) / 2.0, (ub - ua) / 2.0]
            };
            Some(OrientedRect {
                centre: [c.0, c.1],
                half,
                yaw: (-(e.1 - c.1)).atan2(e.0 - c.0),
            })
        })
        .collect()
}

/// District `d`'s layout in its site's own tangent frame (metres east and south of `centre`).
pub fn layout(d: District, centre: RenderDir) -> Layout {
    let (plan, ij) = match d {
        District::Grid { plan, ij } => (plan, ij),
        District::Survey { plan, ij, year } => return survey::layout(plan, ij, year, centre),
    };
    let Some(s) = shipped().get(usize::from(plan)) else {
        return Layout::default();
    };
    let local = RegionFrame { center: centre }.basis();
    let to_local = |u: f64, v: f64| local.dir_to_local(s.dir(u, v));
    let rendered = s.perimeter.as_ref().is_some_and(|p| p.rendered);
    let mut out = Layout::default();
    for b in s.district_buildings(ij).iter() {
        let [u, v] = b.centre;
        let Some(c) = to_local(u, v) else { continue };
        let (axis, half, offset) = if s.mapped.is_some() {
            let (sin, cos) = b.yaw.sin_cos();
            ([cos, sin], mapped::orthogonal_half(s, *b), 0.)
        } else {
            ([1., 0.], b.half, b.yaw)
        };
        let Some(e) = to_local(u + 10. * axis[0], v + 10. * axis[1]) else {
            continue;
        };
        if let Some(whole) = b.whole {
            let [u, v] = whole.at_m();
            out.wholes.push(to_local(u, v).unwrap_or(c).into());
        }
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: [c.0, c.1],
                half,
                yaw: (c.1 - e.1).atan2(e.0 - c.0) + offset,
            },
            height_m: b.height_m,
            form: if b.yard {
                FORM_SHELTER
            } else if b.tower {
                FORM_STEPPED
            } else if s.mapped.is_some() {
                FORM_HOUSE
            } else {
                FORM_COURTYARD_HOUSE
            },
            material: if b.yard {
                MATERIAL_REED
            } else if b.whole.map_or(b.height_m, |w| w.height_m) > BRICK_M || b.tower {
                // A tower's lower wings are faced as it is.
                if s.masonry {
                    let [u, v] = b.whole.map_or(b.centre, |w| w.at_m());
                    masonry(Facing::Mixed, [u.round() as i32, v.round() as i32])
                } else {
                    MATERIAL_MONUMENT
                }
            } else if rendered {
                MATERIAL_MUD_BRICK
            } else {
                MATERIAL_BAKED_BRICK
            },
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::geo_to_latlon;

    fn manhattan() -> &'static Skyline {
        shipped()
            .iter()
            .find(|s| s.id == "manhattan")
            .expect("Manhattan")
    }

    #[test]
    fn skyline_claims_reach_past_the_grid_and_include_outlying_open_ground() {
        for template in [manhattan(), eixample()] {
            let mut plan = template.clone();
            plan.mapped = None;
            plan.grid_origin_m = [0.0, 0.0];
            plan.cell_m = 120.0;
            plan.columns = 1;
            plan.rows = 1;
            plan.cells = vec![[250, 0, 0, 0]];
            plan.open = vec![[[1000.0, 1100.0], [0.0, 120.0]]];

            // Non-perimeter plans search two whole cells (240 m) for a 200 m claim.
            assert!(plan.claims(-230.0, 60.0));
            assert!(plan.claims_cell(-100.0, 60.0, 100.0));
            assert!(plan.claims_cell(1050.0, 60.0, 100.0));
            assert!(!plan.claims_cell(5000.0, 60.0, 100.0));
        }
    }

    fn at(lat: f64, lon: f64) -> RenderDir {
        geo_to_render(latlon_to_geo(lat, lon))
    }

    /// Every building of the plan, with its district.
    fn all() -> Vec<([i32; 2], PlanBuilding)> {
        let s = manhattan();
        s.districts()
            .iter()
            .flat_map(|&ij| {
                s.district_buildings(ij)
                    .into_owned()
                    .into_iter()
                    .map(move |pb| (ij, pb))
            })
            .collect()
    }

    /// The tallest building within `r` metres of a place.
    fn tallest_near(lat: f64, lon: f64, r: f64) -> f32 {
        let s = manhattan();
        let [u, v] = s.uv(at(lat, lon)).unwrap();
        all()
            .iter()
            .filter(|(_, b)| (b.centre[0] - u).hypot(b.centre[1] - v) < r)
            .map(|(_, b)| b.height_m)
            .fold(0.0, f32::max)
    }

    /// The height half the built ground within `r` metres of a place reaches: a building counts
    /// by its area, however many pieces it is cut into.
    fn median_near(lat: f64, lon: f64, r: f64) -> f32 {
        let s = manhattan();
        let [u, v] = s.uv(at(lat, lon)).unwrap();
        let mut h: Vec<(f32, f64)> = all()
            .iter()
            .filter(|(_, b)| (b.centre[0] - u).hypot(b.centre[1] - v) < r)
            .map(|(_, b)| (b.height_m, b.half[0] * b.half[1]))
            .collect();
        assert!(h.len() > 10, "{lat} {lon}: {} buildings", h.len());
        h.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut left = h.iter().map(|(_, area)| area).sum::<f64>() / 2.;
        h.iter()
            .find(|(_, area)| {
                left -= area;
                left <= 0.
            })
            .unwrap()
            .0
    }

    #[test]
    fn the_frame_round_trips_and_runs_along_the_avenues() {
        let s = manhattan();
        let [u, v] = s.uv(s.dir(-300.0, 2500.0)).unwrap();
        assert!(
            (u + 300.0).abs() < 1e-6 && (v - 2500.0).abs() < 1e-6,
            "{u} {v}"
        );
        // Fifth Avenue at 59th Street is the origin; 1 km up the avenue lies north-north-east.
        let (lat0, lon0) = geo_to_latlon(crate::geo::render_to_geo(s.dir(0.0, 0.0)));
        let (lat1, lon1) = geo_to_latlon(crate::geo::render_to_geo(s.dir(0.0, 1000.0)));
        let bearing = ((lon1 - lon0) * lat0.to_radians().cos())
            .atan2(lat1 - lat0)
            .to_degrees();
        assert!((bearing - 29.0).abs() < 0.1, "{bearing}");
        assert!((lat0 - 40.76445).abs() < 1e-9 && (lon0 + 73.97302).abs() < 1e-9);
    }

    #[test]
    fn the_manhattan_footprints_cover_the_island_in_local_districts() {
        let b = all();
        let towers = b.iter().filter(|(_, b)| b.tower).count();
        // Each district can stream independently; the full city exceeds the native block pool.
        assert!(b.len() > 46_000);
        assert!(
            manhattan()
                .districts()
                .iter()
                .all(|&d| manhattan().district_buildings(d).len() < 4_000)
        );
        assert!(
            towers > 1_000 && towers < b.len() / 2,
            "{towers} of {}",
            b.len()
        );
        for (_, b) in &b {
            assert!(b.height_m > 0. && b.height_m <= 510.0, "{b:?}");
            assert!(b.half[0] > 0.0 && b.half[1] > 0.0, "{b:?}");
        }
    }

    #[test]
    fn towers_stand_downtown_and_in_midtown_and_lower_blocks_between() {
        // Midtown (Times Square to Grand Central) and the Financial District stand tall...
        let midtown = tallest_near(40.7549, -73.9840, 700.0);
        let downtown = tallest_near(40.7075, -74.0110, 500.0);
        assert!(midtown > 250.0, "{midtown}");
        assert!(downtown > 200.0, "{downtown}");
        let midtown_median = median_near(40.7549, -73.9840, 700.0);
        // ...Greenwich Village between them, Harlem and Inwood lower.
        for (name, lat, lon) in [
            ("Greenwich Village", 40.7336, -74.0027),
            ("Harlem", 40.8116, -73.9465),
            ("Inwood", 40.8677, -73.9212),
        ] {
            let m = median_near(lat, lon, 500.0);
            assert!(
                m < 0.55 * midtown_median && m < 40.0,
                "{name}: {m} against {midtown_median}"
            );
        }
    }

    #[test]
    fn a_plan_knows_how_much_of_the_ground_round_a_lot_is_built_over() {
        let basis = RegionFrame {
            center: at(40.7615, -73.9775),
        }
        .basis();
        let tile = TileRect {
            min_m: [-1_000.0; 2],
            size_m: 2_000.0,
        };
        let sites = sites_in(&Kits::single(), &basis, tile, YearsBp::of_year(1950));
        let site = sites.first().expect("a district of Midtown");
        let local = RegionFrame {
            center: site.centre,
        }
        .basis();
        let cover = |lat, lon| {
            let (x, z) = local.dir_to_local(at(lat, lon)).unwrap();
            let lot = OrientedRect {
                centre: [x, z],
                half: [30.0; 2],
                yaw: 0.0,
            };
            cover_round(site, &lot, 40.0)
        };
        let midtown = cover(40.7600, -73.9760);
        assert!((0.3..0.8).contains(&midtown), "{midtown} of Midtown");
        assert!(cover(40.7813, -73.9665) < 0.05, "the Great Lawn");
    }

    #[test]
    fn central_park_stays_open() {
        let s = manhattan();
        let [[u0, u1], [v0, v1]] = s.open[0];
        assert!(u1 - u0 > 800.0 && v1 - v0 > 4_000.0);
        for (_, b) in all() {
            for [u, v] in b.corners() {
                assert!(!s.in_open(u, v, 0.), "{b:?} stands in the park");
            }
        }
        // The Great Lawn is open; the buildings across Fifth Avenue are not.
        let lawn = s.uv(at(40.7813, -73.9665)).unwrap();
        assert!(s.in_open(lawn[0], lawn[1], 0.0));
        let fifth = s.uv(at(40.7750, -73.9620)).unwrap();
        assert!(!s.in_open(fifth[0], fifth[1], 0.0), "{fifth:?}");
    }

    /// Central Park's ground is open from 1858, in the region's frame along the avenues.
    #[test]
    fn central_parks_open_ground_runs_along_the_avenues_from_1858() {
        let basis = RegionFrame {
            center: at(40.7826, -73.9656),
        }
        .basis();
        let park = open_ground(&basis, YearsBp::of_year(1900));
        assert_eq!(park.len(), 1);
        let p = park[0];
        assert!(p.centre[0].hypot(p.centre[1]) < 300.0, "{:?}", p.centre);
        assert!((p.half[0] - 415.0).abs() < 1.0 && (p.half[1] - 2050.0).abs() < 1.0);
        // The long side runs 29° east of north: the u axis 29° south of east.
        assert!(
            (p.yaw.to_degrees().abs() - 29.0).abs() < 1.0,
            "{}",
            p.yaw.to_degrees()
        );
        // The Great Lawn inside, the Met's block across Fifth Avenue outside.
        let lawn = basis.dir_to_local(at(40.7812, -73.9665)).unwrap();
        let fifth = basis.dir_to_local(at(40.7794, -73.9610)).unwrap();
        let inside = |q: (f64, f64)| {
            let l = p.to_local(q.0, q.1);
            l[0].abs() < p.half[0] && l[1].abs() < p.half[1]
        };
        assert!(inside(lawn) && !inside(fifth));
        assert!(open_ground(&basis, YearsBp::of_year(1850)).is_empty());
    }

    #[test]
    fn the_built_districts_clear_their_ground_up_to_central_park() {
        // Along Fifth Avenue and Central Park West, from 60th to 109th Street, every point
        // between the park and the first buildings is a district's cleared ground or the park:
        // no wedge of the land use's roofscape shows between them.
        let s = manhattan();
        let cleared: Vec<_> = s
            .districts()
            .iter()
            .filter_map(|&ij| s.cleared(ij))
            .collect();
        let [[pu0, pu1], [pv0, pv1]] = [[-845.0, -15.0], [10.0, 4110.0]];
        let inside = |u: f64, v: f64| {
            (pu0..=pu1).contains(&u) && (pv0..=pv1).contains(&v)
                || cleared
                    .iter()
                    .any(|[a, b]| (a[0]..=a[1]).contains(&u) && (b[0]..=b[1]).contains(&v))
        };
        let mut v = pv0 + 90.0;
        while v < pv1 - 90.0 {
            for u in [
                pu1 + 1.0,
                pu1 + 20.0,
                pu1 + 40.0,
                pu0 - 1.0,
                pu0 - 20.0,
                pu0 - 40.0,
            ] {
                assert!(inside(u, v), "({u}, {v}) uncleared beside the park");
            }
            v += 10.0;
        }
    }

    #[test]
    fn districts_never_share_a_block_and_stay_near_their_centres() {
        let s = manhattan();
        let mut seen = std::collections::HashSet::new();
        for &ij in s.districts() {
            let [[u0, u1], [v0, v1]] = s.district_bounds(ij);
            let c = [(u0 + u1) / 2.0, (v0 + v1) / 2.0];
            for b in s.blocks(ij) {
                assert!(seen.insert(b.seed), "block {b:?} in two districts");
                for p in [[b.u[0], b.v[0]], [b.u[1], b.v[1]]] {
                    assert!((p[0] - c[0]).hypot(p[1] - c[1]) < 1_000.0, "{ij:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn a_districts_layout_is_its_blocks_in_its_own_frame() {
        let s = manhattan();
        let &ij = s
            .districts()
            .iter()
            .max_by_key(|&&ij| s.blocks(ij).len())
            .unwrap();
        let centre = s.district_centre(ij);
        let l = layout(District::Grid { plan: 0, ij }, centre);
        let measured = s.district_buildings(ij);
        assert_eq!(l.buildings.len(), measured.len());
        let local = RegionFrame { center: centre }.basis();
        for (drawn, b) in l.buildings.iter().zip(measured.iter()) {
            let [u, v] = b.centre;
            let (x, z) = local.dir_to_local(s.dir(u, v)).unwrap();
            let (sin, cos) = b.yaw.sin_cos();
            let (ex, ez) = local
                .dir_to_local(s.dir(u + 10. * cos, v + 10. * sin))
                .unwrap();
            assert!((drawn.footprint.yaw - (z - ez).atan2(ex - x)).abs() < 1e-6);
            assert_eq!(drawn.footprint.centre, [x, z]);
            assert_eq!(drawn.height_m, b.height_m);
            assert_eq!(drawn.form, if b.tower { FORM_STEPPED } else { FORM_HOUSE });
        }
    }

    #[test]
    fn lattice_sites_keep_off_manhattan_only_while_it_stands() {
        let now = YearsBp(0.0);
        assert!(claims(at(40.7549, -73.9840), now), "Times Square");
        assert!(claims(at(40.7813, -73.9665), now), "the Great Lawn");
        assert!(!claims(at(40.6782, -73.9442), now), "Brooklyn");
        assert!(!claims(at(40.7178, -74.0431), now), "Jersey City");
        // Its earlier eras' towers keep the lattice off too; before 1900 none stands.
        assert!(claims(at(40.7549, -73.9840), YearsBp::of_year(1991)));
        assert!(claims(at(40.7124, -74.0083), YearsBp::of_year(1929)));
        assert!(!claims(at(40.7549, -73.9840), YearsBp::of_year(1857)));
    }

    #[test]
    fn sites_come_only_from_the_districts_in_the_tile() {
        let kits = crate::settlement::Kits::single();
        let centre = at(40.7549, -73.9840);
        let basis = RegionFrame { center: centre }.basis();
        let tile = TileRect {
            min_m: [-2_000.0, -2_000.0],
            size_m: 4_000.0,
        };
        let sites = sites_in(&kits, &basis, tile, YearsBp(0.0));
        assert!((8..=40).contains(&sites.len()), "{}", sites.len());
        for site in &sites {
            let (x, z) = basis.dir_to_local(site.centre).unwrap();
            assert!(tile.contains(x, z));
            assert!(matches!(site.origin, SiteOrigin::Skyline(_)));
            assert_eq!(site.style, Style::Metro);
        }
        // In 1991 the districts are that era's; in 1776 there are none.
        let then = sites_in(&kits, &basis, tile, YearsBp::of_year(1991));
        assert!(!then.is_empty());
        for site in &then {
            let SiteOrigin::Skyline(District::Grid { plan, .. }) = site.origin else {
                panic!("a lattice site");
            };
            assert_eq!(shipped()[usize::from(plan)].id, "manhattan-1991");
        }
        assert!(sites_in(&kits, &basis, tile, YearsBp::of_year(1776)).is_empty());
    }

    #[test]
    fn manhattans_towers_stand_by_the_year_they_were_built() {
        // One Manhattan at each stop from 1900 on, none before.
        for (year, id) in [
            (1857, None),
            (1900, Some("manhattan-1900")),
            (1929, Some("manhattan-1929")),
            (1950, Some("manhattan-1950")),
            (1991, Some("manhattan-1991")),
            (2026, Some("manhattan")),
            (1776, None),
        ] {
            let standing: Vec<&str> = shipped()
                .iter()
                .filter(|s| s.name == "Manhattan" && s.standing(YearsBp::of_year(year)))
                .map(|s| s.id.as_str())
                .collect();
            assert_eq!(standing, id.into_iter().collect::<Vec<_>>(), "{year}");
        }
        let (then, between, now) = (plan("manhattan-1929"), plan("manhattan-1991"), manhattan());
        // The Park Row Building (119 m) is the city's tallest in 1900, and Midtown's houses and
        // lofts stay under 80 m (render 2026-12-23: the towers of 1929 stood there).
        let first = plan("manhattan-1900");
        assert!(tallest_in(first, 40.7112, -74.0078, 3_000.0) <= 119.0);
        assert!(tallest_in(first, 40.7112, -74.0078, 200.0) > 60.0);
        assert!(tallest_in(first, 40.7549, -73.9840, 1_500.0) <= 80.0);
        // The Woolworth Building (1913, 241 m) stands in 1929; Midtown has no tower over
        // 245 m before the Chrysler and Empire State Buildings (1930, 1931).
        assert!(tallest_in(then, 40.7124, -74.0083, 200.0) > 150.0);
        assert!(tallest_in(then, 40.7484, -73.9857, 2_000.0) <= 245.0);
        // The Empire State Building stands in 1950, Midtown's only tower over 320 m (the
        // Chrysler Building's roof is lower); the World Trade Center not yet.
        let mid = plan("manhattan-1950");
        assert!(tallest_in(mid, 40.7484, -73.9857, 200.0) > 300.0);
        assert!(tallest_in(mid, 40.7484, -73.9857, 2_000.0) <= 381.0);
        assert!(tallest_in(mid, 40.7118, -74.0131, 200.0) < 300.0);
        // The Empire State Building by 1991; Billionaires' Row only today.
        assert!(tallest_in(between, 40.7484, -73.9857, 200.0) > 300.0);
        assert!(tallest_in(between, 40.7658, -73.9790, 300.0) < 300.0);
        assert!(tallest_in(now, 40.7658, -73.9790, 300.0) > 300.0);
        // The same streets and lots in every era: an era only changes heights.
        assert_eq!(
            then.blocks(then.districts()[0]),
            now.blocks(then.districts()[0])
        );
    }

    /// Manhattan's towers of 1929 and 1950 were pale stone and brick, most of them stone; glass
    /// curtain walls came after (Tony, 2026-12-17).
    #[test]
    fn towers_before_curtain_walls_are_masonry() {
        let towers = |id: &str| {
            let p = shipped().iter().position(|s| s.id == id).unwrap();
            let s = &shipped()[p];
            s.districts()
                .iter()
                .take(40)
                .flat_map(|&ij| {
                    layout(District::Grid { plan: p as u16, ij }, s.district_centre(ij)).buildings
                })
                .filter(|b| b.form == FORM_STEPPED)
                .map(|b| b.material)
                .collect::<Vec<_>>()
        };
        for id in ["manhattan-1929", "manhattan-1950"] {
            let t = towers(id);
            assert!(t.len() >= 20, "{id}: {}", t.len());
            assert!(
                t.iter()
                    .all(|&m| m == MATERIAL_STONE || m == MATERIAL_BAKED_BRICK),
                "{id}"
            );
            let stone = t.iter().filter(|&&m| m == MATERIAL_STONE).count() as f64 / t.len() as f64;
            assert!(
                (STONE_SHARE - 0.2..=STONE_SHARE + 0.2).contains(&stone),
                "{id}: {stone}"
            );
        }
        let t = towers("manhattan-1991");
        assert!(!t.is_empty() && t.iter().all(|&m| m == MATERIAL_MONUMENT));
    }

    /// A recorded facing wins; an unrecorded tower's is stable by its key and the mix comes near
    /// [`STONE_SHARE`].
    #[test]
    fn masonry_follows_the_record_or_the_share() {
        assert_eq!(masonry(Facing::Brick, [0, 0]), MATERIAL_BAKED_BRICK);
        assert_eq!(masonry(Facing::Stone, [0, 0]), MATERIAL_STONE);
        assert_eq!(Facing::from(1), Facing::Brick);
        assert_eq!(Facing::from(2), Facing::Stone);
        assert_eq!(Facing::from(0), Facing::Mixed);
        let keys: Vec<[i32; 2]> = (0..2000).map(|k| [k * 37 % 911, k * 53 % 977]).collect();
        let stone = keys
            .iter()
            .filter(|&&k| masonry(Facing::Mixed, k) == MATERIAL_STONE)
            .count();
        assert!((0.55..0.65).contains(&(stone as f64 / 2000.)), "{stone}");
        assert!(
            keys.iter()
                .all(|&k| masonry(Facing::Mixed, k) == masonry(Facing::Mixed, k))
        );
    }

    fn plan(id: &str) -> &'static Skyline {
        shipped().iter().find(|s| s.id == id).expect("the plan")
    }

    #[test]
    fn the_four_modern_plans_exchange_statistical_lots_for_mapped_buildings_in_2026() {
        for id in [
            "manhattan",
            "san-francisco",
            "san-francisco-soma",
            "barcelona-eixample",
        ] {
            let current = plan(id);
            let before = plan(&format!("{id}-before-survey"));
            let mapped = |which: &Skyline| {
                let index = shipped().iter().position(|s| s.id == which.id).unwrap();
                has_mapped_footprints(District::Grid {
                    plan: index as u16,
                    ij: which.districts[0],
                })
            };
            assert!(
                before.standing(YearsBp::of_year(2025))
                    && !current.standing(YearsBp::of_year(2025))
            );
            assert!(
                current.standing(YearsBp::of_year(2026))
                    && !before.standing(YearsBp::of_year(2026))
            );
            assert!(mapped(current) && !mapped(before));
        }
        // The pinned source rows are individual tower footprints, including their own heights.
        for (id, lat, lon, h) in [
            ("san-francisco", 37.7952, -122.4028, 260.),
            ("san-francisco", 37.7920, -122.4036, 226.),
            ("san-francisco-soma", 37.7897, -122.3969, 326.),
        ] {
            assert_eq!(tallest_in(plan(id), lat, lon, 25.), h);
        }
    }

    /// The building at the north-west corner of Broadway and West 96th Street is an L: a
    /// 35-floor tower along 96th Street and a 14-storey wing along Broadway. It was drawn as
    /// separate towers, all 88 m tall (bug shot, 2026-12-27).
    #[test]
    fn a_towers_low_wing_stands_at_its_own_height_and_is_faced_as_the_tower() {
        let s = plan("manhattan");
        let index = shipped().iter().position(|p| p.id == s.id).unwrap();
        let (&ij, pieces) = s
            .districts()
            .iter()
            .find_map(|ij| {
                let mut b = s.district_buildings(*ij).into_owned();
                b.retain(|b| b.whole.is_some_and(|w| w.at_dm == [-15_956, 30_162]));
                (!b.is_empty()).then_some((ij, b))
            })
            .expect("the corner building");
        let mut heights: Vec<_> = pieces.iter().map(|b| b.height_m).collect();
        heights.sort_by(f32::total_cmp);
        assert_eq!(heights, [8.8, 38.1, 38.2, 87.7]);
        let d = District::Grid {
            plan: index as u16,
            ij,
        };
        let laid = layout(d, at(40.7951, -73.9722));
        assert_eq!(laid.wholes.len(), laid.buildings.len());
        let tower = laid
            .buildings
            .iter()
            .find(|b| b.height_m == 87.7)
            .expect("the tower");
        let of_tower = laid.buildings.iter().zip(&laid.wholes);
        let of_tower: Vec<_> = of_tower
            .filter(|(_, w)| **w == tower.footprint.centre)
            .collect();
        assert_eq!(of_tower.len(), 4);
        assert!(of_tower.iter().all(|(b, _)| b.material == tower.material));
    }

    /// Every building of a plan.
    fn buildings(s: &Skyline) -> Vec<PlanBuilding> {
        s.districts()
            .iter()
            .flat_map(|&ij| s.district_buildings(ij).into_owned())
            .collect()
    }

    /// The tallest of a plan's buildings within `r` metres of a place.
    fn tallest_in(s: &Skyline, lat: f64, lon: f64, r: f64) -> f32 {
        let [u, v] = s.uv(at(lat, lon)).unwrap();
        buildings(s)
            .iter()
            .filter(|b| (b.centre[0] - u).hypot(b.centre[1] - v) < r)
            .map(|b| b.height_m)
            .fold(0.0, f32::max)
    }

    #[test]
    fn san_franciscos_towers_stand_downtown_on_both_sides_of_market_street() {
        let north = plan("san-francisco");
        let soma = plan("san-francisco-soma");
        // The Transamerica Pyramid and 555 California north of Market; Salesforce Tower and
        // the towers round the Transbay Transit Center south of it.
        assert!(tallest_in(north, 37.7952, -122.4028, 250.0) > 150.0);
        assert!(tallest_in(north, 37.7920, -122.4036, 250.0) > 150.0);
        assert!(tallest_in(soma, 37.7897, -122.3969, 250.0) > 200.0);
        // The Tenderloin and Chinatown stay low.
        for (lat, lon) in [(37.7840, -122.4145), (37.7945, -122.4070)] {
            let [u, v] = north.uv(at(lat, lon)).unwrap();
            let mut h: Vec<f32> = buildings(north)
                .iter()
                .filter(|b| (b.centre[0] - u).hypot(b.centre[1] - v) < 250.0)
                .map(|b| b.height_m)
                .collect();
            assert!(h.len() > 10, "{lat} {lon}: {}", h.len());
            h.sort_by(f32::total_cmp);
            assert!(h[h.len() / 2] < TOWER_M, "{lat} {lon}: {}", h[h.len() / 2]);
        }
        for s in [north, soma] {
            let b = buildings(s);
            let towers = b.iter().filter(|b| b.tower).count();
            assert!(b.len() >= 2_200, "{}: {}", s.id, b.len());
            assert!(
                towers > 20 && towers < b.len() / 2,
                "{}: {towers} of {}",
                s.id,
                b.len()
            );
        }
    }

    #[test]
    fn san_franciscos_two_grids_keep_to_their_own_sides_of_market_street() {
        let north = plan("san-francisco");
        let soma = plan("san-francisco-soma");
        for (own, other) in [(north, soma), (soma, north)] {
            for b in buildings(own) {
                for [u, v] in b.corners() {
                    assert!(own.in_clip(u, v), "{} {b:?}", own.id);
                    let [ou, ov] = other.uv(own.dir(u, v)).unwrap();
                    assert!(!other.in_clip(ou, ov), "{} {b:?} in {}", own.id, other.id);
                }
            }
        }
        // Market Street itself, mid-way down, is in neither.
        let [u, v] = north.uv(at(37.7894, -122.4013)).unwrap();
        assert!(!north.in_clip(u, v));
        let [u, v] = soma.uv(at(37.7894, -122.4013)).unwrap();
        assert!(!soma.in_clip(u, v));
    }

    #[test]
    fn union_square_stays_open() {
        let s = plan("san-francisco");
        let [u, v] = s.uv(at(37.78795, -122.40750)).unwrap();
        assert!(s.in_open(u, v, 0.0), "{u} {v}");
        assert!(
            buildings(s)
                .iter()
                .all(|b| (b.centre[0] - u).hypot(b.centre[1] - v) > 40.0)
        );
    }

    fn eixample() -> &'static Skyline {
        plan("barcelona-eixample")
    }

    /// Every building of a plan with its block.
    fn with_blocks(s: &Skyline) -> Vec<(Block, PlanBuilding)> {
        s.districts()
            .iter()
            .flat_map(|&ij| s.blocks(ij))
            .flat_map(|b| s.block_buildings(&b).into_iter().map(move |pb| (b, pb)))
            .collect()
    }

    /// How many of a plan's buildings stand within `r` metres of a place.
    fn count_in(s: &Skyline, lat: f64, lon: f64, r: f64) -> usize {
        let [u, v] = s.uv(at(lat, lon)).unwrap();
        buildings(s)
            .iter()
            .filter(|b| (b.centre[0] - u).hypot(b.centre[1] - v) < r)
            .count()
    }

    #[test]
    fn the_eixample_grid_lies_on_barcelonas_streets() {
        let s = eixample();
        // Crossings of OpenStreetMap's centre lines: Balmes and Mallorca in the Eixample's
        // west, Passeig de Sant Joan and Provença 1.2 km east, Sardenya and Mallorca by the
        // Sagrada Família 0.5 km further.
        for (name, lat, lon, u, v) in [
            ("Balmes x Mallorca", 41.3916003, 2.1595883, -305.5, -319.5),
            (
                "Passeig de Sant Joan x Provença",
                41.4000911,
                2.1686663,
                -438.0,
                880.0,
            ),
            ("Sardenya x Mallorca", 41.4026495, 2.174301, -305.5, 1415.0),
        ] {
            let [pu, pv] = s.uv(at(lat, lon)).unwrap();
            assert!(
                (pu - u).abs() < 8.0 && (pv - v).abs() < 8.0,
                "{name}: ({pu:.1}, {pv:.1}) against ({u}, {v})"
            );
        }
        // The frame round-trips, skew and all.
        let [u, v] = s.uv(s.dir(1234.0, -567.0)).unwrap();
        assert!(
            (u - 1234.0).abs() < 1e-6 && (v + 567.0).abs() < 1e-6,
            "{u} {v}"
        );
        // The Sagrada Família's block: Mallorca, Provença, Sardenya and Marina.
        let [u, v] = s.uv(at(41.403589, 2.174349)).unwrap();
        assert!(
            u > -438.0 && u < -305.5 && v > 1415.0 && v < 1557.0,
            "{u} {v}"
        );
    }

    #[test]
    fn modern_eixample_uses_mapped_facades_and_heights() {
        let s = eixample();
        let rows = buildings(s);
        assert!(rows.len() > 16_000);
        assert!(
            s.districts()
                .iter()
                .all(|&d| s.district_buildings(d).len() < 4_000)
        );
        assert!(
            rows.iter()
                .all(|b| b.height_m > 0. && b.half[0] > 0. && b.half[1] > 0. && !b.yard)
        );
        let mut heights: Vec<_> = rows.iter().map(|b| b.height_m).collect();
        heights.sort_by(f32::total_cmp);
        assert!((16.0..=28.0).contains(&heights[heights.len() / 2]));
    }

    #[test]
    fn historical_eixample_blocks_keep_their_chamfers_and_courtyards() {
        let s = plan("barcelona-eixample-before-survey");
        let p = s.perimeter.as_ref().unwrap();
        let mut turned = 0;
        for (block, b) in with_blocks(s) {
            for [cu, cv] in b.corners() {
                for (bu, bv) in [
                    (block.u[0], block.v[0]),
                    (block.u[1], block.v[0]),
                    (block.u[0], block.v[1]),
                    (block.u[1], block.v[1]),
                ] {
                    // Outside the corner the chamfer cuts away.
                    assert!(
                        (cu - bu).abs() + (cv - bv).abs() >= p.chamfer_m - 0.1,
                        "{b:?} in the chamfer of {block:?}"
                    );
                }
            }
            let a = b.yaw.rem_euclid(std::f64::consts::FRAC_PI_2);
            if (a - std::f64::consts::FRAC_PI_4).abs() < 1e-6 {
                turned += 1;
            }
            let on_grid = b.yaw.rem_euclid(std::f64::consts::FRAC_PI_4) < 1e-6
                || b.yaw.rem_euclid(std::f64::consts::FRAC_PI_4)
                    > std::f64::consts::FRAC_PI_4 - 1e-6;
            if b.yard {
                assert!(b.height_m <= 7.0);
            } else if on_grid {
                // The ring stands along the streets, the courtyard open behind it.
                let to_street = [
                    b.centre[0] - block.u[0],
                    block.u[1] - b.centre[0],
                    b.centre[1] - block.v[0],
                    block.v[1] - b.centre[1],
                ]
                .into_iter()
                .fold(f64::MAX, f64::min);
                assert!(
                    to_street <= p.depth_m,
                    "{b:?} in the courtyard of {block:?}"
                );
            }
        }
        // Thousands of chamfer houses, turned to face the crossings.
        assert!(turned > 2_000, "{turned}");
    }

    #[test]
    fn the_old_roads_cut_through_the_historical_eixample_blocks() {
        let s = plan("barcelona-eixample-before-survey");
        let all = buildings(s);
        for cut in &s.cuts {
            let mut fronting = 0;
            for leg in cut.line.windows(2) {
                let [a, b] = [leg[0], leg[1]];
                let d = [b[0] - a[0], b[1] - a[1]];
                let len = d[0].hypot(d[1]);
                let dir = [d[0] / len, d[1] / len];
                for pb in &all {
                    for [cu, cv] in pb.corners() {
                        let q = [cu - a[0], cv - a[1]];
                        let t = q[0] * dir[0] + q[1] * dir[1];
                        if t < 0.0 || t > len {
                            continue;
                        }
                        let off = (q[0] * dir[1] - q[1] * dir[0]).abs();
                        assert!(off >= cut.half_m - 0.1, "{pb:?} stands on {}", cut.name);
                    }
                    // Houses along the road face it.
                    let along = (pb.yaw - dir[1].atan2(dir[0])).rem_euclid(std::f64::consts::PI);
                    let q = [pb.centre[0] - a[0], pb.centre[1] - a[1]];
                    let off = (q[0] * dir[1] - q[1] * dir[0]).abs();
                    let t = q[0] * dir[0] + q[1] * dir[1];
                    let parallel = along < 1e-6 || along > std::f64::consts::PI - 1e-6;
                    if parallel && off < cut.half_m + 30.0 && (0.0..=len).contains(&t) {
                        fronting += 1;
                    }
                }
            }
            assert!(fronting > 20, "{}: {fronting} houses face it", cut.name);
        }
    }

    #[test]
    fn gracia_and_the_old_town_keep_their_own_streets() {
        let s = eixample();
        // Plaça del Sol in Gràcia, Plaça Reial in the Barri Gòtic, Plaça d'Espanya's west side
        // in Sants: none of the grid's blocks.
        for (name, lat, lon) in [
            ("Plaça del Sol", 41.40128, 2.15739),
            ("Plaça Reial", 41.38013, 2.17537),
            ("Hostafrancs", 41.37474, 2.14308),
        ] {
            assert_eq!(count_in(s, lat, lon, 150.0), 0, "{name}");
        }
        // The grid's own crossings are built round.
        for (name, lat, lon) in [
            ("Passeig de Sant Joan x Provença", 41.4000479, 2.1685814),
            ("Rambla del Poblenou x Pujades", 41.4015546, 2.2006321),
        ] {
            assert!(count_in(s, lat, lon, 100.0) >= 8, "{name}");
        }
    }

    #[test]
    fn the_eixample_of_1929_stands_lower_and_only_in_todays_district() {
        let then = plan("barcelona-eixample-1929");
        assert!(then.standing(YearsBp::of_year(1929)) && !then.standing(YearsBp::of_year(1991)));
        let b = buildings(then);
        assert!(b.len() > 3_000, "{}", b.len());
        assert!(b.iter().all(|b| b.height_m <= 24.0 && !b.tower));
        // Poblenou's factories, not yet blocks of flats.
        assert_eq!(count_in(then, 41.4015546, 2.2006321, 150.0), 0);
        assert!(count_in(then, 41.4000479, 2.1685814, 100.0) >= 8);
    }

    /// The green ground a real place lies in, if any: the district pieces of the plan's green
    /// streets and squares ([`green_ground`]), each in its district's own frame.
    fn green_at(lat: f64, lon: f64) -> bool {
        let p = shipped()
            .iter()
            .position(|s| s.id == "barcelona-eixample")
            .unwrap();
        let s = &shipped()[p];
        s.districts().iter().any(|&ij| {
            let centre = s.district_centre(ij);
            let local = RegionFrame { center: centre }.basis();
            let Some((x, z)) = local.dir_to_local(at(lat, lon)) else {
                return false;
            };
            green_ground(District::Grid { plan: p as u16, ij }, centre)
                .iter()
                .any(|r| r.contains(x, z, 0.0))
        })
    }

    /// The superblocks and green axes lie on their real streets (OpenStreetMap's crossings),
    /// cut into the districts they cross, and the streets beside them stay asphalt.
    #[test]
    fn barcelonas_green_streets_lie_on_their_real_streets() {
        for (name, lat, lon) in [
            ("Consell de Cent x Girona", 41.3951552, 2.1708859),
            ("Consell de Cent x Rocafort", 41.3805236, 2.1516787),
            ("Consell de Cent x Enric Granados", 41.3881984, 2.1616669),
            ("Consell de Cent x Aribau", 41.3873389, 2.1607230),
            ("Girona x Valencia", 41.3967534, 2.1685735),
            ("Rocafort x Diputacio", 41.3796302, 2.1528609),
            (
                "Comte Borrell x Tamarit (Sant Antoni)",
                41.3784486,
                2.1611905,
            ),
            (
                "Roc Boronat x Sancho d'Avila (Poblenou)",
                41.4025491,
                2.1947953,
            ),
            (
                "Ciutat de Granada x Almogavers (Poblenou)",
                41.4002322,
                2.1956172,
            ),
        ] {
            assert!(green_at(lat, lon), "{name} is not green");
        }
        for (name, lat, lon) in [
            ("Balmes x Diputacio", 41.3881942, 2.1641217),
            (
                "Roc Boronat x Pujades, past the superblock",
                41.3998870,
                2.1983140,
            ),
            ("Balmes x Mallorca", 41.3916003, 2.1595883),
        ] {
            assert!(!green_at(lat, lon), "{name} is green");
        }
        // A square reaches out to its corners' chamfers; a street keeps to its width.
        let s = eixample();
        let sq = s
            .green
            .iter()
            .find(|g| g.name.ends_with("Consell de Cent × Girona"))
            .unwrap();
        let p = s.perimeter.as_ref().unwrap();
        assert!((sq.rect[0][1] - sq.rect[0][0] - (20.0 + 2.0 * p.chamfer_m)).abs() < 1e-9);
        let girona = s
            .green
            .iter()
            .find(|g| g.name.contains("Carrer de Girona"))
            .unwrap();
        assert!((girona.rect[1][1] - girona.rect[1][0] - 20.0).abs() < 1e-9);
    }

    /// Green ground is today's: the earlier eras keep none, and no stop the plan stands at
    /// comes before a street turned green.
    #[test]
    fn barcelonas_green_streets_are_drawn_only_once_they_were_made() {
        let s = eixample();
        assert_eq!(s.green.len(), 23);
        for id in ["barcelona-eixample-1929", "barcelona-eixample-1991"] {
            assert!(plan(id).green.is_empty(), "{id}");
        }
        for stop in crate::deep_time::StopCatalog::shipped().stops() {
            for p in shipped().iter().filter(|p| p.standing(stop.age)) {
                for g in &p.green {
                    assert!(
                        g.from.0 >= stop.age.0,
                        "{} shows {} at {:?}",
                        p.id,
                        g.name,
                        stop.age
                    );
                }
            }
        }
        // The superblocks' green is over the district's asphalt, whichever is deeper.
        use crate::settlement::city::fabric::{STREET_OVER, Surface};
        assert_eq!(green_code() & 0xf, Surface::Greenway as u32);
        assert_ne!(green_code() & STREET_OVER, 0);
        assert_eq!(street_code() & STREET_OVER, 0);
    }

    /// The city's own houses run up to the Eixample's edge: no 100 m fabric cell the plan
    /// leaves unclaimed reaches one of its buildings, yet the city keeps cells the old
    /// [`CLAIM_M`] window took (the grey band round 1929's Eixample).
    #[test]
    fn the_citys_fabric_meets_the_eixample_without_overlapping_it() {
        for id in ["barcelona-eixample-1929", "barcelona-eixample"] {
            let s = plan(id);
            let mut kept = 0;
            for (n, b) in buildings(s).iter().enumerate() {
                for [u, v] in b.corners().into_iter().filter(|_| n % 7 == 0) {
                    // Any 100 m cell holding this corner has its centre within 70.7 m of it.
                    for (du, dv) in [
                        (0.0, 0.0),
                        (70.0, 0.0),
                        (-70.0, 0.0),
                        (0.0, 70.0),
                        (0.0, -70.0),
                        (49.0, 49.0),
                        (-49.0, 49.0),
                        (49.0, -49.0),
                        (-49.0, -49.0),
                    ] {
                        assert!(
                            s.claims_cell(u + du, v + dv, 100.0),
                            "{id}: a fabric cell at {:?} reaches {:?}",
                            [u + du, v + dv],
                            [u, v]
                        );
                    }
                }
                // 170 m out across the nearest street from a ring's outer face.
                let [u, v] = b.centre;
                for (du, dv) in [(170.0, 0.0), (-170.0, 0.0), (0.0, 170.0), (0.0, -170.0)] {
                    if s.claims(u + du, v + dv) && !s.claims_cell(u + du, v + dv, 100.0) {
                        kept += 1;
                    }
                }
            }
            assert!(
                kept > 50,
                "{id}: the fabric kept only {kept} cells by the plan's edge"
            );
        }
    }

    /// A green street names one of the plan's own lines.
    #[test]
    fn a_green_street_off_the_plans_lines_is_refused() {
        let avenues = [0.0, 100.0];
        let widths = [20.0, 30.0];
        let ok = serde_json::json!([{ "name": "a", "avenue_m": 100.0, "v_m": [0.0, 50.0], "from_year": 2020 }]);
        let g = green_from_json(&ok, &avenues, &widths, &avenues, &widths, 10.0).unwrap();
        assert_eq!(g[0].rect, [[85.0, 115.0], [0.0, 50.0]]);
        let sq = serde_json::json!([{ "name": "s", "square_m": [100.0, 0.0], "from_year": 2020 }]);
        let g = green_from_json(&sq, &avenues, &widths, &avenues, &widths, 10.0).unwrap();
        assert_eq!(g[0].rect, [[75.0, 125.0], [-20.0, 20.0]]);
        for bad in [
            serde_json::json!([{ "name": "b", "avenue_m": 50.0, "v_m": [0.0, 50.0], "from_year": 2020 }]),
            serde_json::json!([{ "name": "c", "street_m": 0.0, "u_m": [50.0, 0.0], "from_year": 2020 }]),
            serde_json::json!([{ "name": "d", "street_m": 0.0, "u_m": [0.0, 50.0] }]),
            serde_json::json!([{ "name": "e", "square_m": [100.0], "from_year": 2020 }]),
        ] {
            assert!(
                green_from_json(&bad, &avenues, &widths, &avenues, &widths, 10.0).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn sliver_rect_rejects_needle_towers_and_keeps_real_buildings_and_spires() {
        assert!(is_sliver_rect([0.5, 0.4], 248.0, 0.0));
        assert!(is_sliver_rect([1.3, 1.2], 427.0, 0.0));
        assert!(is_sliver_rect([8.0, 0.6], 397.0, 0.0));
        assert!(is_sliver_rect([1.5, 1.5], 60.0, 0.0));
        // Sub-45 m Broadway median kiosks and narrow brick fins/pillars.
        assert!(is_sliver_rect([1.3, 1.8], 44.0, 0.0));
        assert!(is_sliver_rect([1.1, 19.9], 43.0, 0.0));
        assert!(is_sliver_rect([1.5, 1.6], 33.4, 0.0));
        assert!(is_sliver_rect([2.1, 2.2], 38.0, 0.0));
        assert!(is_sliver_rect([2.0, 2.0], 22.0, 0.0));
        // Real NYC rowhouses, small 4-storey buildings, towers, and rooftop spires.
        assert!(!is_sliver_rect([2.25, 8.0], 14.0, 0.0));
        assert!(!is_sliver_rect([2.0, 5.0], 16.0, 0.0));
        assert!(!is_sliver_rect([10.0, 10.0], 250.0, 0.0));
        assert!(!is_sliver_rect([4.0, 4.0], 12.0, 0.0));
        assert!(!is_sliver_rect([1.5, 1.5], 200.0, 150.0));
    }

    #[test]
    fn base64_decodes_padding() {
        assert_eq!(b64("TWFu").unwrap(), b"Man");
        assert_eq!(b64("TWE=").unwrap(), b"Ma");
        assert_eq!(b64("TQ==").unwrap(), b"M");
        assert!(b64("T*==").is_none());
    }

    /// A district's clearing covers every building of its plan and no more ground than its
    /// blocks need, wherever its site stands, and the blocks stand back from the avenues'
    /// kerbs by the same width on both sides.
    #[test]
    fn a_districts_clearing_covers_its_buildings() {
        for (plan, s) in shipped().iter().enumerate().take(3) {
            let mut checked = 0;
            for &ij in s.districts().iter().step_by(7) {
                let Some([[ua, ub], [va, vb]]) = s.cleared(ij) else {
                    continue;
                };
                let [[u0, u1], [v0, v1]] = s.district_bounds(ij);
                let centre = s.dir((u0 + u1) / 2.0 + 30.0, (v0 + v1) / 2.0 - 20.0);
                let plan = plan as u16;
                let rect = clearing(District::Grid { plan, ij }, centre).expect("cleared");
                let basis = RegionFrame { center: centre }.basis();
                let within = |u: f64, v: f64, margin: f64| {
                    let (x, z) = basis.dir_to_local(s.dir(u, v)).unwrap();
                    rect.contains(x, z, margin)
                };
                for b in s.district_buildings(ij).iter() {
                    assert!(
                        b.corners().iter().all(|c| within(c[0], c[1], 0.5)),
                        "{ij:?}"
                    );
                }
                // Its corners are the cleared box's, a metre in and a metre out.
                for (u, du) in [(ua, -1.5), (ub, 1.5)] {
                    for (v, dv) in [(va, -1.5), (vb, 1.5)] {
                        assert!(within(u - du, v - dv, 0.0), "{} {ij:?}", s.id);
                        assert!(!within(u + du, v + dv, 0.0), "{} {ij:?}", s.id);
                    }
                }
                checked += 1;
            }
            assert!(checked > 0, "{}", s.id);
        }
        let s = manhattan();
        for &ij in s.districts().iter() {
            for b in s.blocks(ij) {
                let k = (-60..60)
                    .find(|&k| s.avenue(k) < b.u[0] && s.avenue(k + 1) > b.u[0])
                    .expect("between two avenues");
                assert!((b.u[0] - s.avenue(k) - s.avenue_width(k) / 2.0).abs() < 1e-9);
                assert!((s.avenue(k + 1) - b.u[1] - s.avenue_width(k + 1) / 2.0).abs() < 1e-9);
                assert!(b.v[1] - b.v[0] > 20.0, "{:?}", b.v);
            }
        }
    }
}
