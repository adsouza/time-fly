//! A rock feature's mesh (voxel plan, Task 2): naive surface nets over the feature's own grid.
//!
//! - **The grid.** The feature's local bounding box ([`RockFeature::local_bounds`]), widened by
//!   [`MARGIN_CELLS`] cells on every side, in cubic cells of [`cell_m`]: a share of its largest
//!   extent within [`CELL_RANGE_M`]. The distance is positive all round the grid's edge, so
//!   every edge the surface crosses is interior and the mesh is closed.
//! - **Samples.** Each grid point reads [`shape::distance_banded`] with a band of two cells:
//!   points far from the body's surface skip the noise but keep the sign, and both ends of
//!   every crossed edge read the exact distance.
//! - **Surface nets.** Every cell whose corners change sign holds one vertex, the mean of its
//!   crossed edges' linear crossings; every crossed edge makes a quad of the four cells round
//!   it, wound so its front faces out (toward positive distance), split along its shorter
//!   diagonal. Normals are the distance's gradient at the vertex.
//! - **Resumable.** [`Mesher::step`] samples a bounded number of points and returns, so the
//!   web's frame budget can slice a feature over several frames; [`mesh`] runs it whole.
//!
//! Positions and normals are in the feature's own frame (m): the shell turns and places it.

use bevy_math::Vec3;

use super::RockFeature;
use super::shape;

/// The grid's cell is this share of the feature's largest extent...
pub const CELL_SHARE: f32 = 1.0 / 36.0;
/// ...within this range (m).
pub const CELL_RANGE_M: [f32; 2] = [0.3, 1.0];
/// Cells of margin round the feature's bounds.
pub const MARGIN_CELLS: u32 = 2;
/// No mesh holds more vertices than this (the largest feature at the finest cell stays well
/// under it; a mesh that would exceed it is cut short, `mesh_counts_stay_bounded`).
pub const MAX_ROCK_VERTICES: usize = 60_000;

/// A feature's mesh, in its own frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RockMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Triangles, wound counter-clockwise seen from outside.
    pub indices: Vec<u32>,
}

/// The grid's cell (m) for `f` (module docs).
pub fn cell_m(f: &RockFeature) -> f32 {
    let (lo, hi) = f.local_bounds();
    ((hi - lo).max_element() * CELL_SHARE).clamp(CELL_RANGE_M[0], CELL_RANGE_M[1])
}

/// A feature being meshed: its grid and the samples taken so far.
#[derive(Clone, Debug)]
pub struct Mesher {
    feature: RockFeature,
    cell: f32,
    origin: Vec3,
    /// Grid points per axis.
    n: [u32; 3],
    values: Vec<f32>,
}

impl Mesher {
    pub fn new(feature: &RockFeature) -> Mesher {
        let cell = cell_m(feature);
        let (lo, hi) = feature.local_bounds();
        let m = MARGIN_CELLS as f32 * cell;
        let origin = lo - Vec3::splat(m);
        let span = hi - lo + Vec3::splat(2.0 * m);
        let n = [0, 1, 2].map(|a| (span[a] / cell).ceil() as u32 + 1);
        let total = n.iter().map(|&k| k as usize).product();
        Mesher {
            feature: *feature,
            cell,
            origin,
            n,
            values: Vec::with_capacity(total),
        }
    }

    /// Grid points in all.
    pub fn points(&self) -> usize {
        self.n.iter().map(|&k| k as usize).product()
    }

    fn point(&self, i: u32, j: u32, k: u32) -> Vec3 {
        self.origin + Vec3::new(i as f32, j as f32, k as f32) * self.cell
    }

    fn index(&self, i: u32, j: u32, k: u32) -> usize {
        ((k * self.n[1] + j) * self.n[0] + i) as usize
    }

