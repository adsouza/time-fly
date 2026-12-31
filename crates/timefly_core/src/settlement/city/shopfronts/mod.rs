//! Procedural commercial retail storefronts: a curated, ungrouped pool of parody shops gated by
//! calendar era, region- and era-aware pharmacy emblems, and the paired adjacent *Sole Mates*
//! fishmonger + cobbler gag.
//!
//! All fascia signboards pack into one shared `2048 × 2560` texture atlas (`8 × 40` cells of
//! `256 × 64` pixels each), so every storefront sign in a chunk renders in a single draw call.

mod translations;

pub use translations::{
    ShopfrontSign, SignLanguage, SignPlace, nearest_city, nearest_city_km, shop_name, shop_region,
    shopfront_sign, sign_language, sign_place,
};

use crate::deep_time::YearCe;

pub const SHOP_ATLAS_COLS: u32 = 8;
pub const SHOP_ATLAS_ROWS: u32 = 42;
pub const SHOP_CELL_W: u32 = 256;
pub const SHOP_CELL_H: u32 = 64;
pub const SHOP_ATLAS_W: u32 = SHOP_ATLAS_COLS * SHOP_CELL_W;
pub const SHOP_ATLAS_H: u32 = SHOP_ATLAS_ROWS * SHOP_CELL_H;

/// Total number of commercial shop entries in [`SHOPS`].
pub const SHOP_COUNT: usize = 332;
/// Index of the first ancient/early-medieval shop entry in [`SHOPS`].
pub const ANCIENT_SHOP_START: usize = 252;
/// Number of ancient/early-medieval shop entries in [`SHOPS`].
pub const ANCIENT_SHOP_COUNT: usize = 32;
/// Exclusive upper bound of ancient/early-medieval shop entries in [`SHOPS`].
pub const ANCIENT_SHOP_END: usize = ANCIENT_SHOP_START + ANCIENT_SHOP_COUNT;

const _: () = assert!(SHOPS.len() == SHOP_COUNT);

/// First calendar year (CE) at which procedural urban commercial storefronts appear (3500 BCE).
pub const SHOPFRONTS_FROM_CE: YearCe = YearCe(-3500.0);
/// Boundary calendar year (CE) between the ancient/early-medieval shops and those with names of
/// their own; when they were glazed depends on where they are ([`glazed_from`]).
pub const MODERN_SHOPFRONTS_FROM_CE: YearCe = YearCe(1200.0);

/// Indices of the paired *Sole Mates* gag shops (always placed side by side).
pub const SOLE_MATES_FISH: u16 = 0;
pub const SOLE_MATES_COBBLER: u16 = 1;

/// Region- and era-specific pharmacy emblem shown on the storefront bracket sign.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PharmacyEmblem {
    /// Frangistan (most), Latin America, South & Southeast Asia, and elsewhere.
    GreenCross,
    /// Germanic Frangistan red Gothic "A" (Apotheke).
    RedApothekeA,
    /// North American Rx badge.
    RxBadge,
    /// East Asian pharmacy kanji signboard.
    EastAsiaKanji,
    /// Pre-1900 gilded mortar & pestle everywhere.
    MortarPestle,
}

/// Picks the pharmacy emblem for `(lat, lon)` in calendar `year`.
pub fn pharmacy_emblem(lat: f64, lon: f64, year: YearCe) -> PharmacyEmblem {
    if year < YearCe(1900.0) {
        PharmacyEmblem::MortarPestle
    } else if (46.0..=55.0).contains(&lat) && (5.8..=17.2).contains(&lon) {
        PharmacyEmblem::RedApothekeA
    } else if lat >= 24.0 && (-170.0..=-52.0).contains(&lon) {
        PharmacyEmblem::RxBadge
    } else if (20.0..=46.0).contains(&lat) && (100.0..=146.0).contains(&lon) {
        PharmacyEmblem::EastAsiaKanji
    } else {
        PharmacyEmblem::GreenCross
    }
}

/// Storefront architectural era controlling bay geometry and era-specific fixtures.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ShopEra {
    /// Pre-1200 CE: open-fronted stall with counter, timber lintel, woven canopy.
    Ancient,
    /// The same, with the names of 1200 CE and since: before shops had glass.
    Open,
    /// Glazed in small panes: from the first glass to that of one sheet.
    Paned,
    /// To 1969 CE: glazed storefront without late-20th-century fixtures (e.g. ATMs).
    Historic,
    /// 1970+ CE: modern glazed storefront (includes bank ATMs).
    Modern,
}

impl ShopEra {
    /// The era of the shops of `region` in calendar `year`.
    pub fn of(year: YearCe, region: ShopRegions) -> Self {
        let [glass, plate] = glazed_from(region);
        if year < MODERN_SHOPFRONTS_FROM_CE {
            Self::Ancient
        } else if year < YearCe(glass) {
            Self::Open
        } else if year < YearCe(plate) {
            Self::Paned
        } else if year < YearCe(1970.0) {
            Self::Historic
        } else {
            Self::Modern
        }
    }

    /// Whether its shops have no glass, but a counter on the street and a way in beside it.
    pub const fn is_open(self) -> bool {
        matches!(self, Self::Ancient | Self::Open)
    }
}

/// The years from which the shops of `region` had glass in small panes, and in large sheets.
///
/// In Britain glazed fronts came late in the 17th century and were common by the middle of the
/// 18th; plate glass was rare before the 1840s. Elsewhere they spread from there: Japan's first
/// display windows were a department store's of 1896.
pub fn glazed_from(region: ShopRegions) -> [f64; 2] {
    let first = ShopRegions::FRANGISTAN
        .or(ShopRegions::NORTH_AMERICA)
        .or(ShopRegions::OCEANIA);
    let next = ShopRegions::LATIN_AMERICA.or(ShopRegions::EURASIA);
    if region.0 & first.0 != 0 {
        [1700.0, 1840.0]
    } else if region.0 & next.0 != 0 {
        [1780.0, 1860.0]
    } else {
        [1896.0, 1896.0]
    }
}

/// Optional miniature icon or storefront visual gag tied to a specific shop entry.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SignBadge {
    None,
    Bear,
    Fly,
    Cat,
    GoldCrown,
    CrackedGlass,
    TelegraphWire,
}

/// 3D exterior bracket sign / pavement prop paired with a shopfront.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ShopProp {
    BarberPole,
    PharmacySign,
    NoodleBowl,
    Pretzel,
    CrownedBurger,
    FriesCarton,
    Drumstick,
    FastFoodSign,
    SteamingMug,
    BeerTankard,
    ProduceCrates,
    ButcherCleaver,
    FishSign,
    BootSign,
    Scissors,
    LaundromatDrums,
    BikeWheel,
    FlowerRack,
    Spectacles,
    CrossedWrench,
    GiantPencil,
    BankVault,
    SmilingMolar,
    ClinicPulse,
    HorseshoeAnvil,
    Barrels,
    DippedCandles,
    ApothecaryGlobes,
    TopHat,
    PrintingPress,
    TelegraphKey,
    BellowsCamera,
    IceBlock,
    TypewriterSign,
    GramophoneHorn,
    RabbitEarsTv,
    VinylDisc,
    FilmStrip,
    PaperPlane,
    SodaGlass,
    VhsCassette,
    FloppyDisk,
    PixelScreen,
    AwningOnly,
    Amphorae,
    PotteryVessels,
    SpiceSacks,
    BoltOfCloth,
    ScrollRack,
    BronzeCauldron,
    ThermopoliumJars,
    HearthLoaves,
    TeaKettle,
    GarmentRack,
    PerfumeBottle,
    PizzaSlice,
    SaladBowl,
    KebabSpit,
    TacoSign,
    SushiRoll,
    CurryPot,
    ChefCloche,
    SandwichSign,
    DimSumBasket,
    OpenBook,
    RockingHorse,
    SpinningTop,
    TinSoldier,
    TeddyBear,
    ToyBlocks,
}

/// Bitmask of world regions where a commercial storefront archetype may appear.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ShopRegions(pub u16);

impl ShopRegions {
    pub const NORTH_AMERICA: Self = Self(1 << 0);
    pub const LATIN_AMERICA: Self = Self(1 << 1);
    pub const FRANGISTAN: Self = Self(1 << 2);
    pub const MENA: Self = Self(1 << 3);
    pub const SUB_SAHARAN_AFRICA: Self = Self(1 << 4);
    pub const SOUTH_ASIA: Self = Self(1 << 5);
    pub const EAST_ASIA: Self = Self(1 << 6);
    pub const SOUTHEAST_ASIA: Self = Self(1 << 7);
    pub const OCEANIA: Self = Self(1 << 8);
    pub const EURASIA: Self = Self(1 << 9);
    pub const NONE: Self = Self(0);
    pub const GLOBAL: Self = Self(0x03FF);

    /// Every distinct region flag.
    pub const ALL_REGIONS: [Self; 10] = [
        Self::NORTH_AMERICA,
        Self::LATIN_AMERICA,
        Self::FRANGISTAN,
        Self::MENA,
        Self::SUB_SAHARAN_AFRICA,
        Self::SOUTH_ASIA,
        Self::EAST_ASIA,
        Self::SOUTHEAST_ASIA,
        Self::OCEANIA,
        Self::EURASIA,
    ];

    /// Combines two region bitmasks.
    pub const fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Removes `other` from `self`.
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether every bit in `other` is enabled in `self`.
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

/// One parody retail shop definition.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShopEntry {
    pub name: &'static str,
    pub prop: ShopProp,
    pub badge: SignBadge,
    pub from_ce: YearCe,
    pub until_ce: YearCe,
    pub awning: Option<[u8; 3]>,
    pub sign_bg: [u8; 3],
    pub sign_fg: [u8; 3],
    pub regions: ShopRegions,
    pub diaspora_from_ce: YearCe,
    pub diaspora_regions: ShopRegions,
}

impl ShopEntry {
    /// Expands this shop into additional `regions` starting in `from_ce` (after its home
    /// era/region rollout).
    pub const fn with_diaspora(mut self, from_ce: YearCe, regions: ShopRegions) -> Self {
        self.diaspora_from_ce = from_ce;
        self.diaspora_regions = regions;
        self
    }
}

const INF: f64 = f64::INFINITY;
/// The last year of the bookshops and toy shops: they belong to 1991 and before.
const LAST_BOOKS_AND_TOYS_CE: YearCe = YearCe(2005.0);

const fn shop_entry(
    name: &'static str,
    prop: ShopProp,
    badge: SignBadge,
    (from_ce, until_ce): (f64, f64),
    awning: Option<[u8; 3]>,
    sign_bg: [u8; 3],
    sign_fg: [u8; 3],
) -> ShopEntry {
    ShopEntry {
        name,
        prop,
        badge,
        from_ce: YearCe(from_ce),
        until_ce: YearCe(until_ce),
        awning,
        sign_bg,
        sign_fg,
        regions: ShopRegions::GLOBAL,
        diaspora_from_ce: YearCe(INF),
        diaspora_regions: ShopRegions::NONE,
    }
}

#[allow(clippy::too_many_arguments)]
const fn regional_shop_entry(
    name: &'static str,
    prop: ShopProp,
    badge: SignBadge,
    (from_ce, until_ce): (f64, f64),
    awning: Option<[u8; 3]>,
    sign_bg: [u8; 3],
    sign_fg: [u8; 3],
    regions: ShopRegions,
) -> ShopEntry {
    ShopEntry {
        name,
        prop,
        badge,
        from_ce: YearCe(from_ce),
        until_ce: YearCe(until_ce),
        awning,
        sign_bg,
        sign_fg,
        regions,
        diaspora_from_ce: YearCe(INF),
        diaspora_regions: ShopRegions::NONE,
    }
}

const C_CREAM: [u8; 3] = [244, 238, 222];
const C_WHITE: [u8; 3] = [246, 246, 244];
const C_GOLD: [u8; 3] = [238, 196, 78];
const C_NAVY: [u8; 3] = [28, 48, 86];
const C_FOREST: [u8; 3] = [28, 78, 52];
const C_CRIMSON: [u8; 3] = [148, 34, 34];
const C_MAROON: [u8; 3] = [94, 28, 36];
const C_SLATE: [u8; 3] = [42, 48, 58];
const C_TEAL: [u8; 3] = [26, 98, 108];
const C_COFFEE: [u8; 3] = [74, 48, 34];
const C_PLUM: [u8; 3] = [84, 38, 82];
const C_MUSTARD: [u8; 3] = [178, 128, 32];
const C_COBALT: [u8; 3] = [34, 72, 138];
const C_CHARCOAL: [u8; 3] = [32, 34, 38];
const C_RUST: [u8; 3] = [156, 68, 36];
const C_SKY: [u8; 3] = [48, 108, 152];
const C_PINK: [u8; 3] = [164, 58, 96];
const C_OLIVE: [u8; 3] = [72, 86, 44];

