use std::collections::BTreeSet;

use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::{Mesh, Vec3, Vec3Swizzles};
use timefly_core::vegetation::kinds::{PLANT_VARIANTS, PlantKind, SizeClass};

use super::*;
use crate::plants::material::{
    LEAF_BRACT, LEAF_CANOPY, LEAF_CHERRY, LEAF_GROVE, LEAF_JACARANDA, LEAF_LARCH, LEAF_ORCHARD,
    LEAF_PERSIMMON, PLANT_VERTEX_ATTRIBUTES, PlantPart, plant_part_of,
};
use crate::scene::PlantLod;

const FUNGI: [PlantKind; 4] = [
    PlantKind::Mushroom,
    PlantKind::FlyAgaric,
    PlantKind::WoodlandMushroom,
    PlantKind::TropicalMushroom,
];

/// One part of a variant as plain vertex data.
struct Part {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<usize>,
}

impl Part {
    fn of(mesh: &Mesh) -> Part {
        assert_eq!(mesh.primitive_topology(), PrimitiveTopology::TriangleList);
        let ids: Vec<_> = mesh.attributes().map(|(a, _)| a.id).collect();
        let want: Vec<_> = PLANT_VERTEX_ATTRIBUTES.iter().map(|(a, _)| a.id).collect();
        assert_eq!(ids, want, "exactly the plants' vertex layout");
        let float3 = |a| {
            mesh.attribute(a)
                .and_then(VertexAttributeValues::as_float3)
                .unwrap()
                .iter()
                .map(|p| Vec3::from_array(*p))
                .collect::<Vec<_>>()
        };
        let uvs = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(VertexAttributeValues::Float32x2(v)) => v.clone(),
            other => panic!("UV_0 is not Float32x2: {other:?}"),
        };
        let colours = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(v)) => v.clone(),
            other => panic!("COLOR is not Float32x4: {other:?}"),
        };
        let positions = float3(Mesh::ATTRIBUTE_POSITION);
        let indices: Vec<usize> = mesh.indices().expect("indexed").iter().collect();
        assert_eq!(indices.len() % 3, 0);
        assert!(indices.iter().all(|&i| i < positions.len()));
        Part {
            normals: float3(Mesh::ATTRIBUTE_NORMAL),
            positions,
            uvs,
            colours,
            indices,
        }
    }

    fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}

/// A variant's parts: `(part, foliage?)`.
fn parts(v: &PlantVariantMeshes) -> Vec<(Part, bool)> {
    let mut out = Vec::new();
    if let Some(m) = &v.opaque {
        out.push((Part::of(m), false));
    }
    if let Some(m) = &v.foliage {
        out.push((Part::of(m), true));
    }
    out
}

fn triangles(v: &PlantVariantMeshes) -> usize {
    parts(v).iter().map(|(p, _)| p.triangles()).sum()
}

/// Every kind with plant meshes (boulders keep their own, `boulders::boulder_meshes*`), with
/// each of its LODs.
fn every_plant_mesh() -> Vec<(PlantKind, PlantLod, Vec<PlantVariantMeshes>)> {
    let mut out = Vec::new();
    for kind in PlantKind::ALL {
        for &lod in plant_lods(kind) {
            let variants = plant_meshes(kind, lod);
            // Never vacuous: every kind but boulders is drawn, in every variant.
            assert_eq!(variants.len(), PLANT_VARIANTS, "{kind:?} {lod:?}");
            out.push((kind, lod, variants));
        }
    }
    assert_eq!(
        out.len(),
        30 * 3 + 9 * 2 + 14,
        "trees at three LODs, shrubs at two, ground at one"
    );
    out
}