    /// Samples up to `max_points` more grid points; `true` once every point is sampled.
    pub fn step(&mut self, max_points: usize) -> bool {
        let total = self.points();
        let end = self.values.len().saturating_add(max_points).min(total);
        let band = 2.0 * self.cell;
        for idx in self.values.len()..end {
            let i = (idx % self.n[0] as usize) as u32;
            let j = ((idx / self.n[0] as usize) % self.n[1] as usize) as u32;
            let k = (idx / (self.n[0] as usize * self.n[1] as usize)) as u32;
            let q = self.point(i, j, k);
            self.values
                .push(shape::distance_banded(&self.feature, q, band));
        }
        self.values.len() == total
    }

    /// The mesh, sampling whatever is left first.
    pub fn finish(mut self) -> RockMesh {
        self.step(usize::MAX);
        let [nx, ny, nz] = self.n;
        let v = |m: &Mesher, i: u32, j: u32, k: u32| m.values[m.index(i, j, k)];
        // One vertex per cell the surface crosses, indexed by cell.
        let cells = ((nx - 1) * (ny - 1) * (nz - 1)) as usize;
        let cell_index = |i: u32, j: u32, k: u32| ((k * (ny - 1) + j) * (nx - 1) + i) as usize;
        let mut vertex_of = vec![u32::MAX; cells];
        let mut mesh = RockMesh::default();
        const CORNERS: [[u32; 3]; 8] = [
            [0, 0, 0],
            [1, 0, 0],
            [0, 1, 0],
            [1, 1, 0],
            [0, 0, 1],
            [1, 0, 1],
            [0, 1, 1],
            [1, 1, 1],
        ];
        const EDGES: [[usize; 2]; 12] = [
            [0, 1],
            [2, 3],
            [4, 5],
            [6, 7],
            [0, 2],
            [1, 3],
            [4, 6],
            [5, 7],
            [0, 4],
            [1, 5],
            [2, 6],
            [3, 7],
        ];
        let eps = 0.25 * self.cell;
        'cells: for k in 0..nz - 1 {
            for j in 0..ny - 1 {
                for i in 0..nx - 1 {
                    let d = CORNERS.map(|c| v(&self, i + c[0], j + c[1], k + c[2]));
                    let inside = d.iter().filter(|&&x| x < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    if mesh.positions.len() >= MAX_ROCK_VERTICES {
                        break 'cells;
                    }
                    let (mut sum, mut count) = (Vec3::ZERO, 0.0);
                    for [a, b] in EDGES {
                        if (d[a] < 0.0) == (d[b] < 0.0) {
                            continue;
                        }
                        let t = d[a] / (d[a] - d[b]);
                        let pa = Vec3::from_array(CORNERS[a].map(|c| c as f32));
                        let pb = Vec3::from_array(CORNERS[b].map(|c| c as f32));
                        sum += pa + (pb - pa) * t;
                        count += 1.0;
                    }
                    let p = self.point(i, j, k) + sum / count * self.cell;
                    let n = shape::gradient(&self.feature, p, eps);
                    vertex_of[cell_index(i, j, k)] = mesh.positions.len() as u32;
                    mesh.positions.push(p.to_array());
                    mesh.normals.push(n.to_array());
                }
            }
        }
        // A quad round every crossed edge whose four cells all hold a vertex.
        let quad = |m: &mut RockMesh, c: [(u32, u32, u32); 4], outward_first: bool| {
            let ids = c.map(|(i, j, k)| vertex_of[cell_index(i, j, k)]);
            if ids.contains(&u32::MAX) {
                return;
            }
            let ids = if outward_first {
                ids
            } else {
                [ids[0], ids[3], ids[2], ids[1]]
            };
            let p = ids.map(|id| Vec3::from_array(m.positions[id as usize]));
            if p[0].distance_squared(p[2]) <= p[1].distance_squared(p[3]) {
                m.indices
                    .extend([ids[0], ids[1], ids[2], ids[0], ids[2], ids[3]]);
            } else {
                m.indices
                    .extend([ids[0], ids[1], ids[3], ids[1], ids[2], ids[3]]);
            }
        };
        for k in 1..nz - 1 {
            for j in 1..ny - 1 {
                for i in 1..nx - 1 {
                    let here = v(&self, i, j, k) < 0.0;
                    // The +x edge: cells round it in the y–z plane.
                    if i + 1 < nx && here != (v(&self, i + 1, j, k) < 0.0) {
                        quad(
                            &mut mesh,
                            [(i, j - 1, k - 1), (i, j, k - 1), (i, j, k), (i, j - 1, k)],
                            here,
                        );
                    }
                    if j + 1 < ny && here != (v(&self, i, j + 1, k) < 0.0) {
                        quad(
                            &mut mesh,
                            [(i - 1, j, k - 1), (i - 1, j, k), (i, j, k), (i, j, k - 1)],
                            here,
                        );
                    }
                    if k + 1 < nz && here != (v(&self, i, j, k + 1) < 0.0) {
                        quad(
                            &mut mesh,
                            [(i - 1, j - 1, k), (i, j - 1, k), (i, j, k), (i - 1, j, k)],
                            here,
                        );
                    }
                }
            }
        }
        mesh
    }
}

