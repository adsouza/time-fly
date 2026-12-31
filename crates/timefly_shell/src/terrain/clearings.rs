//! Settlement clearings in the terrain's paint: the ground a site takes (its buildings' bounds
//! and [`CLEARING_MARGIN_M`] round them, the clearing trees keep off,
//! [`timefly_core::settlement::SettlementField::cleared`]) carries no field parcel and no
//! painted canopy, so a village stands on its own open ground, not on a ploughed strip or the
//! forest floor (Tony's bug shot of 2026-12-05, two Fenland villages at 100 years ago).
//!
//! The clearings ride in the patch buffer (binding 100) after its [`MAX_TERRAIN_PATCHES`]
//! patch slots, so the material needs no binding of its own (WebGPU's per-stage storage-buffer
//! limit). The section is [`CLEARING_SLOTS`] slots of the patch stride, all of them read by
//! `settlement_clearing` in `terrain.wesl`:
//!
//! | slots | content |
//! |---|---|
//! | 1 | header: `cells = [rects, refs, 0, 0]`, `morph = [window min x, window min z, bucket m, buckets a side]` |
//! | [`CLEARING_BUCKET_SLOTS`] | the window's buckets, four `u32`s a slot (in `cells`): `first ref << 16 | ref count`, or `sub-table << 16 | 0xffff` for a busy bucket split into [`CLEARING_SUB`]² sub-buckets |
//! | [`CLEARING_SUB_SLOTS`] | the split buckets' sub-tables, [`CLEARING_SUB`]² entries each, row by row, packed as a bucket's |
//! | [`CLEARING_REF_SLOTS`] | the buckets' references, four rect indices a slot (in `cells`) |
//! | [`MAX_CLEARINGS`] | the rects: `cells = [cos yaw, sin yaw, lane width, strip width]` as `f32` bits (a plain clearing: lane 0, and `cells.w` 1 where its edge wanders, a landmark's, [`LAWN_CODE`] such a one that is mown lawn and [`FORECOURT_CODE`] one that is paved, 2 along a wall's verge, 3 a city district's paved ground with its street code in `cells.z`, 4 a ringed temple city's rings, centred on its temple, 5 a bazaar street from its gateway to its end), `morph = [centre x, centre z, half x, half z]`; a village's outline round its houses instead: `cells` its [`OUTLINE_SECTORS`](timefly_core::settlement::outline::OUTLINE_SECTORS) radii, a byte each from the first's lowest (the radius over 255 of the farthest), and `cells.w` 6, `morph = [centre x, centre z, farthest radius, same]` |
//!
//! The window is [`CLEARING_BUCKETS`]² buckets of [`CLEARING_BUCKET_M`] round the camera,
//! wider than the settlements' block range ([`crate::scene::BUILDING_BLOCK_RANGE_M`]), so
//! the paint reads at most a bucket's few rects a pixel, and none outside the window. A metro's
//! bucket can reference hundreds (the Houston Galleria's 2 km holds 115 mapped car parks, each a
//! paved rect and a clearing): the nearest such buckets past [`CLEARING_SUBDIVIDE_OVER`] are
//! split, so a pixel there reads only its sub-bucket's few.
//!
//! [`CLEARING_MARGIN_M`]: timefly_core::settlement::params::CLEARING_MARGIN_M
//! [`MAX_TERRAIN_PATCHES`]: super::MAX_TERRAIN_PATCHES

use bevy::prelude::*;
use timefly_core::settlement::layout::{FieldPatch, OrientedRect};
use timefly_core::settlement::outline::OUTLINE_SECTORS;
use timefly_core::settlement::outline::Outline;

use super::material::PatchInstance;

/// The most clearings the paint knows at once (the nearest the window's centre are kept).
pub const MAX_CLEARINGS: usize = 1024;

/// How much farther a field track counts in the nearest-first budget (m): a track
/// (`strip_m` 0) is the first rect left out, before any village or field nearer than this
/// beyond it.
pub const TRACK_DEFER_M: f64 = 6_000.0;
/// How much farther a paved lot ground (a car park, pitch or yard: `civic`, `mapped_grounds`)
/// counts: a metro has hundreds round the camera, and they yield to the districts, villages and
/// fields before those do.
pub const GROUND_DEFER_M: f64 = 1_500.0;
/// Buckets along each side of the window.
pub const CLEARING_BUCKETS: usize = 16;
/// A bucket's side (m).
pub const CLEARING_BUCKET_M: f32 = 2_000.0;
/// The most references the kept rects take in the window's own buckets (a rect is referenced by
/// every bucket it may reach): past it the farthest rects are left out.
pub const CLEARING_BUCKET_REFS: usize = 2_048;
/// The most references, the split buckets' sub-buckets' included.
pub const MAX_CLEARING_REFS: usize = 16_384;
/// Sub-buckets along each side of a split bucket (250 m each).
pub const CLEARING_SUB: usize = 8;
/// The most split buckets.
pub const MAX_CLEARING_SUB_TABLES: usize = 32;
/// A bucket referencing more rects than this is split (the nearest the window's centre first).
pub const CLEARING_SUBDIVIDE_OVER: usize = 24;
/// Slots holding the bucket table.
pub const CLEARING_BUCKET_SLOTS: usize = CLEARING_BUCKETS * CLEARING_BUCKETS / 4;
/// Slots holding the split buckets' sub-tables.
pub const CLEARING_SUB_SLOTS: usize = MAX_CLEARING_SUB_TABLES * CLEARING_SUB * CLEARING_SUB / 4;
/// Slots holding the references.
pub const CLEARING_REF_SLOTS: usize = MAX_CLEARING_REFS / 4;
/// The first rect's slot.
pub const CLEARING_RECT0: usize =
    1 + CLEARING_BUCKET_SLOTS + CLEARING_SUB_SLOTS + CLEARING_REF_SLOTS;
/// The section's slots: the header, the buckets, the sub-tables, the references and the rects.
pub const CLEARING_SLOTS: usize = CLEARING_RECT0 + MAX_CLEARINGS;
/// The paint's soft edge reaches this far (m) outside a rect (the noise wobble included), so a
/// bucket references every rect within it.
pub const CLEARING_EDGE_M: f32 = 6.0;
/// The paint clears fully this far (m) inside a rect, fading to nothing at its edge (the
/// shader's `CLEARING_FADE_M`; the edge wobbles by its `CLEARING_WOBBLE_M` about it).
pub const CLEARING_FADE_M: f32 = 4.0;
/// The edge's wobble (m; the shader's `CLEARING_WOBBLE_M`).
pub const CLEARING_WOBBLE_M: f32 = 2.5;
/// The farthest (m) a landmark's clearing edge wanders (the shader's `CLEARING_SWING_M`).
pub const CLEARING_SWING_M: f32 = 90.0;

/// The settlements' clearings the terrain paints, region-local, and a version bumped whenever
/// they change (the terrain rewrites the buffer's section then).
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct TerrainClearings {
    pub rects: Vec<OrientedRect>,
    /// How many of the leading `rects` are landmarks' (pads and precincts), whose wide edges
    /// wander; a village's edge stays near its houses.
    pub wandering: usize,
    /// How many of the leading `wandering` rects are mown lawn
    /// ([`timefly_core::landmarks::table::Ground::lawn`]), and how many after those are paved
    /// ([`timefly_core::landmarks::table::Ground::paved`]).
    pub grounds: [usize; 2],
    /// How many rects after the wandering ones are a wall's verge: no field or pasture there,
    /// crop parcels there turned to grass (`terrain.wesl`'s `verge`).
    pub verges: usize,
    /// The street codes of the rects after the verges that are a city district's paved
    /// ground ([`timefly_core::settlement::SettlementField::paved`]), one each.
    pub paved: Vec<u32>,
    /// How many rects after the paved ones are a ringed temple city's rings
    /// ([`timefly_core::settlement::SettlementField::rings`]), and after those a bazaar
    /// street's ([`timefly_core::settlement::SettlementField::bazaars`]): the paint lays the
    /// city's roofscape in its rings, or the street and its colonnades, there, and clears
    /// nothing.
    pub rings: [usize; 2],
    /// Each rect's outline round its houses, where it has one (a village's or a town's), by
    /// index into `rects`; shorter than `rects` where the rest have none.
    pub outlines: Vec<Option<Outline>>,
    pub farms: Vec<FieldPatch>,
    /// The window's centre (region-local x, z; m).
    pub centre_m: [f64; 2],
    pub version: u64,
}

