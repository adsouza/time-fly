//! The observation wheels that turn: their legs stand still, the rim turns about the hub and
//! the cabins stay level outside it.

use std::f32::consts::TAU;

use crate::prelude::*;
use timefly_core::landmarks::params::Params;

use super::models::{Collider, Lod, Model};
use super::{high_roller, london_eye};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wheel {
    LondonEye,
    HighRoller,
}

/// A moving part of a wheel: the rim or one cabin.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Motion {
    Rim,
    Pod(usize),
}

/// The time (s) in which a wheel goes round once. The real ones take thirty minutes, too slow to be
/// seen to turn.
const TURN_S: f64 = 300.0;

/// How far a wheel has turned (rad) after `seconds`.
pub fn phase(seconds: f64) -> f32 {
    (seconds.rem_euclid(TURN_S) / TURN_S * std::f64::consts::TAU) as f32
}

impl Wheel {
    /// The wheel that a stage draws, if it draws one.
    pub fn of(params: &Params) -> Option<Self> {
        match params {
            Params::LondonEye(_) => Some(Self::LondonEye),
            Params::HighRoller(_) => Some(Self::HighRoller),
            _ => None,
        }
    }

    /// Cabins, the hub, the cabins' distance from it and half a cabin's size.
    fn measures(self) -> (usize, Vec3, f32, Vec3) {
        match self {
            Self::LondonEye => {
                use london_eye::{HUB, POD_HALF, POD_ORBIT, PODS};
                (PODS, HUB, POD_ORBIT, POD_HALF)
            }
            Self::HighRoller => {
                use high_roller::{HUB, POD_HALF, POD_ORBIT, PODS};
                (PODS, HUB, POD_ORBIT, POD_HALF)
            }
        }
    }

    /// Where a part stands at `phase` ([`phase`]), in model space: its translation and
    /// rotation.
    pub fn pose(self, part: Motion, phase: f32) -> (Vec3, Quat) {
        let (pods, hub, orbit, _) = self.measures();
        match part {
            Motion::Rim => (hub, Quat::from_rotation_z(phase)),
            Motion::Pod(i) => {
                let turn = phase + TAU * i as f32 / pods as f32;
                (hub + radial(turn, orbit), Quat::IDENTITY)
            }
        }
    }

    /// The cabins' colliders at `phase`.
    pub fn pod_colliders(self, phase: f32) -> Vec<Collider> {
        let (_, _, _, half) = self.measures();
        self.cabins()
            .map(|pod| Collider {
                shell: None,
                yaw: 0.,
                centre: self.pose(pod, phase).0,
                half,
            })
            .collect()
    }

    /// Every cabin's motion, in order.
    pub fn cabins(self) -> impl Iterator<Item = Motion> {
        (0..self.measures().0).map(Motion::Pod)
    }

    /// The parts that stand still.
    pub fn frame(self, lod: Lod) -> Model {
        match self {
            Self::LondonEye => london_eye::frame(lod),
            Self::HighRoller => high_roller::frame(),
        }
    }

    fn rotor(self, lod: Lod, centre: Vec3) -> Model {
        match self {
            Self::LondonEye => london_eye::rotor(lod, centre),
            Self::HighRoller => high_roller::rotor(lod, centre),
        }
    }

    fn pod(self, lod: Lod, centre: Vec3) -> Model {
        match self {
            Self::LondonEye => london_eye::pod(centre, lod),
            Self::HighRoller => high_roller::pod(centre, lod),
        }
    }

    /// The models of the moving parts at `lod`, about their own centres: the rim (posed by
    /// [`Motion::Rim`]) and one cabin, which every [`Motion::Pod`] draws.
    pub fn moving_parts(self, lod: Lod) -> (Model, Model) {
        (self.rotor(lod, Vec3::ZERO), self.pod(lod, Vec3::ZERO))
    }

    /// The whole wheel as it first stands, for inspecting the model and checking its place.
    pub fn build(self, lod: Lod) -> Model {
        let mut m = self.frame(lod);
        m.extend(self.rotor(lod, self.measures().1));
        for pod in self.cabins() {
            m.extend(self.pod(lod, self.pose(pod, 0.0).0));
        }
        m.colliders.extend(self.pod_colliders(0.0));
        m
    }
}

pub(crate) fn radial(angle: f32, radius: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    Vec3::new(cos * radius, sin * radius, 0.0)
}

pub(crate) fn collide_beam(m: &mut Model, start: Vec3, end: Vec3, radius: f32, pieces: usize) {
    let step = (end - start) / pieces as f32;
    for j in 0..pieces {
        m.collide(
            start + step * (j as f32 + 0.5),
            step.abs() + Vec3::splat(2.0 * radius),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheels_turn_once_in_five_minutes_with_level_cabins_and_matching_collision() {
        assert_eq!(phase(300.0), phase(0.0));
        let quarter = phase(75.0);
        for (wheel, top) in [(Wheel::LondonEye, 135.0), (Wheel::HighRoller, 167.6)] {
            let (_, hub, orbit, half) = wheel.measures();
            let (_, rim) = wheel.pose(Motion::Rim, quarter);
            let (pod, pod_turn) = wheel.pose(Motion::Pod(0), quarter);
            assert!((pod - (hub + Vec3::Y * orbit)).length() < 1e-4);
            assert_eq!(pod_turn, Quat::IDENTITY);
            assert!((rim * Vec3::X - Vec3::Y).length() < 1e-5);
            assert_eq!(wheel.pod_colliders(quarter)[0].centre, pod);
            assert!((pod.y + half.y - top).abs() < 0.01);
        }
    }
}
