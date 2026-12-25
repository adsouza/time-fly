//! What the fly and its chase camera collide with low down (M4 design §5.5, plan Task 11; M5
//! plan Task 11): trunks, boulders, buildings and hulls, as simple shapes in region-local f64
//! metres.
//!
//! - A **trunk** is an upright [`Obstacle::Capsule`] from its base up its height. Its contact
//!   pushes out horizontally only (the brief's "horizontal for capsules"), so it is treated as
//!   the upright cylinder of its radius over its height: a sphere whose centre lies within the
//!   trunk's height and nearer its axis than the two radii is inside. Above the trunk's top is
//!   the crown, which has no collider.
//! - A **boulder** is an [`Obstacle::Sphere`].
//! - A **building** or a **hull** is an [`Obstacle::OrientedBox`]: a box turned `yaw` about the
//!   vertical (as `Quat::from_rotation_y`). A sphere outside it is pushed out from the nearest
//!   point of the box; one whose centre is inside, out through the nearest face.
//! - A **shell piece** ([`Obstacle::Shell`]) is a wedge of a hollow round or many-sided wall, dome
//!   or roof ([`ShellPiece`]): it leans as the drawn shell does, so neither the fly nor the camera
//!   behind it ends up inside a dome's skin.
//! - A **road deck** uses sloped triangular slabs with vertical sides and a solid underside.
//! - A **plate** of a wreck is a triangle in space with a little thickness, [`Obstacle::Plate`]:
//!   a hull lies at any angle, and the nymph may swim along either side of its plating.
//! - A **rock feature** of the voxel tier is an [`Obstacle::Rock`]: its signed distance
//!   ([`RockFeature::distance_m`]), the same one its mesh is made from. A sphere is in contact
//!   where the distance over its gradient's length (a first-order estimate of the true
//!   distance) is less than its radius, and is pushed out along the gradient. A sweep traces
//!   the sphere along the segment in steps of the distance over [`LIPSCHITZ`], which never
//!   step through rock.
//!
//! [`Obstacle::contact`] gives the push-out of a sphere (the fly's, [`Obstacle::contact`]'s
//! `radius_m`); [`sweep_share`] the first touch of a sphere moving along a segment (the chase
//! camera's spring arm); [`clear_height_m`] how high a sphere must rise to be clear of them all
//! (placement after a change).

use bevy_math::{DVec2, DVec3, Vec3, Vec3Swizzles};

use crate::voxel::RockFeature;
use crate::voxel::shape::LIPSCHITZ;

/// A rock's gradient is read this far (m) either side of the point.
pub const ROCK_GRADIENT_EPS_M: f32 = 0.02;
/// A rock sweep stops once the sphere's gap is under this (m)...
pub const ROCK_SWEEP_TOL_M: f64 = 1e-3;
/// ...or after this many steps, each at least [`ROCK_MIN_STEP_M`] long.
pub const ROCK_SWEEP_STEPS: u32 = 256;
pub const ROCK_MIN_STEP_M: f64 = 0.004;
/// A plate sweep stops once the sphere's gap is under this (m), or after so many steps.
const PLATE_SWEEP_TOL_M: f64 = 1e-3;
const PLATE_SWEEP_STEPS: u32 = 128;

/// An obstacle: a trunk, a boulder, or a building or hull (module docs).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Obstacle {
    /// A trunk standing on `base_m`, `height_m` tall and `radius_m` round.
    Capsule {
        base_m: DVec3,
        height_m: f32,
        radius_m: f32,
    },
    /// A boulder.
    Sphere { centre_m: DVec3, radius_m: f32 },
    /// A building or a hull: the box `±half_m` about `centre_m` in its own axes, turned `yaw`
    /// (radians) about the vertical.
    OrientedBox {
        centre_m: DVec3,
        half_m: Vec3,
        yaw: f32,
    },
    /// A posed part at the latest frame, with its displacement since the preceding
    /// pose. Camera and placement queries use the current pose. Flight also sweeps
    /// the displacement so even a stationary fly can be struck.
    MovingBox {
        centre_m: DVec3,
        half_m: Vec3,
        yaw: f32,
        travel_m: Vec3,
        /// Duration of the two poses, which can differ from the input step.
        sample_s: f32,
    },
    /// A piece of a hollow shell about the vertical through `axis_m`, its middle facing `yaw`
    /// (radians, as a box's `+x`).
    Shell {
        axis_m: DVec3,
        yaw: f32,
        piece: ShellPiece,
    },
    /// One upward-wound surface triangle extruded vertically downwards.
    Slab { top: [Vec3; 3], bottom: SlabBottom },
    /// A thin triangle at any angle, `half_thick_m` to either side of its face.
    Plate {
        corners_m: [Vec3; 3],
        half_thick_m: f32,
    },
    /// A rock feature of the voxel tier.
    Rock(RockFeature),
}

/// A wedge of a hollow shell round a vertical axis: a flat of a drum's wall or of a leaning course
/// of a dome, between two planes through the axis `half_angle` (radians, under a quarter turn) to
/// either side of its middle, and level at its foot and head, `half_height_m` below and above the
/// axis point. `foot` and `head` are how far (m) its inner and outer faces stand from the axis
/// there, measured along its middle.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShellPiece {
    pub half_angle: f32,
    pub half_height_m: f32,
    pub foot: [f32; 2],
    pub head: [f32; 2],
}

impl ShellPiece {
    /// The nearest and farthest it comes to the axis along its middle (m).
    pub fn reach(&self) -> [f32; 2] {
        [
            self.foot[0].min(self.head[0]),
            self.foot[1].max(self.head[1]),
        ]
    }

    /// The upright box round it, in its own axes with the origin on the shell's: the box's middle
    /// along `+x`, and its half sizes.
    pub fn bounds(&self) -> (f32, Vec3) {
        let [near, far] = self.reach();
        let half = Vec3::new(
            0.5 * (far - near),
            self.half_height_m,
            far * self.half_angle.tan(),
        );
        (0.5 * (near + far), half)
    }

    /// Its six faces, and a plane across each edge between two of them (as [`slab_faces`]' bevels:
    /// the faces of a flat dome's crown meet in a thin tip), as points and outward normals.
    fn faces(&self) -> [(DVec3, DVec3); 18] {
        let h = f64::from(self.half_height_m);
        let [foot, head] = [self.foot, self.head].map(|r| r.map(f64::from));
        let (sin, cos) = f64::from(self.half_angle).sin_cos();
        let lean = |k: usize| (head[k] - foot[k]) / (2.0 * h);
        let inner = DVec3::new(-1.0, lean(0), 0.0).normalize();
        let outer = DVec3::new(1.0, -lean(1), 0.0).normalize();
        let side = |s: f64| DVec3::new(-sin, 0.0, s * cos);
        // Where the inner (0) or outer (1) face meets the side plane `s` at the foot or head.
        let corner = |k: usize, top: bool, s: f64| {
            let r = if top { head[k] } else { foot[k] };
            DVec3::new(r, if top { h } else { -h }, s * r * sin / cos)
        };
        let across = |p: DVec3, a: DVec3, b: DVec3| (p, (a + b).normalize_or_zero());
        let (up, down) = (DVec3::Y, DVec3::NEG_Y);
        let (left, right) = (side(-1.0), side(1.0));
        [
            (corner(0, false, 1.0), inner),
            (corner(1, false, 1.0), outer),
            (DVec3::ZERO, left),
            (DVec3::ZERO, right),
            (corner(0, true, 1.0), up),
            (corner(0, false, 1.0), down),
            across(corner(0, true, 1.0), inner, up),
            across(corner(0, false, 1.0), inner, down),
            across(corner(1, true, 1.0), outer, up),
            across(corner(1, false, 1.0), outer, down),
            across(corner(0, false, -1.0), inner, left),
            across(corner(0, false, 1.0), inner, right),
            across(corner(1, false, -1.0), outer, left),
            across(corner(1, false, 1.0), outer, right),
            across(corner(0, true, -1.0), up, left),
            across(corner(0, true, 1.0), up, right),
            across(corner(0, false, -1.0), down, left),
            across(corner(0, false, 1.0), down, right),
        ]
    }
}

