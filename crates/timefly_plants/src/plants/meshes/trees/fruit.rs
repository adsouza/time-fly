//! Fruit trees, each hung with its fruit ([`timefly_core::vegetation::fruit_trees`]): a broadleaf's
//! trunk and leafy crown in the tree's own proportions, and small solid fruit painted in their own
//! colours. They are larger than life, to be told apart from the wing. The low mesh keeps the
//! crown alone.

use super::super::cacti;
use super::super::round::Round;
use super::*;
use crate::plants::material::LEAF_GROVE;
use crate::plants::material::LEAF_ORCHARD;
use crate::plants::material::LEAF_PERSIMMON;

/// The most triangles of a fruit tree seen from close by: more than another tree's, so that its
/// fruit is round.
pub const FRUIT_TREE_TRIANGLES: usize = 940;

/// Where a tree carries its fruit.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum On {
    /// On the outside of its leaves.
    Leaves,
    /// At the ends of its bare twigs.
    Twigs,
    /// Straight out of its trunk and the first of its limbs.
    Trunk,
    /// Under its limbs, inside the crown.
    Boughs,
    /// Packed round the top of its stem.
    Stem,
}

/// A fruit's outline.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Shape {
    Round,
    /// Knobbly all over.
    Spiky,
    /// Narrow at the stalk.
    Pear,
}

/// A tree's fruit, in shares of its height.
#[derive(Copy, Clone, Debug)]
struct Fruit {
    shape: Shape,
    /// How many hang on it, and half their width.
    count: usize,
    half: f32,
    /// Half their length over half their width.
    long: f32,
    /// Their colour (linear), and that of the ones that the sun has caught.
    colours: [[f32; 3]; 2],
}

impl Fruit {
    const fn round(count: usize, half: f32, long: f32, colours: [[f32; 3]; 2]) -> Fruit {
        Fruit {
            shape: Shape::Round,
            count,
            half,
            long,
            colours,
        }
    }
}

/// How a fruit tree is built.
struct Bearing {
    crowns: [Crown; 3],
    /// Its leaves' tone (`LEAF_*` in the plants' material).
    leaves: f32,
    /// The leaf cards on each of its limbs, and their size.
    cards: (usize, f32),
    on: On,
    /// Of ten fruit, how many have split over their seeds.
    split: usize,
    /// A kind of fruit to each variant.
    fruit: [Fruit; 3],
}

/// What most of them have.
const PLAIN: Bearing = Bearing {
    crowns: BROADLEAF_CROWNS,
    leaves: LEAF_CANOPY,
    cards: (BROADLEAF_CARDS, BROADLEAF_CARD),
    on: On::Leaves,
    split: 0,
    fruit: [ORANGE; 3],
};

const ORANGE: Fruit = Fruit::round(26, 0.029, 1.0, [[0.95, 0.2, 0.004], [0.98, 0.27, 0.008]]);
const LEMON: Fruit = Fruit::round(26, 0.023, 1.4, [[0.95, 0.7, 0.03], [0.98, 0.8, 0.07]]);

/// Two orange trees and a lemon: round, almost to the ground.
const CITRUS: Bearing = Bearing {
    crowns: [
        (0.13, 0.46, 0.44, 0.5, 0.0, 6),
        (0.15, 0.47, 0.41, 0.51, 0.0, 6),
        (0.12, 0.46, 0.46, 0.48, 0.04, 6),
    ],
    leaves: LEAF_GROVE,
    fruit: [ORANGE, ORANGE, LEMON],
    ..PLAIN
};

/// Pomegranates, scarlet where they are ripe.
const POMEGRANATE: Fruit = Fruit::round(17, 0.038, 1.0, [[0.6, 0.02, 0.02], [0.75, 0.07, 0.03]]);
/// The pith and the seeds of one that has split.
const PITH: [f32; 3] = [0.85, 0.66, 0.36];
const SEEDS: [f32; 3] = [0.4, 0.0, 0.03];
const POMEGRANATES: Bearing = Bearing {
    crowns: [
        (0.2, 0.55, 0.38, 0.4, 0.0, 5),
        (0.22, 0.56, 0.34, 0.42, 0.0, 5),
        (0.18, 0.54, 0.42, 0.38, 0.06, 5),
    ],
    leaves: LEAF_ORCHARD,
    split: 3,
    fruit: [POMEGRANATE; 3],
    ..PLAIN
};

