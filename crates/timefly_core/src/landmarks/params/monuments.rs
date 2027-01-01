//! Monuments drawn from their own measurements: pyramids, the Sphinx, stone circles, carved
//! cliffs and heads, moai, rock temples, the Statue of Liberty and an abbey on its rock.
use serde::{Deserialize, Deserializer};

/// A seed written as a whole number, also as a float with no fraction (`7.0`).
fn whole<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let v = f64::deserialize(d)?;
    if v.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&v) {
        Ok(v as u32)
    } else {
        Err(serde::de::Error::custom(format!("{v} is not a whole seed")))
    }
}

/// A square pyramid (Giza).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pyramid {
    pub base_m: f32,
    /// As it stands at this stage.
    pub height_m: f32,
    pub casing: Casing,
    /// The face a gash is cut into (Menkaure, 1196).
    #[serde(default)]
    pub gash: Option<String>,
    /// A step pyramid's steps.
    #[serde(default)]
    pub steps: Option<u32>,
    /// Enterable interior state for the Great Pyramid of Khufu.
    #[serde(default)]
    pub interior: Option<KhufuInterior>,
}

/// Historical interior state of the Great Pyramid of Khufu.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum KhufuInterior {
    /// 2560 BCE–819 CE: original north entrance, burial goods, oil lamps.
    Ancient,
    /// 820–1355 CE: smooth casing with Al-Ma'mun's forced tunnel and emptied chambers.
    Forced,
    /// 1356 CE–present: stripped core, both entrances, Grand Gallery walkway, bright warm lighting.
    Modern,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Casing {
    Smooth,
    /// The stepped core, its casing stripped.
    Stripped,
    /// Casing left near the apex (Khafre).
    Cap,
    /// Menkaure's granite lower courses.
    GraniteBase,
    /// A step pyramid.
    Steps,
}

/// The Great Sphinx.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sphinx {
    pub length_m: f32,
    pub height_m: f32,
    pub width_m: f32,
    pub sand: SphinxSand,
    pub nose: bool,
    #[serde(default)]
    pub roman_stair: bool,
}

/// How much sand buries the Sphinx.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SphinxSand {
    Clear,
    /// To the shoulders over the whole body.
    Shoulders,
    /// The rear only, once the front was dug out.
    Front,
}

/// Stonehenge.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StoneCircle {
    pub bank_height_m: f32,
    pub stones: Stones,
    /// The numbers of stones down beyond the ruin's own (after 1797 and 1900).
    #[serde(default)]
    pub fallen: Vec<u32>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stones {
    None,
    Complete,
    Ruined,
}

/// Which way a carved face looks, seen from the footprint's `+z` side.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    Left,
    Right,
}

/// Niches cut in a cliff with figures in them (Bamiyan).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CliffNiches {
    /// `[length, depth, height]`.
    pub cliff_m: [f32; 3],
    #[serde(default)]
    pub skirt_m: f32,
    /// Each niche `[x, width, height, depth]`.
    pub niches_m: Vec<[f32; 4]>,
    pub figures_m: Vec<f32>,
    pub figures: Vec<Figure>,
    /// Each figure's robe; stone where unset.
    #[serde(default)]
    pub robes: Option<Vec<Robe>>,
    #[serde(default)]
    pub caves: u32,
    #[serde(default, deserialize_with = "whole")]
    pub seed: u32,
    #[serde(default)]
    pub rubble_m: f32,
    pub face: Facing,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Figure {
    Uncut,
    Faced,
    Faceless,
    Gone,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Robe {
    Carmine,
    Lapis,
    Worn,
    Stone,
}

/// Heads carved in a summit (Mount Rushmore).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SummitHeads {
    /// `[half-length, back, front]`.
    pub massif_m: [f32; 3],
    /// `[x, z, along, across, top, spread]`.
    pub hill_m: [f32; 6],
    pub knobs_m: Vec<[f32; 6]>,
    /// `[half-width, tilt (degrees)]`.
    pub face_m: [f32; 2],
    #[serde(default)]
    pub skirt_m: f32,
    #[serde(default, deserialize_with = "whole")]
    pub seed: u32,
    /// Each head `[x, chin, size, turn, recess]`.
    pub heads_m: Vec<[f32; 5]>,
    /// The share of each head carved.
    pub carved: Vec<f32>,
    /// Whose each head is.
    pub likeness: Vec<President>,
    #[serde(default)]
    pub talus_m: f32,
    pub face: Facing,
}

