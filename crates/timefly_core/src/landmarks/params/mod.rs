//! Each landmark stage's model and its typed parameters (landmark plan B4): the table names a
//! model and gives its parameters, and the core parses them here, so a stage the shell cannot
//! draw is a table error at load, not a landmark silently left out. The shell's generator for
//! each model takes its struct. Lengths are metres in the landmark's model space (`+x` along
//! the entry's yaw, `+z` across it, `+y` up from the footprint's ground) unless named
//! otherwise.
pub mod armory;
pub mod basilica;
pub mod bridges;
pub mod castle;
pub mod colosseum;
pub mod gaudi;
pub mod khmer;
pub mod mesoamerica;
pub mod modern;
pub mod monuments;
pub mod mughal;
pub mod phases;
pub mod sites;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::table_read::{Fault, ReadError};

/// A model that takes no parameters: its generator draws one fixed landmark.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

/// A stage's model and its parameters.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "model", content = "params")]
#[expect(
    clippy::large_enum_variant,
    reason = "parsed once per stage at table load (a few thousand); boxing buys nothing"
)]
pub enum Params {
    #[serde(rename = "abbey_mount")]
    AbbeyMount(monuments::AbbeyMount),
    #[serde(rename = "arch_bridge")]
    ArchBridge(bridges::ArchBridge),
    #[serde(rename = "armory")]
    Armory(armory::Armory),
    #[serde(rename = "bascule_bridge")]
    BasculeBridge(bridges::BasculeBridge),
    #[serde(rename = "cantilever_bridge")]
    CantileverBridge(bridges::CantileverBridge),
    #[serde(rename = "carthage")]
    Carthage(sites::SitePhase),
    #[serde(rename = "castle_fort")]
    CastleFort(castle::CastleFort),
    #[serde(rename = "causeway")]
    Causeway(bridges::Causeway),
    #[serde(rename = "channel_terminal")]
    ChannelTerminal(phases::ChannelTerminal),
    #[serde(rename = "chrysler")]
    Chrysler(modern::Chrysler),
    #[serde(rename = "cliff_buddha")]
    CliffBuddha(sites::CliffBuddha),
    #[serde(rename = "cliff_niches")]
    CliffNiches(monuments::CliffNiches),
    #[serde(rename = "cn_tower")]
    CnTower(Empty),
    #[serde(rename = "colosseum")]
    Colosseum(colosseum::Amphitheatre),
    #[serde(rename = "cultural_site")]
    CulturalSite(phases::CulturalSite),
    #[serde(rename = "daibutsu")]
    Daibutsu(modern::Daibutsu),
    #[serde(rename = "dam")]
    Dam(bridges::Dam),
    #[serde(rename = "doric_temple")]
    DoricTemple(sites::Phase),
    #[serde(rename = "etoile")]
    Etoile(modern::Etoile),
    #[serde(rename = "european_monument")]
    EuropeanMonument(phases::EuropeanMonument),
    #[serde(rename = "footprint_blocks")]
    FootprintBlocks(sites::FootprintBlocks),
    #[serde(rename = "formal_garden")]
    FormalGarden(sites::FormalGarden),
    #[serde(rename = "forth_bridge")]
    ForthBridge(Empty),
    #[serde(rename = "fortified_halls")]
    FortifiedHalls(sites::FortifiedHall),
    #[serde(rename = "gravity_dam")]
    GravityDam(bridges::GravityDam),
    #[serde(rename = "guggenheim_abu_dhabi")]
    GuggenheimAbuDhabi(Empty),
    #[serde(rename = "guggenheim_ny")]
    GuggenheimNy(modern::GuggenheimNy),
    #[serde(rename = "historic_precinct")]
    HistoricPrecinct(sites::SiteYear),
    #[serde(rename = "historic_sanctuary")]
    HistoricSanctuary(sites::GroundedSitePhase),
    #[serde(rename = "kansai_terminal")]
    KansaiTerminal(Empty),
    #[serde(rename = "khmer_temple")]
    KhmerTemple(khmer::Temple),
    #[serde(rename = "high-roller")]
    HighRoller(Empty),
    #[serde(rename = "kofun")]
    Kofun(sites::Kofun),
    #[serde(rename = "lattice_tower")]
    LatticeTower(modern::LatticeTower),
    #[serde(rename = "liberty")]
    Liberty(monuments::Liberty),
    #[serde(rename = "lighthouse")]
    Lighthouse(modern::Lighthouse),
    #[serde(rename = "lock_flight")]
    LockFlight(bridges::LockFlight),
    #[serde(rename = "london-eye")]
    LondonEye(Empty),
    #[serde(rename = "lujiazui-tower")]
    LujiazuiTower(sites::SitePhase),
    #[serde(rename = "marina_bay_sands")]
    MarinaBaySands(Empty),
    #[serde(rename = "millau_viaduct")]
    MillauViaduct(Empty),
    #[serde(rename = "moai_row")]
    MoaiRow(monuments::MoaiRow),
    #[serde(rename = "monastery")]
    Monastery(monuments::Monastery),
    #[serde(rename = "monks_mound")]
    MonksMound(sites::Phase),
    #[serde(rename = "mughal")]
    Mughal(mughal::Complex),
    #[serde(rename = "narrow_island")]
    NarrowIsland(sites::NarrowIsland),
    #[serde(rename = "national_mall")]
    NationalMall(phases::MallFeature),
    #[serde(rename = "neuschwanstein")]
    Neuschwanstein(sites::Year),
    #[serde(rename = "nubian_cemetery")]
    NubianCemetery(sites::NubianCemetery),
    #[serde(rename = "oil_rig")]
    OilRig(modern::OilRig),
    #[serde(rename = "open_pit")]
    OpenPit(modern::OpenPit),
    #[serde(rename = "palace_halls")]
    PalaceHalls(sites::PalaceHalls),
    #[serde(rename = "park")]
    Park(modern::Park),
    #[serde(rename = "petronas")]
    Petronas(Empty),
    #[serde(rename = "pillar_enclosures")]
    PillarEnclosures(sites::Phase),
    #[serde(rename = "ponte_vecchio")]
    PonteVecchio(modern::PonteVecchio),
    #[serde(rename = "power_plant")]
    PowerPlant(modern::PowerPlant),
    #[serde(rename = "potala_palace")]
    PotalaPalace(sites::Phase),
    #[serde(rename = "poverty_point")]
    PovertyPoint(sites::PovertyPoint),
    #[serde(rename = "pudong_waterfront")]
    PudongWaterfront(sites::PudongBuilding),
    #[serde(rename = "pueblo_great_house")]
    PuebloGreatHouse(sites::Pueblo),
    #[serde(rename = "pyramid")]
    Pyramid(monuments::Pyramid),
    #[serde(rename = "reclaimed_shores")]
    ReclaimedShores(sites::ReclaimedShores),
    #[serde(rename = "reflector")]
    Reflector(modern::Reflector),
    #[serde(rename = "river_monument")]
    RiverMonument(sites::RiverMonument),
    #[serde(rename = "rock_citadel")]
    RockCitadel(sites::RockCitadel),
    #[serde(rename = "rock_temple")]
    RockTemple(monuments::RockTemple),
    #[serde(rename = "roman_milecastle")]
    RomanMilecastle(phases::RomanMilecastle),
    #[serde(rename = "sagrada_familia")]
    SagradaFamilia(gaudi::Church),
    #[serde(rename = "semuc_champey")]
    SemucChampey(Empty),
    #[serde(rename = "setback_tower")]
    SetbackTower(modern::SetbackTower),
    #[serde(rename = "shell_house")]
    ShellHouse(modern::ShellHouse),
    #[serde(rename = "ship_lift")]
    ShipLift(bridges::ShipLift),
    #[serde(rename = "sphinx")]
    Sphinx(monuments::Sphinx),
    #[serde(rename = "st_peters")]
    StPeters(basilica::Basilica),
    #[serde(rename = "stadium")]
    Stadium(modern::Stadium),
    #[serde(rename = "stepped_earthwork")]
    SteppedEarthwork(sites::SteppedEarthwork),
    #[serde(rename = "stone_circle")]
    StoneCircle(monuments::StoneCircle),
    #[serde(rename = "stone_monument")]
    StoneMonument(sites::StoneMonument),
    #[serde(rename = "sultanahmet_precinct")]
    SultanahmetPrecinct(sites::GroundedSitePhase),
    #[serde(rename = "summit_heads")]
    SummitHeads(monuments::SummitHeads),
    #[serde(rename = "summit_statue")]
    SummitStatue(sites::SummitStatue),
    #[serde(rename = "surveyed_landscape")]
    SurveyedLandscape(sites::Landscape),
    #[serde(rename = "surveyed_mound")]
    SurveyedMound(sites::SiteYear),
    #[serde(rename = "surveyed_parts")]
    SurveyedParts(sites::SiteYear),
    #[serde(rename = "suspension_bridge")]
    SuspensionBridge(bridges::SuspensionBridge),
    #[serde(rename = "taipei_101")]
    Taipei101(Empty),
    #[serde(rename = "talud_tablero")]
    TaludTablero(mesoamerica::Site),
    #[serde(rename = "temple_field")]
    TempleField(sites::TempleField),
    #[serde(rename = "terraced_water")]
    TerracedWater(sites::Site),
    #[serde(rename = "terraces")]
    Terraces(sites::IncaTerraces),
    #[serde(rename = "tokyo_skytree")]
    TokyoSkytree(Empty),
    #[serde(rename = "unity_statue")]
    UnityStatue(Empty),
    #[serde(rename = "westminster")]
    Westminster(sites::SiteYear),
    #[serde(rename = "world_site")]
    WorldSite(sites::WorldSite),
}