const PERSIMMON: Fruit = Fruit::round(26, 0.031, 0.82, [[0.95, 0.15, 0.006], [0.97, 0.22, 0.01]]);
const PERSIMMONS: Bearing = Bearing {
    crowns: [
        (0.3, 0.64, 0.38, 0.32, 0.0, 5),
        (0.33, 0.65, 0.33, 0.34, 0.0, 5),
        (0.28, 0.63, 0.42, 0.3, 0.05, 5),
    ],
    leaves: LEAF_PERSIMMON,
    cards: (3, 0.45),
    on: On::Twigs,
    fruit: [PERSIMMON; 3],
    ..PLAIN
};

/// Cacao's ribbed pods: red, yellow, and orange turning.
const fn pods(colours: [[f32; 3]; 2]) -> Fruit {
    Fruit::round(18, 0.021, 2.0, colours)
}
const RED_POD: [f32; 3] = [0.5, 0.045, 0.02];
const YELLOW_POD: [f32; 3] = [0.85, 0.5, 0.02];
const ORANGE_POD: [f32; 3] = [0.8, 0.2, 0.015];
const CACAO: Bearing = Bearing {
    crowns: [
        (0.36, 0.68, 0.4, 0.27, 0.0, 6),
        (0.4, 0.7, 0.36, 0.27, 0.0, 6),
        (0.34, 0.67, 0.44, 0.26, 0.05, 6),
    ],
    leaves: LEAF_GROVE,
    on: On::Trunk,
    fruit: [
        pods([RED_POD, ORANGE_POD]),
        pods([YELLOW_POD, ORANGE_POD]),
        pods([YELLOW_POD, RED_POD]),
    ],
    ..PLAIN
};

/// Jackfruit, the largest fruit that grows on a tree.
const JACKFRUIT: Fruit = Fruit {
    shape: Shape::Spiky,
    ..Fruit::round(11, 0.024, 1.55, [[0.17, 0.23, 0.02], [0.3, 0.29, 0.03]])
};
const JACKFRUITS: Bearing = Bearing {
    crowns: [
        (0.38, 0.68, 0.34, 0.3, 0.0, 6),
        (0.42, 0.7, 0.3, 0.3, 0.0, 6),
        (0.36, 0.67, 0.37, 0.29, 0.03, 6),
    ],
    leaves: LEAF_GROVE,
    on: On::Trunk,
    fruit: [JACKFRUIT; 3],
    ..PLAIN
};
const DURIAN: Fruit = Fruit {
    shape: Shape::Spiky,
    ..Fruit::round(10, 0.024, 1.2, [[0.3, 0.31, 0.04], [0.42, 0.36, 0.06]])
};
const DURIANS: Bearing = Bearing {
    crowns: [
        (0.46, 0.7, 0.26, 0.28, 0.0, 6),
        (0.5, 0.72, 0.23, 0.27, 0.0, 6),
        (0.44, 0.69, 0.29, 0.29, 0.03, 6),
    ],
    leaves: LEAF_GROVE,
    on: On::Boughs,
    fruit: [DURIAN; 3],
    ..PLAIN
};

