//! What a castle-like US armory's model is given, from the armories' table
//! ([`armories`](crate::landmarks::armories)).
use serde::Deserialize;

/// A castle-like armory: a battlemented head house on the street and a drill hall behind it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Armory {
    /// From the street to the back, and along the street (m).
    pub size_m: [f32; 2],
    pub masonry: ArmoryMasonry,
    pub roof: DrillHallRoof,
    /// How deep the head house is (m).
    pub head_m: f32,
    /// How much of the width along the street the drill hall takes; none, no hall stands.
    #[serde(default = "whole")]
    pub hall: f32,
    /// The floors of the head house.
    pub floors: u8,
    /// Whether a gable rises over the gate.
    #[serde(default)]
    pub gable: bool,
    /// Where the gate stands along the front, from -1 at the left end to 1 at the right.
    #[serde(default)]
    pub gate: f32,
    pub towers: Vec<ArmoryTower>,
}

fn whole() -> f32 {
    1.0
}

/// A tower: its plan, where it stands along the front (-1 the left end as seen from the street, 1
/// the right) and toward the back (0 the front, 1 the back wall), half its width and its height (m).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct ArmoryTower(pub TowerPlan, pub f32, pub f32, pub f32, pub f32);

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TowerPlan {
    Round,
    Square,
    Octagon,
}

/// What an armory is built of.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArmoryMasonry {
    /// Red brick over rough brownstone.
    Brownstone,
    /// Red brick with pale stone trim.
    Red,
    /// Yellow or tan brick with stone trim.
    Buff,
    /// Grey granite or limestone.
    Grey,
    /// Red sandstone.
    Sandstone,
}

/// The roof of the drill hall.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DrillHallRoof {
    /// A great vault on iron arches.
    Vault,
    Gable,
    Flat,
}
