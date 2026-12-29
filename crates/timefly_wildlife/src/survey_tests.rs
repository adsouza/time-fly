use super::*;
use crate::test_support::Bank;
use crate::{Land, model_index};
use std::sync::Arc;
use timefly_core::deep_time::YearsBp;
use timefly_core::fauna::{Creature, modern::Animal, sightings::Sight};
use timefly_core::region::biome::BiomeClass;
use timefly_core::vegetation::kinds::PlantKind;

/// Level dry ground at `age` (the bank fixture with its water drawn down).
fn ground(age: YearsBp) -> Bank {
    let mut v = crate::test_support::bank(120., 0., false);
    let g = Arc::get_mut(&mut v.grid).unwrap();
    g.spec.snapshot = age;
    for f in [&mut g.inner, &mut g.apron] {
        f.water_level_m_mut().fill(56.);
    }
    v
}

fn shrub(x: f64, z: f64, height_m: f32, seed: u32) -> Plant {
    Plant {
        kind: PlantKind::Shrub,
        local_m: DVec3::new(x, 120., z),
        height_m,
        yaw: 0.3,
        seed,
        biome: BiomeClass::MonsoonSavanna,
        era: timefly_core::region::biome::VegetationEra::Modern,
    }
}

fn survey<'a>(view: &'a Land<'a>, plants: &'a [Plant]) -> Survey<'a> {
    Survey {
        habitat: herds::Habitat {
            view,
            centre: bevy_math::DVec2::ZERO,
            forest: &[],
            trees: &[],
            cleared: &|_, _| false,
        },
        half: 30.,
        seed: 7,
        plants,
        field: None,
        marked: None,
        colony: None,
        haulout: Vec::new(),
        penned: Vec::new(),
        survey_shores: false,
    }
}

#[test]
fn a_tile_with_nothing_to_anchor_stays_empty() {
    let bank = ground(YearsBp(0.));
    let v = bank.land();
    assert!(decide(&survey(&v, &[])).is_empty());
}

#[test]
fn a_marked_animal_waits_at_its_spot_and_fills_the_tile() {
    let bank = ground(YearsBp(0.));
    let v = bank.land();
    let plants = [shrub(5., 5., 1.0, 11), shrub(-6., 2., 1.5, 12)];
    let rhino = Creature::Living(Animal::Rhino);
    let at = DVec3::new(3., 120., 4.);
    let mut s = survey(&v, &plants);
    s.marked = Some(Sighting {
        sight: Sight::Land(rhino),
        at,
        yaw: 0.5,
    });
    let out = decide(&s);
    let kind = model_index(rhino);
    assert_eq!(
        out[0],
        Placement::Whole {
            kind,
            at,
            yaw: 0.5,
            scale: animal_scale(kind),
            seed: 7,
        }
    );
    // The mark fills the tile: no encounter is anchored at its shrubs as well.
    assert!(out.iter().all(|p| match *p {
        Placement::Whole { seed, .. } | Placement::Dipped { seed, .. } => seed != 11 && seed != 12,
    }));
}

#[test]
fn horses_stand_only_where_their_herd_is_marked() {
    let mut bank = ground(YearsBp(0.));
    let g = Arc::get_mut(&mut bank.grid).unwrap();
    g.spec.center = timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(65.6, -19.4));
    for f in [&mut g.inner, &mut g.apron] {
        for e in f.ecology_mut() {
            e[timefly_core::region::grid::ECOLOGY_CONTINENT] =
                timefly_core::vegetation::continent::Continent::Eurasia as u8;
        }
    }
    let v = bank.land();
    let horse = |out: &[Placement]| {
        out.iter()
            .filter(|p| matches!(p, Placement::Whole { kind, .. } if horses::is_horse(*kind)))
            .count()
    };
    let shrub_there = |seed| Plant {
        biome: BiomeClass::Tundra,
        ..shrub(5., 5., 1., seed)
    };
    let picked = (0..200).filter(|&s| encounter(&v, &shrub_there(s)).0 == Some(horses::HORSE));
    assert!(picked.count() > 5, "no shrub would have had a horse");
    for seed in 0..200 {
        assert_eq!(horse(&decide(&survey(&v, &[shrub_there(seed)]))), 0);
    }
    let mut s = survey(&v, &[]);
    s.marked = Some(Sighting {
        sight: Sight::Land(Creature::Living(Animal::IcelandicHorse)),
        at: DVec3::new(3., 120., 4.),
        yaw: 0.5,
    });
    // One is placed: its herd sets out from there.
    assert_eq!(horse(&decide(&s)), 1);
}