const fn apples(colours: [[f32; 3]; 2]) -> Fruit {
    Fruit::round(26, 0.027, 0.95, colours)
}
/// Red apples, green ones, and red and gold.
const APPLES: Bearing = Bearing {
    crowns: [
        (0.26, 0.6, 0.42, 0.36, 0.0, 5),
        (0.28, 0.61, 0.38, 0.37, 0.0, 5),
        (0.24, 0.59, 0.46, 0.34, 0.05, 5),
    ],
    leaves: LEAF_ORCHARD,
    fruit: [
        apples([[0.62, 0.02, 0.02], [0.75, 0.06, 0.03]]),
        apples([[0.42, 0.55, 0.05], [0.55, 0.62, 0.08]]),
        apples([[0.7, 0.05, 0.02], [0.85, 0.45, 0.04]]),
    ],
    ..PLAIN
};
const fn pears(colours: [[f32; 3]; 2]) -> Fruit {
    Fruit {
        shape: Shape::Pear,
        ..Fruit::round(15, 0.028, 1.55, colours)
    }
}
/// A pear grows taller and narrower than an apple.
const PEARS: Bearing = Bearing {
    crowns: [
        (0.28, 0.62, 0.3, 0.38, 0.0, 5),
        (0.3, 0.63, 0.27, 0.38, 0.0, 5),
        (0.27, 0.62, 0.33, 0.37, 0.03, 5),
    ],
    leaves: LEAF_ORCHARD,
    fruit: [
        pears([[0.6, 0.55, 0.05], [0.75, 0.6, 0.06]]),
        pears([[0.42, 0.5, 0.06], [0.6, 0.42, 0.06]]),
        pears([[0.7, 0.52, 0.05], [0.75, 0.24, 0.05]]),
    ],
    ..PLAIN
};
const PEACH: Fruit = Fruit::round(26, 0.029, 0.95, [[0.95, 0.38, 0.12], [0.85, 0.13, 0.06]]);
/// A peach is pruned to an open vase.
const PEACHES: Bearing = Bearing {
    crowns: [
        (0.2, 0.6, 0.46, 0.32, 0.0, 5),
        (0.22, 0.61, 0.43, 0.33, 0.0, 5),
        (0.18, 0.59, 0.5, 0.31, 0.04, 5),
    ],
    leaves: LEAF_ORCHARD,
    fruit: [PEACH; 3],
    ..PLAIN
};

const fn mangoes(colours: [[f32; 3]; 2]) -> Fruit {
    Fruit::round(26, 0.022, 1.35, colours)
}
const MANGOES: Bearing = Bearing {
    crowns: [
        (0.26, 0.6, 0.46, 0.36, 0.0, 6),
        (0.3, 0.62, 0.42, 0.35, 0.0, 6),
        (0.25, 0.59, 0.5, 0.35, 0.0, 6),
    ],
    leaves: LEAF_GROVE,
    fruit: [
        mangoes([[0.95, 0.42, 0.02], [0.85, 0.12, 0.03]]),
        mangoes([[0.95, 0.55, 0.03], [0.9, 0.35, 0.02]]),
        mangoes([[0.4, 0.45, 0.04], [0.85, 0.16, 0.04]]),
    ],
    ..PLAIN
};
const PAPAYA: Fruit = Fruit::round(20, 0.034, 1.45, [[0.2, 0.36, 0.04], [0.92, 0.42, 0.02]]);
const PAPAYAS: Bearing = Bearing {
    crowns: [
        (0.78, 0.88, 0.26, 0.1, 0.0, 7),
        (0.8, 0.89, 0.23, 0.09, 0.0, 7),
        (0.76, 0.87, 0.29, 0.1, 0.03, 7),
    ],
    leaves: LEAF_ORCHARD,
    cards: (5, 0.8),
    on: On::Stem,
    fruit: [PAPAYA; 3],
    ..PLAIN
};

/// How `kind` is built, if it is a tree in fruit.
fn bearing(kind: PlantKind) -> Option<&'static Bearing> {
    Some(match kind {
        PlantKind::Citrus => &CITRUS,
        PlantKind::Pomegranate => &POMEGRANATES,
        PlantKind::Persimmon => &PERSIMMONS,
        PlantKind::Cacao => &CACAO,
        PlantKind::Jackfruit => &JACKFRUITS,
        PlantKind::Durian => &DURIANS,
        PlantKind::Apple => &APPLES,
        PlantKind::Pear => &PEARS,
        PlantKind::Peach => &PEACHES,
        PlantKind::Mango => &MANGOES,
        PlantKind::Papaya => &PAPAYAS,
        _ => return None,
    })
}

pub(super) fn crowns(kind: PlantKind) -> Option<[Crown; 3]> {
    bearing(kind).map(|b| b.crowns)
}