/// The push-out of a sphere of `radius_m` at `p` from the solid within `faces`, through the
/// nearest of them.
fn faces_contact(p: DVec3, radius_m: f64, faces: &[(DVec3, DVec3)]) -> Option<Contact> {
    let mut contact = Contact {
        normal: DVec3::Y,
        depth_m: f64::INFINITY,
    };
    for &(point, normal) in faces {
        let depth_m = radius_m - (p - point).dot(normal);
        if depth_m <= 0. {
            return None;
        }
        if depth_m < contact.depth_m {
            contact = Contact { normal, depth_m };
        }
    }
    Some(contact)
}

/// Bridges have a parallel underside. Roofs extend down to a level foundation,
/// including when the whole building is raised above an open passage.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum SlabBottom {
    Depth(f32),
    Foundation(f32),
}

impl SlabBottom {
    fn at(self, p: Vec3) -> Vec3 {
        p.with_y(match self {
            Self::Depth(d) => p.y - d,
            Self::Foundation(y) => y,
        })
    }
}

/// The point of the triangle `corners` nearest `p`.
fn nearest_on(corners: [Vec3; 3], p: DVec3) -> DVec3 {
    let [a, b, c] = corners.map(|q| q.as_dvec3());
    let normal = (b - a).cross(c - a);
    let edges = [(a, b), (b, c), (c, a)];
    let over = |(q, r): &(DVec3, DVec3)| normal.cross(*r - *q).dot(p - *q) >= 0.0;
    if normal != DVec3::ZERO && edges.iter().all(over) {
        return p - normal * ((p - a).dot(normal) / normal.length_squared());
    }
    let on_edge = edges.map(|(q, r)| {
        let along = r - q;
        let long = along.length_squared().max(1e-12);
        q + along * ((p - q).dot(along) / long).clamp(0.0, 1.0)
    });
    let nearer = |x: DVec3, y: DVec3| {
        if p.distance_squared(y) < p.distance_squared(x) {
            y
        } else {
            x
        }
    };
    nearer(nearer(on_edge[0], on_edge[1]), on_edge[2])
}

/// A rock's bounding sphere: its local box's centre in region space and half diagonal (m).
fn rock_sphere(f: &RockFeature) -> (DVec3, f64) {
    let (lo, hi) = f.local_bounds();
    let mid = (lo + hi) / 2.0;
    let centre = f.seat_m + f.dir_to_region(mid);
    (centre, f64::from((hi - lo).length() / 2.0))
}

/// A rock's distance estimate at `p`: the distance over its gradient's length (at least the
/// distance over [`LIPSCHITZ`] outside), and the unit gradient in region axes.
fn rock_estimate(f: &RockFeature, p: DVec3) -> (f64, DVec3) {
    let q = f.to_local(p);
    let d = crate::voxel::shape::distance(f, q);
    let g = crate::voxel::shape::raw_gradient(f, q, ROCK_GRADIENT_EPS_M);
    let len = g.length();
    let est = if len > 1e-4 {
        d / len.max(if d > 0.0 { 1.0 } else { 1e-4 }).min(LIPSCHITZ)
    } else {
        d / LIPSCHITZ
    };
    let n = f.dir_to_region(g).try_normalize().unwrap_or(DVec3::Y);
    (f64::from(est), n)
}

/// `d` (an offset from a box's centre) in the axes of a box turned `yaw` about the vertical.
fn box_local(d: DVec3, yaw: f32) -> DVec3 {
    let (s, c) = f64::from(yaw).sin_cos();
    DVec3::new(c * d.x - s * d.z, d.y, s * d.x + c * d.z)
}

/// A box's local offset back in region axes ([`box_local`]'s inverse).
fn box_world(l: DVec3, yaw: f32) -> DVec3 {
    let (s, c) = f64::from(yaw).sin_cos();
    DVec3::new(c * l.x + s * l.z, l.y, -s * l.x + c * l.z)
}

/// A sphere's overlap with an obstacle: the unit direction that pushes it out (horizontal for a
/// trunk) and how far (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Contact {
    pub normal: DVec3,
    pub depth_m: f64,
}

/// A push-out lands this far (m) past touching, so f64 rounding never leaves the sphere a hair
/// inside.
pub const CONTACT_SLOP_M: f64 = 1e-6;

// Expand the five faces by the sphere radius. Bevel the three vertical
// corners as well: expanding the acute tip of a long thin barrier triangle
// without a bevel could stop the chase camera several metres before it.
// The approximation is conservative at edges, for both contact and sweep.
fn slab_faces(top: [Vec3; 3], bottom: SlabBottom) -> [(DVec3, DVec3); 8] {
    let [a, b, c] = top.map(|p| p.as_dvec3());
    let n = (b - a).cross(c - a).normalize();
    let side = |p: DVec3, q: DVec3| (q - p).cross(DVec3::Y).normalize();
    let (ab, bc, ca) = (side(a, b), side(b, c), side(c, a));
    [
        (a, n),
        (
            bottom.at(top[0]).as_dvec3(),
            match bottom {
                SlabBottom::Depth(_) => -n,
                SlabBottom::Foundation(_) => -DVec3::Y,
            },
        ),
        (a, ab),
        (b, bc),
        (c, ca),
        (a, (ca + ab).normalize_or_zero()),
        (b, (ab + bc).normalize_or_zero()),
        (c, (bc + ca).normalize_or_zero()),
    ]
}

impl Obstacle {
    pub fn travel_m(&self) -> DVec3 {
        match self {
            Self::MovingBox { travel_m, .. } => travel_m.as_dvec3(),
            _ => DVec3::ZERO,
        }
    }

    pub fn velocity_mps(&self) -> DVec3 {
        match self {
            Self::MovingBox {
                travel_m, sample_s, ..
            } if *sample_s > 0. => travel_m.as_dvec3() / f64::from(*sample_s),
            _ => DVec3::ZERO,
        }
    }

    /// Its horizontal position (m).
    pub fn xz(&self) -> bevy_math::DVec2 {
        match *self {
            Obstacle::Capsule { base_m, .. } => base_m.xz(),
            Obstacle::Sphere { centre_m, .. }
            | Obstacle::OrientedBox { centre_m, .. }
            | Obstacle::MovingBox { centre_m, .. } => centre_m.xz(),
            Obstacle::Shell { .. } | Obstacle::Slab { .. } | Obstacle::Plate { .. } => {
                self.anchor().xz()
            }
            Obstacle::Rock(f) => f.seat_m.xz(),
        }
    }

    /// Its horizontal distance from `at` (m): to a trunk's axis or a boulder's centre, and to the
    /// nearest point of a box's footprint (0 within it).
    pub fn ground_distance_m(&self, at: DVec2) -> f64 {
        match *self {
            Obstacle::OrientedBox {
                centre_m,
                half_m,
                yaw,
            }
            | Obstacle::MovingBox {
                centre_m,
                half_m,
                yaw,
                ..
            } => {
                let l = box_local(DVec3::new(at.x - centre_m.x, 0.0, at.y - centre_m.z), yaw);
                let h = half_m.as_dvec3();
                let out = DVec2::new(l.x.abs() - h.x, l.z.abs() - h.z).max(DVec2::ZERO);
                out.length()
            }
            Obstacle::Slab { top, .. } => {
                let [a, b, c] = top.map(|p| p.xz().as_dvec2());
                let mut nearest = f64::INFINITY;
                for (p, q) in [(a, b), (b, c), (c, a)] {
                    let d = q - p;
                    if d.perp_dot(at - p) > 0. {
                        let t = ((at - p).dot(d) / d.length_squared()).clamp(0., 1.);
                        nearest = nearest.min(at.distance(p + d * t));
                    }
                }
                if nearest.is_finite() { nearest } else { 0. }
            }
            Obstacle::Shell { axis_m, yaw, piece } => {
                let l = box_local(DVec3::new(at.x - axis_m.x, 0.0, at.y - axis_m.z), yaw);
                let (mid, half) = piece.bounds();
                let out = DVec2::new(
                    (l.x - f64::from(mid)).abs() - f64::from(half.x),
                    l.z.abs() - f64::from(half.z),
                );
                out.max(DVec2::ZERO).length()
            }
            Obstacle::Plate { corners_m, .. } => {
                let flat = corners_m.map(|p| Vec3::new(p.x, 0.0, p.z));
                let at = DVec3::new(at.x, 0.0, at.y);
                nearest_on(flat, at).distance(at)
            }
            Obstacle::Rock(f) => f.ground_distance_m(at),
            _ => (self.xz() - at).length(),
        }
    }

