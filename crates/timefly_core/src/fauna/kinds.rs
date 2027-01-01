//! Plain animal enum/struct types referenced by [`super::ranges`] and its consumer modules,
//! kept below both so `ranges` does not import the modules that read `RANGES`.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Animal {
    Dragon,
    Panda,
    Elephant,
    Giraffe,
    Rhino,
    Zebra,
    Moose,
    Roo,
    Tapir,
    Peacock,
    Grizzly,
    Polar,
    Penguin,
    Gorilla,
    Orangutan,
    Walrus,
    Tiger,
    Lion,
    Leopard,
    Tortoise,
    LandIguana,
    MarineIguana,
    Turtle,
    Armadillo,
    Ostrich,
    Llama,
    Dodo,
    Python,
    Boa,
    GiantAnteater,
    SnowLeopard,
    Emu,
    IcelandicHorse,
    GilaMonster,
    SunBear,
    Perentie,
    Tegu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Duck {
    Mallard,
    BlackDuck,
    WoodDuck,
    Mandarin,
    SpotBilled,
    PacificBlack,
    YellowBilled,
    Whistling,
    Muscovy,
    Pintail,
    /// The ducks of the Oligocene to the Pliocene, whose colours nobody knows.
    Early,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Hippo {
    Common,
    /// The small ones of Madagascar, gone for a thousand years.
    Malagasy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Monkey {
    /// Geoffroy's spider monkey of Central America, with a tail for a fifth hand.
    Spider,
    /// The black spider monkeys of the Amazon and the Guianas.
    BlackSpider,
    /// The black and white colobus of Africa, in its long white mantle.
    Guereza,
    /// The red-shanked douc of Laos and Vietnam.
    Douc,
    HanumanLangur,
    /// An ape, strictly, and the best swinger of them all. It has no tail.
    LarGibbon,
}

/// A penguin breeding colony: its name and charted place (present-day degrees).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Colony {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// Free text for reviewers: which penguins breed there.
    #[serde(default)]
    pub note: Option<String>,
}
