//! The water a texel shows, and the boulders in a region's rapids (rivers and lakes design
//! §4.2, Task 6). Pure functions of the texel's terrain, the era's [`EraHydrology`] and the
//! field's refined rivers, so overlapping regions agree bit for bit (design §4.3).
//!
//! The per-texel rule, with `h0` the terrain height before rivers and lakes:
//!
//! ```text
//! lake  = hydro.lake_tap(dir); s = min(1, shore_steps)
//! h1    = h0 − s × max(0, h0 − cap) for a Data lake, else h0,
//!         cap = L − 1 − DATA_LAKE_MAX_DEPTH_M × min(1, shore_steps / DATA_LAKE_DEPTH_RAMP_NODES)
//!         (= min(h0, cap) wherever shore_steps ≥ 1; the depth fades in over the shore cell)
//! spread (off every lake's reach, the cells with a tap on a lake's footprint; lake_spread):
//!         a lake whose reach lies within LAKE_SPREAD_SPACINGS lattice spacings, with L > h1:
//!         lake = that lake's tap (the highest such, shore_steps 0); else, if one's reach lies
//!         LAKE_EDGE_TEXELS texels farther, h1 = max(h1, L + BANK_FREEBOARD_M) (the dam:
//!         a lake's water never ends over lower ground)
//! shore (reservoir_water, reservoir_shore_m; a reservoir's or a natural lake's shore box
//!         over surveyed water in the year gives lake = the nearby lake at its level, unless a higher lake's tap is there;
//!         then, with a lake, the
//!         box's survey raises its land over L and sinks its water under it, by the box weight;
//!         a perched reservoir, held up by dikes, ends at its bank, and past it is no lake)
//!         a lake of the lake map takes its shore from its outline (outlined_lake): one slope
//!         through the lake's level at the shore, water over it on the lake's side and no lake
//!         on its land, whatever its cells hold
//! rt    = rivers[field].texel(dir, h1, texel_m); h = rt.h_m   (the stored height)
//! candidates (level, river texel):
//!   sea   if any corner < 0 and (no pass, or an ocean node among the hydro taps, or a tap's
//!         neighbour within OCEAN_STRAIT_M of dir):        (0, RIVER_NONE)
//!         PaleoDEM shelves also admit submerged inlets connected to those marine cells.
//!   lake  if lake:                                       (L, RIVER_NONE)
//!   river if rt.hit with fade > 0, unless the sea is a candidate and h1 < 0 (the river has
//!         reached the open sea) or the lake is a candidate and h1 < L (it has reached the
//!         lake):                                         (hit.level, [ribbon, flow_e, flow_n, offset])
//! water = the highest level (ties: lake, sea, river), except that a river whose ribbon is ≤ 0
//!   at the texel (its water is not over the texel's centre) yields to the highest lake or sea
//!   standing above h; no candidate: (h − NO_WATER_DROP_M, RIVER_NONE).
//!   A river held at the surface of the lake it runs into (hit.backwater) that wins is that
//!   lake's backwater: (hit.level, RIVER_NONE), including dry bank texels so bilinear blending
//!   never swings flow speed along the shore.
//! ```
//!
//! The backwater (2026-12-16, Tony's Lom Pangar bug shot): a river is held at its lake's level
//! for kilometres up a drowned valley the lake map's cells only partly cover. Drawn as a river
//! it was a slow, silty strip through the lake's pieces, and the ground beside it under that
//! level showed as dry holes with dark rims (outside its ribbon no river water is drawn). As
//! the lake's water the valley is one arm of the lake.
//!
//! A sea candidate over submerged uncarved ground wins at the coast. A terminal segment
//! descends to sea level at its first submerged coarse sub-point, but the finer drawn coast
//! can cross it earlier. Keeping a higher river only at texel centres inside the ribbon drew
//! short dashes offshore at 3 Ma Panama. Testing h1 (before the carve) preserves channels cut
//! below sea level on land. A lake takes a river over its bed the same way: the river's profile
//! comes from the coarse floor, which can stand metres above a lake the finer terrain holds,
//! and the river drew a dotted line of water above the lake across it (66 Ma Arctic Canada,
//! 2026-12-03).
//!
//! The river texel is stored as f16 bits of `[ribbon_m, flow_east_mps, flow_north_mps,
//! offset_m]`, with [`RIVER_NONE`] = `[RIBBON_NONE_M, 0, 0, 0]` where the water is not a river.
//! `offset_m` is the signed distance to the centreline (positive on the left bank), which,
//! unlike the ribbon, is linear across the centreline: a reader interpolating texels recovers a
//! sub-texel river as `ribbon = (ribbon_i + |offset_i|) − |offset|` interpolated
//! ([`timefly_core::terrain::blended_water`]).

use bevy_math::{DVec2, DVec3};

use super::detail::smoothstep;
use super::rivers::{RegionRivers, RiverHit, SubPoint, across, chord_point, offset_point};
use timefly_core::cube::{face_coords, texel_beyond};
use timefly_core::geo::{RenderDir, geo_to_latlon, render_to_geo};
use timefly_core::hydrology::lake_outlines;
use timefly_core::hydrology::lakemap::{
    lake_shores, reservoir_shores, shipped_lake_shore_nodes, shipped_outline_nodes,
};
use timefly_core::hydrology::params::{
    BANK_FREEBOARD_M, BOULDER_BREAK_M, BOULDER_BREAK_SHARE, BOULDER_CLUSTER_AREA_M2,
    BOULDER_CLUSTER_MAX, BOULDER_CLUSTER_MEMBERS, BOULDER_CLUSTER_REACH,
    BOULDER_CLUSTERS_PER_SUBPOINT_MAX, BOULDER_KEEP_FRACTION, BOULDER_MAX_RADIUS_M,
    BOULDER_MEMBER_SHARE, BOULDER_RADIUS_M, DATA_LAKE_DEPTH_RAMP_NODES, DATA_LAKE_MAX_DEPTH_M,
    NO_WATER_DROP_M, OCEAN_STRAIT_M,
};
use timefly_core::hydrology::{EraHydrology, HydroGraph, LAKE_NEAR_STEPS, LakeKind, LakeTap};
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis, RegionFrame};
use timefly_core::region::noise::hash3;
use timefly_core::terrain::{TapTexel, WaterSample, water_from_taps};

pub use timefly_core::region::grid::{
    Boulder, FoamSite, RIVER_NONE, decode_river, encode_river, foam_sites,
};

/// The bed under a lake (`h1` in the module's rule).
pub(super) fn lake_bed_m(h0: f64, lake: Option<&LakeTap>) -> f64 {
    let Some(tap) = lake.filter(|t| t.kind == LakeKind::Data) else {
        return h0;
    };
    let steps = f64::from(tap.shore_steps);
    let ramp = (steps / DATA_LAKE_DEPTH_RAMP_NODES).min(1.0);
    let cap = f64::from(tap.level_m) - 1.0 - DATA_LAKE_MAX_DEPTH_M * ramp;
    h0 - steps.min(1.0) * (h0 - cap).max(0.0)
}

/// The distance (m, positive on land) to the surveyed shore in `year_ce` of a lake at about
/// `level_m`, with its box's weight: a reservoir's shore box ([`reservoir_shores`]), else a
/// natural lake's ([`lake_shores`], dated by the made land on its shore).
pub(super) fn fine_shore_m(
    lat: f64,
    lon: f64,
    level_m: f32,
    year: timefly_core::deep_time::CalendarYear,
) -> Option<(f64, f64)> {
    reservoir_shores::shore_m(lat, lon, level_m)
        .or_else(|| lake_shores::shore_m(lat, lon, level_m, year))
}

/// Whether a reservoir's or a natural lake's shore box holds a point: [`fine_shore_m`] knows no
/// shore outside them.
pub(super) fn shore_box_holds(lat: f64, lon: f64) -> bool {
    reservoir_shores::any_holds(lat, lon) || lake_shores::any_holds(lat, lon)
}

/// Ground under a lake's tap where a reservoir's or a natural lake's shore box at its level
/// holds the texel ([`fine_shore_m`]) in `year_ce`, from the terrain before (`h0`) and after
/// (`h1`) the lake's bed:
/// on the survey's land, at least [`RESERVOIR_SHORE_RISE_M`] above the lake, rising by
/// [`RESERVOIR_SHORE_SLOPE`] of the distance from the shore up to [`RESERVOIR_SHORE_MAX_M`];
/// in its water, at least a metre under the lake, deepening by the same slope up to
/// [`DATA_LAKE_MAX_DEPTH_M`]. A perched reservoir's land is raised on its bank alone
/// ([`reservoir_shores::perched_bank`]). Blended in by the box's weight. The lake's tap stays: its water
/// shows only where it stands above the ground.
pub(super) fn reservoir_shore_m(
    dir: RenderDir,
    h0: f64,
    h1: f64,
    lake: &LakeTap,
    year: timefly_core::deep_time::CalendarYear,
) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let Some((d, weight)) = fine_shore_m(lat, lon, lake.level_m, year) else {
        return h1;
    };
    let level = f64::from(lake.level_m);
    let surveyed = if d >= 0.0 {
        let rise = (d * RESERVOIR_SHORE_SLOPE).min(RESERVOIR_SHORE_MAX_M);
        let raised = h0.max(level + RESERVOIR_SHORE_RISE_M + rise);
        match reservoir_shores::perched_bank(lat, lon, lake.level_m) {
            Some(share) => h0 + share * (raised - h0),
            None => raised,
        }
    } else {
        h1.min(level - 1.0 - (-d * RESERVOIR_SHORE_SLOPE).min(DATA_LAKE_MAX_DEPTH_M))
    };
    h1 + weight * (surveyed - h1)
}

/// Applies dated historical drained lakes (such as the Basin of Mexico lake system prior to the
/// *Desagüe*) to `lake` and ground height `h1`. Returns `Some(new_h1)` when the point falls inside
/// a lake polygon, an island hole, or its outer shore feather band; `None` otherwise.
pub(super) fn historical_lake_ground(
    (lat, lon): (f64, f64),
    h1: f64,
    year: timefly_core::deep_time::CalendarYear,
    lake: &mut Option<LakeTap>,
) -> Option<f64> {
    let hit = timefly_core::hydrology::historical_lakes::sample(lat, lon, year)?;
    if hit.shore_m < 0.0 {
        let tap = LakeTap {
            lake: timefly_core::hydrology::historical_lakes::HISTORICAL_LAKE_ID,
            level_m: hit.level_m,
            kind: LakeKind::Data,
            shore_steps: 0.0,
        };
        if lake.is_none_or(|t| t.level_m < tap.level_m) {
            *lake = Some(tap);
        }
        let depth = 0.8 + (-hit.shore_m * 0.015).min(3.2);
        return Some(h1.min(f64::from(hit.level_m) - depth));
    }
    let rise = 1.0 + (hit.shore_m * 0.04).min(4.0);
    let target = f64::from(hit.level_m) + rise;
    // Beside a lake with low banks the ground comes down to the shore as well as up to it.
    let near = if hit.low_banks {
        target
    } else {
        h1.max(target)
    };
    if hit.on_island {
        return Some(near);
    }
    let w = (1.0 - hit.shore_m / timefly_core::hydrology::historical_lakes::SHORE_BLEND_M)
        .clamp(0.0, 1.0);
    Some(h1 + w * (near - h1))
}

/// How far (m) either side of a mapped lake's shore the ground is one straight slope through the
/// lake's level ([`outlined_lake`]): more than a texel's diagonal (414 m). The drawn waterline
/// is where the ground between the texels crosses the level, so the texels either side of the
/// shore must stand over and under it in proportion to their distances from it. With a bed
/// falling at 2% below hills rising at 40%, the line hugged each dry texel in turn: the Sea of
/// Galilee's shore was a row of scallops a texel long (Tony, 2026-12-30).
const OUTLINE_SHORE_M: f64 = 450.0;
/// The least and the most that slope is (m per m). The most keeps the bed under a steep shore
/// from being deeper than the lattice's own ([`DATA_LAKE_MAX_DEPTH_M`]).
const OUTLINE_SLOPES: [f64; 2] = [0.01, 0.12];
/// How far (m) inland of the shore the terrain is read for that slope.
const OUTLINE_INLAND_M: f64 = 600.0;
/// How steeply (m per m) a mapped lake's bed falls at least, out to [`lake_outlines::FAR_M`].
const OUTLINE_BED_SLOPE: f64 = 0.02;
/// How far (m) a lake's planned level may stand from its outline's, before the era's shift.
const OUTLINE_LEVEL_TOL_M: f64 = 5.0;
/// How far (m) below its planned level the region's check ([`super::lakefit`]) may draw a lake
/// that still takes its outline. Lake Superior is drawn 5.7 m down, and lost its outline.
const OUTLINE_LOWERED_M: f32 = 10.0;
/// The share of the era's shift by which a lake's level may further differ: the shift changes
/// along a large lake.
const OUTLINE_SHIFT_TOL: f64 = 0.25;

