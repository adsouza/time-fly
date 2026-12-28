//! The field parcels the terrain paint lays out (M5 plan, Task 9), written twice: here and in
//! `assets/shaders/terrain.wesl` (`fields_at`), so the trees can stay off the farmed ones.
//!
//! - **Blocks.** The ground is cut into blocks about [`PARCEL_BLOCK_M`] across, their edges
//!   bent by low gradient noise ([`BLOCK_WARP_M`] over [`BLOCK_WARP_SCALE_M`]) so they wander as
//!   lanes do rather than running dead straight across the region.
//! - **Parcels.** Each block turns its own way and cuts strips about [`PARCEL_M`] long and wide,
//!   scaled independently along each axis by the block’s hashes.
//! - **Which are farmed.** A parcel's own hash `h` in [0, 1): crop below the cropland share,
//!   pasture below cropland plus pasture, left wild above.
//!
//! - **Off the sea's edge.** On the sea's shore, a parcel is farmed only where the lowest ground
//!   within [`FIELD_SEA_PROBE_M`] stands [`FIELD_SEA_CLEARANCE_M`] above the sea
//!   ([`sea_margin`]), so no field reaches the strip the swash washes over (it rises up to
//!   `SWASH_MAX_AMPLITUDE_M` and runs about `SWASH_PROBE_M` up a beach). The shader applies it
//!   where the unwarped shore flag is set, so lake shores and low plains inland keep their
//!   fields; the trees, which already keep off every farmed parcel, ignore it, so the strip is
//!   open ground (bug shot of the Strait of Gibraltar's shore at 500 years ago, 2026-12-04).
//!
//! Both copies use only `f32` arithmetic and [`hash3`]/[`gradient_noise3`], so they agree but
//! for points within float rounding of a parcel or block edge (the GPU's sine and cosine differ
//! from Rust's in the last bits).

use crate::region::noise::{gradient_noise3, hash3};

/// A parcel's nominal length and width (m).
pub const PARCEL_M: [f32; 2] = [95.0, 56.0];
/// Upper bound on a full parcel diagonal: hypot(95 × 1.4, 56 × 1.3) < 152 m.
pub const MAX_PARCEL_DIAGONAL_M: f32 = 152.0;
/// A block of parcels sharing one orientation (m).
pub const PARCEL_BLOCK_M: f32 = 700.0;
/// How far the block edges wander (m).
pub const BLOCK_WARP_M: f32 = 110.0;
/// The scale of the block edges' wander (m).
pub const BLOCK_WARP_SCALE_M: f32 = 1_900.0;
/// The share of crop and pasture together below which nothing is farmed.
pub const MIN_FARMED: f32 = 0.002;

/// The ground's height above the sea (m) over which fields fade in at the sea's shore: above
/// the swash's highest rise (0.5 m), with room to spare.
pub const FIELD_SEA_CLEARANCE_M: [f32; 2] = [0.75, 1.5];
/// How far (m) round a point the shore test looks for lower ground: past the swash's probe
/// (40 m) even on the diagonals between the four probes (70 m × cos 45° = 49 m).
pub const FIELD_SEA_PROBE_M: f32 = 70.0;
/// Ground this high (m) above the sea skips the shore test: within the probe of the sea it
/// would be steeper than any field.
pub const FIELD_SEA_CHECK_M: f32 = 15.0;

/// A wood's grassy margin beside a field: its mean depth (m), and how far along the edge its
/// line wanders before it turns back (m).
pub const WOOD_EDGE_M: f32 = 12.0;
pub const WOOD_EDGE_SCALE_M: f32 = 30.0;

/// The hash seeds, as the shader has them.
pub const SEED_WARP: [u32; 2] = [0x51a7e1, 0x51a7e2];
pub const SEED_ANGLE: u32 = 0x51a7e3;
pub const SEED_WIDTH: u32 = 0x51a7e6;
pub const SEED_SIZE: u32 = 0x51a7e5;
pub const SEED_GROUP: u32 = 0x51a7e8;
pub const SEED_FARMED: u32 = 0x51a7e7;
pub const SEED_WOOD_EDGE: u32 = 0x51a7eb;

/// A unit hash of a block or parcel, in [0, 1): `terrain.wesl`'s `unit_hash`.
pub fn unit_hash(cell: [i32; 2], seed: u32) -> f32 {
    (hash3([cell[0], cell[1], 0], seed) >> 8) as f32 / 16_777_216.0
}

