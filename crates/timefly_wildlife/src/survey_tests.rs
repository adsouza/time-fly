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
fn mesozoic_encounters_skip_plants_below_browsing_height() {
    // Ground cover never anchors a dinosaur, and there is no tree to fall back on.
    let bank = ground(YearsBp(150e6));
    let v = bank.land();
    let plants: Vec<_> = (0..20).map(|i| shrub(f64::from(i), 0., 0.5, i)).collect();
    assert!(decide(&survey(&v, &plants)).is_empty());
}
