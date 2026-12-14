//! Level-of-detail patches for the recent globe (Plan B step 2): a quadtree of square patches
//! on each cube face, fine near the camera and coarse far from it, displaced on the GPU by the
//! same detailed height the shading reads (`globe.wesl`'s `RECENT_GLOBE` vertex,
//! `globe_lod.wesl`'s placement).
//!
//! **The lattice.** Every vertex is a whole-numbered corner of a face's finest grid,
//! [`GlobeLod::cells_per_face`] cells on a side, keyed by its integer position on the cube
//! ([`lattice_key`], as `globe::mesh`'s corner keys): a corner two faces share has one key, and
//! its direction is that key normalized, so both faces draw it bit for bit alike. Directions
//! are gnomonic, as the cube maps' ([`crate::cube`]).
//!
//! **Selection** ([`select_globe_patches`]), as the region terrain's CDLOD
//! (`terrain::cdlod`), on the sphere: each face is a root patch at LOD `levels − 1`; a patch is
//! split into its four children when it comes within the next finer LOD's range of the camera.
//! The distance is from the camera to the nearest point of the patch on the sea-level sphere,
//! computed exactly: a gnomonic patch's edges are great-circle arcs, so the nearest point is
//! inside, on an edge's arc or at a corner. Patches wholly behind the horizon (with the highest
//! drawn relief, [`GLOBE_MAX_RELIEF_KM`], standing up past it) are dropped.
//!
//! **Sizes.** A patch's side is bounded by its gnomonic width times the radius,
//! [`GlobeLod::patch_side_km`]: the face plane lies outside the unit sphere and projecting onto a
//! ball never lengthens a distance, so no two points of a patch are further apart than its
//! diagonal on the face plane. Patches near a face's centre are that large; toward its corners
//! they shrink to about a third. Ranges are [`GLOBE_BASE_RANGE_PATCHES`] of those sides, as the
//! region's are of its patches, so the region's crack-free argument carries over word for word
//! (its module docs): shared edges between LOD `L` and `L + 1` lie where the fine patch is fully
//! morphed and the coarse one not at all.
//!
//! **Morph.** The region slides an odd vertex toward the even one below it in index space. Two
//! faces can count a shared edge in opposite directions, so here an odd vertex collapses onto
//! a whole lattice corner chosen by a rule both faces share ([`morph_target`]): on an edge, the
//! end with the smaller key; in a quad's middle, the lower end of the quad's diagonal (the
//! diagonal the patch mesh splits on). The vertex moves in space from its own position (its
//! height read at its own spacing) to the target's (read at the parent's spacing), so a fully
//! morphed patch is exactly its parent's grid, with no T-junctions, and same-LOD neighbours
//! morph a shared vertex alike from identical inputs. The height's spacing
//! ([`LodVertex::own_footprint_m`]) is the quad's at the vertex times `1 + k`, as the region's
//! detail relief: a fully morphed vertex reads its height as the parent's vertex does.

use bevy_math::{DVec3, Vec3};

use crate::cube::{CubeFace, coords_on_face};
use crate::geo::{EARTH_RADIUS_KM, RenderDir};

/// Quads per patch side. A ring of one LOD holds about 43 patches, the view from the dive four
/// or five rings: 64 quads drew up to two million vertices there, 32 draw half a million at
/// worst (over a cube corner, where patches are smallest) with quads 1/70 to 1/140 of their
/// distance from the camera (4–9 km at the 600 km dive, about 8–16 pixels); the shading's detail
/// covers what lies between.
pub const GLOBE_PATCH_QUADS: u32 = 32;
/// LOD levels: the root (a whole face) is LOD 8; LOD 0's patches are 99.5 km at a face's centre
/// (3.1 km quads), within 211 km of the camera, so a 400 km dive stops one level short of them.
pub const GLOBE_LOD_LEVELS: u32 = 9;
/// LOD 0's range in patch sides; shared edges need at least `2√2 / morph start ≈ 4.04`, as in
/// the region (`terrain::cdlod`).
pub const GLOBE_BASE_RANGE_PATCHES: f64 = 4.25;
/// Morph start and end as fractions of each LOD's ring (the region's `MORPH_START`/`MORPH_END`).
pub const GLOBE_MORPH_START: f32 = 0.70;
pub const GLOBE_MORPH_END: f32 = 0.98;
/// The most the recent globe lifts land (km): Everest's 8,849 m at the full exaggeration (20),
/// rounded up. The horizon cull and the patches' bounds allow for it.
pub const GLOBE_MAX_RELIEF_KM: f64 = 180.0;

