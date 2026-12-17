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
//! | [`CLEARING_BUCKET_SLOTS`] | the window's buckets, four `u32`s a slot (in `cells`): `first ref << 16 | ref count` |
//! | [`CLEARING_REF_SLOTS`] | the buckets' references, four rect indices a slot (in `cells`) |
//! | [`MAX_CLEARINGS`] | the rects: `cells = [cos yaw, sin yaw, lane width, strip width]` as `f32` bits (a plain clearing: lane 0, and `cells.w` 1 where its edge wanders, a landmark's, 2 along a wall's verge, 3 a city district's paved ground with its street code in `cells.z`, 4 a ringed temple city's rings, centred on its temple, 5 a bazaar street from its gateway to its end), `morph = [centre x, centre z, half x, half z]`; a village's outline round its houses instead: `cells` its [`OUTLINE_SECTORS`](timefly_core::settlement::outline::OUTLINE_SECTORS) radii, a byte each from the first's lowest (the radius over 255 of the farthest), and `cells.w` 6, `morph = [centre x, centre z, farthest radius, same]` |
//!
//! The window is [`CLEARING_BUCKETS`]² buckets of [`CLEARING_BUCKET_M`] round the camera,
//! wider than the settlements' block range ([`crate::scene::BUILDING_BLOCK_RANGE_M`]), so
//! the paint reads at most a bucket's few rects a pixel, and none outside the window.
//!
//! [`CLEARING_MARGIN_M`]: timefly_core::settlement::params::CLEARING_MARGIN_M
//! [`MAX_TERRAIN_PATCHES`]: super::MAX_TERRAIN_PATCHES

use bevy::prelude::*;
use timefly_core::settlement::layout::{FieldPatch, OrientedRect};
#[cfg(test)]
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
/// The most bucket references (a rect is referenced by every bucket it may reach).
pub const MAX_CLEARING_REFS: usize = 2_048;
/// Slots holding the bucket table.
pub const CLEARING_BUCKET_SLOTS: usize = CLEARING_BUCKETS * CLEARING_BUCKETS / 4;
/// Slots holding the references.
pub const CLEARING_REF_SLOTS: usize = MAX_CLEARING_REFS / 4;
/// The section's slots: the header, the buckets, the references and the rects.
pub const CLEARING_SLOTS: usize = 1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS + MAX_CLEARINGS;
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
            0,
            Vec::new(),
            [0, 0],
            Vec::new(),
            centre_m,
        );
    }
    /// As [`Self::set`], with the farms, the first `wandering` rects marked as landmarks', the
    /// `verges` after them as a wall's verge, the `paved.len()` after those as city
    /// districts' paved ground with their street codes, and the `rings` after those as ringed
    /// temple cities' rings, then bazaar streets (`rings`: how many of each), and the rects'
    /// `outlines` round their houses.
    #[allow(clippy::too_many_arguments)]
    pub fn set_land(
        &mut self,
        rects: Vec<OrientedRect>,
        outlines: Vec<Option<Outline>>,
        wandering: usize,
        verges: usize,
        paved: Vec<u32>,
        rings: [usize; 2],
        farms: Vec<FieldPatch>,
        centre_m: [f64; 2],
    ) {
        if rects == self.rects
            && outlines == self.outlines
            && wandering == self.wandering
            && verges == self.verges
            && paved == self.paved
            && rings == self.rings
            && farms == self.farms
            && centre_m == self.centre_m
        {
            return;
        }
        self.wandering = wandering;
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
pub(crate) fn parcel_meets_landmark(xz: [f32; 2], grounds: &[OrientedRect]) -> bool {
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
/// [`MAX_CLEARINGS`] or their references overflow [`MAX_CLEARING_REFS`]; rects wholly outside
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
        verges,
        paved,
        rings,
        farms,
        centre_m,
    )
}

