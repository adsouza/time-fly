//! Shared architectural finishes. Reuse the kit texture arrays and shade the far
//! block with the same linear mean as the corresponding full-detail roof.
use super::kits::KitFamily;
use super::textures::Surface;
use timefly_core::settlement::architecture::Design;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Cedar,
    Vermilion,
    WhiteTile,
    Celadon,
    Gold,
    Marble,
    Sandstone,
    Earth,
    Granite,
    Timber,
    Lime,
    Brick,
    FactoryBrick,
    Brownstone,
    CivicBrick,
    Limestone,
    /// Limewash under the plain clay tiles of the houses around.
    Friary,
}

impl Finish {
    pub const ALL: [Self; 17] = [
        Self::Cedar,
        Self::Vermilion,
        Self::WhiteTile,
        Self::Celadon,
        Self::Gold,
        Self::Marble,
        Self::Sandstone,
        Self::Earth,
        Self::Granite,
        Self::Timber,
        Self::Lime,
        Self::Brick,
        Self::FactoryBrick,
        Self::Brownstone,
        Self::CivicBrick,
        Self::Limestone,
        Self::Friary,
    ];

    /// The finish `d` is drawn in, or `None` where it takes its kit's own materials (the town
    /// houses and their church).
    pub fn of(d: Design) -> Option<Self> {
        use Design::*;
        Some(match d {
            TerraceHouse | ParapetHouse | GableHouse | JettyHouse | MansardHouse | TileHouse
            | ParishChurch => return None,
            Hayrick | Barn | Granary | Stockyard | Minka | Longhouse | WoodlandHouse | Stave
            | Turf => Self::Timber,
            Hanok | CastleKeep | ChineseHouse | TimberFrame => Self::WhiteTile,
            Palace | Pavilion | Gatehouse => Self::Gold,
            Torii | Shrine | Pagoda | TempleHall => Self::Vermilion,
            PalaceGate | Meru | RoofWaterTower => Self::Cedar,
            Iwan | Ottoman | Mosque => Self::Celadon,
            Stupa | Mughal | GreekTemple | Pantheon | Stele => Self::Marble,
            Shikhara | Vimana | Gopuram | Khmer | Pylon | Pyramid | Obelisk => Self::Sandstone,
            Synagogue => Self::Limestone,
            Banco | SahelHouse | Pueblo | WindTower | RoofBadgir | EarthLodge | Mound => {
                Self::Earth
            }
            Brownstone | StripMall => Self::Brownstone,
            School => Self::FactoryBrick,
            Chapel | WardHospital => Self::Brick,
            FireStation => Self::CivicBrick,
            FuelStation | Hospital => Self::Marble,
            Mausoleum | Helipad | PoliceStation | WaterTower => Self::Granite,
            ParkHouse => Self::Granite,
            Factory => Self::FactoryBrick,
            Silo | Maya | Aztec | BallCourt | RoundChurch => Self::Lime,
            Friary => Self::Friary,
            Bagan | Basilica | Aqueduct | Byzantine | RockChurch => Self::Brick,
            StonePagoda | SplitGate | Borobudur | Kancha | Terrace | Theatre | Arena | Gothic
            | Romanesque | Castle | Enclosure | ConicalTower | Greyfriars => Self::Granite,
        })
    }