    /// [`Obstacle::ground_distance_m`] where that is `reach_m` or less. A box far beyond it is
    /// told by its centre alone: a flight asks this of every building of the region.
    pub fn ground_distance_within(&self, at: DVec2, reach_m: f64) -> Option<f64> {
        if let Obstacle::OrientedBox {
            centre_m, half_m, ..
        }
        | Obstacle::MovingBox {
            centre_m, half_m, ..
        } = self
        {
            let far = reach_m + f64::from(half_m.x) + f64::from(half_m.z);
            if centre_m.xz().distance_squared(at) > far * far {
                return None;
            }
        }
        Some(self.ground_distance_m(at)).filter(|d| *d <= reach_m)
    }

    /// How far its farthest point lies from [`Obstacle::anchor`] (m), for coarse tests.
    pub fn extent_m(&self) -> f64 {
        match *self {
            Obstacle::Capsule {
                height_m, radius_m, ..
            } => f64::from(height_m) + f64::from(radius_m),
            Obstacle::Sphere { radius_m, .. } => f64::from(radius_m),
            Obstacle::OrientedBox { half_m, .. } | Obstacle::MovingBox { half_m, .. } => {
                half_m.as_dvec3().length()
            }
            Obstacle::Shell { piece, .. } => piece.bounds().1.as_dvec3().length(),
            Obstacle::Slab { top, bottom } => {
                let centre = self.anchor();
                top.into_iter()
                    .flat_map(|p| [p, bottom.at(p)])
                    .map(|p| p.as_dvec3().distance_squared(centre))
                    .fold(0., f64::max)
                    .sqrt()
            }
            Obstacle::Plate {
                corners_m,
                half_thick_m,
            } => {
                let centre = self.anchor();
                let far = |p: Vec3| p.as_dvec3().distance(centre);
                corners_m.map(far).into_iter().fold(0.0, f64::max) + f64::from(half_thick_m)
            }
            Obstacle::Rock(f) => rock_sphere(&f).1,
        }
    }

    /// The point [`Obstacle::extent_m`] is measured from: a trunk's base, a boulder's or a
    /// box's centre (each inside it), a rock's bounding box's centre.
    pub fn anchor(&self) -> DVec3 {
        match *self {
            Obstacle::Capsule { base_m, .. } => base_m,
            Obstacle::Sphere { centre_m, .. }
            | Obstacle::OrientedBox { centre_m, .. }
            | Obstacle::MovingBox { centre_m, .. } => centre_m,
            Obstacle::Shell { axis_m, yaw, piece } => {
                axis_m + box_world(DVec3::X * f64::from(piece.bounds().0), yaw)
            }
            Obstacle::Slab { top, bottom } => {
                top.into_iter()
                    .map(|p| p.as_dvec3() + bottom.at(p).as_dvec3())
                    .sum::<DVec3>()
                    / 6.
            }
            Obstacle::Plate { corners_m, .. } => {
                corners_m.map(|p| p.as_dvec3()).into_iter().sum::<DVec3>() / 3.0
            }
            Obstacle::Rock(f) => rock_sphere(&f).0,
        }
    }

    /// The height of its top (m).
    pub fn top_m(&self) -> f64 {
        match *self {
            Obstacle::Capsule {
                base_m, height_m, ..
            } => base_m.y + f64::from(height_m),
            Obstacle::Sphere { centre_m, radius_m } => centre_m.y + f64::from(radius_m),
            Obstacle::OrientedBox {
                centre_m, half_m, ..
            }
            | Obstacle::MovingBox {
                centre_m, half_m, ..
            } => centre_m.y + f64::from(half_m.y),
            Obstacle::Shell { axis_m, piece, .. } => axis_m.y + f64::from(piece.half_height_m),
            Obstacle::Slab { top, .. } => f64::from(top[0].y.max(top[1].y).max(top[2].y)),
            Obstacle::Plate {
                corners_m: [a, b, c],
                half_thick_m,
            } => f64::from(a.y.max(b.y).max(c.y) + half_thick_m),
            Obstacle::Rock(f) => f.top_m(),
        }
    }

    /// Whether a sphere of `radius_m` at `p` overlaps it (by more than [`CONTACT_SLOP_M`]).
    pub fn holds(&self, p: DVec3, radius_m: f64) -> bool {
        self.contact(p, radius_m)
            .is_some_and(|c| c.depth_m > CONTACT_SLOP_M)
    }

    /// The push-out of a sphere of `radius_m` at `p`, or `None` when it is clear (touching
    /// counts as clear). A sphere exactly on a trunk's axis or a boulder's centre is pushed
    /// along `+x` (a trunk) or `+y` (a boulder); one whose centre is inside a box goes out
    /// through the nearest face (the first of x, y, z on a tie, the positive side at the
    /// centre).
    pub fn contact(&self, p: DVec3, radius_m: f64) -> Option<Contact> {
        match *self {
            Obstacle::Capsule {
                base_m,
                height_m,
                radius_m: r,
            } => {
                if p.y < base_m.y || p.y > base_m.y + f64::from(height_m) {
                    return None;
                }
                let d = DVec3::new(p.x - base_m.x, 0.0, p.z - base_m.z);
                let reach = f64::from(r) + radius_m;
                let dist = d.length();
                (dist < reach).then(|| Contact {
                    normal: d.try_normalize().unwrap_or(DVec3::X),
                    depth_m: reach - dist,
                })
            }
            Obstacle::Sphere {
                centre_m,
                radius_m: r,
            } => {
                let d = p - centre_m;
                let reach = f64::from(r) + radius_m;
                let dist = d.length();
                (dist < reach).then(|| Contact {
                    normal: d.try_normalize().unwrap_or(DVec3::Y),
                    depth_m: reach - dist,
                })
            }
            Obstacle::OrientedBox {
                centre_m,
                half_m,
                yaw,
            }
            | Obstacle::MovingBox {
                centre_m,
                half_m,
                yaw,
                ..
            } => {
                let l = box_local(p - centre_m, yaw);
                let h = half_m.as_dvec3();
                let nearest = l.clamp(-h, h);
                let out = l - nearest;
                let dist = out.length();
                if dist > 0.0 {
                    return (dist < radius_m).then(|| Contact {
                        normal: box_world(out / dist, yaw),
                        depth_m: radius_m - dist,
                    });
                }
                // Inside: out through the face nearest the centre.
                let gap = h - l.abs();
                let axis = if gap.x <= gap.y && gap.x <= gap.z {
                    DVec3::X
                } else if gap.y <= gap.z {
                    DVec3::Y
                } else {
                    DVec3::Z
                };
                let side = if l.dot(axis) < 0.0 { -1.0 } else { 1.0 };
                Some(Contact {
                    normal: box_world(axis * side, yaw),
                    depth_m: gap.dot(axis) + radius_m,
                })
            }
            Obstacle::Slab { top, bottom } => {
                let [a, b, c] = top;
                let q = p.as_vec3();
                let pad = Vec3::splat(2. * radius_m as f32 + 0.01);
                if q.cmpgt(a.max(b).max(c) + pad).any()
                    || q.cmplt(bottom.at(a.min(b).min(c)) - pad).any()
                {
                    return None;
                }
                faces_contact(p, radius_m, &slab_faces(top, bottom))
            }
            Obstacle::Shell { axis_m, yaw, piece } => {
                if (p.y - axis_m.y).abs() > f64::from(piece.half_height_m) + 2. * radius_m + 0.01 {
                    return None;
                }
                let l = box_local(p - axis_m, yaw);
                let (mid, half) = piece.bounds();
                let off = (l - DVec3::X * f64::from(mid)).abs() - half.as_dvec3();
                if off.max_element() > 2. * radius_m + 0.01 {
                    return None;
                }
                let c = faces_contact(l, radius_m, &piece.faces())?;
                Some(Contact {
                    normal: box_world(c.normal, yaw),
                    ..c
                })
            }
            Obstacle::Plate {
                corners_m,
                half_thick_m,
            } => {
                let out = p - nearest_on(corners_m, p);
                let (dist, reach) = (out.length(), f64::from(half_thick_m) + radius_m);
                (dist < reach).then(|| {
                    let [a, b, c] = corners_m;
                    let face = (b - a).cross(c - a).as_dvec3().normalize_or(DVec3::Y);
                    Contact {
                        normal: out.try_normalize().unwrap_or(face),
                        depth_m: reach - dist,
                    }
                })
            }
            Obstacle::Rock(f) => {
                let (centre, reach) = rock_sphere(&f);
                if p.distance(centre) >= reach + radius_m {
                    return None;
                }
                let (est, normal) = rock_estimate(&f, p);
                (est < radius_m).then_some(Contact {
                    normal,
                    depth_m: radius_m - est,
                })
            }
        }
    }