/// [`land_slots_paved`] with the clearings' `outlines` round their houses (by index; missing
/// ones have none): a clearing with one is that outline (`cells.w` 6), not its rect.
#[allow(clippy::too_many_arguments)]
pub fn land_slots_outlined(
    clearings: &[OrientedRect],
    outlines: &[Option<Outline>],
    wandering: usize,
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
    let reach = |i: usize, r: &OrientedRect| -> Option<[i64; 4]> {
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
        Some([
            lo[0].max(0),
            lo[1].max(0),
            hi[0].min(n - 1),
            hi[1].min(n - 1),
        ])
    };
    let mut order: Vec<(f64, usize, [i64; 4])> = rects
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
                .is_some_and(|&code| (code >> 4) & 0xf >= LOT_GROUND_CODE);
            let d = d
                + if track { TRACK_DEFER_M } else { 0.0 }
                + if ground { GROUND_DEFER_M } else { 0.0 };
            reach(i, r).map(|b| (d, i, b))
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // Which rects each bucket references, nearest first, within the limits.
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); CLEARING_BUCKETS * CLEARING_BUCKETS];
    let (mut kept, mut refs) = (Vec::new(), 0usize);
    for (_, i, [x0, z0, x1, z1]) in order {
        let cost = ((x1 - x0 + 1) * (z1 - z0 + 1)) as usize;
        if kept.len() == MAX_CLEARINGS || refs + cost > MAX_CLEARING_REFS {
            break;
        }
        let k = kept.len() as u32;
        kept.push(i);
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
    slots[0] = PatchInstance {
        cells: [kept.len() as u32, refs as u32, 0, 0],
        morph: [min[0], min[1], side, CLEARING_BUCKETS as f32],
    };
    let (bucket0, ref0) = (1, 1 + CLEARING_BUCKET_SLOTS);
    let rect0 = ref0 + CLEARING_REF_SLOTS;
    let mut next = 0usize;
    for (b, list) in buckets.iter().enumerate() {
        slots[bucket0 + b / 4].cells[b % 4] = ((next as u32) << 16) | list.len() as u32;
        for &k in list {
            slots[ref0 + next / 4].cells[next % 4] = k;
            next += 1;
        }
    }
    for (k, &i) in kept.iter().enumerate() {
        let r = &rects[i];
        if let Some(o) = outline(i) {
            slots[rect0 + k] = outline_slot(&o);
            continue;
        }
        let (s, c) = r.yaw.sin_cos();
        let [lane, strip] = match i.checked_sub(clearings.len()) {
            Some(j) => [farms[j].lane_m as f32, farms[j].strip_m as f32].map(f32::to_bits),
            None if i < wandering => [0, 1],
            None if i < wandering + verges => [0, 2],
            None if i < wandering + verges + paved.len() => [paved[i - wandering - verges], 3],
            None if i < wandering + verges + paved.len() + rings[0] => [0, 4],
            None if i < wandering + verges + paved.len() + rings[0] + rings[1] => [0, 5],
            None => [0, 0],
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
/// The least lanes surface (bits 4–7 of a paved rect's code) of a lot's ground
/// ([`timefly_core::settlement::city::Surface::Asphalt`] and after; the shader's `lot_ground`).
const LOT_GROUND_CODE: u32 = timefly_core::settlement::city::Surface::Asphalt as u32;

/// How much `(x, z)` is cleared, as the shader reads `slots` without its noise wobble: 1 inside
/// a rect, fading to 0 over the [`CLEARING_EDGE_M`]'s inner part, and 0 beyond (the tests'
/// mirror of `settlement_clearing`).
#[cfg(test)]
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
    let packed = slots[1 + b / 4].cells[b % 4];
    let (start, count) = ((packed >> 16) as usize, (packed & 0xffff) as usize);
    let ref0 = 1 + CLEARING_BUCKET_SLOTS;
    let rect0 = ref0 + CLEARING_REF_SLOTS;
    let mut cleared = 0.0f32;
    for r in start..start + count {
        let k = slots[ref0 + r / 4].cells[r % 4] as usize;
        let rect = slots[rect0 + k];
        let (dx, dz) = (x - rect.morph[0], z - rect.morph[1]);
        if rect.cells[3] == OUTLINE_CODE {
            cleared = cleared.max(clearing_fade(dx.hypot(dz) - outline_radius(&rect, dx, dz)));
            continue;
        }
        if rect.cells[2] != 0 || rect.cells[3] >= 4 {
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
#[cfg(test)]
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
#[cfg(test)]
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
        let rect0 = 1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS;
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
            0,
            &[],
            [0, 0],
            &[],
            [0.0, 0.0],
        );
        assert_eq!(
            slots[1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS].cells[3],
            OUTLINE_CODE
        );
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
        assert!(
            include_str!("../../assets/shaders/terrain.wesl").contains(&format!(
                "rect.morph.z - {:.1}",
                timefly_core::settlement::farms::YARD_M
            ))
        );
        let src = include_str!("../../assets/shaders/terrain.wesl");
        for (name, v) in [
            ("CLEARING_SLOT", super::super::MAX_TERRAIN_PATCHES),
            ("CLEARING_BUCKET_SLOTS", CLEARING_BUCKET_SLOTS),
            ("CLEARING_REF_SLOTS", CLEARING_REF_SLOTS),
            (
                "STREET_OVER",
                timefly_core::settlement::city::fabric::STREET_OVER as usize,
            ),
            ("OUTLINE_SECTORS", OUTLINE_SECTORS),
            ("OUTLINE_CODE", OUTLINE_CODE as usize),
        ] {
            let line = format!("const {name}: u32 = {v}u;");
            assert!(src.contains(&line), "terrain.wesl lacks `{line}`");
        }
        for (name, v) in [
            ("CLEARING_FADE_M", CLEARING_FADE_M),
            ("CLEARING_WOBBLE_M", CLEARING_WOBBLE_M),
            (
                "TOWN_PARCEL_MARGIN_M",
                timefly_core::settlement::params::TOWN_PARCEL_MARGIN_M as f32,
            ),
        ] {
            let line = format!("const {name}: f32 = {v:?};");
            assert!(src.contains(&line), "terrain.wesl lacks `{line}`");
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

    /// A ringed temple city's rings are marked `cells.w` 4 after the paved districts, and clear
    /// nothing: the paint lays the city's roofscape in them.
    #[test]
    fn a_ringed_citys_rings_are_marked_and_clear_nothing() {
        let centre = [0.0, 0.0];
        let district = rect(400.0, 0.0, 250.0, 250.0, 0.0);
        let ring = rect(300.0, 100.0, 900.0, 900.0, 0.2);
        let slots = land_slots_paved(&[district, ring], 0, 0, &[7], [1, 0], &[], centre);
        let rect0 = 1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS;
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
        let src = include_str!("../../assets/shaders/terrain.wesl");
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
        let rect0 = 1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS;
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
        let src = include_str!("../../assets/shaders/terrain.wesl");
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
        let src = include_str!("../../assets/shaders/terrain.wesl");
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
        let src = include_str!("../../assets/shaders/terrain.wesl");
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
        let rect0 = 1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS;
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
        let rect0 = 1 + CLEARING_BUCKET_SLOTS + CLEARING_REF_SLOTS;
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