#[test]
fn a_colony_tile_always_has_its_penguins() {
    let bank = ground(YearsBp(0.));
    let v = bank.land();
    let spot = DVec3::new(-2., 120., 1.);
    let mut s = survey(&v, &[]);
    s.colony = Some(spot);
    s.survey_shores = true;
    let out = decide(&s);
    let penguin = modern::BASE + Animal::Penguin as usize;
    assert!(matches!(out[0], Placement::Whole { kind, at, .. } if kind == penguin && at == spot));
    assert!(out.iter().all(|p| match *p {
        Placement::Whole { at, .. } | Placement::Dipped { at, .. } =>
            (at.x.abs()).max(at.z.abs()) < 30.,
    }));
}

#[test]
fn a_penned_herd_has_its_tile_to_itself() {
    use timefly_core::fauna::cenozoic::Species;
    let bank = ground(YearsBp(0.));
    let v = bank.land();
    let plants = [shrub(5., 5., 1.0, 11)];
    let mut s = survey(&v, &plants);
    s.survey_shores = true;
    s.penned = [(-9., 21), (8., 22)]
        .map(|(x, seed)| Penned {
            animal: Species::Bison,
            at: DVec3::new(x, 120., 3.),
            yaw: 0.4,
            seed,
        })
        .to_vec();
    let bison = model_index(Creature::Fossil(Species::Bison));
    let expected: Vec<_> = (s.penned.iter())
        .map(|p| Placement::Whole {
            kind: bison,
            at: p.at,
            yaw: p.yaw,
            scale: 1.,
            seed: p.seed,
        })
        .collect();
    assert_eq!(decide(&s), expected);
}

#[test]
fn a_haulouts_groups_crowd_the_tile_without_overlapping() {
    let bank = ground(YearsBp(0.));
    let v = bank.land();
    let mut s = survey(&v, &[]);
    s.survey_shores = true;
    s.haulout = vec![
        DVec3::new(0., 120., 0.),
        DVec3::new(13., 120., 0.),
        DVec3::new(-13., 120., 4.),
    ];
    let out = decide(&s);
    let walrus = modern::BASE + Animal::Walrus as usize;
    let at: Vec<_> = out
        .iter()
        .map(|p| match *p {
            Placement::Whole { kind, at, .. } if kind == walrus => at,
            _ => panic!("only walruses haul out here: {p:?}"),
        })
        .collect();
    assert!(s.haulout.iter().all(|leader| at.contains(leader)));
    // More than one group's worth, none on top of another, all in the tile.
    assert!(at.len() >= 15, "{}", at.len());
    for (i, a) in at.iter().enumerate() {
        assert!(at[..i].iter().all(|b| a.distance(*b) > 4.));
        assert!(a.x.abs().max(a.z.abs()) < 30.);
    }
}

#[test]
fn mesozoic_encounters_skip_plants_below_browsing_height() {
    // Ground cover never anchors a dinosaur, and there is no tree to fall back on.
    let bank = ground(YearsBp(150e6));
    let v = bank.land();
    let plants: Vec<_> = (0..20).map(|i| shrub(f64::from(i), 0., 0.5, i)).collect();
    assert!(decide(&survey(&v, &plants)).is_empty());
}

fn tree(kind: PlantKind, x: f64, z: f64, height_m: f32, seed: u32) -> Plant {
    Plant {
        kind,
        ..shrub(x, z, height_m, seed)
    }
}

/// A tree of `kind` whose trunk `fits` (its radius and bare share, scaled by its height).
fn tree_with(kind: PlantKind, heights: &[f32], fits: impl Fn(f32, f32) -> bool) -> Plant {
    use timefly_core::vegetation::kinds::{plant_variant, trunk_shares};
    (0..256)
        .flat_map(|seed| heights.iter().map(move |&h| tree(kind, 3., 4., h, seed)))
        .find(|t| {
            trunk_shares(t.kind, plant_variant(t.seed))
                .is_some_and(|(r, bare)| fits(r * t.height_m, bare * t.height_m))
        })
        .expect("a tree with such a trunk")
}