    pub fn family(self, base: &KitFamily) -> KitFamily {
        use Surface::*;
        let neutral = [1.; 3];
        let slate = [0.16, 0.46, 0.98];
        let (wall, wt, roof, rt) = match self {
            Self::Cedar => (Timber, neutral, RoofTile, slate),
            Self::Vermilion => (Timber, [2.15, 0.25, 0.19], RoofTile, slate),
            Self::WhiteTile => (Whitewash, [0.89, 0.87, 0.86], RoofTile, slate),
            Self::Celadon => (BakedBrick, [1.4, 1.38, 1.2], Stone, [0.10, 1.06, 1.65]),
            Self::Gold => (Timber, [1.7, 0.41, 0.29], RoofTile, [1.79, 2.54, 0.43]),
            Self::Marble => (Stone, [2.05, 2.12, 2.19], Whitewash, neutral),
            Self::Sandstone => (Stone, [1.54, 1.24, 0.91], Stone, [1.28, 1.04, 0.77]),
            Self::Earth => (MudPlaster, [1., 0.69, 0.51], MudPlaster, [0.86, 0.61, 0.49]),
            Self::Granite => (Stone, neutral, Stone, [0.63, 0.67, 0.76]),
            Self::Timber => (Timber, [0.67, 0.68, 0.7], Thatch, neutral),
            Self::Lime => (Whitewash, neutral, RoofTile, [1.17, 0.65, 0.54]),
            Self::Brownstone => (BakedBrick, [0.76, 0.73, 0.66], Stone, [0.34, 0.35, 0.38]),
            Self::FactoryBrick => (BakedBrick, [0.8, 0.73, 0.65], Stone, [0.55, 0.68, 0.8]),
            Self::Brick => (BakedBrick, neutral, RoofTile, neutral),
            Self::CivicBrick => (BakedBrick, [1.1, 0.85, 0.78], Stone, [0.32, 0.34, 0.38]),
            Self::Limestone => (Whitewash, [0.92, 0.90, 0.85], RoofTile, slate),
            Self::Friary => (Whitewash, neutral, RoofTile, neutral),
        };
        let mut family = base.clone();
        for material in &mut family.materials {
            material.wall = wall;
            material.wall_tint = wt;
            material.roof = roof;
            material.roof_tint = rt;
        }
        family
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::{Facade, KitMaterial};
    use crate::meshes::FORMS;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn every_finish_produces_finite_positive_tints(
            idx in 0usize..Finish::ALL.len(),
            wt in (0.01f32..5.0, 0.01f32..5.0, 0.01f32..5.0),
            rt in (0.01f32..5.0, 0.01f32..5.0, 0.01f32..5.0),
        ) {
            let base = KitFamily {
                id: "test".into(),
                name: "Test".into(),
                cultures: vec![],
                era_bce: (0.0, 0.0),
                materials: vec![KitMaterial {
                    id: timefly_core::settlement::MaterialId(0),
                    facade: Facade::Plain,
                    wall: Surface::Stone,
                    roof: Surface::RoofTile,
                    wall_tint: [wt.0, wt.1, wt.2],
                    roof_tint: [rt.0, rt.1, rt.2],
                }],
                forms: vec![],
                meshes: [[0; 3]; FORMS.len()],
                references: vec![],
            };
            let out = Finish::ALL[idx].family(&base);
            prop_assert_eq!(out.materials.len(), base.materials.len());
            for m in &out.materials {
                prop_assert!(m.wall_tint.iter().all(|c| c.is_finite() && *c > 0.0));
                prop_assert!(m.roof_tint.iter().all(|c| c.is_finite() && *c > 0.0));
            }
        }
    }

    #[test]
    fn synagogue_uses_limestone_walls_and_non_stone_roof() {
        let base = KitFamily {
            id: "metro".into(),
            name: "Metro".into(),
            cultures: vec![],
            era_bce: (0.0, 0.0),
            materials: vec![KitMaterial {
                id: timefly_core::settlement::MaterialId(0),
                facade: Facade::Windows,
                wall: Surface::Whitewash,
                roof: Surface::Stone,
                wall_tint: [1.0; 3],
                roof_tint: [1.0; 3],
            }],
            forms: vec![],
            meshes: [[0; 3]; FORMS.len()],
            references: vec![],
        };
        let finish = Finish::of(Design::Synagogue).expect("a finish");
        assert_eq!(finish, Finish::Limestone);
        let family = finish.family(&base);
        assert_eq!(family.materials[0].wall, Surface::Whitewash);
        assert_ne!(family.materials[0].roof, Surface::Stone);
        assert_eq!(family.materials[0].facade, Facade::Windows);
    }
}