/// A texel where a mapped lake's outline shapes the lake ([`outlined_lake`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Outlined {
    /// The lake over the texel; `None` on its land.
    pub lake: Option<LakeTap>,
    pub ground_m: f64,
}

/// The water and the ground at a texel by the shorelines of the mapped lakes near it
/// ([`lake_outlines`]), from its terrain `h0`, the lake its lattice cells lay there (`tap`) and
/// that lake's bed there (`bed_m`, [`lake_bed_m`]). `None` where no outline speaks: no mapped
/// lake near, or `tap` is another lake (an ice age's larger one, a reservoir).
///
/// An outline counts only for a lake the pass holds within [`RESERVOIR_WATER_REACH_SPACINGS`] at
/// about the outline's level moved by the era's `shift_m`. Within [`OUTLINE_SHORE_M`] of the
/// shore the ground is one slope on both sides ([`shore_slope`], from the coarse `terrain`
/// inland), and from there it goes over to its own by [`lake_outlines::FAR_M`]. On the outline's
/// water the lake stands over it, wherever the lattice's cells end, down to the lattice's own
/// bed. On land there is no lake, and the terrain comes down (or up) to the shore: its samples
/// lie 1.85 km apart and hold the lake's surface some metres off its level.
pub(super) fn outlined_lake(
    hydro: &EraHydrology,
    (dir, (lat, lon)): (RenderDir, (f64, f64)),
    (h0, bed_m): (f64, f64),
    tap: Option<LakeTap>,
    level: impl Fn(u16) -> Option<f32>,
    shift_m: impl FnOnce() -> f64,
    terrain: impl Fn(RenderDir) -> f64,
) -> Option<Outlined> {
    let mut shores = lake_outlines::near(lat, lon).peekable();
    shores.peek()?;
    let shift = shift_m();
    let off = |s: &lake_outlines::Shore, level_m: f32| {
        (f64::from(level_m) - f64::from(s.level_m) - shift).abs()
    };
    let slack = OUTLINE_SHIFT_TOL * shift.abs();
    // A lake's planned level: its outline is matched by it, though the lake may be drawn lower.
    let planned = |id: u16, drawn_m: f32| {
        let planned_m = hydro.lakes[usize::from(id)].level_m;
        ((planned_m - drawn_m).abs() <= OUTLINE_LOWERED_M).then_some(planned_m)
    };
    let tap_level = tap.and_then(|t| planned(t.lake, t.level_m));
    let mut own = false;
    let mut water: Option<(lake_outlines::Shore, LakeTap)> = None;
    let mut land: Option<(lake_outlines::Shore, f32)> = None;
    for s in shores {
        let held =
            tap.filter(|_| tap_level.is_some_and(|l| off(&s, l) <= OUTLINE_LEVEL_TOL_M + slack));
        own |= held.is_some();
        if s.distance_m >= lake_outlines::FAR_M {
            continue;
        }
        // The texel's own lake if it is clearly this one, else the best match nearby.
        let lake = held
            .filter(|_| tap_level.is_some_and(|l| off(&s, l) <= 1.0 + slack))
            .or_else(|| {
                lake_at_level(
                    hydro,
                    dir,
                    &level,
                    |id, drawn_m| planned(id, drawn_m).map(|l| off(&s, l)),
                    OUTLINE_LEVEL_TOL_M + slack,
                )
            });
        let Some(lake) = lake else { continue };
        if s.distance_m < 0.0 {
            if water.is_none_or(|(_, w)| w.level_m < lake.level_m) {
                water = Some((s, lake));
            }
        } else if land.is_none_or(|(l, _)| s.distance_m < l.distance_m) {
            land = Some((s, lake.level_m));
        }
    }
    let other = tap.filter(|_| !own);
    // The ground `s` from a shore at `level_m`, going over to `own_m` away from it.
    let ground = |s: &lake_outlines::Shore, level_m: f32, own_m: f64| {
        let away = smoothstep(OUTLINE_SHORE_M, lake_outlines::FAR_M, s.distance_m.abs());
        if away >= 1.0 {
            return own_m;
        }
        let level = f64::from(level_m);
        let near = level + s.distance_m * shore_slope(s, dir, (lat, lon), level, &terrain);
        near + away * (own_m - near)
    };
    if let Some((s, lake)) = water {
        if other.is_some_and(|t| t.level_m > lake.level_m) {
            return None;
        }
        let out = s.distance_m.max(-lake_outlines::FAR_M);
        let bed = f64::from(lake.level_m) + out * OUTLINE_BED_SLOPE;
        return Some(Outlined {
            ground_m: ground(&s, lake.level_m, bed.min(h0).min(bed_m)),
            lake: Some(LakeTap {
                shore_steps: 0.0,
                ..lake
            }),
        });
    }
    if other.is_some() || (land.is_none() && !own) {
        return None;
    }
    Some(Outlined {
        lake: None,
        ground_m: land.map_or(h0, |(s, level_m)| ground(&s, level_m, h0)),
    })
}

/// The slope (m per m) of the ground through the shore of a mapped lake at `level` nearest a
/// point: the terrain's rise from the shore to [`OUTLINE_INLAND_M`] inland of it, within
/// [`OUTLINE_SLOPES`]. Points across the shore from each other read the same terrain, so they
/// agree on it.
fn shore_slope(
    s: &lake_outlines::Shore,
    dir: RenderDir,
    (lat, lon): (f64, f64),
    level: f64,
    terrain: impl Fn(RenderDir) -> f64,
) -> f64 {
    let [least, most] = OUTLINE_SLOPES;
    let Some((e, n)) = lake_outlines::landward(s.lake, lat, lon) else {
        return least;
    };
    let (north, east) = RegionFrame { center: dir }.north_east();
    let step = (east * e + north * n) * ((OUTLINE_INLAND_M - s.distance_m) / EARTH_RADIUS_M);
    let inland = terrain(RenderDir((dir.0 + step).normalize()));
    ((inland - level) / OUTLINE_INLAND_M).clamp(least, most)
}

/// The lake within [`RESERVOIR_WATER_REACH_SPACINGS`] of `dir` that is the least `off` (by its
/// index and the level it is drawn at; `None` for no match), at most `tol_m` (ties: the nearer,
/// then the lower index).
fn lake_at_level(
    hydro: &EraHydrology,
    dir: RenderDir,
    level: impl Fn(u16) -> Option<f32>,
    off: impl Fn(u16, f32) -> Option<f64>,
    tol_m: f64,
) -> Option<LakeTap> {
    let reach_m = RESERVOIR_WATER_REACH_SPACINGS * hydro.lattice.mean_spacing_m();
    let mut best: Option<((f64, f64, u16), f32)> = None;
    reach_distances(hydro, dir, reach_m, |id, d| {
        let Some(level_m) = level(id) else { return };
        let Some(off) = off(id, level_m) else { return };
        let key = (off, d, id);
        if key.0 <= tol_m && best.is_none_or(|(b, _)| key < b) {
            best = Some((key, level_m));
        }
    });
    best.map(|((_, _, id), level_m)| LakeTap {
        lake: id,
        level_m,
        kind: hydro.lakes[id as usize].kind,
        shore_steps: 0.0,
    })
}

/// A lake's tap where a reservoir's or a natural lake's shore box holds surveyed water in
/// `year_ce` (box weight over a half) or a perched reservoir's bank, for a texel no lake reaches, on a lake's dam, or under a
/// lower lake's tap (the caller keeps the higher): the nearest lake
/// within [`RESERVOIR_WATER_REACH_SPACINGS`] lattice spacings whose level matches a box's
/// (ties: the lower index), else the lake on one of the box's reservoir's own nodes
/// ([`shipped_outline_nodes`]) or its natural lake's nodes inside it
/// ([`shipped_lake_shore_nodes`]), with no shore distance. The St Lawrence's Thousand Islands
/// lie up to 25 km below Lake Ontario's last cells. The lattice's footprint can end
/// kilometres short of the real shore: Lake Nasser stopped 2 to 3 km behind the High Dam, and
/// the Nile ran on through the dam's neck (Aswan round 2).
pub(super) fn reservoir_water(
    hydro: &EraHydrology,
    dir: RenderDir,
    level: impl Fn(u16) -> Option<f32>,
    year: timefly_core::deep_time::CalendarYear,
) -> Option<LakeTap> {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    if !shore_box_holds(lat, lon) {
        return None;
    }
    let reach_m = RESERVOIR_WATER_REACH_SPACINGS * hydro.lattice.mean_spacing_m();
    let mut best: Option<(f64, LakeTap)> = None;
    reach_distances(hydro, dir, reach_m, |id, d| {
        let Some(level_m) = level(id) else {
            return;
        };
        let Some((fine, weight)) = fine_shore_m(lat, lon, level_m, year) else {
            return;
        };
        let banked = reservoir_shores::perched_bank(lat, lon, level_m).is_some_and(|b| b > 0.0);
        if (fine >= 0.0 && !banked) || weight <= 0.5 {
            return;
        }
        if best.is_none_or(|(bd, b)| d < bd || (d == bd && id < b.lake)) {
            let tap = LakeTap {
                lake: id,
                level_m,
                kind: hydro.lakes[id as usize].kind,
                shore_steps: 0.0,
            };
            best = Some((d, tap));
        }
    });
    if let Some((_, tap)) = best {
        return Some(tap);
    }
    // No lake within reach: the reservoir's own lake, wherever its nodes lie. A gorge
    // reservoir's 3′ cells miss most of its narrow water, so its nearest node can stand far up
    // the gorge: Three Gorges' lay 110 km above the dam (Task 24 renders).
    let on_nodes = |nodes: &[u32], box_level: f32| {
        nodes.iter().find_map(|&node| {
            let id = hydro.lake_of(node)?;
            let level_m = level(id)?;
            ((level_m - box_level).abs() <= reservoir_shores::LEVEL_TOL_M).then(|| LakeTap {
                lake: id,
                level_m,
                kind: hydro.lakes[id as usize].kind,
                shore_steps: 0.0,
            })
        })
    };
    let surveyed_water = |box_level: f32| {
        fine_shore_m(lat, lon, box_level, year)
            .is_some_and(|(fine, weight)| fine < 0.0 && weight > 0.5)
    };
    reservoir_shores::holding(lat, lon)
        .find_map(|(reservoir, box_level)| {
            if !surveyed_water(box_level) {
                return None;
            }
            on_nodes(shipped_outline_nodes(hydro.lattice, reservoir), box_level)
        })
        .or_else(|| {
            let all = lake_shores::all();
            lake_shores::holding(lat, lon).find_map(|b| {
                if !surveyed_water(b.level_m) {
                    return None;
                }
                let k = all.iter().position(|a| std::ptr::eq(a, b))?;
                on_nodes(shipped_lake_shore_nodes(hydro.lattice, k), b.level_m)
            })
        })
}

/// How far (lattice spacings) [`reservoir_water`] looks for a reservoir's lake.
///
/// The shore box bounds the water, so the reach only needs to find the lake: in 1991 Lake
/// Nasser's nearest cell lay 1.6 spacings from the High Dam (Aswan round 4).
pub(super) const RESERVOIR_WATER_REACH_SPACINGS: f64 = 2.5;

/// How far (m) a reservoir's surveyed land stands above its lake at the shore
/// ([`reservoir_shore_m`]).
pub(super) const RESERVOIR_SHORE_RISE_M: f64 = 1.0;
/// How steeply (m per m) a reservoir's surveyed land rises from its shore, and its bed falls.
pub(super) const RESERVOIR_SHORE_SLOPE: f64 = 0.05;
/// The most (m) a reservoir's surveyed land is raised above [`RESERVOIR_SHORE_RISE_M`].
pub(super) const RESERVOIR_SHORE_MAX_M: f64 = 12.0;

/// How far (lattice spacings) a lake's water spreads past the end of its reach (the cells with
/// a tap on its footprint) over ground below its level ([`lake_spread`]). The reach ends on a
/// lattice-cell line, so without the spread ground below the level beside it stays dry behind
/// a dam (66 Ma Arctic Canada, 2026-12-03: a 30 m wall at a lake's straight edge, with a river
/// propped 40 m above the hollow beyond it).
pub const LAKE_SPREAD_SPACINGS: f64 = 0.25;