/// The quadtree's shape and ranges.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GlobeLod {
    pub patch_quads: u32,
    pub levels: u32,
    pub base_range_patches: f64,
    pub morph_start: f32,
    pub morph_end: f32,
}

impl GlobeLod {
    /// The recent globe's settings.
    pub const fn standard() -> GlobeLod {
        GlobeLod {
            patch_quads: GLOBE_PATCH_QUADS,
            levels: GLOBE_LOD_LEVELS,
            base_range_patches: GLOBE_BASE_RANGE_PATCHES,
            morph_start: GLOBE_MORPH_START,
            morph_end: GLOBE_MORPH_END,
        }
    }

    /// The root's LOD: one patch per face.
    pub fn root_lod(&self) -> u32 {
        self.levels.max(1) - 1
    }

    /// Finest cells along a face's side.
    pub fn cells_per_face(&self) -> u32 {
        self.patch_quads << self.root_lod()
    }

    /// The bound on a patch's side at `lod` (km): its gnomonic width times the radius (see the
    /// module docs). Exactly doubles from LOD to LOD.
    pub fn patch_side_km(&self, lod: u32) -> f64 {
        EARTH_RADIUS_KM * 2.0 * pow2(lod) / pow2(self.root_lod())
    }

    /// The bound on a quad's side at `lod` (m), at a face's centre ([`quad_scale`] gives it
    /// elsewhere). As f32 it exactly doubles from LOD to LOD.
    pub fn quad_m(&self, lod: u32) -> f32 {
        (self.patch_side_km(lod) * 1000.0 / f64::from(self.patch_quads)) as f32
    }

    /// LOD `lod`'s outer range (km).
    pub fn range_km(&self, lod: u32) -> f64 {
        self.base_range_patches * self.patch_side_km(lod)
    }

    /// `[start, end]` camera distances (km) of LOD `lod`'s morph: the morph fractions of its
    /// ring, from the previous LOD's range (0 for LOD 0) to its own (as `LodSettings`).
    pub fn morph_range_km(&self, lod: u32) -> [f32; 2] {
        let outer = self.range_km(lod);
        let inner = if lod == 0 {
            0.0
        } else {
            self.range_km(lod - 1)
        };
        let at = |fraction: f32| (inner + (outer - inner) * f64::from(fraction)) as f32;
        [at(self.morph_start), at(self.morph_end)]
    }
}

fn pow2(n: u32) -> f64 {
    2f64.powi(n as i32)
}

/// One selected patch: `patch_quads²` quads at `lod` on `face`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct GlobePatch {
    pub face: CubeFace,
    /// The minimum corner's finest cells along the face's `(s, t)` axes.
    pub origin: [u32; 2],
    pub lod: u32,
}

impl GlobePatch {
    /// The patch's side in finest cells.
    pub fn cells(&self, lod: &GlobeLod) -> u32 {
        lod.patch_quads << self.lod
    }

    /// The lattice corner of mesh index `local` (`0..=patch_quads` on each axis). Faces whose
    /// `(s, t)` axes would wind the mesh inward ([`face_swaps_axes`]) read it as `(t, s)`.
    pub fn corner(&self, local: [u32; 2]) -> [u32; 2] {
        let [i, j] = if face_swaps_axes(self.face) {
            [local[1], local[0]]
        } else {
            local
        };
        [
            self.origin[0] + (i << self.lod),
            self.origin[1] + (j << self.lod),
        ]
    }
}

