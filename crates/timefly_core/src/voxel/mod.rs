//! The voxel tier's rock (design spec §7.3; voxel plan 2026-12-08): real 3D rock near the fly
//! where the height field can't show it: sea stacks, arches, overhangs, ledges and karst
//! towers.
//!
//! - **Rock on top only** (owner ruling V-R1, 2026-12-08). Every feature stands on the drawn
//!   ground or the seabed and may lean over it; nothing is carved out of the ground. So the
//!   fly's floor stays the drawn ground (or the water over it), and the terrain gets no clip:
//!   there is no seam between the rock and the CDLOD surface.
//! - **What a feature is** ([`RockFeature`]): a kind, a seat (region-local metres: the point
//!   on the ground its own frame stands on), a turn about the vertical, a handful of sizes and
//!   a seed. Its shape is a signed distance in its own frame ([`shape`]): an analytic form per
//!   kind, displaced by two octaves of the shared gradient noise sampled in feature-local
//!   metres (small numbers, so f32 holds them to well under a millimetre wherever the feature
//!   stands), closed flat at its foot below the ground. What the fly collides with
//!   (`flight::obstacles::Obstacle::Rock`) and what is drawn ([`mesh`]) read the same
//!   distance, so the fly stops at the rock it sees.
//! - **Where** ([`place`]): cube-face lattice cells, one salt per kind, kept by the kind's
//!   probability at the cell's point from what the region knows: the era's coast and sea
//!   level, biome, ice, rock exposure, slope and vegetation era (plan, placement rules).
//!   The grid has no lithology and no real cliff below its 293 m texels, so every feature is
//!   generated: karst towers stand only inside a planet-fixed noise "carbonate province",
//!   which is invented (builder's call C7).
//! - **How big** (call C1): 3–40 m across and at most [`MAX_FEATURE_HEIGHT_M`] tall, drawn
//!   within [`ROCK_WINDOW_M`] of the camera, so a fade over the window's last quarter hides
//!   every arrival.

pub mod karst;
pub mod mesh;
pub mod place;
pub mod shape;

use bevy_math::{DVec2, DVec3, Vec3};

use crate::region::biome::{BiomeClass, VegetationEra};

pub use place::{RockField, features_in};

/// Rock is drawn within this distance of the camera, along the ground (m).
pub const ROCK_WINDOW_M: f64 = 256.0;
/// No feature stands taller than this above its seat (m), the stacks' water depth included.
pub const MAX_FEATURE_HEIGHT_M: f32 = 40.0;
/// No feature reaches farther than this from its seat, along the ground (m): what a tile's
/// neighbours must look past to find every feature that covers a point of it.
pub const MAX_FEATURE_REACH_M: f64 = 48.0;

/// A kind of rock feature.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RockKind {
    /// A tapered column standing in the sea off a cliffed coast.
    SeaStack,
    /// A ring of rock with a hole through it: on a cliffed coast, or in a desert.
    Arch,
    /// A slab jutting out of a steep rocky slope.
    Overhang,
    /// Two to four thin shelves of rock stepping up a rocky slope.
    Ledges,
    /// A steep, fluted limestone pinnacle.
    KarstTower,
}

impl RockKind {
    /// Every kind, in discriminant order.
    pub const ALL: [RockKind; 5] = [
        RockKind::SeaStack,
        RockKind::Arch,
        RockKind::Overhang,
        RockKind::Ledges,
        RockKind::KarstTower,
    ];
}

/// One rock feature (module docs). The meaning of `dims` depends on the kind (all metres but
/// counts and shares):
///
/// | Kind | `dims` |
/// |---|---|
/// | [`RockKind::SeaStack`] | base radius, top radius, height, the cross-section's x squash (0.7–1) |
/// | [`RockKind::Arch`] | half length (along local x), height, the hole's half width, the hole's height, half thickness (along z) |
/// | [`RockKind::Overhang`] | half width (along x), reach (downhill, +z), thickness, the underside's height over the seat, slope |
/// | [`RockKind::Ledges`] | half width, reach, thickness, rise between shelves, count (2–4), then each shelf's offset along z (uphill is negative) |
/// | [`RockKind::KarstTower`] | base radius, top radius, height, flutes round it, the flutes' phase (radians) |
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RockFeature {
    pub kind: RockKind,
    /// Where its frame stands (region-local m): `x, z` the centre, `y` the seat height.
    pub seat_m: DVec3,
    /// Its turn about `+y` (radians), as `Quat::from_rotation_y`: local `+z` points along
    /// `(sin yaw, cos yaw)` in region `(x, z)`.
    pub yaw: f32,
    /// The kind's sizes (table above).
    pub dims: [f32; 9],
    /// Its foot is cut flat this far below the seat (m).
    pub foot_m: f32,
    /// Its cell's seed: the noise and every size come from it.
    pub seed: u32,
    /// The biome and era its colour comes from (the terrain palette's rock).
    pub biome: BiomeClass,
    pub era: VegetationEra,
    /// The water standing round it (m), for one that stands in the sea.
    pub water_m: Option<f32>,
}