/// Gradient noise at region-local `xz` on a `scale_m` lattice: `terrain.wesl`'s `brush`.
pub fn brush(xz: [f32; 2], scale_m: f32, seed: u32) -> f32 {
    let q = [xz[0] / scale_m, xz[1] / scale_m];
    let c = [q[0].floor(), q[1].floor()];
    gradient_noise3(
        [c[0] as i32, c[1] as i32, 0],
        [q[0] - c[0], q[1] - c[1], 0.37],
        seed,
    )
}

/// The block's coordinates: where `xz` falls on the warped block lattice, in blocks.
pub fn block_coords(xz: [f32; 2]) -> [f32; 2] {
    let w = [
        BLOCK_WARP_M * brush(xz, BLOCK_WARP_SCALE_M, SEED_WARP[0]),
        BLOCK_WARP_M * brush(xz, BLOCK_WARP_SCALE_M, SEED_WARP[1]),
    ];
    [
        (xz[0] + w[0]) / PARCEL_BLOCK_M,
        (xz[1] + w[1]) / PARCEL_BLOCK_M,
    ]
}

/// The parcel under region-local `xz` (m): its block, its cell in the block's turned frame and
/// its hash.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Parcel {
    pub block: [i32; 2],
    pub cell: [i32; 2],
    /// The parcel's hash, in [0, 1), against the crop and pasture shares.
    pub h: f32,
}

impl Parcel {
    /// What the parcel's own hashes are rolled from (its tilth, its crop, who works on it).
    pub fn key(&self) -> [i32; 2] {
        parcel_key(self.block, self.cell)
    }
}

/// The parcel under region-local `xz` (m).
pub fn parcel_at(xz: [f32; 2]) -> Parcel {
    parcel_frame(xz).0
}

/// Long axis of the painted rows, in radians from +x toward +z.
pub fn row_angle(block: [i32; 2]) -> f32 {
    unit_hash(block, SEED_ANGLE) * std::f32::consts::PI
}

/// Centre, unit long axis and half sizes of the regional field containing `xz`.
pub fn footprint(xz: [f32; 2]) -> (bevy_math::DVec2, bevy_math::DVec2, bevy_math::DVec2) {
    use bevy_math::Vec2;
    let (parcel, _, size) = parcel_frame(xz);
    let axis = Vec2::from_angle(row_angle(parcel.block));
    let mid = (Vec2::from_array(parcel.cell.map(|i| i as f32)) + 0.5) * Vec2::from_array(size);
    let centre = axis * mid.x + axis.perp() * mid.y;
    (
        centre.as_dvec2(),
        axis.as_dvec2(),
        Vec2::from_array(size).as_dvec2() * 0.5,
    )
}

/// A row centre clear of the shader's tracks and hedges. Returns the parcel
/// key and ripeness, excluding tilled soil. Callers also check cropland share.
pub fn planted_row(xz: [f32; 2], block: [i32; 2], half_length: f32) -> Option<([i32; 2], bool)> {
    let (parcel, q, size) = parcel_frame(xz);
    if parcel.block != block {
        return None;
    }
    let key = parcel_key(parcel.block, parcel.cell);
    let kind = unit_hash(key, 0x51a7e9);
    if kind < 0.33 {
        return None;
    }
    let b = block_coords(xz);
    for i in 0..2 {
        let edge = q[i] - parcel.cell[i] as f32 * size[i];
        let track = (b[i] - b[i].floor()) * PARCEL_BLOCK_M;
        let extent = if i == 0 { half_length } else { 0.4 };
        if edge.min(size[i] - edge) < 0.8 + extent
            || track.min(PARCEL_BLOCK_M - track) < 3.0 + half_length
        {
            return None;
        }
    }
    Some((key, kind >= 0.66))
}