/// Posed animals: a leopard drapes on a bare acacia's bough, a grizzly claws a bare trunk; a
/// giraffe with no crown to browse places nothing (but the tile is done), as a moose with none
/// leaves the tile to its shrubs; a zebra with no water to drink at stands as usual.
#[test]
fn posed_animals_take_their_tree_or_leave_the_tile_as_their_kind_does() {
    let bank = ground(YearsBp(0.));
    let v = bank.land();
    let acacia = tree_with(PlantKind::Acacia, &[8., 10., 12., 14.], |r, bare| {
        r <= 0.38 && bare - 0.6 >= 2.6
    });
    let oak = tree_with(PlantKind::BroadleafTree, &[18.], |_, bare| bare >= 2.4);
    let kind = |a: Animal| modern::BASE + a as usize;
    let up = |a, p: &Plant| on_foot::up(kind(a), p.seed) != kind(a);
    let pose_of = |forest: &[Plant], a: Animal, walks: bool| {
        let mut s = survey(&v, &[]);
        s.habitat.forest = forest;
        let mut plan = Plan {
            s: &s,
            out: Vec::new(),
        };
        let first = (0..)
            .map(|seed| Plant { seed, ..acacia })
            .find(|p| up(a, p) == walks)
            .unwrap();
        let done = posed(&mut plan, kind(a), &first);
        let models: Vec<usize> = plan
            .out
            .iter()
            .map(|p| match *p {
                Placement::Whole { kind, .. } | Placement::Dipped { kind, .. } => kind,
            })
            .collect();
        (done, models)
    };
    let pose = |forest: &[Plant], a| pose_of(forest, a, false);
    assert_eq!(
        pose(&[acacia], Animal::Leopard),
        (true, vec![boughs::DRAPED])
    );
    assert_eq!(pose(&[oak], Animal::Grizzly), (true, vec![bears::CLAWING]));
    assert_eq!(
        pose(&[oak], Animal::SunBear),
        (true, vec![bears::SUN_CLAWING])
    );
    // One that is up for a walk leaves the trunk alone.
    for bear in [Animal::Grizzly, Animal::SunBear] {
        assert_eq!(pose_of(&[oak], bear, true), (false, vec![]));
    }
    assert_eq!(pose(&[], Animal::Giraffe), (true, vec![]));
    assert_eq!(pose(&[], Animal::Moose), (false, vec![]));
    assert_eq!(pose(&[], Animal::Zebra), (false, vec![]));
}

mod properties {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn survey_decide_is_deterministic_finite_and_bounded(
            seed in any::<u32>(),
            half in 20.0f64..150.0,
            raw_plants in prop::collection::vec(
                (-1.0f64..1.0, -1.0f64..1.0, 0.2f32..3.0, any::<u32>()),
                0..16,
            ),
        ) {
            let bank = ground(YearsBp(0.));
            let v = bank.land();
            let plants: Vec<Plant> = raw_plants
                .into_iter()
                .map(|(fx, fz, h, ps)| shrub(fx * half, fz * half, h, ps))
                .collect();
            let s = Survey {
                habitat: herds::Habitat {
                    view: &v,
                    centre: bevy_math::DVec2::ZERO,
                    forest: &[],
                    trees: &[],
                    cleared: &|_, _| false,
                },
                half,
                seed,
                plants: &plants,
                field: None,
                marked: None,
                colony: None,
        haulout: Vec::new(),
        penned: Vec::new(),
                survey_shores: false,
            };
            let first = decide(&s);
            let second = decide(&s);
            prop_assert_eq!(&first, &second);
            for p in &first {
                match *p {
                    Placement::Whole { at, yaw, scale, .. } => {
                        prop_assert!(at.is_finite() && yaw.is_finite());
                        prop_assert!(scale.is_finite() && scale > 0.0);
                        prop_assert!(at.x.abs() <= half + 40.0 && at.z.abs() <= half + 40.0);
                    }
                    Placement::Dipped { at, yaw, angle, .. } => {
                        prop_assert!(at.is_finite() && yaw.is_finite() && angle.is_finite());
                        prop_assert!(at.x.abs() <= half + 40.0 && at.z.abs() <= half + 40.0);
                    }
                }
            }
        }
    }
}