#[test]
fn every_kind_has_three_variants_within_budget() {
    // The brief's budgets: trees 600 / 24, shrubs 300 / 12, ground 60 (one LOD), and boulders
    // none (they keep the scatter material and their own meshes).
    assert_eq!(triangle_budget(SizeClass::Tree, PlantLod::Full), Some(600));
    assert_eq!(triangle_budget(SizeClass::Tree, PlantLod::Mid), Some(290));
    assert_eq!(triangle_budget(SizeClass::Tree, PlantLod::Low), Some(24));
    assert_eq!(triangle_budget(SizeClass::Shrub, PlantLod::Mid), None);
    assert_eq!(triangle_budget(SizeClass::Shrub, PlantLod::Full), Some(300));
    assert_eq!(triangle_budget(SizeClass::Shrub, PlantLod::Low), Some(12));
    assert_eq!(triangle_budget(SizeClass::Ground, PlantLod::Full), Some(60));
    assert_eq!(triangle_budget(SizeClass::Ground, PlantLod::Low), None);
    assert_eq!(triangle_budget(SizeClass::Boulder, PlantLod::Full), None);
    assert_eq!(PLANT_VARIANTS, 3);
    for kind in PlantKind::ALL {
        let lods = plant_lods(kind);
        let want: &[PlantLod] = match kind.class() {
            SizeClass::Tree => &[PlantLod::Full, PlantLod::Mid, PlantLod::Low],
            SizeClass::Shrub => &[PlantLod::Full, PlantLod::Low],
            SizeClass::Ground => &[PlantLod::Full],
            SizeClass::Boulder => &[],
        };
        assert_eq!(lods, want, "{kind:?}");
        for lod in [PlantLod::Full, PlantLod::Mid, PlantLod::Low] {
            let variants = plant_meshes(kind, lod);
            if !lods.contains(&lod) {
                assert!(variants.is_empty(), "{kind:?} has no {lod:?} LOD");
                continue;
            }
            assert_eq!(variants.len(), PLANT_VARIANTS, "{kind:?} {lod:?}");
            let budget = match kind {
                _ if FUNGI.contains(&kind) => FUNGUS_TRIANGLES,
                PlantKind::Daisy
                | PlantKind::WildTulip
                | PlantKind::CornPoppy
                | PlantKind::GoldenPoppy
                | PlantKind::Heather => FLOWER_TRIANGLES,
                PlantKind::WildRose if lod == PlantLod::Full => ROSE_TRIANGLES,
                PlantKind::PricklyPear if lod == PlantLod::Full => PRICKLY_PEAR_TRIANGLES,
                PlantKind::DatePalm if lod == PlantLod::Full => FRUIT_TREE_TRIANGLES,
                _ if lod == PlantLod::Full && fruit_leaves(kind).is_some() => FRUIT_TREE_TRIANGLES,
                _ => triangle_budget(kind.class(), lod).unwrap(),
            };
            let mut shapes = BTreeSet::new();
            for (i, v) in variants.iter().enumerate() {
                let t = triangles(v);
                assert!(t > 0 && t <= budget, "{kind:?} {lod:?} {i}: {t} > {budget}");
                let mut bits: Vec<[u32; 3]> = parts(v)
                    .iter()
                    .flat_map(|(p, _)| p.positions.iter().map(|q| q.to_array().map(f32::to_bits)))
                    .collect();
                bits.sort();
                shapes.insert(bits);
            }
            assert_eq!(
                shapes.len(),
                PLANT_VARIANTS,
                "{kind:?} {lod:?}: variants differ"
            );
        }
    }
}

#[test]
fn plant_meshes_stand_on_their_base() {
    for (kind, lod, variants) in every_plant_mesh() {
        for (i, v) in variants.iter().enumerate() {
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for (p, _) in parts(v) {
                for q in &p.positions {
                    assert!(q.is_finite(), "{kind:?} {lod:?} {i}");
                    lo = lo.min(q.y);
                    hi = hi.max(q.y);
                }
            }
            assert!(lo.abs() < 1e-6, "{kind:?} {lod:?} {i}: base at {lo}");
            assert!(
                (hi - 1.0).abs() <= 0.01,
                "{kind:?} {lod:?} {i}: top at {hi}"
            );
        }
    }
}

