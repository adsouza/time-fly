//! How the living animals and those of the Ice Ages walk, each at its own pace and with its own
//! kind of step.

use super::gait::Step;
use crate::cenozoic::{self, Species};
use crate::modern::{self, Animal};
use crate::{desert, herds, on_foot, theropods};
use std::ops::Range;

/// How fast (m/s) `kind` walks, how fast it turns (radians/s) and how it steps; `None` for one
/// that stays where it is.
pub(super) fn pace(kind: usize) -> Option<(f64, f64, Step)> {
    let standing = on_foot::resting(kind);
    if standing != kind {
        return rested(standing);
    }
    if desert::is_camel(kind) {
        return Some((1.25, 0.5, Step::CAMEL));
    }
    if let Some(animal) = kind.checked_sub(modern::BASE) {
        return living(*modern::ALL.get(animal)?);
    }
    fossil(*cenozoic::ALL.get(kind.checked_sub(cenozoic::BASE)?)?)
}

/// Whether `kind` leaves the plants alone.
pub(super) fn eats_meat(kind: usize) -> bool {
    let kind = on_foot::resting(kind);
    let bear =
        |k| k == modern::BASE + Animal::Grizzly as usize || k == FOSSIL_BEAR || k == SUN_BEAR;
    let rests = on_foot::RESTING.contains(&kind) && !bear(kind);
    rests || HUNTERS.contains(&kind)
}

/// The hunters that never rest as one of [`on_foot::RESTING`] does.
const HUNTERS: [usize; 3] = [
    cenozoic::BASE + Species::TerrorBird as usize,
    cenozoic::BASE + Species::Megalania as usize,
    modern::BASE + Animal::Perentie as usize,
];

/// Whether `kind` feeds at big kills: the hunters of the older stops, the cats, and the bears but
/// for the cave bear, which lived on plants (Bocherens et al. 1994), and the sun bear, which
/// lives on insects, honey and fruit.
pub(super) fn eats_kills(kind: usize) -> bool {
    let rests = on_foot::resting(kind);
    theropods::ALL.contains(&kind)
        || on_foot::RESTING.contains(&rests)
            && rests != kind
            && !matches!(rests, FOSSIL_BEAR | SUN_BEAR)
}

const SUN_BEAR: usize = modern::BASE + Animal::SunBear as usize;
const FOSSIL_BEAR: usize = cenozoic::BASE + Species::CaveBear as usize;

/// How tall (m) the plants are that `kind` feeds at.
pub(super) fn browse(kind: usize) -> Range<f32> {
    let animal = kind
        .checked_sub(modern::BASE)
        .and_then(|i| modern::ALL.get(i));
    match animal {
        Some(Animal::Giraffe) => 2.0..f32::MAX,
        Some(Animal::Elephant | Animal::Moose) => 0.3..3.,
        _ => 0.0..1.2,
    }
}

/// The cats and the bears, once they are up.
fn rested(kind: usize) -> Option<(f64, f64, Step)> {
    if kind == herds::LIONESS {
        return Some((1.05, 0.85, Step::CAT));
    }
    if let Some(&animal) = kind
        .checked_sub(modern::BASE)
        .and_then(|i| modern::ALL.get(i))
    {
        return Some(match animal {
            Animal::Leopard => (0.95, 0.95, Step::CAT),
            Animal::SnowLeopard => (0.85, 0.95, Step::CAT),
            Animal::Grizzly => (0.95, 0.65, Step::BEAR),
            Animal::Polar => (1.1, 0.6, Step::BEAR),
            Animal::SunBear => (0.75, 0.95, Step::BEAR),
            _ => (1.05, 0.8, Step::CAT),
        });
    }
    Some(match cenozoic::ALL[kind - cenozoic::BASE] {
        Species::CaveBear => (0.9, 0.55, Step::BEAR),
        Species::MarsupialLion => (0.85, 0.8, Step::CAT),
        _ => (1., 0.75, Step::CAT),
    })
}

