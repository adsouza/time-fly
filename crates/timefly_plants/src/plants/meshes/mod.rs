//! Plant meshes generated in code (M4 design §5.3): every kind but boulders, in
//! [`PLANT_VARIANTS`] variants, at one to three LODs ([`plant_lods`]), each variant split by
//! material ([`PlantVariantMeshes`]).
//!
//! - **Layout.** Every mesh has the plants' vertex layout (`POSITION`, `NORMAL`, `UV_0`,
//!   `COLOR`; [`crate::plants::material`]) and stands on its base at the origin, its height
//!   normalised to 1 across both parts (instances scale by their height). `COLOR` codes the
//!   part, the sway weight (0 at the ground, rising with height) and the leaf-card flag.
//! - **Split by material.** Bark, caps and rock go to the opaque mesh; leaves, fronds and grass
//!   to the alpha-masked foliage mesh (leaf cards only there). Task 9 makes one pool per (kind,
//!   LOD, material).
//! - **Shapes** (`trees`, `understorey`, `ground`, `fungi`, `flowers`): trunks with leaf-card crowns for broadleaf,
//!   ginkgo and clubmoss trees, toothed drooping skirts for conifers, fronds for palms, ferns,
//!   cycads and seed ferns, ribbed columns for cacti and spurges, a channelled rosette for
//!   aloes, caps, funnels, cups and a lace veil for mushrooms, each in its own colours, crossed two-sided blades for grass, lumpy domes for
//!   moss, forked stalks for the early plants, a wrinkled film for microbial mats and a pale
//!   column for *Prototaxites*. Normals are soft: crowns shade as their ellipsoid, skirts and
//!   domes as lathes. Each variant's layout comes from a seed (`build::Rng`) shared by both LODs.
//! - **Middle LOD** (trees only, drawn between the full and low ranges; see
//!   [`super::tier::mid_mesh_range_m`]): the full builder with thinning (`build::Thin`): a
//!   quarter of the leaf cards, each wider so the crown keeps its cover and outline, three-sided
//!   bark (five for barrel trunks), thinned tubes widened to the same mean width, fronds with
//!   every other station, and no vines. Same seed and layout, so a tree keeps its shape as it
//!   swaps.
//! - **Low LOD** (`low`): crossed two-sided cards (painted clumps for leafy crowns, outlines for
//!   conifers and horsetails), fronds as bent diamonds, three-sided trunks and spires, every
//!   normal facing out of the plant's axis and up, so the cards shade like the volume they stand
//!   for. As wide as the full mesh, with the same foliage; shrubs drop their stems.
//! - **Budgets** ([`triangle_budget`]): trees 600 full, 290 middle and 24 low, shrubs 300 and 12, ground
//!   kinds 60 (one LOD), mushrooms [`FUNGUS_TRIANGLES`], daisies and tulips
//!   [`FLOWER_TRIANGLES`], a rose bush in flower [`ROSE_TRIANGLES`],
//!   a prickly pear [`PRICKLY_PEAR_TRIANGLES`],
//!   and a tree in fruit [`FRUIT_TREE_TRIANGLES`].
//! - **Boulders** keep the scatter material and their centred origin: their meshes are
//!   [`crate::boulders::boulder_meshes`] (Low) and [`crate::boulders::boulder_meshes_fine`]
//!   (Full), and this module has none for them.

mod build;
mod cacti;
mod flowers;
mod fungi;
mod ground;
mod low;
mod round;
pub(super) mod trees;
use crate::scene::PlantLod;
pub use cacti::PRICKLY_PEAR_TRIANGLES;
pub use flowers::{FLOWER_TRIANGLES, ROSE_TRIANGLES};
pub use fungi::FUNGUS_TRIANGLES;
pub use trees::fruit::FRUIT_TREE_TRIANGLES;
pub(super) use trees::fruit::leaves as fruit_leaves;
pub use trees::{Climb, LEAVES_END, Limb, browse_leaves, climb, perch_ring};
mod understorey;

use bevy::prelude::*;
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};

/// Variants per kind: an instance draws `plant_meshes(..)[instance.shape(PLANT_VARIANTS)]`,
/// the variant core's placement knows as `plant_variant(seed)` (a barrel cactus's height).
pub const PLANT_VARIANTS: usize = timefly_core::vegetation::kinds::PLANT_VARIANTS;

