//! The steps of the big animals as they fall ([`Footfall`]): where, what with ([`Tread`]) and how
//! much comes down. The shell gives them their sound.

use super::mover::Build;
use bevy_math::DVec2;

/// An animal lighter than this (kg) goes unheard: a big one weighs as much as an emu at least.
pub const LEAST_KG: f32 = 35.;

/// What an animal sets on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tread {
    /// The broad foot at the end of a leg like a pillar: a sauropod's, an elephant's, a rhino's.
    Pillar,
    Hoof,
    /// A soft sole or paw: a cat's, a bear's, an ape's.
    Pad,
    /// Long toes with claws: a hunting dinosaur's, a big bird's.
    Claw,
}

/// One step of a big animal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footfall {
    pub at: DVec2,
    pub tread: Tread,
    /// How much of its weight the foot takes (kg).
    pub load_kg: f32,
    /// How briskly it comes down: 0 for one that shifts its feet on the spot to 1 at a steady walk.
    pub brisk: f32,
}

/// The footfalls of an animal of `build` whose feet have `landed` (where, and how far each was
/// carried), if it is a big one. On four legs a foot takes half its weight, on two all of it, and
/// the two feet of one that hops come down as one.
pub(super) fn loads(build: &Build, mut landed: Vec<(DVec2, f64)>) -> Vec<Footfall> {
    if build.weight_kg < LEAST_KG {
        return Vec::new();
    }
    if build.hops() {
        landed.truncate(1);
    }
    let share = if build.legs() > 2 { 0.5 } else { 1. };
    let fall = |(at, carried): (DVec2, f64)| Footfall {
        at,
        tread: build.step.tread,
        load_kg: share * build.weight_kg,
        brisk: carried as f32,
    };
    landed.into_iter().map(fall).collect()
}

#[cfg(test)]
mod tests {
    use super::super::herds_tests::legs_of;
    use super::super::{Party, STEP_S, Stood, Wander};
    use super::*;
    use crate::cenozoic::{self, Species};
    use crate::modern::{self, Animal};
    use crate::{BROWSER, animal_scale, on_foot, theropods};

    const ELEPHANT: usize = modern::BASE + Animal::Elephant as usize;
    const KANGAROO: usize = modern::BASE + Animal::Roo as usize;
    const PERENTIE: usize = modern::BASE + Animal::Perentie as usize;

    fn build(kind: usize) -> Build {
        Build::new(kind, legs_of(kind), animal_scale(kind)).unwrap()
    }

    /// A minute of one of `kind` on its own: what it trod, and how many steps of its gait and
    /// how far (m) it took.
    fn minute(kind: usize) -> (Vec<Footfall>, f64) {
        let range = super::super::Range::new(DVec2::ZERO, 32., Vec::new(), |_| 0., |_| false);
        let mut walk = Wander::new(build(kind), range, DVec2::ZERO, 0., Vec::new(), 5);
        let (mut falls, mut gone) = (Vec::new(), 0.);
        for _ in 0..(60. / STEP_S) as usize {
            let from = walk.mover().at;
            walk.advance(STEP_S);
            gone += walk.mover().at.distance(from);
            for (build, mover) in walk.walkers() {
                falls.extend(mover.take_footfalls(build));
            }
        }
        (falls, gone)
    }

    #[test]
    fn each_foot_is_heard_once_a_stride_where_it_lands() {
        for kind in [BROWSER, theropods::TYRANNOSAUR, ELEPHANT] {
            let (falls, gone) = minute(kind);
            let build = build(kind);
            let strides = gone / build.stride_m;
            assert!(strides > 3., "{kind}: it walked {gone} m");
            // It shifts its feet as it turns and stops besides.
            let each = falls.len() as f64 / build.legs() as f64;
            assert!(
                (0.8 * strides..4. * strides + 8.).contains(&each),
                "{kind}: {each}, {strides}"
            );
            assert!(falls.iter().any(|f| f.brisk > 0.8), "{kind}");
            assert!(
                falls.iter().all(|f| (0. ..=1.).contains(&f.brisk)),
                "{kind}"
            );
        }
    }

