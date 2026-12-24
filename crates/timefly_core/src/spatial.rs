//! The shared settlement and plant lattice (M4 design §5.4, ruling R2): one point per cell of a cube-face lattice in
//! the era frame, jittered within its cell from the cell's seed.
//!
//! Each class's lattice divides every cube face into `n × n` cells of the gnomonic face
//! coordinates, `n = round(2R / cell_m)`, so a cell is `cell_m` wide at a face centre and
//! narrower elsewhere (down to a third radially at a corner; [`LatticeCell::area_m2`]). The
//! projection is [`crate::cube`]'s, the one the globe's cube maps use.
//!
//! A cell's point is a pure function of `(face, i, j)` and the class: `seed = hash3([face, i,
//! j], lattice_salt(cell_m))`, and the jitter comes from the seed. So overlapping regions in
//! one era list the same cells, with the same directions and seeds, bit for bit. Only the test
//! of which cells a tile holds (the point's region-local position, through
//! [`FrameBasis::dir_to_local`]) depends on the region.
//!
//! Every point lies inside its own cell, and the cells of the six faces tile the sphere, so a
//! point is listed once, even across face seams and at corners; no neighbour walk is needed.

use crate::cube::{CubeFace, coords_on_face, face_coords_dir};
use crate::geo::RenderDir;
use crate::region::grid::{ECOLOGY_CONTINENT, Field, RegionGrid, ecology_shore};
use crate::region::shore::{SHORE_STEPS, ShoreGround, ShoreLevels};
use crate::terrain::{blend_weight, taps};
pub const LATTICE_SEED: u32 = 0x7E6E_7A71;
use crate::region::frame::{EARTH_RADIUS_M, FrameBasis};
use crate::region::noise::hash3;

/// A square tile of region-local ground: `x` in `[min_m[0], min_m[0] + size_m)` and `z` in
/// `[min_m[1], min_m[1] + size_m)` (half-open, so tiles sharing an edge share no point).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TileRect {
    pub min_m: [f64; 2],
    pub size_m: f64,
}

impl TileRect {
    /// Whether region-local `(x, z)` lies in the tile.
    pub fn contains(&self, x_m: f64, z_m: f64) -> bool {
        let [x0, z0] = self.min_m;
        x_m >= x0 && x_m < x0 + self.size_m && z_m >= z0 && z_m < z0 + self.size_m
    }
}

/// One lattice cell whose point falls in a tile: the cube face (`CubeFace as u8`), the cell's
/// column and row on it, the point's era-frame direction and the cell's seed.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LatticeCell {
    pub face: u8,
    pub ij: [i64; 2],
    pub dir: RenderDir,
    pub seed: u32,
}

/// The seed stream of a cell's jitter along the face's `s` axis ([`seed_unit`]).
pub const STREAM_JITTER_S: u32 = 0;
/// The seed stream of a cell's jitter along the face's `t` axis.
pub const STREAM_JITTER_T: u32 = 1;

/// The salt a lattice of `cell_m` hashes its cells with: each class (each cell size) gets its
/// own, so different classes' cells are uncorrelated.
pub fn lattice_salt(cell_m: f64) -> u32 {
    let bits = cell_m.to_bits();
    hash3([bits as i32, (bits >> 32) as i32, 0], LATTICE_SEED)
}

/// An independent uniform value in `(0, 1)` from a cell seed, one per `stream`: the jitter
/// uses streams 0 and 1, and placement (Task 9) picks the keep test, kind, height and yaw from
/// further streams, so none of them correlates with the point's place in its cell.
pub fn seed_unit(seed: u32, stream: u32) -> f64 {
    let h = hash3([seed as i32, stream as i32, 0x51ED], LATTICE_SEED);
    (f64::from(h >> 8) + 0.5) / f64::from(1u32 << 24)
}

/// Cells per cube-face side for a lattice of `cell_m` (m at a face centre).
pub fn cells_per_face(cell_m: f64) -> i64 {
    (2.0 * EARTH_RADIUS_M / cell_m).round() as i64
}

impl LatticeCell {
    /// The ground area (m²) a cell of a `cell_m` lattice covers around this point: the
    /// face-centre cell's `(2R / n)²` shrunk by the gnomonic projection's `cos³θ`. Density per
    /// hectare times this area is the cell's expected plant count.
    pub fn area_m2(&self, cell_m: f64) -> f64 {
        let spacing = 2.0 * EARTH_RADIUS_M / cells_per_face(cell_m) as f64;
        let face = CubeFace::ALL[usize::from(self.face)];
        let (s, t) = coords_on_face(face, self.dir).unwrap_or((0.0, 0.0));
        spacing * spacing / (1.0 + s * s + t * t).powf(1.5)
    }
}