/// The integer position of finest corner `c` (along `s`, `t`) of `face` on an `n`-cell face,
/// in half cells: each coordinate in `-n..=n`. A corner shared by faces has one key.
pub fn lattice_key(face: CubeFace, c: [u32; 2], n: u32) -> [i32; 3] {
    let s = 2 * c[0] as i32 - n as i32;
    let t = 2 * c[1] as i32 - n as i32;
    let n = n as i32;
    match face {
        CubeFace::PosX => [n, -t, -s],
        CubeFace::NegX => [-n, -t, s],
        CubeFace::PosY => [s, n, t],
        CubeFace::NegY => [s, -n, -t],
        CubeFace::PosZ => [s, -t, n],
        CubeFace::NegZ => [-s, -t, -n],
    }
}

/// A lattice key's unit direction (f64).
pub fn key_dir(key: [i32; 3]) -> DVec3 {
    DVec3::new(f64::from(key[0]), f64::from(key[1]), f64::from(key[2])).normalize()
}

/// A lattice key's unit direction as the shader computes it: the key as f32 (exact), then
/// normalized in f32.
pub fn key_dir_f32(key: [i32; 3]) -> Vec3 {
    Vec3::new(key[0] as f32, key[1] as f32, key[2] as f32).normalize()
}

/// Whether `face`'s mesh reads its index axes as `(t, s)`: the patch mesh splits each quad on
/// its `(i, j)–(i + 1, j + 1)` diagonal and is wound for `+y` when `i` is `x` and `j` is `z`, so
/// with `(s, t)` it would face inward on these faces.
pub fn face_swaps_axes(face: CubeFace) -> bool {
    let n = 2;
    let d = |c: [u32; 2]| key_dir(lattice_key(face, c, n));
    let (a, c, e) = (d([0, 0]), d([0, 1]), d([1, 1]));
    (c - a).cross(e - a).dot(a) < 0.0
}

/// The selected patches for a camera at `camera_km` (globe world, km), into `out` (cleared).
/// See the module docs.
pub fn select_globe_patches(camera_km: DVec3, lod: &GlobeLod, out: &mut Vec<GlobePatch>) {
    select_into(camera_km, lod, true, out);
}

/// [`select_globe_patches`], keeping the patches behind the horizon when `cull` is off (so every
/// patch boundary is shared, for tests of the crack-free condition).
pub fn select_into(camera_km: DVec3, lod: &GlobeLod, cull: bool, out: &mut Vec<GlobePatch>) {
    out.clear();
    select_where(camera_km, lod, cull, &mut |_| true, out);
}

/// Appends to `out` the selection of [`select_into`] restricted to patches `keep` accepts: a
/// patch it refuses is dropped with everything below it (the deep globe keeps only patches its
/// plate may draw in, `plate_lod`).
pub fn select_where(
    camera_km: DVec3,
    lod: &GlobeLod,
    cull: bool,
    keep: &mut dyn FnMut(&GlobePatch) -> bool,
    out: &mut Vec<GlobePatch>,
) {
    for face in CubeFace::ALL {
        select_node(
            camera_km,
            lod,
            cull,
            keep,
            GlobePatch {
                face,
                origin: [0, 0],
                lod: lod.root_lod(),
            },
            out,
        );
    }
}

fn select_node(
    camera_km: DVec3,
    lod: &GlobeLod,
    cull: bool,
    keep: &mut dyn FnMut(&GlobePatch) -> bool,
    node: GlobePatch,
    out: &mut Vec<GlobePatch>,
) {
    if !keep(&node) {
        return;
    }
    let angle = patch_angle_rad(camera_km, node, lod);
    if cull && beyond_horizon(camera_km.length(), angle) {
        return;
    }
    if node.lod > 0 && sphere_distance_km(camera_km.length(), angle) < lod.range_km(node.lod - 1) {
        let half = node.cells(lod) / 2;
        for (ds, dt) in [(0, 0), (half, 0), (0, half), (half, half)] {
            let child = GlobePatch {
                face: node.face,
                origin: [node.origin[0] + ds, node.origin[1] + dt],
                lod: node.lod - 1,
            };
            select_node(camera_km, lod, cull, keep, child, out);
        }
    } else {
        out.push(node);
    }
}

