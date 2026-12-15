//! The plant kinds and their size classes (M4 design §5.2–§5.3), and the era facts that say
//! when and where each kind may grow ([`kind_allowed`]).

use crate::deep_time::YearsBp;
use crate::region::biome::VegetationEra;
use crate::vegetation::continent::Continent;
use crate::vegetation::params;

/// A kind of plant (or boulder) Task 8 builds a mesh for. `as u8` is stable: the plant tag and
/// the scatter instances store it.
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlantKind {
    BroadleafTree,
    ConiferTree,
    Palm,
    TreeFern,
    Cycad,
    Ginkgo,
    /// *Lepidodendron* and kin, the coal-swamp scale trees.
    GiantClubmoss,
    /// *Calamites*; the Conifer age's smaller *Equisetites*.
    GiantHorsetail,
    SeedFern,
    Fern,
    Shrub,
    GrassTuft,
    Cactus,
    /// Spurges, aloes and other succulents: Africa's and Asia's cactus look-alikes.
    Succulent,
    Mushroom,
    /// Tall fungal trunks of the Silurian and Devonian (~420–370 Ma).
    Prototaxites,
    Moss,
    /// Low, leafless, stalked early land plants (*Cooksonia*, *Rhynia*).
    EarlyStalk,
    MicrobialMat,
    Boulder,
    Acacia,
    Baobab,
    Eucalyptus,
    VineTree,
    Bulrush,
    /// The tidal forest's trees on their stilt roots: only where the mangrove map holds them
    /// ([`mangroves`](super::mangroves)).
    Mangrove,
}

/// Mesh variants per kind (the shell's `PLANT_VARIANTS`): a plant draws variant
/// [`plant_variant`] of its kind.
pub const PLANT_VARIANTS: usize = 3;
/// The cactus mesh's barrel variant (`plants::meshes::understorey::cactus`), which stands only
/// [`BARREL_CACTUS_HEIGHT_M`](super::params::BARREL_CACTUS_HEIGHT_M) high (ruling R9-2).
pub const BARREL_CACTUS_VARIANT: usize = 1;

/// The mesh variant a plant of cell seed `seed` draws: its 24-bit instance seed's high bits, as
/// the shell's `ScatterInstance::shape(PLANT_VARIANTS)` picks it.
pub fn plant_variant(seed: u32) -> usize {
    ((seed & 0xFF_FFFF) >> 12) as usize % PLANT_VARIANTS
}

/// The four size classes: each has its own lattice, tile size, ranges and caps (plan Global
/// Constraints).
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SizeClass {
    Tree,
    Shrub,
    Ground,
    Boulder,
}

impl SizeClass {
    /// Every class, in discriminant order.
    pub const ALL: [SizeClass; 4] = [
        SizeClass::Tree,
        SizeClass::Shrub,
        SizeClass::Ground,
        SizeClass::Boulder,
    ];

    /// The class's lattice spacing at a cube-face centre (m).
    pub fn cell_m(self) -> f64 {
        match self {
            SizeClass::Tree => params::TREE_CELL_M,
            SizeClass::Shrub => params::SHRUB_CELL_M,
            SizeClass::Ground => params::GROUND_CELL_M,
            SizeClass::Boulder => params::BOULDER_CELL_M,
        }
    }
}

impl PlantKind {
    /// Every kind, in discriminant order (`ALL[i] as usize == i`).
    pub const ALL: [PlantKind; 26] = [
        PlantKind::BroadleafTree,
        PlantKind::ConiferTree,
        PlantKind::Palm,
        PlantKind::TreeFern,
        PlantKind::Cycad,
        PlantKind::Ginkgo,
        PlantKind::GiantClubmoss,
        PlantKind::GiantHorsetail,
        PlantKind::SeedFern,
        PlantKind::Fern,
        PlantKind::Shrub,
        PlantKind::GrassTuft,
        PlantKind::Cactus,
        PlantKind::Succulent,
        PlantKind::Mushroom,
        PlantKind::Prototaxites,
        PlantKind::Moss,
        PlantKind::EarlyStalk,
        PlantKind::MicrobialMat,
        PlantKind::Boulder,
        PlantKind::Acacia,
        PlantKind::Baobab,
        PlantKind::Eucalyptus,
        PlantKind::VineTree,
        PlantKind::Bulrush,
        PlantKind::Mangrove,
    ];

    /// The kind a stored byte holds (`None` past the last).
    pub fn from_u8(code: u8) -> Option<PlantKind> {
        PlantKind::ALL.get(usize::from(code)).copied()
    }

    /// The kind's size class.
    pub fn class(self) -> SizeClass {
        use PlantKind::*;
        match self {
            Acacia | Baobab | Eucalyptus | VineTree | BroadleafTree | ConiferTree | Palm
            | TreeFern | Ginkgo | GiantClubmoss | GiantHorsetail | Prototaxites | Mangrove => {
                SizeClass::Tree
            }
            Cycad | SeedFern | Fern | Shrub | Cactus | Succulent => SizeClass::Shrub,
            GrassTuft | Bulrush | Mushroom | Moss | EarlyStalk | MicrobialMat => SizeClass::Ground,
            Boulder => SizeClass::Boulder,
        }
    }
}