/// The tone of a fruit tree's leaves.
pub(in crate::plants) fn leaves(kind: PlantKind) -> Option<f32> {
    if kind == PlantKind::DragonFruit {
        return Some(LEAF_ORCHARD);
    }
    bearing(kind).map(|b| b.leaves)
}

/// The leaf cards on a limb of any broadleaf, and their size.
pub(super) fn cards(kind: PlantKind) -> (usize, f32) {
    bearing(kind).map_or((BROADLEAF_CARDS, BROADLEAF_CARD), |b| b.cards)
}

/// Every variant of a fruit tree at `lod`.
pub(in super::super) fn builds(kind: PlantKind, lod: PlantLod) -> Vec<PlantVariantMeshes> {
    let own: Option<fn(usize, PlantLod) -> PlantVariantMeshes> = match kind {
        PlantKind::PricklyPear => Some(cacti::prickly_pear),
        PlantKind::DragonFruit => Some(cacti::dragon_fruit),
        PlantKind::DatePalm => Some(date_palm),
        _ => None,
    };
    if let Some(build) = own {
        return (0..super::super::PLANT_VARIANTS)
            .map(|v| build(v, lod))
            .collect();
    }
    (0..super::super::PLANT_VARIANTS)
        .map(|v| broadleaf_canopy(kind, v, lod))
        .collect()
}

/// A fruit's sway: that of the leaves about it.
fn sway(p: Vec3) -> f32 {
    0.1 + BROADLEAF_SWAY * p.y.clamp(0.0, 1.0)
}

/// A pear's outline from close by: the way down it (-1 to 1), and its share of the half width.
const PEAR: [(f32, f32); 11] = [
    (-1.05, 0.0),
    (-1.0, 0.2),
    (-0.82, 0.36),
    (-0.6, 0.47),
    (-0.32, 0.62),
    (-0.04, 0.87),
    (0.2, 1.09),
    (0.42, 1.16),
    (0.66, 1.05),
    (0.88, 0.74),
    (1.06, 0.0),
];
/// How much larger the round fruit are than the coarse ones that they hide.
const ROUNDED: f32 = 1.07;

/// The same fruit from close by.
fn hang_round(b: &mut PlantBuilder, at: Vec3, fruit: &Fruit, colour: [f32; 3]) {
    let long = fruit.half * fruit.long;
    let round = |size: f32| Round {
        middle: at - Vec3::Y * long,
        axis: Vec3::NEG_Y,
        long: long * size,
        half: fruit.half * size,
    };
    b.close_up(|b| match fruit.shape {
        Shape::Round => {
            b.paint(colour);
            round(ROUNDED).oval(b, sway);
        }
        Shape::Pear => {
            b.paint(colour);
            round(1.0).lathe(b, &PEAR, sway);
        }
        Shape::Spiky => {
            // Dark between the spikes.
            b.paint(colour.map(|c| c * 0.62));
            round(1.2).oval(b, sway);
            b.paint(colour.map(|c| c * 1.1));
            round(1.2).spikes(b, (90, 0.17, 0.17), sway);
        }
    });
}

/// One fruit hanging down from `at`, `plain` where it is seen from further off.
fn hang_one(b: &mut PlantBuilder, at: Vec3, fruit: &Fruit, colour: [f32; 3], plain: bool) {
    // Each ring's way down the fruit and its share of the half width; then the sides.
    let (rings, sides): (&[(f32, f32)], usize) = match (fruit.shape, plain) {
        (_, true) => (&[(0.0, 0.0), (0.5, 1.12), (1.0, 0.0)], 4),
        (Shape::Round, _) => (&[(0.0, 0.0), (0.24, 0.87), (0.76, 0.87), (1.0, 0.0)], 5),
        (Shape::Spiky, _) => (
            &[
                (0.0, 0.0),
                (0.2, 0.74),
                (0.5, 0.98),
                (0.8, 0.74),
                (1.0, 0.0),
            ],
            6,
        ),
        (Shape::Pear, _) => (
            &[
                (0.0, 0.12),
                (0.32, 0.5),
                (0.66, 1.08),
                (0.9, 0.74),
                (1.0, 0.0),
            ],
            5,
        ),
    };
    if !plain {
        hang_round(b, at, fruit, colour);
    }
    let length = 2.0 * fruit.half * fruit.long;
    b.paint(colour);
    b.tube(
        PlantPart::Painted,
        &Tube::along(
            rings
                .iter()
                .map(|r| at - Vec3::Y * (length * r.0))
                .collect(),
            rings.iter().map(|r| fruit.half * r.1).collect(),
            sides,
            sway,
        ),
        |ring, side| {
            if !plain && fruit.shape == Shape::Spiky && (ring + side) % 2 == 0 {
                1.28
            } else {
                1.0
            }
        },
    );
}

