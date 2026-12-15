//! The Sagrada Família by stage: apse, nave, transept, crossing, façades and towers.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stone {
    Nativity,
    Passion,
    New,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Apostle,
    Evangelist,
    Mary,
    Jesus,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Apse {
    /// The half disc's centre on the axis, and its radius (m).
    pub centre_x_m: f32,
    pub radius_m: f32,
    pub wall_m: f32,
    pub chapels: usize,
    /// The vault's roof over the apse (m), once built.
    #[serde(default)]
    pub roof_m: Option<f32>,
    pub stone: Stone,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Body {
    /// Its extent along the axis, and its half width across it (m).
    pub x_m: [f32; 2],
    pub half_m: f32,
    /// How far its middle lies off the axis it runs across (m): the transept's along the nave.
    #[serde(default)]
    pub centre_m: f32,
    /// The outer aisles' walls (m).
    pub wall_m: f32,
    /// The central nave's clerestory and its roof's ridge (m), once vaulted.
    #[serde(default)]
    pub clerestory_m: Option<[f32; 2]>,
    /// Only the outer walls stand, to `wall_m`.
    #[serde(default)]
    pub open: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Facade {
    /// The porch's outer face across the axis (m; negative for the Nativity side), its span
    /// along the axis and its depth inward.
    pub z_m: f32,
    pub x_m: [f32; 2],
    pub depth_m: f32,
    /// The porch's height and the gable's peak over its middle (m).
    pub porch_m: f32,
    pub gable_m: f32,
    pub stone: Stone,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tower {
    pub at_m: [f32; 2],
    pub kind: Kind,
    pub radius_m: f32,
    pub top_m: f32,
    /// Still rising: how high it stands (m), cut flat, without its pinnacle.
    #[serde(default)]
    pub built_m: Option<f32>,
    pub stone: Stone,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Church {
    #[serde(default)]
    pub apse: Option<Apse>,
    #[serde(default)]
    pub nave: Option<Body>,
    #[serde(default)]
    pub transept: Option<Body>,
    /// The crossing's stepped mass, `[top, half]` from its foot up (m).
    #[serde(default)]
    pub crossing_m: Vec<[f32; 2]>,
    #[serde(default)]
    pub facades: Vec<Facade>,
    #[serde(default)]
    pub towers: Vec<Tower>,
}