/// One variant of a kind at one LOD, split by material: `opaque` for
/// [`PlantSurface::Solid`](crate::plants::PlantSurface::Solid) (bark, caps, rock), `foliage`
/// for [`PlantSurface::Foliage`](crate::plants::PlantSurface::Foliage) (leaves, fronds, grass).
/// At least one is present.
#[derive(Clone, Debug, Default)]
pub struct PlantVariantMeshes {
    pub opaque: Option<Mesh>,
    pub foliage: Option<Mesh>,
    /// A full mesh's fruit made round ([`round`]), to be drawn over it from close by.
    pub close: Option<Mesh>,
}

/// The LODs a kind has: trees three, shrubs two, ground kinds one (they are drawn only near the
/// fly), boulders none here (see the module docs).
pub fn plant_lods(kind: PlantKind) -> &'static [PlantLod] {
    match kind.class() {
        SizeClass::Tree => &[PlantLod::Full, PlantLod::Mid, PlantLod::Low],
        SizeClass::Shrub => &[PlantLod::Full, PlantLod::Low],
        SizeClass::Ground => &[PlantLod::Full],
        SizeClass::Boulder => &[],
    }
}

/// A class's triangle budget at a LOD, both parts together (`None` where it has no such LOD).
pub fn triangle_budget(class: SizeClass, lod: PlantLod) -> Option<usize> {
    match (class, lod) {
        (SizeClass::Tree, PlantLod::Full) => Some(600),
        (SizeClass::Tree, PlantLod::Mid) => Some(290),
        (SizeClass::Tree, PlantLod::Low) => Some(24),
        (SizeClass::Shrub, PlantLod::Full) => Some(300),
        (SizeClass::Shrub, PlantLod::Low) => Some(12),
        (SizeClass::Ground, PlantLod::Full) => Some(60),
        _ => None,
    }
}

/// A kind's [`PLANT_VARIANTS`] variants at `lod`, built afresh (call once and keep the
/// handles). Empty for a LOD the kind does not have ([`plant_lods`]) and for boulders.
pub fn plant_meshes(kind: PlantKind, lod: PlantLod) -> Vec<PlantVariantMeshes> {
    if !plant_lods(kind).contains(&lod) {
        return Vec::new();
    }
    use PlantKind::*;
    let build: fn(usize, PlantLod) -> PlantVariantMeshes = match kind {
        BroadleafTree => trees::broadleaf,
        VineTree => trees::vine_tree,
        CherryTree | Jacaranda => trees::in_flower(kind),
        Citrus | Pomegranate | Persimmon | Cacao | PricklyPear | DragonFruit | DatePalm
        | Jackfruit | Durian | Apple | Pear | Peach | Mango | Papaya => {
            return trees::fruit::builds(kind, lod);
        }
        Mangrove | Larch | ButtressTree => trees::regional::builder(kind),
        Acacia | Baobab | Eucalyptus => {
            return (0..PLANT_VARIANTS)
                .map(|v| trees::regional::woodland(kind, v, lod))
                .collect();
        }
        ConiferTree => trees::conifer,
        Palm => trees::palm,
        TreeFern => trees::tree_fern,
        Ginkgo => trees::ginkgo,
        GiantClubmoss => trees::giant_clubmoss,
        GiantHorsetail => trees::giant_horsetail,
        Prototaxites => trees::prototaxites,
        Cycad => understorey::cycad,
        SeedFern => understorey::seed_fern,
        Fern => understorey::fern,
        Shrub => understorey::shrub,
        Cactus => understorey::cactus,
        Succulent => understorey::succulent,
        Bulrush => |v, _| ground::bulrush(v),
        GrassTuft => |v, _| ground::grass_tuft(v),
        Mushroom | FlyAgaric | WoodlandMushroom | TropicalMushroom => fungi::builder(kind),
        Daisy | WildTulip | CornPoppy | GoldenPoppy | Heather | WildRose | Bougainvillea => {
            flowers::builder(kind)
        }
        Moss => |v, _| ground::moss(v),
        EarlyStalk => |v, _| ground::early_stalk(v),
        MicrobialMat => |v, _| ground::microbial_mat(v),
        Boulder => unreachable!("boulders have no plant LODs"),
    };
    (0..PLANT_VARIANTS).map(|v| build(v, lod)).collect()
}

#[cfg(test)]
mod tests;