#[test]
fn parts_are_coded() {
    for (kind, lod, variants) in every_plant_mesh() {
        for (i, v) in variants.iter().enumerate() {
            for (p, foliage) in parts(v) {
                assert!(!p.indices.is_empty(), "{kind:?} {lod:?} {i}: an empty part");
                for k in 0..p.positions.len() {
                    let c = p.colours[k];
                    let part = plant_part_of(c)
                        .unwrap_or_else(|| panic!("{kind:?} {lod:?} {i}: unknown part {c:?}"));
                    // Split by material: foliage parts in the masked mesh, the rest opaque.
                    assert_eq!(part.is_foliage(), foliage, "{kind:?} {lod:?} {i}: {part:?}");
                    assert!((0.0..=1.0).contains(&c[1]), "sway weight {}", c[1]);
                    assert!(c[2] == 0.0 || c[2] == 1.0, "card flag {}", c[2]);
                    // Leaf cards only in the foliage mesh, only leaves, their UVs spanning
                    // the card; every other UV inside it too, but bark's: the share of the way
                    // round its stem, and its length up it (mesh units), its alpha the stem's
                    // circumference. A leaf's alpha is its tone: a larch's needles, others the
                    // canopy's.
                    if c[2] == 1.0 {
                        assert!(foliage && part == PlantPart::Leaf, "{kind:?} {lod:?} {i}");
                    }
                    let uv = p.uvs[k];
                    if part == PlantPart::Bark {
                        assert!(
                            c[3] > 0.0 && c[3] < 2.0,
                            "{kind:?} {lod:?} {i}: round {}",
                            c[3]
                        );
                        assert!((0.0..=1.0).contains(&uv[0]), "{kind:?} {lod:?} {i}: {uv:?}");
                        assert!((0.0..=1.6).contains(&uv[1]), "{kind:?} {lod:?} {i}: {uv:?}");
                    } else if part == PlantPart::Painted {
                        // Its own colour, in the UV and the alpha.
                        assert!([uv[0], uv[1], c[3]].iter().all(|u| (0.0..=1.0).contains(u)));
                    } else {
                        let tones: &[f32] = match (part, kind) {
                            (PlantPart::Leaf, PlantKind::Larch) => &[LEAF_LARCH],
                            (PlantPart::Leaf, PlantKind::CherryTree) => &[LEAF_CHERRY],
                            (PlantPart::Leaf, PlantKind::Jacaranda) => &[LEAF_JACARANDA],
                            (PlantPart::Leaf, PlantKind::Citrus) => &[LEAF_GROVE],
                            (PlantPart::Leaf, PlantKind::DragonFruit) => &[LEAF_ORCHARD],
                            (PlantPart::Leaf, PlantKind::Pomegranate) => &[LEAF_ORCHARD],
                            (PlantPart::Leaf, PlantKind::Apple) => &[LEAF_ORCHARD],
                            (PlantPart::Leaf, PlantKind::Pear) => &[LEAF_ORCHARD],
                            (PlantPart::Leaf, PlantKind::Peach) => &[LEAF_ORCHARD],
                            (PlantPart::Leaf, PlantKind::Papaya) => &[LEAF_ORCHARD],
                            (PlantPart::Leaf, PlantKind::Persimmon) => &[LEAF_PERSIMMON],
                            (PlantPart::Leaf, PlantKind::Cacao) => &[LEAF_GROVE],
                            (PlantPart::Leaf, PlantKind::Jackfruit) => &[LEAF_GROVE],
                            (PlantPart::Leaf, PlantKind::Durian) => &[LEAF_GROVE],
                            (PlantPart::Leaf, PlantKind::Mango) => &[LEAF_GROVE],
                            (PlantPart::Leaf, PlantKind::Bougainvillea) => {
                                &[LEAF_BRACT, LEAF_CANOPY]
                            }
                            _ => &[LEAF_CANOPY],
                        };
                        assert!(tones.contains(&c[3]), "{kind:?} {lod:?} {i}: {part:?}");
                        assert!(
                            uv.iter().all(|u| (0.0..=1.0).contains(u)),
                            "{kind:?} {lod:?} {i}: uv {uv:?}"
                        );
                    }
                    let n = p.normals[k];
                    assert!((n.length() - 1.0).abs() < 1e-3, "{kind:?} {lod:?} {i}: {n}");
                }
            }
        }
    }
}