/// A fruit split open on its side toward `out`: its pith, and the seeds within.
fn split(b: &mut PlantBuilder, at: Vec3, out: Vec3, fruit: &Fruit) {
    let out = Vec3::new(out.x, 0.0, out.z).normalize_or(Vec3::X);
    for (off, size, colour) in [(0.42, 0.8, PITH), (0.72, 0.58, SEEDS)] {
        let inner = Fruit {
            half: fruit.half * size,
            ..*fruit
        };
        let drop = fruit.half * fruit.long * (1.0 - size);
        let at = at + out * (fruit.half * off) - Vec3::Y * drop;
        hang_one(b, at, &inner, colour, false);
    }
}

/// Places on the outside of the leaves, where a fruit shows: each on the face of a leaf card, as
/// [`broadleaf_canopy`] scatters them, `thinned` keeping to those of the middle LOD. Each with the
/// way it faces.
fn on_leaves(
    l: &Broadleaf,
    v: usize,
    (cards, size): (usize, f32),
    thinned: bool,
) -> Vec<(Vec3, Vec3)> {
    let mut rng = Rng::new(PlantKind::BroadleafTree, v + 16);
    let mut all = Vec::new();
    for (k, lobe) in l.lobes.iter().enumerate() {
        for c in 0..cards {
            let (centre, facing, half, _) = leaf_sample(&mut rng, *lobe, size);
            let out = (centre - lobe.centre).normalize_or(Vec3::Y);
            let face = if facing.dot(out) < 0.0 {
                -facing
            } else {
                facing
            };
            if thinned && !(k * cards + c).is_multiple_of(4) {
                continue;
            }
            let side = face.cross(Vec3::Y).normalize_or(Vec3::X);
            for off in [-0.3, 0.3] {
                let at = centre + face * (0.12 * half) + side * (off * half);
                let hidden = |o: &Lobe| o.centre.distance(at + face * 0.05) < 0.8 * o.radius;
                if at.y > 0.12 && !l.lobes.iter().any(hidden) {
                    all.push((at, face));
                }
            }
        }
    }
    all
}

/// Where the `n`th fruit hangs, and which way it faces.
fn socket(
    l: &Broadleaf,
    bearing: &Bearing,
    fruit: &Fruit,
    (n, leaves): (usize, &[(Vec3, Vec3)]),
    rng: &mut Rng,
) -> (Vec3, Vec3) {
    let lobe = l.lobes[n % l.lobes.len()];
    let round = heading(2.4 * n as f32 + rng.range(-0.3, 0.3));
    match bearing.on {
        On::Leaves | On::Twigs => leaves[n * leaves.len() / fruit.count],
        On::Trunk if n % 3 < 2 => {
            let share = rng.range(0.22, 0.98);
            let bow = l.bow_dir * (l.bow * l.trunk_top.y * (PI * share).sin());
            let r = l.base_r * (1.0 - 0.45 * share) + 0.8 * fruit.half;
            let foot = Vec3::Y * (2.1 * fruit.half * fruit.long);
            ((l.trunk_top * share + bow).max(foot) + round * r, round)
        }
        On::Trunk => {
            let k = n % l.forks.len();
            let along = rng.range(0.25, 0.7);
            let under = Vec3::Y * BROADLEAF_LIMB_R.0;
            (
                l.forks[k].lerp(l.lobes[k].centre, along) - under + round * 0.01,
                round,
            )
        }
        On::Boughs => {
            let k = n % l.forks.len();
            let at = l.forks[k].lerp(lobe.centre, rng.range(0.35, 0.95));
            (at - Vec3::Y * (0.12 * lobe.radius), round)
        }
        On::Stem => {
            // Ring over ring, the ripest lowest.
            let row = (n / 5) as f32;
            let r = l.base_r * 0.6 + fruit.half * (1.15 - 0.12 * row);
            let row = row + rng.range(-0.2, 0.2);
            let y = l.trunk_top.y - 0.005 - row * 1.45 * fruit.half * fruit.long;
            let round = heading(TAU * (n % 5) as f32 / 5.0 + 0.63 * row);
            (l.trunk_top * (y / l.trunk_top.y) + round * r, round)
        }
    }
}

