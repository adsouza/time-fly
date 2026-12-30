//! Shared architectural finishes. Reuse the kit texture arrays and shade the far
//! block with the same linear mean as the corresponding full-detail roof.
use super::kits::{Facade, KitFamily, KitMaterial};
use super::textures::{Surface, mean_linear};
use bevy_math::Vec3;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::frontier_town::FAMILY as FRONTIER;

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
    /// Walls and domes of one pale carved stone (Mamluk Cairo's).
    CarvedStone,
    /// Limewash under the plain clay tiles of the houses around.
    Friary,
    /// North China's walls and flat roofs of plastered loess, yellow-buff.
    Loess,
}

impl Finish {
    pub const ALL: [Self; 19] = [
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
        Self::CarvedStone,
        Self::Friary,
        Self::Loess,
    ];

    /// The finish `d` is drawn in, or `None` where it takes its kit's own materials (the town
    /// houses and their church). Turquoise tile is Iran's, Iraq's and Central Asia's: a mosque
    /// among the houses of another `kit` is of its own country's stone (Cairo's carved
    /// limestone, India's marble, the Ottomans' grey ashlar under lead).
    pub fn of(d: Design, kit: &str) -> Option<Self> {
        use Design::*;
        Some(match d {
            // A great church among today's buildings (`building_uses`).
            ParishChurch if kit == "metro" => Self::Granite,
            TerraceHouse | ParapetHouse | GableHouse | JettyHouse | MansardHouse | TileHouse
            | ParishChurch | MayaHouse | MayaRange | ShopHouse | FalseFront | FrontierHotel
            | Saloon | Livery | HitchingRail | BayHouse | BayPair | SlabFlats | BoardSchool
            | SchoolFront | SchoolWing => {
                return None;
            }
            // The white-painted church of a timber town.
            Chapel if kit == FRONTIER => return None,
            Hayrick | Barn | Granary | Stockyard | Minka | Longhouse | WoodlandHouse | Stave
            | Turf => Self::Timber,
            Hanok | CastleKeep | ChineseHouse | TimberFrame => Self::WhiteTile,
            Palace | Pavilion | Gatehouse => Self::Gold,
            Torii | Shrine | Pagoda | TempleHall => Self::Vermilion,
            PalaceGate | Meru | RoofWaterTower | WoodenSchool => Self::Cedar,
            Iwan => Self::Celadon,
            Mosque => Self::of_mosque(kit),
            Ottoman => Self::Granite,
            Stupa | Mughal | GreekTemple | Pantheon | Stele => Self::Marble,
            Shikhara | Vimana | Gopuram | Khmer | Pylon | Pyramid | Obelisk => Self::Sandstone,
            Synagogue => Self::Limestone,
            Banco | SahelHouse | Pueblo | WindTower | RoofBadgir | EarthLodge | Mound => {
                Self::Earth
            }
            Brownstone | MarbleRowhouse | StripMall => Self::Brownstone,
            School => Self::FactoryBrick,
            Chapel | WardHospital => Self::Brick,
            FireStation => Self::CivicBrick,
            FuelStation | Hospital => Self::Marble,
            Mausoleum | Helipad | PoliceStation | WaterTower | ParkHouse | ChurchWall
            | ChurchHall | ChurchTower | ChurchSpire | ChurchDome => Self::Granite,
            Factory => Self::FactoryBrick,
            Silo | Maya | Aztec | BallCourt | RoundChurch => Self::Lime,
            Friary => Self::Friary,
            EarthHouse => Self::Loess,
            Bagan | Basilica | Aqueduct | Byzantine | RockChurch => Self::Brick,
            StonePagoda | SplitGate | Borobudur | Kancha | Terrace | Theatre | Arena | Gothic
            | Romanesque | Castle | Enclosure | ConicalTower | Greyfriars => Self::Granite,
        })
    }

    fn of_mosque(kit: &str) -> Self {
        match kit {
            "near-east-mud-brick" | "steppe-yurt" => Self::Celadon,
            "egyptian-mud-brick" => Self::CarvedStone,
            _ if kit.starts_with("south-asian") => Self::Marble,
            _ => Self::Granite,
        }
    }