fn living(animal: Animal) -> Option<(f64, f64, Step)> {
    Some(match animal {
        Animal::Elephant => (1.15, 0.32, Step::PILLARS),
        Animal::Rhino => (0.95, 0.5, Step::PILLARS),
        Animal::Giraffe => (1.3, 0.36, Step::GIRAFFE),
        Animal::Moose => (1.1, 0.55, Step::HOOVED),
        Animal::Llama => (0.95, 0.8, Step::HOOVED),
        Animal::Tapir => (0.7, 0.75, Step::HOOVED),
        Animal::Ostrich => (1.2, 0.9, Step::BIRD),
        Animal::Emu => (1.05, 1., Step::BIRD),
        Animal::Gorilla => (0.75, 0.7, Step::KNUCKLES),
        Animal::Orangutan => (0.5, 0.6, Step::FISTS),
        Animal::Roo => (3., 1.5, Step::HOP),
        Animal::Perentie => (0.6, 1.1, Step::LIZARD),
        Animal::Tegu => (0.32, 1.2, Step::LIZARD),
        _ => return None,
    })
}

fn fossil(species: Species) -> Option<(f64, f64, Step)> {
    use Species::*;
    Some(match species {
        Deinotherium | EarlyMammoth | SteppeMammoth | StraightTusk | Woolly | Mastodon
        | Columbian | Gomphotherium | Stegodon => (1.1, 0.3, Step::PILLARS),
        GiantRhino => (1.25, 0.3, Step::PILLARS),
        Uintatherium | Arsinoitherium | Astrapothere | Embolotherium | Elasmotherium => {
            (0.9, 0.42, Step::PILLARS)
        }
        Coryphodon | Numidotherium => (0.65, 0.55, Step::PILLARS),
        Carodnia => (0.75, 0.55, Step::BEAR),
        Notiolofos | Palaeotherium => (1., 0.65, Step::HOOVED),
        Yak => (0.9, 0.5, Step::HOOVED),
        Muskox => (0.8, 0.55, Step::HOOVED),
        Megacerops | Rhino => (0.95, 0.45, Step::PILLARS),
        // Not fast: it ran at some 3 m/s at most (Clemente et al. 2009).
        Megalania => (0.8, 0.45, Step::LIZARD),
        Glyptodont => (0.45, 0.35, Step::PILLARS),
        Diprotodon | Moropus => (0.75, 0.45, Step::BEAR),
        Daeodon | Bison | Buffalo | Aurochs => (1., 0.55, Step::HOOVED),
        GiantDeer => (1.15, 0.5, Step::HOOVED),
        Gastornis => (0.85, 0.75, Step::BIRD),
        TerrorBird => (1.3, 0.95, Step::BIRD),
        Moa => (0.9, 0.7, Step::BIRD),
        Dromornis | ElephantBird => (0.9, 0.6, Step::BIRD),
        // The giant ones could hop as well (Jones et al. 2026), if not so fast.
        Kangaroo => (2.6, 1.2, Step::HOP),
        GroundSloth | CaveLion | Smilodon | CaveBear | MarsupialLion | MammothBones
        | HornedBones | BirdBones | CatBones => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_big_animals_walk_and_the_bones_lie() {
        use Animal::*;
        for a in [
            Elephant, Giraffe, Moose, Rhino, Ostrich, Gorilla, Orangutan, Llama, Roo,
        ] {
            assert!(pace(modern::BASE + a as usize).is_some(), "{a:?}");
        }
        // The cats and bears walk once they are up.
        for a in [Tiger, Lion, Grizzly, Polar, Python] {
            assert!(pace(modern::BASE + a as usize).is_none(), "{a:?}");
        }
        for kind in on_foot::RESTING {
            assert!(pace(on_foot::walking(kind).unwrap()).is_some());
        }
        for s in [
            Species::MammothBones,
            Species::CatBones,
            Species::GroundSloth,
        ] {
            assert!(pace(cenozoic::BASE + s as usize).is_none(), "{s:?}");
        }
    }

    #[test]
    fn cats_leave_the_plants_alone_and_bears_do_not() {
        let up = |a: Animal| on_foot::walking(modern::BASE + a as usize).unwrap();
        assert!(eats_meat(up(Animal::Tiger)) && eats_meat(up(Animal::Polar)));
        assert!(!eats_meat(up(Animal::Grizzly)));
        assert!(!eats_meat(modern::BASE + Animal::Elephant as usize));
        assert!(eats_meat(cenozoic::BASE + Species::TerrorBird as usize));
        let tree = 5.;
        assert!(browse(modern::BASE + Animal::Giraffe as usize).contains(&tree));
        assert!(!browse(up(Animal::Grizzly)).contains(&tree));
    }
}