/// How wide (texels) the dam beyond the end of a lake's spread is ([`lake_spread`]): more than
/// one texel, so a texel's grid neighbours, a little off its own east and north, are covered.
pub const LAKE_EDGE_TEXELS: f64 = 1.5;

/// The lake at a texel off every lake's reach ([`lake_spread`]).
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Spread {
    /// No lake's reach within the spread, or the ground stands above its level.
    Dry,
    /// The lake's water spreads here: its tap, with no shore distance.
    Lake(LakeTap),
    /// The texel is within [`LAKE_EDGE_TEXELS`] texels beyond the spread's end: the lake's dam
    /// ([`dam_m`]), so its water never ends over lower ground.
    Dam(LakeTap),
}

/// The water at a texel off every lake's reach with ground `h_m`: a lake whose reach lies
/// within [`LAKE_SPREAD_SPACINGS`] lattice spacings and whose level stands above `h_m` spreads
/// here (the highest such; ties: the lower index); within [`LAKE_EDGE_TEXELS`] texels beyond
/// that distance it is dammed instead, so the water spreads as far in every field and the dam
/// is at least a texel wide in each.
///
/// The distance is measured in the lattice's own face coordinates, where a lake node's reach
/// is the square of the four cells around it, scaled to metres by the lattice's local spacing
/// along each axis. It is a distance to a union of squares, so it changes by at most a step's
/// length between neighbouring texels, which cannot cross the dam.
pub(super) fn lake_spread(
    hydro: &EraHydrology,
    dir: RenderDir,
    h_m: f64,
    texel_m: f64,
    level: impl Fn(u16) -> Option<f32>,
) -> Spread {
    let spread_m = lake_spread_m(hydro);
    let reach_m = spread_m + LAKE_EDGE_TEXELS * texel_m;
    let (mut lake, mut dam): (Option<LakeTap>, Option<LakeTap>) = (None, None);
    let higher = |best: &Option<LakeTap>, t: &LakeTap| {
        best.is_none_or(|b| t.level_m > b.level_m || (t.level_m == b.level_m && t.lake < b.lake))
    };
    reach_distances(hydro, dir, reach_m, |id, d| {
        let Some(level_m) = level(id) else {
            return;
        };
        if f64::from(level_m) <= h_m {
            return;
        }
        let tap = LakeTap {
            lake: id,
            level_m,
            kind: hydro.lakes[id as usize].kind,
            shore_steps: 0.0,
        };
        if d <= spread_m {
            if higher(&lake, &tap) {
                lake = Some(tap);
            }
        } else if higher(&dam, &tap) {
            dam = Some(tap);
        }
    });
    match (lake, dam) {
        (Some(tap), _) => Spread::Lake(tap),
        (None, Some(tap)) => Spread::Dam(tap),
        (None, None) => Spread::Dry,
    }
}

/// How far (m) a lake's water spreads past its reach: [`LAKE_SPREAD_SPACINGS`] of the lattice's
/// mean spacing.
pub(super) fn lake_spread_m(hydro: &EraHydrology) -> f64 {
    LAKE_SPREAD_SPACINGS * hydro.lattice.mean_spacing_m()
}

/// Calls `f(lake, d)` for each lake footprint node whose reach (the square of the four cells
/// around it) lies within `reach_m` of `dir`, with `d` that distance (m; 0 inside the square),
/// measured as [`lake_spread`] describes. A lake may be named more than once.
pub(super) fn reach_distances(
    hydro: &EraHydrology,
    dir: RenderDir,
    reach_m: f64,
    mut f: impl FnMut(u16, f64),
) {
    let lattice = hydro.lattice;
    let n = lattice.n;
    let nf = f64::from(n);
    let (face, sc, tc) = face_coords(dir);
    let u = (sc + 1.0) / 2.0 * nf - 0.5;
    let v = (tc + 1.0) / 2.0 * nf - 0.5;
    let node = |i: i64, j: i64| {
        let (f, c, r) = if (0..i64::from(n)).contains(&i) && (0..i64::from(n)).contains(&j) {
            (face, i as u32, j as u32)
        } else {
            texel_beyond(face, i, j, n)
        };
        lattice.node(f, c, r)
    };
    // The lattice's local spacing (m) along u and v: between the nodes around the texel. At a
    // cube corner two of them can be one node (`texel_beyond`), so each is at least a quarter
    // of the mean spacing (a cube lattice's steps vary far less than that).
    let (i0, j0) = (u.floor() as i64, v.floor() as i64);
    let first = node(i0, j0);
    let min_step_m = 0.25 * lattice.mean_spacing_m();
    // Most texels have no lake for tens of kilometres round.
    let most_steps = (reach_m / min_step_m).ceil() + 1.0;
    if most_steps <= f64::from(LAKE_NEAR_STEPS) && !hydro.lakes_near(first) {
        return;
    }
    let corner = lattice.dir(first).0;
    let along_u =
        (corner.angle_between(lattice.dir(node(i0 + 1, j0)).0) * EARTH_RADIUS_M).max(min_step_m);
    let along_v =
        (corner.angle_between(lattice.dir(node(i0, j0 + 1)).0) * EARTH_RADIUS_M).max(min_step_m);
    // A node's reach is the square [i − 1, i + 1] × [j − 1, j + 1]: nodes within this many
    // steps of the texel can reach it.
    let ku = (reach_m / along_u).ceil() as i64 + 1;
    let kv = (reach_m / along_v).ceil() as i64 + 1;
    for j in (j0 - kv + 1)..=(j0 + kv) {
        for i in (i0 - ku + 1)..=(i0 + ku) {
            let Some(id) = hydro.lake_of(node(i, j)) else {
                continue;
            };
            let du = ((u - i as f64).abs() - 1.0).max(0.0) * along_u;
            let dv = ((v - j as f64).abs() - 1.0).max(0.0) * along_v;
            let d = du.hypot(dv);
            if d <= reach_m {
                f(id, d);
            }
        }
    }
}

/// The ground on a lake's dam: at least `BANK_FREEBOARD_M` above the lake's level.
pub(super) fn dam_m(h: f64, lake: &LakeTap) -> f64 {
    h.max(f64::from(lake.level_m) + BANK_FREEBOARD_M)
}

/// Whether an ocean node is among the hydro lattice's four taps at `dir`, or is a neighbour of
/// one within [`OCEAN_STRAIT_M`] of `dir`. The taps alone miss coastal water narrower than a
/// lattice cell (a bay, an estuary) whose cell has no ocean corner. The distance bound mirrors
/// the pass's strait rule (below-sea water within `OCEAN_STRAIT_M` of the ocean is ocean), so it
/// never reaches an inland basin the pass left inland: on the deep lattice (51 km spacing, a
/// strait reach of one step) every neighbour of a tap is farther than that, and only the taps
/// count; on the recent one (10 km) neighbours within 25 km do.
///
/// [`OCEAN_STRAIT_M`]: timefly_core::hydrology::params::OCEAN_STRAIT_M
pub(super) fn ocean_near(hydro: &EraHydrology, dir: RenderDir) -> bool {
    let taps = hydro.lattice.taps(dir);
    if taps.iter().any(|&(v, _)| hydro.is_ocean(v)) {
        return true;
    }
    let p = dir.0.normalize();
    let reach = OCEAN_STRAIT_M / EARTH_RADIUS_M;
    taps.iter().any(|&(v, _)| {
        hydro
            .lattice
            .neighbours(v)
            .iter()
            .flatten()
            .any(|&u| hydro.is_ocean(u) && p.angle_between(hydro.lattice.dir(u).0) <= reach)
    })
}

/// Surveyed water (a hole in Natural Earth's land) within
/// [`SURVEYED_SEA_REACH_M`](timefly_core::hydrology::params::SURVEYED_SEA_REACH_M) of the pass's
/// ocean: an estuary narrower than a lattice cell that runs past [`ocean_near`]'s reach, such
/// as the Hudson beside Manhattan. The caller asks only where the ground stands less than
/// [`SURVEYED_CHANNEL_GROUND_M`](timefly_core::hydrology::coastmask::SURVEYED_CHANNEL_GROUND_M)
/// above the sea: a channel averaged with its banks, not a hill the survey and the DEM
/// disagree about. `surveyed`: whether the survey holds water at `dir` (or a harbour's water
/// is joined across it).
pub(super) fn surveyed_inlet(hydro: &EraHydrology, dir: RenderDir, surveyed: bool) -> bool {
    surveyed
        && hydro
            .lattice
            .taps(dir)
            .iter()
            .any(|&(v, _)| hydro.ocean_within_inlet_reach(v))
}

/// A PaleoDEM inlet can extend past the last marine tap of the continental pass.
pub(super) fn submerged_inlet(
    hydro: &EraHydrology,
    dir: RenderDir,
    bed_m: impl Fn(RenderDir) -> f64,
) -> bool {
    // Sample at least once per standard apron texel, independent of region or render LOD.
    let probe_spacing_m = super::APRON_SIZE_M / f64::from(super::APRON_RES - 1);
    // Only try the next ring of hydrology nodes. A dry ridge before
    // the marine cells keeps a below-sea inland basin dry.
    hydro.lattice.taps(dir).into_iter().any(|(v, _)| {
        hydro.lattice.neighbours(v).iter().flatten().any(|&u| {
            if !hydro.is_ocean(u) {
                return false;
            }
            let ocean = hydro.lattice.dir(u).0;
            let distance_m = dir.0.angle_between(ocean) * EARTH_RADIUS_M;
            let steps = (distance_m / probe_spacing_m).ceil().max(1.0) as u32;
            for k in 1..=steps {
                let d = RenderDir(
                    dir.0
                        .lerp(ocean, f64::from(k) / f64::from(steps))
                        .normalize(),
                );
                if bed_m(d) >= 0.0 {
                    return false;
                }
                if hydro.ocean_tap(d) {
                    return true;
                }
            }
            false
        })
    })
}

/// A texel's water: its level and river texel.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Water {
    pub level_m: f32,
    pub river: [u16; 4],
}

/// The module's water rule at a texel of height `h` whose ground before any river's carve is
/// `ground` (`h1`).
pub(super) fn choose_water(
    h: f32,
    ground: f32,
    sea: bool,
    lake: Option<&LakeTap>,
    hit: Option<&RiverHit>,
) -> Water {
    // Standing water, highest first (ties: the lake).
    let standing = match (lake.map(|l| l.level_m), sea) {
        (Some(l), true) if 0.0 > l => Some(0.0),
        (Some(l), _) => Some(l),
        (None, true) => Some(0.0),
        (None, false) => None,
    };
    // Past the coast a river's water is the sea's: no candidate over sea floor. Past a lake's
    // shore it is the lake's: no candidate over the lake's bed (2026-12-03: a river whose
    // coarse profile stood above a lake drew a dotted line of river water across it).
    let river = hit.filter(|r| {
        r.fade > 0.0 && !(sea && ground < 0.0) && !lake.is_some_and(|l| ground < l.level_m)
    });
    let river_wins = match (river, standing) {
        (Some(r), Some(s)) => r.level_m > s && (r.ribbon_m > 0.0 || s <= h),
        (Some(_), None) => true,
        (None, _) => false,
    };
    if river_wins {
        let r = river.expect("the river won");
        if r.backwater {
            return Water {
                level_m: r.level_m,
                river: RIVER_NONE,
            };
        }
        return Water {
            level_m: r.level_m,
            river: encode_river(r.ribbon_m, r.flow_east_mps, r.flow_north_mps, r.offset_m),
        };
    }
    // The lower of a lake and the sea is never shown where the higher stands: one level per
    // texel. The yield rule above only looks at the highest standing water.
    match standing {
        Some(level_m) => Water {
            level_m,
            river: RIVER_NONE,
        },
        None => Water {
            level_m: h - NO_WATER_DROP_M as f32,
            river: RIVER_NONE,
        },
    }
}

/// A member of a [`BoulderCluster`]: its hashes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct MemberHash {
    /// Its hashed radius as a share of the centre's (1 for the centre).
    pub share: f64,
    /// Its bearing from the centre (radians, from along the arc toward its left).
    pub angle: f64,
    /// Its distance from the centre, in spread radii (0 for the centre).
    pub spread: f64,
    /// A breaker's rise (m): how far its top stands above the cluster's deepest water.
    pub rise_m: Option<f64>,
    pub seed: u32,
}