impl Params {
    /// The model's name, as the table writes it.
    pub fn model(&self) -> &'static str {
        use Params as P;
        match self {
            P::AbbeyMount(_)
            | P::Monastery(_)
            | P::ArchBridge(_)
            | P::BasculeBridge(_)
            | P::CantileverBridge(_)
            | P::Carthage(_)
            | P::CastleFort(_)
            | P::Causeway(_)
            | P::ChannelTerminal(_)
            | P::Chrysler(_)
            | P::CliffBuddha(_)
            | P::CliffNiches(_)
            | P::CnTower(_)
            | P::Colosseum(_)
            | P::CulturalSite(_)
            | P::Daibutsu(_)
            | P::Dam(_) => self.model_part_1(),
            P::DoricTemple(_)
            | P::Etoile(_)
            | P::EuropeanMonument(_)
            | P::FootprintBlocks(_)
            | P::FormalGarden(_)
            | P::ForthBridge(_)
            | P::FortifiedHalls(_)
            | P::GravityDam(_)
            | P::GuggenheimAbuDhabi(_)
            | P::GuggenheimNy(_)
            | P::HistoricPrecinct(_)
            | P::HistoricSanctuary(_)
            | P::KansaiTerminal(_)
            | P::KhmerTemple(_)
            | P::Kofun(_) => self.model_part_2(),
            P::LatticeTower(_)
            | P::Liberty(_)
            | P::Lighthouse(_)
            | P::LockFlight(_)
            | P::HighRoller(_)
            | P::LondonEye(_)
            | P::LujiazuiTower(_)
            | P::MarinaBaySands(_)
            | P::MillauViaduct(_)
            | P::MoaiRow(_)
            | P::MonksMound(_)
            | P::Mughal(_)
            | P::NarrowIsland(_)
            | P::NationalMall(_)
            | P::Neuschwanstein(_)
            | P::NubianCemetery(_) => self.model_part_3(),
            P::OilRig(_)
            | P::OpenPit(_)
            | P::PowerPlant(_)
            | P::PalaceHalls(_)
            | P::Park(_)
            | P::Petronas(_)
            | P::PillarEnclosures(_)
            | P::PonteVecchio(_)
            | P::PotalaPalace(_)
            | P::PovertyPoint(_)
            | P::PudongWaterfront(_)
            | P::PuebloGreatHouse(_)
            | P::Pyramid(_)
            | P::ReclaimedShores(_)
            | P::Reflector(_)
            | P::RiverMonument(_)
            | P::RockCitadel(_) => self.model_part_4(),
            P::RockTemple(_)
            | P::RomanMilecastle(_)
            | P::SagradaFamilia(_)
            | P::SemucChampey(_)
            | P::SetbackTower(_)
            | P::ShellHouse(_)
            | P::ShipLift(_)
            | P::Sphinx(_)
            | P::StPeters(_)
            | P::Armory(_)
            | P::Stadium(_)
            | P::SteppedEarthwork(_)
            | P::StoneCircle(_)
            | P::StoneMonument(_)
            | P::SultanahmetPrecinct(_)
            | P::SummitHeads(_) => self.model_part_5(),
            P::SummitStatue(_)
            | P::SurveyedLandscape(_)
            | P::SurveyedMound(_)
            | P::SurveyedParts(_)
            | P::SuspensionBridge(_)
            | P::Taipei101(_)
            | P::TaludTablero(_)
            | P::TempleField(_)
            | P::TerracedWater(_)
            | P::Terraces(_)
            | P::TokyoSkytree(_)
            | P::UnityStatue(_)
            | P::Westminster(_)
            | P::WorldSite(_) => self.model_part_6(),
        }
    }

    fn model_part_1(&self) -> &'static str {
        match self {
            Params::AbbeyMount(_) | Params::Monastery(_) => self.abbey_model(),
            Params::ArchBridge(_) => "arch_bridge",
            Params::BasculeBridge(_) => "bascule_bridge",
            Params::CantileverBridge(_) => "cantilever_bridge",
            Params::Carthage(_) => "carthage",
            Params::CastleFort(_) => "castle_fort",
            Params::Causeway(_) => "causeway",
            Params::ChannelTerminal(_) => "channel_terminal",
            Params::Chrysler(_) => "chrysler",
            Params::CliffBuddha(_) => "cliff_buddha",
            Params::CliffNiches(_) => "cliff_niches",
            Params::CnTower(_) => "cn_tower",
            Params::Colosseum(_) => "colosseum",
            Params::CulturalSite(_) => "cultural_site",
            Params::Daibutsu(_) => "daibutsu",
            Params::Dam(_) => "dam",
            _ => unreachable!("routed by Params::model"),
        }
    }

    fn model_part_2(&self) -> &'static str {
        match self {
            Params::DoricTemple(_) => "doric_temple",
            Params::Etoile(_) => "etoile",
            Params::EuropeanMonument(_) => "european_monument",
            Params::FootprintBlocks(_) => "footprint_blocks",
            Params::FormalGarden(_) => "formal_garden",
            Params::ForthBridge(_) => "forth_bridge",
            Params::FortifiedHalls(_) => "fortified_halls",
            Params::GravityDam(_) => "gravity_dam",
            Params::GuggenheimAbuDhabi(_) => "guggenheim_abu_dhabi",
            Params::GuggenheimNy(_) => "guggenheim_ny",
            Params::HistoricPrecinct(_) => "historic_precinct",
            Params::HistoricSanctuary(_) => "historic_sanctuary",
            Params::KansaiTerminal(_) => "kansai_terminal",
            Params::KhmerTemple(_) => "khmer_temple",
            Params::Kofun(_) => "kofun",
            _ => unreachable!("routed by Params::model"),
        }
    }

    fn model_part_3(&self) -> &'static str {
        match self {
            Params::LatticeTower(_) => "lattice_tower",
            Params::Liberty(_) => "liberty",
            Params::Lighthouse(_) => "lighthouse",
            Params::LockFlight(_) => "lock_flight",
            Params::HighRoller(_) | Params::LondonEye(_) => self.wheel_model(),
            Params::LujiazuiTower(_) => "lujiazui-tower",
            Params::MarinaBaySands(_) => "marina_bay_sands",
            Params::MillauViaduct(_) => "millau_viaduct",
            Params::MoaiRow(_) => "moai_row",
            Params::MonksMound(_) => "monks_mound",
            Params::Mughal(_) => "mughal",
            Params::NarrowIsland(_) => "narrow_island",
            Params::NationalMall(_) => "national_mall",
            Params::Neuschwanstein(_) => "neuschwanstein",
            Params::NubianCemetery(_) => "nubian_cemetery",
            _ => unreachable!("routed by Params::model"),
        }
    }

    fn model_part_4(&self) -> &'static str {
        match self {
            Params::OilRig(_) | Params::OpenPit(_) | Params::PowerPlant(_) => self.energy_model(),
            Params::PalaceHalls(_) => "palace_halls",
            Params::Park(_) => "park",
            Params::Petronas(_) => "petronas",
            Params::PillarEnclosures(_) => "pillar_enclosures",
            Params::PonteVecchio(_) => "ponte_vecchio",
            Params::PotalaPalace(_) => "potala_palace",
            Params::PovertyPoint(_) => "poverty_point",
            Params::PudongWaterfront(_) => "pudong_waterfront",
            Params::PuebloGreatHouse(_) => "pueblo_great_house",
            Params::Pyramid(_) => "pyramid",
            Params::ReclaimedShores(_) => "reclaimed_shores",
            Params::Reflector(_) => "reflector",
            Params::RiverMonument(_) => "river_monument",
            Params::RockCitadel(_) => "rock_citadel",
            _ => unreachable!("routed by Params::model"),
        }
    }

    fn model_part_5(&self) -> &'static str {
        match self {
            Params::RockTemple(_) => "rock_temple",
            Params::RomanMilecastle(_) => "roman_milecastle",
            Params::SagradaFamilia(_) => "sagrada_familia",
            Params::SemucChampey(_) => "semuc_champey",
            Params::SetbackTower(_) => "setback_tower",
            Params::ShellHouse(_) => "shell_house",
            Params::ShipLift(_) => "ship_lift",
            Params::Sphinx(_) => "sphinx",
            Params::StPeters(_) => "st_peters",
            Params::Armory(_) | Params::Stadium(_) => self.gathering_model(),
            Params::SteppedEarthwork(_) => "stepped_earthwork",
            Params::StoneCircle(_) => "stone_circle",
            Params::StoneMonument(_) => "stone_monument",
            Params::SultanahmetPrecinct(_) => "sultanahmet_precinct",
            Params::SummitHeads(_) => "summit_heads",
            _ => unreachable!("routed by Params::model"),
        }
    }

    fn model_part_6(&self) -> &'static str {
        match self {
            Params::SummitStatue(_) => "summit_statue",
            Params::SurveyedLandscape(_) => "surveyed_landscape",
            Params::SurveyedMound(_) => "surveyed_mound",
            Params::SurveyedParts(_) => "surveyed_parts",
            Params::SuspensionBridge(_) => "suspension_bridge",
            Params::Taipei101(_) => "taipei_101",
            Params::TaludTablero(_) => "talud_tablero",
            Params::TempleField(_) => "temple_field",
            Params::TerracedWater(_) => "terraced_water",
            Params::Terraces(_) => "terraces",
            Params::TokyoSkytree(_) => "tokyo_skytree",
            Params::UnityStatue(_) => "unity_statue",
            Params::Westminster(_) => "westminster",
            Params::WorldSite(_) => "world_site",
            _ => unreachable!("routed by Params::model"),
        }
    }

    /// [`Params::model`] of the two kinds of abbey.
    fn abbey_model(&self) -> &'static str {
        if matches!(self, Params::Monastery(_)) {
            "monastery"
        } else {
            "abbey_mount"
        }
    }

    /// [`Params::model`] of the generic armories and stadiums.
    fn gathering_model(&self) -> &'static str {
        if matches!(self, Params::Armory(_)) {
            "armory"
        } else {
            "stadium"
        }
    }

    /// [`Params::model`] of the two observation wheels.
    fn wheel_model(&self) -> &'static str {
        if matches!(self, Params::HighRoller(_)) {
            "high-roller"
        } else {
            "london-eye"
        }
    }

    /// [`Params::model`] of oil rigs, open-pit mines and power plants.
    fn energy_model(&self) -> &'static str {
        match self {
            Params::OilRig(_) => "oil_rig",
            Params::PowerPlant(_) => "power_plant",
            _ => "open_pit",
        }
    }

    /// Parses `params` as the parameters of `model`; the error names the model and what is
    /// wrong with them.
    pub fn parse(model: &str, params: Map<String, Value>) -> Result<Params, ReadError> {
        let mut tagged = Map::new();
        tagged.insert("model".into(), Value::String(model.into()));
        tagged.insert("params".into(), Value::Object(params));
        serde_json::from_value(Value::Object(tagged))
            .map_err(|e| Fault::Json(e).at(format_args!("model {model}")))
    }

    /// The lattice (m) on which the shell samples the drawn ground under the landmark, where
    /// the stage asks for one.
    pub fn ground_step_m(&self) -> Option<f32> {
        match self {
            Params::ChannelTerminal(p) => p.ground_step_m,
            Params::EuropeanMonument(p) => p.ground_step_m(),
            Params::HistoricSanctuary(p) | Params::SultanahmetPrecinct(p) => p.ground_step_m,
            Params::SurveyedLandscape(p) => p.ground_step_m,
            Params::RiverMonument(p) => p.ground_step_m,
            Params::StoneMonument(p) => p.ground_step_m,
            Params::SteppedEarthwork(p) => p.ground_step_m,
            Params::TempleField(p) => p.ground_step_m,
            Params::Lighthouse(_) => Some(modern::LIGHTHOUSE_GROUND_STEP_M),
            Params::OilRig(_) => Some(modern::OIL_RIG_GROUND_STEP_M),
            _ => None,
        }
    }

    /// The named phase a site is drawn at, where the model has one.
    pub fn phase(&self) -> Option<&str> {
        match self {
            Params::WorldSite(p) => p.phase.as_deref(),
            Params::Carthage(p) | Params::LujiazuiTower(p) => Some(&p.phase),
            Params::HistoricSanctuary(p) | Params::SultanahmetPrecinct(p) => Some(&p.phase),
            Params::RiverMonument(p) => Some(&p.phase),
            Params::StoneMonument(p) => Some(&p.phase),
            Params::SteppedEarthwork(p) => Some(&p.phase),
            Params::NubianCemetery(p) => Some(&p.phase),
            Params::FortifiedHalls(p) => p.phase.as_deref(),
            Params::DoricTemple(p)
            | Params::MonksMound(p)
            | Params::PillarEnclosures(p)
            | Params::PotalaPalace(p) => Some(&p.phase),
            _ => None,
        }
    }

    /// The surveyed site a model draws, where it draws one by name.
    pub fn site(&self) -> Option<&str> {
        match self {
            Params::WorldSite(p) => Some(&p.site),
            Params::Carthage(p) | Params::LujiazuiTower(p) => Some(&p.site),
            Params::ChannelTerminal(p) => Some(&p.site),
            Params::EuropeanMonument(p) => Some(p.site()),
            Params::CulturalSite(p) => Some(p.site()),
            Params::HistoricPrecinct(p)
            | Params::SurveyedMound(p)
            | Params::SurveyedParts(p)
            | Params::Westminster(p) => Some(&p.site),
            Params::HistoricSanctuary(p) | Params::SultanahmetPrecinct(p) => Some(&p.site),
            Params::SurveyedLandscape(p) => Some(&p.site),
            Params::RiverMonument(p) => Some(&p.site),
            Params::StoneMonument(p) => Some(&p.site),
            Params::SteppedEarthwork(p) => Some(&p.site),
            Params::TerracedWater(p) => Some(&p.site),
            Params::FootprintBlocks(p) => Some(&p.site),
            Params::FormalGarden(p) => Some(&p.site),
            Params::PalaceHalls(p) => Some(&p.site),
            Params::Terraces(p) => Some(&p.site),
            Params::Kofun(p) => Some(&p.site),
            Params::TempleField(p) => Some(&p.site),
            Params::RockCitadel(p) => Some(&p.site),
            Params::PuebloGreatHouse(p) => Some(&p.site),
            Params::CliffBuddha(p) => Some(&p.site),
            Params::SummitStatue(p) => Some(&p.site),
            Params::ReclaimedShores(p) => Some(&p.site),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