/// Cell `ij` of `face` on a lattice of `n` cells per face side hashed with `salt`
/// ([`lattice_salt`]): its seed, and its point jittered within it from the seed. A pure function
/// of its arguments, so a cell's neighbours (Task 10's boulder clusters) are found by index.
pub fn cell_at(face: CubeFace, ij: [i64; 2], n: i64, salt: u32) -> LatticeCell {
    let [i, j] = ij;
    let seed = hash3([face as i32, i as i32, j as i32], salt);
    let s = 2.0 * (i as f64 + seed_unit(seed, STREAM_JITTER_S)) / n as f64 - 1.0;
    let t = 2.0 * (j as f64 + seed_unit(seed, STREAM_JITTER_T)) / n as f64 - 1.0;
    LatticeCell {
        face: face as u8,
        ij,
        dir: face_coords_dir(face, s, t),
        seed,
    }
}

/// Below this component along a face's axis, a tile's boundary point is too far round the
/// sphere for that face to hold any of the tile (a point on a face has at least `1/√3`).
const MIN_AXIS_COMPONENT: f64 = 0.1;

/// The cell-index rectangle `[i0, i1] × [j0, j1]` of `face` that can hold a point of the tile
/// whose boundary directions are `boundary`, or `None` when the face holds none of it.
fn face_index_range(face: CubeFace, boundary: &[RenderDir], n: i64) -> Option<[i64; 4]> {
    let (mut s0, mut s1, mut t0, mut t1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &d in boundary {
        if d.0.dot(face_coords_dir(face, 0.0, 0.0).0) < MIN_AXIS_COMPONENT {
            return None;
        }
        let (s, t) = coords_on_face(face, d)?;
        (s0, s1, t0, t1) = (s0.min(s), s1.max(s), t0.min(t), t1.max(t));
    }
    if s1 < -1.0 || s0 > 1.0 || t1 < -1.0 || t0 > 1.0 {
        return None;
    }
    // One cell of margin covers the boundary's bend between samples (they are at most a cell
    // apart, and the bend is far below a cell).
    let index = |c: f64| ((c + 1.0) / 2.0 * n as f64).floor() as i64;
    let clamp = |i: i64| i.clamp(0, n - 1);
    Some([
        clamp(index(s0) - 1),
        clamp(index(s1) + 1),
        clamp(index(t0) - 1),
        clamp(index(t1) + 1),
    ])
}

/// The cells of a `cell_m` lattice whose jittered point falls in the region-local `tile`.
///
/// The tile's boundary, sampled at most a cell apart, is projected onto each cube face's plane;
/// its bounding box there (plus a cell) bounds the face's cells that can hold a tile point, and
/// each candidate's point is kept if it projects into the tile. Tiles are meant to be small
/// (the plan's are 16–256 m); one spanning more than a few hundred kilometres is not supported.
pub fn lattice_cells(
    basis: &FrameBasis,
    tile: TileRect,
    cell_m: f64,
) -> impl Iterator<Item = LatticeCell> + Send + Sync + use<> {
    lattice_cells_salted(basis, tile, cell_m, lattice_salt(cell_m))
}

/// [`lattice_cells`] hashed with another `salt`: the same face mapping and jitter, with seeds
/// uncorrelated with the plants' (the settlement lattice, M5 Task 10).
pub fn lattice_cells_salted(
    basis: &FrameBasis,
    tile: TileRect,
    cell_m: f64,
    salt: u32,
) -> impl Iterator<Item = LatticeCell> + Send + Sync + use<> {
    lattice_cells_seeded(basis, tile, cell_m, salt, |_| true)
}

/// [`lattice_cells_salted`], keeping only the cells whose seed passes `keep`, which is asked
/// before a cell's point is found (a sparse pick from a wide tile skips most of the work).
pub fn lattice_cells_seeded<K: Fn(u32) -> bool + Copy + Send + Sync + 'static>(
    basis: &FrameBasis,
    tile: TileRect,
    cell_m: f64,
    salt: u32,
    keep: K,
) -> impl Iterator<Item = LatticeCell> + Send + Sync + use<K> {
    let n = cells_per_face(cell_m);
    assert!(
        (1..i64::from(i32::MAX)).contains(&n) && tile.size_m.is_finite() && tile.size_m >= 0.0,
        "lattice cell {cell_m} m or tile {tile:?} out of range"
    );
    let per_edge = ((tile.size_m / cell_m).ceil() as usize).clamp(1, 1 << 16);
    let [x0, z0] = tile.min_m;
    let mut boundary = Vec::with_capacity(4 * per_edge);
    for k in 0..per_edge {
        let a = tile.size_m * k as f64 / per_edge as f64;
        let b = tile.size_m - a;
        for (x, z) in [
            (x0 + a, z0),
            (x0 + tile.size_m, z0 + a),
            (x0 + b, z0 + tile.size_m),
            (x0, z0 + b),
        ] {
            boundary.push(basis.local_to_dir(x, z));
        }
    }
    let ranges: Vec<(CubeFace, [i64; 4])> = CubeFace::ALL
        .iter()
        .filter_map(|&f| face_index_range(f, &boundary, n).map(|r| (f, r)))
        .collect();
    let basis = *basis;
    ranges
        .into_iter()
        .flat_map(move |(face, [i0, i1, j0, j1])| {
            (j0..=j1).flat_map(move |j| {
                (i0..=i1).filter_map(move |i| {
                    if !keep(hash3([face as i32, i as i32, j as i32], salt)) {
                        return None;
                    }
                    let cell = cell_at(face, [i, j], n, salt);
                    let (x, z) = basis.dir_to_local(cell.dir)?;
                    tile.contains(x, z).then_some(cell)
                })
            })
        })
}