/// A rapid's cluster of boulders, before the water they stand in is read: where its centre is
/// and its members' hashes, the centre first.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BoulderCluster {
    /// Its sub-segment's first sub-point `(river, k)`, and its rapid.
    pub river: u32,
    pub k: u32,
    pub rapid: f32,
    /// Its index `c` among its sub-segment's clusters.
    pub index: u32,
    /// Its sub-segment's ends and the arc's length (m).
    a: DVec3,
    b: DVec3,
    length_m: f64,
    /// The centre's arc parameter and across offset (m).
    t: f64,
    x: f64,
    /// How far across the arc a member may sit (m): `hw − cap`.
    reach_m: f64,
    /// The largest radius any member may take (m): `min(hw / 2, BOULDER_MAX_RADIUS_M)`.
    pub cap_m: f64,
    /// The centre's hashed radius `H` (m), within the cap.
    pub hashed_m: f64,
    pub members: Vec<MemberHash>,
}

impl BoulderCluster {
    /// The point `x` metres across its arc at `t`.
    fn at(&self, t: f64, x: f64) -> DVec3 {
        let on_arc = chord_point(self.a, self.b, t);
        let normal = self.a.cross(self.b);
        if normal.length() > 1e-15 {
            offset_point(on_arc, across(on_arc, normal.normalize()), x)
        } else {
            on_arc
        }
    }

    /// Its sub-segment's first sub-point: the origin of the lattices its rocks are checked
    /// against ([`DrawnLattices`]), shared by the sub-segment's clusters.
    pub fn origin(&self) -> DVec3 {
        self.a
    }

    /// Its centre (unit, era frame).
    pub fn centre(&self) -> DVec3 {
        self.at(self.t, self.x)
    }

    /// The radius its members spread by, with the water `centre_depth_m` deep over the centre's
    /// bed: `min(max(H, (depth + rise) / 2), cap)`, the centre's radius if that water were the
    /// cluster's deepest.
    pub fn spread_m(&self, centre_depth_m: f64) -> f64 {
        let rise = self.members[0].rise_m.unwrap_or(0.0);
        self.hashed_m
            .max((centre_depth_m.max(0.0) + rise) / 2.0)
            .min(self.cap_m)
    }

    /// Its members' directions, the members spread by `spread_m`: member `m ≥ 1` at its bearing
    /// and `spread × spread_m` from the centre (metres along and across the arc), clamped back
    /// into `t ∈ [0, 1]` and `|x| ≤ hw − cap`, which only brings it closer.
    pub fn member_dirs(&self, spread_m: f64) -> Vec<DVec3> {
        self.members
            .iter()
            .map(|m| {
                if m.spread == 0.0 {
                    return self.centre();
                }
                let rho = m.spread * spread_m;
                let t = if self.length_m > 0.0 {
                    (self.t + rho * m.angle.cos() / self.length_m).clamp(0.0, 1.0)
                } else {
                    self.t
                };
                let x = (self.x + rho * m.angle.sin()).clamp(-self.reach_m, self.reach_m);
                self.at(t, x)
            })
            .collect()
    }
}

const BOULDER_COUNT_SALT: u32 = 0x5BD1_E995;
const BOULDER_ALONG_SALT: u32 = 0x1B87_3593;
const BOULDER_ACROSS_SALT: u32 = 0xCC9E_2D51;
const BOULDER_RADIUS_SALT: u32 = 0xE654_6B64;
const BOULDER_SEED_SALT: u32 = 0x9E37_79B1;
const BOULDER_ANGLE_SALT: u32 = 0x85EB_CA6B;
const BOULDER_SPREAD_SALT: u32 = 0xC2B2_AE35;
const BOULDER_SHARE_SALT: u32 = 0x27D4_EB2F;
const BOULDER_BREAK_SALT: u32 = 0x1656_67B1;
const BOULDER_KEEP_SALT: u32 = 0xD3A2_646C;
const BOULDER_MEMBERS_SALT: u32 = 0x2C1B_3C6D;

/// Whether cluster `c` of the sub-segment from sub-point `(river, k)` is kept: its hash falls
/// under [`BOULDER_KEEP_FRACTION`]. A function of the cluster alone, so every region that holds
/// it keeps it, whole, or drops it.
pub(super) fn cluster_kept(river: u32, k: u32, c: u32) -> bool {
    fraction(hash3([river as i32, k as i32, c as i32], BOULDER_KEEP_SALT)) < BOULDER_KEEP_FRACTION
}

/// The guard on a region's boulders: keeps the first `cap`, returning how many it dropped.
pub(super) fn cap_boulders(boulders: &mut Vec<Boulder>, cap: usize) -> u32 {
    let dropped = boulders.len().saturating_sub(cap);
    boulders.truncate(cap);
    u32::try_from(dropped).unwrap_or(u32::MAX)
}

fn fraction(h: u32) -> f64 {
    f64::from(h) / 4_294_967_296.0
}

fn lerp(range: [f64; 2], f: f64) -> f64 {
    range[0] + (range[1] - range[0]) * f
}

/// The boulder clusters of every rapid sub-segment that could put a boulder inside the square
/// `|x|, |z| ≤ half_m` of `basis` (the centre within the square widened by the cluster's
/// reach and the channel's half-width, as far as the drawn-water fitting can move a rock), in
/// sub-segment order.
///
/// A sub-segment from sub-point `a = (river, k)` with `rapid > 0`, `L` long and `w = 2 hw` wide,
/// holds `floor(rapid × L × w / BOULDER_CLUSTER_AREA_M2 + h0)` clusters (at most
/// [`BOULDER_CLUSTERS_PER_SUBPOINT_MAX`]), `h0` the hash fraction of `(river, k)` (Task 11c fix
/// round 4: a cluster every 30–60 m along a 100–150 m full rapid, fewer on narrow ones). Every
/// value below is a hash of `(river, k, c)` for cluster `c` or of `(river, k, 6c + m)` for its
/// member `m`. With `cap = min(hw / 2, BOULDER_MAX_RADIUS_M)`:
///
/// - **Its members**: `n = max(1, floor(rapid × lerp([2, 6), u)))` (2–5 at `rapid` 1,
///   [`BOULDER_CLUSTER_MEMBERS`]).
/// - **The centre** (member 0) sits at arc parameter `t = u` and `x = c × (hw − cap)` across
///   the arc (`c` in [−1, 1]), its hashed radius `H = min(lerp(BOULDER_RADIUS_M, r), cap)`.
/// - **Member `m ≥ 1`**: hashed radius `lerp(BOULDER_MEMBER_SHARE, s) × H`, a bearing, and a
///   spread `lerp([1.1, BOULDER_CLUSTER_REACH], e)` (in spread radii, [`BoulderCluster::spread_m`]).
/// - **The breakers**: the first `ceil(n × rapid × BOULDER_BREAK_SHARE)` members, the centre
///   first, rise [`BOULDER_BREAK_M`]`[1]` (the centre) or `lerp(BOULDER_BREAK_M, b)` above the
///   water.
///
/// Only the clusters [`cluster_kept`] keeps are listed (Task 11c fix round 1), whole.
pub(super) fn boulder_clusters(
    rivers: &RegionRivers,
    basis: &FrameBasis,
    half_m: f64,
) -> Vec<BoulderCluster> {
    let mut out = Vec::new();
    for (a, b) in rivers.sub_segments() {
        if a.rapid <= 0.0 {
            continue;
        }
        let (river, k) = (a.river as i32, a.k as i32);
        let hw = f64::from(a.half_width_m);
        let length_m = a.dir.angle_between(b.dir) * EARTH_RADIUS_M;
        let rapid = f64::from(a.rapid);
        let clusters = subsegment_clusters(a, b) as i32;
        let cap = (hw / 2.0).min(BOULDER_MAX_RADIUS_M);
        let size = BOULDER_CLUSTER_MAX as i32;
        for cluster in 0..clusters {
            if !cluster_kept(a.river, a.k, cluster as u32) {
                continue;
            }
            let cell = [river, k, cluster];
            let [lo, hi] = BOULDER_CLUSTER_MEMBERS.map(f64::from);
            let hashed = lerp([lo, hi + 1.0], fraction(hash3(cell, BOULDER_MEMBERS_SALT)));
            let n = ((rapid * hashed).floor() as i32).clamp(1, size);
            let breakers = (f64::from(n) * rapid * BOULDER_BREAK_SHARE).ceil() as i32;
            let members = (0..n)
                .map(|m| {
                    let cell = [river, k, cluster * size + m];
                    let rise_m = (m < breakers).then(|| {
                        if m == 0 {
                            BOULDER_BREAK_M[1]
                        } else {
                            lerp(BOULDER_BREAK_M, fraction(hash3(cell, BOULDER_BREAK_SALT)))
                        }
                    });
                    let seed = hash3(cell, BOULDER_SEED_SALT);
                    if m == 0 {
                        MemberHash {
                            share: 1.0,
                            angle: 0.0,
                            spread: 0.0,
                            rise_m,
                            seed,
                        }
                    } else {
                        MemberHash {
                            share: lerp(
                                BOULDER_MEMBER_SHARE,
                                fraction(hash3(cell, BOULDER_SHARE_SALT)),
                            ),
                            angle: std::f64::consts::TAU
                                * fraction(hash3(cell, BOULDER_ANGLE_SALT)),
                            spread: lerp(
                                [1.1, BOULDER_CLUSTER_REACH],
                                fraction(hash3(cell, BOULDER_SPREAD_SALT)),
                            ),
                            rise_m,
                            seed,
                        }
                    }
                })
                .collect();
            let c = BoulderCluster {
                river: a.river,
                k: a.k,
                rapid: a.rapid,
                index: cluster as u32,
                a: a.dir,
                b: b.dir,
                length_m,
                t: fraction(hash3(cell, BOULDER_ALONG_SALT)),
                x: (2.0 * fraction(hash3(cell, BOULDER_ACROSS_SALT)) - 1.0) * (hw - cap),
                reach_m: hw - cap,
                cap_m: cap,
                hashed_m: lerp(BOULDER_RADIUS_M, fraction(hash3(cell, BOULDER_RADIUS_SALT)))
                    .min(cap),
                members,
            };
            // A member lies within the reach of the centre, and fitting moves it at most to the
            // centreline.
            let margin = BOULDER_CLUSTER_REACH * cap + hw + 1.0;
            let near = basis
                .dir_to_local(RenderDir(c.centre()))
                .is_some_and(|(x, z)| x.abs().max(z.abs()) <= half_m + margin);
            if near {
                out.push(c);
            }
        }
    }
    out
}

/// How many clusters (before thinning) the sub-segment from `a` to `b` holds:
/// `floor(rapid × L × 2 hw / BOULDER_CLUSTER_AREA_M2 + h0)`, at most
/// [`BOULDER_CLUSTERS_PER_SUBPOINT_MAX`] ([`boulder_clusters`]).
pub(super) fn subsegment_clusters(a: &SubPoint, b: &SubPoint) -> u32 {
    if a.rapid <= 0.0 {
        return 0;
    }
    let h0 = fraction(hash3([a.river as i32, a.k as i32, -1], BOULDER_COUNT_SALT));
    let length_m = a.dir.angle_between(b.dir) * EARTH_RADIUS_M;
    let area = length_m * 2.0 * f64::from(a.half_width_m);
    (f64::from(a.rapid) * area / BOULDER_CLUSTER_AREA_M2 + h0)
        .floor()
        .min(f64::from(BOULDER_CLUSTERS_PER_SUBPOINT_MAX)) as u32
}

/// What a boulder stands on: the bed's height, the water's level and its river texel there.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct BoulderBed {
    pub base_m: f32,
    pub level_m: f32,
    pub river: [u16; 4],
}

impl BoulderBed {
    /// The water's depth over the bed (m), at least 0.
    pub fn depth_m(&self) -> f64 {
        (f64::from(self.level_m) - f64::from(self.base_m)).max(0.0)
    }
}

/// The boulders of `cluster`, its members spread by `spread_m` to `dirs` and standing on `beds`
/// (all in member order). With `D` the deepest water over any member's bed, the centre's
/// radius is `R = min(max(spread_m, (D + rise) / 2), cap)`; a member's is `min(share × H, R)`,
/// or for a breaker `min(max(that, (D + rise) / 2), R)`. So the centre is the largest, every
/// member lies within [`BOULDER_CLUSTER_REACH`] × `R` of it and wholly in the channel, and the
/// breakers' tops stand above the water wherever the cap allows (water up to `2 × cap − rise`
/// deep).
pub(super) fn size_cluster(
    cluster: &BoulderCluster,
    spread_m: f64,
    dirs: &[DVec3],
    beds: &[BoulderBed],
) -> Vec<Boulder> {
    assert!(cluster.members.len() == dirs.len() && dirs.len() == beds.len());
    let depth = beds.iter().map(BoulderBed::depth_m).fold(0.0f64, f64::max);
    let breaking = |rise: Option<f64>| rise.map_or(0.0, |r| (depth + r) / 2.0);
    let big = spread_m
        .max(breaking(cluster.members[0].rise_m))
        .min(cluster.cap_m);
    cluster
        .members
        .iter()
        .zip(dirs.iter().zip(beds))
        .enumerate()
        .map(|(i, (m, (&dir, bed)))| {
            let radius = if i == 0 {
                big
            } else {
                (m.share * cluster.hashed_m)
                    .max(breaking(m.rise_m))
                    .min(big)
            };
            boulder(dir, radius as f32, m.seed, bed)
        })
        .collect()
}