/// Curated ungrouped pool of parody commercial shops across eras.
pub const SHOPS: &[ShopEntry] = &[
    // Paired Sole Mates gag (indices SOLE_MATES_FISH = 0, SOLE_MATES_COBBLER = 1)
    shop_entry(
        "Sole Mates",
        ShopProp::FishSign,
        SignBadge::None,
        (1800.0, INF),
        Some([46, 108, 162]),
        C_NAVY,
        C_WHITE,
    ),
    shop_entry(
        "Sole Mates",
        ShopProp::BootSign,
        SignBadge::None,
        (1800.0, INF),
        Some([124, 78, 44]),
        C_COFFEE,
        C_GOLD,
    ),
    // Noodles (home era, then diaspora spread)
    regional_shop_entry(
        "Send Noods",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1850.0, INF),
        Some([168, 42, 36]),
        C_CRIMSON,
        C_CREAM,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    )
    .with_diaspora(YearCe(1970.0), ShopRegions::GLOBAL),
    regional_shop_entry(
        "Pho Real",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1900.0, INF),
        Some([158, 48, 38]),
        C_MAROON,
        C_GOLD,
        ShopRegions::SOUTHEAST_ASIA,
    )
    .with_diaspora(
        YearCe(1975.0),
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Ramen Holiday",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1910.0, INF),
        Some([176, 52, 38]),
        C_CHARCOAL,
        C_GOLD,
        ShopRegions::EAST_ASIA,
    )
    .with_diaspora(
        YearCe(1975.0),
        ShopRegions::SOUTHEAST_ASIA
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Udon Know Me",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1850.0, INF),
        Some([38, 66, 108]),
        C_NAVY,
        C_CREAM,
        ShopRegions::EAST_ASIA,
    )
    .with_diaspora(
        YearCe(1975.0),
        ShopRegions::SOUTHEAST_ASIA
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Wok This Way",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1850.0, INF),
        Some([162, 46, 36]),
        C_RUST,
        C_WHITE,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    )
    .with_diaspora(
        YearCe(1910.0),
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "The Slurp Locker",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1850.0, INF),
        Some([144, 38, 38]),
        C_SLATE,
        C_GOLD,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    )
    .with_diaspora(YearCe(1970.0), ShopRegions::GLOBAL),
    // Bakeries (1200+)
    shop_entry(
        "Buns of Anarchy",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([174, 112, 48]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Dough Re Mi",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([182, 126, 60]),
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Pain & Gain",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([166, 108, 52]),
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "Knead for Speed",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([184, 134, 62]),
        C_MUSTARD,
        C_CHARCOAL,
    ),
    shop_entry(
        "Yeast Mode",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([168, 118, 56]),
        C_COFFEE,
        C_GOLD,
    ),
    regional_shop_entry(
        "Naan of Your Business",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([168, 86, 42]),
        C_RUST,
        C_CREAM,
        ShopRegions::SOUTH_ASIA.or(ShopRegions::MENA),
    )
    .with_diaspora(
        YearCe(1960.0),
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    shop_entry(
        "Loaf Actually",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([176, 120, 62]),
        C_FOREST,
        C_CREAM,
    ),
    shop_entry(
        "Upper Crustacean",
        ShopProp::Pretzel,
        SignBadge::None,
        (1200.0, INF),
        Some([164, 72, 48]),
        C_NAVY,
        C_GOLD,
    ),
    // Fast food (1950+)
    shop_entry(
        "Burger Monarch",
        ShopProp::CrownedBurger,
        SignBadge::None,
        (1950.0, INF),
        Some([178, 42, 34]),
        C_CRIMSON,
        C_GOLD,
    ),
    regional_shop_entry(
        "Five Blokes",
        ShopProp::FastFoodSign,
        SignBadge::None,
        (1950.0, INF),
        Some([186, 36, 36]),
        C_CRIMSON,
        C_WHITE,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Cluckingham Palace",
        ShopProp::Drumstick,
        SignBadge::None,
        (1950.0, INF),
        Some([172, 52, 36]),
        C_MAROON,
        C_GOLD,
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    shop_entry(
        "Fry Hard",
        ShopProp::FriesCarton,
        SignBadge::None,
        (1950.0, INF),
        Some([192, 54, 34]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Lord of the Fries",
        ShopProp::FriesCarton,
        SignBadge::None,
        (1950.0, INF),
        Some([178, 126, 30]),
        C_CRIMSON,
        C_CREAM,
    ),
    // Coffee & tea (1700+, modern ones 1991+)
    shop_entry(
        "Brewed Awakening",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([76, 52, 36]),
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Starbuxom",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1991.0, INF),
        Some([28, 96, 62]),
        C_FOREST,
        C_WHITE,
    ),
    shop_entry(
        "Deja Brew",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([88, 56, 40]),
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Bean There",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([68, 48, 36]),
        C_OLIVE,
        C_CREAM,
    ),
    regional_shop_entry(
        "Chai Hard",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([152, 74, 38]),
        C_RUST,
        C_GOLD,
        ShopRegions::SOUTH_ASIA
            .or(ShopRegions::MENA)
            .or(ShopRegions::SUB_SAHARAN_AFRICA)
            .or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Oolong Time No See",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([44, 88, 68]),
        C_TEAL,
        C_CREAM,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Matcha Made in Heaven",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1991.0, INF),
        Some([76, 128, 68]),
        C_FOREST,
        C_WHITE,
        ShopRegions::EAST_ASIA
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    shop_entry(
        "Grounds for Divorce",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([58, 42, 36]),
        C_CHARCOAL,
        C_CREAM,
    ),
    shop_entry(
        "The Daily Grindstone",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1700.0, INF),
        Some([82, 56, 38]),
        C_COFFEE,
        C_GOLD,
    ),
    // Bars & pubs
    regional_shop_entry(
        "The Tipsy Turvy",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1200.0, INF),
        Some([72, 42, 34]),
        C_MAROON,
        C_GOLD,
        ShopRegions::GLOBAL.without(ShopRegions::MENA),
    ),
    regional_shop_entry(
        "Tequila Mockingbird",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1850.0, INF),
        Some([44, 86, 74]),
        C_FOREST,
        C_GOLD,
        ShopRegions::LATIN_AMERICA,
    )
    .with_diaspora(YearCe(1950.0), ShopRegions::NORTH_AMERICA),
    regional_shop_entry(
        "The Pint of No Return",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1200.0, INF),
        Some([62, 40, 32]),
        C_CHARCOAL,
        C_GOLD,
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Ale Mary",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1200.0, INF),
        Some([52, 68, 44]),
        C_OLIVE,
        C_CREAM,
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "The Swill & Spill",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1200.0, INF),
        Some([86, 48, 34]),
        C_COFFEE,
        C_CREAM,
        ShopRegions::GLOBAL.without(ShopRegions::MENA),
    ),
    regional_shop_entry(
        "Last Call Logistics",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1950.0, INF),
        Some([38, 48, 66]),
        C_SLATE,
        C_GOLD,
        ShopRegions::GLOBAL.without(ShopRegions::MENA),
    ),
    // General stores / bodegas / konbini / kirana / kiosko
    regional_shop_entry(
        "Family Martians",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1974.0, INF),
        Some([36, 134, 78]),
        C_COBALT,
        C_WHITE,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Lawson & Order",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1974.0, INF),
        Some([38, 108, 174]),
        C_SKY,
        C_WHITE,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Bodega Nights",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1950.0, INF),
        Some([176, 52, 42]),
        C_NAVY,
        C_GOLD,
        ShopRegions::NORTH_AMERICA.or(ShopRegions::LATIN_AMERICA),
    ),
    regional_shop_entry(
        "Cat-on-the-Counter Deli",
        ShopProp::ProduceCrates,
        SignBadge::Cat,
        (1900.0, INF),
        Some([164, 74, 42]),
        C_FOREST,
        C_CREAM,
        ShopRegions::NORTH_AMERICA,
    ),
    regional_shop_entry(
        "Kirana & Co. (Est. Tomorrow)",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1900.0, INF),
        Some([174, 96, 36]),
        C_RUST,
        C_CREAM,
        ShopRegions::SOUTH_ASIA,
    ),
    regional_shop_entry(
        "Kiosko Inferno",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1950.0, INF),
        Some([178, 46, 38]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::LATIN_AMERICA.or(ShopRegions::FRANGISTAN),
    ),
    shop_entry(
        "Cornered Market",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1850.0, INF),
        Some([46, 104, 64]),
        C_FOREST,
        C_WHITE,
    ),
    regional_shop_entry(
        "Oxxo-moron",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1974.0, INF),
        Some([188, 44, 34]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::LATIN_AMERICA,
    ),
    // Pharmacies (1850+)
    shop_entry(
        "Pills & Thrills",
        ShopProp::PharmacySign,
        SignBadge::None,
        (1850.0, INF),
        Some([36, 118, 76]),
        C_FOREST,
        C_WHITE,
    ),
    shop_entry(
        "Cure-ious George",
        ShopProp::PharmacySign,
        SignBadge::None,
        (1850.0, INF),
        Some([32, 108, 102]),
        C_TEAL,
        C_WHITE,
    ),
    shop_entry(
        "Apothe-scary",
        ShopProp::PharmacySign,
        SignBadge::None,
        (1850.0, INF),
        Some([36, 94, 68]),
        C_SLATE,
        C_CREAM,
    ),
    regional_shop_entry(
        "Rx Marks the Spot",
        ShopProp::PharmacySign,
        SignBadge::None,
        (1850.0, INF),
        Some([42, 118, 86]),
        C_NAVY,
        C_WHITE,
        ShopRegions::NORTH_AMERICA,
    ),
    shop_entry(
        "Alchem-Ease",
        ShopProp::PharmacySign,
        SignBadge::None,
        (1850.0, INF),
        Some([34, 110, 82]),
        C_FOREST,
        C_CREAM,
    ),
    regional_shop_entry(
        "Band-Aid & Abet",
        ShopProp::PharmacySign,
        SignBadge::None,
        (1925.0, INF),
        Some([164, 48, 48]),
        C_COBALT,
        C_WHITE,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    // Grocers (1800+)
    shop_entry(
        "Kale Yeah",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1991.0, INF),
        Some([58, 128, 56]),
        C_FOREST,
        C_CREAM,
    ),
    shop_entry(
        "Produce & Seduce",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1800.0, INF),
        Some([68, 118, 52]),
        C_OLIVE,
        C_GOLD,
    ),
    shop_entry(
        "The Grateful Veg",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1800.0, INF),
        Some([62, 114, 58]),
        C_FOREST,
        C_WHITE,
    ),
    shop_entry(
        "Aisle Be Back",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1800.0, INF),
        Some([76, 124, 54]),
        C_OLIVE,
        C_CREAM,
    ),
    // Butchers (1200+)
    shop_entry(
        "Nice to Meat You",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1200.0, INF),
        Some([176, 38, 38]),
        C_CRIMSON,
        C_WHITE,
    ),
    shop_entry(
        "Prime Suspects",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1200.0, INF),
        Some([152, 34, 34]),
        C_CHARCOAL,
        C_CREAM,
    ),
    regional_shop_entry(
        "Chop Suey-generis",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1890.0, INF),
        Some([164, 42, 42]),
        C_MAROON,
        C_GOLD,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::EAST_ASIA)
            .or(ShopRegions::OCEANIA),
    ),
    shop_entry(
        "The Minced Word",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1200.0, INF),
        Some([168, 44, 40]),
        C_CRIMSON,
        C_CREAM,
    ),
    shop_entry(
        "Cleaver & Sons",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1200.0, INF),
        Some([158, 36, 36]),
        C_MAROON,
        C_WHITE,
    ),
    shop_entry(
        "Sir Loin's",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1200.0, INF),
        Some([148, 38, 38]),
        C_SLATE,
        C_GOLD,
    ),
    // Fishmongers (1200+)
    shop_entry(
        "Codfather",
        ShopProp::FishSign,
        SignBadge::None,
        (1200.0, INF),
        Some([42, 92, 146]),
        C_CHARCOAL,
        C_WHITE,
    ),
    shop_entry(
        "Fin & Tonic",
        ShopProp::FishSign,
        SignBadge::None,
        (1200.0, INF),
        Some([36, 108, 138]),
        C_TEAL,
        C_CREAM,
    ),
    shop_entry(
        "Carp Diem",
        ShopProp::FishSign,
        SignBadge::None,
        (1200.0, INF),
        Some([46, 102, 152]),
        C_NAVY,
        C_GOLD,
    ),
    shop_entry(
        "Something's Fishy",
        ShopProp::FishSign,
        SignBadge::None,
        (1200.0, INF),
        Some([52, 114, 156]),
        C_SKY,
        C_WHITE,
    ),
    shop_entry(
        "Gill-ty Pleasure",
        ShopProp::FishSign,
        SignBadge::None,
        (1200.0, INF),
        Some([38, 96, 142]),
        C_COBALT,
        C_CREAM,
    ),
    shop_entry(
        "Net Gains",
        ShopProp::FishSign,
        SignBadge::None,
        (1200.0, INF),
        Some([34, 88, 128]),
        C_TEAL,
        C_WHITE,
    ),
    // Barbers & hairdressers (1700+)
    shop_entry(
        "Curl Up & Dye",
        ShopProp::BarberPole,
        SignBadge::None,
        (1700.0, INF),
        Some([42, 62, 118]),
        C_PLUM,
        C_WHITE,
    ),
    shop_entry(
        "Shear Madness",
        ShopProp::BarberPole,
        SignBadge::None,
        (1700.0, INF),
        Some([148, 36, 42]),
        C_NAVY,
        C_CREAM,
    ),
    shop_entry(
        "A Cut Above",
        ShopProp::BarberPole,
        SignBadge::None,
        (1700.0, INF),
        Some([38, 56, 98]),
        C_SLATE,
        C_GOLD,
    ),
    shop_entry(
        "Trim & Proper",
        ShopProp::BarberPole,
        SignBadge::None,
        (1700.0, INF),
        Some([36, 64, 108]),
        C_NAVY,
        C_WHITE,
    ),
    shop_entry(
        "Comb Over Here",
        ShopProp::BarberPole,
        SignBadge::None,
        (1700.0, INF),
        Some([138, 42, 42]),
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "Buzz Kill",
        ShopProp::BarberPole,
        SignBadge::Fly,
        (1700.0, INF),
        Some([32, 36, 44]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Hairy Situation",
        ShopProp::BarberPole,
        SignBadge::None,
        (1700.0, INF),
        Some([52, 72, 116]),
        C_COBALT,
        C_CREAM,
    ),
    shop_entry(
        "Fade to Black",
        ShopProp::BarberPole,
        SignBadge::None,
        (1950.0, INF),
        Some([34, 34, 38]),
        C_CHARCOAL,
        C_WHITE,
    ),
    // Laundromats (1950+)
    shop_entry(
        "Suds & Duds",
        ShopProp::LaundromatDrums,
        SignBadge::None,
        (1950.0, INF),
        Some([46, 126, 168]),
        C_SKY,
        C_WHITE,
    ),
    shop_entry(
        "Spin Doctors",
        ShopProp::LaundromatDrums,
        SignBadge::None,
        (1950.0, INF),
        Some([36, 114, 152]),
        C_COBALT,
        C_CREAM,
    ),
    shop_entry(
        "Loads of Fun",
        ShopProp::LaundromatDrums,
        SignBadge::None,
        (1950.0, INF),
        Some([52, 134, 174]),
        C_TEAL,
        C_WHITE,
    ),
    // Tailors (1200+)
    shop_entry(
        "Sew What",
        ShopProp::Scissors,
        SignBadge::None,
        (1200.0, INF),
        Some([94, 52, 86]),
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "A Stitch in Time",
        ShopProp::Scissors,
        SignBadge::None,
        (1200.0, INF),
        Some([52, 58, 86]),
        C_NAVY,
        C_GOLD,
    ),
    shop_entry(
        "Hem & Haw",
        ShopProp::Scissors,
        SignBadge::None,
        (1200.0, INF),
        Some([106, 62, 48]),
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Thread Bear",
        ShopProp::Scissors,
        SignBadge::Bear,
        (1200.0, INF),
        Some([108, 72, 44]),
        C_COFFEE,
        C_GOLD,
    ),
    shop_entry(
        "Seam Stress",
        ShopProp::Scissors,
        SignBadge::None,
        (1200.0, INF),
        Some([88, 42, 68]),
        C_MAROON,
        C_WHITE,
    ),
    // Cobblers (1200+)
    shop_entry(
        "Sole Survivors",
        ShopProp::BootSign,
        SignBadge::None,
        (1200.0, INF),
        Some([112, 72, 42]),
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Heel Thyself",
        ShopProp::BootSign,
        SignBadge::None,
        (1200.0, INF),
        Some([98, 62, 38]),
        C_MAROON,
        C_GOLD,
    ),
    shop_entry(
        "Lace Invaders",
        ShopProp::BootSign,
        SignBadge::None,
        (1200.0, INF),
        Some([118, 78, 46]),
        C_SLATE,
        C_CREAM,
    ),
    // Bike repair (1895+)
    shop_entry(
        "Spoke Too Soon",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1895.0, INF),
        Some([164, 72, 32]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Chain Reaction",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1895.0, INF),
        Some([46, 98, 128]),
        C_NAVY,
        C_WHITE,
    ),
    shop_entry(
        "Two Tired",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1895.0, INF),
        Some([52, 92, 56]),
        C_OLIVE,
        C_CREAM,
    ),
    shop_entry(
        "Wheelie Good Bikes",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1895.0, INF),
        Some([158, 54, 34]),
        C_RUST,
        C_WHITE,
    ),
    shop_entry(
        "Pedal Pushers",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1895.0, INF),
        Some([44, 88, 106]),
        C_TEAL,
        C_CREAM,
    ),
    shop_entry(
        "Derailleur Park",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1950.0, INF),
        Some([54, 106, 62]),
        C_FOREST,
        C_GOLD,
    ),
    shop_entry(
        "Handlebar Moustache",
        ShopProp::BikeWheel,
        SignBadge::None,
        (1895.0, INF),
        Some([94, 58, 36]),
        C_COFFEE,
        C_CREAM,
    ),
    // Garments (1850+)
    shop_entry(
        "Zara-thustra",
        ShopProp::GarmentRack,
        SignBadge::None,
        (1974.0, INF),
        None,
        C_CHARCOAL,
        C_WHITE,
    ),
    shop_entry(
        "Faux Pas Fashion",
        ShopProp::GarmentRack,
        SignBadge::None,
        (1850.0, INF),
        Some([132, 48, 84]),
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Threads of Regret",
        ShopProp::GarmentRack,
        SignBadge::None,
        (1850.0, INF),
        Some([62, 58, 72]),
        C_SLATE,
        C_CREAM,
    ),
    // Shoes (1850+)
    shop_entry(
        "Footloose & Fancy Flea",
        ShopProp::BootSign,
        SignBadge::None,
        (1850.0, INF),
        Some([112, 68, 42]),
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "Just Shoe It",
        ShopProp::BootSign,
        SignBadge::None,
        (1974.0, INF),
        Some([36, 38, 42]),
        C_CHARCOAL,
        C_WHITE,
    ),
    shop_entry(
        "Pumps & Circumstance",
        ShopProp::BootSign,
        SignBadge::None,
        (1850.0, INF),
        Some([124, 48, 68]),
        C_PLUM,
        C_GOLD,
    ),
    shop_entry(
        "Sneaker Peek",
        ShopProp::BootSign,
        SignBadge::None,
        (1974.0, INF),
        Some([46, 86, 138]),
        C_COBALT,
        C_WHITE,
    ),
    shop_entry(
        "Loafer's Paradise",
        ShopProp::BootSign,
        SignBadge::None,
        (1850.0, INF),
        Some([104, 72, 44]),
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Boot Camp",
        ShopProp::BootSign,
        SignBadge::None,
        (1850.0, INF),
        Some([74, 82, 48]),
        C_OLIVE,
        C_GOLD,
    ),
    // Cosmetics (1920+)
    shop_entry(
        "Blush Hour",
        ShopProp::PerfumeBottle,
        SignBadge::None,
        (1920.0, INF),
        Some([176, 74, 104]),
        C_PINK,
        C_WHITE,
    ),
    shop_entry(
        "Lash & Burn",
        ShopProp::PerfumeBottle,
        SignBadge::None,
        (1920.0, INF),
        Some([152, 48, 78]),
        C_CHARCOAL,
        C_WHITE,
    ),
    shop_entry(
        "Gloss Over It",
        ShopProp::PerfumeBottle,
        SignBadge::None,
        (1920.0, INF),
        Some([168, 68, 96]),
        C_PINK,
        C_CREAM,
    ),
    shop_entry(
        "The Pore House",
        ShopProp::PerfumeBottle,
        SignBadge::None,
        (1920.0, INF),
        Some([144, 96, 108]),
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Balm Squad",
        ShopProp::PerfumeBottle,
        SignBadge::None,
        (1920.0, INF),
        Some([162, 84, 108]),
        C_PINK,
        C_WHITE,
    ),
    // Eyewear (1850+)
    shop_entry(
        "Specs Appeal",
        ShopProp::Spectacles,
        SignBadge::None,
        (1850.0, INF),
        Some([46, 74, 118]),
        C_NAVY,
        C_WHITE,
    ),
    shop_entry(
        "20/20 Hindsight",
        ShopProp::Spectacles,
        SignBadge::None,
        (1850.0, INF),
        Some([42, 86, 104]),
        C_TEAL,
        C_CREAM,
    ),
    shop_entry(
        "Frame of Mind",
        ShopProp::Spectacles,
        SignBadge::None,
        (1850.0, INF),
        Some([54, 62, 78]),
        C_SLATE,
        C_WHITE,
    ),
    shop_entry(
        "Optical Delusion",
        ShopProp::Spectacles,
        SignBadge::None,
        (1850.0, INF),
        Some([74, 46, 98]),
        C_PLUM,
        C_GOLD,
    ),
    shop_entry(
        "Pupil's Choice",
        ShopProp::Spectacles,
        SignBadge::None,
        (1850.0, INF),
        Some([42, 82, 128]),
        C_COBALT,
        C_CREAM,
    ),
    shop_entry(
        "See-Saw Optics",
        ShopProp::Spectacles,
        SignBadge::None,
        (1850.0, INF),
        Some([36, 92, 116]),
        C_SKY,
        C_WHITE,
    ),
    // Hardware (1820+)
    shop_entry(
        "Screwed & Glued",
        ShopProp::CrossedWrench,
        SignBadge::None,
        (1820.0, INF),
        Some([158, 92, 34]),
        C_SLATE,
        C_GOLD,
    ),
    shop_entry(
        "Nailed It",
        ShopProp::CrossedWrench,
        SignBadge::None,
        (1820.0, INF),
        Some([168, 104, 34]),
        C_RUST,
        C_WHITE,
    ),
    shop_entry(
        "Hammer Time",
        ShopProp::CrossedWrench,
        SignBadge::None,
        (1820.0, INF),
        Some([162, 86, 32]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Ace of Spades",
        ShopProp::CrossedWrench,
        SignBadge::None,
        (1820.0, INF),
        Some([144, 38, 38]),
        C_CRIMSON,
        C_WHITE,
    ),
    shop_entry(
        "Wrench Wench",
        ShopProp::CrossedWrench,
        SignBadge::None,
        (1820.0, INF),
        Some([156, 76, 34]),
        C_RUST,
        C_CREAM,
    ),
    shop_entry(
        "Torque of the Town",
        ShopProp::CrossedWrench,
        SignBadge::None,
        (1820.0, INF),
        Some([52, 68, 92]),
        C_NAVY,
        C_GOLD,
    ),
    // Stationery (1800+)
    shop_entry(
        "Write Stuff",
        ShopProp::GiantPencil,
        SignBadge::None,
        (1800.0, INF),
        Some([178, 144, 42]),
        C_NAVY,
        C_CREAM,
    ),
    shop_entry(
        "Pulp Friction",
        ShopProp::GiantPencil,
        SignBadge::None,
        (1800.0, INF),
        Some([164, 128, 38]),
        C_MUSTARD,
        C_CHARCOAL,
    ),
    shop_entry(
        "Pen Pal-ace",
        ShopProp::GiantPencil,
        SignBadge::None,
        (1800.0, INF),
        Some([58, 78, 118]),
        C_COBALT,
        C_CREAM,
    ),
    shop_entry(
        "Note to Self",
        ShopProp::GiantPencil,
        SignBadge::None,
        (1800.0, INF),
        Some([168, 138, 48]),
        C_SLATE,
        C_CREAM,
    ),
    shop_entry(
        "Paper Trail",
        ShopProp::GiantPencil,
        SignBadge::None,
        (1800.0, INF),
        Some([112, 92, 62]),
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Ruler of All",
        ShopProp::GiantPencil,
        SignBadge::None,
        (1800.0, INF),
        Some([172, 134, 38]),
        C_CHARCOAL,
        C_GOLD,
    ),
    // Florists (1820+)
    shop_entry(
        "Back to the Fuchsia",
        ShopProp::FlowerRack,
        SignBadge::None,
        (1820.0, INF),
        Some([158, 52, 108]),
        C_FOREST,
        C_CREAM,
    ),
    shop_entry(
        "Florist Gump",
        ShopProp::FlowerRack,
        SignBadge::None,
        (1994.0, INF),
        Some([62, 118, 66]),
        C_FOREST,
        C_WHITE,
    ),
    shop_entry(
        "Petal to the Metal",
        ShopProp::FlowerRack,
        SignBadge::None,
        (1820.0, INF),
        Some([144, 62, 96]),
        C_OLIVE,
        C_GOLD,
    ),
    shop_entry(
        "Thorn in My Side",
        ShopProp::FlowerRack,
        SignBadge::None,
        (1820.0, INF),
        Some([54, 102, 58]),
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "Budding Romance",
        ShopProp::FlowerRack,
        SignBadge::None,
        (1820.0, INF),
        Some([166, 78, 108]),
        C_FOREST,
        C_CREAM,
    ),
    shop_entry(
        "In Bloom & Doom",
        ShopProp::FlowerRack,
        SignBadge::None,
        (1820.0, INF),
        Some([46, 86, 52]),
        C_CHARCOAL,
        C_GOLD,
    ),
    // Banks (1820+)
    shop_entry(
        "First National Bank of Nowhere",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_NAVY,
        C_GOLD,
    ),
    shop_entry(
        "Loan Sharks & Minnows",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_SLATE,
        C_WHITE,
    ),
    shop_entry(
        "Trust Fall Bank",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_FOREST,
        C_GOLD,
    ),
    shop_entry(
        "Vault This Knee",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_COBALT,
        C_CREAM,
    ),
    shop_entry(
        "Safe & Soundish",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_NAVY,
        C_WHITE,
    ),
    shop_entry(
        "Cash Cow Credit",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_FOREST,
        C_WHITE,
    ),
    shop_entry(
        "Compound Disinterest",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Zero Balance Bancorp",
        ShopProp::BankVault,
        SignBadge::None,
        (1820.0, INF),
        None,
        C_SLATE,
        C_GOLD,
    ),
    // Dentists (1850+)
    shop_entry(
        "Brace Yourself",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1850.0, INF),
        None,
        C_SKY,
        C_WHITE,
    ),
    shop_entry(
        "Tooth & Consequences",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1850.0, INF),
        None,
        C_TEAL,
        C_WHITE,
    ),
    shop_entry(
        "Crown Royal Dental",
        ShopProp::SmilingMolar,
        SignBadge::GoldCrown,
        (1850.0, INF),
        None,
        C_PLUM,
        C_GOLD,
    ),
    shop_entry(
        "Open Wide & Cry",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1850.0, INF),
        None,
        C_COBALT,
        C_WHITE,
    ),
    regional_shop_entry(
        "Drill Sergeant DDS",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1850.0, INF),
        None,
        C_NAVY,
        C_WHITE,
        ShopRegions::NORTH_AMERICA,
    ),
    shop_entry(
        "Plaque to the Future",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1985.0, INF),
        None,
        C_SKY,
        C_GOLD,
    ),
    shop_entry(
        "Flossophy",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1850.0, INF),
        None,
        C_TEAL,
        C_CREAM,
    ),
    shop_entry(
        "The Molar Express",
        ShopProp::SmilingMolar,
        SignBadge::None,
        (1850.0, INF),
        None,
        C_COBALT,
        C_GOLD,
    ),
    // Clinics (1880+)
    shop_entry(
        "Walk-In, Limp-Out",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_SKY,
        C_WHITE,
    ),
    shop_entry(
        "Doc Holiday",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_TEAL,
        C_WHITE,
    ),
    shop_entry(
        "Mildly Urgent Care",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_COBALT,
        C_WHITE,
    ),
    shop_entry(
        "Dr. Feel-Okay",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_FOREST,
        C_WHITE,
    ),
    shop_entry(
        "The Waiting Room",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_SLATE,
        C_CREAM,
    ),
    shop_entry(
        "Pulse Check",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_CRIMSON,
        C_WHITE,
    ),
    shop_entry(
        "Patience Clinic",
        ShopProp::ClinicPulse,
        SignBadge::None,
        (1880.0, INF),
        None,
        C_TEAL,
        C_CREAM,
    ),
    // Pre-industrial (1200..=1830)
    shop_entry(
        "Heavy Metal",
        ShopProp::HorseshoeAnvil,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Irony Works",
        ShopProp::HorseshoeAnvil,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_SLATE,
        C_CREAM,
    ),
    shop_entry(
        "Strike While Hot",
        ShopProp::HorseshoeAnvil,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_RUST,
        C_GOLD,
    ),
    shop_entry(
        "Anvil Chorus",
        ShopProp::HorseshoeAnvil,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_CHARCOAL,
        C_CREAM,
    ),
    shop_entry(
        "Barrel of Laughs",
        ShopProp::Barrels,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Reinventing the Wheel",
        ShopProp::Barrels,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_COFFEE,
        C_GOLD,
    ),
    shop_entry(
        "Spoke & Mirrors",
        ShopProp::Barrels,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_OLIVE,
        C_CREAM,
    ),
    shop_entry(
        "Wax On, Wax Off",
        ShopProp::DippedCandles,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_MUSTARD,
        C_CHARCOAL,
    ),
    shop_entry(
        "Wick-ed Good",
        ShopProp::DippedCandles,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_MAROON,
        C_GOLD,
    ),
    shop_entry(
        "Burn Both Ends",
        ShopProp::DippedCandles,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_COFFEE,
        C_GOLD,
    ),
    shop_entry(
        "Leeches & Cream",
        ShopProp::ApothecaryGlobes,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_FOREST,
        C_GOLD,
    ),
    shop_entry(
        "Humour Me",
        ShopProp::ApothecaryGlobes,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "The Bitter Pill",
        ShopProp::ApothecaryGlobes,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_SLATE,
        C_GOLD,
    ),
    shop_entry(
        "Snake Oil & Sons",
        ShopProp::ApothecaryGlobes,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_OLIVE,
        C_GOLD,
    ),
    shop_entry(
        "Wigging Out",
        ShopProp::TopHat,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Mad as a Hatter",
        ShopProp::TopHat,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_MAROON,
        C_GOLD,
    ),
    shop_entry(
        "Brim Reaper",
        ShopProp::TopHat,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_CHARCOAL,
        C_CREAM,
    ),
    shop_entry(
        "Typecast",
        ShopProp::PrintingPress,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_NAVY,
        C_CREAM,
    ),
    shop_entry(
        "Pressing Matters",
        ShopProp::PrintingPress,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_COFFEE,
        C_CREAM,
    ),
    shop_entry(
        "Bound to Happen",
        ShopProp::PrintingPress,
        SignBadge::None,
        (1200.0, 1830.0),
        None,
        C_MAROON,
        C_GOLD,
    ),
    // Telegraph, Gaslight & Early Electric (1850..=1935)
    shop_entry(
        "Dots & Dashes",
        ShopProp::TelegraphKey,
        SignBadge::TelegraphWire,
        (1850.0, 1935.0),
        None,
        C_NAVY,
        C_GOLD,
    ),
    shop_entry(
        "Morse Code of Conduct",
        ShopProp::TelegraphKey,
        SignBadge::TelegraphWire,
        (1850.0, 1935.0),
        None,
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Wire You Asking?",
        ShopProp::TelegraphKey,
        SignBadge::TelegraphWire,
        (1850.0, 1935.0),
        None,
        C_SLATE,
        C_CREAM,
    ),
    shop_entry(
        "Short & Sweet STOP",
        ShopProp::TelegraphKey,
        SignBadge::TelegraphWire,
        (1850.0, 1935.0),
        None,
        C_MUSTARD,
        C_CHARCOAL,
    ),
    shop_entry(
        "Keyed Up",
        ShopProp::TelegraphKey,
        SignBadge::TelegraphWire,
        (1850.0, 1935.0),
        None,
        C_NAVY,
        C_CREAM,
    ),
    shop_entry(
        "Flash in the Pan",
        ShopProp::BellowsCamera,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_COFFEE,
        C_GOLD,
    ),
    shop_entry(
        "Don't Move!",
        ShopProp::BellowsCamera,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "Resting Portrait Face",
        ShopProp::BellowsCamera,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_SLATE,
        C_GOLD,
    ),
    shop_entry(
        "Tintypecast",
        ShopProp::BellowsCamera,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_CHARCOAL,
        C_CREAM,
    ),
    shop_entry(
        "Exposure Therapy",
        ShopProp::BellowsCamera,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Bowlerama",
        ShopProp::TopHat,
        SignBadge::None,
        (1850.0, 1935.0),
        Some([72, 48, 38]),
        C_COFFEE,
        C_GOLD,
    ),
    shop_entry(
        "Felt Cute",
        ShopProp::TopHat,
        SignBadge::None,
        (1850.0, 1935.0),
        Some([88, 52, 62]),
        C_MAROON,
        C_CREAM,
    ),
    shop_entry(
        "Top of the Morning",
        ShopProp::TopHat,
        SignBadge::None,
        (1850.0, 1935.0),
        Some([46, 56, 72]),
        C_NAVY,
        C_GOLD,
    ),
    shop_entry(
        "Ice to Meet You",
        ShopProp::IceBlock,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_SKY,
        C_WHITE,
    ),
    shop_entry(
        "Cold Shoulder",
        ShopProp::IceBlock,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_TEAL,
        C_WHITE,
    ),
    shop_entry(
        "Lump Sum Coal",
        ShopProp::IceBlock,
        SignBadge::None,
        (1850.0, 1935.0),
        None,
        C_CHARCOAL,
        C_CREAM,
    ),
    // Typewriters (1895..=1955)
    shop_entry(
        "Just My Type",
        ShopProp::TypewriterSign,
        SignBadge::None,
        (1895.0, 1955.0),
        None,
        C_SLATE,
        C_CREAM,
    ),
    shop_entry(
        "Carriage Return",
        ShopProp::TypewriterSign,
        SignBadge::None,
        (1895.0, 1955.0),
        None,
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Keystroke of Genius",
        ShopProp::TypewriterSign,
        SignBadge::None,
        (1895.0, 1955.0),
        None,
        C_NAVY,
        C_CREAM,
    ),
    // Gramophones (1895..=1935)
    shop_entry(
        "His Master's Noise",
        ShopProp::GramophoneHorn,
        SignBadge::None,
        (1895.0, 1935.0),
        None,
        C_MAROON,
        C_GOLD,
    ),
    shop_entry(
        "Crank It Up",
        ShopProp::GramophoneHorn,
        SignBadge::None,
        (1895.0, 1935.0),
        None,
        C_COFFEE,
        C_GOLD,
    ),
    shop_entry(
        "Waxing Poetic",
        ShopProp::GramophoneHorn,
        SignBadge::None,
        (1895.0, 1935.0),
        None,
        C_PLUM,
        C_CREAM,
    ),
    // Mid-Century Analog (1945..=1980, records/photo/travel 1945..=1995)
    regional_shop_entry(
        "Radio Shed",
        ShopProp::RabbitEarsTv,
        SignBadge::None,
        (1945.0, 1995.0),
        Some([168, 42, 36]),
        C_CRIMSON,
        C_WHITE,
        ShopRegions::NORTH_AMERICA,
    ),
    regional_shop_entry(
        "Tube Socks & Vacuum Tubes",
        ShopProp::RabbitEarsTv,
        SignBadge::None,
        (1945.0, 1980.0),
        None,
        C_TEAL,
        C_GOLD,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA),
    ),
    shop_entry(
        "Rabbit Ears",
        ShopProp::RabbitEarsTv,
        SignBadge::None,
        (1945.0, 1980.0),
        None,
        C_SLATE,
        C_CREAM,
    ),
    shop_entry(
        "Static Cling",
        ShopProp::RabbitEarsTv,
        SignBadge::None,
        (1945.0, 1980.0),
        None,
        C_COBALT,
        C_GOLD,
    ),
    shop_entry(
        "Adjust Your Set",
        ShopProp::RabbitEarsTv,
        SignBadge::None,
        (1945.0, 1980.0),
        None,
        C_MUSTARD,
        C_CHARCOAL,
    ),
    shop_entry(
        "Vinyl Destination",
        ShopProp::VinylDisc,
        SignBadge::None,
        (1945.0, 1995.0),
        Some([36, 36, 42]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Groove Thing",
        ShopProp::VinylDisc,
        SignBadge::None,
        (1945.0, 1995.0),
        Some([144, 52, 86]),
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Broken Record",
        ShopProp::VinylDisc,
        SignBadge::None,
        (1945.0, 1995.0),
        None,
        C_MAROON,
        C_WHITE,
    ),
    shop_entry(
        "Spin City",
        ShopProp::VinylDisc,
        SignBadge::None,
        (1945.0, 1995.0),
        None,
        C_COBALT,
        C_GOLD,
    ),
    shop_entry(
        "Negative Nancy",
        ShopProp::FilmStrip,
        SignBadge::None,
        (1945.0, 1995.0),
        None,
        C_CHARCOAL,
        C_WHITE,
    ),
    shop_entry(
        "Darkroom Humour",
        ShopProp::FilmStrip,
        SignBadge::None,
        (1945.0, 1995.0),
        None,
        C_CRIMSON,
        C_CREAM,
    ),
    shop_entry(
        "Plane & Simple",
        ShopProp::PaperPlane,
        SignBadge::None,
        (1945.0, 1995.0),
        Some([42, 112, 168]),
        C_SKY,
        C_WHITE,
    ),
    shop_entry(
        "Ticket to Ride",
        ShopProp::PaperPlane,
        SignBadge::None,
        (1945.0, 1995.0),
        Some([36, 98, 152]),
        C_COBALT,
        C_GOLD,
    ),
    shop_entry(
        "Jet Lagged",
        ShopProp::PaperPlane,
        SignBadge::None,
        (1945.0, 1995.0),
        None,
        C_NAVY,
        C_WHITE,
    ),
    shop_entry(
        "No Return Policy",
        ShopProp::PaperPlane,
        SignBadge::None,
        (1945.0, 1995.0),
        None,
        C_SLATE,
        C_GOLD,
    ),
    regional_shop_entry(
        "Soda Pressing",
        ShopProp::SodaGlass,
        SignBadge::None,
        (1945.0, 1980.0),
        Some([46, 138, 148]),
        C_TEAL,
        C_WHITE,
        ShopRegions::NORTH_AMERICA,
    ),
    regional_shop_entry(
        "Shake, Rattle & Roll",
        ShopProp::SodaGlass,
        SignBadge::None,
        (1945.0, 1980.0),
        Some([176, 56, 86]),
        C_PINK,
        C_WHITE,
        ShopRegions::NORTH_AMERICA,
    ),
    // Early Digital (1985..=2002)
    shop_entry(
        "Be Kind, Rewind",
        ShopProp::VhsCassette,
        SignBadge::None,
        (1985.0, 2002.0),
        Some([32, 54, 128]),
        C_NAVY,
        C_GOLD,
    ),
    regional_shop_entry(
        "Blockbluster",
        ShopProp::VhsCassette,
        SignBadge::None,
        (1985.0, 2002.0),
        Some([28, 62, 148]),
        C_COBALT,
        C_GOLD,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::LATIN_AMERICA),
    ),
    shop_entry(
        "Late Fee Lounge",
        ShopProp::VhsCassette,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_PLUM,
        C_CREAM,
    ),
    shop_entry(
        "Tape Worm Video",
        ShopProp::VhsCassette,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Fax of Life",
        ShopProp::FloppyDisk,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_SLATE,
        C_WHITE,
    ),
    shop_entry(
        "Beep Boop Pagers",
        ShopProp::FloppyDisk,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_TEAL,
        C_GOLD,
    ),
    shop_entry(
        "Floppy Drive-Thru",
        ShopProp::FloppyDisk,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_COBALT,
        C_WHITE,
    ),
    shop_entry(
        "Dial-Up & Pray",
        ShopProp::FloppyDisk,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_NAVY,
        C_CREAM,
    ),
    shop_entry(
        "Dot-Matrix Reloaded",
        ShopProp::FloppyDisk,
        SignBadge::None,
        (1985.0, 2002.0),
        None,
        C_CHARCOAL,
        C_WHITE,
    ),
    // Consumer Electronics (1988+, Present-only 2008+)
    shop_entry(
        "Byte Me",
        ShopProp::PixelScreen,
        SignBadge::None,
        (1988.0, INF),
        Some([36, 48, 72]),
        C_CHARCOAL,
        C_GOLD,
    ),
    shop_entry(
        "Ohm Sweet Ohm",
        ShopProp::PixelScreen,
        SignBadge::None,
        (1988.0, INF),
        None,
        C_COBALT,
        C_WHITE,
    ),
    shop_entry(
        "Circuit Circus",
        ShopProp::PixelScreen,
        SignBadge::None,
        (1988.0, INF),
        None,
        C_NAVY,
        C_GOLD,
    ),
    shop_entry(
        "Ctrl+Alt+Repair",
        ShopProp::PixelScreen,
        SignBadge::None,
        (1988.0, INF),
        None,
        C_SLATE,
        C_WHITE,
    ),
    shop_entry(
        "MegaHertz So Good",
        ShopProp::PixelScreen,
        SignBadge::None,
        (1988.0, INF),
        None,
        C_TEAL,
        C_WHITE,
    ),
    shop_entry(
        "Dongle Emporium",
        ShopProp::PixelScreen,
        SignBadge::None,
        (2008.0, INF),
        None,
        C_COBALT,
        C_GOLD,
    ),
    shop_entry(
        "Cracked Screen Palace",
        ShopProp::PixelScreen,
        SignBadge::CrackedGlass,
        (2008.0, INF),
        None,
        C_CHARCOAL,
        C_WHITE,
    ),
    // Regional non-Anglophone storefront archetypes (indices 228..=251)
    regional_shop_entry(
        "Patisserie Royale",
        ShopProp::Pretzel,
        SignBadge::None,
        (1600.0, INF),
        Some([168, 122, 62]),
        C_NAVY,
        C_GOLD,
        ShopRegions::FRANGISTAN,
    ),
    regional_shop_entry(
        "Late Night Tabac",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1950.0, INF),
        Some([158, 40, 38]),
        C_CRIMSON,
        C_WHITE,
        ShopRegions::FRANGISTAN,
    ),
    regional_shop_entry(
        "Artisan Gelateria",
        ShopProp::SodaGlass,
        SignBadge::None,
        (1850.0, INF),
        Some([52, 134, 152]),
        C_SKY,
        C_CREAM,
        ShopRegions::FRANGISTAN.or(ShopRegions::LATIN_AMERICA),
    ),
    regional_shop_entry(
        "Old Wine Cellar",
        ShopProp::BeerTankard,
        SignBadge::None,
        (1400.0, INF),
        Some([102, 34, 42]),
        C_MAROON,
        C_GOLD,
        ShopRegions::FRANGISTAN,
    ),
    regional_shop_entry(
        "Spice & Attar Bazaar",
        ShopProp::ApothecaryGlobes,
        SignBadge::None,
        (1200.0, INF),
        Some([174, 108, 36]),
        C_MUSTARD,
        C_CHARCOAL,
        ShopRegions::MENA.or(ShopRegions::SOUTH_ASIA),
    ),
    regional_shop_entry(
        "Qahwa & Tea House",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1550.0, INF),
        Some([42, 98, 92]),
        C_TEAL,
        C_GOLD,
        ShopRegions::MENA.or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Corner Bakkal",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1800.0, INF),
        Some([158, 72, 38]),
        C_RUST,
        C_CREAM,
        ShopRegions::MENA,
    ),
    regional_shop_entry(
        "Tandoor Flatbreads",
        ShopProp::HearthLoaves,
        SignBadge::None,
        (1200.0, INF),
        Some([168, 94, 44]),
        C_COFFEE,
        C_GOLD,
        ShopRegions::MENA.or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Royal Mithai Sweets",
        ShopProp::HearthLoaves,
        SignBadge::None,
        (1600.0, INF),
        Some([172, 62, 94]),
        C_PINK,
        C_GOLD,
        ShopRegions::SOUTH_ASIA,
    ),
    regional_shop_entry(
        "Chai & Paan Corner",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1850.0, INF),
        Some([42, 108, 58]),
        C_FOREST,
        C_GOLD,
        ShopRegions::SOUTH_ASIA,
    ),
    regional_shop_entry(
        "Silk & Sari House",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (1500.0, INF),
        Some([144, 44, 72]),
        C_PLUM,
        C_GOLD,
        ShopRegions::SOUTH_ASIA,
    ),
    regional_shop_entry(
        "Steamed Bao & Dumplings",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (1200.0, INF),
        Some([168, 46, 38]),
        C_CRIMSON,
        C_CREAM,
        ShopRegions::EAST_ASIA,
    ),
    regional_shop_entry(
        "Herbal Medicine Hall",
        ShopProp::ApothecaryGlobes,
        SignBadge::None,
        (1200.0, INF),
        Some([62, 46, 38]),
        C_COFFEE,
        C_GOLD,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Tea & Porcelain Hall",
        ShopProp::TeaKettle,
        SignBadge::None,
        (1200.0, INF),
        Some([36, 78, 114]),
        C_NAVY,
        C_CREAM,
        ShopRegions::EAST_ASIA,
    ),
    regional_shop_entry(
        "Fresh Tofu & Soy",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1400.0, INF),
        Some([78, 104, 66]),
        C_OLIVE,
        C_CREAM,
        ShopRegions::EAST_ASIA,
    ),
    regional_shop_entry(
        "Kopitiam & Warung",
        ShopProp::SteamingMug,
        SignBadge::None,
        (1880.0, INF),
        Some([38, 108, 72]),
        C_FOREST,
        C_CREAM,
        ShopRegions::SOUTHEAST_ASIA,
    ),
    regional_shop_entry(
        "Satay & Street Grill",
        ShopProp::FastFoodSign,
        SignBadge::None,
        (1700.0, INF),
        Some([166, 66, 36]),
        C_RUST,
        C_GOLD,
        ShopRegions::SOUTHEAST_ASIA,
    ),
    regional_shop_entry(
        "Rice & Dry Goods",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1600.0, INF),
        Some([152, 116, 44]),
        C_MUSTARD,
        C_CHARCOAL,
        ShopRegions::SOUTHEAST_ASIA,
    ),
    regional_shop_entry(
        "Taqueria & Tortillas",
        ShopProp::TacoSign,
        SignBadge::None,
        (1800.0, INF),
        Some([174, 48, 36]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::LATIN_AMERICA,
    ),
    regional_shop_entry(
        "Churrasco & Empanadas",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (1850.0, INF),
        Some([138, 42, 38]),
        C_MAROON,
        C_CREAM,
        ShopRegions::LATIN_AMERICA,
    ),
    regional_shop_entry(
        "Ribbon & Haberdashery",
        ShopProp::Scissors,
        SignBadge::None,
        (1800.0, INF),
        Some([112, 54, 104]),
        C_PLUM,
        C_CREAM,
        ShopRegions::LATIN_AMERICA.or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Corner Duka",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (1880.0, INF),
        Some([46, 122, 68]),
        C_FOREST,
        C_GOLD,
        ShopRegions::SUB_SAHARAN_AFRICA,
    ),
    regional_shop_entry(
        "Wax Print & Kanga",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (1850.0, INF),
        Some([178, 86, 36]),
        C_COBALT,
        C_GOLD,
        ShopRegions::SUB_SAHARAN_AFRICA,
    ),
    regional_shop_entry(
        "Pirozhki & Pelmeni",
        ShopProp::HearthLoaves,
        SignBadge::None,
        (1600.0, INF),
        Some([142, 46, 42]),
        C_NAVY,
        C_CREAM,
        ShopRegions::EURASIA,
    ),
    // Ancient & early-medieval market stalls (indices 252..=283, until 1199 CE)
    regional_shop_entry(
        "Grain & Flour Mill",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([168, 124, 52]),
        [78, 54, 38],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Clay & Pottery Kiln",
        ShopProp::PotteryVessels,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([154, 72, 46]),
        [154, 72, 46],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Hearth Bakery",
        ShopProp::HearthLoaves,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([168, 124, 52]),
        [126, 42, 40],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Bronze & Copper Smith",
        ShopProp::BronzeCauldron,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([78, 54, 38]),
        [78, 54, 38],
        [238, 196, 78],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Woven Linen & Wool",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([38, 56, 92]),
        [38, 56, 92],
        [236, 228, 208],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Dyeworks & Cloth",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([126, 42, 40]),
        [126, 42, 40],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Sandal & Leather Stall",
        ShopProp::BootSign,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([78, 54, 38]),
        [78, 54, 38],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Spices & Incense",
        ShopProp::SpiceSacks,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([168, 124, 52]),
        [168, 124, 52],
        [38, 28, 20],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Dried Fruit & Dates",
        ShopProp::ProduceCrates,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([154, 72, 46]),
        [74, 86, 48],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Salt & Dried Fish",
        ShopProp::FishSign,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([36, 68, 112]),
        [36, 68, 112],
        [236, 228, 208],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Butcher & Roasting Stall",
        ShopProp::ButcherCleaver,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([126, 42, 40]),
        [126, 42, 40],
        [236, 228, 208],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Oil Lamp & Tallow Stall",
        ShopProp::DippedCandles,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([168, 124, 52]),
        [78, 54, 38],
        [238, 196, 78],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Herbs & Unguents",
        ShopProp::SpiceSacks,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([74, 86, 48]),
        [74, 86, 48],
        [242, 232, 206],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Gold & Bead Goldsmith",
        ShopProp::BronzeCauldron,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([36, 68, 112]),
        [36, 68, 112],
        [238, 196, 78],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Iron Forge & Tools",
        ShopProp::HorseshoeAnvil,
        SignBadge::None,
        (-1200.0, 1199.0),
        Some([78, 54, 38]),
        [42, 44, 48],
        [236, 228, 208],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Timber & Carpentry",
        ShopProp::Barrels,
        SignBadge::None,
        (-3500.0, 1199.0),
        Some([78, 54, 38]),
        [154, 72, 46],
        [236, 228, 208],
        ShopRegions::GLOBAL,
    ),
    regional_shop_entry(
        "Wine & Amphora Cellar",
        ShopProp::Amphorae,
        SignBadge::None,
        (-2500.0, 1199.0),
        Some([126, 42, 40]),
        [126, 42, 40],
        [238, 196, 78],
        ShopRegions::FRANGISTAN.or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Olive Oil & Amphorae",
        ShopProp::Amphorae,
        SignBadge::None,
        (-2500.0, 1199.0),
        Some([74, 86, 48]),
        [74, 86, 48],
        [236, 228, 208],
        ShopRegions::FRANGISTAN.or(ShopRegions::MENA),
    ),
    regional_shop_entry(
        "Hot Cookshop Counter",
        ShopProp::ThermopoliumJars,
        SignBadge::None,
        (-600.0, 1199.0),
        Some([154, 72, 46]),
        [154, 72, 46],
        [238, 196, 78],
        ShopRegions::FRANGISTAN.or(ShopRegions::MENA),
    ),
    regional_shop_entry(
        "Garum & Pickled Fish",
        ShopProp::Amphorae,
        SignBadge::None,
        (-500.0, 700.0),
        Some([36, 68, 112]),
        [36, 68, 112],
        [242, 232, 206],
        ShopRegions::FRANGISTAN.or(ShopRegions::MENA),
    ),
    regional_shop_entry(
        "Fuller & Cloth Press",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (-500.0, 1199.0),
        Some([236, 228, 208]),
        [38, 56, 92],
        [242, 232, 206],
        ShopRegions::FRANGISTAN.or(ShopRegions::MENA),
    ),
    regional_shop_entry(
        "Papyrus & Scroll Scribe",
        ShopProp::ScrollRack,
        SignBadge::None,
        (-1000.0, 1199.0),
        Some([168, 124, 52]),
        [242, 232, 206],
        [78, 54, 38],
        ShopRegions::FRANGISTAN
            .or(ShopRegions::MENA)
            .or(ShopRegions::SOUTH_ASIA)
            .or(ShopRegions::EAST_ASIA)
            .or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Perfumer & Attar Stall",
        ShopProp::SpiceSacks,
        SignBadge::None,
        (-2500.0, 1199.0),
        Some([36, 68, 112]),
        [38, 56, 92],
        [238, 196, 78],
        ShopRegions::MENA
            .or(ShopRegions::SOUTH_ASIA)
            .or(ShopRegions::SUB_SAHARAN_AFRICA)
            .or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Carpet & Loom Bazaar",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (-1000.0, 1199.0),
        Some([126, 42, 40]),
        [126, 42, 40],
        [238, 196, 78],
        ShopRegions::MENA
            .or(ShopRegions::EURASIA)
            .or(ShopRegions::SOUTH_ASIA),
    ),
    regional_shop_entry(
        "Copper & Brass Souk",
        ShopProp::BronzeCauldron,
        SignBadge::None,
        (-2000.0, 1199.0),
        Some([168, 124, 52]),
        [78, 54, 38],
        [238, 196, 78],
        ShopRegions::MENA
            .or(ShopRegions::SOUTH_ASIA)
            .or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Silk & Brocade House",
        ShopProp::BoltOfCloth,
        SignBadge::None,
        (-500.0, 1199.0),
        Some([126, 42, 40]),
        [38, 56, 92],
        [238, 196, 78],
        ShopRegions::EAST_ASIA
            .or(ShopRegions::SOUTH_ASIA)
            .or(ShopRegions::MENA)
            .or(ShopRegions::EURASIA)
            .or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Tea & Broth Stall",
        ShopProp::TeaKettle,
        SignBadge::None,
        (-200.0, 1199.0),
        Some([74, 86, 48]),
        [74, 86, 48],
        [242, 232, 206],
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Noodle & Dumpling Stall",
        ShopProp::NoodleBowl,
        SignBadge::None,
        (100.0, 1199.0),
        Some([154, 72, 46]),
        [126, 42, 40],
        [242, 232, 206],
        ShopRegions::EAST_ASIA
            .or(ShopRegions::SOUTHEAST_ASIA)
            .or(ShopRegions::EURASIA),
    ),
    regional_shop_entry(
        "Porcelain & Lacquerware",
        ShopProp::PotteryVessels,
        SignBadge::None,
        (-500.0, 1199.0),
        Some([36, 68, 112]),
        [36, 68, 112],
        [236, 228, 208],
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Medicinal Herbs Hall",
        ShopProp::PotteryVessels,
        SignBadge::None,
        (-500.0, 1199.0),
        Some([78, 54, 38]),
        [74, 86, 48],
        [238, 196, 78],
        ShopRegions::EAST_ASIA
            .or(ShopRegions::SOUTH_ASIA)
            .or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Rice Wine Tavern",
        ShopProp::Amphorae,
        SignBadge::None,
        (-1000.0, 1199.0),
        Some([154, 72, 46]),
        [78, 54, 38],
        [242, 232, 206],
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Betel & Sweetmeat Stall",
        ShopProp::SpiceSacks,
        SignBadge::None,
        (-500.0, 1199.0),
        Some([168, 124, 52]),
        [154, 72, 46],
        [238, 196, 78],
        ShopRegions::SOUTH_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    // Modern & historic global restaurant expansion (indices 284..=315)
    shop_entry(
        "Slice of Heaven",
        ShopProp::PizzaSlice,
        SignBadge::None,
        (1950.0, INF),
        Some([176, 44, 38]),
        C_CRIMSON,
        C_CREAM,
    ),
    regional_shop_entry(
        "Knead & Crust Pizzeria",
        ShopProp::PizzaSlice,
        SignBadge::None,
        (1890.0, INF),
        Some([38, 96, 56]),
        C_FOREST,
        C_CREAM,
        ShopRegions::FRANGISTAN.or(ShopRegions::LATIN_AMERICA),
    )
    .with_diaspora(
        YearCe(1920.0),
        ShopRegions::NORTH_AMERICA.or(ShopRegions::OCEANIA),
    ),
    shop_entry(
        "In Crust We Trust",
        ShopProp::PizzaSlice,
        SignBadge::None,
        (1950.0, INF),
        Some([168, 56, 36]),
        C_MAROON,
        C_GOLD,
    ),
    regional_shop_entry(
        "Brick Oven Margherita",
        ShopProp::PizzaSlice,
        SignBadge::None,
        (1920.0, INF),
        Some([148, 42, 34]),
        C_CHARCOAL,
        C_CREAM,
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::LATIN_AMERICA),
    )
    .with_diaspora(
        YearCe(1965.0),
        ShopRegions::OCEANIA.or(ShopRegions::EAST_ASIA),
    ),
    regional_shop_entry(
        "Toss & Turn Salad Bar",
        ShopProp::SaladBowl,
        SignBadge::None,
        (1975.0, INF),
        Some([52, 118, 64]),
        C_FOREST,
        C_WHITE,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::EAST_ASIA)
            .or(ShopRegions::LATIN_AMERICA),
    ),
    shop_entry(
        "Greens & Grains",
        ShopProp::SaladBowl,
        SignBadge::None,
        (1995.0, INF),
        Some([76, 102, 52]),
        C_OLIVE,
        C_CREAM,
    ),
    regional_shop_entry(
        "Romaine Empire",
        ShopProp::SaladBowl,
        SignBadge::None,
        (1975.0, INF),
        Some([46, 108, 66]),
        C_CREAM,
        C_FOREST,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Kebab & Grill House",
        ShopProp::KebabSpit,
        SignBadge::None,
        (1950.0, INF),
        Some([158, 52, 36]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::MENA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::EURASIA)
            .or(ShopRegions::SOUTH_ASIA)
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Doner & Shawarma Corner",
        ShopProp::KebabSpit,
        SignBadge::None,
        (1965.0, INF),
        Some([182, 82, 36]),
        C_CHARCOAL,
        C_GOLD,
        ShopRegions::MENA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::EURASIA)
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Falafel & Hummus Kitchen",
        ShopProp::KebabSpit,
        SignBadge::None,
        (1920.0, INF),
        Some([44, 112, 88]),
        C_TEAL,
        C_CREAM,
        ShopRegions::MENA,
    )
    .with_diaspora(
        YearCe(1970.0),
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Charcoal Shish & Mezze",
        ShopProp::KebabSpit,
        SignBadge::None,
        (1850.0, INF),
        Some([124, 38, 38]),
        C_MAROON,
        C_CREAM,
        ShopRegions::MENA.or(ShopRegions::EURASIA),
    )
    .with_diaspora(YearCe(1960.0), ShopRegions::FRANGISTAN),
    regional_shop_entry(
        "Tacos al Pastor",
        ShopProp::TacoSign,
        SignBadge::None,
        (1950.0, INF),
        Some([184, 72, 36]),
        C_RUST,
        C_CREAM,
        ShopRegions::LATIN_AMERICA.or(ShopRegions::NORTH_AMERICA),
    ),
    regional_shop_entry(
        "El Comal Taqueria",
        ShopProp::TacoSign,
        SignBadge::None,
        (1850.0, INF),
        Some([158, 42, 38]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::LATIN_AMERICA,
    )
    .with_diaspora(
        YearCe(1960.0),
        ShopRegions::NORTH_AMERICA.or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Burrito & Salsa Bar",
        ShopProp::TacoSign,
        SignBadge::None,
        (1965.0, INF),
        Some([176, 112, 34]),
        C_FOREST,
        C_GOLD,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::LATIN_AMERICA)
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Edo Sushi Counter",
        ShopProp::SushiRoll,
        SignBadge::None,
        (1850.0, INF),
        Some([34, 52, 86]),
        C_NAVY,
        C_CREAM,
        ShopRegions::EAST_ASIA,
    ),
    shop_entry(
        "Rolling Maki Sushi",
        ShopProp::SushiRoll,
        SignBadge::None,
        (1975.0, INF),
        Some([162, 52, 46]),
        C_CHARCOAL,
        C_WHITE,
    ),
    regional_shop_entry(
        "Sizzling Bulgogi BBQ",
        ShopProp::KebabSpit,
        SignBadge::None,
        (1960.0, INF),
        Some([142, 38, 36]),
        C_MAROON,
        C_GOLD,
        ShopRegions::EAST_ASIA
            .or(ShopRegions::SOUTHEAST_ASIA)
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Spice Route Curry House",
        ShopProp::CurryPot,
        SignBadge::None,
        (1950.0, INF),
        Some([168, 92, 32]),
        C_MAROON,
        C_GOLD,
        ShopRegions::SOUTH_ASIA
            .or(ShopRegions::SOUTHEAST_ASIA)
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::MENA)
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::SUB_SAHARAN_AFRICA),
    ),
    regional_shop_entry(
        "Royal Biryani & Kebabs",
        ShopProp::CurryPot,
        SignBadge::None,
        (1800.0, INF),
        Some([146, 54, 34]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::SOUTH_ASIA
            .or(ShopRegions::MENA)
            .or(ShopRegions::SOUTHEAST_ASIA),
    ),
    regional_shop_entry(
        "Golden Dosa & Thali",
        ShopProp::CurryPot,
        SignBadge::None,
        (1850.0, INF),
        Some([176, 122, 34]),
        C_COFFEE,
        C_GOLD,
        ShopRegions::SOUTH_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    )
    .with_diaspora(
        YearCe(1970.0),
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Corner Bistro & Brasserie",
        ShopProp::ChefCloche,
        SignBadge::None,
        (1850.0, INF),
        Some([112, 34, 42]),
        C_NAVY,
        C_GOLD,
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::LATIN_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "La Nonna Trattoria",
        ShopProp::ChefCloche,
        SignBadge::None,
        (1850.0, INF),
        Some([146, 46, 38]),
        C_CREAM,
        C_CRIMSON,
        ShopRegions::FRANGISTAN
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::LATIN_AMERICA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Bodega & Tapas Bar",
        ShopProp::ChefCloche,
        SignBadge::None,
        (1850.0, INF),
        Some([152, 62, 36]),
        C_COFFEE,
        C_CREAM,
        ShopRegions::FRANGISTAN.or(ShopRegions::LATIN_AMERICA),
    )
    .with_diaspora(YearCe(1975.0), ShopRegions::NORTH_AMERICA),
    regional_shop_entry(
        "All-Night Chrome Diner",
        ShopProp::ChefCloche,
        SignBadge::None,
        (1925.0, INF),
        Some([52, 128, 138]),
        C_TEAL,
        C_WHITE,
        ShopRegions::NORTH_AMERICA,
    ),
    regional_shop_entry(
        "Waffle & Crepe Stand",
        ShopProp::HearthLoaves,
        SignBadge::None,
        (1920.0, INF),
        Some([168, 118, 52]),
        C_COFFEE,
        C_CREAM,
        ShopRegions::FRANGISTAN,
    )
    .with_diaspora(
        YearCe(1970.0),
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::EAST_ASIA)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Sub & Hoagie Shop",
        ShopProp::SandwichSign,
        SignBadge::None,
        (1950.0, INF),
        Some([46, 108, 62]),
        C_FOREST,
        C_GOLD,
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Banh Mi & Baguette",
        ShopProp::SandwichSign,
        SignBadge::None,
        (1950.0, INF),
        Some([164, 62, 42]),
        C_RUST,
        C_CREAM,
        ShopRegions::SOUTHEAST_ASIA
            .or(ShopRegions::NORTH_AMERICA)
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::OCEANIA),
    ),
    regional_shop_entry(
        "Hot Bagels & Lox",
        ShopProp::HearthLoaves,
        SignBadge::None,
        (1900.0, INF),
        Some([44, 78, 128]),
        C_NAVY,
        C_WHITE,
        ShopRegions::NORTH_AMERICA.or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Harbour Fish & Chips",
        ShopProp::FishSign,
        SignBadge::None,
        (1870.0, INF),
        Some([42, 86, 134]),
        C_COBALT,
        C_CREAM,
        ShopRegions::FRANGISTAN.or(ShopRegions::OCEANIA),
    )
    .with_diaspora(YearCe(1920.0), ShopRegions::NORTH_AMERICA),
    regional_shop_entry(
        "Dim Sum Tea House",
        ShopProp::DimSumBasket,
        SignBadge::None,
        (1850.0, INF),
        Some([152, 38, 36]),
        C_CRIMSON,
        C_GOLD,
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    )
    .with_diaspora(
        YearCe(1950.0),
        ShopRegions::NORTH_AMERICA
            .or(ShopRegions::OCEANIA)
            .or(ShopRegions::FRANGISTAN),
    ),
    regional_shop_entry(
        "Arepa & Ceviche Grill",
        ShopProp::TacoSign,
        SignBadge::None,
        (1880.0, INF),
        Some([176, 126, 38]),
        C_TEAL,
        C_GOLD,
        ShopRegions::LATIN_AMERICA,
    )
    .with_diaspora(YearCe(1975.0), ShopRegions::NORTH_AMERICA),
    regional_shop_entry(
        "Jollof & Suya Kitchen",
        ShopProp::KebabSpit,
        SignBadge::None,
        (1950.0, INF),
        Some([158, 62, 34]),
        C_RUST,
        C_GOLD,
        ShopRegions::SUB_SAHARAN_AFRICA
            .or(ShopRegions::FRANGISTAN)
            .or(ShopRegions::NORTH_AMERICA),
    ),
    // Bookshops and toy shops (316..332), till about 2005.
    shop_entry(
        "Moby Thick Books",
        ShopProp::OpenBook,
        SignBadge::None,
        (1851.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([42, 66, 92]),
        [28, 44, 66],
        [238, 230, 208],
    ),
    shop_entry(
        "Paige Turner & Sons",
        ShopProp::OpenBook,
        SignBadge::None,
        (1700.0, LAST_BOOKS_AND_TOYS_CE.0),
        None,
        [38, 58, 44],
        [222, 190, 112],
    ),
    shop_entry(
        "Crime & Punctuation",
        ShopProp::OpenBook,
        SignBadge::None,
        (1866.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([112, 32, 34]),
        [30, 28, 30],
        [232, 214, 186],
    ),
    regional_shop_entry(
        "Quill & Quarto",
        ShopProp::OpenBook,
        SignBadge::None,
        (1480.0, LAST_BOOKS_AND_TOYS_CE.0),
        None,
        [86, 52, 34],
        [236, 220, 180],
        ShopRegions::FRANGISTAN.or(ShopRegions::EURASIA),
    ),
    shop_entry(
        "The Dog-Eared Page",
        ShopProp::OpenBook,
        SignBadge::None,
        (1850.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([176, 132, 70]),
        [92, 58, 38],
        [244, 232, 206],
    ),
    shop_entry(
        "The Novel Idea",
        ShopProp::OpenBook,
        SignBadge::None,
        (1740.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([58, 92, 84]),
        [36, 74, 70],
        [240, 230, 200],
    ),
    regional_shop_entry(
        "1001 Nights, No Returns",
        ShopProp::OpenBook,
        SignBadge::None,
        (1700.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([34, 62, 112]),
        [26, 42, 86],
        [232, 196, 104],
        ShopRegions::MENA,
    ),
    regional_shop_entry(
        "Journey to the Best Books",
        ShopProp::OpenBook,
        SignBadge::None,
        (1600.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([150, 38, 32]),
        [120, 28, 26],
        [240, 212, 132],
        ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
    ),
    shop_entry(
        "Hobby Horsing Around",
        ShopProp::RockingHorse,
        SignBadge::None,
        (1760.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([182, 54, 46]),
        [154, 40, 38],
        [250, 236, 204],
    ),
    shop_entry(
        "The Spinning Top Shop",
        ShopProp::SpinningTop,
        SignBadge::None,
        (1500.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([60, 120, 132]),
        [36, 92, 104],
        [250, 232, 176],
    ),
    shop_entry(
        "Tin Soldiers of Fortune",
        ShopProp::TinSoldier,
        SignBadge::None,
        (1775.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([40, 58, 110]),
        [32, 46, 92],
        [240, 214, 130],
    ),
    shop_entry(
        "Wind-Up Merchants",
        ShopProp::ToyBlocks,
        SignBadge::None,
        (1870.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([210, 160, 60]),
        [58, 92, 62],
        [252, 236, 190],
    ),
    shop_entry(
        "Bear Necessities",
        ShopProp::TeddyBear,
        SignBadge::Bear,
        (1903.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([150, 98, 56]),
        [108, 66, 38],
        [252, 234, 200],
    ),
    shop_entry(
        "Yo-Yo Ma & Pa's",
        ShopProp::ToyBlocks,
        SignBadge::None,
        (1929.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([214, 72, 54]),
        [238, 196, 66],
        [126, 30, 36],
    ),
    shop_entry(
        "Toys Were Us",
        ShopProp::ToyBlocks,
        SignBadge::None,
        (1957.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([230, 120, 40]),
        [250, 246, 236],
        [42, 92, 176],
    ),
    shop_entry(
        "Slinky Business",
        ShopProp::ToyBlocks,
        SignBadge::None,
        (1945.0, LAST_BOOKS_AND_TOYS_CE.0),
        Some([120, 72, 150]),
        [84, 46, 118],
        [252, 226, 120],
    ),
];

/// Returns the UV rectangle `(uv_min, uv_max)` in the shared sign atlas, inset by half a texel
/// to prevent bilinear bleed across neighbouring cells.
pub fn shop_uv(shop_id: u16) -> ([f32; 2], [f32; 2]) {
    let idx = (usize::from(shop_id) % SHOPS.len()) as u32;
    let col = idx % SHOP_ATLAS_COLS;
    let row = idx / SHOP_ATLAS_COLS;
    let aw = SHOP_ATLAS_W as f32;
    let ah = SHOP_ATLAS_H as f32;
    let u0 = (col * SHOP_CELL_W) as f32 + 0.5;
    let v0 = (row * SHOP_CELL_H) as f32 + 0.5;
    let u1 = ((col + 1) * SHOP_CELL_W) as f32 - 0.5;
    let v1 = ((row + 1) * SHOP_CELL_H) as f32 - 0.5;
    ([u0 / aw, v0 / ah], [u1 / aw, v1 / ah])
}

/// Returns the shop definition for `id`.
pub fn shop(id: u16) -> &'static ShopEntry {
    &SHOPS[usize::from(id) % SHOPS.len()]
}

/// Returns the active visual badge for shop `id` in `lang`.
/// English-only wordplay badges (`Bear` for *Thread Bear*, `Fly` for *Buzz Kill*) are suppressed
/// outside English; language-independent visual gags (`Cat`, `GoldCrown`, `CrackedGlass`,
/// `TelegraphWire`) apply in every language.
pub fn shop_badge(id: u16, lang: SignLanguage) -> SignBadge {
    match shop(id).badge {
        SignBadge::Bear | SignBadge::Fly if lang != SignLanguage::English => SignBadge::None,
        badge => badge,
    }
}

/// Whether shop `id` is a sit-down eatery, café, or pub eligible for outdoor sidewalk patio
/// seating when the sidewalk is wide enough in a kerbed era (`1850+`).
pub fn allows_patio(shop_id: u16) -> bool {
    let idx = usize::from(shop_id) % SHOPS.len();
    if (ANCIENT_SHOP_START..ANCIENT_SHOP_END).contains(&idx) {
        return false;
    }
    let entry = &SHOPS[idx];
    if matches!(entry.name, "All-Night Chrome Diner" | "Edo Sushi Counter") {
        return false;
    }
    matches!(
        entry.prop,
        ShopProp::ChefCloche
            | ShopProp::PizzaSlice
            | ShopProp::SaladBowl
            | ShopProp::KebabSpit
            | ShopProp::TacoSign
            | ShopProp::CurryPot
            | ShopProp::SushiRoll
            | ShopProp::DimSumBasket
            | ShopProp::SandwichSign
            | ShopProp::NoodleBowl
            | ShopProp::SteamingMug
            | ShopProp::BeerTankard
            | ShopProp::SodaGlass
    ) || matches!(
        entry.name,
        "Waffle & Crepe Stand"
            | "Hot Bagels & Lox"
            | "Harbour Fish & Chips"
            | "Patisserie Royale"
            | "Pirozhki & Pelmeni"
            | "Satay & Street Grill"
            | "Churrasco & Empanadas"
    )
}

/// Whether shop `id` is open for business in calendar `year`.
pub fn active_in(id: u16, year: YearCe) -> bool {
    let s = shop(id);
    year >= s.from_ce && year <= s.until_ce
}

/// Whether shop `id` is open for business in calendar `year` and allowed in `region`.
pub fn active_in_region(id: u16, year: YearCe, region: ShopRegions) -> bool {
    let s = shop(id);
    if year > s.until_ce {
        return false;
    }
    (year >= s.from_ce && s.regions.contains(region))
        || (year >= s.diaspora_from_ce && s.diaspora_regions.contains(region))
}

/// Returns the twin shop id for the paired *Sole Mates* gag.
pub fn sole_mates_partner(id: u16) -> Option<u16> {
    match id {
        SOLE_MATES_FISH => Some(SOLE_MATES_COBBLER),
        SOLE_MATES_COBBLER => Some(SOLE_MATES_FISH),
        _ => None,
    }
}

/// Picks an active shop for calendar `year` and `region` from the ungrouped pool using `hash`.
/// When `allow_paired` is set and the year is 1800+, gives the paired *Sole Mates* gag ~3% odds.
pub fn pick_shop(year: YearCe, region: ShopRegions, hash: u64, allow_paired: bool) -> Option<u16> {
    if year < SHOPFRONTS_FROM_CE {
        return None;
    }
    if allow_paired && active_in_region(SOLE_MATES_FISH, year, region) && (hash & 0xFF) < 8 {
        return Some(if (hash >> 8) & 1 == 0 {
            SOLE_MATES_FISH
        } else {
            SOLE_MATES_COBBLER
        });
    }
    let count = (2..SHOPS.len())
        .filter(|&i| active_in_region(i as u16, year, region))
        .count();
    if count == 0 {
        return None;
    }
    let mut target = (hash >> 16) as usize % count;
    for i in 2..SHOPS.len() {
        if active_in_region(i as u16, year, region) {
            if target == 0 {
                return Some(i as u16);
            }
            target -= 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shops_are_glazed_first_in_the_west() {
        let era = |year, region| ShopEra::of(YearCe(year), region);
        let (west, east) = (ShopRegions::FRANGISTAN, ShopRegions::EAST_ASIA);
        assert_eq!(era(200.0, west), ShopEra::Ancient);
        assert_eq!(era(1655.0, west), ShopEra::Open);
        assert_eq!(era(1776.0, west), ShopEra::Paned);
        assert_eq!(era(1857.0, west), ShopEra::Historic);
        assert_eq!(era(1857.0, east), ShopEra::Open);
        assert_eq!(era(1900.0, east), ShopEra::Historic);
        for region in ShopRegions::ALL_REGIONS {
            let [glass, plate] = glazed_from(region);
            assert!(glass <= plate && plate < 1900.0);
        }
    }

    #[test]
    fn catalogue_fits_atlas_and_matches_curated_edits() {
        assert!(SHOPS.len() <= (SHOP_ATLAS_COLS * SHOP_ATLAS_ROWS) as usize);
        assert!(
            SHOPS.iter().all(|s| s.prop != ShopProp::AwningOnly),
            "every shop should have a dedicated 3D prop"
        );
        let dropped = [
            "Broth & Order",
            "McFlurry",
            "McAdequate",
            "Taco Belle",
            "Sub-Par",
            "Bar None",
            "Sake to Me",
            "7-Twelven",
            "Better Living Thru Mint",
            "Lettuce Turnip",
            "Berry Good",
            "Sprout Loud",
            "24/8",
            "Hamlet's",
            "The Missing Sock",
            "Wash & Regret",
            "Cobbler's Goblin",
            "H&Hmm",
            "Uni-glow",
            "The Gap in the Fence",
            "Dressed to Mild",
            "Mascara-de",
            "Nut & Bolt",
            "Plumb Crazy",
            "Inked & Confused",
            "Pansy Scheme",
            "Sunbucks",
            "Chop Shop",
            "Vault of Tears",
            "Burger Monarchy",
            "Thread Bare",
            "A Cut Above Average",
        ];
        for s in SHOPS {
            for bad in dropped {
                assert!(
                    !s.name.contains(bad),
                    "dropped name {bad:?} found in {:?}",
                    s.name
                );
            }
        }
        let find = |name: &str| {
            SHOPS
                .iter()
                .find(|s| s.name == name)
                .unwrap_or_else(|| panic!("missing shop {name}"))
        };
        assert_eq!(find("Burger Monarch").prop, ShopProp::CrownedBurger);
        assert_eq!(find("Thread Bear").badge, SignBadge::Bear);
        assert_eq!(find("A Cut Above").prop, ShopProp::BarberPole);
        assert_eq!(find("Buzz Kill").badge, SignBadge::Fly);
        assert_eq!(find("Starbuxom").prop, ShopProp::SteamingMug);
        assert_eq!(find("Chop Suey-generis").prop, ShopProp::ButcherCleaver);
        assert_eq!(find("Vault This Knee").prop, ShopProp::BankVault);
        assert_eq!(find("Wrench Wench").prop, ShopProp::CrossedWrench);
        assert_eq!(find("Torque of the Town").prop, ShopProp::CrossedWrench);
        assert_eq!(SHOPS[SOLE_MATES_FISH as usize].name, "Sole Mates");
        assert_eq!(SHOPS[SOLE_MATES_FISH as usize].prop, ShopProp::FishSign);
        assert_eq!(SHOPS[SOLE_MATES_COBBLER as usize].name, "Sole Mates");
        assert_eq!(SHOPS[SOLE_MATES_COBBLER as usize].prop, ShopProp::BootSign);
        assert_eq!(
            sole_mates_partner(SOLE_MATES_FISH),
            Some(SOLE_MATES_COBBLER)
        );
        assert_eq!(
            sole_mates_partner(SOLE_MATES_COBBLER),
            Some(SOLE_MATES_FISH)
        );
        assert_eq!(sole_mates_partner(2), None);
    }

    #[test]
    fn shops_gate_cleanly_by_historical_era() {
        let active_names = |y: f64| -> Vec<&str> {
            (0..SHOPS.len() as u16)
                .filter(|&id| active_in(id, YearCe(y)))
                .map(|id| shop(id).name)
                .collect()
        };
        assert!(active_names(-4000.0).is_empty());
        assert_eq!(
            pick_shop(YearCe(-4000.0), ShopRegions::GLOBAL, 0, true),
            None
        );

        let y_bronze = active_names(-2500.0);
        assert!(y_bronze.contains(&"Clay & Pottery Kiln"));
        assert!(y_bronze.contains(&"Bronze & Copper Smith"));
        assert!(!y_bronze.contains(&"Iron Forge & Tools"));
        assert!(!y_bronze.contains(&"Heavy Metal"));

        let y1 = active_names(1.0);
        assert!(y1.contains(&"Hot Cookshop Counter"));
        assert!(y1.contains(&"Garum & Pickled Fish"));
        assert!(y1.contains(&"Iron Forge & Tools"));
        assert!(!y1.contains(&"Heavy Metal"));

        let y1026 = active_names(1026.0);
        assert!(y1026.contains(&"Hot Cookshop Counter"));
        assert!(y1026.contains(&"Noodle & Dumpling Stall"));
        assert!(!y1026.contains(&"Garum & Pickled Fish"));
        assert!(!y1026.contains(&"Heavy Metal"));

        let y1450 = active_names(1450.0);
        assert!(y1450.contains(&"Heavy Metal"));
        assert!(!y1450.contains(&"Hot Cookshop Counter"));
        assert!(!y1450.contains(&"Dots & Dashes"));
        assert!(!y1450.contains(&"Byte Me"));

        let y1857 = active_names(1857.0);
        assert!(y1857.contains(&"Dots & Dashes"));
        assert!(!y1857.contains(&"Heavy Metal"));
        assert!(!y1857.contains(&"Byte Me"));

        let y1950 = active_names(1950.0);
        assert!(y1950.contains(&"Radio Shed"));
        assert!(y1950.contains(&"Vinyl Destination"));
        assert!(!y1950.contains(&"Blockbluster"));
        assert!(!y1950.contains(&"Byte Me"));

        let y1991 = active_names(1991.0);
        assert!(y1991.contains(&"Blockbluster"));
        assert!(y1991.contains(&"Byte Me"));
        assert!(!y1991.contains(&"Dongle Emporium"));
        assert!(!y1991.contains(&"Cracked Screen Palace"));

        let y2026 = active_names(2026.0);
        assert!(y2026.contains(&"Dongle Emporium"));
        assert!(y2026.contains(&"Cracked Screen Palace"));
        assert!(!y2026.contains(&"Dots & Dashes"));
        assert!(!y2026.contains(&"Blockbluster"));
    }

    /// Every region has bookshops and toy shops in 1991 and as far back as it had such shops.
    #[test]
    fn books_and_toys_are_sold_in_1991_and_before() {
        let sold = |prop: fn(ShopProp) -> bool, year: f64, region: ShopRegions| {
            let open =
                |&id: &u16| prop(shop(id).prop) && active_in_region(id, YearCe(year), region);
            (0..SHOPS.len() as u16).filter(open).count()
        };
        let books = |p: ShopProp| p == ShopProp::OpenBook;
        let toys = |p: ShopProp| {
            use ShopProp as P;
            matches!(
                p,
                P::RockingHorse | P::SpinningTop | P::TinSoldier | P::TeddyBear | P::ToyBlocks
            )
        };
        for region in ShopRegions::ALL_REGIONS {
            for (year, few) in [(1776.0, 1), (1857.0, 3), (1929.0, 5), (1991.0, 5)] {
                assert!(sold(books, year, region) >= few.min(5), "{region:?} {year}");
                assert!(sold(toys, year, region) >= few, "{region:?} {year}");
            }
            assert_eq!(sold(books, 2026.0, region) + sold(toys, 2026.0, region), 0);
            assert_eq!(sold(books, 1450.0, region) + sold(toys, 1450.0, region), 0);
        }
        assert_eq!(sold(books, 1526.0, ShopRegions::FRANGISTAN), 1);
    }

    #[test]
    fn pharmacy_emblems_follow_region_and_era() {
        assert_eq!(
            pharmacy_emblem(48.85, 2.35, YearCe(1857.0)),
            PharmacyEmblem::MortarPestle
        );
        assert_eq!(
            pharmacy_emblem(52.52, 13.40, YearCe(2026.0)),
            PharmacyEmblem::RedApothekeA
        );
        assert_eq!(
            pharmacy_emblem(40.75, -73.99, YearCe(2026.0)),
            PharmacyEmblem::RxBadge
        );
        assert_eq!(
            pharmacy_emblem(35.68, 139.77, YearCe(2026.0)),
            PharmacyEmblem::EastAsiaKanji
        );
        assert_eq!(
            pharmacy_emblem(48.85, 2.35, YearCe(2026.0)),
            PharmacyEmblem::GreenCross
        );
        assert_eq!(
            pharmacy_emblem(-34.60, -58.38, YearCe(2026.0)),
            PharmacyEmblem::GreenCross
        );
        assert_eq!(
            pharmacy_emblem(19.07, 72.87, YearCe(2026.0)),
            PharmacyEmblem::GreenCross
        );
    }

    #[test]
    fn atlas_uvs_stay_strictly_inside_unit_square() {
        for id in 0..SHOPS.len() as u16 {
            let (uv0, uv1) = shop_uv(id);
            assert!(uv0[0] > 0.0 && uv0[1] > 0.0);
            assert!(uv1[0] < 1.0 && uv1[1] < 1.0);
            assert!(uv0[0] < uv1[0] && uv0[1] < uv1[1]);
        }
    }

    #[test]
    fn english_only_pun_badges_are_suppressed_outside_english() {
        let find_id = |name: &str| SHOPS.iter().position(|s| s.name == name).unwrap() as u16;
        let bear = find_id("Thread Bear");
        let fly = find_id("Buzz Kill");
        let crown = find_id("Crown Royal Dental");
        let cat = find_id("Cat-on-the-Counter Deli");
        let cracked = find_id("Cracked Screen Palace");
        let wire = SHOPS
            .iter()
            .position(|s| s.badge == SignBadge::TelegraphWire)
            .unwrap() as u16;

        assert_eq!(shop_badge(bear, SignLanguage::English), SignBadge::Bear);
        assert_eq!(shop_badge(fly, SignLanguage::English), SignBadge::Fly);
        for lang in [
            SignLanguage::French,
            SignLanguage::Japanese,
            SignLanguage::Arabic,
        ] {
            assert_eq!(shop_badge(bear, lang), SignBadge::None);
            assert_eq!(shop_badge(fly, lang), SignBadge::None);
            assert_eq!(shop_badge(crown, lang), SignBadge::GoldCrown);
            assert_eq!(shop_badge(cat, lang), SignBadge::Cat);
            assert_eq!(shop_badge(cracked, lang), SignBadge::CrackedGlass);
            assert_eq!(shop_badge(wire, lang), SignBadge::TelegraphWire);
        }
    }

    #[test]
    fn regional_restrictions_and_pools_hold_across_eras() {
        let find_id = |name: &str| SHOPS.iter().position(|s| s.name == name).unwrap() as u16;
        let check_exact = |name: &str, allowed: ShopRegions| {
            let id = find_id(name);
            for r in ShopRegions::ALL_REGIONS {
                assert_eq!(
                    shop(id).regions.contains(r),
                    allowed.contains(r),
                    "{name} in region {r:?}"
                );
            }
        };

        check_exact("Cat-on-the-Counter Deli", ShopRegions::NORTH_AMERICA);
        check_exact("Oxxo-moron", ShopRegions::LATIN_AMERICA);
        check_exact("Kirana & Co. (Est. Tomorrow)", ShopRegions::SOUTH_ASIA);
        check_exact("Royal Mithai Sweets", ShopRegions::SOUTH_ASIA);
        check_exact(
            "Family Martians",
            ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
        );
        check_exact(
            "Lawson & Order",
            ShopRegions::EAST_ASIA.or(ShopRegions::SOUTHEAST_ASIA),
        );
        check_exact("Corner Bakkal", ShopRegions::MENA);
        check_exact("Corner Duka", ShopRegions::SUB_SAHARAN_AFRICA);
        check_exact("Wax Print & Kanga", ShopRegions::SUB_SAHARAN_AFRICA);
        check_exact("Pirozhki & Pelmeni", ShopRegions::EURASIA);
        check_exact("Patisserie Royale", ShopRegions::FRANGISTAN);
        check_exact("Late Night Tabac", ShopRegions::FRANGISTAN);

        for (id, entry) in SHOPS.iter().enumerate() {
            if entry.prop == ShopProp::BeerTankard {
                assert!(
                    !active_in_region(id as u16, YearCe(2026.0), ShopRegions::MENA),
                    "beer tankard shop {:?} should be excluded from MENA",
                    entry.name
                );
            }
        }

        for r in ShopRegions::ALL_REGIONS {
            for year in [1200.0, 1450.0, 1857.0, 1950.0, 1991.0, 2026.0] {
                let count = (2..SHOPS.len())
                    .filter(|&i| active_in_region(i as u16, YearCe(year), r))
                    .count();
                assert!(
                    count >= 30,
                    "region {r:?} in {year} has only {count} active shops"
                );
            }
        }
        for r in [
            ShopRegions::FRANGISTAN,
            ShopRegions::MENA,
            ShopRegions::SOUTH_ASIA,
            ShopRegions::EAST_ASIA,
            ShopRegions::SOUTHEAST_ASIA,
            ShopRegions::SUB_SAHARAN_AFRICA,
            ShopRegions::EURASIA,
        ] {
            for year in [-2500.0, -500.0, 1.0, 700.0, 1026.0] {
                let count = (ANCIENT_SHOP_START..ANCIENT_SHOP_END)
                    .filter(|&i| active_in_region(i as u16, YearCe(year), r))
                    .count();
                assert!(
                    count >= 15,
                    "ancient region {r:?} in {year} has only {count} active shops"
                );
            }
        }
    }

    #[test]
    fn patio_eligibility_covers_sit_down_eateries_only() {
        let id_of = |name: &str| SHOPS.iter().position(|s| s.name == name).unwrap() as u16;
        for name in [
            "Corner Bistro & Brasserie",
            "La Nonna Trattoria",
            "Bodega & Tapas Bar",
            "Slice of Heaven",
            "Knead & Crust Pizzeria",
            "Toss & Turn Salad Bar",
            "Kebab & Grill House",
            "El Comal Taqueria",
            "Spice Route Curry House",
            "Rolling Maki Sushi",
            "Dim Sum Tea House",
            "Banh Mi & Baguette",
            "Waffle & Crepe Stand",
            "Hot Bagels & Lox",
            "Harbour Fish & Chips",
            "Patisserie Royale",
            "Pirozhki & Pelmeni",
            "Satay & Street Grill",
            "Churrasco & Empanadas",
            "Starbuxom",
            "The Pint of No Return",
            "Artisan Gelateria",
        ] {
            assert!(
                allows_patio(id_of(name)),
                "expected patio allowed for {name}"
            );
        }
        for name in [
            "All-Night Chrome Diner",
            "Edo Sushi Counter",
            "Burger Monarch",
            "Five Blokes",
            "Cluckingham Palace",
            "Fry Hard",
            "Vault This Knee",
            "A Cut Above",
            "Thread Bear",
            "Hot Cookshop Counter",
            "Tea & Broth Stall",
            "Noodle & Dumpling Stall",
        ] {
            assert!(
                !allows_patio(id_of(name)),
                "expected patio disallowed for {name}"
            );
        }
        for (id, entry) in SHOPS
            .iter()
            .enumerate()
            .take(ANCIENT_SHOP_END)
            .skip(ANCIENT_SHOP_START)
        {
            assert!(
                !allows_patio(id as u16),
                "ancient shop {id} ({:?}) must not allow patios",
                entry.name
            );
        }
    }

    #[test]
    fn diaspora_cuisines_respect_home_and_spread_eras() {
        let id_of = |name: &str| SHOPS.iter().position(|s| s.name == name).unwrap() as u16;
        for s in SHOPS {
            assert!(
                s.diaspora_from_ce >= s.from_ce,
                "{:?} diaspora_from_ce {} < from_ce {}",
                s.name,
                s.diaspora_from_ce,
                s.from_ce
            );
        }
        for name in [
            "Ramen Holiday",
            "Pho Real",
            "Udon Know Me",
            "Send Noods",
            "The Slurp Locker",
            "Wok This Way",
            "Naan of Your Business",
            "Chop Suey-generis",
            "Tequila Mockingbird",
            "El Comal Taqueria",
            "Golden Dosa & Thali",
            "Dim Sum Tea House",
            "Bodega & Tapas Bar",
        ] {
            assert!(
                !active_in_region(id_of(name), YearCe(1857.0), ShopRegions::NORTH_AMERICA),
                "{name} should not appear in 1857 North America"
            );
        }

        let ramen = id_of("Ramen Holiday");
        assert!(!active_in_region(
            ramen,
            YearCe(1857.0),
            ShopRegions::EAST_ASIA
        ));
        assert!(active_in_region(
            ramen,
            YearCe(1929.0),
            ShopRegions::EAST_ASIA
        ));
        assert!(!active_in_region(
            ramen,
            YearCe(1929.0),
            ShopRegions::NORTH_AMERICA
        ));
        assert!(active_in_region(
            ramen,
            YearCe(1991.0),
            ShopRegions::NORTH_AMERICA
        ));

        let pho = id_of("Pho Real");
        assert!(!active_in_region(
            pho,
            YearCe(1857.0),
            ShopRegions::SOUTHEAST_ASIA
        ));
        assert!(active_in_region(
            pho,
            YearCe(1929.0),
            ShopRegions::SOUTHEAST_ASIA
        ));
        assert!(!active_in_region(
            pho,
            YearCe(1950.0),
            ShopRegions::NORTH_AMERICA
        ));
        assert!(active_in_region(
            pho,
            YearCe(1991.0),
            ShopRegions::NORTH_AMERICA
        ));

        let naan = id_of("Naan of Your Business");
        assert!(active_in_region(
            naan,
            YearCe(1450.0),
            ShopRegions::SOUTH_ASIA
        ));
        assert!(!active_in_region(
            naan,
            YearCe(1450.0),
            ShopRegions::FRANGISTAN
        ));
        assert!(!active_in_region(
            naan,
            YearCe(1857.0),
            ShopRegions::FRANGISTAN
        ));
        assert!(!active_in_region(
            naan,
            YearCe(1450.0),
            ShopRegions::NORTH_AMERICA
        ));
        assert!(!active_in_region(
            naan,
            YearCe(1857.0),
            ShopRegions::NORTH_AMERICA
        ));
        assert!(active_in_region(
            naan,
            YearCe(1991.0),
            ShopRegions::FRANGISTAN
        ));
        assert!(active_in_region(
            naan,
            YearCe(1991.0),
            ShopRegions::NORTH_AMERICA
        ));
    }
}