#[test]
fn trunks_have_no_sway_at_the_base() {
    for (kind, lod, variants) in every_plant_mesh() {
        for (i, v) in variants.iter().enumerate() {
            let mut most = 0.0f32;
            for (p, _) in parts(v) {
                for (q, c) in p.positions.iter().zip(&p.colours) {
                    if q.y <= 1e-4 {
                        assert_eq!(c[1], 0.0, "{kind:?} {lod:?} {i}: sway at the base {q}");
                    }
                    // Bark never sways more than its height allows: nothing low whips.
                    if plant_part_of(*c) == Some(PlantPart::Bark) {
                        assert!(
                            c[1] <= q.y.max(0.0) + 1e-4,
                            "{kind:?} {lod:?} {i}: {q} {c:?}"
                        );
                    }
                    most = most.max(c[1]);
                }
            }
            // Every plant sways a little (mats, moss cushions and boulders do not).
            if !matches!(kind, PlantKind::MicrobialMat | PlantKind::Moss) {
                assert!(most > 0.1, "{kind:?} {lod:?} {i}: no sway");
            } else {
                assert_eq!(most, 0.0, "{kind:?}: rigid");
            }
        }
    }
}

#[test]
fn low_lods_are_cards_facing_out() {
    for kind in PlantKind::ALL {
        if !plant_lods(kind).contains(&PlantLod::Low) {
            continue;
        }
        let full = plant_meshes(kind, PlantLod::Full);
        let low = plant_meshes(kind, PlantLod::Low);
        assert_eq!(
            (full.len(), low.len()),
            (PLANT_VARIANTS, PLANT_VARIANTS),
            "{kind:?}"
        );
        for (i, (f, l)) in full.iter().zip(&low).enumerate() {
            // Facing out: every normal leans away from the plant's axis (or straight up), so a
            // card shades like the volume it stands for rather than as a flat sheet.
            let reach = |v: &PlantVariantMeshes| {
                parts(v)
                    .iter()
                    .flat_map(|(p, _)| p.positions.iter().map(|q| q.xz().length()))
                    .fold(0.0f32, f32::max)
            };
            for (p, _) in parts(l) {
                for (q, n) in p.positions.iter().zip(&p.normals) {
                    let out = Vec3::new(q.x, 0.0, q.z);
                    assert!(n.dot(out) >= -1e-4, "{kind:?} {i}: {q} faces in ({n})");
                    assert!(n.y >= -1e-4, "{kind:?} {i}: {q} faces down ({n})");
                }
                // Cards: flat pieces, few triangles each (the budget), every triangle planar
                // and non-degenerate.
                for t in p.indices.chunks(3) {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|k| p.positions[k]);
                    assert!(
                        (b - a).cross(c - a).length() > 1e-7,
                        "{kind:?} {i}: degenerate"
                    );
                }
            }
            // The same plant: as wide as its full mesh (±30%), with the same foliage; a tree
            // keeps its trunk too (a shrub's stems are below a pixel at its low range).
            let (rf, rl) = (reach(f), reach(l));
            assert!(
                rl > 0.7 * rf && rl < 1.3 * rf,
                "{kind:?} {i}: low reach {rl} vs full {rf}"
            );
            assert_eq!(f.foliage.is_some(), l.foliage.is_some(), "{kind:?} {i}");
            if kind.class() == SizeClass::Tree {
                assert_eq!(f.opaque.is_some(), l.opaque.is_some(), "{kind:?} {i}");
            } else {
                assert!(f.opaque.is_some() || l.opaque.is_none(), "{kind:?} {i}");
            }
        }
    }
}

