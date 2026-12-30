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
    Uintatherium,
    Coryphodon,
    Numidotherium,
    Carodnia,
    Notiolofos,
    GiantRhino,
    Embolotherium,
    Arsinoitherium,
    Palaeotherium,
    Astrapothere,
    Gomphotherium,
    Stegodon,
    Dromornis,
    Moa,
    ElephantBird,
    Elasmotherium,
    Yak,
    Muskox,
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
    Uintatherium,
    Coryphodon,
    Numidotherium,
    Carodnia,
    Notiolofos,
    GiantRhino,
    Embolotherium,
    Arsinoitherium,
    Palaeotherium,
    Astrapothere,
    Gomphotherium,
    Stegodon,
    Dromornis,
    Moa,
    ElephantBird,
    Elasmotherium,
    Yak,
    Muskox,
    MammothBones,
    HornedBones,
    BirdBones,
    CatBones,
];

/// The last stop (years) at which the giants are met in hot deserts too, if seldom.
const DESERT_GIANTS: f64 = 5e6;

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
    let barren = match biome {
        IceCap | Alpine => true,
        // A few of the giants cross the older stops' deserts; the later ones have their camels.
        HotDesert => age.0 < DESERT_GIANTS || !super::modern::sparse_roll(seed),
        _ => false,
    };
    if barren || seed % 10 >= 4 {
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
        Woolly | SteppeMammoth | Columbian | EarlyMammoth | Mastodon | Gomphotherium | Stegodon => {
            MammothBones
        }
        Gastornis | TerrorBird | Dromornis | Moa | ElephantBird => BirdBones,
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
                | Gomphotherium
                | Stegodon
        )
    }
}