/// Hangs `kind`'s fruit on the tree laid out as `l`: in the middle LOD every second one, larger
/// and plainer.
pub(super) fn hang(
    b: &mut PlantBuilder,
    l: &Broadleaf,
    (kind, v): (PlantKind, usize),
    lod: PlantLod,
) {
    let Some(bearing) = bearing(kind) else {
        return;
    };
    let mid = lod == PlantLod::Mid;
    let mut rng = Rng::new(kind, v + 32);
    let leaves = if bearing.on == On::Twigs {
        let tips = (0..bearing.fruit[v].count).map(|n| {
            let lobe = l.lobes[n % l.lobes.len()];
            let d = (rng.direction() + Vec3::Y * 0.2).normalize_or(Vec3::Y);
            (
                lobe.centre,
                lobe.centre + d * (lobe.radius * rng.range(0.6, 1.0)),
            )
        });
        let tips: Vec<_> = tips.collect();
        for (from, to) in tips.iter().filter(|_| !mid) {
            let twig = Tube::along(
                vec![*from, *to],
                vec![0.006, 0.002],
                3,
                bark_sway(BROADLEAF_SWAY),
            );
            b.tube(PlantPart::Bark, &twig, |_, _| 1.0);
        }
        tips.iter().map(|(from, to)| (*to, *to - *from)).collect()
    } else {
        on_leaves(l, v, bearing.cards, mid)
    };
    let whole = &bearing.fruit[v];
    let fruit = Fruit {
        half: whole.half * if mid { 1.35 } else { 1.0 },
        ..*whole
    };
    for n in 0..fruit.count {
        let (at, out) = socket(l, bearing, &fruit, (n, &leaves), &mut rng);
        let colour = fruit.colours[usize::from(rng.unit() < 0.4)];
        if mid && n % 2 == 1 {
            continue;
        }
        hang_one(b, at, &fruit, colour, mid);
        if !mid && n % 10 < bearing.split {
            split(b, at, out, &fruit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(mesh: &Mesh) -> Vec<Vec3> {
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let places = places.as_float3().unwrap();
        places.iter().map(|p| Vec3::from(*p)).collect()
    }

    /// Both are drawn close by, so a corner of the coarse fruit would show.
    #[test]
    fn the_round_fruit_hides_the_coarse_one() {
        for fruit in [ORANGE, LEMON, PERSIMMON, CACAO.fruit[0], PEARS.fruit[0]] {
            let mut b = PlantBuilder::new(Normals::AsGiven);
            hang_one(&mut b, Vec3::Y, &fruit, [0.5; 3], false);
            let meshes = b.finish();
            // The round one's outline: each ring's height, and how far in its flat sides lie.
            let mut outline: Vec<(f32, f32)> = places(&meshes.close.unwrap())
                .iter()
                .map(|p| (p.y, p.xz().length() * (PI / 12.0).cos()))
                .collect();
            outline.sort_by(|a, b| a.0.total_cmp(&b.0));
            for p in places(&meshes.opaque.unwrap()) {
                let above = outline.iter().find(|o| o.0 >= p.y).unwrap();
                let below = outline.iter().rev().find(|o| o.0 <= p.y).unwrap();
                let share = (p.y - below.0) / (above.0 - below.0).max(1e-6);
                let out = below.1 + (above.1 - below.1) * share;
                assert!(p.xz().length() <= out, "{fruit:?}: {p} past {out}");
            }
        }
    }
}