/// Design §5.3's shapes: trunks and crown cards for trees, fronds for ferns and cycads, ribbed
/// columns for cacti, a cap and stem for mushrooms, crossed blades for grass tufts.
#[test]
fn kinds_are_built_from_their_parts() {
    use PlantKind::*;
    use PlantPart::*;
    for kind in PlantKind::ALL {
        if kind == Boulder {
            continue;
        }
        let want: &[PlantPart] = match kind {
            Acacia | Baobab | Eucalyptus | VineTree | BroadleafTree | ConiferTree | Ginkgo
            | GiantClubmoss | GiantHorsetail | Shrub | Mangrove | Larch | ButtressTree
            | CherryTree | Jacaranda => &[Bark, Leaf],
            Palm | TreeFern | Cycad | SeedFern => &[Bark, Frond],
            Fern => &[Frond],
            Bulrush => &[Grass, Bark],
            GrassTuft | EarlyStalk => &[Grass],
            PlantKind::Moss => &[PlantPart::Moss],
            Cactus | Succulent => &[Leaf],
            Bougainvillea => &[Bark, Leaf],
            PricklyPear => &[Painted],
            DatePalm => &[Bark, Frond, Painted],
            WildRose | Citrus | Pomegranate | Persimmon | Cacao | DragonFruit | Jackfruit
            | Durian | Apple | Pear | Peach | Mango | Papaya => &[Bark, Leaf, Painted],
            Mushroom | FlyAgaric | WoodlandMushroom | TropicalMushroom | Daisy | WildTulip
            | CornPoppy | GoldenPoppy | Heather => &[Painted],
            Prototaxites => &[Cap],
            MicrobialMat => &[Rock],
            Boulder => unreachable!(),
        };
        // Leaf cards (the painted clumps) on the broadleaf crowns.
        let cards = matches!(
            kind,
            Acacia
                | Baobab
                | Eucalyptus
                | VineTree
                | BroadleafTree
                | Ginkgo
                | Shrub
                | WildRose
                | Bougainvillea
                | GiantClubmoss
                | Mangrove
                | Larch
                | ButtressTree
                | CherryTree
                | Jacaranda
                | Citrus
                | Pomegranate
                | Persimmon
                | Cacao
                | Jackfruit
                | Durian
                | Apple
                | Pear
                | Peach
                | Mango
                | Papaya
        );
        let variants = plant_meshes(kind, PlantLod::Full);
        assert_eq!(variants.len(), PLANT_VARIANTS, "{kind:?}");
        for (i, v) in variants.iter().enumerate() {
            let mut have = BTreeSet::new();
            let mut card = false;
            for (p, _) in parts(v) {
                for c in &p.colours {
                    have.insert(plant_part_of(*c).unwrap() as u8);
                    card |= c[2] == 1.0;
                }
            }
            let want: BTreeSet<u8> = want.iter().map(|p| *p as u8).collect();
            assert_eq!(have, want, "{kind:?} {i}");
            assert_eq!(card, cards, "{kind:?} {i}: leaf cards");
        }
    }
}

/// Cacti are ribbed: around the main column, the radius rises and falls more than a smooth
/// tube's facets would.
#[test]
fn cacti_are_ribbed_columns() {
    let variants = plant_meshes(PlantKind::Cactus, PlantLod::Full);
    assert_eq!(variants.len(), PLANT_VARIANTS);
    for (i, v) in variants.iter().enumerate() {
        let p = Part::of(v.foliage.as_ref().unwrap());
        // The vertices of the column's rings a quarter of the way up (below any arm).
        let ring: Vec<f32> = p
            .positions
            .iter()
            .filter(|q| (q.y - 0.25).abs() < 0.05)
            .map(|q| q.xz().length())
            .collect();
        assert!(ring.len() >= 8, "cactus {i}: {} ring vertices", ring.len());
        let (lo, hi) = ring
            .iter()
            .fold((f32::MAX, 0.0f32), |(lo, hi), r| (lo.min(*r), hi.max(*r)));
        assert!(hi > 1.08 * lo, "cactus {i}: ribs {lo}..{hi}");
    }
}