impl TerrainClearings {
    /// Replaces the clearings (and bumps the version) unless they and the window are unchanged.
    pub fn set(&mut self, rects: Vec<OrientedRect>, centre_m: [f64; 2]) {
        self.set_land(
            rects,
            Vec::new(),
            0,
            [0, 0],
            0,
            Vec::new(),
            [0, 0],
            Vec::new(),
            centre_m,
        );
    }
    /// As [`Self::set`], with the farms, the first `wandering` rects marked as landmarks' (the
    /// first `grounds[0]` of them mown and the `grounds[1]` after those paved), the `verges` after them as a wall's verge, the `paved.len()` after those as city
    /// districts' paved ground with their street codes, and the `rings` after those as ringed
    /// temple cities' rings, then bazaar streets (`rings`: how many of each), and the rects'
    /// `outlines` round their houses.
    #[allow(clippy::too_many_arguments)]
    pub fn set_land(
        &mut self,
        rects: Vec<OrientedRect>,
        outlines: Vec<Option<Outline>>,
        wandering: usize,
        grounds: [usize; 2],
        verges: usize,
        paved: Vec<u32>,
        rings: [usize; 2],
        farms: Vec<FieldPatch>,
        centre_m: [f64; 2],
    ) {
        if rects == self.rects
            && outlines == self.outlines
            && wandering == self.wandering
            && grounds == self.grounds
            && verges == self.verges
            && paved == self.paved
            && rings == self.rings
            && farms == self.farms
            && centre_m == self.centre_m
        {
            return;
        }
        self.wandering = wandering;
        self.grounds = grounds;
        self.verges = verges;
        self.paved = paved;
        self.rings = rings;
        self.farms = farms;
        self.rects = rects;
        self.outlines = outlines;
        self.centre_m = centre_m;
        self.version += 1;
    }
}

/// CPU counterpart to the terrain shader's four-axis parcel test, for near crop rows.
pub fn parcel_meets_landmark(xz: [f32; 2], grounds: &[OrientedRect]) -> bool {
    let field = timefly_core::landuse::parcels::footprint(xz);
    grounds.iter().any(|r| {
        let along = bevy::math::DVec2::from_angle(-r.yaw);
        timefly_core::works::rects_overlap(field, (r.centre.into(), along, r.half.into()))
    })
}

/// The window's minimum corner for a centre: snapped to whole buckets, so a small move of the
/// centre keeps the same buckets.
pub fn clearing_window_min(centre_m: [f64; 2]) -> [f32; 2] {
    let side = f64::from(CLEARING_BUCKET_M);
    let half = CLEARING_BUCKETS as f64 / 2.0;
    centre_m.map(|c| (((c / side).round() - half) * side) as f32)
}

/// The buffer section for `rects` in the window round `centre_m` (module docs): always
/// [`CLEARING_SLOTS`] slots. The rects nearest the centre are kept when there are more than
/// [`MAX_CLEARINGS`] or their references overflow [`CLEARING_BUCKET_REFS`]; rects wholly outside
/// the window are left out. Without a clearing the section is all zeros.
pub fn clearing_slots(rects: &[OrientedRect], centre_m: [f64; 2]) -> Vec<PatchInstance> {
    land_slots(rects, 0, &[], centre_m)
}

/// Farms share the same spatial index. Positive lane width distinguishes a
/// field from a village; a field track has a lane and no strips. The lane reaches back through the yard to the wall. The first
/// `wandering` clearings are landmarks', marked so their wide edges wander, and reach their
/// buckets that much farther.
pub fn land_slots(
    clearings: &[OrientedRect],
    wandering: usize,
    farms: &[FieldPatch],
    centre_m: [f64; 2],
) -> Vec<PatchInstance> {
    land_slots_with(clearings, wandering, 0, farms, centre_m)
}

/// [`land_slots`] with the `verges` clearings after the wandering ones marked as a wall's verge
/// (`cells.w` 2): the paint turns crop parcels there to grass, as a headland.
pub fn land_slots_with(
    clearings: &[OrientedRect],
    wandering: usize,
    verges: usize,
    farms: &[FieldPatch],
    centre_m: [f64; 2],
) -> Vec<PatchInstance> {
    land_slots_paved(clearings, wandering, verges, &[], [0, 0], farms, centre_m)
}

/// [`land_slots_with`] with the `paved.len()` clearings after the verges marked as a city
/// district's paved ground (`cells.z` its street code, `cells.w` 3): the paint lays its streets'
/// surfaces under its houses near the camera, in place of the roofscape; and the `rings` after
/// those as a ringed temple city's rings (`cells.w` 4), where the paint lays the roofscape in
/// the rings' streets and blocks instead of its own; and the `rings[1]` after those as bazaar
/// streets (`cells.w` 5), where it lays the street and its colonnades' roofs.
pub fn land_slots_paved(
    clearings: &[OrientedRect],
    wandering: usize,
    verges: usize,
    paved: &[u32],
    rings: [usize; 2],
    farms: &[FieldPatch],
    centre_m: [f64; 2],
) -> Vec<PatchInstance> {
    land_slots_outlined(
        clearings,
        &[],
        wandering,
        [0, 0],
        verges,
        paved,
        rings,
        farms,
        centre_m,
    )
}

