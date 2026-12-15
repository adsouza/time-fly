//! St Peter's: Old St Peter's, the new basilica's piers, body, façade, dome, colonnade and
//! square, by stage.
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Old {
    /// The nave and aisles `[x0, x1]`, their half-widths `[nave, with aisles]`, the nave's
    /// wall and ridge and the aisles' roof at the nave and at the outer wall (m).
    pub nave_m: [f32; 2],
    pub width_m: [f32; 2],
    pub nave_h_m: [f32; 2],
    pub aisle_h_m: [f32; 2],
    /// The transept `[x0, x1, half-width, wall, ridge]`.
    pub transept_m: Option<[f32; 5]>,
    /// The apse `[x, radius, height]`, round its west end at `x`.
    pub apse_m: Option<[f32; 3]>,
    /// The atrium `[x0, x1, half-width, portico depth, height]`.
    pub atrium_m: Option<[f32; 5]>,
    /// The bell tower `[x, z, side, top, spire]`.
    pub tower_m: Option<[f32; 5]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Piers {
    pub centre_m: [f32; 2],
    /// From the crossing's centre to each pier's centre (along both axes), the piers' side, the
    /// arches' springing and top.
    pub offset_m: f32,
    pub side_m: f32,
    pub spring_m: f32,
    pub top_m: f32,
    /// The new choir's walls `[x0, x1, half-width, height]` (x0 the far end).
    pub choir_m: Option<[f32; 4]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub outline_m: Vec<[f32; 2]>,
    pub top_m: f32,
    /// The nave's roof `[x0, x1, half-width, ridge]`.
    pub nave_m: [f32; 4],
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Facade {
    /// Its face's `x`, its half-width, depth and top, and its statues' height.
    pub x_m: f32,
    pub half_m: f32,
    pub depth_m: f32,
    pub top_m: f32,
    pub statues_m: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dome {
    pub at_m: [f32; 2],
    /// The drum `[radius, base, top]`.
    pub drum_m: [f32; 3],
    /// The shell's profile `[radius, height]` from the drum's top to the lantern's foot.
    pub shell_m: Vec<[f32; 2]>,
    /// The lantern `[radius, top]`, and the cross's top.
    pub lantern_m: [f32; 2],
    pub cross_m: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Colonnade {
    /// Each arm's centre; the arms bow away from the axis.
    pub centres_m: Vec<[f32; 2]>,
    pub radii_m: [f32; 2],
    pub sweep_deg: f32,
    pub top_m: f32,
    pub statues_m: f32,
    /// The straight wings `[x0, z0, x1, z1, width]` along their inner edge.
    pub wings_m: Vec<[f32; 5]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Basilica {
    #[serde(default)]
    pub old: Option<Old>,
    #[serde(default)]
    pub rotundas_m: Vec<[f32; 5]>,
    #[serde(default)]
    pub piers: Option<Piers>,
    #[serde(default)]
    pub body: Option<Body>,
    #[serde(default)]
    pub facade: Option<Facade>,
    #[serde(default)]
    pub dome: Option<Dome>,
    /// Lesser domes `[x, z, radius, base, top]`.
    #[serde(default)]
    pub minor_domes_m: Vec<[f32; 5]>,
    #[serde(default)]
    pub colonnade: Option<Colonnade>,
    /// The paving's ellipse `[x, z, half-length, half-width]`.
    #[serde(default)]
    pub paving_m: Option<[f32; 4]>,
    /// The obelisk `[x, z, pedestal, shaft]`.
    pub obelisk_m: [f32; 4],
    /// Fountains `[x, z, radius]`.
    #[serde(default)]
    pub fountains_m: Vec<[f32; 3]>,
}