/// The parcel under region-local `xz` (m), with `xz` in its block's turned frame and the
/// block's parcel size (m): `fields_at`'s `q` and `size`.
fn parcel_frame(xz: [f32; 2]) -> (Parcel, [f32; 2], [f32; 2]) {
    let b = block_coords(xz);
    let block = [b[0].floor() as i32, b[1].floor() as i32];
    let angle = row_angle(block);
    let axis = [angle.cos(), angle.sin()];
    let q = [
        xz[0] * axis[0] + xz[1] * axis[1],
        xz[0] * -axis[1] + xz[1] * axis[0],
    ];
    let size = [
        PARCEL_M[0] * (0.6 + 0.8 * unit_hash(block, SEED_SIZE)),
        PARCEL_M[1] * (0.7 + 0.6 * unit_hash(block, SEED_WIDTH)),
    ];
    let cell = [
        (q[0] / size[0]).floor() as i32,
        (q[1] / size[1]).floor() as i32,
    ];
    let parcel = Parcel {
        block,
        cell,
        h: parcel_hash(block, cell),
    };
    (parcel, q, size)
}

fn parcel_key(block: [i32; 2], cell: [i32; 2]) -> [i32; 2] {
    [
        cell[0].wrapping_add(block[0].wrapping_mul(4096)),
        cell[1].wrapping_add(block[1].wrapping_mul(4096)),
    ]
}

/// A parcel's hash against the crop and pasture shares.
fn parcel_hash(block: [i32; 2], cell: [i32; 2]) -> f32 {
    let keyed = parcel_key(block, cell);
    // Neighbours often share a holding. Split a uniform draw into independent
    // and grouped parcels, rescaling the independent part to retain area shares.
    let h = unit_hash(keyed, SEED_FARMED);
    if h < 0.0625 {
        h / 0.0625
    } else {
        unit_hash(keyed.map(|v| v.div_euclid(4)), SEED_GROUP)
    }
}

/// About how much of the wild parcels' ground lies in a wood's grassy margin where the farmed
/// share is `share`: the ground within the margin's mean depth (plus its fade) of a parcel's
/// edge, on a parcel of the nominal [`PARCEL_M`], times the chance that the parcel across that
/// edge is farmed. The trees and the painted wood divide by `1 − this` in the rest of the wild
/// ground, so their totals still follow the land use.
pub fn wood_margin_share(share: f32) -> f32 {
    let d = 2.0 * (WOOD_EDGE_M + 1.5);
    let [l, w] = PARCEL_M;
    let near_edge = 1.0 - ((l - d) * (w - d)) / (l * w);
    // Three quarters of edges stay within a 4x4 holding. If both parcels take its
    // shared draw, a wild parcel cannot have a farm across that edge.
    let independent = 1.0 - 0.75 * 0.9375 * 0.9375;
    near_edge * independent * share.clamp(0.0, 1.0)
}

/// Whether region-local `xz` (m) lies in a wood's grassy margin: in a wild parcel, within the
/// ragged line [`WOOD_EDGE_M`] × (1 + noise over [`WOOD_EDGE_SCALE_M`]) of its nearest edge
/// (plus the paint's 1.5 m fade), where the parcel across that edge is farmed. The paint draws
/// grass there and stops the painted wood (`fields_at`'s `margin`); the trees keep out of it too.
pub fn in_wood_margin(xz: [f32; 2], crop: f32, pasture: f32) -> bool {
    let share = crop + pasture;
    if share <= MIN_FARMED {
        return false;
    }
    let (parcel, q, size) = parcel_frame(xz);
    if parcel.h < share {
        return false;
    }
    let lo = [
        q[0] - parcel.cell[0] as f32 * size[0],
        q[1] - parcel.cell[1] as f32 * size[1],
    ];
    let hi = [
        (parcel.cell[0] + 1) as f32 * size[0] - q[0],
        (parcel.cell[1] + 1) as f32 * size[1] - q[1],
    ];
    // The nearest edge and the parcel across it, in the shader's order.
    let c = parcel.cell;
    let (mut across, mut d) = ([c[0] - 1, c[1]], lo[0]);
    if hi[0] < d {
        (across, d) = ([c[0] + 1, c[1]], hi[0]);
    }
    if lo[1] < d {
        (across, d) = ([c[0], c[1] - 1], lo[1]);
    }
    if hi[1] < d {
        across = [c[0], c[1] + 1];
    }
    let edge_dist = lo[0].min(hi[0]).min(lo[1].min(hi[1]));
    let ragged = WOOD_EDGE_M * (1.0 + brush(xz, WOOD_EDGE_SCALE_M, SEED_WOOD_EDGE));
    parcel_hash(parcel.block, across) < share && edge_dist < ragged + 1.5
}