    #[test]
    fn a_bigger_animal_treads_heavier_and_a_small_one_goes_unheard() {
        let load = |kind| minute(kind).0[0].load_kg;
        assert!(load(BROWSER) > 2. * load(ELEPHANT));
        assert!(load(ELEPHANT) > 10. * load(KANGAROO));
        assert!(minute(PERENTIE).0.is_empty());
    }

    #[test]
    fn both_feet_of_a_kangaroo_come_down_as_one() {
        let landed = vec![(DVec2::ZERO, 1.), (DVec2::X, 1.)];
        assert_eq!(loads(&build(KANGAROO), landed.clone()).len(), 1);
        assert_eq!(loads(&build(ELEPHANT), landed).len(), 2);
    }

    #[test]
    fn hooves_pads_claws_and_pillars_go_to_those_that_have_them() {
        let living = |a: Animal| modern::BASE + a as usize;
        let up = |a| on_foot::walking(living(a)).unwrap();
        for (kind, tread) in [
            (BROWSER, Tread::Pillar),
            (ELEPHANT, Tread::Pillar),
            (cenozoic::BASE + Species::Woolly as usize, Tread::Pillar),
            (living(Animal::Zebra), Tread::Hoof),
            (living(Animal::Giraffe), Tread::Hoof),
            (cenozoic::BASE + Species::Bison as usize, Tread::Hoof),
            (up(Animal::Tiger), Tread::Pad),
            (up(Animal::Grizzly), Tread::Pad),
            (living(Animal::Gorilla), Tread::Pad),
            (KANGAROO, Tread::Pad),
            (theropods::TYRANNOSAUR, Tread::Claw),
            (living(Animal::Ostrich), Tread::Claw),
        ] {
            assert_eq!(build(kind).step.tread, tread, "{kind}");
        }
    }

    #[test]
    fn every_animal_of_a_herd_is_heard() {
        let stood = |i: usize| Stood {
            kind: ELEPHANT,
            at: DVec2::new(9. * i as f64 - 9., 0.),
            yaw: 0.,
            scale: 1.,
        };
        let range = super::super::Range::new(DVec2::ZERO, 48., Vec::new(), |_| 0., |_| false);
        let herd: Vec<_> = (0..3).map(stood).collect();
        let mut herd = Party::group(range, &legs_of, &herd, 3).unwrap();
        let mut near = [false; 3];
        for _ in 0..1200 {
            herd.advance(STEP_S);
            let falls = herd.take_footfalls();
            for (heard, m) in near.iter_mut().zip(herd.movers()) {
                *heard |= falls.iter().any(|f| f.at.distance(m.at) < 3.);
            }
            // Once told, a step is not told again.
            assert!(herd.take_footfalls().is_empty());
        }
        assert_eq!(near, [true; 3]);
    }

    /// Every kind that walks has a weight, or it would no longer walk: `Build` asks for one.
    #[test]
    fn every_kind_that_walks_still_does() {
        let walks = |kind: usize| Build::new(kind, legs_of(kind), animal_scale(kind)).is_some();
        let ancient = [BROWSER, crate::HORNED, crate::PLATED];
        let dinosaurs = (0..cenozoic::BASE).filter(|k| crate::dinosaur(*k).is_some());
        assert!(ancient.into_iter().chain(dinosaurs).all(walks));
        let paced = (cenozoic::BASE..modern::BASE + modern::ALL.len())
            .chain(on_foot::BASE..on_foot::BASE + on_foot::RESTING.len())
            .filter(|k| super::super::paces::pace(*k).is_some());
        for kind in paced {
            assert!(walks(kind), "{kind}");
        }
    }
}