impl RockFeature {
    /// A region-local point in the feature's own frame (m, f32: the offsets are small).
    pub fn to_local(&self, p: DVec3) -> Vec3 {
        let d = p - self.seat_m;
        let (s, c) = f64::from(self.yaw).sin_cos();
        Vec3::new(
            (c * d.x - s * d.z) as f32,
            d.y as f32,
            (s * d.x + c * d.z) as f32,
        )
    }

    /// A direction in the feature's frame back in region axes ([`Self::to_local`]'s turn).
    pub fn dir_to_region(&self, v: Vec3) -> DVec3 {
        let (s, c) = f64::from(self.yaw).sin_cos();
        let v = v.as_dvec3();
        DVec3::new(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
    }

    /// The signed distance (m) from region-local `p` to its surface: negative inside.
    /// A lower bound on the true distance divided by [`shape::LIPSCHITZ`] (see [`shape`]).
    pub fn distance_m(&self, p: DVec3) -> f32 {
        shape::distance(self, self.to_local(p))
    }

    /// The distance's gradient at region-local `p` (unit length where it is defined), by
    /// central differences `eps_m` either side.
    pub fn gradient(&self, p: DVec3, eps_m: f32) -> DVec3 {
        self.dir_to_region(shape::gradient(self, self.to_local(p), eps_m))
    }

    /// Its bounding box in its own frame (m), the noise's reach included: `(min, max)`.
    pub fn local_bounds(&self) -> (Vec3, Vec3) {
        shape::bounds(self)
    }

    /// The height of its top (m, region-local).
    pub fn top_m(&self) -> f64 {
        self.seat_m.y + f64::from(self.local_bounds().1.y)
    }

    /// Whether region-local ground point `(x, z)` lies under any part of it, within `margin_m`
    /// of its footprint (its bounding box seen from above): plants and field boulders keep off
    /// it (call C5).
    pub fn covers(&self, x: f64, z: f64, margin_m: f32) -> bool {
        let l = self.to_local(DVec3::new(x, self.seat_m.y, z));
        let (lo, hi) = self.local_bounds();
        l.x >= lo.x - margin_m
            && l.x <= hi.x + margin_m
            && l.z >= lo.z - margin_m
            && l.z <= hi.z + margin_m
    }

    /// Whether its footprint (its bounding box seen from above) comes within `margin_m` of the
    /// region-local square of side `size_m` from `min`: neither the square's axes nor the
    /// footprint's part the two boxes.
    pub fn over_square(&self, min: DVec2, size_m: f64, margin_m: f64) -> bool {
        let (lo, hi) = self.local_bounds();
        let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
        let apart = |of: [DVec2; 4], lo: DVec2, hi: DVec2| {
            let least = of.into_iter().reduce(DVec2::min).unwrap_or_default();
            let most = of.into_iter().reduce(DVec2::max).unwrap_or_default();
            (least - hi).max_element().max((lo - most).max_element()) > margin_m
        };
        let seat = DVec2::new(self.seat_m.x, self.seat_m.z);
        let own = corners.map(|(u, v)| {
            let d = self.dir_to_region(lo + (hi - lo) * Vec3::new(u, 0.0, v));
            seat + DVec2::new(d.x, d.z)
        });
        let square = corners.map(|(u, v)| {
            let l = self.to_local(DVec3::new(
                min.x + size_m * f64::from(u),
                self.seat_m.y,
                min.y + size_m * f64::from(v),
            ));
            DVec2::new(f64::from(l.x), f64::from(l.z))
        });
        let flat = |v: Vec3| DVec2::new(f64::from(v.x), f64::from(v.z));
        !apart(own, min, min + size_m) && !apart(square, flat(lo), flat(hi))
    }

    /// Its horizontal distance from region-local `(x, z)` to its footprint (m; 0 over it).
    pub fn ground_distance_m(&self, at: DVec2) -> f64 {
        let l = self.to_local(DVec3::new(at.x, self.seat_m.y, at.y));
        let (lo, hi) = self.local_bounds();
        let dx = (lo.x - l.x).max(l.x - hi.x).max(0.0);
        let dz = (lo.z - l.z).max(l.z - hi.z).max(0.0);
        f64::from(dx.hypot(dz))
    }
}

#[cfg(test)]
pub(crate) mod testkit;