/// The texel lattices a cluster's rocks are checked against (Task 11c fix round 2): the drawn
/// water is the region's own texels bilinearly blended, and no two regions share a lattice, so
/// a rock is kept only where every one of these draws water over it. Each is a turn of the
/// lattice (degrees; it repeats every 90°) and its phase (fractions of a texel east and south),
/// spread so a rock near a bank meets a cell's corners from several sides. Fix round 4: they
/// are laid out about the sub-segment's first sub-point ([`DrawnLattices`]), not each
/// cluster's centre, so a rock's phase in each is its own and the sub-segment's clusters share
/// their texels.
pub(super) const DRAWN_LATTICES: [(f64, f64, f64); 16] = [
    (0.0, 0.15, 0.35),
    (0.0, 0.4, 0.85),
    (0.0, 0.65, 0.1),
    (0.0, 0.9, 0.6),
    (22.5, 0.4, 0.85),
    (22.5, 0.65, 0.1),
    (22.5, 0.9, 0.6),
    (22.5, 0.15, 0.35),
    (45.0, 0.65, 0.1),
    (45.0, 0.9, 0.6),
    (45.0, 0.15, 0.35),
    (45.0, 0.4, 0.85),
    (67.5, 0.9, 0.6),
    (67.5, 0.15, 0.35),
    (67.5, 0.4, 0.85),
    (67.5, 0.65, 0.1),
];

/// The texels [`DrawnLattices`] has read, by lattice, row and column, for one sub-segment
/// (`key`): the generator keeps it from one cluster to the next of the same sub-segment, so
/// each texel is read once. A cache of pure reads: what is in it never changes a result. Rows
/// and columns within [`DRAWN_CACHE_REACH`] of the origin sit in a flat array, stamped with the
/// sub-segment they were read for (hashing every lookup, or clearing the array for each
/// sub-segment, cost more than the reads it saved), the rest in a map.
#[derive(Debug)]
pub(super) struct DrawnCache {
    pub key: Option<(u32, u32)>,
    /// Which sub-segment this is (the array's entries of any other are stale).
    stamp: u32,
    near: Vec<(u32, TapTexel)>,
    far: std::collections::HashMap<(u8, i64, i64), TapTexel>,
}

/// [`DrawnCache`]'s array holds rows and columns `−this..this` about the origin.
const DRAWN_CACHE_REACH: i64 = 8;
const DRAWN_CACHE_SIDE: usize = 2 * DRAWN_CACHE_REACH as usize;

impl Default for DrawnCache {
    fn default() -> Self {
        let empty = TapTexel::new(0.0, 0.0, RIVER_NONE);
        DrawnCache {
            key: None,
            stamp: 0,
            near: vec![(0, empty); DRAWN_LATTICES.len() * DRAWN_CACHE_SIDE * DRAWN_CACHE_SIDE],
            far: Default::default(),
        }
    }
}

impl DrawnCache {
    /// Starts on sub-segment `key`, dropping another's texels.
    pub fn start(&mut self, key: (u32, u32)) {
        if self.key != Some(key) {
            self.key = Some(key);
            self.stamp = self.stamp.wrapping_add(1);
            if self.stamp == 0 {
                // Wrapped: entries stamped long ago could pass for this one's.
                self.near.iter_mut().for_each(|e| e.0 = u32::MAX);
                self.stamp = 1;
            }
            self.far.clear();
        }
    }

    /// The array slot of lattice `k`'s texel `(i, j)`, if it is near the origin.
    fn slot(k: usize, i: i64, j: i64) -> Option<usize> {
        let r = DRAWN_CACHE_REACH;
        ((-r..r).contains(&i) && (-r..r).contains(&j)).then(|| {
            let side = DRAWN_CACHE_SIDE;
            (k * side + (i + r) as usize) * side + (j + r) as usize
        })
    }

    fn get(&self, k: usize, i: i64, j: i64) -> Option<TapTexel> {
        match Self::slot(k, i, j) {
            Some(n) => {
                let (stamp, t) = self.near[n];
                (stamp == self.stamp && self.key.is_some()).then_some(t)
            }
            None => self.far.get(&(k as u8, i, j)).copied(),
        }
    }

    fn insert(&mut self, k: usize, i: i64, j: i64, t: TapTexel) {
        match Self::slot(k, i, j) {
            Some(n) => self.near[n] = (self.stamp, t),
            None => {
                self.far.insert((k as u8, i, j), t);
            }
        }
    }
}

/// The [`DRAWN_LATTICES`] about a sub-segment's first sub-point `origin` (fix round 4), texels
/// `texel_m` apart, each texel read through `bed` (the generator's own texel rule) when first
/// needed. Points are metres east and south of `origin` in its tangent plane. Every lattice
/// extends as far as it is read, so a point anywhere reads its own cell's four texels (round 2's
/// emulation built one 2 × 2 cell about each cluster's centre and clamped points beyond it to
/// the cell's edge, Important 1 of the rounds 2–3 re-review).
pub(super) struct DrawnLattices<'a> {
    origin: DVec3,
    east: DVec3,
    north: DVec3,
    texel_m: f64,
    bed: &'a dyn Fn(DVec3) -> BoulderBed,
    cache: &'a mut DrawnCache,
}

impl<'a> DrawnLattices<'a> {
    pub fn new(
        origin: DVec3,
        texel_m: f64,
        bed: &'a dyn Fn(DVec3) -> BoulderBed,
        cache: &'a mut DrawnCache,
    ) -> Self {
        let (north, east) = RegionFrame {
            center: RenderDir(origin),
        }
        .north_east();
        DrawnLattices {
            origin,
            east,
            north,
            texel_m,
            bed,
            cache,
        }
    }

    /// The bed under `dir`.
    pub fn bed(&self, dir: DVec3) -> BoulderBed {
        (self.bed)(dir)
    }

    /// `dir` in metres east and south of the origin.
    pub fn tangent(&self, dir: DVec3) -> DVec2 {
        let v = (dir - self.origin) * EARTH_RADIUS_M;
        DVec2::new(v.dot(self.east), -v.dot(self.north))
    }

    /// The direction `p` metres east and south of the origin.
    pub fn dir_of(&self, p: DVec2) -> DVec3 {
        (self.origin + (self.east * p.x - self.north * p.y) / EARTH_RADIUS_M).normalize()
    }

    /// Lattice `k`'s texel at row `i`, column `j`.
    fn texel(&mut self, k: usize, i: i64, j: i64) -> TapTexel {
        if let Some(t) = self.cache.get(k, i, j) {
            return t;
        }
        let (deg, a, b) = DRAWN_LATTICES[k];
        let (sn, c) = deg.to_radians().sin_cos();
        let (x, z) = ((j as f64 + a) * self.texel_m, (i as f64 + b) * self.texel_m);
        let dir = self.dir_of(DVec2::new(x * c - z * sn, x * sn + z * c));
        let bed = (self.bed)(dir);
        let t = TapTexel::new(bed.base_m, bed.level_m, bed.river);
        self.cache.insert(k, i, j, t);
        t
    }

    /// The water lattice `k` draws at `p` (m east and south of the origin): its cell's four
    /// texels blended exactly as a region blends its own ([`water_from_taps`]).
    pub fn sample(&mut self, k: usize, p: DVec2) -> WaterSample {
        let (deg, a, b) = DRAWN_LATTICES[k];
        let (sn, c) = deg.to_radians().sin_cos();
        let (x, z) = (p.x * c + p.y * sn, -p.x * sn + p.y * c);
        let (u, v) = (x / self.texel_m - a, z / self.texel_m - b);
        let (c0, r0) = (u.floor(), v.floor());
        let (fu, fv) = ((u - c0) as f32, (v - r0) as f32);
        let (c0, r0) = (c0 as i64, r0 as i64);
        let taps = [
            self.texel(k, r0, c0),
            self.texel(k, r0, c0 + 1),
            self.texel(k, r0 + 1, c0),
            self.texel(k, r0 + 1, c0 + 1),
        ];
        water_from_taps(&taps, fu, fv, self.texel_m)
    }

    /// Whether every lattice draws water at `p`: if so, the least ribbon less
    /// [`DRAWN_SPREAD_FACTOR`](timefly_core::terrain::drawn::DRAWN_SPREAD_FACTOR) times their
    /// disagreement (where the lattices disagree, a region's own may draw the bank farther in).
    /// It stops at the first dry lattice.
    pub fn held(&mut self, p: DVec2) -> Option<f64> {
        use timefly_core::terrain::drawn::DRAWN_SPREAD_FACTOR;
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for k in 0..DRAWN_LATTICES.len() {
            let w = self.sample(k, p);
            if !(w.thickness_m > 0.0 && w.ribbon_m >= 0.0) {
                return None;
            }
            lo = lo.min(f64::from(w.ribbon_m));
            hi = hi.max(f64::from(w.ribbon_m));
        }
        Some(lo - DRAWN_SPREAD_FACTOR * (hi - lo))
    }

