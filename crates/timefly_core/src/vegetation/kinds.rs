//! The plant kinds and their size classes (M4 design §5.2–§5.3), and the era facts that say
//! when and where each kind may grow ([`kind_allowed`]).

use crate::deep_time::YearsBp;
use crate::region::biome::VegetationEra;
use crate::vegetation::buttress;
use crate::vegetation::continent::Continent;
use crate::vegetation::fruit_trees;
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
    /// Larch: the deciduous conifer of Siberia's light taiga, a narrow open crown of soft
    /// needles on a tall straight trunk; only where the forest map's kinds hold it
    /// ([`forests`](super::forests)).
    Larch,
    /// The rainforest's giants on their buttress roots (kapok, tualang, fig): a tall bare trunk
    /// under a broad flat crown, plank-like fins round its foot ([`buttress`](super::buttress)).
    ButtressTree,
    /// *Amanita muscaria*, the red cap with white warts, under the north's birches and conifers
    /// ([`fly_agaric_native`](super::continent::fly_agaric_native)).
    FlyAgaric,
    /// Chanterelles, shaggy ink caps and puffballs, a variant each: woods and glades of the cool
    /// and temperate belts.
    WoodlandMushroom,
    /// Veiled stinkhorns, pink cup fungi and wine-red pinwheels, a variant each: the rainforests
    /// of every tropical continent.
    TropicalMushroom,
    /// Oxeye daisies, white with yellow middles, in drifts across the meadows
    /// ([`flowers`](super::flowers), as the three after them).
    Daisy,
    /// The steppe's short tulips, a colour to each variant: red, yellow, and white with a yellow
    /// heart.
    WildTulip,
    /// Dog roses and their kin: a bush of arching stems set with pink flowers.
    WildRose,
    /// A sprawling shrub covered in magenta bracts.
    Bougainvillea,
    /// A flowering cherry: a short trunk under a wide crown, pink with blossom
    /// ([`cherries`](super::cherries)).
    CherryTree,
    /// Corn poppies, scarlet with a black heart, in drifts across the Old World's meadows.
    CornPoppy,
    /// California's poppies: low orange cups over feathery blue-green leaves, whole hillsides of
    /// them ([`blooms`](super::blooms)).
    GoldenPoppy,
    /// Heather: a low springy bush of purple spikes that covers the open moors
    /// ([`blooms`](super::blooms)).
    Heather,
    /// A jacaranda in flower: an open, spreading crown of violet blue.
    Jacaranda,
    /// An orange or a lemon tree in fruit: a low round crown of dark leaves
    /// ([`fruit_trees`](super::fruit_trees), as those after it).
    Citrus,
    /// A pomegranate: a low, many-limbed tree, some of its red fruit split over their seeds.
    Pomegranate,
    /// A persimmon in autumn: orange fruit on boughs almost bare.
    Persimmon,
    /// A cacao tree, red and yellow pods straight out of its trunk.
    Cacao,
    /// A prickly pear: a thicket of flat pads edged with magenta fruit.
    PricklyPear,
    /// A dragon fruit cactus hanging over its post.
    DragonFruit,
    /// A date palm with its amber bunches.
    DatePalm,
    /// A jackfruit tree, its huge fruit on the trunk.
    Jackfruit,
    /// A durian: a tall tree, spiky fruit hanging from its boughs.
    Durian,
    Apple,
    Pear,
    Peach,
    /// A mango: a great dark dome.
    Mango,
    /// A papaya: a bare stem, its fruit packed under a tuft of leaves.
    Papaya,
}

/// Mesh variants per kind (the shell's `PLANT_VARIANTS`): a plant draws variant
/// [`plant_variant`] of its kind.
pub const PLANT_VARIANTS: usize = 3;
/// The cactus mesh's barrel variant (`timefly_plant_models::meshes::understorey::cactus`), which stands only
/// [`BARREL_CACTUS_HEIGHT_M`](super::params::BARREL_CACTUS_HEIGHT_M) high (ruling R9-2).
pub const BARREL_CACTUS_VARIANT: usize = 1;

