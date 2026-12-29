//! Representative fossil assemblages for the Cenozoic stops (50 Ma to the last glacial). The
//! continent follows the crust; the table's boxes (`data/ecology/animals.json`) subdivide it
//! into broad ranges, not fossil localities.
use super::ranges;
use crate::deep_time::YearsBp;
use crate::region::biome::BiomeClass;
use crate::vegetation::continent::Continent;
use Species::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Species {
    Gastornis,
    Megacerops,
    Daeodon,
    Moropus,
    Deinotherium,
    GroundSloth,
    TerrorBird,
    EarlyMammoth,
    SteppeMammoth,
    StraightTusk,
    GiantDeer,
    Woolly,
    Rhino,
    CaveLion,
    Diprotodon,
    Kangaroo,
    Smilodon,
    Glyptodont,
    Aurochs,
    Bison,
    Mastodon,
    Columbian,
    CaveBear,
    Buffalo,
    MarsupialLion,
    Megalania,
    MammothBones,
    HornedBones,
    BirdBones,
    CatBones,
}
pub const ALL: &[Species] = &[
    Gastornis,
    Megacerops,
    Daeodon,
    Moropus,
    Deinotherium,
    GroundSloth,
    TerrorBird,
    EarlyMammoth,
    SteppeMammoth,
    StraightTusk,
    GiantDeer,
    Woolly,
    Rhino,
    CaveLion,
    Diprotodon,
    Kangaroo,
    Smilodon,
    Glyptodont,
    Aurochs,
    Bison,
    Mastodon,
    Columbian,
    CaveBear,
    Buffalo,
    MarsupialLion,
    Megalania,
    MammothBones,
    HornedBones,
    BirdBones,
    CatBones,
];

/// A fossil animal on land at `age`, or `None`; `seed` rolls the encounter, the pick, the
/// predators' extra roll and the bones that stand in for one in nine.
pub fn choose(
    age: YearsBp,
    continent: Continent,
    lat: f64,
    lon: f64,
    biome: BiomeClass,
    seed: u32,
) -> Option<Species> {
    use BiomeClass::*;
    if matches!(biome, IceCap | HotDesert | Alpine) || seed % 10 >= 4 {
        return None;
    }
    let spot = ranges::Spot {
        age,
        continent,
        lat,
        lon,
        biome,
        elevation: 0.,
    };
    let choices = &ranges::RANGES
        .cenozoic
        .iter()
        .find(|r| r.holds(spot))?
        .animals;
    let animal = choices[(seed as usize / 10) % choices.len()];
    if matches!(
        animal,
        CaveLion | Smilodon | MarsupialLion | Megalania | CaveBear
    ) && !super::modern::sparse_roll(seed)
    {
        return None;
    }
    if !(seed / 100).is_multiple_of(9) {
        return Some(animal);
    }
    Some(match animal {
        Woolly | SteppeMammoth | Columbian | EarlyMammoth | Mastodon => MammothBones,
        Gastornis | TerrorBird => BirdBones,
        Buffalo | Aurochs | Bison => HornedBones,
        Smilodon => CatBones,
        _ => animal,
    })
}

impl Species {
    /// The elephants and their kin: tusked, drawn as one family.
    pub fn family(self) -> bool {
        matches!(
            self,
            Woolly
                | SteppeMammoth
                | Columbian
                | EarlyMammoth
                | Mastodon
                | StraightTusk
                | Deinotherium
        )
    }
}
