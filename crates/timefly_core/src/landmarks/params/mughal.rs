//! Mughal complexes (Taj Mahal, Agra Fort): platforms, blocks with their pishtaqs, domes and
//! chhatris, minarets, walls, ramparts and gardens, in metres on the footprint's axes.
use serde::Deserialize;
pub type Chhatri = [f32; 5];

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stone {
    Marble,
    Sandstone,
    /// Lime plaster over the stone (Agra Fort's audience hall, the barracks).
    Plaster,
}

/// A raised rectangle `[x0, z0, x1, z1]` with its top (m) and stone.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Platform {
    pub rect_m: [f32; 4],
    pub top_m: f32,
    pub stone: Stone,
}

/// A dome on its drum: its centre relative to the block's, the drum's radius and top, the
/// bulb's widest radius and its top, and the finial's top (m above the ground).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dome {
    pub at_m: [f32; 2],
    pub drum_m: [f32; 2],
    pub bulb_m: [f32; 2],
    pub finial_m: f32,
}

/// A building's mass.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub at_m: [f32; 2],
    pub size_m: [f32; 2],
    #[serde(default)]
    pub base_m: f32,
    pub top_m: f32,
    pub stone: Stone,
    /// The corners cut back this far (m) along each side.
    #[serde(default)]
    pub chamfer_m: f32,
    /// The faces with a pishtaq: "+x", "-x", "+z" or "-z".
    #[serde(default)]
    pub arches: Vec<String>,
    /// The pishtaq's width and top (m).
    #[serde(default)]
    pub pishtaq_m: Option<[f32; 2]>,
    #[serde(default)]
    pub domes: Vec<Dome>,
    /// Corner turrets' radius and top (m), each crowned by a kiosk.
    #[serde(default)]
    pub turrets_m: Option<[f32; 2]>,
    #[serde(default)]
    pub chhatris_m: Vec<Chhatri>,
    /// The block turned about its centre (degrees from `+x` toward `+z`).
    #[serde(default)]
    pub yaw_deg: f32,
}

/// A rampart along a polyline with its own top and thickness (m).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rampart {
    pub line_m: Vec<[f32; 2]>,
    pub top_m: f32,
    pub thick_m: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Complex {
    #[serde(default)]
    pub platforms: Vec<Platform>,
    #[serde(default)]
    pub blocks: Vec<Block>,
    /// `[x, z, base, top, radius]`.
    #[serde(default)]
    pub minarets_m: Vec<[f32; 5]>,
    #[serde(default)]
    pub walls_m: Vec<Vec<[f32; 2]>>,
    /// The walls' top and thickness (m).
    #[serde(default)]
    pub wall_m: Option<[f32; 2]>,
    /// `[x, z, radius, top]`.
    #[serde(default)]
    pub towers_m: Vec<[f32; 4]>,
    #[serde(default)]
    pub ramparts: Vec<Rampart>,
    /// Rectangles `[x0, z0, x1, z1]`.
    #[serde(default)]
    pub walks_m: Vec<[f32; 4]>,
    #[serde(default)]
    pub water_m: Vec<[f32; 4]>,
    #[serde(default)]
    pub lawns_m: Vec<[f32; 4]>,
    /// Rows `[x0, z0, x1, z1, spacing, height]`.
    #[serde(default)]
    pub cypresses_m: Vec<[f32; 6]>,
}
