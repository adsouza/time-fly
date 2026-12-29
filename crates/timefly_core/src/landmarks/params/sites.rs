//! Landmarks drawn from a surveyed site file, chosen by `site` and dated by a year or phase.
use super::phases::Raised;
use crate::deep_time::CalendarYear;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Trees {
    /// Just planted: the 1670s, after 1775 and after 1999.
    Young,
    /// Half grown.
    Medium,
    /// Full grown.
    Mature,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
/// A formal garden's pad at Versailles (`formal_garden`).
pub struct FormalGarden {
    pub site: String,
    pub pad: String,
    pub year: CalendarYear,
    pub trees: Trees,
    #[serde(default)]
    pub seed: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
/// The Forbidden City's halls (`palace_halls`).
pub struct PalaceHalls {
    pub site: String,
    #[serde(default)]
    pub seed: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
/// An Inca citadel's terraces and houses (`terraces`, Machu Picchu).
pub struct IncaTerraces {
    pub site: String,
    #[serde(default)]
    pub roofs: bool,
    #[serde(default)]
    pub overgrown: bool,
    #[serde(default)]
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KofunFinish {
    Stone,
    Grass,
    Forest,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
/// A keyhole tomb and its moats (`kofun`).
pub struct Kofun {
    pub site: String,
    pub finish: KofunFinish,
    #[serde(default)]
    pub third_moat: bool,
    #[serde(default)]
    pub seed: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
/// A field of temples in one cell of a surveyed plain (`temple_field`, Bagan).
pub struct TempleField {
    pub site: String,
    pub cell: String,
    #[serde(default)]
    pub seed: u32,
    #[serde(default)]
    pub ruin_share: f32,
    /// The lattice (m) on which the shell samples the drawn ground under the field, so each
    /// monument sits on its own ground.
    #[serde(default)]
    pub ground_step_m: Option<f32>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
/// A rock citadel (`rock_citadel`, Sigiriya).
pub struct RockCitadel {
    pub site: String,
    #[serde(default)]
    pub lion: bool,
    #[serde(default)]
    pub paws: bool,
    #[serde(default)]
    pub roofs: bool,
    #[serde(default)]
    pub overgrown: bool,
    #[serde(default)]
    pub stairs: bool,
    #[serde(default)]
    pub seed: u32,
}

/// A named site drawn whole, at an optional phase (`world_site`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorldSite {
    pub site: String,
    #[serde(default)]
    pub phase: Option<String>,
}

/// A surveyed site at a named phase (Carthage, Lujiazui's towers, the Doric temples' and
/// others' builders).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SitePhase {
    pub site: String,
    pub phase: String,
}

/// A surveyed site as it stood in a year (`historic_precinct`, `surveyed_parts`,
/// `surveyed_mound`, `westminster`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SiteYear {
    pub site: String,
    pub year: CalendarYear,
}

/// A surveyed site at a named phase, seated on the drawn ground sampled every
/// `ground_step_m` (`historic_sanctuary`, `sultanahmet_precinct`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GroundedSitePhase {
    pub site: String,
    pub phase: String,
    #[serde(default)]
    pub ground_step_m: Option<f32>,
}

/// A surveyed landscape's layers as they stood in a year (`surveyed_landscape`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Landscape {
    pub site: String,
    /// The year whose layers are drawn.
    pub phase: CalendarYear,
    /// What the model raises above the surveyed outlines.
    #[serde(default)]
    pub raised: Vec<Raised>,
    #[serde(default)]
    pub ground_step_m: Option<f32>,
}

/// A river monument (`river_monument`: Shwedagon and its neighbours).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RiverMonument {
    pub site: String,
    pub phase: String,
    #[serde(default)]
    pub ground_step_m: Option<f32>,
    /// A stupa's height at this phase.
    #[serde(default)]
    pub height_m: Option<f32>,
}

/// A stone monument (`stone_monument`: Carnac's rows, Segovia's aqueduct and others).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StoneMonument {
    pub site: String,
    pub phase: String,
    /// A field of standing stones by name.
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub ground_step_m: Option<f32>,
    /// An arcade's length, bays, heights at its two ends and its orders (one or two tiers).
    #[serde(default)]
    pub length: Option<f32>,
    #[serde(default)]
    pub bays: Option<u32>,
    #[serde(default)]
    pub start_height: Option<f32>,
    #[serde(default)]
    pub end_height: Option<f32>,
    #[serde(default)]
    pub orders: Option<u32>,
}

