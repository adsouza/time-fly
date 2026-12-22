//! Parts of a landmark that open as the fly comes near and close behind it: SkyDome's roof.
//!
//! A landmark has any number of [`Mover`]s ([`movers`]), each with one opening from 0 (closed) to
//! 1, which its [`Trigger`] eases by the fly's distance. A mover draws one or more parts; each part
//! is a [`Model`] made where it stands closed and carried by [`Mover::pose`], so opening costs no
//! new meshes. [`Mover::colliders`] gives its boxes at any opening. [`super::model_of`] leaves the
//! parts out of the landmark's own model; the shell draws them as its children, poses them each
//! frame and hands the boxes to the fly with the landmark's own.
//!
//! To add a kind: a variant of [`Kind`], its arms here, and its landmark in [`movers`].

use crate::prelude::*;
use timefly_core::landmarks::params::Params;

use super::models::{Collider, Lod, Model};
use super::skydome;

/// When a mover opens.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Trigger {
    /// The point (m, model space, `x` and `z`) the fly's distance is measured from.
    pub at: Vec2,
    /// It opens for a fly nearer (m) than this, and closes behind one farther than `closes_m`:
    /// apart, so that a fly at the edge doesn't set it to and fro.
    pub opens_m: f32,
    pub closes_m: f32,
    /// How long (s) it takes to open or close.
    pub seconds: f32,
}

impl Trigger {
    /// The opening `dt` seconds on from `open`, for a fly `distance_m` from [`Self::at`].
    pub fn step(&self, open: f32, distance_m: f32, dt: f32) -> f32 {
        let step = dt / self.seconds;
        if distance_m < self.opens_m {
            (open + step).min(1.0)
        } else if distance_m > self.closes_m {
            (open - step).max(0.0)
        } else {
            open
        }
    }
}

/// What moves.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Kind {
    /// SkyDome's four roof panels.
    Roof(skydome::Roof),
}

/// One thing of a landmark's that opens.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mover {
    pub trigger: Trigger,
    pub kind: Kind,
}

impl Mover {
    /// Its parts' meshes at `lod`, each where it stands closed, in the landmark's model space.
    pub fn parts(&self, lod: Lod) -> Vec<Model> {
        match self.kind {
            Kind::Roof(roof) => skydome::PANELS.map(|p| roof.panel(p, lod)).into(),
        }
    }

    /// Where its part `part` (an index of [`Self::parts`]) stands with it `open`.
    pub fn pose(&self, part: usize, open: f32) -> (Vec3, Quat) {
        match self.kind {
            Kind::Roof(roof) => roof.pose(skydome::PANELS[part], open),
        }
    }

    /// Its boxes with it `open`, in the landmark's model space.
    pub fn colliders(&self, open: f32) -> Vec<Collider> {
        match self.kind {
            Kind::Roof(roof) => roof.colliders(open),
        }
    }
}

/// What opens in a landmark's stage: nothing, in most.
pub fn movers(params: &Params) -> Vec<Mover> {
    match params {
        Params::Stadium(p) => skydome::Roof::of(p)
            .map(|roof| Mover {
                trigger: skydome::TRIGGER,
                kind: Kind::Roof(roof),
            })
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mover_opens_for_a_near_fly_and_closes_behind_it() {
        let t = skydome::TRIGGER;
        let mut open = 0.0;
        for _ in 0..200 {
            open = t.step(open, t.opens_m - 1.0, 0.05);
        }
        assert_eq!(open, 1.0);
        let between = 0.5 * (t.opens_m + t.closes_m);
        assert_eq!(t.step(open, between, 0.05), 1.0, "between the two it stays");
        assert!(t.step(open, t.closes_m + 1.0, 0.05) < 1.0);
        assert_eq!(t.step(0.0, t.closes_m + 1.0, 0.05), 0.0);
    }
}