/// Whether the parcel under region-local `xz` (m) is farmed (crop or pasture) where the land-use
/// shares are `crop` and `pasture`.
pub fn farmed(xz: [f32; 2], crop: f32, pasture: f32) -> bool {
    crop + pasture > MIN_FARMED && parcel_at(xz).h < crop + pasture
}

/// How much of the fields stays at region-local `xz` (m) on the sea's shore, 0..1, given the
/// ground's height above the sea `height_m` (the blended surface, 0 at the sea): a smoothstep
/// over [`FIELD_SEA_CLEARANCE_M`] of the lowest of the point and four points
/// [`FIELD_SEA_PROBE_M`] east, west, north and south of it. `terrain.wesl`'s `field_sea_margin`.
pub fn sea_margin(xz: [f32; 2], height_m: impl Fn([f32; 2]) -> f32) -> f32 {
    let r = FIELD_SEA_PROBE_M;
    let low = [[0.0, 0.0], [r, 0.0], [-r, 0.0], [0.0, r], [0.0, -r]]
        .into_iter()
        .map(|d| height_m([xz[0] + d[0], xz[1] + d[1]]))
        .fold(f32::INFINITY, f32::min);
    let [e0, e1] = FIELD_SEA_CLEARANCE_M;
    let t = ((low - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over many parcels, the farmed share follows crop plus pasture.
    #[test]
    fn the_farmed_share_follows_the_land_use() {
        for share in [0.0, 0.1, 0.5, 0.9, 1.0] {
            let n = 200;
            let mut hits = 0;
            for i in 0..n {
                for j in 0..n {
                    let xz = [i as f32 * 97.0 - 9_000.0, j as f32 * 89.0 - 9_000.0];
                    hits += usize::from(farmed(xz, share * 0.6, share * 0.4));
                }
            }
            let got = hits as f32 / (n * n) as f32;
            assert!((got - share).abs() < 0.04, "{share}: {got}");
        }
    }

    #[test]
    fn sparse_farms_usually_have_farmed_neighbours() {
        let (mut isolated, mut total) = (0, 0);
        let crop = |x, z| parcel_hash([0, 0], [x, z]) < 0.1;
        for x in -100..100 {
            for z in -100..100 {
                if crop(x, z) {
                    total += 1;
                    if !crop(x - 1, z) && !crop(x + 1, z) && !crop(x, z - 1) && !crop(x, z + 1) {
                        isolated += 1;
                    }
                }
            }
        }
        assert!(total > 3000 && isolated * 10 < total, "{isolated}/{total}");
    }

    /// Block edges wander: along a straight line across the region, the block index changes at
    /// points that are not all on the unwarped lattice.
    #[test]
    fn block_edges_wander() {
        let mut offsets = Vec::new();
        for k in 0..40 {
            let z = k as f32 * 450.0 - 9_000.0;
            let mut last = parcel_at([-350.0, z]).block[0];
            for step in 1..700 {
                let x = -350.0 + step as f32;
                let b = parcel_at([x, z]).block[0];
                if b != last {
                    offsets.push(x);
                    break;
                }
                last = b;
            }
        }
        let spread = offsets.iter().cloned().fold(f32::MIN, f32::max)
            - offsets.iter().cloned().fold(f32::MAX, f32::min);
        assert!(offsets.len() == 40 && spread > 60.0, "{offsets:?}");
    }

    /// The shader's copy has the same constants and seeds.
    #[test]
    fn the_shader_lays_out_the_same_parcels() {
        let wesl = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        let has = |s: String| assert!(wesl.contains(&s), "terrain.wesl lacks `{s}`");
        has(format!(
            "const PARCEL_M = vec2<f32>({:.1}, {:.1});",
            PARCEL_M[0], PARCEL_M[1]
        ));
        has(format!("const PARCEL_BLOCK_M: f32 = {PARCEL_BLOCK_M:.1};"));
        has(format!("const BLOCK_WARP_M: f32 = {BLOCK_WARP_M:.1};"));
        has(format!(
            "const BLOCK_WARP_SCALE_M: f32 = {BLOCK_WARP_SCALE_M:.1};"
        ));
        has(format!("lu.x + lu.y > {MIN_FARMED}"));
        has(format!(
            "const FIELD_SEA_CLEARANCE_M = vec2<f32>({:.2}, {:.2});",
            FIELD_SEA_CLEARANCE_M[0], FIELD_SEA_CLEARANCE_M[1]
        ));
        has(format!(
            "const FIELD_SEA_PROBE_M: f32 = {FIELD_SEA_PROBE_M:.1};"
        ));
        has(format!(
            "const FIELD_SEA_CHECK_M: f32 = {FIELD_SEA_CHECK_M:.1};"
        ));
        has(format!("crop + pasture <= {MIN_FARMED}"));
        has(format!("const WOOD_EDGE_M: f32 = {WOOD_EDGE_M:.1};"));
        has(format!(
            "const WOOD_MARGIN_NEAR_EDGE: f32 = {:.4};",
            wood_margin_share(1.0)
        ));
        has(format!(
            "const WOOD_EDGE_SCALE_M: f32 = {WOOD_EDGE_SCALE_M:.1};"
        ));
        // The three brushes, read together: their scales, and their seeds in the same order.
        has(
            "vec4<f32>(BLOCK_WARP_SCALE_M, BLOCK_WARP_SCALE_M, WOOD_EDGE_SCALE_M, 1.0),\n        \
             vec4<u32>("
                .into(),
        );
        has(format!(
            "vec4<u32>({:#x}u, {:#x}u, {:#x}u, 0u)",
            SEED_WARP[0], SEED_WARP[1], SEED_WOOD_EDGE
        ));
        for (seed, what) in [
            (SEED_ANGLE, "unit_hash(block"),
            (SEED_SIZE, "unit_hash(block"),
            (SEED_WIDTH, "unit_hash(block"),
            (SEED_FARMED, "unit_hash(keyed"),
            (SEED_GROUP, "unit_hash(group"),
        ] {
            has(format!("{what}, {seed:#x}u)"));
        }
    }

    /// The unit hash stays in [0, 1).
    #[test]
    fn unit_hash_is_a_unit() {
        for i in -50..50 {
            let h = unit_hash([i * 7919, -i * 104_729], SEED_FARMED);
            assert!((0.0..1.0).contains(&h));
        }
    }

    /// A wood's margin is the strip of a wild parcel along its nearest edge, as deep as the
    /// ragged line there, and only where the parcel across that edge is farmed.
    #[test]
    fn a_woods_margin_follows_its_farmed_neighbours_edge() {
        use bevy_math::DVec2;
        let (crop, pasture) = (0.25, 0.15);
        let (mut margin, mut wood) = (0, 0);
        for i in 0..300 {
            for j in 0..300 {
                let xz = [i as f32 * 7.3 - 900.0, j as f32 * 6.1 - 700.0];
                let got = in_wood_margin(xz, crop, pasture);
                assert!(!in_wood_margin(xz, 0.001, 0.001));
                if farmed(xz, crop, pasture) {
                    assert!(!got, "{xz:?} is farmed");
                    continue;
                }
                let parcel = parcel_at(xz);
                let (centre, axis, half) = footprint(xz);
                let from = DVec2::new(f64::from(xz[0]), f64::from(xz[1])) - centre;
                let (u, v) = (from.dot(axis), from.dot(axis.perp()));
                let [x, z] = parcel.cell;
                let mut sides = [
                    (half.x + u, [x - 1, z]),
                    (half.x - u, [x + 1, z]),
                    (half.y + v, [x, z - 1]),
                    (half.y - v, [x, z + 1]),
                ];
                sides.sort_by(|a, b| a.0.total_cmp(&b.0));
                let (edge, across) = sides[0];
                let line = f64::from(
                    WOOD_EDGE_M * (1.0 + brush(xz, WOOD_EDGE_SCALE_M, SEED_WOOD_EDGE)) + 1.5,
                );
                // Within rounding of a corner's diagonal or of the line itself.
                if sides[1].0 - edge < 0.05 || (edge - line).abs() < 0.05 {
                    continue;
                }
                let beside_a_field = parcel_hash(parcel.block, across) < crop + pasture;
                assert_eq!(
                    got,
                    beside_a_field && edge < line,
                    "{xz:?}: {edge} of {line}"
                );
                margin += usize::from(got);
                wood += usize::from(!got);
            }
        }
        assert!(margin > 2_000 && wood > 10_000, "{margin} {wood}");
    }
}