/// `f`'s whole mesh.
pub fn mesh(f: &RockFeature) -> RockMesh {
    Mesher::new(f).finish()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::voxel::testkit::every_kind;

    #[test]
    fn meshes_are_closed_and_wound_outward() {
        for f in every_kind() {
            let m = mesh(&f);
            assert!(
                m.indices.len() >= 300,
                "{:?}: {} indices",
                f.kind,
                m.indices.len()
            );
            // Closed and consistently wound: every directed edge is matched by its reverse.
            let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
            for t in m.indices.chunks(3) {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
            }
            let open = edges.values().filter(|&&c| c != 0).count();
            assert_eq!(open, 0, "{:?}: {open} unmatched edges", f.kind);
            // Outward: the faces' normals agree with the distance's gradient.
            let (mut agree, mut total) = (0, 0);
            for t in m.indices.chunks(3) {
                let p = [t[0], t[1], t[2]].map(|i| Vec3::from_array(m.positions[i as usize]));
                let n = (p[1] - p[0]).cross(p[2] - p[0]);
                if n.length() < 1e-6 {
                    continue;
                }
                let g = shape::gradient(&f, (p[0] + p[1] + p[2]) / 3.0, 0.05);
                total += 1;
                agree += usize::from(n.dot(g) > 0.0);
            }
            assert!(
                agree * 100 >= total * 97,
                "{:?}: {agree} of {total} outward",
                f.kind
            );
        }
    }

    #[test]
    fn vertices_lie_on_the_surface_and_normals_point_out() {
        for f in every_kind() {
            let m = mesh(&f);
            let c = cell_m(&f);
            for (p, n) in m.positions.iter().zip(&m.normals) {
                let p = Vec3::from_array(*p);
                let d = shape::distance(&f, p);
                assert!(d.abs() <= c, "{:?}: vertex {d} m off the surface", f.kind);
                assert!((Vec3::from_array(*n).length() - 1.0).abs() < 1e-3);
                assert!(shape::distance(&f, p + Vec3::from_array(*n) * c) > d);
            }
        }
    }

    #[test]
    fn mesh_counts_stay_bounded_and_meshing_repeats() {
        for f in every_kind() {
            let m = mesh(&f);
            assert!(m.positions.len() < MAX_ROCK_VERTICES, "{:?}", f.kind);
            assert_eq!(m.positions.len(), m.normals.len());
            assert!(m.indices.iter().all(|&i| (i as usize) < m.positions.len()));
            assert_eq!(m, mesh(&f));
        }
    }

    #[test]
    fn stepping_in_slices_gives_the_same_mesh() {
        for f in every_kind().into_iter().take(3) {
            let mut slow = Mesher::new(&f);
            let mut steps = 0;
            while !slow.step(997) {
                steps += 1;
            }
            assert!(steps > 3);
            assert_eq!(slow.finish(), mesh(&f));
        }
    }
}
