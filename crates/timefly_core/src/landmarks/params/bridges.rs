//! Bridges, causeways, locks and dams: lengths in metres along the footprint's length axis
//! (`x`) and across it (`z`), heights above the landmark's base.
use serde::Deserialize;

/// A steel arch bridge carrying a deck through or over its arch (Hell Gate, Sydney Harbour).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArchBridge {
    pub span_m: f32,
    /// `[bearing, bottom crown, top crown, end depth]`.
    pub arch_m: [f32; 4],
    pub trusses_z: [f32; 2],
    pub panels: u32,
    pub chord_m: [f32; 2],
    pub deck_width_m: f32,
    pub road_m: f32,
    pub deck_depth_m: f32,
    pub pylon_x_m: f32,
    /// `[length, width, height]`.
    pub pylon_m: [f32; 3],
    pub pylon_z_m: f32,
    pub ends_m: [f32; 2],
    /// Approach spans at the first end, then the second.
    pub approach_spans: [u32; 2],
    #[serde(default = "rail_and_road")]
    pub outer_lanes: [Lane; 2],
    #[serde(default)]
    pub paint: ArchPaint,
    /// How much of the arch stands (0 to 1).
    #[serde(default = "whole")]
    pub arch_built: f32,
    #[serde(default = "yes")]
    pub deck: bool,
    #[serde(default)]
    pub approaches: Approaches,
    #[serde(default = "whole")]
    pub pylons_built: f32,
}

fn whole() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

fn rail_and_road() -> [Lane; 2] {
    [Lane::Rail, Lane::Road]
}

/// What an arch bridge's outer lane carries.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Lane {
    Rail,
    Tram,
    Road,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ArchPaint {
    #[default]
    Grey,
    HellGateRed,
}

/// What carries an arch bridge's approaches.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Approaches {
    #[default]
    Decks,
    Piers,
}

/// A suspension bridge (Brooklyn, Golden Gate, Tower Bridge's neighbours).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SuspensionBridge {
    pub main_span_m: f32,
    pub side_spans_m: [f32; 2],
    pub approaches_m: [f32; 2],
    /// Street heights at the two ends, where the table fixes them (the shell otherwise
    /// takes them from the drawn ground).
    #[serde(default)]
    pub approach_end_m: Option<[f32; 2]>,
    pub tower_height_m: f32,
    /// `[length, width]`.
    pub tower_m: [f32; 2],
    /// A masonry tower's arch `[width, height]`.
    #[serde(default)]
    pub arch_m: Option<[f32; 2]>,
    pub clearance_m: f32,
    pub deck_width_m: f32,
    #[serde(default)]
    pub truss_m: Option<f32>,
    pub cable_sag_m: f32,
    /// `[length, across, height]`.
    pub anchorage_m: [f32; 3],
    pub cables_m: Vec<f32>,
    #[serde(default)]
    pub stay_reach_m: f32,
    #[serde(default)]
    pub stays_per_side: u32,
    #[serde(default)]
    pub style: TowerStyle,
    #[serde(default)]
    pub paint: Option<SuspensionPaint>,
    /// A steel tower's leg width.
    #[serde(default)]
    pub leg_m: Option<f32>,
    /// A steel tower's struts (heights).
    #[serde(default)]
    pub struts_m: Option<Vec<f32>>,
    #[serde(default)]
    pub suspender_step_m: Option<f32>,
    #[serde(default)]
    pub viaduct_piers_m: Option<Vec<f32>>,
    /// The openings a masonry approach leaves for the streets that run under it, each
    /// `[centre, width]` along the bridge from mid-span.
    #[serde(default)]
    pub street_openings_m: Vec<[f32; 2]>,
    /// The raised paths beside a steel bridge's roadway.
    #[serde(default)]
    pub side_paths: Option<SidePaths>,
}

/// A raised path along each side of a bridge's roadway, round the outside of its towers.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidePaths {
    /// The roadway's width between the paths' kerbs.
    pub roadway_m: f32,
    /// A path's width where it passes a tower.
    pub at_towers_m: f32,
    /// Whether a railing stands between the paths and the traffic.
    #[serde(default)]
    pub barriers: bool,
    /// The side whose path is for bicycles.
    #[serde(default)]
    pub cycles: Option<PathSide>,
}

/// A side of a bridge, looking along its length (north along the Golden Gate Bridge).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PathSide {
    Left,
    Right,
}