/// [`land_slots_paved`] with the clearings' `outlines` round their houses (by index; missing
/// ones have none): a clearing with one is that outline (`cells.w` 6), not its rect. The first
/// `grounds[0]` of the wandering ones are mown (`cells.w` [`LAWN_CODE`]), and the `grounds[1]`
/// after those paved ([`FORECOURT_CODE`]).
#[allow(clippy::too_many_arguments)]
pub fn land_slots_outlined(
    clearings: &[OrientedRect],
    outlines: &[Option<Outline>],
    wandering: usize,
    grounds: [usize; 2],
    verges: usize,
    paved: &[u32],
    rings: [usize; 2],
    farms: &[FieldPatch],
    centre_m: [f64; 2],
) -> Vec<PatchInstance> {
    let outline = |i: usize| outlines.get(i).copied().flatten();
    let rects: Vec<_> = clearings
        .iter()
        .copied()
        .chain(farms.iter().map(|p| p.area))
        .collect();
    let mut slots = vec![PatchInstance::default(); CLEARING_SLOTS];
    let min = clearing_window_min(centre_m);
    let n = CLEARING_BUCKETS as i64;
    let side = CLEARING_BUCKET_M;
    // Each rect's buckets: its bounding square, widened by the edge, clipped to the window.
    let reach = |i: usize, r: &OrientedRect| -> Option<(f32, [i64; 4])> {
        // The far corner of a regional parcel can lie across the bucket boundary
        // from the landmark it meets (terrain.wesl's parcel_meets_landmark).
        // So can a parcel a village's outline grazes (terrain.wesl's parcel_meets_town).
        let swing = if i < wandering {
            CLEARING_SWING_M.max(timefly_core::landuse::parcels::MAX_PARCEL_DIAGONAL_M)
        } else if outline(i).is_some() {
            timefly_core::settlement::params::TOWN_PARCEL_MARGIN_M as f32
                + timefly_core::landuse::parcels::MAX_PARCEL_DIAGONAL_M
        } else {
            0.0
        };
        let radius = r.half[0]
            .hypot(r.half[1])
            .max(outline(i).map_or(0.0, |o| o.reach_m())) as f32
            + CLEARING_EDGE_M
            + swing
            + timefly_core::settlement::farms::YARD_M as f32;
        let lo = [0, 1].map(|a| ((r.centre[a] as f32 - radius - min[a]) / side).floor() as i64);
        let hi = [0, 1].map(|a| ((r.centre[a] as f32 + radius - min[a]) / side).floor() as i64);
        if hi[0] < 0 || hi[1] < 0 || lo[0] >= n || lo[1] >= n {
            return None;
        }
        Some((
            radius,
            [
                lo[0].max(0),
                lo[1].max(0),
                hi[0].min(n - 1),
                hi[1].min(n - 1),
            ],
        ))
    };
    let mut order: Vec<(f64, usize, f32, [i64; 4])> = rects
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let d = (r.centre[0] - centre_m[0]).hypot(r.centre[1] - centre_m[1]);
            // Field tracks yield to villages and fields when the window is full.
            let track = i
                .checked_sub(clearings.len())
                .is_some_and(|j| farms[j].strip_m <= 0.0);
            let ground = i
                .checked_sub(wandering + verges)
                .and_then(|j| paved.get(j))
                .is_some_and(|&code| (code >> 4) & 0xf >= LOT_GROUND_CODE || code == PATIO_CODE);
            let d = d
                + if track { TRACK_DEFER_M } else { 0.0 }
                + if ground { GROUND_DEFER_M } else { 0.0 };
            reach(i, r).map(|(radius, b)| (d, i, radius, b))
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // Which rects each bucket references, nearest first, within the limits.
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); CLEARING_BUCKETS * CLEARING_BUCKETS];
    let (mut kept, mut radii, mut refs) = (Vec::new(), Vec::new(), 0usize);
    for (_, i, radius, [x0, z0, x1, z1]) in order {
        let cost = ((x1 - x0 + 1) * (z1 - z0 + 1)) as usize;
        if kept.len() == MAX_CLEARINGS || refs + cost > CLEARING_BUCKET_REFS {
            break;
        }
        let k = kept.len() as u32;
        kept.push(i);
        radii.push(radius);
        refs += cost;
        for z in z0..=z1 {
            for x in x0..=x1 {
                buckets[(z * n + x) as usize].push(k);
            }
        }
    }
    // No clearings: the section stays zeros (the shader reads no rect count).
    if kept.is_empty() {
        return slots;
    }
    let kept_rects: Vec<(&OrientedRect, f32)> = kept
        .iter()
        .zip(&radii)
        .map(|(&i, &r)| (&rects[i], r))
        .collect();
    let (split, refs) = split_busy(&buckets, &kept_rects, min, refs);
    slots[0] = PatchInstance {
        cells: [kept.len() as u32, refs as u32, 0, 0],
        morph: [min[0], min[1], side, CLEARING_BUCKETS as f32],
    };
    write_buckets(&mut slots, &buckets, &split);
    let rect0 = CLEARING_RECT0;
    for (k, &i) in kept.iter().enumerate() {
        let r = &rects[i];
        if let Some(o) = outline(i) {
            slots[rect0 + k] = outline_slot(&o);
            continue;
        }
        let (s, c) = r.yaw.sin_cos();
        let [lane, strip] = match i.checked_sub(clearings.len()) {
            Some(j) => [farms[j].lane_m as f32, farms[j].strip_m as f32].map(f32::to_bits),
            None => clearing_code(i, wandering, grounds, verges, paved, rings),
        };
        slots[rect0 + k] = PatchInstance {
            cells: [(c as f32).to_bits(), (s as f32).to_bits(), lane, strip],
            morph: [
                r.centre[0] as f32,
                r.centre[1] as f32,
                r.half[0] as f32,
                r.half[1] as f32,
            ],
        };
    }
    slots
}

/// The `cells.z` and `cells.w` (module docs) of the clearing at `i` in the packing's order:
/// the `wandering` landmarks', the first `grounds` of them lawns and paved, then the verges, the paved ground, the `rings` and the
/// villages'.
fn clearing_code(
    i: usize,
    wandering: usize,
    grounds: [usize; 2],
    verges: usize,
    paved: &[u32],
    rings: [usize; 2],
) -> [u32; 2] {
    if i < wandering {
        let code = match i {
            _ if i < grounds[0] => LAWN_CODE,
            _ if i < grounds[0] + grounds[1] => FORECOURT_CODE,
            _ => 1,
        };
        return [0, code];
    }
    let Some(i) = (i - wandering).checked_sub(verges) else {
        return [0, 2];
    };
    if let Some(&code) = paved.get(i) {
        return [code, 3];
    }
    match i - paved.len() {
        j if j < rings[0] => [0, 4],
        j if j < rings[0] + rings[1] => [0, 5],
        _ => [0, 0],
    }
}

/// A split bucket's index and its sub-buckets' lists of rects, row by row.
type Split = (usize, Vec<Vec<u32>>);

/// Writes the bucket table, the split buckets' sub-tables and their references into `slots`.
fn write_buckets(slots: &mut [PatchInstance], buckets: &[Vec<u32>], split: &[Split]) {
    let (bucket0, sub0) = (1, 1 + CLEARING_BUCKET_SLOTS);
    let ref0 = sub0 + CLEARING_SUB_SLOTS;
    let mut next = 0usize;
    let mut put = |slots: &mut [PatchInstance], list: &[u32]| -> u32 {
        let first = next as u32;
        for &k in list {
            slots[ref0 + next / 4].cells[next % 4] = k;
            next += 1;
        }
        (first << 16) | list.len() as u32
    };
    for (b, list) in buckets.iter().enumerate() {
        let entry = match split.iter().position(|(sb, _)| *sb == b) {
            Some(t) => {
                for (s, sub) in split[t].1.iter().enumerate() {
                    let e = t * CLEARING_SUB * CLEARING_SUB + s;
                    slots[sub0 + e / 4].cells[e % 4] = put(slots, sub);
                }
                ((t as u32) << 16) | 0xffff
            }
            None => put(slots, list),
        };
        slots[bucket0 + b / 4].cells[b % 4] = entry;
    }
}

/// The busy buckets' sub-buckets (module docs), the nearest the window's centre first, while
/// the sub-tables and [`MAX_CLEARING_REFS`] last: each split bucket with its sub-buckets' lists
/// of `kept` rects (each with its reach, m), and the references then taken in all.
fn split_busy(
    buckets: &[Vec<u32>],
    kept: &[(&OrientedRect, f32)],
    min: [f32; 2],
    refs: usize,
) -> (Vec<Split>, usize) {
    // Split the busy buckets nearest the centre first (the camera's, where the most pixels
    // read them), while the sub-tables and the references last. A sub-bucket references the
    // bucket's rects whose reach meets its square, in the bucket's order.
    let (n, side) = (CLEARING_BUCKETS as i64, CLEARING_BUCKET_M);
    let sub_side = side / CLEARING_SUB as f32;
    let mut refs = refs;
    let mut busy: Vec<usize> = (0..buckets.len())
        .filter(|&b| buckets[b].len() > CLEARING_SUBDIVIDE_OVER)
        .collect();
    let off_centre = |b: usize| {
        let (x, z) = ((b as i64 % n) * 2 + 1 - n, (b as i64 / n) * 2 + 1 - n);
        x * x + z * z
    };
    busy.sort_by_key(|&b| (off_centre(b), std::cmp::Reverse(buckets[b].len())));
    let mut split: Vec<Split> = Vec::new();
    for b in busy {
        if split.len() == MAX_CLEARING_SUB_TABLES {
            break;
        }
        let corner = [
            min[0] + (b as i64 % n) as f32 * side,
            min[1] + (b as i64 / n) as f32 * side,
        ];
        let subs: Vec<Vec<u32>> = (0..CLEARING_SUB * CLEARING_SUB)
            .map(|s| {
                let lo = [
                    corner[0] + (s % CLEARING_SUB) as f32 * sub_side,
                    corner[1] + (s / CLEARING_SUB) as f32 * sub_side,
                ];
                buckets[b]
                    .iter()
                    .copied()
                    .filter(|&k| {
                        let (r, radius) = kept[k as usize];
                        let out = [0, 1].map(|a| {
                            let c = r.centre[a] as f32;
                            (lo[a] - c).max(c - lo[a] - sub_side).max(0.0)
                        });
                        out[0].hypot(out[1]) <= radius
                    })
                    .collect()
            })
            .collect();
        let added: usize = subs.iter().map(Vec::len).sum();
        if refs - buckets[b].len() + added > MAX_CLEARING_REFS {
            continue;
        }
        refs = refs - buckets[b].len() + added;
        split.push((b, subs));
    }
    (split, refs)
}