/// The mesh variant a plant of cell seed `seed` draws: its 24-bit instance seed's high bits, as
/// the shell's `ScatterInstance::shape(PLANT_VARIANTS)` picks it.
pub fn plant_variant(seed: u32) -> usize {
    ((seed & 0xFF_FFFF) >> 12) as usize % PLANT_VARIANTS
}

/// A trunk's `(radius, height)` as shares of its plant's height, for `kind`'s mesh `variant`,
/// or `None` for a kind with no collider. From the mesh builders' layouts
/// (`timefly_plant_models::meshes::trees` and `understorey`): the trunk's radius a little above its flare
/// (broadleaf 0.045 at the base tapering to 0.025, conifer 0.032, ...), up to where the crown or
/// the fronds begin (above that is foliage).
pub fn trunk_shares(kind: PlantKind, variant: usize) -> Option<(f32, f32)> {
    use PlantKind::*;
    let v = variant.min(2);
    Some(match kind {
        Acacia => (0.036, 0.39),
        Baobab => ([0.132, 0.16, 0.122][v], 0.56),
        Eucalyptus => (0.026, 0.63),
        // The trunk above the stilt roots, to the fork.
        Mangrove => (0.032, [0.42, 0.38, 0.46][v]),
        // A straight trunk up through its open crown.
        Larch => (0.024, 0.9),
        // The trunk alone: its planks have colliders of their own.
        ButtressTree => (buttress::TRUNK_RADIUS * 1.15, [0.6, 0.64, 0.58][v]),
        BroadleafTree | VineTree => (0.04, [0.42, 0.38, 0.42][v]),
        CherryTree => (0.042, [0.26, 0.3, 0.24][v]),
        Jacaranda => (0.042, [0.36, 0.4, 0.32][v]),
        ConiferTree => (0.026, 0.9),
        Palm => [(0.03, 0.6), (0.034, 0.84), (0.05, 0.6)][v],
        TreeFern => (0.04, [0.72, 0.66, 0.55][v]),
        Ginkgo => (0.032, [0.92, 0.62, 0.7][v]),
        GiantClubmoss => (0.042, [0.9, 0.74, 0.78][v]),
        GiantHorsetail => ([0.03, 0.03, 0.035][v], 0.95),
        Prototaxites => ([0.1, 0.09, 0.11][v], 0.95),
        Cycad => [(0.09, 0.26), (0.07, 0.48), (0.08, 0.1)][v],
        // A saguaro's column, a barrel, an organ pipe's clump of columns.
        Cactus => [(0.075, 0.9), (0.33, 0.75), (0.12, 1.0)][v],
        _ => return fruit_trees::trunk(kind, v),
    })
}