/// The presidents of Mount Rushmore.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum President {
    Washington,
    Jefferson,
    Roosevelt,
    Lincoln,
}

/// A row of moai on their ahu (Rapa Nui).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MoaiRow {
    /// `[length, width, height]`.
    pub ahu_m: [f32; 3],
    #[serde(default)]
    pub wings_m: Option<[f32; 2]>,
    pub moai_m: Vec<f32>,
    /// The moai wearing a pukao.
    #[serde(default)]
    pub pukao: Vec<u32>,
    pub pose: Pose,
    pub face: Facing,
    #[serde(default, deserialize_with = "whole")]
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Pose {
    Standing,
    Toppled,
    Scattered,
}

/// A temple cut into a hill with colossi at its front (Abu Simbel).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RockTemple {
    /// `[length, depth, height]`.
    pub hill_m: [f32; 3],
    /// The great temple `[x, width, height]`.
    pub great_m: [f32; 3],
    pub colossus_m: f32,
    /// The colossus broken (0 to 3).
    #[serde(default)]
    pub broken: Option<u32>,
    /// The small temple `[x, width, height]`.
    pub small_m: [f32; 3],
    #[serde(default)]
    pub small_out_m: f32,
    pub figures: u32,
    #[serde(default)]
    pub sand_m: f32,
    pub face: Facing,
}

/// The Statue of Liberty on its island and star fort.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Liberty {
    pub island_m: Vec<[f32; 2]>,
    pub island_height_m: f32,
    pub fort_m: Vec<[f32; 2]>,
    pub fort_height_m: f32,
    /// `[bottom side, top side]`.
    pub foundation_m: [f32; 2],
    pub pedestal_base_m: f32,
    /// `[bottom side, top side, height]`.
    pub pedestal_m: [f32; 3],
    pub statue_m: f32,
    #[serde(default)]
    pub copper: Copper,
    #[serde(default)]
    pub flame: Flame,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Copper {
    New,
    #[default]
    Verdigris,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Flame {
    Gilt,
    #[default]
    Copper,
}

/// A Cistercian abbey, from the monasteries' table
/// ([`monasteries`](crate::landmarks::monasteries)).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Monastery {
    pub state: MonasteryState,
    pub masonry: Masonry,
    /// Whether its church ends in a round apse, rather than a square wall.
    pub apse: bool,
    /// Whether its cloister lies north of the church, rather than south.
    pub cloister_north: bool,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MonasteryState {
    Standing,
    Ruined,
    /// Pulled down (the stage the region leaves out).
    Gone,
}

/// What a monastery is built of.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Masonry {
    /// Grey stone under slate.
    Grey,
    /// Pale stone under clay tiles.
    Pale,
    /// Red brick under red tiles.
    Brick,
}

/// An abbey mount: island, rock, walls, woods, houses and the abbey's blocks
/// (Mont-Saint-Michel).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AbbeyMount {
    pub island_m: Vec<[f32; 2]>,
    /// `[x, z, top, plateau, power, foot]`.
    pub rock_m: [f32; 6],
    #[serde(default, deserialize_with = "whole")]
    pub seed: u32,
    #[serde(default)]
    pub blocks: Vec<AbbeyBlock>,
    #[serde(default)]
    pub woods_m: Vec<Vec<[f32; 2]>>,
    /// Houses `[x, z, length, width, eaves, ridge]`.
    #[serde(default)]
    pub houses_m: Vec<[f32; 6]>,
    #[serde(default)]
    pub walls_m: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    pub wall_top_m: f32,
    /// Towers `[x, z, radius]`.
    #[serde(default)]
    pub towers_m: Vec<[f32; 3]>,
}

/// One of an abbey's buildings.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AbbeyBlock {
    pub at_m: [f32; 2],
    pub size_m: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
    pub eaves_m: f32,
    pub top_m: f32,
    pub roof: AbbeyRoof,
    #[serde(default)]
    pub buttresses: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AbbeyRoof {
    Gable,
    Hip,
    Flat,
    Pyramid,
    Spire,
    Statue,
}