/// A village's outline as the shader reads it: its radii a byte each over the farthest, rounded
/// up so the read outline never falls inside the true one.
fn outline_slot(o: &Outline) -> PatchInstance {
    let far = o.reach_m().max(1.0) as f32;
    let mut cells = [0u32, 0, 0, OUTLINE_CODE];
    for (i, &r) in o.radii.iter().enumerate() {
        let byte = ((r / far * 255.0).ceil() as u32).min(255);
        cells[i / 4] |= byte << (8 * (i % 4));
    }
    PatchInstance {
        cells,
        morph: [o.centre[0] as f32, o.centre[1] as f32, far, far],
    }
}

/// A village outline's `cells.w` (the shader's `OUTLINE_CODE`).
pub const OUTLINE_CODE: u32 = 6;
/// The `cells.w` of a landmark's clearing that is mown lawn (the shader's `LAWN_CODE`).
pub const LAWN_CODE: u32 = 7;
/// The `cells.w` of a landmark's clearing that is paved (the shader's `FORECOURT_CODE`).
pub const FORECOURT_CODE: u32 = 8;
/// The code of a Maya patio's plastered floor
/// ([`timefly_core::settlement::maya::patio_district`]): a city has hundreds round the camera.
const PATIO_CODE: u32 = timefly_core::settlement::city::fabric::STREET_OVER
    | (timefly_core::settlement::city::Surface::Plaster as u32) << 4
    | timefly_core::settlement::city::Surface::Lawn as u32;

/// The least lanes surface (bits 4–7 of a paved rect's code) of a lot's ground
/// ([`timefly_core::settlement::city::Surface::Asphalt`] and after; the shader's `lot_ground`).
const LOT_GROUND_CODE: u32 = timefly_core::settlement::city::Surface::Asphalt as u32;

/// How much `(x, z)` is cleared, as the shader reads `slots` without its noise wobble: 1 inside
/// a rect, fading to 0 over the [`CLEARING_EDGE_M`]'s inner part, and 0 beyond (the tests'
/// mirror of `settlement_clearing`).
pub fn cleared_at(slots: &[PatchInstance], x: f32, z: f32) -> f32 {
    let head = slots[0];
    if head.cells[0] == 0 {
        return 0.0;
    }
    let n = head.morph[3] as i64;
    let bx = ((x - head.morph[0]) / head.morph[2]).floor() as i64;
    let bz = ((z - head.morph[1]) / head.morph[2]).floor() as i64;
    if bx < 0 || bz < 0 || bx >= n || bz >= n {
        return 0.0;
    }
    let b = (bz * n + bx) as usize;
    let mut packed = slots[1 + b / 4].cells[b % 4];
    let sub0 = 1 + CLEARING_BUCKET_SLOTS;
    if packed & 0xffff == 0xffff {
        let sub_side = head.morph[2] / CLEARING_SUB as f32;
        let corner = [
            head.morph[0] + bx as f32 * head.morph[2],
            head.morph[1] + bz as f32 * head.morph[2],
        ];
        let s = [x - corner[0], z - corner[1]]
            .map(|d| ((d / sub_side).floor().max(0.0) as usize).min(CLEARING_SUB - 1));
        let e = (packed >> 16) as usize * CLEARING_SUB * CLEARING_SUB + s[1] * CLEARING_SUB + s[0];
        packed = slots[sub0 + e / 4].cells[e % 4];
    }
    let (start, count) = ((packed >> 16) as usize, (packed & 0xffff) as usize);
    let ref0 = sub0 + CLEARING_SUB_SLOTS;
    let rect0 = CLEARING_RECT0;
    let mut cleared = 0.0f32;
    for r in start..start + count {
        let k = slots[ref0 + r / 4].cells[r % 4] as usize;
        let rect = slots[rect0 + k];
        let (dx, dz) = (x - rect.morph[0], z - rect.morph[1]);
        if rect.cells[3] == OUTLINE_CODE {
            cleared = cleared.max(clearing_fade(dx.hypot(dz) - outline_radius(&rect, dx, dz)));
            continue;
        }
        if rect.cells[2] != 0 || (4..=5).contains(&rect.cells[3]) {
            continue;
        }
        let (c, s) = (f32::from_bits(rect.cells[0]), f32::from_bits(rect.cells[1]));
        let (u, v) = (dx * c - dz * s, dx * s + dz * c);
        let out = (u.abs() - rect.morph[2]).max(v.abs() - rect.morph[3]);
        cleared = cleared.max(clearing_fade(out));
    }
    cleared
}

/// `terrain.wesl`'s `outline_radius`: a village outline's radius (m) along `(dx, dz)` from its
/// centre.
fn outline_radius(rect: &PatchInstance, dx: f32, dz: f32) -> f32 {
    let n = OUTLINE_SECTORS as f32;
    let t = (dz.atan2(dx) / std::f32::consts::TAU * n).rem_euclid(n);
    let i = (t.floor() as usize) % OUTLINE_SECTORS;
    let j = (i + 1) % OUTLINE_SECTORS;
    let byte = |i: usize| ((rect.cells[i / 4] >> (8 * (i % 4))) & 0xff) as f32;
    let r = byte(i) + (byte(j) - byte(i)) * t.fract();
    r * rect.morph[2] / 255.0
}