/// How far (as a share of its height) a tree of `kind`'s mesh `variant` spreads at the ground,
/// for what must stand clear of its foot: a baobab's flared barrel, a giant's buttress roots
/// (as far as they show above the ground), and a little over the bark for the rest.
pub fn foot_share(kind: PlantKind, variant: usize) -> f32 {
    match kind {
        PlantKind::Baobab => trunk_shares(kind, variant).map_or(0.06, |(r, _)| r * 1.27),
        PlantKind::ButtressTree => 0.75 * buttress::spread(variant),
        _ => 0.06,
    }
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

/// A plant's level of detail: the full mesh near the fly, the low one (cards) further out,
/// and for trees the middle one between them: the full tree thinned (a third of its leaf
/// cards, larger; square bark), so its outline holds where the cards would change it.
/// (`Mid` is last so `Full` and `Low` keep their indices, which the boulders' meshes use.)
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlantLod {
    Full,
    Low,
    Mid,
}

impl PlantKind {
    /// Every kind, in discriminant order (`ALL[i] as usize == i`).
    pub const ALL: [PlantKind; 54] = [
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
        PlantKind::Larch,
        PlantKind::ButtressTree,
        PlantKind::FlyAgaric,
        PlantKind::WoodlandMushroom,
        PlantKind::TropicalMushroom,
        PlantKind::Daisy,
        PlantKind::WildTulip,
        PlantKind::WildRose,
        PlantKind::Bougainvillea,
        PlantKind::CherryTree,
        PlantKind::CornPoppy,
        PlantKind::GoldenPoppy,
        PlantKind::Heather,
        PlantKind::Jacaranda,
        PlantKind::Citrus,
        PlantKind::Pomegranate,
        PlantKind::Persimmon,
        PlantKind::Cacao,
        PlantKind::PricklyPear,
        PlantKind::DragonFruit,
        PlantKind::DatePalm,
        PlantKind::Jackfruit,
        PlantKind::Durian,
        PlantKind::Apple,
        PlantKind::Pear,
        PlantKind::Peach,
        PlantKind::Mango,
        PlantKind::Papaya,
    ];

    /// The kind a stored byte holds (`None` past the last).
    pub fn from_u8(code: u8) -> Option<PlantKind> {
        PlantKind::ALL.get(usize::from(code)).copied()
    }

    /// Whether it is a mushroom of any kind (the Palaeozoic's tree-sized *Prototaxites* aside).
    pub fn is_fungus(self) -> bool {
        use PlantKind::*;
        matches!(
            self,
            Mushroom | FlyAgaric | WoodlandMushroom | TropicalMushroom
        )
    }

    /// Whether its own flowers colour it ([`flowers`](super::flowers)).
    pub fn is_flower(self) -> bool {
        use PlantKind::*;
        matches!(
            self,
            Daisy
                | WildTulip
                | WildRose
                | Bougainvillea
                | CherryTree
                | CornPoppy
                | GoldenPoppy
                | Heather
                | Jacaranda
        )
    }

    /// The kind's size class.
    pub fn class(self) -> SizeClass {
        use PlantKind::*;
        match self {
            Acacia | Baobab | Eucalyptus | VineTree | BroadleafTree | ConiferTree | Palm
            | TreeFern | Ginkgo | GiantClubmoss | GiantHorsetail | Prototaxites | Mangrove
            | Larch | ButtressTree | CherryTree | Jacaranda | Pomegranate | Persimmon | Cacao
            | DragonFruit | DatePalm | Jackfruit | Durian | Apple | Pear | Peach | Mango
            | Papaya | Citrus => SizeClass::Tree,
            PricklyPear => SizeClass::Shrub,
            Cycad | SeedFern | Fern | Shrub | Cactus | Succulent | WildRose | Bougainvillea => {
                SizeClass::Shrub
            }
            GrassTuft | Daisy | WildTulip | CornPoppy | GoldenPoppy | Heather | Bulrush
            | Mushroom | FlyAgaric | WoodlandMushroom | TropicalMushroom | Moss | EarlyStalk
            | MicrobialMat => SizeClass::Ground,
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
/// - Mangroves only in the Modern era, where today's mangrove map holds them; larches likewise,
///   where the forest map's kinds hold them.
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
        VineTree | ButtressTree => era == E::Modern,
        BroadleafTree | Shrub => matches!(era, E::FloweringPlants | E::Modern),
        Palm => matches!(era, E::FloweringPlants | E::Modern) && ma < params::PALM_MAX_MA,
        Mushroom => matches!(era, E::FloweringPlants | E::Modern),
        // Of the mushrooms, living species: earlier forests' floors keep to the plain kind.
        GrassTuft | Bulrush | FlyAgaric | WoodlandMushroom | TropicalMushroom => era == E::Modern,
        Daisy | WildTulip | WildRose | Bougainvillea | CherryTree | CornPoppy | Heather
        | Jacaranda | Pomegranate | Persimmon | Cacao | PricklyPear | DragonFruit | DatePalm
        | Jackfruit | Durian | Apple | Pear | Peach | Mango | Papaya | Citrus => era == E::Modern,
        GoldenPoppy => era == E::Modern && continent == Continent::Americas,
        // The map is today's, read only in the Holocene.
        Mangrove | Larch => era == E::Modern,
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
            Larch,
            ButtressTree,
            CherryTree,
            Jacaranda,
            Citrus,
            Pomegranate,
            Persimmon,
            Cacao,
            DragonFruit,
            DatePalm,
            Jackfruit,
            Durian,
            Apple,
            Pear,
            Peach,
            Mango,
            Papaya,
        ];
        let shrub = [
            Cycad,
            SeedFern,
            Fern,
            Shrub,
            Cactus,
            Succulent,
            WildRose,
            Bougainvillea,
            PricklyPear,
        ];
        let ground = [
            GrassTuft,
            Bulrush,
            Mushroom,
            FlyAgaric,
            WoodlandMushroom,
            TropicalMushroom,
            Moss,
            EarlyStalk,
            MicrobialMat,
            Daisy,
            WildTulip,
            CornPoppy,
            GoldenPoppy,
            Heather,
        ];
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

    /// Every kind grows in some era, place and age, and only boulders lie everywhere; the
    /// regional and dated kinds keep to their continent or their span of the record.
    #[test]
    fn every_kind_has_its_eras_and_places() {
        use PlantKind::*;
        let ages = [0.0, 50.0, 100.0, 400.0].map(|ma| YearsBp(ma * 1e6));
        let allowed = |k| {
            let mut n = 0;
            for era in VegetationEra::ALL {
                for continent in Continent::ALL {
                    for age in ages {
                        n += usize::from(kind_allowed(k, era, continent, age));
                    }
                }
            }
            n
        };
        let everywhere = VegetationEra::ALL.len() * Continent::ALL.len() * ages.len();
        for k in PlantKind::ALL {
            let n = allowed(k);
            assert!(n > 0, "{k:?} never grows");
            assert_eq!(n == everywhere, k == Boulder, "{k:?}");
        }
        let modern = |k, c| kind_allowed(k, VegetationEra::Modern, c, YearsBp(0.0));
        assert!(modern(Cactus, Continent::Americas) && !modern(Cactus, Continent::Africa));
        assert!(
            modern(Eucalyptus, Continent::Australia) && !modern(Eucalyptus, Continent::Eurasia)
        );
        assert!(modern(Succulent, Continent::Eurasia) && !modern(Succulent, Continent::Australia));
        let first = |k, ma: f64| {
            kind_allowed(
                k,
                VegetationEra::FirstForests,
                Continent::Eurasia,
                YearsBp(ma * 1e6),
            )
        };
        assert!(first(Prototaxites, 400.0) && !first(Prototaxites, 300.0));
        let flowering = |ma: f64| {
            kind_allowed(
                Palm,
                VegetationEra::FloweringPlants,
                Continent::Africa,
                YearsBp(ma * 1e6),
            )
        };
        assert!(flowering(50.0) && !flowering(100.0));
    }

    /// What stands clear of a tree clears a giant's planks and a baobab's barrel, wider than the
    /// trunks themselves.
    #[test]
    fn broad_footed_trees_keep_things_further_off() {
        use PlantKind::*;
        for v in 0..PLANT_VARIANTS {
            assert_eq!(foot_share(BroadleafTree, v), 0.06);
            for k in [Baobab, ButtressTree] {
                assert!(foot_share(k, v) > trunk_shares(k, v).unwrap().0, "{k:?}");
                assert!(foot_share(k, v) > 0.06, "{k:?}");
            }
        }
    }

    #[test]
    fn class_cells_are_the_plans() {
        let cells: Vec<f64> = SizeClass::ALL.iter().map(|c| c.cell_m()).collect();
        assert_eq!(cells, [4.5, 2.5, 0.8, 5.0]);
    }
}