pub const STREAM_FIELD: u32 = 6;
pub const STREAM_TAP: u32 = 7;
/// The texel a cell's categories come from: the inner or apron field by the blend weight, then
/// one of its four bilinear taps with probability its weight, both from the cell's seed.
pub(crate) fn pick_texel(grid: &RegionGrid, x: f64, z: f64, seed: u32) -> (&Field, usize) {
    let s = f64::from(blend_weight(grid, x, z));
    let f = if seed_unit(seed, STREAM_FIELD) < s {
        &grid.apron
    } else {
        &grid.inner
    };
    let (idx, fu, fv) = taps(f, x, z);
    let (fu, fv) = (f64::from(fu), f64::from(fv));
    let w = [
        (1.0 - fu) * (1.0 - fv),
        fu * (1.0 - fv),
        (1.0 - fu) * fv,
        fu * fv,
    ];
    let u = seed_unit(seed, STREAM_TAP);
    let mut acc = 0.0;
    for k in 0..3 {
        acc += w[k];
        if u < acc {
            return (f, idx[k]);
        }
    }
    (f, idx[3])
}

/// A byte of every texel (`byte(field, index)`, over 255) read bilinearly in each field and
/// blended between them as [`crate::terrain::blended_height_m`] blends heights.
pub fn blended_byte(grid: &RegionGrid, x: f64, z: f64, byte: impl Fn(&Field, usize) -> u8) -> f32 {
    let read = |f: &Field| {
        let ([i00, i10, i01, i11], fu, fv) = taps(f, x, z);
        let at = |i: usize| f32::from(byte(f, i)) / 255.0;
        let top = at(i00) + (at(i10) - at(i00)) * fu;
        let bottom = at(i01) + (at(i11) - at(i01)) * fu;
        top + (bottom - top) * fv
    };
    let s = blend_weight(grid, x, z);
    let (hi, ha) = (read(&grid.inner), read(&grid.apron));
    hi + (ha - hi) * s
}

