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
    /// What rises over the gate, if anything but battlements does.
    #[serde(default)]
    pub gable: Option<GateGable>,
    /// Whether the head house lies under a hipped roof, with eaves in place of battlements.
    #[serde(default)]
    pub hip: bool,
    /// Whether a second head house, the same as the first, closes the drill hall's far end.
    #[serde(default)]
    pub twin: bool,
    /// Where the gate stands along the front, from -1 at the left end to 1 at the right. Under a
    /// square tower that stands there it opens through the tower's foot.
    #[serde(default)]
    pub gate: f32,
    /// Its towers; none, where it has none or where no source describes them.
    #[serde(default)]
    pub towers: Vec<ArmoryTower>,
}

fn whole() -> f32 {
    1.0
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GateGable {
    /// Steep, between two finials.
    Pointed,
    /// Plain and as wide as a third of the front.
    Broad,
    Stepped,
}

/// A tower or a turret of an armory.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArmoryTower {
    pub plan: TowerPlan,
    /// Where it stands along the front (-1 the left end as seen from the street, 1 the right) and
    /// toward the back (0 the front, 1 the back wall).
    pub at: [f32; 2],
    /// Half its width (m).
    pub half_m: f32,
    /// The top of its walls (m).
    pub height_m: f32,
    /// The height it is corbelled out of the wall at (m); 0, it stands on the ground.
    #[serde(default)]
    pub from_m: f32,
    #[serde(default)]
    pub cap: TowerCap,
    /// Whether a slender round turret climbs each corner of a square tower.
    #[serde(default)]
    pub turrets: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TowerPlan {
    Round,
    Square,
    Octagon,
}

/// What a tower ends in.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TowerCap {
    #[default]
    Battlements,
    /// A steep slate roof; on a square tower with corner turrets, the turrets carry it.
    Cone,
    /// The same in green copper.
    Copper,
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