/// A stepped earthwork or platform mound (`stepped_earthwork`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SteppedEarthwork {
    pub site: String,
    pub phase: String,
    /// Talud-tablero masonry drawn over the mound.
    #[serde(default)]
    pub masonry: Option<super::mesoamerica::Site>,
    /// A roof `[x0, z0, x1, z1]`.
    #[serde(default)]
    pub roof_m: Option<[f32; 4]>,
    #[serde(default)]
    pub height_m: Option<f32>,
    #[serde(default)]
    pub ground_step_m: Option<f32>,
}

/// Mapped water terraces (`terraced_water`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub site: String,
}

/// A site's surveyed building footprints, sunk into the ground (`footprint_blocks`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FootprintBlocks {
    pub site: String,
    #[serde(default)]
    pub sink_m: f32,
}

/// A small island drawn whole, for land the terrain's texels miss (`narrow_island`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NarrowIsland {
    /// Its shore, `[x, z]` points, not closed.
    pub shore_m: Vec<[f32; 2]>,
    /// Its level ground above the entry's fixed height.
    pub height_m: f32,
    pub edge: IslandEdge,
}

/// How an island meets the water.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IslandEdge {
    /// A sheer stone sea wall, with grass on top.
    Wall,
    /// A stone mole, paved on top.
    Mole,
    /// A sand beach sloping into the water.
    Beach,
}

/// One of the Pudong waterfront's buildings (`pudong_waterfront`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PudongBuilding {
    pub building: String,
}

/// A Nubian cemetery's pyramids (`nubian_cemetery`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NubianCemetery {
    pub phase: String,
    pub cemetery: String,
    /// Tombs `[x, z, base, height]`.
    #[serde(default)]
    pub tombs_m: Option<Vec<[f32; 4]>>,
}

/// A landmark drawn as it stood in a year (`neuschwanstein`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Year {
    pub year: CalendarYear,
}

/// A landmark drawn at a named phase (`doric_temple`, `pillar_enclosures`, `potala_palace`,
/// `monks_mound`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    pub phase: String,
}

/// A Chacoan great house (`pueblo_great_house`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pueblo {
    pub site: String,
    pub ruined: bool,
    #[serde(default)]
    pub early: bool,
}

/// Poverty Point's ridges, with or without Mound A (`poverty_point`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PovertyPoint {
    pub mound_a: bool,
}

/// One piece of a fortified site: a wall, keep, gate or hall (`fortified_halls`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FortifiedHall {
    pub piece: String,
    #[serde(default)]
    pub phase: Option<String>,
    pub length_m: f32,
    pub width_m: f32,
    pub height_m: f32,
    /// A keep's tiers.
    #[serde(default)]
    pub tiers: Option<u32>,
    /// How a rock-cut church is hollowed, when the fly may go in: its name.
    #[serde(default)]
    pub inside: Option<String>,
}

/// A Buddha carved in a cliff (`cliff_buddha`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CliffBuddha {
    pub site: String,
    /// The share of the figure carved.
    pub carved: f32,
    #[serde(default)]
    pub pavilion: bool,
    #[serde(default)]
    pub weathered: bool,
}

/// A statue on a summit (`summit_statue`, Christ the Redeemer).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SummitStatue {
    pub site: String,
    #[serde(default)]
    pub statue: StatueState,
    #[serde(default)]
    pub station: bool,
    #[serde(default)]
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StatueState {
    #[default]
    None,
    Rising,
    Built,
}

/// Land reclaimed from the sea in surveyed outlines (`reclaimed_shores`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReclaimedShores {
    pub site: String,
    /// How many of the outlines stand (all when unset).
    #[serde(default)]
    pub count: Option<u32>,
}