impl PathSide {
    /// The side's direction across the bridge in its model.
    pub fn sign(self) -> f32 {
        match self {
            PathSide::Left => -1.0,
            PathSide::Right => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TowerStyle {
    #[default]
    Masonry,
    Steel,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SuspensionPaint {
    Tan,
    InternationalOrange,
    Grey,
}

/// A cantilever truss bridge (Queensboro).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CantileverBridge {
    #[serde(default)]
    pub paint: CantileverPaint,
    pub spans_m: Vec<f32>,
    pub approaches_m: [f32; 2],
    pub bottom_m: f32,
    pub upper_deck_m: f32,
    pub peak_m: f32,
    pub low_m: f32,
    pub finial_m: f32,
    pub trusses_z: [f32; 2],
    pub deck_width_m: f32,
    pub pier_m: [f32; 2],
    pub anchorage_m: f32,
    pub panel_m: f32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CantileverPaint {
    #[default]
    Grey,
}

/// A bascule bridge between towers (Tower Bridge).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BasculeBridge {
    pub span_m: f32,
    /// `[along, across]`.
    pub pier_m: [f32; 2],
    pub tower_m: [f32; 2],
    pub tower_height_m: f32,
    pub roof_m: f32,
    /// `[width, height]`.
    pub arch_m: [f32; 2],
    pub road_m: f32,
    pub deck_width_m: f32,
    /// `[height, depth, width]`.
    pub walkway_m: [f32; 3],
    pub walkways_z: Vec<f32>,
    pub side_spans_m: f32,
    pub chains_z: Vec<f32>,
    pub chain_top_m: f32,
    /// `[along, across, height]`.
    pub shore_tower_m: [f32; 3],
    #[serde(default)]
    pub approaches_m: [f32; 2],
    pub paint: BasculePaint,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BasculePaint {
    Chocolate,
    BattleshipGrey,
    BlueWhite,
}

/// A causeway over tidal flats (Mont-Saint-Michel) or a lake (Tenochtitlan's).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Causeway {
    /// `[x, z, height]` along the course.
    pub course_m: Vec<[f32; 3]>,
    pub width_m: f32,
    pub road: Road,
    /// The course points (first, last) of a jetty.
    #[serde(default)]
    pub jetty: Option<[u32; 2]>,
    /// The course points (first, last) of each short timber bridge over a cut in the bank
    /// (Tenochtitlan's causeways, whose removable bridges let canoes through), on piles as a
    /// jetty is.
    #[serde(default)]
    pub bridges: Vec<[u32; 2]>,
    /// The course points (first, last) of each breach: the bank is gone there and the water
    /// runs through (Nezahualcóyotl's dike after 1521).
    #[serde(default)]
    pub breaches: Vec<[u32; 2]>,
    #[serde(default)]
    pub facing: Facing,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Road {
    Gravel,
    Asphalt,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    #[default]
    Stone,
    Grass,
}

/// A flight of canal locks (Panama).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LockFlight {
    pub lanes: u32,
    /// `[length, width]`.
    pub chamber_m: [f32; 2],
    pub levels_m: Vec<f32>,
    pub gate_m: f32,
    #[serde(default)]
    pub centre_wall_m: f32,
    pub side_wall_m: f32,
    pub depth_m: f32,
    pub freeboard_m: f32,
    #[serde(default)]
    pub approach_m: [f32; 2],
    pub gates: Gates,
    /// Water-saving basins `[z, width, count]`.
    #[serde(default)]
    pub basins_m: Option<[f32; 3]>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Gates {
    Mitre,
    Rolling,
}

/// A dam wall along its crest: embankment or masonry, from the landmark table or the
/// worldwide dam walls ([`crate::landmarks::dam_walls`]).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dam {
    /// The crest line `[x, z]`.
    pub crest_m: Vec<[f32; 2]>,
    pub height_m: f32,
    pub crest_width_m: f32,
    #[serde(default)]
    pub footing_m: f32,
    pub style: DamStyle,
    /// An embankment's `[upstream, downstream]` slopes (run over rise).
    #[serde(default)]
    pub slopes: Option<[f32; 2]>,
    /// A masonry dam's base width.
    #[serde(default)]
    pub base_width_m: Option<f32>,
    /// A masonry dam's sluices `[count, width, gate height, sill]`.
    #[serde(default)]
    pub sluices: Option<[f32; 4]>,
    #[serde(default)]
    pub finish: DamFinish,
    /// Intake towers `[x, z, radius, base, top]`.
    #[serde(default)]
    pub towers_m: Vec<[f32; 5]>,
    #[serde(default)]
    pub halls: Vec<DamHall>,
    /// Where the crest gates start and end along the crest (m).
    #[serde(default)]
    pub gate_chainage_m: Option<[f32; 2]>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DamStyle {
    Embankment,
    Masonry,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DamFinish {
    #[default]
    Granite,
    Concrete,
}

/// A powerhouse beside a dam: its outline `[x, z]` and roof height.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DamHall {
    pub outline_m: Vec<[f32; 2]>,
    pub top_m: f32,
}

/// A concrete gravity dam in sections (Three Gorges).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GravityDam {
    pub height_m: f32,
    pub crest_width_m: f32,
    pub base_width_m: f32,
    #[serde(default)]
    pub footing_m: f32,
    /// Where the upstream face stands across the footprint, which is centred on the dam and
    /// its powerhouses rather than on the face.
    #[serde(default)]
    pub face_z_m: f32,
    /// The spillway's crest over the riverbed.
    #[serde(default)]
    pub spill_m: Option<f32>,
    /// A powerhouse hall's `[depth, height]` from the dam's toe.
    #[serde(default)]
    pub powerhouse_m: Option<[f32; 2]>,
    pub sections: Vec<DamSection>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    Solid,
    Spillway,
    Powerhouse,
}

/// A run of a gravity dam along its axis.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DamSection {
    pub from_m: f32,
    pub to_m: f32,
    pub kind: SectionKind,
    #[serde(default)]
    pub bays: u32,
    #[serde(default)]
    pub units: u32,
}

/// A ship lift beside a dam (Three Gorges).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShipLift {
    /// `[length, width, height]`.
    pub towers_m: [f32; 3],
    pub chamber_m: [f32; 3],
    pub chamber_at_m: f32,
    #[serde(default)]
    pub upper_head_m: Option<[f32; 2]>,
}