/// A fly agaric's cap is red under white warts that stand proud of it, seen from above: a fair
/// share of the cap, and never the whole of it.
#[test]
fn fly_agarics_have_red_caps_with_white_warts() {
    for (i, v) in plant_meshes(PlantKind::FlyAgaric, PlantLod::Full)
        .iter()
        .enumerate()
    {
        let p = Part::of(v.opaque.as_ref().unwrap());
        // The colour highest over a point of the ground, `None` off the mushroom.
        let from_above = |x: f32, z: f32| {
            p.indices
                .chunks(3)
                .filter_map(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|k| p.positions[k]);
                    let side = |a: Vec3, b: Vec3| (b.x - a.x) * (z - a.z) - (b.z - a.z) * (x - a.x);
                    let (u, v, w) = (side(b, c), side(c, a), side(a, b));
                    let area = u + v + w;
                    let inside = area.abs() > 1e-9 && [u, v, w].iter().all(|s| s * area >= 0.0);
                    inside.then(|| {
                        let y = (u * a.y + v * b.y + w * c.y) / area;
                        (y, [p.uvs[t[0]][0], p.uvs[t[0]][1]])
                    })
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, colour)| colour)
        };
        let (mut red, mut white) = (0, 0);
        for ix in -40..=40 {
            for iz in -40..=40 {
                match from_above(ix as f32 * 0.02, iz as f32 * 0.02) {
                    Some([r, g]) if r > 10.0 * g => red += 1,
                    Some([r, g]) if r > 0.8 && g > 0.8 => white += 1,
                    Some(other) => panic!("variant {i}: {other:?} from above"),
                    None => {}
                }
            }
        }
        let share = white as f32 / (red + white) as f32;
        assert!((0.12..0.5).contains(&share), "variant {i}: {share} white");
    }
}

/// A part's every vertex attribute and index as exact bits.
fn part_bits(p: &Part) -> Vec<u32> {
    let mut bits = Vec::new();
    for v in p.positions.iter().chain(&p.normals) {
        bits.extend(v.to_array().map(f32::to_bits));
    }
    for uv in &p.uvs {
        bits.extend(uv.map(f32::to_bits));
    }
    for c in &p.colours {
        bits.extend(c.map(f32::to_bits));
    }
    bits.extend(p.indices.iter().map(|&i| i as u32));
    bits
}

/// Building a kind's meshes twice gives the same meshes, bit for bit: positions, normals, UVs,
/// colours and indices of every part of every variant, for every kind and LOD (Task 8 review).
/// A variant's layout comes from a seeded generator, never from a global or the clock.
#[test]
fn plant_meshes_are_deterministic() {
    let (first, second) = (every_plant_mesh(), every_plant_mesh());
    assert_eq!(first.len(), second.len());
    let mut compared = 0;
    for ((kind, lod, a), (kind_b, lod_b, b)) in first.iter().zip(&second) {
        assert_eq!((kind, lod), (kind_b, lod_b));
        assert_eq!(a.len(), b.len());
        for (v, (va, vb)) in a.iter().zip(b).enumerate() {
            let (pa, pb) = (parts(va), parts(vb));
            assert_eq!(pa.len(), pb.len(), "{kind:?} {lod:?} variant {v}");
            for ((x, fx), (y, fy)) in pa.iter().zip(&pb) {
                assert_eq!(fx, fy);
                assert_eq!(part_bits(x), part_bits(y), "{kind:?} {lod:?} variant {v}");
                compared += 1;
            }
        }
    }
    assert!(compared > 60, "{compared} parts");
}

/// Core's placement and the scatter pools agree on which variant a plant draws (core sizes
/// barrel cacti by it, ruling R9-2), and the cactus's barrel variant is the barrel: as wide as
/// it is high, where the saguaro and organ pipe are columns.
#[test]
fn core_and_pools_agree_on_the_variant() {
    use timefly_core::vegetation::kinds::{BARREL_CACTUS_VARIANT, plant_variant};
    for k in 0..20_000u32 {
        let seed = k.wrapping_mul(2_654_435_761);
        let i = crate::scatter::ScatterInstance {
            translation: Vec3::ZERO,
            scale: 1.0,
            yaw: 0.0,
            tag: crate::scene::plant_tag(
                timefly_core::region::biome::BiomeClass::HotDesert,
                timefly_core::region::biome::VegetationEra::Modern,
                seed,
            ),
        };
        assert_eq!(i.shape(PLANT_VARIANTS), plant_variant(seed), "{seed:#x}");
    }
    let aspect = |v: &PlantVariantMeshes| {
        let ps: Vec<Vec3> = parts(v)
            .iter()
            .flat_map(|(p, _)| p.positions.clone())
            .collect();
        let width = ps.iter().map(|p| p.xz().length()).fold(0.0f32, f32::max) * 2.0;
        let height = ps.iter().map(|p| p.y).fold(0.0f32, f32::max);
        width / height
    };
    let cacti = plant_meshes(PlantKind::Cactus, PlantLod::Full);
    for (v, m) in cacti.iter().enumerate() {
        let a = aspect(m);
        if v == BARREL_CACTUS_VARIANT {
            assert!(a > 0.8, "variant {v}: {a}");
        } else {
            assert!(a < 0.8, "variant {v}: {a}");
        }
    }
}

