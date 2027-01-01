//! Parts of a landmark that move: those that open as the fly comes near and close behind it
//! (SkyDome's roof, and the doors of the buildings it may enter), and an engine and wheels that run
//! by the clock.
//!
//! A landmark has any number of [`Mover`]s ([`movers`]), each with one opening from 0 (closed) to
//! 1, which its [`Trigger`] eases by the fly's distance. A mover draws one or more parts; each part
//! is a [`Model`] made where it stands closed and carried by [`Mover::pose`], so opening costs no
//! new meshes. Parts alike may share a mesh ([`Mover::draws`]). [`Mover::colliders`] gives its boxes at any opening. [`super::model_of`] leaves the
//! parts out of the landmark's own model; the shell draws them as its children, poses them each
//! frame and hands the boxes to the fly with the landmark's own.
//!
//! To add a kind: a variant of [`Kind`], its arms here, and its landmark in [`movers`]. A door
//! ([`Door`]) needs only hanging in its model ([`Model::doors`]), and a difference engine
//! ([`Engine`]) only standing in its ([`Model::engines`]). So does what just turns
//! ([`Whirl`], [`Model::whirls`]).

use crate::prelude::*;
use timefly_core::landmarks::params::Params;

use super::doors::{Door, Lamp};
use super::models::{Collider, Lod, Model};
use super::skydome;
use timefly_landmarks_kit::difference_engine::Engine;
use timefly_landmarks_kit::whirl_meshes;
use timefly_landmarks_kit::whirls::Whirl;

pub use timefly_landmarks_kit::moving::Trigger;

/// What moves.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Kind {
    /// SkyDome's four roof panels.
    Roof(skydome::Roof),
    /// A door's two leaves.
    Door(Door),
    /// A difference engine, which runs whether or not the fly is near.
    Engine(Engine),
    /// A wheel or a beacon, which turns all the time.
    Whirl(Whirl),
}

/// One thing of a landmark's that opens.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mover {
    pub trigger: Trigger,
    pub kind: Kind,
}

impl Mover {
    /// The meshes of its parts at `lod`, each where it stands closed, in the landmark's model
    /// space (what turns by the clock, about its own axis).
    pub fn parts(&self, lod: Lod) -> Vec<Model> {
        match self.kind {
            Kind::Roof(roof) => skydome::PANELS.map(|p| roof.panel(p, lod)).into(),
            // Far off the building is solid, and has no doors.
            Kind::Door(_) | Kind::Whirl(_) if lod == Lod::Far => Vec::new(),
            Kind::Door(door) => (0..Door::LEAVES).map(|i| door.leaf(i, lod)).collect(),
            Kind::Engine(_) if lod == Lod::Full => Engine::parts(),
            Kind::Engine(_) => Vec::new(),
            Kind::Whirl(whirl) => vec![whirl_meshes::part(whirl.make)],
        }
    }

    /// For each of its parts at `lod`, which of the `meshes` of [`Self::parts`] it draws.
    pub fn draws(&self, lod: Lod, meshes: usize) -> Vec<usize> {
        match self.kind {
            Kind::Engine(_) if lod == Lod::Full => Engine::draws(),
            _ => (0..meshes).collect(),
        }
    }

    /// The lamps that light its parts, about each part's own middle, if it stands in the
    /// lamplight.
    pub fn lamps(&self) -> Option<&'static [Lamp]> {
        matches!(self.kind, Kind::Engine(_)).then_some(&Engine::GLOW)
    }

    /// Where its part `part` (an index of [`Self::draws`]) stands with it `open`, `clock_s`
    /// seconds into the game.
    pub fn pose(&self, part: usize, open: f32, clock_s: f64) -> (Vec3, Quat) {
        match self.kind {
            Kind::Roof(roof) => roof.pose(skydome::PANELS[part], open),
            Kind::Door(door) => door.pose(part, open),
            Kind::Engine(engine) => engine.pose(part, clock_s),
            Kind::Whirl(whirl) => whirl.pose(clock_s),
        }
    }

    /// Its boxes with it `open`, in the landmark's model space.
    pub fn colliders(&self, open: f32) -> Vec<Collider> {
        match self.kind {
            Kind::Roof(roof) => roof.colliders(open),
            Kind::Door(door) => door.colliders(open),
            // The still parts' boxes hold it.
            Kind::Engine(_) | Kind::Whirl(_) => Vec::new(),
        }
    }
}

/// The trigger of what never opens.
const NEVER: Trigger = Trigger {
    at: Vec2::ZERO,
    height: None,
    opens_m: 0.0,
    closes_m: 0.0,
    seconds: 1.0,
};

/// What moves in a landmark's stage, given its `full` model: nothing, in most.
pub fn movers(params: &Params, full: &Model) -> Vec<Mover> {
    let roof = match params {
        Params::Stadium(p) => skydome::Roof::of(p),
        _ => None,
    };
    let roof = roof.map(|roof| Mover {
        trigger: skydome::TRIGGER,
        kind: Kind::Roof(roof),
    });
    let doors = full.doors.iter().map(|&door| Mover {
        trigger: door.trigger(),
        kind: Kind::Door(door),
    });
    let engines = full.engines.iter().map(|&engine| Mover {
        trigger: NEVER,
        kind: Kind::Engine(engine),
    });
    let whirls = full.whirls.iter().map(|&whirl| Mover {
        trigger: NEVER,
        kind: Kind::Whirl(whirl),
    });
    let clockwork = engines.chain(whirls);
    roof.into_iter().chain(doors).chain(clockwork).collect()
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
