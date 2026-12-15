//! Talud-tablero sites (Teotihuacan, Chichén Itzá): stepped pyramids, colonnades, towers, floors
//! and walls, and how the stone is finished.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    Plaster,
    Ruin,
    Overgrown,
    Stone,
}

/// Which stone the site is built of.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Palette {
    #[default]
    Teotihuacan,
    Maya,
    Adobe,
}

/// The side of a rectangle a stair climbs: `+x`, `-x`, `+z` or `-z`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Face {
    #[serde(rename = "+x")]
    PlusX,
    #[serde(rename = "-x")]
    MinusX,
    #[serde(rename = "+z")]
    PlusZ,
    #[serde(rename = "-z")]
    MinusZ,
}

/// A stair up `face`, `width_m` wide, centred on the face (or `offset_m` along it), from body
/// `first` (counted from 0 at the foot) up to body `bodies` (the summit when unset): a stair
/// that starts above a platform built against the body's foot.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stair {
    pub face: Face,
    pub width_m: f32,
    #[serde(default)]
    pub offset_m: f32,
    #[serde(default)]
    pub first: usize,
    #[serde(default)]
    pub bodies: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pyramid {
    /// The first body's foot `[x0, z0, x1, z1]`.
    pub rect_m: [f32; 4],
    /// The height (m) its foot stands at: 0 on the ground, or the top of the part it stands on.
    #[serde(default)]
    pub base_m: f32,
    pub bodies: Vec<[f32; 4]>,
    #[serde(default)]
    pub stairs: Vec<Stair>,
    /// A temple on the summit, `[height, inset]` (m): drawn only as built.
    #[serde(default)]
    pub temple_m: Option<[f32; 2]>,
    /// The spacing (m) of the heads projecting from its tableros, where it has them.
    #[serde(default)]
    pub heads_m: Option<f32>,
    /// Its turn (degrees, from `+x` toward `+z`) about its foot's centre.
    #[serde(default)]
    pub yaw_deg: f32,
    /// Its own finish, where it differs from the site's.
    #[serde(default)]
    pub finish: Option<Finish>,
    /// Whether its summit temple outlasted the city (stone vaults, not thatch): drawn overgrown
    /// and restored too.
    #[serde(default)]
    pub temple_survives: bool,
}

/// Square columns on a grid over `rect_m`, `spacing_m` apart, `height_m` tall, standing on
/// `base_m`; roofed as built.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Columns {
    pub rect_m: [f32; 4],
    pub spacing_m: f32,
    pub height_m: f32,
    #[serde(default)]
    pub base_m: f32,
    #[serde(default)]
    pub yaw_deg: f32,
    /// Its own finish, where it differs from the site's.
    #[serde(default)]
    pub finish: Option<Finish>,
}

/// A round tower at `centre_m`, `radius_m` across, from `base_m` up `height_m`; domed as built.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tower {
    pub centre_m: [f32; 2],
    pub radius_m: f32,
    #[serde(default)]
    pub base_m: f32,
    pub height_m: f32,
    /// Its own finish, where it differs from the site's.
    #[serde(default)]
    pub finish: Option<Finish>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Floor {
    pub rect_m: [f32; 4],
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Wall {
    pub from_m: [f32; 2],
    pub to_m: [f32; 2],
    pub thick_m: f32,
    pub bottom_m: f32,
    pub top_m: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub finish: Finish,
    #[serde(default)]
    pub palette: Palette,
    #[serde(default)]
    pub pyramids: Vec<Pyramid>,
    #[serde(default)]
    pub columns: Vec<Columns>,
    #[serde(default)]
    pub towers: Vec<Tower>,
    #[serde(default)]
    pub floors: Vec<Floor>,
    #[serde(default)]
    pub walls: Vec<Wall>,
}