/// The paint's fade by the signed distance outside a rect (m): 1 a few metres in, 0 at the edge
/// (`terrain.wesl`'s `clearing_fade`).
fn clearing_fade(out_m: f32) -> f32 {
    let t = ((out_m + CLEARING_FADE_M) / CLEARING_FADE_M).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, z: f64, hx: f64, hz: f64, yaw: f64) -> OrientedRect {
        OrientedRect {
            centre: [x, z],
            half: [hx, hz],
            yaw,
        }
    }

    #[test]
    fn oblique_landmark_retires_whole_crossing_field_and_spares_its_neighbour() {
        use timefly_core::landuse::parcels::{footprint, parcel_at, row_angle};
        let seed = [351.0, 366.0];
        let (centre, axis, half) = footprint(seed);
        let parcel = parcel_at(seed);
        let grounds = [OrientedRect {
            centre: (centre + axis * (half.x - 1.0)).to_array(),
            half: [3.0, 5.0],
            yaw: 0.37 - f64::from(row_angle(parcel.block)),
        }];
        let opposite = centre - axis * (half.x - 1.0);
        assert_eq!(parcel_at(opposite.as_vec2().to_array()), parcel);
        assert!(!grounds[0].contains(opposite.x, opposite.y, 0.0));
        assert!(parcel_meets_landmark(
            opposite.as_vec2().to_array(),
            &grounds
        ));
        let next = (centre + axis.perp() * (2.0 * half.y)).as_vec2().to_array();
        assert_eq!(parcel_at(next).block, parcel.block);
        assert!(!parcel_meets_landmark(next, &grounds));
        assert!(!parcel_meets_landmark(seed, &[]));
    }

    /// Only landmarks' clearings (the leading `wandering`) are marked to wander, and their
    /// buckets reach the swing farther: a town's wide clearing keeps its edge by its houses.
    #[test]
    fn only_landmark_clearings_wander() {
        let centre = [0.0, 0.0];
        // A precinct whose corner lies 60 m short of a bucket edge, and a big town's clearing.
        let edge = CLEARING_BUCKET_M as f64;
        let precinct = rect(edge - 60.0 - 300.0, 500.0, 300.0, 300.0, 0.0);
        let town = rect(-3_000.0, 500.0, 450.0, 450.0, 0.0);
        let slots = land_slots(&[precinct, town], 1, &[], centre);
        let rect0 = CLEARING_RECT0;
        let flags: Vec<u32> = (0..2).map(|k| slots[rect0 + k].cells[3]).collect();
        // Kept nearest first: the precinct, then the town.
        assert_eq!(flags, [1, 0]);
        let refs = |list: &[PatchInstance]| list[0].cells[1];
        let plain = land_slots(&[precinct, town], 0, &[], centre);
        assert!(
            refs(&slots) > refs(&plain),
            "the precinct reaches the next buckets"
        );
    }

    /// The leading landmarks' clearings are marked mown and paved, and wander and clear as
    /// the others do; a village's never is.
    #[test]
    fn a_landmarks_lawn_and_forecourt_are_marked_and_still_clear() {
        let rects = [
            rect(0.0, 0.0, 200.0, 200.0, 0.0),
            rect(1_000.0, 0.0, 200.0, 200.0, 0.0),
            rect(2_500.0, 0.0, 200.0, 200.0, 0.0),
        ];
        let slots = land_slots_outlined(&rects, &[], 2, [1, 1], 0, &[], [0, 0], &[], [0.0, 0.0]);
        let codes: Vec<u32> = (0..3).map(|k| slots[CLEARING_RECT0 + k].cells[3]).collect();
        assert_eq!(codes, [LAWN_CODE, FORECOURT_CODE, 0]);
        assert_eq!(cleared_at(&slots, 0.0, 0.0), 1.0);
        let plain = land_slots(&rects, 2, &[], [0.0, 0.0]);
        assert_eq!(slots[0], plain[0], "a lawn reaches as many buckets");
    }

    /// The section reads back as the rects: inside each (turned by its yaw) is cleared, a few
    /// metres outside is not, nor is open ground or anything beyond the window.
    #[test]
    fn the_section_reads_back_as_the_rects() {
        let centre = [-61_800.0, -59_700.0];
        let rects = vec![
            rect(-61_000.0, -59_000.0, 120.0, 40.0, 0.0),
            rect(-63_990.0, -60_010.0, 60.0, 25.0, 0.7),
            // Across a bucket edge.
            rect(-62_000.0, -58_000.0, 80.0, 80.0, -1.2),
            // Beyond the window.
            rect(-61_800.0 + 40_000.0, -59_700.0, 50.0, 50.0, 0.0),
        ];
        let slots = clearing_slots(&rects, centre);
        assert_eq!(slots.len(), CLEARING_SLOTS);
        assert_eq!(slots[0].cells[0], 3);
        for r in &rects[..3] {
            // Points well inside, in the rect's own axes.
            for (u, v) in [(0.0, 0.0), (0.8, 0.8), (-0.8, 0.5), (0.5, -0.8)] {
                let (lu, lv) = (u * (r.half[0] - 5.0), v * (r.half[1] - 5.0));
                let (s, c) = r.yaw.sin_cos();
                // Inverse of OrientedRect::to_local.
                let x = r.centre[0] + lu * c + lv * s;
                let z = r.centre[1] - lu * s + lv * c;
                assert!(r.contains(x, z, 0.0));
                assert_eq!(
                    cleared_at(&slots, x as f32, z as f32),
                    1.0,
                    "{r:?} ({u}, {v})"
                );
            }
            // Outside along each axis.
            let (s, c) = r.yaw.sin_cos();
            let lu = r.half[0] + 1.0;
            let (x, z) = (r.centre[0] + lu * c, r.centre[1] - lu * s);
            assert_eq!(cleared_at(&slots, x as f32, z as f32), 0.0, "{r:?}");
        }
        assert_eq!(cleared_at(&slots, -60_000.0, -61_000.0), 0.0);
        assert_eq!(
            cleared_at(&slots, -61_800.0 + 40_000.0, -59_700.0),
            0.0,
            "beyond the window"
        );
        // No clearings: all zeros, nothing cleared.
        let none = clearing_slots(&[], centre);
        assert!(none.iter().all(|s| *s == PatchInstance::default()));
        assert_eq!(cleared_at(&none, -61_000.0, -59_000.0), 0.0);
    }

    /// A village's clearing is the outline round its houses, not their box: every house's
    /// corners are cleared in full, and the box's empty corners keep their fields and trees
    /// (the round Malagasy town's pale rectangle, 2026-12-16).
    #[test]
    fn a_villages_clearing_follows_its_houses() {
        use timefly_core::settlement::layout::Building;
        let houses: Vec<Building> = (0..30)
            .map(|k| {
                let a = f64::from(k) * 0.21;
                let r = 20.0 + 3.0 * f64::from(k);
                timefly_core::settlement::city::skyline::mapped_building(
                    rect(1_000.0 + r * a.cos(), -500.0 + r * a.sin(), 5.0, 4.0, a),
                    6.0,
                )
            })
            .collect();
        let box_rect = rect(1_000.0, -500.0, 120.0, 120.0, 0.0);
        let outline = Outline::around(box_rect.centre, &houses, 8.0).unwrap();
        let slots = land_slots_outlined(
            &[box_rect],
            &[Some(outline)],
            0,
            [0; 2],
            0,
            &[],
            [0, 0],
            &[],
            [0.0, 0.0],
        );
        assert_eq!(slots[CLEARING_RECT0].cells[3], OUTLINE_CODE);
        for h in &houses {
            for [x, z] in h.footprint.corners() {
                assert_eq!(cleared_at(&slots, x as f32, z as f32), 1.0, "({x}, {z})");
            }
        }
        // Its box's corner, and a point just past the outline, are not cleared.
        assert_eq!(cleared_at(&slots, 1_000.0 + 110.0, -500.0 - 110.0), 0.0);
        let far = outline.radius_toward(1_000.0 - 1.0, -500.0) as f32;
        assert_eq!(cleared_at(&slots, 1_000.0 - far - 4.0, -500.0), 0.0);
        // Without its outline the same rect clears its whole box.
        let boxed = clearing_slots(&[box_rect], [0.0, 0.0]);
        assert_eq!(cleared_at(&boxed, 1_000.0 + 110.0, -500.0 - 110.0), 1.0);
    }

    /// The shader reads the section where it is written, with the same fade and a wobble the
    /// buckets' edge allowance holds.
    #[test]
    fn the_shader_reads_the_same_section() {
        use timefly_core::settlement::city::{civic, courts};
        assert!(
            include_str!("../../../timefly/assets/shaders/terrain.wesl").contains(&format!(
                "rect.morph.z - {:.1}",
                timefly_core::settlement::farms::YARD_M
            ))
        );
        let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        for (name, v) in [
            ("CLEARING_SLOT", super::super::MAX_TERRAIN_PATCHES),
            ("CLEARING_BUCKET_SLOTS", CLEARING_BUCKET_SLOTS),
            ("CLEARING_SUB", CLEARING_SUB),
            ("CLEARING_SUB_SLOTS", CLEARING_SUB_SLOTS),
            ("CLEARING_REF_SLOTS", CLEARING_REF_SLOTS),
            (
                "STREET_OVER",
                timefly_core::settlement::city::fabric::STREET_OVER as usize,
            ),
            ("BALL_FIELD", civic::BALL_FIELD as usize),
            ("BALL_FAR_END", civic::BALL_FAR_END as usize),
            ("BALL_RIGHT", civic::BALL_RIGHT as usize),
            ("BALL_FULL_SIZE", civic::BALL_FULL_SIZE as usize),
            ("SPORT_FIELD", civic::SPORT_FIELD as usize),
            ("SPORT_CRICKET", civic::SPORT_CRICKET as usize),
            ("WICKET_SHIFT", civic::WICKET_SHIFT as usize),
            ("COURT", courts::COURT as usize),
            ("COURT_LAYOUT_SHIFT", courts::LAYOUT_SHIFT as usize),
            ("COURT_LOOK_SHIFT", courts::LOOK_SHIFT as usize),
            ("COURT_ACROSS_SHIFT", courts::ACROSS_SHIFT as usize),
            ("COURT_ALONG_SHIFT", courts::ALONG_SHIFT as usize),
            ("OUTLINE_SECTORS", OUTLINE_SECTORS),
            ("OUTLINE_CODE", OUTLINE_CODE as usize),
            ("LAWN_CODE", LAWN_CODE as usize),
            ("FORECOURT_CODE", FORECOURT_CODE as usize),
            (
                "MARK_SLOT",
                super::super::MAX_TERRAIN_PATCHES + CLEARING_SLOTS,
            ),
        ] {
            let line = format!("const {name}: u32 = {v}u;");
            assert!(src.contains(&line), "terrain.wesl lacks `{line}`");
        }
        for (name, v) in [
            ("CRICKET_OVAL_M", civic::CRICKET_OVAL_M as f32),
            ("CLEARING_FADE_M", CLEARING_FADE_M),
            ("CLEARING_WOBBLE_M", CLEARING_WOBBLE_M),
            ("CLEARING_SWING_M", CLEARING_SWING_M),
            (
                "TOWN_PARCEL_MARGIN_M",
                timefly_core::settlement::params::TOWN_PARCEL_MARGIN_M as f32,
            ),
        ] {
            let line = format!("const {name}: f32 = {v:?};");
            assert!(src.contains(&line), "terrain.wesl lacks `{line}`");
        }
        // The courts' sizes, in the order of their layouts, and where the short ones start.
        let sizes: String = courts::Layout::ALL
            .iter()
            .map(|l| {
                let [length, width] = l.standard_m();
                format!("    vec2<f32>({length:?}, {width:?}),\n")
            })
            .collect();
        assert!(src.contains(&format!("const COURT_M = array<vec2<f32>, 8>(\n{sizes});")));
        assert!(src.contains(&format!("const POOL_DECK_M: f32 = {:?};", courts::DECK_M)));
        assert!(src.contains(&format!(
            "{:.1} * (cell.x / size - full.x)",
            0.5 - courts::START_SHARE
        )));
        for name in ["COURT_IN", "COURT_OUT"] {
            let looks = courts::Look::ALL.len();
            assert!(src.contains(&format!("const {name} = array<vec3<f32>, {looks}>(")));
        }
        // Every street surface has its own look (a playground's two grounds the last).
        let last = timefly_core::settlement::city::fabric::Surface::Rubber as u32;
        assert!(
            src.contains(&format!("case {}u, {last}u: {{", last - 1)),
            "terrain.wesl lacks surface {last}"
        );
        assert!(src.contains(&format!(
            "const PLAY_TONE_SHIFT: u32 = {}u;",
            timefly_core::settlement::city::playgrounds::TONE_SHIFT
        )));
        assert_eq!(timefly_core::settlement::city::playgrounds::TONES, 3);
        // Gradient noise stays within about ±1, so the wobbled edge stays within the allowance.
        const { assert!(CLEARING_WOBBLE_M * 1.5 <= CLEARING_EDGE_M) };
        // A building stands CLEARING_MARGIN_M inside its clearing's edge: wholly on cleared ground.
        let margin = timefly_core::settlement::params::CLEARING_MARGIN_M as f32;
        assert!(CLEARING_FADE_M + CLEARING_WOBBLE_M * 1.5 <= margin);
    }

    /// A metro's busy bucket (the Houston Galleria's 2 km holds 115 mapped car parks, each a
    /// paved rect and a clearing) is split, so a pixel reads its sub-bucket's few rects, and the
    /// paint reads the same cleared ground through them as through the whole bucket.
    #[test]
    fn a_busy_bucket_splits_and_reads_the_same() {
        let mut rects = vec![rect(900.0, 1100.0, 420.0, 260.0, 0.3)];
        for i in 0..150 {
            let (x, z) = (
                (i % 15) as f64 * 125.0 + 50.0,
                (i / 15) as f64 * 190.0 + 40.0,
            );
            rects.push(rect(x, z, 30.0, 18.0, i as f64 * 0.4));
        }
        let slots = clearing_slots(&rects, [0.0, 0.0]);
        // The window's minimum is -16 km: the rects lie in bucket (8, 8).
        let b = 8 * CLEARING_BUCKETS + 8;
        let packed = slots[1 + b / 4].cells[b % 4];
        assert_eq!(packed & 0xffff, 0xffff, "the busy bucket is split");
        let table = (packed >> 16) as usize;
        let longest = (0..CLEARING_SUB * CLEARING_SUB)
            .map(|s| {
                let e = table * CLEARING_SUB * CLEARING_SUB + s;
                slots[1 + CLEARING_BUCKET_SLOTS + e / 4].cells[e % 4] & 0xffff
            })
            .max()
            .unwrap();
        assert!(longest <= 12, "a sub-bucket references {longest} rects");
        let naive = |x: f32, z: f32| {
            rects.iter().fold(0.0f32, |m, r| {
                let (s, c) = r.yaw.sin_cos();
                let (dx, dz) = (x - r.centre[0] as f32, z - r.centre[1] as f32);
                let (u, v) = (dx * c as f32 - dz * s as f32, dx * s as f32 + dz * c as f32);
                let out = (u.abs() - r.half[0] as f32).max(v.abs() - r.half[1] as f32);
                m.max(clearing_fade(out))
            })
        };
        for i in 0..290 {
            for j in 0..290 {
                let (x, z) = (i as f32 * 7.3 - 30.0, j as f32 * 7.3 - 30.0);
                let (got, want) = (cleared_at(&slots, x, z), naive(x, z));
                assert!(
                    (got - want).abs() < 1e-5,
                    "({x}, {z}): {got} against {want}"
                );
            }
        }
    }

    /// A ringed temple city's rings are marked `cells.w` 4 after the paved districts, and clear
    /// nothing: the paint lays the city's roofscape in them.
    #[test]
    fn a_ringed_citys_rings_are_marked_and_clear_nothing() {
        let centre = [0.0, 0.0];
        let district = rect(400.0, 0.0, 250.0, 250.0, 0.0);
        let ring = rect(300.0, 100.0, 900.0, 900.0, 0.2);
        let slots = land_slots_paved(&[district, ring], 0, 0, &[7], [1, 0], &[], centre);
        let rect0 = CLEARING_RECT0;
        let kinds: Vec<[u32; 2]> = (0..2)
            .map(|k| [slots[rect0 + k].cells[2], slots[rect0 + k].cells[3]])
            .collect();
        assert!(
            kinds.contains(&[7, 3]) && kinds.contains(&[0, 4]),
            "{kinds:?}"
        );
        // Inside the ring but off the district: nothing cleared.
        assert_eq!(cleared_at(&slots, -400.0, 500.0), 0.0);
    }

    /// The paint's ringed-city plan is the one `temple_town::city_ring_blocks` lays the houses
    /// in: its constants are the Rust ones, and a CPU copy of `ring_cell` finds no street under
    /// any house slot of the rings' blocks, and street on every car street, axial street and
    /// cross lane between them.
    #[test]
    fn the_paint_rings_a_temple_city_where_its_houses_ring_it() {
        use crate::art::wesl_const_f32;
        use timefly_core::settlement::temple_town::{
            AXIAL_STREET_M, CAR_STREET_M, CITY_BLOCK_M, CITY_COURT_HALF_M, CROSS_LANE_M, HOUSE_M,
            city_band, city_ring_blocks,
        };
        let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        for (name, v) in [
            ("RING_COURT_HALF_M", CITY_COURT_HALF_M),
            ("RING_CAR_STREET_M", CAR_STREET_M),
            ("RING_HOUSE_DEPTH_M", HOUSE_M[1]),
            ("RING_HOUSE_M", HOUSE_M[0]),
            ("RING_AXIAL_STREET_M", AXIAL_STREET_M),
            ("RING_BLOCK_M", CITY_BLOCK_M),
            ("RING_CROSS_LANE_M", CROSS_LANE_M),
        ] {
            assert_eq!(wesl_const_f32(src, name), v as f32, "{name}");
        }
        // A fine footprint: streets are sharp.
        let fp = 0.05;
        for block in city_ring_blocks(0.0, 1_500.0) {
            let (lo, hi) = block.bounds();
            for (fu, fv) in [
                (0.5, 0.5),
                (0.02, 0.02),
                (0.98, 0.02),
                (0.02, 0.98),
                (0.98, 0.98),
            ] {
                let p = [
                    (lo[0] + fu * (hi[0] - lo[0])) as f32,
                    (lo[1] + fv * (hi[1] - lo[1])) as f32,
                ];
                let c = ring_cell(p, fp);
                assert!(c.street < 0.01, "street {} over a house at {p:?}", c.street);
                assert!(c.court < 0.01, "court over a house at {p:?}");
            }
        }
        // The car streets between bands, the axial streets and the court.
        for k in 0..8 {
            let [a, b] = city_band(k);
            let before = (a - CAR_STREET_M / 2.0) as f32;
            assert!(
                ring_cell([before, 60.0], fp).street > 0.99,
                "car street {k}"
            );
            assert!(
                ring_cell([-60.0, -before], fp).street > 0.99,
                "car street {k}"
            );
            let mid = ((a + b) / 2.0) as f32;
            assert!(ring_cell([0.0, mid], fp).street > 0.99, "axial {k}");
            assert!(ring_cell([-mid, 0.0], fp).street > 0.99, "axial {k}");
        }
        assert!(ring_cell([30.0, -50.0], fp).court > 0.99);
        // The cross lanes: midway between neighbouring blocks along a ring.
        let blocks = city_ring_blocks(0.0, 600.0);
        let mut lanes = 0;
        for (p, q) in blocks.iter().zip(&blocks[1..]) {
            if p.north_south != q.north_south
                || p.centre[usize::from(!p.north_south)] != q.centre[usize::from(!p.north_south)]
            {
                continue;
            }
            let axis = usize::from(p.north_south);
            let gap = (q.centre[axis] - p.centre[axis]).abs() - p.size[0];
            if (gap - CROSS_LANE_M).abs() > 1e-6 {
                continue;
            }
            let mut m = p.centre.map(|x| x as f32);
            m[axis] = ((p.centre[axis] + q.centre[axis]) / 2.0) as f32;
            assert!(ring_cell(m, fp).street > 0.99, "cross lane at {m:?}");
            lanes += 1;
        }
        assert!(lanes > 10, "{lanes}");
    }

    /// A bazaar street's rect is marked `cells.w` 5 after the rings, and clears nothing.
    #[test]
    fn a_bazaar_streets_rect_is_marked_and_clears_nothing() {
        let centre = [0.0, 0.0];
        let ring = rect(-2_000.0, 0.0, 600.0, 600.0, 0.0);
        let street = rect(300.0, 100.0, 375.0, 26.0, 0.2);
        let slots = land_slots_paved(&[ring, street], 0, 0, &[], [1, 1], &[], centre);
        let rect0 = CLEARING_RECT0;
        let kinds: Vec<u32> = (0..2).map(|k| slots[rect0 + k].cells[3]).collect();
        assert!(kinds.contains(&4) && kinds.contains(&5), "{kinds:?}");
        assert_eq!(cleared_at(&slots, 300.0, 100.0), 0.0);
    }

    /// The paint's bazaar street is the one `temple_town::colonnades` lays the pavilions in:
    /// its constants are the Rust ones, and a CPU copy of `bazaar_cell` finds a roof under every
    /// pavilion of every street and no street there, open street down each one's middle, and
    /// neither roof nor street in the gaps between pavilions.
    #[test]
    fn the_paint_lays_a_bazaar_streets_colonnades_where_they_stand() {
        use crate::art::wesl_const_f32;
        use timefly_core::settlement::temple_town::{
            BAZAAR_CLEAR_M, BAZAAR_STREETS, COLONNADE_GAP_M, COLONNADE_M, COLONNADE_START_M,
            colonnades,
        };
        let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        for (name, v) in [
            ("BAZAAR_BAY_M", COLONNADE_M[0]),
            ("BAZAAR_DEPTH_M", COLONNADE_M[1]),
            ("BAZAAR_GAP_M", COLONNADE_GAP_M),
            ("BAZAAR_START_M", COLONNADE_START_M),
            ("BAZAAR_CLEAR_M", BAZAAR_CLEAR_M),
        ] {
            assert_eq!(wesl_const_f32(src, name), v as f32, "{name}");
        }
        let fp = 0.05;
        for b in BAZAAR_STREETS {
            let half = [
                (b.length_m / 2.0) as f32,
                (b.width_m / 2.0 + COLONNADE_M[1] + BAZAAR_CLEAR_M) as f32,
            ];
            // The rect's axes: along from its middle (the gateway at −half), across.
            let at = |along: f64, across: f64| {
                [
                    (along - b.length_m / 2.0) as f32,
                    across as f32,
                    half[0],
                    half[1],
                ]
            };
            let (len, rows) = colonnades(b.length_m, b.width_m);
            for [along, across] in &rows {
                for (du, dv) in [(0.0, 0.0), (0.45, 0.45), (-0.45, -0.45), (0.45, -0.45)] {
                    let c = bazaar_cell(at(along + du * len, across + dv * COLONNADE_M[1]), fp);
                    assert!(c.roof > 0.99 && c.street < 0.01, "{} at {along}", b.temple);
                }
            }
            for along in [5.0, b.length_m / 3.0, b.length_m - 1.0] {
                assert!(
                    bazaar_cell(at(along, 0.0), fp).street > 0.99,
                    "{}",
                    b.temple
                );
            }
            let mut sorted: Vec<f64> = rows.iter().filter(|p| p[1] > 0.0).map(|p| p[0]).collect();
            sorted.sort_by(f64::total_cmp);
            for w in sorted.windows(2) {
                let gap = (w[0] + w[1]) / 2.0;
                let c = bazaar_cell(at(gap, b.width_m / 2.0 + COLONNADE_M[1] / 2.0), fp);
                assert!(
                    c.roof < 0.01 && c.street < 0.01,
                    "{} gap at {gap}",
                    b.temple
                );
            }
        }
    }

    /// The open street and pavilion roofs at a bazaar street's `at` (along from the rect's
    /// middle, across, half length, half width), as `terrain.wesl`'s `bazaar_cell` paints them:
    /// a CPU copy for the tests.
    struct BazaarCell {
        street: f32,
        roof: f32,
    }

    fn bazaar_cell(at: [f32; 4], footprint: f32) -> BazaarCell {
        let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        let k = |name| crate::art::wesl_const_f32(src, name);
        let (bay_m, depth, gap, start, clear) = (
            k("BAZAAR_BAY_M"),
            k("BAZAAR_DEPTH_M"),
            k("BAZAAR_GAP_M"),
            k("BAZAAR_START_M"),
            k("BAZAAR_CLEAR_M"),
        );
        let smoothstep = |e0: f32, e1: f32, x: f32| {
            let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let aa_line = |dist: f32, width: f32| {
            let w = width.max(footprint);
            (width / w)
                * (1.0 - smoothstep(0.5 * w - 0.5 * footprint, 0.5 * w + 0.5 * footprint, dist))
        };
        let step = |edge: f32, x: f32| if x < edge { 0.0 } else { 1.0 };
        let length = 2.0 * at[2];
        let half_open = at[3] - depth - clear;
        let across = at[1].abs();
        let street = 1.0
            - smoothstep(
                half_open - 0.5 * footprint,
                half_open + 0.5 * footprint,
                across,
            );
        let run = length - start;
        let n = ((run + gap) / (bay_m + gap)).floor();
        if n < 1.0 {
            return BazaarCell { street, roof: 0.0 };
        }
        let step_m = (run + gap) / n;
        let t = at[0] + at[2] - start;
        let i = (t / step_m).floor();
        let f = t - i * step_m;
        let bay = step_m - gap;
        let along = aa_line((f - 0.5 * bay).abs(), bay) * step(0.0, i) * step(i, n - 1.0);
        let deep = aa_line((across - half_open - 0.5 * depth).abs(), depth);
        BazaarCell {
            street,
            roof: along * deep,
        }
    }

    /// The streets and court of a ringed city's plan at `uv` (m east and south of its temple),
    /// as `terrain.wesl`'s `ring_cell` paints them: a CPU copy for the tests.
    struct RingCell {
        street: f32,
        court: f32,
    }

    fn ring_cell(uv: [f32; 2], footprint: f32) -> RingCell {
        let src = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        let k = |name| crate::art::wesl_const_f32(src, name);
        let (court_half, car, depth, axial, block, lane_m) = (
            k("RING_COURT_HALF_M"),
            k("RING_CAR_STREET_M"),
            k("RING_HOUSE_DEPTH_M"),
            k("RING_AXIAL_STREET_M"),
            k("RING_BLOCK_M"),
            k("RING_CROSS_LANE_M"),
        );
        let smoothstep = |e0: f32, e1: f32, x: f32| {
            let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let aa_line = |dist: f32, width: f32| {
            let w = width.max(footprint);
            (width / w)
                * (1.0 - smoothstep(0.5 * w - 0.5 * footprint, 0.5 * w + 0.5 * footprint, dist))
        };
        let step = |edge: f32, x: f32| if x < edge { 0.0 } else { 1.0 };
        let a = uv.map(f32::abs);
        let r = a[0].max(a[1]);
        let court = 1.0 - smoothstep(court_half - 2.0, court_half, r);
        let pitch = 2.0 * depth + car;
        let s = r - court_half - 0.5 * car;
        let mut street =
            aa_line((s - (s / pitch).round() * pitch).abs(), car) * step(court_half, r);
        street = street.max(aa_line(a[0].min(a[1]), axial) * step(court_half, r));
        let first = court_half + car;
        let kk = ((r - first) / pitch).floor().max(0.0);
        let inner = first + kk * pitch;
        let ns = a[1] >= inner;
        let along = if ns { a[0] } else { a[1] };
        let reach = if ns { inner + 2.0 * depth } else { inner };
        let gap = 0.5 * axial;
        let len = reach - gap;
        let n = ((len + lane_m) / (block + lane_m)).round().max(1.0);
        let step_m = (len + lane_m) / n;
        let t = along - gap;
        let i = (t / step_m).floor();
        let f = t - i * step_m;
        let lane = aa_line((f - (step_m - 0.5 * lane_m)).abs(), lane_m) * step(i, n - 2.0);
        RingCell {
            street: street.max(lane),
            court,
        }
    }

    /// Past the limits the nearest rects are kept and every kept one still reads back.
    #[test]
    fn the_nearest_rects_are_kept_past_the_limits() {
        let centre = [0.0, 0.0];
        let rects: Vec<OrientedRect> = (0..(MAX_CLEARINGS + 200))
            .map(|i| {
                let a = i as f64 * 0.37;
                let d = 50.0 + i as f64 * 25.0;
                rect(d * a.cos(), d * a.sin(), 20.0, 10.0, a)
            })
            .filter(|r| r.centre[0].abs() < 15_000.0 && r.centre[1].abs() < 15_000.0)
            .collect();
        let slots = clearing_slots(&rects, centre);
        let kept = slots[0].cells[0] as usize;
        assert!(kept > 0 && kept <= MAX_CLEARINGS);
        assert!(slots[0].cells[1] as usize <= MAX_CLEARING_REFS);
        // The first `kept` (they are made nearest first) read back; the rest do not.
        for (i, r) in rects.iter().enumerate() {
            let got = cleared_at(&slots, r.centre[0] as f32, r.centre[1] as f32);
            assert_eq!(got, if i < kept { 1.0 } else { 0.0 }, "rect {i}");
        }
    }

    /// A field track counts [`TRACK_DEFER_M`] farther in the budget, so a full window drops
    /// tracks before the villages and fields beyond them.
    #[test]
    fn field_tracks_yield_to_villages_and_fields() {
        let farm = |strip_m: f64, x: f64| FieldPatch {
            area: rect(x, 0.0, 400.0, 2.0, 0.0),
            lane_m: 2.0,
            strip_m,
        };
        let village = rect(3_000.0, 0.0, 100.0, 100.0, 0.0);
        let farms = [farm(0.0, 100.0), farm(40.0, 4_000.0)];
        let slots = land_slots(&[village], 0, &farms, [0.0, 0.0]);
        let rect0 = CLEARING_RECT0;
        let strips: Vec<f32> = (0..3)
            .map(|k| f32::from_bits(slots[rect0 + k].cells[3]))
            .collect();
        let lanes: Vec<f32> = (0..3)
            .map(|k| f32::from_bits(slots[rect0 + k].cells[2]))
            .collect();
        // The village, then the field, then the track nearest the centre.
        assert_eq!(lanes, [0.0, 2.0, 2.0]);
        assert_eq!(strips, [0.0, 40.0, 0.0]);
    }

    /// A car park near the camera is ordered after a district farther off (by less than the
    /// lot ground's deferral), so a metro's hundreds of mapped car parks yield to its districts
    /// when the window fills.
    #[test]
    fn lot_grounds_yield_to_districts() {
        use timefly_core::settlement::city::{Surface, civic::Ground};
        let car_park = Ground {
            rect: rect(100.0, 0.0, 30.0, 20.0, 0.0),
            surface: Surface::Asphalt,
            verge_m: 0.0,
            marks: None,
        };
        let district = rect(1_000.0, 0.0, 200.0, 200.0, 0.0);
        let codes = [
            car_park.code(),
            timefly_core::settlement::city::street_code(),
        ];
        let slots = land_slots_paved(
            &[car_park.rect, district],
            0,
            0,
            &codes,
            [0, 0],
            &[],
            [0.0, 0.0],
        );
        let rect0 = CLEARING_RECT0;
        let order: Vec<u32> = (0..2).map(|k| slots[rect0 + k].cells[2]).collect();
        assert_eq!(order, [codes[1], codes[0]]);
    }

    /// The window snaps to whole buckets and holds the settlements' block range round the
    /// camera whatever the camera's place within its bucket.
    #[test]
    fn the_window_covers_the_block_range() {
        let range = f64::from(crate::scene::BUILDING_BLOCK_RANGE_M);
        for c in [
            [0.0, 0.0],
            [999.0, -999.0],
            [-61_809.1, -59_720.9],
            [1_001.0, 3_000.0],
        ] {
            let min = clearing_window_min(c);
            let side = CLEARING_BUCKET_M * CLEARING_BUCKETS as f32;
            for a in 0..2 {
                assert_eq!(min[a] % CLEARING_BUCKET_M, 0.0);
                assert!(f64::from(min[a]) <= c[a] - range, "{c:?}");
                assert!(f64::from(min[a] + side) >= c[a] + range, "{c:?}");
            }
        }
    }
}
