//! What the animals weigh (kg), which decides how heavily they tread ([`crate::roam`]). Round
//! figures for a grown animal of the size its model is drawn at.

use crate::cenozoic::{self, Species};
use crate::modern::{self, Animal};
use crate::{animal_scale, desert, herds, horses, on_foot};
use timefly_core::fauna::ancient::Ancient;

/// What an animal of `kind` weighs (kg) at `scale` times its model's size; `None` for one that
/// isn't alive, or never takes a step.
pub fn kg(kind: usize, scale: f32) -> Option<f32> {
    let grown = match on_foot::resting(kind) {
        herds::LIONESS => 130.,
        k if k < cenozoic::BASE => ancient(Ancient::ALL[k])?,
        k if k < modern::BASE => fossil(cenozoic::ALL[k - cenozoic::BASE])?,
        k if horses::is_horse(k) => living(Animal::IcelandicHorse)?,
        k if desert::is_camel(k) => 500.,
        k => living(*modern::ALL.get(k - modern::BASE)?)?,
    };
    // A calf half as long is an eighth as heavy.
    Some(grown * (scale / animal_scale(kind)).powi(3))
}

fn ancient(animal: Ancient) -> Option<f32> {
    use Ancient::*;
    Some(match animal {
        Browser => 20_000.,
        Horned => 5_500.,
        Plated => 5_000.,
        Tyrannosaur => 8_000.,
        Allosaur => 2_000.,
        Abelisaur => 1_500.,
        Coelophysoid => 300.,
        Torvosaur => 3_500.,
        Spinosaur => 7_000.,
        Ankylosaur => 5_000.,
        Nodosaur => 2_000.,
        Iguanodont => 4_000.,
        Edmontosaur => 5_000.,
        Lystrosaurus => 60.,
        Proterosuchus => 80.,
        Sail => 150.,
        Procolophonid => 0.5,
        Sleeper | Bones | Arthropleura | Meganeura => return None,
    })
}

fn fossil(species: Species) -> Option<f32> {
    use Species::*;
    Some(match species {
        Gastornis => 170.,
        Megacerops | Embolotherium => 3_300.,
        Daeodon | ElephantBird => 750.,
        Moropus | Astrapothere => 1_000.,
        Deinotherium | StraightTusk | Stegodon => 10_000.,
        SteppeMammoth => 11_000.,
        EarlyMammoth | Columbian => 9_000.,
        Mastodon => 7_000.,
        Woolly | GiantRhino => 5_500.,
        GroundSloth | Gomphotherium | Elasmotherium => 4_000.,
        TerrorBird => 150.,
        GiantDeer | Coryphodon | Dromornis => 600.,
        Rhino => 2_000.,
        CaveLion | Numidotherium | Muskox => 300.,
        Diprotodon | Uintatherium | Arsinoitherium => 2_700.,
        Kangaroo | Carodnia | Moa => 230.,
        Smilodon | Palaeotherium => 250.,
        Glyptodont => 1_200.,
        Aurochs | Bison | Yak => 900.,
        Buffalo => 1_200.,
        CaveBear | Notiolofos => 450.,
        MarsupialLion => 110.,
        Megalania => 300.,
        MammothBones | HornedBones | BirdBones | CatBones => return None,
    })
}

fn living(animal: Animal) -> Option<f32> {
    use Animal::*;
    Some(match animal {
        Elephant => 5_000.,
        Rhino => 2_000.,
        Giraffe | Walrus => 1_000.,
        Moose | Polar => 430.,
        IcelandicHorse | Zebra => 340.,
        Grizzly | Tapir => 230.,
        Tiger | Lion => 190.,
        Gorilla | Tortoise => 160.,
        Llama => 130.,
        Ostrich | Panda | Turtle => 105.,
        Orangutan | Dragon | Roo => 70.,
        Leopard | SunBear | SnowLeopard => 50.,
        Emu | GiantAnteater => 37.,
        Penguin => 30.,
        Perentie | Dodo => 14.,
        LandIguana | Tegu | Peacock | Armadillo => 5.,
        MarineIguana => 3.,
        GilaMonster => 0.7,
        Python | Boa => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calf_is_far_lighter_than_its_dam() {
        let elephant = modern::BASE + Animal::Elephant as usize;
        assert_eq!(kg(elephant, 1.), Some(5_000.));
        assert_eq!(kg(elephant, 0.5), Some(625.));
        // A model drawn at another size weighs what the animal does.
        let sauropod = kg(crate::BROWSER, crate::SAUROPOD_SCALE).unwrap();
        assert!((sauropod - 20_000.).abs() < 1.);
    }
}