/// Distance (km) from a camera `r` km from the centre to a sea-level point `angle` radians
/// from the camera's direction.
fn sphere_distance_km(r: f64, angle: f64) -> f64 {
    let big_r = EARTH_RADIUS_KM;
    (r * r + big_r * big_r - 2.0 * r * big_r * angle.cos())
        .max(0.0)
        .sqrt()
}

/// Whether every point `angle` radians or more from the camera's direction, `r` km from the
/// centre, is behind the horizon, even lifted by the highest relief.
fn beyond_horizon(r: f64, angle: f64) -> bool {
    let big_r = EARTH_RADIUS_KM;
    if r <= big_r {
        return false;
    }
    let horizon = (big_r / r).acos() + (big_r / (big_r + GLOBE_MAX_RELIEF_KM)).acos();
    angle > horizon
}

/// The angle (radians) from the camera's direction to the nearest point of `patch` on the
/// sphere: 0 inside it, else the nearest of its four edges (great-circle arcs).
pub fn patch_angle_rad(camera_km: DVec3, patch: GlobePatch, lod: &GlobeLod) -> f64 {
    let p = camera_km.normalize_or_zero();
    if p == DVec3::ZERO {
        return 0.0;
    }
    let n = lod.cells_per_face();
    let size = patch.cells(lod);
    let [s0, t0] = patch.origin;
    let (s1, t1) = (s0 + size, t0 + size);
    let coord = |c: u32| 2.0 * f64::from(c) / f64::from(n) - 1.0;
    if let Some((sc, tc)) = coords_on_face(patch.face, RenderDir(p))
        && (coord(s0)..=coord(s1)).contains(&sc)
        && (coord(t0)..=coord(t1)).contains(&tc)
    {
        return 0.0;
    }
    let corner = |s: u32, t: u32| key_dir(lattice_key(patch.face, [s, t], n));
    let c = [
        corner(s0, t0),
        corner(s1, t0),
        corner(s1, t1),
        corner(s0, t1),
    ];
    (0..4)
        .map(|i| arc_angle(p, c[i], c[(i + 1) % 4]))
        .fold(f64::INFINITY, f64::min)
}

/// The angle from unit `p` to the minor great-circle arc from unit `a` to unit `b`.
fn arc_angle(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let angle = |u: DVec3, v: DVec3| u.cross(v).length().atan2(u.dot(v));
    let ends = angle(p, a).min(angle(p, b));
    let normal = a.cross(b).normalize_or_zero();
    let q = p - normal * p.dot(normal);
    if normal == DVec3::ZERO || q.length_squared() < 1e-24 {
        return ends;
    }
    let q = q.normalize();
    if a.cross(q).dot(normal) >= 0.0 && q.cross(b).dot(normal) >= 0.0 {
        p.dot(normal).abs().clamp(0.0, 1.0).asin()
    } else {
        ends
    }
}

/// The lattice corner an odd vertex collapses onto at full morph, or `None` for an even vertex
/// (both mesh indices even). `local` is the mesh index; see the module docs for the rule.
pub fn morph_target(patch: &GlobePatch, local: [u32; 2], lod: &GlobeLod) -> Option<[u32; 2]> {
    let [i, j] = local;
    let n = lod.cells_per_face();
    let key = |l: [u32; 2]| lattice_key(patch.face, patch.corner(l), n);
    let pick = |a: [u32; 2], b: [u32; 2]| {
        if key(a) <= key(b) {
            patch.corner(a)
        } else {
            patch.corner(b)
        }
    };
    match (i & 1, j & 1) {
        (0, 0) => None,
        (1, 1) => Some(patch.corner([i - 1, j - 1])),
        (1, 0) => Some(pick([i - 1, j], [i + 1, j])),
        _ => Some(pick([i, j - 1], [i, j + 1])),
    }
}

