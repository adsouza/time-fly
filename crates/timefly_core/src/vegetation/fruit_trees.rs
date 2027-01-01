//! Fruit trees as plants: those of the orchards' rows ([`crate::landuse::orchards`]), and the ones
//! that stand singly in towns' yards or among the wild trees.
//!
//! Every one is shown in fruit: the game has no seasons.

use super::kinds::PlantKind;
use super::mix::MixEntry;
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::landuse::orchards::{FRUIT, FruitTree, Scattered};
use crate::ranges::any;

/// The plant a fruit tree is.
pub fn kind(tree: FruitTree) -> PlantKind {
    match tree {
        FruitTree::Citrus => PlantKind::Citrus,
        FruitTree::Pomegranate => PlantKind::Pomegranate,
        FruitTree::Persimmon => PlantKind::Persimmon,
        FruitTree::Cacao => PlantKind::Cacao,
        FruitTree::PricklyPear => PlantKind::PricklyPear,
        FruitTree::DragonFruit => PlantKind::DragonFruit,
        FruitTree::Date => PlantKind::DatePalm,
        FruitTree::Jackfruit => PlantKind::Jackfruit,
        FruitTree::Durian => PlantKind::Durian,
        FruitTree::Apple => PlantKind::Apple,
        FruitTree::Pear => PlantKind::Pear,
        FruitTree::Peach => PlantKind::Peach,
        FruitTree::Mango => PlantKind::Mango,
        FruitTree::Papaya => PlantKind::Papaya,
    }
}

/// The heights (m) it is grown or stands to.
pub fn height_m(tree: FruitTree) -> [f32; 2] {
    match tree {
        FruitTree::Citrus => [3.6, 5.2],
        FruitTree::Pomegranate => [3.0, 4.6],
        FruitTree::Persimmon => [4.5, 7.5],
        FruitTree::Cacao => [4.5, 7.0],
        FruitTree::PricklyPear => [1.4, 3.2],
        FruitTree::DragonFruit => [1.8, 2.3],
        FruitTree::Date => [8.0, 16.0],
        FruitTree::Jackfruit => [8.0, 14.0],
        FruitTree::Durian => [11.0, 20.0],
        FruitTree::Apple => [3.6, 5.4],
        FruitTree::Pear => [4.2, 6.4],
        FruitTree::Peach => [3.2, 4.6],
        FruitTree::Mango => [7.0, 13.0],
        FruitTree::Papaya => [3.2, 6.0],
    }
}

/// A fruit tree's trunk, as [`super::kinds::trunk_shares`] gives it, for its mesh `v`.
pub(super) fn trunk(k: PlantKind, v: usize) -> Option<(f32, f32)> {
    Some(match k {
        PlantKind::Citrus => (0.045, [0.17, 0.19, 0.15][v]),
        PlantKind::Pomegranate => (0.045, [0.2, 0.22, 0.18][v]),
        PlantKind::Persimmon => (0.042, [0.3, 0.33, 0.28][v]),
        PlantKind::Cacao => (0.042, [0.36, 0.4, 0.34][v]),
        PlantKind::DragonFruit => (0.045, 0.6),
        PlantKind::DatePalm => (0.045, [0.62, 0.68, 0.56][v]),
        PlantKind::Jackfruit => (0.042, [0.38, 0.42, 0.36][v]),
        PlantKind::Durian => (0.036, [0.46, 0.5, 0.44][v]),
        PlantKind::Apple => (0.045, [0.26, 0.28, 0.24][v]),
        PlantKind::Pear => (0.042, [0.28, 0.3, 0.27][v]),
        PlantKind::Peach => (0.045, [0.2, 0.22, 0.18][v]),
        PlantKind::Mango => (0.045, [0.26, 0.3, 0.25][v]),
        PlantKind::Papaya => (0.034, [0.78, 0.8, 0.76][v]),
        _ => return None,
    })
}

/// Whether `tree` stands in the place of a plant of the mix of this kind.
fn stands_for(tree: FruitTree, k: PlantKind) -> bool {
    match tree {
        FruitTree::PricklyPear => matches!(k, PlantKind::Cactus | PlantKind::Shrub),
        FruitTree::Date => k == PlantKind::Palm,
        _ => k == PlantKind::BroadleafTree,
    }
}

/// Whether `kind` is one of these, whose height is its own and not the woods' round it.
pub fn grown_for_fruit(k: PlantKind) -> bool {
    FruitTree::ALL.into_iter().any(|t| kind(t) == k)
}