    pub fn family(self, base: &KitFamily) -> KitFamily {
        use Surface::*;
        let neutral = [1.; 3];
        let slate = [0.16, 0.46, 0.98];
        // China's and Korea's fired grey tile.
        let grey_tile = [0.29, 0.94, 1.95];
        let (wall, wt, roof, rt) = match self {
            Self::Cedar => (Timber, neutral, RoofTile, slate),
            Self::Vermilion => (Timber, [2.15, 0.25, 0.19], RoofTile, slate),
            Self::WhiteTile => (Whitewash, [0.89, 0.87, 0.86], RoofTile, grey_tile),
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
            Self::CarvedStone => (Stone, [1.9, 1.7, 1.36], Stone, [1.8, 1.62, 1.3]),
            Self::Friary => (Whitewash, neutral, RoofTile, neutral),
            Self::Loess => (MudPlaster, [1.02, 1., 0.94], MudPlaster, [0.88, 0.9, 0.9]),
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

/// The coverings of modern flat roofs (linear), one a building (`settlement.wesl`'s
/// `FLAT_ROOFS`).
pub const FLAT_ROOFS: [[f32; 3]; 8] = [
    [0.27, 0.255, 0.23],
    [0.34, 0.325, 0.3],
    [0.09, 0.09, 0.095],
    [0.52, 0.51, 0.49],
    [0.2, 0.2, 0.2],
    [0.14, 0.17, 0.11],
    [0.3, 0.19, 0.14],
    [0.4, 0.37, 0.32],
];

/// A white roof membrane, on most large buildings since the 1990s: the palest of [`FLAT_ROOFS`].
pub const MEMBRANE: Vec3 = Vec3::from_array(FLAT_ROOFS[3]);

/// The covering (linear) of the flat roof of the building of `seed`.
pub fn flat_covering(seed: u32) -> Vec3 {
    Vec3::from(FLAT_ROOFS[(pcg(seed & 0xFF_FFFF ^ 0x6C62_272E) & 7) as usize])
}

/// The shader's hash (`settlement.wesl`'s `pcg`).
fn pcg(v: u32) -> u32 {
    let v = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((v >> ((v >> 28).wrapping_add(4))) ^ v).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

/// The mean colour (linear) of the roof of the building of `seed` built of `material`: its
/// covering's where it is `flat` and its kit a modern one, as the shader draws it over the
/// building itself (`flat_roof`), so the ground's paint past the buildings' range matches.
pub fn roof_mean(material: &KitMaterial, seed: u32, flat: bool) -> Vec3 {
    let own = mean_linear(material.roof, material.roof_tint);
    if !flat || material.facade == Facade::Plain {
        return own;
    }
    let share = if material.roof == Surface::Whitewash {
        0.35
    } else {
        0.85
    };
    own.lerp(flat_covering(seed), share)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader's coverings are these, and each building of a modern kit takes one.
    #[test]
    fn flat_roofs_are_the_shaders() {
        let shader = include_str!("../../timefly/assets/shaders/settlement.wesl");
        let table = shader
            .split("const FLAT_ROOFS: ")
            .nth(1)
            .expect("the table");
        let rows: Vec<Vec<f32>> = table
            .split(");\n")
            .next()
            .unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix("vec3<f32>(")?.strip_suffix("),"))
            .map(|l| l.split(',').map(|v| v.trim().parse().unwrap()).collect())
            .collect();
        assert_eq!(rows, FLAT_ROOFS.map(|r| r.to_vec()));
        let t = crate::kits::shipped_kits();
        let brick = &t.family(t.kits.for_family("metro")).materials[0];
        let seen: std::collections::BTreeSet<_> = (0..64)
            .map(|seed| roof_mean(brick, seed, true).to_array().map(f32::to_bits))
            .collect();
        assert_eq!(seen.len(), FLAT_ROOFS.len());
        let own = mean_linear(brick.roof, brick.roof_tint);
        assert_eq!(roof_mean(brick, 3, false), own);
        let medina = &t.family(t.kits.for_family("near-east-mud-brick")).materials[0];
        let mud = mean_linear(medina.roof, medina.roof_tint);
        assert_eq!(roof_mean(medina, 3, true), mud);
    }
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
    fn only_the_near_easts_mosques_are_tiled() {
        let of = |kit| Finish::of(Design::Mosque, kit);
        assert_eq!(of("near-east-mud-brick"), Some(Finish::Celadon));
        assert_eq!(of("egyptian-mud-brick"), Some(Finish::CarvedStone));
        assert_eq!(of("south-asian-brick"), Some(Finish::Marble));
        assert_eq!(of("metro-dense"), Some(Finish::Granite));
        let ids: Vec<_> = crate::kits::shipped_kits()
            .families
            .iter()
            .map(|f| f.id.as_str())
            .collect();
        for kit in ["near-east-mud-brick", "steppe-yurt", "egyptian-mud-brick"] {
            assert!(ids.contains(&kit), "{kit}");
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
        let finish = Finish::of(Design::Synagogue, "metro").expect("a finish");
        assert_eq!(finish, Finish::Limestone);
        let family = finish.family(&base);
        assert_eq!(family.materials[0].wall, Surface::Whitewash);
        assert_ne!(family.materials[0].roof, Surface::Stone);
        assert_eq!(family.materials[0].facade, Facade::Windows);
    }
}