    /// Whether a rock of radius `r` fits at `p`: every lattice holds its centre with a ribbon
    /// of `r` plus [`DRAWN_ROCK_MARGIN_M`](timefly_core::terrain::drawn::DRAWN_ROCK_MARGIN_M), and
    /// draws water a radius out on all four sides.
    pub fn fits(&mut self, p: DVec2, r: f64) -> bool {
        use timefly_core::terrain::drawn::DRAWN_ROCK_MARGIN_M;
        self.held(p)
            .is_some_and(|ribbon| ribbon >= r + DRAWN_ROCK_MARGIN_M)
            && [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
                .iter()
                .all(|&(de, ds)| self.held(p + DVec2::new(de, ds)).is_some())
    }
}

/// A rock that the drawn water doesn't hold where it was sized is moved toward its channel's
/// centreline by these shares of its distance from it, the least first...
pub(super) const FIT_MOVES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
/// ...and, failing every move, shrunk by these shares of its radius, the least first, down to
/// [`FIT_MIN_RADIUS_M`] (Task 11c fix round 3).
pub(super) const FIT_SHRINKS: [f64; 6] = [1.0, 0.8, 0.65, 0.5, 0.35, 0.2];
/// The smallest a fitted rock may be (m): Task 6's least radius. A rock that doesn't fit at it
/// is dropped.
pub(super) const FIT_MIN_RADIUS_M: f64 = 0.4;

/// The boulders of `cluster`, as `sized` (its members' boulders and beds, in member order),
/// fitted to the water every one of `lattices` draws, each marked `collar` where it is a foam
/// site whose collar's footprint they all draw wet.
///
/// A rock fits where [`DrawnLattices::fits`] says so. One that doesn't fit where it was sized is
/// tried at [`FIT_SHRINKS`] of its radius (the largest first, not below [`FIT_MIN_RADIUS_M`]),
/// each at [`FIT_MOVES`] of the way across to its channel's centreline (the least first, so a
/// move is always tried before a shrink; across is square to its flow, its distance from the
/// centreline its river texel's offset); the rock is dropped only if none fits (fix round 3).
/// Where it lands it is re-seated on the bed `lattices` reads there.
///
/// A breaker (a member with a rise, fix round 4, Important 2 of the rounds 2–3 re-review) must
/// still break where it lands: a try whose re-seated top stands under the water is grown to
/// break there (`(depth + rise) / 2`, within the cluster's cap) if that still fits, and passed
/// over otherwise. Only if no try breaks is the first that fits kept, under the water.
///
/// Every foam site where it lands gets a collar: a breaker with a flow the full wake of its
/// speed ([`collar_wake_radii`]), a rock under the water (a boil) none. Fix round 5: the collar
/// shader clips its foam at the region's own drawn water, so a collar's footprint is no longer
/// held to the emulated lattices (round 4 shortened or dropped the wakes near banks). A pure
/// function of the pass and the directions, so overlapping regions keep the same rocks.
///
/// [`collar_wake_radii`]: timefly_core::terrain::drawn::collar_wake_radii
pub(super) fn hold_in_drawn_water(
    lattices: &mut DrawnLattices,
    cluster: &BoulderCluster,
    sized: Vec<(Boulder, BoulderBed)>,
) -> Vec<Boulder> {
    assert_eq!(sized.len(), cluster.members.len());
    sized
        .into_iter()
        .zip(&cluster.members)
        .filter_map(|((b, b_bed), m)| fit_rock(lattices, cluster.cap_m, b, b_bed, m.rise_m))
        .collect()
}

/// One rock of [`hold_in_drawn_water`]: fitted, re-seated and given its collar, or `None`.
pub(super) fn fit_rock(
    lattices: &mut DrawnLattices,
    cap_m: f64,
    b: Boulder,
    b_bed: BoulderBed,
    rise_m: Option<f64>,
) -> Option<Boulder> {
    use timefly_core::terrain::drawn::collar_wake_radii;
    let p0 = lattices.tangent(b.dir);
    let r = f64::from(b.radius_m);
    // Toward the centreline: square to the flow, the offset's sign saying which side (positive
    // on the left of travel). No flow: it can only shrink.
    let [_, fe, fnorth, offset] = decode_river(b_bed.river);
    let flow = DVec2::new(f64::from(fe), -f64::from(fnorth)).try_normalize();
    // Left of travel, in (east, south): the flow turned a quarter anticlockwise seen from above,
    // which is (−south, east) in these axes.
    let to_centre = flow.map(|f| DVec2::new(f.y, -f.x) * -f64::from(offset));
    let breaks = |bed: &BoulderBed, radius: f64| bed.base_m + 2.0 * radius as f32 > bed.level_m;
    let mut first_fit: Option<(DVec2, f64, BoulderBed)> = None;
    let mut chosen = None;
    'tries: for rr in FIT_SHRINKS
        .iter()
        .map(|k| r * k)
        .filter(|&rr| rr >= FIT_MIN_RADIUS_M.min(r))
    {
        for &m in FIT_MOVES
            .iter()
            .filter(|&&m| m == 0.0 || to_centre.is_some())
        {
            let p = p0 + to_centre.unwrap_or_default() * m;
            if !lattices.fits(p, rr) {
                continue;
            }
            let landing = if p == p0 {
                b_bed
            } else {
                lattices.bed(lattices.dir_of(p))
            };
            let Some(rise) = rise_m else {
                chosen = Some((p, rr, landing));
                break 'tries;
            };
            if breaks(&landing, rr) {
                chosen = Some((p, rr, landing));
                break 'tries;
            }
            let need = (landing.depth_m() + rise) / 2.0;
            if need > rr && need <= cap_m && lattices.fits(p, need) && breaks(&landing, need) {
                chosen = Some((p, need, landing));
                break 'tries;
            }
            first_fit.get_or_insert((p, rr, landing));
        }
    }
    let (p, rr, landing) = chosen.or(first_fit)?;
    let fitted = if p == p0 && rr == r {
        b
    } else {
        let dir = if p == p0 { b.dir } else { lattices.dir_of(p) };
        boulder(dir, rr as f32, b.seed, &landing)
    };
    let mut out = Boulder {
        collar: false,
        wake_radii: 0.0,
        ..fitted
    };
    if fitted.foam_site().is_some() {
        let speed = fitted.flow_mps[0].hypot(fitted.flow_mps[1]);
        out.collar = true;
        if fitted.top_m() > fitted.level_m && speed > 1e-6 {
            out.wake_radii = collar_wake_radii(speed) as f32;
        }
    }
    Some(out)
}

/// A boulder at `dir` of radius `radius_m` on `bed`.
pub(super) fn boulder(dir: DVec3, radius_m: f32, seed: u32, bed: &BoulderBed) -> Boulder {
    let wet = ((bed.level_m - bed.base_m) / (2.0 * radius_m)).clamp(0.0, 1.0);
    let [_, east, north, _] = decode_river(bed.river);
    Boulder {
        dir,
        base_m: bed.base_m,
        radius_m,
        seed,
        wet: if wet.is_nan() { 0.0 } else { wet },
        level_m: bed.level_m,
        flow_mps: [east, north],
        collar: false,
        wake_radii: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::CalendarYear;
    const TODAY: timefly_core::deep_time::CalendarYear =
        timefly_core::hydrology::coastmask::TODAY_CE;
    use timefly_core::hydrology::params::RIBBON_NONE_M;

    /// Each lake at its planned level.
    fn planned(hydro: &EraHydrology) -> impl Fn(u16) -> Option<f32> + '_ {
        |l| Some(hydro.lakes[l as usize].level_m)
    }

    fn tap(level_m: f32, kind: LakeKind, shore_steps: f32) -> LakeTap {
        LakeTap {
            lake: 0,
            level_m,
            kind,
            shore_steps,
        }
    }

    fn hit(level_m: f32, ribbon_m: f32, fade: f32) -> RiverHit {
        RiverHit {
            level_m,
            ribbon_m,
            flow_east_mps: 1.5,
            flow_north_mps: -0.25,
            fade,
            half_width_m: 11.0,
            offset_m: 11.0 - ribbon_m,
            backwater: false,
        }
    }

    /// Near a cube corner two of the nodes around a texel can be one node: the local spacing
    /// there must not be 0 (the bench's coarse lattices overflowed the search's bounds).
    #[test]
    fn a_lake_spreads_at_every_cube_corner() {
        use timefly_core::cube::{CubeFace, face_coords_dir};
        use timefly_core::hydrology::{CubeLattice, Lake};
        use timefly_core::testkit::river_hydro;
        let lattice = CubeLattice { n: 8 };
        let last = lattice.n - 1;
        for face in CubeFace::ALL {
            for (c, r) in [(0, 0), (last, 0), (0, last), (last, last)] {
                let lake = Lake {
                    level_m: 100.0,
                    spill_m: 100.0,
                    kind: LakeKind::Open,
                    inflow_m3s: 10.0,
                    evaporation_m3s: 1.0,
                    outflow_m3s: 9.0,
                    area_km2: 100.0,
                    exit: lattice.node(face, c, r),
                    surplus_m3s: 0.0,
                };
                let hydro = river_hydro(lattice, &[], vec![lake])
                    .with_lake_nodes(&[(lattice.node(face, c, r), 0)]);
                // Texels on a grid over the corner's quarter of the face, the corner included.
                for a in 0..=8 {
                    for b in 0..=8 {
                        let s = if c == 0 { -1.0 } else { 1.0 } * (1.0 - f64::from(a) * 0.01);
                        let t = if r == 0 { -1.0 } else { 1.0 } * (1.0 - f64::from(b) * 0.01);
                        let spread = lake_spread(
                            &hydro,
                            face_coords_dir(face, s, t),
                            0.0,
                            293.0,
                            planned(&hydro),
                        );
                        assert!(
                            matches!(spread, Spread::Lake(_)),
                            "{face:?} corner ({c}, {r}) at ({s}, {t})"
                        );
                    }
                }
            }
        }
    }

    /// One lake node at a face's centre (n = 180, the deep lattice): its reach is the square
    /// of the four cells around it. Past the square's east side the water spreads over lower
    /// ground for `LAKE_SPREAD_SPACINGS` of a spacing, is dammed for `LAKE_EDGE_TEXELS` texels
    /// beyond, and stops there; ground above the level stays dry at any distance.
    #[test]
    fn a_lake_spreads_past_its_reach_then_is_dammed() {
        use timefly_core::cube::{CubeFace, face_coords_dir};
        use timefly_core::hydrology::{CubeLattice, Lake};
        use timefly_core::testkit::river_hydro;
        let lattice = CubeLattice { n: 180 };
        let (face, i) = (CubeFace::PosZ, 90u32);
        let lake = Lake {
            level_m: 100.0,
            spill_m: 100.0,
            kind: LakeKind::Open,
            inflow_m3s: 10.0,
            evaporation_m3s: 1.0,
            outflow_m3s: 9.0,
            area_km2: 100.0,
            exit: lattice.node(face, i, i),
            surplus_m3s: 0.0,
        };
        let hydro =
            river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&[(lattice.node(face, i, i), 0)]);
        // A point `east` lattice steps east of the node, in its row.
        let at = |east: f64| {
            let n = f64::from(lattice.n);
            let s = (f64::from(i) + east + 0.5) / n * 2.0 - 1.0;
            let t = (f64::from(i) + 0.5) / n * 2.0 - 1.0;
            face_coords_dir(face, s, t)
        };
        let step_m = lattice
            .dir(lattice.node(face, i, i))
            .0
            .angle_between(lattice.dir(lattice.node(face, i + 1, i)).0)
            * EARTH_RADIUS_M;
        let texel_m = 293.0;
        let spread_m = LAKE_SPREAD_SPACINGS * lattice.mean_spacing_m();
        let past = |m: f64| at(1.0 + m / step_m);
        assert!(hydro.lake_tap(past(-100.0)).is_some() && hydro.lake_tap(past(100.0)).is_none());
        let kind = |m: f64, h: f64| match lake_spread(&hydro, past(m), h, texel_m, planned(&hydro))
        {
            Spread::Dry => "dry",
            Spread::Lake(t) => {
                assert_eq!((t.lake, t.level_m, t.shore_steps), (0, 100.0, 0.0));
                "lake"
            }
            Spread::Dam(_) => "dam",
        };
        for (m, want) in [
            (100.0, "lake"),
            (0.5 * spread_m, "lake"),
            (spread_m - 50.0, "lake"),
            (spread_m + 50.0, "dam"),
            (spread_m + LAKE_EDGE_TEXELS * texel_m - 50.0, "dam"),
            (spread_m + LAKE_EDGE_TEXELS * texel_m + 50.0, "dry"),
        ] {
            assert_eq!(kind(m, 90.0), want, "{m} m past the reach");
            assert_eq!(
                kind(m, 100.5),
                "dry",
                "{m} m past the reach, above the level"
            );
        }
    }

