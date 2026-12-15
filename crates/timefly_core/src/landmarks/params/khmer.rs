//! Khmer temple mountains (Angkor Wat): moat, slabs, galleries, halls, terraces, towers and
//! stairs, in metres on the footprint's axes.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stuff {
    Sandstone,
    Laterite,
    Earth,
    Water,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Moat {
    pub outer_m: [f32; 4],
    pub inner_m: [f32; 4],
    /// The width (m) of the laterite steps along each bank.
    pub kerb_m: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Slab {
    pub rect_m: [f32; 4],
    pub top_m: f32,
    pub stuff: Stuff,
}

/// A ring of galleries round `rect_m`, `width_m` deep, from `base_m` under a roof whose eaves
/// and ridge are given; gate pavilions `[length, depth, top]` at each side's middle and corner
/// pavilions `[size, top]`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gallery {
    pub rect_m: [f32; 4],
    pub width_m: f32,
    pub base_m: f32,
    pub eaves_m: f32,
    pub top_m: f32,
    #[serde(default)]
    pub gates_m: Option<[f32; 3]>,
    #[serde(default)]
    pub corners_m: Option<[f32; 2]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hall {
    pub rect_m: [f32; 4],
    #[serde(default)]
    pub base_m: f32,
    pub eaves_m: f32,
    pub top_m: f32,
}

/// A stepped platform: `tiers` steps from `base_m` to `top_m`, each inset `inset_m`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Terrace {
    pub rect_m: [f32; 4],
    pub base_m: f32,
    pub top_m: f32,
    pub tiers: u32,
    pub inset_m: f32,
}

/// A lotus-bud tower: its centre, base, tiers `[top, half-width]` climbing from the base, and
/// its tip's height.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tower {
    pub at_m: [f32; 2],
    pub base_m: f32,
    pub tiers_m: Vec<[f32; 2]>,
    pub tip_m: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Temple {
    #[serde(default)]
    pub moat: Option<Moat>,
    #[serde(default)]
    pub slabs: Vec<Slab>,
    #[serde(default)]
    pub walls_m: Vec<Vec<[f32; 2]>>,
    /// The walls' top and thickness (m).
    #[serde(default)]
    pub wall_m: Option<[f32; 2]>,
    #[serde(default)]
    pub galleries: Vec<Gallery>,
    #[serde(default)]
    pub halls: Vec<Hall>,
    #[serde(default)]
    pub terraces: Vec<Terrace>,
    #[serde(default)]
    pub towers: Vec<Tower>,
    /// Flights `[x_top, z_top, x_foot, z_foot, width, y_foot, y_top]`.
    #[serde(default)]
    pub stairs_m: Vec<[f32; 7]>,
}
