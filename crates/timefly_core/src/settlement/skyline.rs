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
//!   `yaw_deg` east of north: `v` runs along the avenues, `u` across them.
//! - **Blocks:** between the plan's avenue lines (past either end, more at a set pitch) and its
//!   numbered streets (a set pitch from the origin's street, wide streets wider). A block is cut
//!   across into lots, narrower where the bake says towers stand.
//! - **Heights** come from the bake (`packaging/bake_skylines.py`): each 100 m cell's share
//!   under buildings and its footprint-weighted median, 90th-percentile and highest height. A
//!   lot draws its height between the median and the 90th percentile, now and then up to the
//!   highest. A lot in a cell buildings barely cover (the water, piers, parks, highways) stays
//!   empty, and so does one in the plan's open ground (Central Park).
//! - **Buildings:** a lot as tall as [`TOWER_M`] or more is a glass tower ([`FORM_STEPPED`] in
//!   the kit's concrete and glass) set back from the lot's sides; a lower one fills its lot round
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

use std::sync::OnceLock;

use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_STEPPED, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT,
    OrientedRect,
};
use super::sites::seed_unit_at;
use super::{Kits, Setting, Site, SiteOrigin, Style, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use crate::region::frame::{FrameBasis, RegionFrame};
use crate::region::noise::hash3;
use crate::spatial::TileRect;

/// A lot this tall (m) or taller is a tower.
pub const TOWER_M: f32 = 45.0;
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

const SEED: u32 = 0x5C71_14E5;
const STREAM_WIDTH: u32 = 1;
const STREAM_HEIGHT: u32 = 2;
const STREAM_PEAK: u32 = 3;
const STREAM_TOWER: u32 = 4;
const STREAM_PEAK_HEIGHT: u32 = 5;
const STREAM_TOWER_DEPTH: u32 = 6;
const STREAM_TOWER_SIDE: u32 = 7;

/// One of a plan's districts, the site that draws its blocks.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct District {
    /// The plan's index in [`shipped`].
    pub plan: u16,
    pub ij: [i32; 2],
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
    origin: FrameBasis,
    yaw: (f64, f64),
    avenues_u_m: Vec<f64>,
    avenue_width_m: f64,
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
    /// Its districts holding any lot, by `ij`.
    districts: Vec<[i32; 2]>,
    /// Its blocks' seed salt (from its id).
    salt: u32,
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
        let east = u * c + v * s;
        let north = -u * s + v * c;
        self.origin.local_to_dir(east, -north)
    }

    /// `d` in the plan's frame `(u, v)` (m), where it has a place.
    pub fn uv(&self, d: RenderDir) -> Option<[f64; 2]> {
        let (east, south) = self.origin.dir_to_local(d)?;
        let (s, c) = self.yaw;
        let north = -south;
        Some([east * c - north * s, east * s + north * c])
    }

    /// The baked cell holding `(u, v)`, where the bake has one.
    pub fn cell(&self, u: f64, v: f64) -> Option<Cell> {
        let i = ((u - self.grid_origin_m[0]) / self.cell_m).floor();
        let j = ((v - self.grid_origin_m[1]) / self.cell_m).floor();
        if i < 0.0 || j < 0.0 || i >= self.columns as f64 || j >= self.rows as f64 {
            return None;
        }
        let [cover, h50, h90, hmax] = self.cells[j as usize * self.columns + i as usize];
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

    /// Whether `(u, v)` lies on or within [`CLAIM_M`] of a built cell or the open ground.
    pub fn claims(&self, u: f64, v: f64) -> bool {
        if self.in_open(u, v, CLAIM_M) {
            return true;
        }
        let k = (CLAIM_M / self.cell_m).ceil() as i32;
        (-k..=k).any(|dj| {
            (-k..=k).any(|di| {
                self.cell(
                    u + f64::from(di) * self.cell_m,
                    v + f64::from(dj) * self.cell_m,
                )
                .is_some_and(|c| c.cover >= MIN_COVER)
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

    /// Street `n`'s centre line (m along) and width (m).
    fn street(&self, n: i64) -> (f64, f64) {
        let v = (n - i64::from(self.street_at_origin)) as f64 * self.street_pitch_m;
        let wide = i32::try_from(n).is_ok_and(|n| self.wide_streets.contains(&n));
        (
            v,
            if wide {
                self.wide_street_width_m
            } else {
                self.street_width_m
            },
        )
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
        let n0 = i64::from(self.street_at_origin) + (va / self.street_pitch_m).floor() as i64 - 1;
        let n1 = i64::from(self.street_at_origin) + (vb / self.street_pitch_m).ceil() as i64 + 1;
        let mut out = Vec::new();
        while self.avenue(k) < ub {
            let (a, b) = (self.avenue(k), self.avenue(k + 1));
            let half = self.avenue_width_m / 2.0;
            let u = [a + half, b - half];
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
                    height_m: h,
                    tower: true,
                }
            } else {
                PlanBuilding {
                    centre: [uc, vc],
                    half: [width / 2.0 - gap, depth / 2.0 - gap],
                    height_m: h,
                    tower: false,
                }
            };
            let [cu, cv] = building.centre;
            let [hu, hv] = building.half;
            if [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .iter()
                .any(|(su, sv)| !self.in_clip(cu + su * hu, cv + sv * hv))
            {
                continue;
            }
            out.push(building);
        }
        out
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
        for block in self.blocks(ij) {
            for b in self.block_buildings(&block) {
                for k in 0..2 {
                    lo[k] = lo[k].min(b.centre[k] - b.half[k]);
                    hi[k] = hi[k].max(b.centre[k] + b.half[k]);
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
    /// Its footprint's centre `(u, v)` and half sizes along `u` and `v` (m).
    pub centre: [f64; 2],
    pub half: [f64; 2],
    pub height_m: f32,
    /// A tower (else a block of flats round a yard).
    pub tower: bool,
}

/// Why a skyline table was refused.
#[derive(Clone, Debug, PartialEq)]
pub struct SkylineError(pub String);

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
pub fn skyline_from_json(plan: &serde_json::Value, baked: &str) -> Result<Skyline, SkylineError> {
    let id = plan["id"].as_str().unwrap_or("?").to_string();
    let mut s = parsed(plan, baked, &id)?;
    s.districts = s.lot_districts();
    Ok(s)
}

/// Plan `plan`'s era `era` (an entry of its `eras`) with that era's baked heights: the plan's
/// streets, lots and seeds, standing from the era's `from_year` until its `until_year`.
pub fn era_from_json(
    plan: &serde_json::Value,
    era: &serde_json::Value,
    baked: &str,
) -> Result<Skyline, SkylineError> {
    let id = plan["id"].as_str().unwrap_or("?");
    let year = era["year"].as_i64().unwrap_or(0);
    let era_id = format!("{id}-{year}");
    let bad = |what: &str| SkylineError(format!("{era_id}: {what}"));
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
    s.districts = s.lot_districts();
    Ok(s)
}

/// Plan `plan` with the heights baked under `baked_id`, its seeds from the plan's own id and
/// no districts yet.
fn parsed(plan: &serde_json::Value, baked: &str, baked_id: &str) -> Result<Skyline, SkylineError> {
    let id = plan["id"].as_str().unwrap_or("?").to_string();
    let bad = |what: &str| SkylineError(format!("{id}: {what}"));
    let num = |v: &serde_json::Value, what: &str| v.as_f64().ok_or_else(|| bad(what));
    let pair = |v: &serde_json::Value, what: &str| -> Result<[f64; 2], SkylineError> {
        Ok([num(&v[0], what)?, num(&v[1], what)?])
    };
    let baked: serde_json::Value =
        serde_json::from_str(baked).map_err(|e| bad(&format!("heights: {e}")))?;
    if baked["id"].as_str() != Some(baked_id) {
        return Err(bad("heights of another plan"));
    }
    let [lat, lon] = pair(&plan["origin"], "origin")?;
    let columns = baked["columns"].as_u64().ok_or_else(|| bad("columns"))? as usize;
    let rows = baked["rows"].as_u64().ok_or_else(|| bad("rows"))? as usize;
    let bytes = baked["cells"]
        .as_str()
        .and_then(b64)
        .ok_or_else(|| bad("cells"))?;
    if bytes.len() != columns * rows * 4 {
        return Err(bad("cells of the wrong size"));
    }
    let yaw = num(&plan["yaw_deg"], "yaw")?.to_radians();
    let avenues_u_m: Vec<f64> = plan["avenues_u_m"]
        .as_array()
        .ok_or_else(|| bad("avenues"))?
        .iter()
        .map(|a| num(a, "avenue"))
        .collect::<Result<_, _>>()?;
    if avenues_u_m.is_empty() || avenues_u_m.windows(2).any(|w| w[0] >= w[1]) {
        return Err(bad("avenues not in order west to east"));
    }
    let open = plan["open"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|o| Ok([pair(&o["u_m"], "open u")?, pair(&o["v_m"], "open v")?]))
                .collect::<Result<Vec<_>, SkylineError>>()
        })
        .transpose()?
        .unwrap_or_default();
    let from = YearsBp::of_year(num(&plan["from_year"], "from_year")? as i32);
    let open_from = plan["open"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|o| match o.get("from_year") {
                    None => Ok(from),
                    Some(y) => y
                        .as_i64()
                        .map(|y| YearsBp::of_year(y as i32))
                        .ok_or_else(|| bad("open from_year")),
                })
                .collect::<Result<Vec<_>, SkylineError>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(Skyline {
        name: plan["name"].as_str().unwrap_or(&id).to_string(),
        from,
        until: None,
        era: false,
        origin: RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis(),
        yaw: yaw.sin_cos(),
        avenues_u_m,
        avenue_width_m: num(&plan["avenue_width_m"], "avenue width")?,
        avenue_pitch_out_m: num(&plan["avenue_pitch_out_m"], "avenue pitch")?,
        street_pitch_m: num(&plan["street_pitch_m"], "street pitch")?,
        street_width_m: num(&plan["street_width_m"], "street width")?,
        wide_street_width_m: num(&plan["wide_street_width_m"], "wide street width")?,
        street_at_origin: num(&plan["street_at_origin"], "origin street")? as i32,
        wide_streets: plan["wide_streets"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|n| n.as_i64())
                    .map(|n| n as i32)
                    .collect()
            })
            .unwrap_or_default(),
        district_m: pair(&plan["district_m"], "district")?,
        district_origin_m: pair(&plan["district_origin_m"], "district origin")?,
        open,
        open_from,
        clip: match plan.get("clip_m") {
            None => Vec::new(),
            Some(c) => {
                let ring = c
                    .as_array()
                    .ok_or_else(|| bad("clip"))?
                    .iter()
                    .map(|p| pair(p, "clip point"))
                    .collect::<Result<Vec<_>, _>>()?;
                if ring.len() < 3 {
                    return Err(bad("clip needs three points or more"));
                }
                ring
            }
        },
        cell_m: num(&baked["cell_m"], "cell")?,
        grid_origin_m: [num(&baked["u0_m"], "u0")?, num(&baked["v0_m"], "v0")?],
        columns,
        rows,
        cells: bytes.as_chunks::<4>().0.to_vec(),
        districts: Vec::new(),
        salt: id
            .bytes()
            .fold(SEED, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)),
        id: baked_id.to_string(),
    })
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

/// The compiled-in skylines, parsed once.
pub fn shipped() -> &'static [Skyline] {
    static DATA: OnceLock<Vec<Skyline>> = OnceLock::new();
    DATA.get_or_init(|| {
        let plans: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/culture/skylines.json"))
                .expect("the shipped skyline plans");
        let baked = |id: &str| match id {
            "manhattan" => include_str!("../../../../data/culture/skylines/manhattan.json"),
            "manhattan-1929" => {
                include_str!("../../../../data/culture/skylines/manhattan-1929.json")
            }
            "manhattan-1991" => {
                include_str!("../../../../data/culture/skylines/manhattan-1991.json")
            }
            "san-francisco" => {
                include_str!("../../../../data/culture/skylines/san-francisco.json")
            }
            "san-francisco-soma" => {
                include_str!("../../../../data/culture/skylines/san-francisco-soma.json")
            }
            other => panic!("no baked heights for skyline {other}"),
        };
        plans["skylines"]
            .as_array()
            .expect("skylines")
            .iter()
            .flat_map(|p| {
                let id = p["id"].as_str().expect("an id");
                let now = skyline_from_json(p, baked(id)).expect("a shipped skyline");
                let eras = p["eras"].as_array().into_iter().flatten().map(move |e| {
                    let year = e["year"].as_i64().expect("an era's year");
                    era_from_json(p, e, baked(&format!("{id}-{year}")))
                        .expect("a shipped skyline era")
                });
                std::iter::once(now).chain(eras)
            })
            .collect()
    })
}

/// Whether a lattice site at `d` stands down for a skyline standing at `age`
/// ([`Skyline::claims`]).
pub fn claims(d: RenderDir, age: YearsBp) -> bool {
    shipped()
        .iter()
        .any(|s| s.standing(age) && s.uv(d).is_some_and(|[u, v]| s.claims(u, v)))
}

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
    for (p, s) in shipped().iter().enumerate() {
        if !s.standing(age) {
            continue;
        }
        for &ij in s.districts() {
            let centre = s.district_centre(ij);
            let Some((x, z)) = basis.dir_to_local(centre) else {
                continue;
            };
            if !tile.contains(x, z) {
                continue;
            }
            out.push(Site {
                origin: SiteOrigin::Skyline(District { plan: p as u16, ij }),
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
    }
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
    let s = shipped().get(usize::from(d.plan))?;
    let [[ua, ub], [va, vb]] = s.cleared(d.ij)?;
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

/// District `d`'s layout in its site's own tangent frame (metres east and south of `centre`).
pub fn layout(d: District, centre: RenderDir) -> Layout {
    let Some(s) = shipped().get(usize::from(d.plan)) else {
        return Layout::default();
    };
    let local = RegionFrame { center: centre }.basis();
    let to_local = |u: f64, v: f64| local.dir_to_local(s.dir(u, v));
    let mut out = Layout::default();
    for block in s.blocks(d.ij) {
        for b in s.block_buildings(&block) {
            let [u, v] = b.centre;
            let (Some(c), Some(e)) = (to_local(u, v), to_local(u + 10.0, v)) else {
                continue;
            };
            out.buildings.push(Building {
                footprint: OrientedRect {
                    centre: [c.0, c.1],
                    half: b.half,
                    yaw: (-(e.1 - c.1)).atan2(e.0 - c.0),
                },
                height_m: b.height_m,
                form: if b.tower {
                    FORM_STEPPED
                } else {
                    FORM_COURTYARD_HOUSE
                },
                material: if b.tower || b.height_m > BRICK_M {
                    MATERIAL_MONUMENT
                } else {
                    MATERIAL_BAKED_BRICK
                },
            });
        }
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

    fn at(lat: f64, lon: f64) -> RenderDir {
        geo_to_render(latlon_to_geo(lat, lon))
    }

    /// Every building of the plan, with its district.
    fn all() -> Vec<([i32; 2], PlanBuilding)> {
        let s = manhattan();
        s.districts()
            .iter()
            .flat_map(|&ij| {
                s.blocks(ij)
                    .into_iter()
                    .flat_map(move |b| s.block_buildings(&b).into_iter().map(move |pb| (ij, pb)))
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

    /// The median height within `r` metres of a place.
    fn median_near(lat: f64, lon: f64, r: f64) -> f32 {
        let s = manhattan();
        let [u, v] = s.uv(at(lat, lon)).unwrap();
        let mut h: Vec<f32> = all()
            .iter()
            .filter(|(_, b)| (b.centre[0] - u).hypot(b.centre[1] - v) < r)
            .map(|(_, b)| b.height_m)
            .collect();
        assert!(h.len() > 10, "{lat} {lon}: {} buildings", h.len());
        h.sort_by(f32::total_cmp);
        h[h.len() / 2]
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
    fn manhattan_is_built_within_the_settlement_budgets() {
        let b = all();
        let towers = b.iter().filter(|(_, b)| b.tower).count();
        // The native block cap is 20,000 and the full cap 6,000 (shell `SettlementSettings`).
        assert!((4_000..12_000).contains(&b.len()), "{}", b.len());
        assert!(
            towers > 1_000 && towers < b.len() / 2,
            "{towers} of {}",
            b.len()
        );
        for (_, b) in &b {
            assert!(b.height_m >= MIN_HEIGHT_M && b.height_m <= 510.0, "{b:?}");
            assert!(b.half[0] > 5.0 && b.half[1] > 5.0, "{b:?}");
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
                m < 0.5 * midtown_median && m < 40.0,
                "{name}: {m} against {midtown_median}"
            );
        }
    }

    #[test]
    fn central_park_stays_open() {
        let s = manhattan();
        let [[u0, u1], [v0, v1]] = s.open[0];
        assert!(u1 - u0 > 800.0 && v1 - v0 > 4_000.0);
        for (_, b) in all() {
            let [u, v] = b.centre;
            let [hu, hv] = b.half;
            let apart = u + hu < u0 || u - hu > u1 || v + hv < v0 || v - hv > v1;
            assert!(apart, "{b:?} stands in the park");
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
        let l = layout(District { plan: 0, ij }, centre);
        let n: usize = s
            .blocks(ij)
            .iter()
            .map(|b| s.block_buildings(b).len())
            .sum();
        assert_eq!(l.buildings.len(), n);
        // Footprints turn with the grid: 29 degrees east of north is yaw -29 degrees off east.
        for b in &l.buildings {
            let off = (b.footprint.yaw + 29f64.to_radians()).abs();
            assert!(off < 0.01, "{}", b.footprint.yaw.to_degrees());
            assert!(b.footprint.centre[0].hypot(b.footprint.centre[1]) < 1_000.0);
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
            let SiteOrigin::Skyline(d) = site.origin else {
                panic!("a lattice site");
            };
            assert_eq!(shipped()[usize::from(d.plan)].id, "manhattan-1991");
        }
        assert!(sites_in(&kits, &basis, tile, YearsBp::of_year(1776)).is_empty());
    }

    #[test]
    fn manhattans_towers_stand_by_the_year_they_were_built() {
        // One Manhattan at each stop from 1929 on, none before.
        for (year, id) in [
            (1929, Some("manhattan-1929")),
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
        // The Woolworth Building (1913, 241 m) stands in 1929; Midtown has no tower over
        // 245 m before the Chrysler and Empire State Buildings (1930, 1931).
        assert!(tallest_in(then, 40.7124, -74.0083, 200.0) > 150.0);
        assert!(tallest_in(then, 40.7484, -73.9857, 2_000.0) <= 245.0);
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

    fn plan(id: &str) -> &'static Skyline {
        shipped().iter().find(|s| s.id == id).expect("the plan")
    }

    /// Every building of a plan.
    fn buildings(s: &Skyline) -> Vec<PlanBuilding> {
        s.districts()
            .iter()
            .flat_map(|&ij| s.blocks(ij))
            .flat_map(|b| s.block_buildings(&b))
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
            assert!((200..3_000).contains(&b.len()), "{}: {}", s.id, b.len());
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
                for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let (u, v) = (b.centre[0] + su * b.half[0], b.centre[1] + sv * b.half[1]);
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

    #[test]
    fn base64_decodes_padding() {
        assert_eq!(b64("TWFu").unwrap(), b"Man");
        assert_eq!(b64("TWE=").unwrap(), b"Ma");
        assert_eq!(b64("TQ==").unwrap(), b"M");
        assert!(b64("T*==").is_none());
    }
}