    #[test]
    fn a_reservoirs_surveyed_shore_raises_its_land_and_deepens_its_water() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let nasser = tap(171.0, LakeKind::Data, 2.0);
        // Abu Simbel's new site, on a promontory ETOPO drowns: dry ground over the lake.
        let site = at(22.337467, 31.625537);
        let h = reservoir_shore_m(site, 165.0, 120.0, &nasser, TODAY);
        assert!(h >= 171.0 + RESERVOIR_SHORE_RISE_M + 2.0, "{h}");
        assert!(
            h <= 171.0 + RESERVOIR_SHORE_RISE_M + RESERVOIR_SHORE_MAX_M,
            "{h}"
        );
        assert_eq!(reservoir_shore_m(site, 190.0, 120.0, &nasser, TODAY), 190.0);
        // A few hundred metres out: water over ground ETOPO holds above the lake.
        let out = at(22.337467 - 12.0 / 3600.0, 31.625537 + 15.0 / 3600.0);
        let h = reservoir_shore_m(out, 175.0, 175.0, &nasser, TODAY);
        assert!(h < 171.0 - 1.0 - 10.0, "{h}");
        assert_eq!(reservoir_shore_m(out, 175.0, 150.0, &nasser, TODAY), 150.0);
        // Another lake's level, or no box: the bed stands.
        let other = tap(120.0, LakeKind::Data, 2.0);
        assert_eq!(reservoir_shore_m(site, 165.0, 118.0, &other, TODAY), 118.0);
        assert_eq!(
            reservoir_shore_m(at(22.3, 33.0), 165.0, 120.0, &nasser, TODAY),
            120.0
        );
    }

    /// Inside a reservoir's shore box its surveyed water takes the nearby lake at the box's
    /// level, wherever the lattice's reach ends; its land, another level and other ground none.
    #[test]
    fn a_reservoirs_surveyed_water_takes_its_lake_past_the_reach() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::hydrology::{CubeLattice, Lake};
        use timefly_core::testkit::river_hydro;
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let lattice = CubeLattice { n: 180 };
        let behind_the_dam = at(23.96, 32.876);
        let node = lattice.nearest(behind_the_dam);
        let hydro_at = |level_m: f32| {
            let lake = Lake {
                level_m,
                spill_m: level_m,
                kind: LakeKind::Data,
                inflow_m3s: 10.0,
                evaporation_m3s: 1.0,
                outflow_m3s: 9.0,
                area_km2: 100.0,
                exit: node,
                surplus_m3s: 0.0,
            };
            river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&[(node, 0)])
        };
        let nasser = hydro_at(171.0);
        let tap = reservoir_water(&nasser, behind_the_dam, planned(&nasser), TODAY).unwrap();
        assert_eq!((tap.lake, tap.level_m, tap.shore_steps), (0, 171.0, 0.0));
        // The crest's land, a lake at another level, and ground off every box.
        assert!(reservoir_water(&nasser, at(23.9709, 32.876), planned(&nasser), TODAY).is_none());
        let other = hydro_at(120.0);
        assert!(reservoir_water(&other, behind_the_dam, planned(&other), TODAY).is_none());
        assert!(reservoir_water(&nasser, at(23.5, 32.876), planned(&nasser), TODAY).is_none());
    }

    /// A gorge reservoir's nodes can lie far past the reach: Three Gorges' 3′ cells miss the
    /// gorge above the dam. Its box's surveyed water takes the lake on the reservoir's own
    /// nodes however far; the tailrace below the dam, and a lake at the level elsewhere, none.
    #[test]
    fn a_reservoirs_surveyed_water_takes_its_own_lake_however_far() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::hydrology::lakemap::shipped_reservoir_lakes;
        use timefly_core::hydrology::params::HYDRO_RECENT_N;
        use timefly_core::hydrology::{CubeLattice, Lake};
        use timefly_core::testkit::river_hydro;
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let lattice = CubeLattice { n: HYDRO_RECENT_N };
        let gorges = shipped_reservoir_lakes()
            .lakes()
            .iter()
            .position(|l| l.gdw_id == 316)
            .expect("Three Gorges is listed") as u16
            + 1;
        let nodes = shipped_outline_nodes(lattice, gorges);
        assert!(!nodes.is_empty());
        let behind_the_dam = at(30.835, 110.985);
        let nearest_m = nodes
            .iter()
            .map(|&v| lattice.dir(v).0.angle_between(behind_the_dam.0) * EARTH_RADIUS_M)
            .fold(f64::INFINITY, f64::min);
        assert!(
            nearest_m > 2.0 * RESERVOIR_WATER_REACH_SPACINGS * lattice.mean_spacing_m(),
            "{nearest_m}"
        );
        let hydro_on = |node: u32| {
            let lake = Lake {
                level_m: 157.5,
                spill_m: 157.5,
                kind: LakeKind::Data,
                inflow_m3s: 10.0,
                evaporation_m3s: 1.0,
                outflow_m3s: 9.0,
                area_km2: 1000.0,
                exit: node,
                surplus_m3s: 0.0,
            };
            river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&[(node, 0)])
        };
        let gorge = hydro_on(nodes[nodes.len() / 2]);
        let tap = reservoir_water(&gorge, behind_the_dam, planned(&gorge), TODAY).unwrap();
        assert_eq!((tap.lake, tap.level_m, tap.shore_steps), (0, 157.5, 0.0));
        // The tailrace below the dam stands at the river's level: land in the survey.
        assert!(reservoir_water(&gorge, at(30.8195, 111.009), planned(&gorge), TODAY).is_none());
        let elsewhere = hydro_on(lattice.nearest(at(25.0, 100.0)));
        assert!(reservoir_water(&elsewhere, behind_the_dam, planned(&elsewhere), TODAY).is_none());
    }

    /// A natural lake's shore box takes the lake's tap over its surveyed water however far the
    /// lake's own cells lie: the St Lawrence's channels below Lake Ontario's last 3′ cells.
    /// Toronto's box follows the year: Hanlan's Lagoon is the lake's in 1929, the airport's
    /// ground in 1991.
    #[test]
    fn a_lakes_shore_box_takes_its_lake_over_its_channels_by_the_year() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::hydrology::params::HYDRO_RECENT_N;
        use timefly_core::hydrology::{CubeLattice, Lake};
        use timefly_core::testkit::river_hydro;
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let lattice = CubeLattice { n: HYDRO_RECENT_N };
        let hydro_on = |node: u32, level_m: f32| {
            let lake = Lake {
                level_m,
                spill_m: level_m,
                kind: LakeKind::Data,
                inflow_m3s: 7000.0,
                evaporation_m3s: 1.0,
                outflow_m3s: 7000.0,
                area_km2: 19_000.0,
                exit: node,
                surplus_m3s: 0.0,
            };
            river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&[(node, 0)])
        };
        for (k, water, land) in [
            (0, at(44.335, -75.93), at(44.316, -75.984)),
            (1, at(43.63, -79.37), at(43.617, -79.382)),
        ] {
            let nodes = shipped_lake_shore_nodes(lattice, k);
            assert!(!nodes.is_empty(), "box {k}");
            let ontario = hydro_on(nodes[0], 74.0);
            let tap = reservoir_water(&ontario, water, planned(&ontario), TODAY).unwrap();
            assert_eq!((tap.lake, tap.level_m, tap.shore_steps), (0, 74.0, 0.0));
            assert!(reservoir_water(&ontario, land, planned(&ontario), TODAY).is_none());
            let other = hydro_on(nodes[0], 120.0);
            assert!(reservoir_water(&other, water, planned(&other), TODAY).is_none());
        }
        let nodes = shipped_lake_shore_nodes(lattice, 1);
        let ontario = hydro_on(nodes[0], 74.0);
        let lagoon = at(43.626, -79.393);
        assert!(reservoir_water(&ontario, lagoon, planned(&ontario), CalendarYear(1929)).is_some());
        assert!(reservoir_water(&ontario, lagoon, planned(&ontario), CalendarYear(1991)).is_none());
        // The shore raises the airport's ground over the lake in 1991, not in 1929.
        let tap = LakeTap {
            lake: 0,
            level_m: 74.0,
            kind: LakeKind::Data,
            shore_steps: 1.0,
        };
        assert!(reservoir_shore_m(lagoon, 70.0, 70.0, &tap, CalendarYear(1991)) > 75.0);
        assert!(reservoir_shore_m(lagoon, 70.0, 70.0, &tap, CalendarYear(1929)) < 73.0);
    }

    /// Qinghai Lake where Tony saw a sharp corner of water (2026-12-24), from one node of the lake.
    #[test]
    fn a_mapped_lakes_outline_shapes_its_water_and_its_banks() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::hydrology::params::HYDRO_RECENT_N;
        use timefly_core::hydrology::{CubeLattice, Lake};
        use timefly_core::testkit::river_hydro;
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
        let lattice = CubeLattice { n: HYDRO_RECENT_N };
        let node = lattice.nearest(at(37.05, 100.25));
        let hydro_at = |level_m: f32| {
            let lake = Lake {
                level_m,
                spill_m: level_m,
                kind: LakeKind::Data,
                inflow_m3s: 50.0,
                evaporation_m3s: 50.0,
                outflow_m3s: 0.0,
                area_km2: 4_400.0,
                exit: node,
                surplus_m3s: 0.0,
            };
            river_hydro(lattice, &[], vec![lake]).with_lake_nodes(&[(node, 0)])
        };
        let lake = hydro_at(3194.0);
        let ask = |hydro: &EraHydrology, dir, h0, own: Option<LakeTap>, shift: f64| {
            let bed_m = lake_bed_m(h0, own.as_ref());
            let lat_lon = geo_to_latlon(render_to_geo(dir));
            outlined_lake(
                hydro,
                (dir, lat_lon),
                (h0, bed_m),
                own,
                planned(hydro),
                || shift,
                |_| h0,
            )
        };
        let own = Some(tap(3194.0, LakeKind::Data, 0.4));
        let (offshore, inshore) = (at(37.12, 100.33), at(37.134, 100.347));
        let (bank, plain) = (at(37.134, 100.355), at(37.134, 100.38));
        for t in [own, None] {
            // Water over a bed that falls from the shore, whether or not a cell reached it.
            let far = ask(&lake, offshore, 3195.0, t, 0.0).unwrap();
            assert_eq!(far.lake.unwrap().level_m, 3194.0);
            assert!((3173.0..3175.0).contains(&far.ground_m), "{far:?}");
            let near = ask(&lake, inshore, 3195.0, t, 0.0).unwrap();
            assert!(near.lake.is_some() && (3188.0..3193.0).contains(&near.ground_m));
            // A dry bank a little above the lake, from lower ground and from higher.
            for h0 in [3190.0, 3230.0] {
                let b = ask(&lake, bank, h0, t, 0.0).unwrap();
                assert_eq!(b.lake, None);
                assert!((3194.0..3212.0).contains(&b.ground_m), "{b:?}");
            }
        }
        // Past the bank the terrain is its own, and a cell's lake is taken off it.
        let dry = Outlined {
            lake: None,
            ground_m: 3193.5,
        };
        assert_eq!(ask(&lake, plain, 3193.5, own, 0.0), Some(dry));
        assert_eq!(ask(&lake, plain, 3193.5, None, 0.0), None);
        // The outline follows the era's shift, and is not another lake's: a higher ice-age lake
        // keeps its own shape, and where the pass holds no lake there is none.
        let sunk = hydro_at(3164.0);
        assert!(ask(&sunk, offshore, 3165.0, None, -30.0).is_some());
        assert_eq!(ask(&sunk, offshore, 3165.0, None, 0.0), None);
        let higher = Some(tap(3230.0, LakeKind::Open, 1.0));
        assert_eq!(ask(&hydro_at(3230.0), offshore, 3195.0, higher, 0.0), None);
        // Well out the bed is the lattice's own, as deep as an unsounded lake's middle; it comes
        // up to the shore without a step.
        let deep = Some(tap(3194.0, LakeKind::Data, 9.0));
        let middle = ask(&lake, offshore, 3195.0, deep, 0.0).unwrap();
        assert_eq!(middle.ground_m, 3193.0 - DATA_LAKE_MAX_DEPTH_M);
        let near = ask(&lake, inshore, 3195.0, deep, 0.0).unwrap();
        assert!((3188.0..3193.0).contains(&near.ground_m), "{near:?}");
        // Under a hillside the bed falls as steeply as the bank rises, both in proportion to
        // the distance from the shore: the waterline between them is the shore (Tony's Sea of
        // Galilee shot, 2026-12-30).
        let hill = |dir| {
            let ll = geo_to_latlon(render_to_geo(dir));
            let g = outlined_lake(
                &lake,
                (dir, ll),
                (3300.0, 3143.0),
                own,
                planned(&lake),
                || 0.0,
                |_| 3300.0,
            );
            let d = lake_outlines::near(ll.0, ll.1).next().unwrap().distance_m;
            (d, (g.unwrap().ground_m - 3194.0) / d)
        };
        let ((wet, under), (dry, over)) = (hill(inshore), hill(bank));
        assert!(-OUTLINE_SHORE_M < wet && wet < 0.0 && 0.0 < dry && dry < OUTLINE_SHORE_M);
        assert!((under - OUTLINE_SLOPES[1]).abs() < 1e-9 && (over - under).abs() < 1e-9);
        // A lake drawn a little below its planned level keeps its outline, there.
        let lowered = |drawn_m: f32| {
            outlined_lake(
                &lake,
                (offshore, geo_to_latlon(render_to_geo(offshore))),
                (3195.0, 3143.0),
                Some(tap(drawn_m, LakeKind::Open, 1.0)),
                |_| Some(drawn_m),
                || 0.0,
                |_| 3195.0,
            )
        };
        assert_eq!(lowered(3187.0).unwrap().lake.unwrap().level_m, 3187.0);
        assert_eq!(lowered(3150.0), None);
        // Far from any mapped lake no outline speaks.
        assert_eq!(ask(&lake, at(36.0, 100.1), 3300.0, own, 0.0), None);
    }

    #[test]
    fn the_data_lake_bed_follows_the_ramp_inside_and_fades_at_the_edge() {
        let l = 1133.0;
        // Inside (shore_steps ≥ 1): exactly min(h0, cap).
        for (steps, cap) in [(1.0, l - 1.0 - 25.0), (2.0, l - 51.0), (5.0, l - 51.0)] {
            let t = tap(l as f32, LakeKind::Data, steps as f32);
            assert_eq!(lake_bed_m(l + 3.0, Some(&t)), cap);
            assert_eq!(
                lake_bed_m(l - 80.0, Some(&t)),
                l - 80.0,
                "a deeper bed stays"
            );
        }
        // The shore cell: continuous to h0 at the footprint's outer edge, so no cliff.
        let mut last = f64::NEG_INFINITY;
        for i in 0..=100 {
            let steps = 1.0 - f64::from(i) / 100.0;
            let t = tap(l as f32, LakeKind::Data, steps as f32);
            let h1 = lake_bed_m(l + 20.0, Some(&t));
            assert!(
                h1 >= last - 1e-9,
                "rises toward the edge: {h1} after {last}"
            );
            last = h1;
        }
        assert_eq!(last, l + 20.0);
        // Table and balance lakes keep their (real) bed; so does land off every lake.
        for kind in [LakeKind::Open, LakeKind::Terminal] {
            assert_eq!(lake_bed_m(-500.0, Some(&tap(-28.0, kind, 3.0))), -500.0);
        }
        assert_eq!(lake_bed_m(12.0, None), 12.0);
    }

    /// A river held at its lake's surface is the lake's water wherever it stands over the
    /// ground, in its channel and beside it (the Lom Pangar bug shot, 2026-12-16), and no
    /// water where the ground is above it. A river not held so keeps its river texel.
    #[test]
    fn a_river_held_at_its_lakes_level_is_the_lakes_water() {
        let held = RiverHit {
            backwater: true,
            ..hit(675.5, 3.0, 1.0)
        };
        let w = choose_water(672.0, 676.0, false, None, Some(&held));
        assert_eq!((w.level_m, w.river), (675.5, RIVER_NONE), "in its channel");
        let beside = RiverHit {
            ribbon_m: -400.0,
            offset_m: 411.0,
            ..held
        };
        let w = choose_water(674.0, 674.0, false, None, Some(&beside));
        assert_eq!(
            (w.level_m, w.river),
            (675.5, RIVER_NONE),
            "beside it, under its level"
        );
        let w = choose_water(678.0, 678.0, false, None, Some(&beside));
        assert_eq!(
            w.river, RIVER_NONE,
            "dry bank beside backwater must stay RIVER_NONE so bilinear blending does not mottle shore"
        );
        let flowing = RiverHit {
            backwater: false,
            ..held
        };
        assert_ne!(
            choose_water(672.0, 676.0, false, None, Some(&flowing)).river,
            RIVER_NONE
        );
    }

    #[test]
    fn the_highest_water_wins_with_the_stated_ties() {
        let lake = tap(10.0, LakeKind::Open, 2.0);
        // Nothing: the dry level.
        assert_eq!(
            choose_water(5.0, 5.0, false, None, None).level_m,
            5.0 - 64.0
        );
        assert_eq!(choose_water(5.0, 5.0, false, None, None).river, RIVER_NONE);
        // The sea and a lake: the higher, ties the lake.
        assert_eq!(choose_water(-3.0, -3.0, true, None, None).level_m, 0.0);
        assert_eq!(
            choose_water(-3.0, -3.0, true, Some(&lake), None).level_m,
            10.0
        );
        let low = tap(-28.0, LakeKind::Terminal, 1.0);
        assert_eq!(
            choose_water(-40.0, -40.0, true, Some(&low), None).level_m,
            0.0
        );
        // A river over its channel, carved below lower standing water into land, beats it; its
        // texel is encoded.
        let r = hit(12.0, 3.0, 1.0);
        let w = choose_water(4.0, 11.0, true, Some(&lake), Some(&r));
        assert_eq!(w.level_m, 12.0);
        assert_eq!(decode_river(w.river), [3.0, 1.5, -0.25, 8.0]);
        // Ties go to the lake, then the sea, before the river.
        assert_eq!(
            choose_water(4.0, 4.0, false, Some(&lake), Some(&hit(10.0, 3.0, 1.0))).river,
            RIVER_NONE
        );
        assert_eq!(
            choose_water(-4.0, 1.0, true, None, Some(&hit(0.0, 3.0, 1.0))).river,
            RIVER_NONE
        );
        // A river away from its channel yields to standing water over the texel (no hole in the
        // sea at a river mouth), but not to standing water below the ground.
        let off = hit(2.0, -150.0, 1.0);
        assert_eq!(
            choose_water(-3.0, -3.0, true, None, Some(&off)).level_m,
            0.0
        );
        assert_eq!(choose_water(1.0, 1.0, true, None, Some(&off)).level_m, 2.0);
        // Past the coast the sea takes a river standing above it over sea floor, even inside
        // its ribbon; a channel carved below 0 m into land keeps its river, and so does sea
        // floor with no sea (an inland depression).
        let above = hit(6.0, 20.0, 1.0);
        assert_eq!(
            choose_water(-50.0, -50.0, true, None, Some(&above)).river,
            RIVER_NONE
        );
        assert_eq!(
            choose_water(-50.0, -50.0, true, None, Some(&above)).level_m,
            0.0
        );
        assert_eq!(
            choose_water(-2.0, 1.0, true, None, Some(&above)).level_m,
            6.0
        );
        assert_eq!(
            choose_water(-50.0, -50.0, false, None, Some(&above)).level_m,
            6.0
        );
        // Past a lake's shore the lake takes a river standing above it over the lake's bed, even
        // inside its ribbon; a channel carved below the lake's level into land keeps its river.
        let high = hit(14.0, 20.0, 1.0);
        assert_eq!(
            choose_water(-20.0, -20.0, false, Some(&lake), Some(&high)).level_m,
            10.0
        );
        assert_eq!(
            choose_water(-20.0, -20.0, false, Some(&lake), Some(&high)).river,
            RIVER_NONE
        );
        assert_eq!(
            choose_water(8.0, 11.0, false, Some(&lake), Some(&high)).level_m,
            14.0
        );
        // A river with no fade is no candidate.
        assert_eq!(
            choose_water(1.0, 1.0, false, None, Some(&hit(2.0, 1.0, 0.0))).level_m,
            1.0 - 64.0
        );
    }

    /// A hand-built river for the fitting's unit tests: flowing east at 5 m/s along the
    /// origin's parallel, `2 hw` wide, its level 100 m over a bed `base + slope × |offset|` (m),
    /// flat beyond the banks and below the level everywhere, so the ribbon alone bounds the
    /// water.
    /// Returns the origin and the bed under a direction.
    fn hand_built_river(
        hw: f32,
        base: f32,
        slope: f32,
    ) -> (DVec3, impl Fn(DVec3) -> BoulderBed + Copy) {
        let origin = timefly_core::testkit::dir(20.0, 30.0).0;
        let (north, _) = RegionFrame {
            center: RenderDir(origin),
        }
        .north_east();
        let bed = move |d: DVec3| {
            // The offset is positive on the left of travel: north.
            let offset = ((d - origin) * EARTH_RADIUS_M).dot(north) as f32;
            BoulderBed {
                base_m: base + slope * offset.abs().min(hw),
                level_m: 100.0,
                river: encode_river(hw - offset.abs(), 5.0, 0.0, offset),
            }
        };
        (origin, bed)
    }

    /// Fix round 4 (Important 3 of the rounds 2–3 re-review): `hold_in_drawn_water`'s fitting
    /// on a hand-built cell. A 3 m rock 37 m off the centreline of an 80 m river has a ribbon of
    /// 3 m, short of its radius plus the 1.5 m margin, so it is moved (by a quarter, to 27.75 m)
    /// rather than shrunk; re-seated on the bed where it lands; and given its collar there.
    #[test]
    fn fitting_moves_a_bank_rock_toward_the_centreline() {
        use timefly_core::terrain::drawn::collar_wake_radii;
        let (origin, bed) = hand_built_river(40.0, 96.0, 0.05);
        let texel_m = 300_000.0 / 1024.0;
        let mut cache = DrawnCache::default();
        let mut lattices = DrawnLattices::new(origin, texel_m, &bed, &mut cache);
        let at = |l: &DrawnLattices, e: f64, s: f64| l.dir_of(DVec2::new(e, s));
        // 40 m east of the origin, 37 m north (south −37).
        let dir0 = at(&lattices, 40.0, -37.0);
        let bed0 = bed(dir0);
        let rock = boulder(dir0, 3.0, 77, &bed0);
        assert!(rock.foam_site().is_some() && rock.top_m() > rock.level_m);
        let offset_of = |d: DVec3| decode_river(bed(d).river)[3];
        assert!((offset_of(dir0) - 37.0).abs() < 1e-3);
        assert!(
            !lattices.fits(lattices.tangent(dir0), 3.0),
            "it doesn't fit where sized"
        );
        let got = fit_rock(&mut lattices, 15.0, rock, bed0, None).expect("fitted, not dropped");
        assert_eq!(got.radius_m, 3.0, "moved, not shrunk");
        assert!(got.radius_m as f64 >= FIT_MIN_RADIUS_M);
        let (o0, o1) = (offset_of(dir0), offset_of(got.dir));
        assert!(
            o1.abs() < o0.abs() && (o1 - 0.75 * o0).abs() < 1e-3,
            "a quarter of the way in: {o0} to {o1}"
        );
        let landed = bed(got.dir);
        assert_eq!(
            (got.base_m, got.level_m, got.flow_mps),
            (landed.base_m, landed.level_m, [5.0, 0.0]),
            "re-seated on the bed where it lands"
        );
        assert_eq!(got.wet, boulder(got.dir, 3.0, 77, &landed).wet);
        // The collar where the rock landed: a breaker's, the full wake of its speed (fix round
        // 5: the shader clips the foam at the drawn water, so the wake isn't shortened here).
        assert!(got.collar);
        assert_eq!(f64::from(got.wake_radii), collar_wake_radii(5.0));
        assert_eq!(collar_wake_radii(5.0), 13.0);
    }

    /// Fix round 4 (Important 2): a breaker that the fitting slides into deeper water is grown
    /// to break there, within its cluster's cap; past the cap it ships under the water only if
    /// no try breaks.
    #[test]
    fn a_fitted_breaker_still_breaks() {
        // The bed falls 0.15 m a metre toward the centreline.
        let (origin, bed) = hand_built_river(30.0, 94.0, 0.15);
        let texel_m = 300_000.0 / 1024.0;
        let mut cache = DrawnCache::default();
        let mut lattices = DrawnLattices::new(origin, texel_m, &bed, &mut cache);
        let dir0 = lattices.dir_of(DVec2::new(40.0, -28.0));
        let bed0 = bed(dir0);
        // 1.2 m, rising 0.6 m: top 100.6 at the bank (bed 98.2), where its 2 m ribbon is short.
        let rock = boulder(dir0, 1.2, 5, &bed0);
        assert!(rock.top_m() > rock.level_m);
        assert!(!lattices.fits(lattices.tangent(dir0), 1.2));
        // Without the breaker's rule it lands a quarter in, under the water (bed 97.15).
        let plain = fit_rock(&mut lattices, 5.0, rock, bed0, None).unwrap();
        assert_eq!(plain.radius_m, 1.2);
        assert!(plain.top_m() <= plain.level_m, "slid under: {plain:?}");
        // As a breaker it grows to (depth + rise) / 2 there, and breaks.
        let got = fit_rock(&mut lattices, 5.0, rock, bed0, Some(0.5)).unwrap();
        assert_eq!(got.dir, plain.dir, "the same move");
        let need = (f64::from(got.level_m - got.base_m) + 0.5) / 2.0;
        assert!((f64::from(got.radius_m) - need).abs() < 1e-5, "{got:?}");
        assert!(got.top_m() > got.level_m);
        // A cap too small to grow: it keeps looking for a try that breaks, and with none (every
        // try lands deeper), ships the first that fitted, under the water.
        let capped = fit_rock(&mut lattices, 1.3, rock, bed0, Some(0.5)).unwrap();
        assert_eq!(capped, plain);
    }

    #[test]
    fn river_texels_round_trip_through_f16() {
        let bits = encode_river(-135.25, 2.5, -0.75, 146.5);
        assert_eq!(decode_river(bits), [-135.25, 2.5, -0.75, 146.5]);
        assert_eq!(
            decode_river(RIVER_NONE),
            [RIBBON_NONE_M as f32, 0.0, 0.0, 0.0]
        );
    }

    #[test]
    fn lake_texcoco_floods_basin_in_1526_keeps_tenochtitlan_dry_and_drains_by_1950() {
        use timefly_core::deep_time::CalendarYear;
        // Open Lake Texcoco in 1526: water tap at 2240 m and carved bed below surface.
        let mut lake = None;
        let bed = historical_lake_ground((19.47, -99.00), 2245.0, CalendarYear(1526), &mut lake)
            .expect("open Texcoco hit");
        assert_eq!(lake.unwrap().level_m, 2240.0);
        assert!(bed < 2240.0);

        // Tenochtitlan island in 1526: no water tap, ground kept dry above 2240 m.
        let mut island_lake = None;
        let island_h = historical_lake_ground(
            (19.433, -99.133),
            2238.0,
            CalendarYear(1526),
            &mut island_lake,
        )
        .expect("island hit");
        assert!(island_lake.is_none());
        assert!(island_h > 2240.0);

        // Drained dry by 1950 and 2026.
        for year in [1950, 2026] {
            let mut modern_lake = None;
            assert!(
                historical_lake_ground(
                    (19.47, -99.00),
                    2245.0,
                    CalendarYear(year),
                    &mut modern_lake
                )
                .is_none()
            );
            assert!(modern_lake.is_none());
        }
    }
}