    /// The distance (m) from `p` to the nearest point of a box (0 inside); `None` for the other
    /// shapes.
    fn box_distance_m(&self, p: DVec3) -> Option<f64> {
        let (Obstacle::OrientedBox {
            centre_m,
            half_m,
            yaw,
        }
        | Obstacle::MovingBox {
            centre_m,
            half_m,
            yaw,
            ..
        }) = *self
        else {
            return None;
        };
        let l = box_local(p - centre_m, yaw);
        let h = half_m.as_dvec3();
        Some((l - l.clamp(-h, h)).length())
    }

    /// The first share `t` in `[0, 1]` of the segment `from → to` at which a sphere of
    /// `radius_m` moving along it touches this obstacle, or `None` if it never does (or starts
    /// inside it).
    pub fn sweep(&self, from: DVec3, to: DVec3, radius_m: f64) -> Option<f64> {
        if self.holds(from, radius_m) {
            return None;
        }
        let d = to - from;
        match *self {
            Obstacle::Capsule {
                base_m,
                height_m,
                radius_m: r,
            } => {
                let lo = base_m.y;
                sweep_capsule(
                    from,
                    d,
                    base_m,
                    [lo, lo + f64::from(height_m)],
                    f64::from(r) + radius_m,
                )
            }
            Obstacle::Sphere {
                centre_m,
                radius_m: r,
            } => {
                let reach = f64::from(r) + radius_m;
                let o = from - centre_m;
                first_root(d.length_squared(), 2.0 * o.dot(d), {
                    o.length_squared() - reach * reach
                })
            }
            Obstacle::OrientedBox { .. } | Obstacle::MovingBox { .. } => {
                self.sweep_box(from, d, radius_m)
            }
            Obstacle::Slab { top, bottom } => {
                sweep_faces(from, d, radius_m, &slab_faces(top, bottom))
            }
            Obstacle::Shell { axis_m, yaw, piece } => {
                if self.sweep_misses(from, d, radius_m) {
                    return None;
                }
                let l = box_local(from - axis_m, yaw);
                sweep_faces(l, box_local(d, yaw), radius_m, &piece.faces())
            }
            Obstacle::Plate { .. } => self.sweep_plate(from, d, radius_m),
            Obstacle::Rock(f) => sweep_rock(&f, from, d, radius_m),
        }
    }

    /// [`Obstacle::sweep`] for a plate: the sphere goes on by its gap until there is none.
    fn sweep_plate(&self, from: DVec3, d: DVec3, radius_m: f64) -> Option<f64> {
        let Obstacle::Plate {
            corners_m,
            half_thick_m,
        } = *self
        else {
            return None;
        };
        let (long, reach) = (d.length(), f64::from(half_thick_m) + radius_m);
        let mut gone = 0.0;
        for _ in 0..PLATE_SWEEP_STEPS {
            let p = from + d * (gone / long.max(1e-9));
            let gap = nearest_on(corners_m, p).distance(p) - reach;
            if gap <= PLATE_SWEEP_TOL_M {
                // One that starts in it is let out, as from every other shape.
                return (gone > 0.0).then_some(gone / long);
            }
            gone += gap;
            if gone > long {
                return None;
            }
        }
        Some(gone / long)
    }

