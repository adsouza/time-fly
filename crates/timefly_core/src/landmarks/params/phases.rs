//! The building phases of landmarks whose models change from stage to stage. A stage in
//! `landmarks.json` names its phase, and only the stage says when it began: the models compare
//! phases, which are in building order, and never years.
use serde::Deserialize;

/// Declares a landmark's phases, in building order.
macro_rules! phases {
    ($(#[$about:meta])* $name:ident { $($(#[$doc:meta])* $phase:ident),+ $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name { $($(#[$doc])* $phase),+ }
    };
}

phases!(
    /// The Oriental Pearl Tower.
    Pearl { Footings, Tower }
);
phases!(
    /// The Château de Chambord.
    Chambord {
        KeepBegun,
        Keep,
        Wings
    }
);
phases!(
    /// The Gateway Arch.
    Arch { Legs, Complete }
);
phases!(
    /// The Burj Al Arab.
    Burj {
        Island,
        Hotel,
        Terrace
    }
);
phases!(
    /// The Castel dell'Ovo in Naples.
    Ovo {
        Norman,
        Angevin,
        Aragonese,
        Bastioned,
        HarbourArm
    }
);
phases!(
    /// Prague Castle.
    PragueCastle {
        Stronghold,
        Rotunda,
        Romanesque,
        /// The earthen rampart gave way to stone walls and towers from 1135.
        StoneWalls,
        GothicBegun,
        GothicChoir,
        VladislavHall,
        Theresian,
        Completed,
    }
);
phases!(
    /// The Brandenburg Gate.
    BrandenburgGate {
        /// The customs gate before it.
        CustomsGate,
        UnderConstruction,
        Bare,
        Quadriga,
        QuadrigaInParis,
        QuadrigaReturned,
        WarDamaged,
        Rebuilt,
        BehindTheWall,
        CrossingReopened,
        WallDismantled,
    }
);
phases!(
    /// A Channel Tunnel terminal.
    ChannelWorks {
        Earthworks,
        Platforms,
        Open
    }
);
phases!(
    /// The United States Capitol.
    Capitol {
        NorthWing,
        FirstDome,
        HouseWing,
        IronDome
    }
);
phases!(
    /// The Washington Monument.
    WashingtonMonument { Stump, Finished }
);
phases!(
    /// Castle Nick, a milecastle of Hadrian's Wall.
    Milecastle {
        Garrisoned,
        LateRoman,
        Abandoned,
        Ruined,
        Excavated
    }
);

impl BrandenburgGate {
    /// Whether Schadow's Quadriga (or its copy) crowns the gate.
    pub fn has_quadriga(self) -> bool {
        matches!(self, Self::Quadriga | Self::QuadrigaReturned) || self >= Self::Rebuilt
    }
}

/// A modern or royal landmark drawn at its phase (`cultural_site`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "site", rename_all = "kebab-case", deny_unknown_fields)]
pub enum CulturalSite {
    Arch { phase: Arch },
    Burj { phase: Burj },
    Chambord { phase: Chambord },
    Needle {},
    Pearl { phase: Pearl },
    SpringBuddha {},
}

impl CulturalSite {
    pub fn site(&self) -> &'static str {
        match self {
            Self::Arch { .. } => "arch",
            Self::Burj { .. } => "burj",
            Self::Chambord { .. } => "chambord",
            Self::Needle {} => "needle",
            Self::Pearl { .. } => "pearl",
            Self::SpringBuddha {} => "spring-buddha",
        }
    }
}

/// A castle or a city gate drawn at its phase (`european_monument`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "site", rename_all = "kebab-case", deny_unknown_fields)]
pub enum EuropeanMonument {
    Berlin {
        phase: BrandenburgGate,
    },
    Naples {
        phase: Ovo,
    },
    /// Seated on the drawn ground, sampled every `ground_step_m`.
    Prague {
        phase: PragueCastle,
        #[serde(default)]
        ground_step_m: Option<f32>,
    },
}

impl EuropeanMonument {
    pub fn site(&self) -> &'static str {
        match self {
            Self::Berlin { .. } => "berlin",
            Self::Naples { .. } => "naples",
            Self::Prague { .. } => "prague",
        }
    }

    pub fn ground_step_m(&self) -> Option<f32> {
        match self {
            Self::Prague { ground_step_m, .. } => *ground_step_m,
            Self::Berlin { .. } | Self::Naples { .. } => None,
        }
    }
}

/// A Channel Tunnel terminal at a phase of its works, seated on the drawn ground sampled every
/// `ground_step_m` (`channel_terminal`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChannelTerminal {
    pub site: String,
    pub phase: ChannelWorks,
    #[serde(default)]
    pub ground_step_m: Option<f32>,
}

/// A feature of the National Mall, at its phase where it was built in several (`national_mall`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(tag = "feature", rename_all = "kebab-case", deny_unknown_fields)]
pub enum MallFeature {
    Capitol { phase: Capitol },
    Lawn {},
    Lincoln {},
    Obelisk { phase: WashingtonMonument },
    Pool {},
}

/// Castle Nick at its phase (`roman_milecastle`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RomanMilecastle {
    pub phase: Milecastle,
}

/// What stands above the surveyed outlines of a landscape at a stage (`surveyed_landscape`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Raised {
    /// Karnak's obelisk of Thutmose I.
    ThutmoseObelisk,
    /// Karnak's obelisk of Hatshepsut.
    HatshepsutObelisk,
    /// The columns of Karnak's Great Hypostyle Hall.
    HypostyleHall,
    /// The roof over the hall's central aisle.
    Clerestory,
    /// Borobudur's stupas, a quarter of them fallen in.
    BrokenStupas,
    /// The trees over Borobudur's terraces.
    Overgrowth,
}