#[test]
fn railway_clearance_includes_all_tree_meshes_and_wind() {
    for (kind, lod, variants) in every_plant_mesh() {
        if kind.class() != SizeClass::Tree {
            continue;
        }
        for v in variants {
            for (part, _) in parts(&v) {
                for p in part.positions {
                    let radius = p.xz().length() + crate::plants::material::SWAY_AMPLITUDE;
                    assert!(
                        f64::from(radius) <= timefly_core::works::CROWN_SHARE,
                        "{kind:?} {lod:?} {radius}"
                    );
                }
            }
        }
    }
}

/// How high the topmost of `part`'s faces over `at` is.
fn over(part: &Part, at: bevy::math::Vec2) -> Option<f32> {
    let faces = part.indices.chunks(3).filter_map(|t| {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| part.positions[i]);
        let [ab, ac, ap] = [b.xz() - a.xz(), c.xz() - a.xz(), at - a.xz()];
        let whole = ab.perp_dot(ac);
        let [u, v] = [ap.perp_dot(ac) / whole, ab.perp_dot(ap) / whole];
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then_some(a.y + u * (b.y - a.y) + v * (c.y - a.y))
    });
    faces.reduce(f32::max)
}

#[test]
fn the_leaves_over_a_trunk_end_where_the_nests_lie() {
    use PlantKind::*;
    for kind in [
        BroadleafTree,
        VineTree,
        ButtressTree,
        ConiferTree,
        Larch,
        Acacia,
        Baobab,
        Eucalyptus,
        Mangrove,
    ] {
        for (variant, meshes) in plant_meshes(kind, PlantLod::Full).iter().enumerate() {
            let wood = Part::of(meshes.opaque.as_ref().unwrap());
            let leaves = Part::of(meshes.foliage.as_ref().unwrap());
            let top = wood.positions.iter().copied();
            let top = top.max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
            let round = (0..16).filter_map(|k| {
                let turn = std::f32::consts::TAU * k as f32 / 16.0;
                over(
                    &leaves,
                    top.xz() + 0.02 * bevy::math::Vec2::from_angle(turn),
                )
            });
            let ends: Vec<f32> = round.collect();
            let mean = ends.iter().sum::<f32>() / ends.len() as f32;
            assert!(
                (mean - LEAVES_END).abs() < 0.07,
                "{kind:?} {variant}: {mean}"
            );
        }
    }
}

/// What climbs a tree, nests in it or hangs from it holds the wood that is drawn.
#[test]
fn the_wood_to_climb_is_where_the_tree_is_drawn() {
    for kind in [PlantKind::BroadleafTree, PlantKind::VineTree] {
        for variant in 0..PLANT_VARIANTS {
            let wood = climb(kind, variant).unwrap();
            let tree = plant_meshes(kind, PlantLod::Full).swap_remove(variant);
            let points = Part::of(&tree.opaque.unwrap()).positions;
            let on = |middle: Vec3, radius: f32| {
                let off = points.iter().map(|p| (p.distance(middle) - radius).abs());
                off.filter(|off| *off < 1e-3).count()
            };
            // The lowest ring flares.
            for (middle, radius) in &wood.trunk[1..] {
                let found = on(*middle, *radius);
                assert!(found >= 7, "{kind:?} {variant}: {found} at {middle}");
            }
            for limb in &wood.limbs {
                assert!(on(limb.wood[2], limb.radius[1]) >= 5, "{kind:?} {variant}");
            }
        }
    }
}