    /// Whether a sphere of `radius_m` moving by `d` from `from` stays out of the sphere round a
    /// box or a shell piece, and so clear of it.
    fn sweep_misses(&self, from: DVec3, d: DVec3, radius_m: f64) -> bool {
        // A little over: a shell's faces, grown by the radius, meet past its corners.
        let reach = self.extent_m() + 2.0 * radius_m;
        let o = from - self.anchor();
        let a = d.length_squared();
        let closest = if a > 0.0 {
            (-o.dot(d) / a).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (o + d * closest).length_squared() > reach * reach
    }

    /// [`Obstacle::sweep`] for a box.
    fn sweep_box(&self, from: DVec3, d: DVec3, radius_m: f64) -> Option<f64> {
        // The bounding sphere first: a segment that misses it misses the box.
        if self.sweep_misses(from, d, radius_m) {
            return None;
        }
        // The distance to a convex box is convex along the segment, so its gap to the
        // sphere's radius falls to its least and rises after: find the least, then the
        // first root before it.
        let gap = |t: f64| self.box_distance_m(from + d * t).unwrap_or(0.0) - radius_m;
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..100 {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if gap(m1) <= gap(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let least = (lo + hi) / 2.0;
        if gap(least) > 0.0 {
            return None;
        }
        let (mut out, mut inside) = (0.0, least);
        for _ in 0..100 {
            let mid = (out + inside) / 2.0;
            if gap(mid) > 0.0 {
                out = mid;
            } else {
                inside = mid;
            }
        }
        Some(out)
    }
}

/// [`Obstacle::sweep`] for a capsule standing on `base_m` between heights `lo` and `hi`,
/// `reach` its radius plus the swept sphere's, along `d` from `from`.
fn sweep_capsule(
    from: DVec3,
    d: DVec3,
    base_m: DVec3,
    [lo, hi]: [f64; 2],
    reach: f64,
) -> Option<f64> {
    let o = DVec3::new(from.x - base_m.x, 0.0, from.z - base_m.z);
    let dh = DVec3::new(d.x, 0.0, d.z);
    let within = |t: f64| {
        let p = o + dh * t;
        p.length_squared() <= reach * reach + 1e-12
    };
    // The side, where the height is within the trunk's.
    let mut best = first_root(dh.length_squared(), 2.0 * o.dot(dh), {
        o.length_squared() - reach * reach
    })
    .filter(|t| (lo..=hi).contains(&(from.y + d.y * t)));
    // The top and the foot, where the horizontal distance is within the reach.
    if d.y != 0.0 {
        for face in [lo, hi] {
            let t = (face - from.y) / d.y;
            if (0.0..=1.0).contains(&t) && within(t) {
                best = Some(best.map_or(t, |b: f64| b.min(t)));
            }
        }
    }
    best
}

/// [`Obstacle::sweep`] for the solid within `faces`.
fn sweep_faces(from: DVec3, d: DVec3, radius_m: f64, faces: &[(DVec3, DVec3)]) -> Option<f64> {
    let (mut enter, mut leave) = (0_f64, 1_f64);
    for &(point, normal) in faces {
        let gap = radius_m - (from - point).dot(normal);
        let speed = d.dot(normal);
        if speed < 0. {
            enter = enter.max(gap / speed);
        } else if speed > 0. {
            leave = leave.min(gap / speed);
        } else if gap < 0. {
            return None;
        }
        if enter > leave {
            return None;
        }
    }
    Some(enter)
}

/// [`Obstacle::sweep`] for a rock feature.
fn sweep_rock(f: &RockFeature, from: DVec3, d: DVec3, radius_m: f64) -> Option<f64> {
    let (centre, reach) = rock_sphere(f);
    let len = d.length();
    let o = from - centre;
    let closest = if len > 0.0 {
        (-o.dot(d) / (len * len)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    if (o + d * closest).length() >= reach + radius_m || len == 0.0 {
        return None;
    }
    // Sphere tracing: each step the distance over the bound less the radius.
    let mut t = 0.0;
    for _ in 0..ROCK_SWEEP_STEPS {
        let gap = f64::from(f.distance_m(from + d * t)) / f64::from(LIPSCHITZ) - radius_m;
        if gap <= ROCK_SWEEP_TOL_M {
            return Some(t);
        }
        t += gap.max(ROCK_MIN_STEP_M) / len;
        if t > 1.0 {
            return None;
        }
    }
    Some(t)
}

/// The smaller root of `a t² + b t + c = 0` within `[0, 1]`, when the quadratic starts
/// positive (outside) and the segment enters.
fn first_root(a: f64, b: f64, c: f64) -> Option<f64> {
    if a <= 0.0 || c < 0.0 {
        return None;
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / (2.0 * a);
    (0.0..=1.0).contains(&t).then_some(t)
}

/// The share of the segment `from → to` a sphere of `radius_m` can move along before it first
/// touches any of `obstacles` (1 when it never does). Obstacles holding `from` are passed over.
pub fn sweep_share(from: DVec3, to: DVec3, radius_m: f64, obstacles: &[Obstacle]) -> f64 {
    obstacles
        .iter()
        .filter_map(|o| o.sweep(from, to, radius_m))
        .fold(1.0, f64::min)
}

/// The highest (m over the fly) a roof counts as one: past St. Peter's dome.
pub const ROOF_REACH_M: f64 = 150.0;

/// How far from straight up (degrees) [`under_a_roof`] also looks, past an open eye in a dome
/// such as the Pantheon's...
const ROOF_ASIDE_DEG: f64 = 20.0;
/// ...in this many directions round the compass...
const ROOF_ASIDE: u32 = 8;
/// ...of which this many must be clear for the fly to be in the open: a narrow street between
/// towers leaves both its ends clear.
const ROOF_ASIDE_OPEN: usize = 2;
/// The radius (m) of the sphere [`under_a_roof`] looks along.
const ROOF_PROBE_M: f64 = 0.02;

/// Whether the fly at `p` is in a hall, or under a bridge: something solid stands over it, or
/// over nearly all that lies round straight up, so a hole in a roof does not count as outdoors.
pub fn under_a_roof(p: DVec3, obstacles: &[Obstacle]) -> bool {
    // Not a bare line: a box's sweep ends on its face, where a radius of 0 may round to a miss.
    let open = |dir: DVec3| sweep_share(p, p + dir * ROOF_REACH_M, ROOF_PROBE_M, obstacles) >= 1.0;
    if !open(DVec3::Y) {
        return true;
    }
    let (lean, up) = ROOF_ASIDE_DEG.to_radians().sin_cos();
    let clear = (0..ROOF_ASIDE)
        .map(|k| f64::from(k) * std::f64::consts::TAU / f64::from(ROOF_ASIDE))
        .filter(|bearing| open(DVec3::new(bearing.sin() * lean, up, bearing.cos() * lean)))
        .take(ROOF_ASIDE_OPEN)
        .count();
    clear < ROOF_ASIDE_OPEN
}

/// The lowest height at or above `p.y` at which a sphere of `radius_m` over `p`'s `(x, z)` is
/// clear of every obstacle: each obstacle it overlaps lifts it to just over its top, until none
/// does.
pub fn clear_height_m(p: DVec3, radius_m: f64, obstacles: &[Obstacle]) -> f64 {
    let mut y = p.y;
    // Each pass clears at least the highest overlapping obstacle, so this ends.
    for _ in 0..=obstacles.len() {
        let at = DVec3::new(p.x, y, p.z);
        let lift = obstacles
            .iter()
            .filter(|o| o.holds(at, radius_m))
            .map(|o| match *o {
                Obstacle::Capsule { .. } => o.top_m() + 2.0 * CONTACT_SLOP_M,
                Obstacle::Sphere {
                    centre_m,
                    radius_m: r,
                } => {
                    // Over the sphere where it stands: its height at that horizontal distance.
                    let reach = f64::from(r) + radius_m;
                    let h2 = (at.xz() - centre_m.xz()).length_squared();
                    centre_m.y + (reach * reach - h2).max(0.0).sqrt() + 2.0 * CONTACT_SLOP_M
                }
                Obstacle::Shell { .. } | Obstacle::Slab { .. } | Obstacle::Plate { .. } => {
                    o.top_m() + radius_m + 2. * CONTACT_SLOP_M
                }
                Obstacle::OrientedBox { .. } | Obstacle::MovingBox { .. } => {
                    // Over the box's top where the sphere stands: its radius above a point over
                    // the footprint, less beside it.
                    let h = o.ground_distance_m(at.xz());
                    o.top_m() + (radius_m * radius_m - h * h).max(0.0).sqrt() + 2.0 * CONTACT_SLOP_M
                }
                Obstacle::Rock(f) => {
                    // Up in steps of the gap the bound allows, until the sphere is clear (at
                    // the latest, its radius over the rock's top).
                    let ceiling = f.top_m() + radius_m + 2.0 * CONTACT_SLOP_M;
                    let mut q = at;
                    while q.y < ceiling && o.holds(q, radius_m) {
                        let d = f64::from(f.distance_m(q)) / f64::from(LIPSCHITZ);
                        q.y += (radius_m - d).max(0.01);
                    }
                    q.y.min(ceiling) + 2.0 * CONTACT_SLOP_M
                }
            })
            .fold(f64::NEG_INFINITY, f64::max);
        if !lift.is_finite() {
            return y;
        }
        y = y.max(lift);
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trunk() -> Obstacle {
        Obstacle::Capsule {
            base_m: DVec3::new(0.0, 100.0, 0.0),
            height_m: 10.0,
            radius_m: 0.3,
        }
    }

    fn rock() -> Obstacle {
        Obstacle::Sphere {
            centre_m: DVec3::new(5.0, 100.0, 0.0),
            radius_m: 1.0,
        }
    }

    #[test]
    fn sloped_slab_stops_on_both_faces_and_keeps_the_underpass_open() {
        let deck = Obstacle::Slab {
            top: [
                Vec3::new(0., 6., 0.),
                Vec3::new(10., 7., 0.),
                Vec3::new(10., 7., -10.),
            ],
            bottom: SlabBottom::Depth(1.),
        };
        let below = DVec3::new(5., 3., -2.);
        let above = below + DVec3::Y * 6.;
        assert_eq!(deck.ground_distance_m(below.xz()), 0.);
        assert_eq!(deck.ground_distance_m(DVec2::new(5., 2.)), 2.);
        assert_eq!(clear_height_m(below, 0.1, &[deck]), 3.);
        assert_eq!(deck.sweep(below, below + DVec3::Z * 8., 0.3), None);
        for (from, to, face, sign) in [(below, above, 5.5, -1.), (above, below, 6.5, 1.)] {
            let t = deck.sweep(from, to, 0.1).unwrap();
            let point = from.lerp(to, t);
            assert!((point.y - face - sign * 0.1 * 1.01_f64.sqrt()).abs() < 1e-6);
            assert!(!deck.holds(point, 0.1));
            let hit = deck.contact(from.lerp(to, t + 0.001), 0.1).unwrap();
            assert!(hit.normal.y * sign > 0.99);
        }
        let rail = Obstacle::Slab {
            top: [Vec3::ZERO, Vec3::X * 12., Vec3::X * 12. - Vec3::Z * 0.2],
            bottom: SlabBottom::Depth(1.),
        };
        assert!(
            rail.sweep(DVec3::new(-2., -0.5, -1.), DVec3::new(-2., -0.5, 1.), 0.3)
                .is_none()
        );
    }

    /// A course of a dome a third of the way up, leaning in from 9 m to 7 m from its axis.
    #[test]
    fn a_shell_piece_stops_a_sphere_on_the_slope_it_draws() {
        let piece = ShellPiece {
            half_angle: 0.2,
            half_height_m: 2.0,
            foot: [9.0, 10.0],
            head: [7.0, 8.0],
        };
        let (axis_m, yaw) = (DVec3::new(-24_000.0, 771.0, 20_170.0), 0.7);
        let shell = Obstacle::Shell { axis_m, yaw, piece };
        let at =
            |r: f64, y: f64, turn: f64| axis_m + box_world(DVec3::new(r, y, r * turn.tan()), yaw);
        let lean = 1.25_f64.sqrt() / 2.0;
        for y in [-1.5, 0.0, 1.5] {
            for turn in [-0.15, 0.0, 0.15] {
                // From the axis out onto its inner face, and from outside onto its outer one.
                for (from, face) in [(0.0, 8.0 - 0.5 * y), (15.0, 9.0 - 0.5 * y)] {
                    let (a, b) = (at(from, y, turn), at(15.0 - from, y, turn));
                    let t = shell.sweep(a, b, 0.05).expect("a hit");
                    let off = box_local(a.lerp(b, t) - axis_m, yaw);
                    let gap = (off.x - face).abs();
                    assert!((gap - 0.05 * lean * 2.0).abs() < 1e-6, "{y} {turn}: {gap}");
                    assert!(!shell.holds(a.lerp(b, t), 0.05));
                    let hit = shell.contact(a.lerp(b, t + 0.002), 0.05).expect("contact");
                    assert!(hit.depth_m < 0.05, "{hit:?}");
                    let out = a.lerp(b, t + 0.002) + hit.normal * (hit.depth_m + CONTACT_SLOP_M);
                    assert!(!shell.holds(out, 0.05));
                }
            }
        }
        // Clear past its sides, under its foot and over its head.
        for p in [
            at(8.0, 0.0, 0.22),
            at(8.0, 0.0, -0.22),
            at(9.5, -2.1, 0.0),
            at(7.5, 2.1, 0.0),
            at(7.0, 0.0, 0.0),
        ] {
            assert!(!shell.holds(p, 0.05), "{p}");
        }
        assert!(shell.holds(at(8.5, 0.0, 0.0), 0.0));
        assert_eq!(shell.top_m(), 773.0);
        assert_eq!(shell.ground_distance_m(at(8.0, 0.0, 0.0).xz()), 0.0);
        assert!((shell.ground_distance_m(at(12.0, 0.0, 0.0).xz()) - 2.0).abs() < 1e-6);
        assert!(shell.anchor().distance(at(8.5, 0.0, 0.0)) < 1e-6);
        let over = clear_height_m(at(8.5, 0.0, 0.0), 0.1, &[shell]);
        assert!((over - 773.1).abs() < 1e-4, "{over}");
    }

    /// The crown of a dome comes to a thin tip on the axis: a sphere under it stops on its slope,
    /// not far short of the tip.
    #[test]
    fn a_shell_pieces_thin_tip_does_not_reach_past_itself() {
        let crown = Obstacle::Shell {
            axis_m: DVec3::ZERO,
            yaw: 0.0,
            piece: ShellPiece {
                half_angle: 0.2,
                half_height_m: 0.4,
                foot: [3.7, 4.2],
                head: [0.0, 0.15],
            },
        };
        let from = DVec3::new(0.05, -3.0, 0.0);
        let t = crown
            .sweep(from, from + DVec3::Y * 5.0, 0.05)
            .expect("the crown");
        let y = from.y + 5.0 * t;
        assert!((0.25..0.4).contains(&y), "{y}");
        let low = DVec3::new(-0.2, 0.3, 0.0);
        assert!(!crown.holds(low, 0.05));
    }

    /// A hull's plate leaning over the sand: solid from above and below, open past its edges.
    #[test]
    fn a_plate_at_any_angle_stops_on_both_faces() {
        let plate = Obstacle::Plate {
            corners_m: [
                Vec3::new(0.0, -20.0, 0.0),
                Vec3::new(8.0, -20.0, 0.0),
                Vec3::new(0.0, -14.0, 6.0),
            ],
            half_thick_m: 0.05,
        };
        let normal = DVec3::new(0.0, 1.0, -1.0).normalize();
        let on = DVec3::new(2.0, -18.0, 2.0);
        for side in [1.0, -1.0] {
            let (from, to) = (on + normal * 2.0 * side, on - normal * 2.0 * side);
            let t = plate.sweep(from, to, 0.1).expect("it is in the way");
            let at = from.lerp(to, t);
            assert!((at.distance(on) - 0.15).abs() < 0.02, "{at}");
            assert!(!plate.holds(at, 0.1));
            let hit = plate.contact(on + normal * 0.06 * side, 0.1).expect("in");
            assert!(hit.normal.dot(normal) * side > 0.99, "{hit:?}");
            assert!((hit.depth_m - 0.09).abs() < 1e-3, "{hit:?}");
        }
        // Along it, and past its slanting edge.
        let along = DVec3::X * 3.0;
        let over = on + normal * 0.2;
        assert_eq!(plate.sweep(over, over + along, 0.1), None);
        let past = DVec3::new(6.0, -16.0, 4.0);
        assert_eq!(plate.sweep(past + normal, past - normal, 0.1), None);
        assert!(plate.contact(past, 0.1).is_none());
        assert_eq!(plate.ground_distance_m(DVec2::new(1.0, 1.0)), 0.0);
        assert!((plate.ground_distance_m(DVec2::new(1.0, -3.0)) - 3.0).abs() < 0.06);
    }

    #[test]
    fn a_trunk_pushes_out_horizontally_within_its_height() {
        let c = trunk()
            .contact(DVec3::new(0.3, 102.0, 0.0), 0.1)
            .expect("inside");
        assert_eq!(c.normal, DVec3::X);
        assert!((c.depth_m - 0.1).abs() < 1e-6);
        // Touching is clear; above the top (the crown) and below the base nothing.
        assert!(
            trunk()
                .contact(DVec3::new(0.401, 102.0, 0.0), 0.1)
                .is_none()
        );
        assert!(trunk().contact(DVec3::new(0.0, 110.5, 0.0), 0.1).is_none());
        assert!(trunk().contact(DVec3::new(0.0, 99.0, 0.0), 0.1).is_none());
        // On the axis: pushed along +x.
        let axis = trunk().contact(DVec3::new(0.0, 105.0, 0.0), 0.1).unwrap();
        assert_eq!(axis.normal, DVec3::X);
    }

    #[test]
    fn a_boulder_pushes_out_along_its_radius() {
        let c = rock().contact(DVec3::new(5.0, 101.0, 0.0), 0.1).unwrap();
        assert_eq!(c.normal, DVec3::Y);
        assert!((c.depth_m - 0.1).abs() < 1e-6);
        assert!(rock().contact(DVec3::new(5.0, 101.2, 0.0), 0.1).is_none());
    }

    #[test]
    fn a_sweep_stops_at_the_first_touch() {
        // Straight at the trunk along -x from 2 m out: touches at 2 − 0.35 = 1.65 m of 4.
        let from = DVec3::new(2.0, 105.0, 0.0);
        let to = DVec3::new(-2.0, 105.0, 0.0);
        let t = trunk().sweep(from, to, 0.05).unwrap();
        assert!((t - 1.65 / 4.0).abs() < 1e-6, "{t}");
        // Passing beside it misses.
        let beside = DVec3::new(2.0, 105.0, 0.5);
        assert!(
            trunk()
                .sweep(beside, DVec3::new(-2.0, 105.0, 0.5), 0.05)
                .is_none()
        );
        // Down onto its top.
        let t = trunk()
            .sweep(
                DVec3::new(0.1, 112.0, 0.0),
                DVec3::new(0.1, 108.0, 0.0),
                0.05,
            )
            .unwrap();
        assert!((t - 0.5).abs() < 1e-6, "{t}");
        // The boulder, head on from 3 m.
        let t = rock()
            .sweep(
                DVec3::new(8.0, 100.0, 0.0),
                DVec3::new(5.0, 100.0, 0.0),
                0.05,
            )
            .unwrap();
        assert!((t - (3.0 - 1.05) / 3.0).abs() < 1e-6, "{t}");
        assert_eq!(
            sweep_share(from, to, 0.05, &[rock(), trunk()]),
            trunk().sweep(from, to, 0.05).unwrap()
        );
        assert_eq!(
            sweep_share(beside, beside + DVec3::X, 0.05, &[trunk()]),
            1.0
        );
    }

    #[test]
    fn clear_height_lifts_over_every_obstacle_it_meets() {
        let p = DVec3::new(0.2, 101.0, 0.0);
        let y = clear_height_m(p, 0.1, &[trunk()]);
        assert!(y > 110.0 && y < 110.001, "{y}");
        assert!(!trunk().holds(DVec3::new(p.x, y, p.z), 0.1));
        // Already clear: unchanged.
        assert_eq!(
            clear_height_m(DVec3::new(3.0, 101.0, 0.0), 0.1, &[trunk()]),
            101.0
        );
        // A boulder on top of the trunk's height: lifted over both.
        let stacked = Obstacle::Sphere {
            centre_m: DVec3::new(0.2, 110.5, 0.0),
            radius_m: 0.5,
        };
        let y = clear_height_m(p, 0.1, &[trunk(), stacked]);
        assert!(y >= 111.1 - 1e-9, "{y}");
    }

    /// A wall 10 m long (x), 1 m thick (z) and 6 m tall, standing on y = 100, turned `yaw`.
    fn wall(yaw: f32) -> Obstacle {
        Obstacle::OrientedBox {
            centre_m: DVec3::new(0.0, 103.0, 0.0),
            half_m: Vec3::new(5.0, 3.0, 0.5),
            yaw,
        }
    }

    /// Out of each kind of obstacle, straight up: clear of it, and with less than 5 cm to
    /// spare.
    #[test]
    fn a_sphere_lifts_clear_of_each_shape_and_no_higher() {
        const R: f64 = 0.4;
        let deck = Obstacle::Slab {
            top: [
                Vec3::new(-20., 6., 20.),
                Vec3::new(20., 6., 20.),
                Vec3::new(0., 6., -20.),
            ],
            bottom: SlabBottom::Depth(1.),
        };
        let hull = Obstacle::MovingBox {
            centre_m: DVec3::new(0.0, 103.0, 0.0),
            half_m: Vec3::new(5.0, 3.0, 0.5),
            yaw: 0.7,
            travel_m: Vec3::ZERO,
            sample_s: 0.1,
        };
        for (o, at) in [
            (trunk(), DVec3::new(0.0, 104.0, 0.0)),
            (rock(), DVec3::new(5.6, 100.2, 0.3)),
            (wall(0.7), DVec3::new(0.0, 102.0, 0.0)),
            // Beside the wall, less than the sphere's radius off its face.
            (wall(0.0), DVec3::new(1.0, 102.0, 0.7)),
            (hull, DVec3::new(0.0, 102.0, 0.0)),
            (deck, DVec3::new(0.0, 5.8, 0.0)),
        ] {
            assert!(o.holds(at, R), "{o:?}");
            let up = at.with_y(clear_height_m(at, R, &[o]));
            assert!(up.y > at.y && !o.holds(up, R), "{o:?}: {up}");
            let lower = up - DVec3::Y * 0.05;
            assert!(o.holds(lower, R), "{o:?}: {up} is higher than it needs");
        }
    }

    #[test]
    fn a_box_pushes_out_from_its_nearest_point() {
        // Beside the long face: straight out along +z.
        let c = wall(0.0).contact(DVec3::new(1.0, 102.0, 0.8), 0.5).unwrap();
        assert!((c.normal - DVec3::Z).length() < 1e-12, "{c:?}");
        assert!((c.depth_m - 0.2).abs() < 1e-9);
        // Off a vertical edge: diagonally.
        let c = wall(0.0).contact(DVec3::new(5.3, 102.0, 0.9), 0.5).unwrap();
        assert!(
            (c.normal - DVec3::new(0.6, 0.0, 0.8)).length() < 1e-9,
            "{c:?}"
        );
        assert!((c.depth_m).abs() < 1e-9 || c.depth_m > 0.0);
        // Clear, and touching counts as clear.
        assert!(
            wall(0.0)
                .contact(DVec3::new(0.0, 102.0, 1.0), 0.5)
                .is_none()
        );
        assert!(
            wall(0.0)
                .contact(DVec3::new(0.0, 106.6, 0.0), 0.5)
                .is_none()
        );
        // Its centre inside: out through the nearest face (here +z, 0.3 m in).
        let c = wall(0.0).contact(DVec3::new(2.0, 102.0, 0.2), 0.5).unwrap();
        assert!((c.normal - DVec3::Z).length() < 1e-12);
        assert!((c.depth_m - 0.8).abs() < 1e-9);
        // Turned a quarter: the long face now faces ±x.
        let turned = wall(std::f32::consts::FRAC_PI_2);
        let c = turned.contact(DVec3::new(0.8, 102.0, 1.0), 0.5).unwrap();
        assert!(c.normal.x.abs() > 0.999 && c.normal.x > 0.0, "{c:?}");
        assert!(turned.contact(DVec3::new(1.0, 102.0, 4.0), 0.5).is_some());
        assert!(
            wall(0.0)
                .contact(DVec3::new(1.0, 102.0, 4.0), 0.5)
                .is_none()
        );
        assert_eq!(wall(0.0).top_m(), 106.0);
        assert_eq!(wall(0.0).ground_distance_m(DVec2::new(1.0, 0.2)), 0.0);
        assert!((wall(0.0).ground_distance_m(DVec2::new(8.0, 4.5)) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn a_distance_within_reach_is_the_exact_one_and_none_beyond() {
        let (mut within, mut beyond) = (0, 0);
        for turn in 0..12 {
            let o = wall(0.5 * turn as f32);
            for x in -15..=15 {
                for z in -15..=15 {
                    let at = DVec2::new(f64::from(x), f64::from(z));
                    let exact = o.ground_distance_m(at);
                    let want = (exact <= 4.0).then_some(exact);
                    assert_eq!(o.ground_distance_within(at, 4.0), want, "{turn} {at}");
                    *(if want.is_some() {
                        &mut within
                    } else {
                        &mut beyond
                    }) += 1;
                }
            }
        }
        assert!(within > 1_000 && beyond > 1_000, "{within} {beyond}");
        let trunk = Obstacle::Capsule {
            base_m: DVec3::ZERO,
            height_m: 9.0,
            radius_m: 0.4,
        };
        assert_eq!(
            trunk.ground_distance_within(DVec2::new(3.0, 4.0), 5.0),
            Some(5.0)
        );
        assert_eq!(
            trunk.ground_distance_within(DVec2::new(3.0, 4.0), 4.9),
            None
        );
    }

    #[test]
    fn a_sweep_stops_on_a_box_face() {
        // Head on at the long face from 3 m out: touches when the sphere's front reaches it.
        let from = DVec3::new(1.0, 102.0, 3.0);
        let to = DVec3::new(1.0, 102.0, -3.0);
        let t = wall(0.0).sweep(from, to, 0.5).unwrap();
        assert!((t - 2.0 / 6.0).abs() < 1e-9, "{t}");
        // Over the top, and beside the end, it misses.
        assert!(
            wall(0.0)
                .sweep(
                    DVec3::new(1.0, 107.0, 3.0),
                    DVec3::new(1.0, 107.0, -3.0),
                    0.5
                )
                .is_none()
        );
        assert!(
            wall(0.0)
                .sweep(
                    DVec3::new(6.0, 102.0, 3.0),
                    DVec3::new(6.0, 102.0, -3.0),
                    0.5
                )
                .is_none()
        );
        // Starting inside: none, as for the other shapes.
        assert!(
            wall(0.0)
                .sweep(
                    DVec3::new(0.0, 102.0, 0.0),
                    DVec3::new(0.0, 102.0, 5.0),
                    0.5
                )
                .is_none()
        );
        // Down onto the roof.
        let t = wall(0.0)
            .sweep(
                DVec3::new(0.0, 110.0, 0.0),
                DVec3::new(0.0, 104.0, 0.0),
                0.5,
            )
            .unwrap();
        assert!((t - 3.5 / 6.0).abs() < 1e-9, "{t}");
    }

    #[test]
    fn clear_height_lifts_over_a_box() {
        let p = DVec3::new(0.0, 101.0, 0.0);
        let y = clear_height_m(p, 0.5, &[wall(0.3)]);
        assert!(y > 106.5 && y < 106.501, "{y}");
        assert!(!wall(0.3).holds(DVec3::new(p.x, y, p.z), 0.5));
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(crate::testkit::proptest_cases(256)))]

        /// A sweep's first touch is a touch, and nothing before it overlaps the box.
        #[test]
        fn a_box_sweep_stops_at_its_first_touch(
            yaw in -3.2f32..3.2,
            hx in 0.2f32..8.0, hy in 0.2f32..8.0, hz in 0.2f32..8.0,
            from in proptest::array::uniform3(-15.0f64..15.0),
            to in proptest::array::uniform3(-15.0f64..15.0),
            r in 0.05f64..1.5,
        ) {
            let o = Obstacle::OrientedBox { centre_m: DVec3::ZERO, half_m: Vec3::new(hx, hy, hz), yaw };
            let (from, to) = (DVec3::from(from), DVec3::from(to));
            proptest::prop_assume!(!o.holds(from, r));
            match o.sweep(from, to, r) {
                Some(t) => {
                    let at = from + (to - from) * t;
                    let gap = o.box_distance_m(at).unwrap() - r;
                    proptest::prop_assert!(gap.abs() < 1e-6, "{t} {gap}");
                    for k in 0..64 {
                        let early = from + (to - from) * (t * f64::from(k) / 64.0);
                        proptest::prop_assert!(!o.holds(early, r + 1e-6));
                    }
                }
                None => {
                    for k in 0..=64 {
                        let q = from + (to - from) * (f64::from(k) / 64.0);
                        proptest::prop_assert!(!o.holds(q, r), "{k}");
                    }
                }
            }
        }
    }

    mod rock {
        use super::*;
        use crate::voxel::RockKind;
        use crate::voxel::testkit::every_kind;

        fn rocks() -> Vec<Obstacle> {
            every_kind().into_iter().map(Obstacle::Rock).collect()
        }

        /// Whether a sphere of `r` at `p` is clear of the rock's drawn surface (its distance at
        /// least `r` less the estimate's slack).
        fn clear_of(o: &Obstacle, p: DVec3, r: f64) -> bool {
            let Obstacle::Rock(f) = o else { unreachable!() };
            f64::from(f.distance_m(p)) > 0.0 && !o.holds(p, r)
        }

        #[test]
        fn a_rock_pushes_a_sphere_out_of_it() {
            for o in rocks() {
                let Obstacle::Rock(f) = o else { unreachable!() };
                let (lo, hi) = f.local_bounds();
                let mut pushed = 0;
                for q in crate::voxel::testkit::sample_points(lo, hi, 9) {
                    let mut p = f.seat_m + f.dir_to_region(q);
                    let Some(first) = o.contact(p, 0.1) else {
                        continue;
                    };
                    assert!(first.depth_m > 0.0 && (first.normal.length() - 1.0).abs() < 1e-9);
                    // The fly's step pushes out up to four times a substep; deep inside, more.
                    for _ in 0..200 {
                        match o.contact(p, 0.1) {
                            Some(c) => p += c.normal * (c.depth_m + CONTACT_SLOP_M),
                            None => break,
                        }
                    }
                    assert!(clear_of(&o, p, 0.1), "{:?} still in at {p}", f.kind);
                    pushed += 1;
                }
                assert!(pushed > 0, "{:?} had no inside sample", f.kind);
            }
        }

        #[test]
        fn a_rock_sweep_stops_before_the_rock_and_misses_the_arch_hole() {
            for o in rocks() {
                let Obstacle::Rock(f) = o else { unreachable!() };
                let (lo, hi) = f.local_bounds();
                let mid = (lo + hi) / 2.0;
                // From well outside on each side straight at its middle.
                for dir in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::Y] {
                    let target = f.seat_m + f.dir_to_region(mid);
                    let from = target + f.dir_to_region(dir) * 60.0;
                    if o.holds(from, 0.1) {
                        continue;
                    }
                    let Some(t) = o.sweep(from, target, 0.1) else {
                        continue;
                    };
                    for k in 0..=32 {
                        let q = from + (target - from) * (t * f64::from(k) / 32.0);
                        assert!(f.distance_m(q) > 0.09, "{:?} swept into rock", f.kind);
                    }
                }
                if f.kind == RockKind::Arch {
                    // Through the hole along its axis.
                    let at =
                        |z: f32| f.seat_m + f.dir_to_region(Vec3::new(0.0, 0.5 * f.dims[3], z));
                    assert_eq!(o.sweep(at(-30.0), at(30.0), 0.1), None);
                }
            }
        }

        #[test]
        fn clear_height_lifts_a_sphere_out_of_a_rock() {
            for o in rocks() {
                let Obstacle::Rock(f) = o else { unreachable!() };
                let inside = f.seat_m + f.dir_to_region(Vec3::new(0.0, 0.3, 0.0));
                let y = clear_height_m(inside, 0.1, &[o]);
                let at = DVec3::new(inside.x, y, inside.z);
                assert!(!o.holds(at, 0.1), "{:?} still held at {y}", f.kind);
                assert!(y <= f.top_m() + 0.2 + 1e-6, "{:?} lifted to {y}", f.kind);
            }
        }

        /// Lifted over a rock, the fly is clear of it, and no higher than its own radius over the
        /// rock's top; where it is clear already it stays.
        #[test]
        fn the_fly_lifts_clear_of_a_rock_and_no_higher() {
            const R: f64 = 0.1;
            for o in rocks() {
                let Obstacle::Rock(f) = o else { unreachable!() };
                let (lo, hi) = f.local_bounds();
                let mut lifted = 0;
                for q in crate::voxel::testkit::sample_points(lo, hi, 7) {
                    let p = f.seat_m + f.dir_to_region(q);
                    let y = clear_height_m(p, R, &[o]);
                    if !o.holds(p, R) {
                        assert_eq!(y, p.y);
                        continue;
                    }
                    let up = DVec3::new(p.x, y, p.z);
                    assert!(!o.holds(up, R), "{:?} still in at {up}", f.kind);
                    assert!(y > p.y && y <= f.top_m() + R + 5.0 * CONTACT_SLOP_M);
                    lifted += 1;
                }
                assert!(lifted > 0, "{:?}", f.kind);
            }
        }
    }

    #[test]
    fn a_hall_is_roofed_even_under_a_hole_and_a_street_is_not() {
        let slab = |x: f64, y: f64, z: f64, half: Vec3| Obstacle::OrientedBox {
            centre_m: DVec3::new(x, y, z),
            half_m: half,
            yaw: 0.0,
        };
        // A ceiling 40 m up with a 9 m square hole in its middle.
        let (long, short) = (Vec3::new(20.0, 0.5, 7.75), Vec3::new(7.75, 0.5, 4.5));
        let holed = [
            slab(0.0, 40.0, 12.25, long),
            slab(0.0, 40.0, -12.25, long),
            slab(12.25, 40.0, 0.0, short),
            slab(-12.25, 40.0, 0.0, short),
        ];
        assert!(under_a_roof(DVec3::new(0.0, 2.0, 15.0), &holed));
        assert!(under_a_roof(DVec3::new(0.0, 2.0, 0.0), &holed), "the hole");
        assert!(!under_a_roof(DVec3::new(0.0, 39.0, 0.0), &holed), "in it");
        assert!(!under_a_roof(DVec3::new(0.0, 45.0, 15.0), &holed), "above");
        // A 20 m wide street between blocks 100 m tall.
        let block = Vec3::new(10.0, 50.0, 200.0);
        let street = [slab(20.0, 50.0, 0.0, block), slab(-20.0, 50.0, 0.0, block)];
        assert!(!under_a_roof(DVec3::new(0.0, 2.0, 0.0), &street));
        assert!(!under_a_roof(DVec3::new(0.0, 2.0, 0.0), &[]));
    }
}