/// The plant of the mix's `entry` at `dir`, or the fruit tree that stands there instead, `roll`
/// (0 to 1) deciding. `town`: it stands in a town's yard or cemetery.
pub fn scattered(entry: MixEntry, age: YearsBp, dir: RenderDir, town: bool, roll: f32) -> MixEntry {
    let mut from = 0.0;
    let mut place = None;
    let here = |s: &&Scattered| s.in_towns == town && stands_for(s.tree, entry.kind);
    for s in FRUIT.scattered.iter().filter(here) {
        let (lat, lon) = *place.get_or_insert_with(|| geo_to_latlon(render_to_geo(dir)));
        if !any(&s.areas, age, lat, lon) {
            continue;
        }
        if (from..from + s.share).contains(&roll) {
            return MixEntry {
                kind: kind(s.tree),
                height_m: height_m(s.tree),
                ..entry
            };
        }
        from += s.share;
    }
    entry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    /// The share of the plants of the mix's kind `of` that are `found` instead.
    fn share(of: PlantKind, found: PlantKind, year: i32, at: (f64, f64), town: bool) -> f32 {
        let entry = MixEntry {
            kind: of,
            share: 1.0,
            height_m: [10.0, 25.0],
        };
        let dir = geo_to_render(latlon_to_geo(at.0, at.1));
        let there = (0..200).filter(|&k| {
            let roll = (k as f32 + 0.5) / 200.0;
            scattered(entry, YearsBp::of_year(year), dir, town, roll).kind == found
        });
        there.count() as f32 / 200.0
    }

    /// The scattered trees of one place leave the cherries and jacarandas their end of the roll.
    #[test]
    fn a_place_has_other_trees_besides_those_with_fruit() {
        for town in [false, true] {
            for lat in (-50..=60).step_by(2) {
                for lon in (-178..180).step_by(3) {
                    let (lat, lon) = (f64::from(lat), f64::from(lon));
                    let age = YearsBp::of_year(1991);
                    let here = FRUIT.scattered.iter().filter(|s| {
                        s.in_towns == town
                            && stands_for(s.tree, PlantKind::BroadleafTree)
                            && any(&s.areas, age, lat, lon)
                    });
                    let shares: f32 = here.map(|s| s.share).sum();
                    assert!(shares <= 0.6, "{shares} at {lat}, {lon}");
                }
            }
        }
    }

    #[test]
    fn citrus_stands_in_the_yards_of_the_mediterranean() {
        let share = |year, lat, lon, town| {
            let tree = PlantKind::BroadleafTree;
            share(tree, PlantKind::Citrus, year, (lat, lon), town)
        };
        // Seville since the caliphs, in its yards and not on its hills.
        assert_eq!(share(500, 37.39, -5.99, true), 0.0);
        assert!((share(1526, 37.39, -5.99, true) - 0.25).abs() < 0.01);
        assert_eq!(share(1526, 37.39, -5.99, false), 0.0);
        assert_eq!(share(1991, 51.5, 0.0, true), 0.0);
    }

    #[test]
    fn wild_fruit_grows_among_what_it_grew_among() {
        use PlantKind::*;
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        // Cacao along the upper Amazon.
        assert!(near(
            share(BroadleafTree, Cacao, -7000, (-4.0, -73.0), false),
            0.04
        ));
        assert_eq!(share(BroadleafTree, Cacao, 1991, (-4.0, -45.0), false), 0.0);
        // Prickly pears among Mexico's cacti and shrubs, and in Sicily since the Spanish.
        assert!(near(
            share(Cactus, PricklyPear, -7000, (22.0, -101.0), false),
            0.3
        ));
        assert!(near(
            share(Shrub, PricklyPear, 1776, (37.5, 14.0), false),
            0.08
        ));
        assert_eq!(share(Shrub, PricklyPear, 1000, (37.5, 14.0), false), 0.0);
        assert_eq!(
            share(BroadleafTree, PricklyPear, 1776, (37.5, 14.0), false),
            0.0
        );
        // The palms of the Sahara are date palms, and those of Brazil are not.
        assert_eq!(share(Palm, DatePalm, 1000, (33.0, 6.0), false), 1.0);
        assert_eq!(share(Palm, DatePalm, 1000, (-10.0, -50.0), false), 0.0);
    }
}
