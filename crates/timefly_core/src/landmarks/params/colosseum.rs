//! Roman amphitheatres (the Colosseum) by stage: the oval, its arcades, what stands of it and
//! what was added.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Seats {
    #[default]
    Marble,
    Stripped,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Arena {
    Sand,
    Earth,
    Hypogeum,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Stern's 1807 spur: one brick slope from the wall's top to the ground.
    Sloped,
    /// Valadier's 1827 buttress: the arcade rebuilt in brick, a storey lower each bay.
    Stepped,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Buttress {
    /// The bay (a share of `bays`) where the standing wall ends, and how many bays the
    /// buttress runs on from it: forwards round the oval if positive, back if negative.
    pub at_bay: f32,
    pub bays: f32,
    pub style: Style,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Amphitheatre {
    pub outer_m: [f32; 2],
    pub bays: usize,
    /// The arcaded storeys' heights, then the attic's (m).
    pub storeys_m: Vec<f32>,
    pub wall_m: f32,
    pub cavea_m: Vec<[f32; 2]>,
    #[serde(default)]
    pub rings_m: Vec<[f32; 2]>,
    /// The bays `[from, to]` (going forwards, wrapping) where the outer wall still stands.
    #[serde(default)]
    pub standing: Option<[f32; 2]>,
    #[serde(default)]
    pub ruin_tops_m: Vec<f32>,
    #[serde(default)]
    pub seats: Seats,
    pub arena: Arena,
    /// The rebuilt floor's reach along the arena `[from, to]` (m of `x`).
    #[serde(default)]
    pub floor_x_m: Option<[f32; 2]>,
    #[serde(default)]
    pub buttresses: Vec<Buttress>,
    #[serde(default)]
    pub stations: bool,
    #[serde(default)]
    pub masts: bool,
}