/// Whether `kind` may grow in `era` on `continent` at `age` (`era` is `vegetation_era(age)`).
/// The design §5.2 table, with the brief's extra rules and one refinement:
///
/// | Era | Kinds |
/// |---|---|
/// | Barren | microbial mats |
/// | Early plants | moss, early stalks, microbial mats; *Prototaxites* |
/// | First forests | giant clubmosses and horsetails, tree ferns, seed ferns, ferns, moss; *Prototaxites* |
/// | Conifer age | conifers, cycads, ginkgos, tree ferns, ferns, horsetails, moss |
/// | Flowering plants | broadleaf, palms, conifers, ferns, shrubs, mushrooms, moss |
/// | Modern | broadleaf, conifers, palms, shrubs, grass, bulrushes, cacti, succulents, mushrooms, ferns, moss |
///
/// - Boulders lie in every era.
/// - Palms only when `age` < 80 Ma; *Prototaxites* only for 370–420 Ma, whichever era that is.
/// - Cacti only in the Americas, succulents only in Africa and Eurasia (Modern only).
/// - Grass only in the Modern era; mushrooms only in the Flowering-plant and Modern eras.
/// - Mangroves only in the Modern era, where today's mangrove map holds them.
/// - Microbial mats grow only on wet shores; Task 9's placement applies that rule.
/// - **Refinement:** moss in every era with land plants. The design lists it only for the Early
///   plants and Modern eras, but mosses have covered damp ground since the Ordovician, and
///   without them the Conifer age's floor would hold nothing between its trees and ferns.
pub fn kind_allowed(
    kind: PlantKind,
    era: VegetationEra,
    continent: Continent,
    age: YearsBp,
) -> bool {
    use PlantKind::*;
    use VegetationEra as E;
    let ma = age.myr();
    match kind {
        Boulder => true,
        MicrobialMat => matches!(era, E::Barren | E::EarlyPlants),
        Moss => era != E::Barren,
        EarlyStalk => era == E::EarlyPlants,
        Prototaxites => {
            matches!(era, E::EarlyPlants | E::FirstForests)
                && (params::PROTOTAXITES_MIN_MA..=params::PROTOTAXITES_MAX_MA).contains(&ma)
        }
        GiantClubmoss | SeedFern => era == E::FirstForests,
        GiantHorsetail | TreeFern => matches!(era, E::FirstForests | E::ConiferAge),
        Cycad | Ginkgo => era == E::ConiferAge,
        Fern => matches!(
            era,
            E::FirstForests | E::ConiferAge | E::FloweringPlants | E::Modern
        ),
        ConiferTree => matches!(era, E::ConiferAge | E::FloweringPlants | E::Modern),
        Acacia | Baobab => era == E::Modern && continent == Continent::Africa,
        Eucalyptus => era == E::Modern && continent == Continent::Australia,
        VineTree => era == E::Modern,
        BroadleafTree | Shrub => matches!(era, E::FloweringPlants | E::Modern),
        Palm => matches!(era, E::FloweringPlants | E::Modern) && ma < params::PALM_MAX_MA,
        Mushroom => matches!(era, E::FloweringPlants | E::Modern),
        GrassTuft | Bulrush => era == E::Modern,
        // The map is today's, read only in the Holocene.
        Mangrove => era == E::Modern,
        Cactus => era == E::Modern && continent == Continent::Americas,
        Succulent => {
            era == E::Modern && matches!(continent, Continent::Africa | Continent::Eurasia)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_round_trip_through_their_byte() {
        for (i, k) in PlantKind::ALL.iter().enumerate() {
            assert_eq!(*k as usize, i);
            assert_eq!(PlantKind::from_u8(i as u8), Some(*k));
        }
        assert_eq!(PlantKind::from_u8(PlantKind::ALL.len() as u8), None);
    }

    #[test]
    fn kinds_have_the_briefs_classes() {
        use PlantKind::*;
        let tree = [
            BroadleafTree,
            Acacia,
            Baobab,
            Eucalyptus,
            VineTree,
            ConiferTree,
            Palm,
            TreeFern,
            Ginkgo,
            GiantClubmoss,
            GiantHorsetail,
            Prototaxites,
            Mangrove,
        ];
        let shrub = [Cycad, SeedFern, Fern, Shrub, Cactus, Succulent];
        let ground = [GrassTuft, Bulrush, Mushroom, Moss, EarlyStalk, MicrobialMat];
        for k in PlantKind::ALL {
            let want = if tree.contains(&k) {
                SizeClass::Tree
            } else if shrub.contains(&k) {
                SizeClass::Shrub
            } else if ground.contains(&k) {
                SizeClass::Ground
            } else {
                SizeClass::Boulder
            };
            assert_eq!(k.class(), want, "{k:?}");
        }
        assert_eq!(Boulder.class(), SizeClass::Boulder);
    }

    #[test]
    fn class_cells_are_the_plans() {
        let cells: Vec<f64> = SizeClass::ALL.iter().map(|c| c.cell_m()).collect();
        assert_eq!(cells, [4.5, 2.5, 0.8, 5.0]);
    }
}