/// The local stretch of the gnomonic lattice at unit `d`: a quad's side there as a share of
/// one at a face's centre (1 there, `1/√2` mid-edge, `√2/3` at a corner). A function of `d`
/// alone, so faces that share a corner agree. f32, as the shader.
pub fn quad_scale(d: Vec3) -> f32 {
    let a = d.abs();
    let m = a.x.max(a.y).max(a.z);
    let lo = a.x.min(a.y).min(a.z);
    let mid = a.x + a.y + a.z - m - lo;
    let u = mid / m;
    (1.0 + u * u).sqrt() * (m * m)
}

/// A patch vertex before its height: where it is and where it collapses to.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LodVertex {
    /// Its own unit direction.
    pub own: Vec3,
    /// Its morph target's unit direction (its own for an even vertex).
    pub target: Vec3,
    /// The morph factor.
    pub k: f32,
    /// The spacing (m) its own height is read at: the quad there times `1 + k`.
    pub own_footprint_m: f32,
    /// The spacing (m) the target's height is read at: the parent's quad there.
    pub target_footprint_m: f32,
}

/// The morph factor at a camera distance (km): `clamp((d − start) / (end − start), 0, 1)`.
pub fn morph_factor(distance_km: f32, range_km: [f32; 2]) -> f32 {
    let [start, end] = range_km;
    ((distance_km - start) / (end - start)).clamp(0.0, 1.0)
}

/// Mesh vertex `local` of `patch` for a camera at `camera_km` (globe world), as
/// `globe_lod.wesl`'s `lod_vertex` computes it in f32: the distance is to the vertex's own
/// sea-level point (`radius_km` from the centre).
pub fn lod_vertex(
    patch: &GlobePatch,
    local: [u32; 2],
    camera_km: Vec3,
    radius_km: f32,
    lod: &GlobeLod,
) -> LodVertex {
    let n = lod.cells_per_face();
    let own = key_dir_f32(lattice_key(patch.face, patch.corner(local), n));
    let target =
        morph_target(patch, local, lod).map_or(own, |c| key_dir_f32(lattice_key(patch.face, c, n)));
    let k = morph_factor(
        (own * radius_km - camera_km).length(),
        lod.morph_range_km(patch.lod),
    );
    let quad = lod.quad_m(patch.lod);
    LodVertex {
        own,
        target,
        k,
        own_footprint_m: quad * quad_scale(own) * (1.0 + k),
        target_footprint_m: quad * quad_scale(target) * 2.0,
    }
}

/// The drawn position (km) of a vertex whose own and target radii are `own_km` and
/// `target_km`: `own·(1 − k) + target·k`, exactly its own at `k = 0` and the target at `k = 1`.
pub fn lod_position(v: &LodVertex, own_km: f32, target_km: f32) -> Vec3 {
    v.own * own_km * (1.0 - v.k) + v.target * target_km * v.k
}

/// A patch's bounds (globe world km) with its land lifted by up to `relief_km`: a grid of its
/// lattice points at the sphere and lifted, padded by the sphere's bulge between them.
pub fn patch_bounds_km(patch: &GlobePatch, lod: &GlobeLod, relief_km: f64) -> [DVec3; 2] {
    const STEPS: u32 = 4;
    let n = lod.cells_per_face();
    let size = patch.cells(lod);
    let mut lo = DVec3::splat(f64::INFINITY);
    let mut hi = DVec3::splat(f64::NEG_INFINITY);
    for a in 0..=STEPS {
        for b in 0..=STEPS {
            let c = [
                patch.origin[0] + size * a / STEPS,
                patch.origin[1] + size * b / STEPS,
            ];
            let d = key_dir(lattice_key(patch.face, c, n));
            for r in [EARTH_RADIUS_KM, EARTH_RADIUS_KM + relief_km] {
                lo = lo.min(d * r);
                hi = hi.max(d * r);
            }
        }
    }
    // Between samples `side / STEPS` apart the sphere bows out by at most chord² / 8R.
    let chord = lod.patch_side_km(patch.lod) / f64::from(STEPS) * std::f64::consts::SQRT_2;
    let pad = chord * chord / (8.0 * EARTH_RADIUS_KM) + 1.0;
    [lo - pad, hi + pad]
}

#[cfg(test)]
mod tests;