/// What the sea's shore is made of at a point, by the texels round it that record it
/// ([`crate::region::shore`]); all 0 where none does.
pub fn shore_ground(grid: &RegionGrid, x: f64, z: f64) -> ShoreGround {
    // Levels as whole parts of a byte.
    const STEP: u8 = 255 / SHORE_STEPS;
    let read = |byte: fn(ShoreLevels) -> u8| {
        blended_byte(grid, x, z, |f, i| {
            ecology_shore(f.ecology()[i][ECOLOGY_CONTINENT]).map_or(0, byte)
        })
    };
    let known = read(|_| 255);
    if known <= 0.0 {
        return ShoreGround::default();
    }
    let rock = read(|s| s.rock * STEP) / known;
    let shingle = read(|s| s.shingle * STEP) / known;
    ShoreGround {
        sand: (1.0 - rock - shingle).max(0.0),
        shingle,
        rock,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::frame::RegionFrame;
    use crate::vegetation::kinds::SizeClass;
    use bevy_math::DVec3;
    use proptest::prelude::*;
    use std::collections::{HashMap, HashSet};

    /// The (cell, tile) pairs of the plan's classes.
    const CLASS_TILES: [(f64, f64); 4] = [(4.5, 256.0), (2.5, 64.0), (0.8, 16.0), (5.0, 128.0)];

    fn basis_at(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    fn basis_toward(d: DVec3) -> FrameBasis {
        RegionFrame {
            center: RenderDir(d.normalize()),
        }
        .basis()
    }

    fn keys(cells: &[LatticeCell]) -> HashSet<(u8, [i64; 2])> {
        cells.iter().map(|c| (c.face, c.ij)).collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(24)))]

        #[test]
        fn lattice_cells_partition_the_plane(
            lat in -89.0f64..89.0,
            lon in -180.0f64..180.0,
            x0 in -150_000.0f64..150_000.0,
            z0 in -150_000.0f64..150_000.0,
            class in 0usize..4,
        ) {
            let (cell, size) = CLASS_TILES[class];
            let b = basis_at(lat, lon);
            let union = TileRect { min_m: [x0, z0], size_m: 2.0 * size };
            let all: Vec<LatticeCell> = lattice_cells(&b, union, cell).collect();
            prop_assert!(all.len() as f64 > 2.0 * (size / cell).powi(2), "{} cells", all.len());
            let mut seen: HashMap<(u8, [i64; 2]), LatticeCell> = HashMap::new();
            for (dx, dz) in [(0.0, 0.0), (size, 0.0), (0.0, size), (size, size)] {
                let quarter = TileRect { min_m: [x0 + dx, z0 + dz], size_m: size };
                for c in lattice_cells(&b, quarter, cell) {
                    prop_assert!(seen.insert((c.face, c.ij), c).is_none(), "{c:?} in two tiles");
                }
            }
            prop_assert_eq!(seen.len(), all.len());
            for c in &all {
                prop_assert_eq!(seen.get(&(c.face, c.ij)), Some(c));
            }
        }
    }

    #[test]
    fn lattice_cells_agree_between_regions() {
        // Two regions 100 km apart (east-west at 47°N), and the 256 m square around a point
        // between them, as region A tiles it.
        let a = RegionFrame {
            center: geo_to_render(latlon_to_geo(47.0, 8.0)),
        };
        let b_centre = a.local_to_dir(100_000.0, 0.0);
        let b = RegionFrame { center: b_centre };
        let (ba, bb) = (a.basis(), b.basis());
        let tile_a = TileRect {
            min_m: [48_000.0, -1_000.0],
            size_m: 256.0,
        };
        let cell = SizeClass::Tree.cell_m();
        let from_a: Vec<LatticeCell> = lattice_cells(&ba, tile_a, cell).collect();
        assert!(from_a.len() > 2_000, "{} cells", from_a.len());
        // Region B tiles a square covering A's square in its own coordinates.
        let corners = [(0.0, 0.0), (256.0, 0.0), (0.0, 256.0), (256.0, 256.0)];
        let local_b: Vec<(f64, f64)> = corners
            .iter()
            .map(|(dx, dz)| {
                let d = ba.local_to_dir(tile_a.min_m[0] + dx, tile_a.min_m[1] + dz);
                bb.dir_to_local(d).unwrap()
            })
            .collect();
        let min_x = local_b.iter().map(|p| p.0).fold(f64::MAX, f64::min) - 20.0;
        let min_z = local_b.iter().map(|p| p.1).fold(f64::MAX, f64::min) - 20.0;
        let max_x = local_b.iter().map(|p| p.0).fold(f64::MIN, f64::max) + 20.0;
        let max_z = local_b.iter().map(|p| p.1).fold(f64::MIN, f64::max) + 20.0;
        let tile_b = TileRect {
            min_m: [min_x, min_z],
            size_m: (max_x - min_x).max(max_z - min_z),
        };
        let from_b: HashMap<(u8, [i64; 2]), LatticeCell> = lattice_cells(&bb, tile_b, cell)
            .map(|c| ((c.face, c.ij), c))
            .collect();
        for c in &from_a {
            let other = from_b
                .get(&(c.face, c.ij))
                .unwrap_or_else(|| panic!("region B misses {c:?}"));
            assert_eq!(other.seed, c.seed);
            assert!((other.dir.0 - c.dir.0).length() < 1e-9);
        }
        // And every B cell whose point A places in its square is one A listed.
        let in_a = from_b
            .values()
            .filter(|c| {
                let (x, z) = ba.dir_to_local(c.dir).unwrap();
                tile_a.contains(x, z)
            })
            .count();
        assert_eq!(in_a, from_a.len());
    }

    /// Checks a tile straddling a face seam or corner: no duplicates, no gaps, the right count.
    fn check_seam_tile(basis: FrameBasis, faces_wanted: usize) {
        let cell = SizeClass::Tree.cell_m();
        let size = 1024.0;
        let tile = TileRect {
            min_m: [-size / 2.0, -size / 2.0],
            size_m: size,
        };
        let cells: Vec<LatticeCell> = lattice_cells(&basis, tile, cell).collect();
        let faces: HashSet<u8> = cells.iter().map(|c| c.face).collect();
        assert_eq!(faces.len(), faces_wanted, "the tile must straddle the seam");
        assert_eq!(keys(&cells).len(), cells.len(), "a cell listed twice");
        // The cells' ground areas add up to the tile's: a missing or doubled strip of cells
        // along the seam (4.5 m × 1,024 m, 0.44% of the tile) would show.
        let area: f64 = cells.iter().map(|c| c.area_m2(cell)).sum();
        let rel = area / (size * size) - 1.0;
        assert!(rel.abs() < 0.002, "cell areas sum to {area} m² ({rel:+.4})");
        // No two points coincide, and no probe is farther than one cell from a point.
        let local: Vec<(f64, f64)> = cells
            .iter()
            .map(|c| basis.dir_to_local(c.dir).unwrap())
            .collect();
        let bucket = |x: f64, z: f64| ((x / cell).floor() as i64, (z / cell).floor() as i64);
        let mut grid: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
        for &(x, z) in &local {
            grid.entry(bucket(x, z)).or_default().push((x, z));
        }
        let nearest = |x: f64, z: f64, skip_self: bool| {
            let (bx, bz) = bucket(x, z);
            let mut best = f64::MAX;
            for dx in -3..=3 {
                for dz in -3..=3 {
                    for &(px, pz) in grid.get(&(bx + dx, bz + dz)).into_iter().flatten() {
                        let d = (px - x).hypot(pz - z);
                        if !(skip_self && d == 0.0) {
                            best = best.min(d);
                        }
                    }
                }
            }
            best
        };
        for &(x, z) in &local {
            assert!(nearest(x, z, true) > 1e-6, "two points at ({x}, {z})");
        }
        let margin = 2.0 * cell;
        let steps = ((size - 2.0 * margin) / (cell / 2.0)) as i64;
        for a in 0..=steps {
            for b in 0..=steps {
                let x = -size / 2.0 + margin + a as f64 * cell / 2.0;
                let z = -size / 2.0 + margin + b as f64 * cell / 2.0;
                let d = nearest(x, z, false);
                assert!(d <= cell, "a gap at ({x}, {z}): nearest point {d} m away");
            }
        }
    }

    #[test]
    fn lattice_cells_cross_cube_face_seams() {
        // The +X/+Z edge, and the +X/+Y/+Z corner.
        check_seam_tile(basis_toward(DVec3::new(1.0, 0.3, 1.0)), 2);
        check_seam_tile(basis_toward(DVec3::new(1.0, 1.0, 1.0)), 3);
        check_seam_tile(basis_toward(DVec3::new(-1.0, -1.0, 1.0)), 3);
    }

    #[test]
    fn a_cells_point_lies_in_its_own_cell() {
        let b = basis_at(-33.9, 151.2);
        let cell = SizeClass::Shrub.cell_m();
        let n = cells_per_face(cell);
        let tile = TileRect {
            min_m: [1_000.0, 2_000.0],
            size_m: 64.0,
        };
        let cells: Vec<LatticeCell> = lattice_cells(&b, tile, cell).collect();
        assert!(!cells.is_empty());
        for c in cells {
            let (s, t) = coords_on_face(CubeFace::ALL[usize::from(c.face)], c.dir).unwrap();
            let index = |v: f64| ((v + 1.0) / 2.0 * n as f64).floor() as i64;
            assert_eq!([index(s), index(t)], c.ij, "{c:?}");
            assert_eq!(
                c.seed,
                hash3(
                    [i32::from(c.face), c.ij[0] as i32, c.ij[1] as i32],
                    lattice_salt(cell)
                )
            );
            let (x, z) = b.dir_to_local(c.dir).unwrap();
            assert!(tile.contains(x, z));
        }
    }

    #[test]
    fn a_face_centre_cell_is_cell_m_wide() {
        for class in SizeClass::ALL {
            let cell = class.cell_m();
            let spacing = 2.0 * EARTH_RADIUS_M / cells_per_face(cell) as f64;
            assert!((spacing / cell - 1.0).abs() < 1e-6, "{class:?}: {spacing}");
        }
        // The salts differ per class, and seed streams are uniform in (0, 1).
        let salts: HashSet<u32> = SizeClass::ALL
            .iter()
            .map(|c| lattice_salt(c.cell_m()))
            .collect();
        assert_eq!(salts.len(), 4);
        let mean: f64 = (0..10_000u32).map(|s| seed_unit(s, 2)).sum::<f64>() / 10_000.0;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
    }
}
