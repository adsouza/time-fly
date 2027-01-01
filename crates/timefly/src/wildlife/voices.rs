//! What each animal sounds like when it notices the fly (sound plan PR 2). Extinct animals use
//! a living relative's call, slowed for size; dinosaurs make closed-mouth bellows, not roars
//! (sound plan D5). Animals with no fitting call, and bones, stay silent.
use super::*;
use crate::audio::{Cue, Voice};
use cenozoic::Species;
use modern::Animal;
use timefly_core::fauna::ducks::Duck;
use timefly_core::fauna::hippos::Hippo;
use timefly_core::fauna::monkeys::Monkey;
use timefly_core::fauna::ranges::PerchedAnimal;
use timefly_core::settlement::city::{Squirrel, WireBird};

/// The voice of the animal drawn with model `kind`, if it calls.
pub(super) fn of_kind(kind: usize) -> Option<Voice> {
    use Cue::*;
    let v = Voice::pitched;
    Some(match on_foot::resting(kind) {
        k if k < cenozoic::BASE => return ancient(k),
        k if (cenozoic::BASE..modern::BASE).contains(&k) => {
            return fossil(cenozoic::ALL[k - cenozoic::BASE]);
        }
        k if (modern::BASE..drinking::BASE).contains(&k) => {
            return living(modern::ALL[k - modern::BASE]);
        }
        k if k == drinking::BASE => Voice::of(Trumpet),
        k if k == drinking::BASE + 1 => v(Snort, 1.1),
        herds::LIONESS => v(Growl, 1.05),
        k if k == desert::BASE || k == desert::BASE + 1 => v(Grunt, 0.75),
        bears::CLAWING => Voice::of(BearGrowl),
        bears::SUN_CLAWING => return living(Animal::SunBear),
        boughs::DRAPED => v(Growl, 1.1).at(-4.),
        // A horse in another coat, or nothing that calls.
        _ => {
            return horses::is_horse(kind)
                .then(|| living(Animal::IcelandicHorse))
                .flatten();
        }
    })
}

/// The voice of an animal of the older stops: none for the skeleton, the giant millipede and the
/// giant dragonfly.
fn ancient(kind: usize) -> Option<Voice> {
    use Cue::*;
    let v = Voice::pitched;
    Some(match kind {
        BROWSER => v(Bellow, 0.55),
        SLEEPER => v(Bellow, 0.7).at(-6.),
        HORNED => v(Bellow, 0.65),
        PLATED => v(Bellow, 0.7),
        theropods::TYRANNOSAUR => v(Bellow, 0.6),
        theropods::ALLOSAUR => v(Bellow, 0.72),
        theropods::ABELISAUR => v(Bellow, 0.78),
        theropods::COELOPHYSOID => v(Hiss, 0.9),
        ornithischians::ANKYLOSAUR => v(Bellow, 0.68),
        ornithischians::NODOSAUR => v(Bellow, 0.76),
        ornithischians::IGUANODONT => v(Bellow, 0.74),
        ornithischians::EDMONTOSAUR => v(Bellow, 0.66),
        theropods::TORVOSAUR => v(Bellow, 0.7),
        spinosaur::SPINOSAUR => v(Bellow, 0.58),
        early::LYSTRO => v(Grunt, 0.8),
        early::PROTERO => v(Hiss, 0.8),
        early::PROCOLOPHONID => v(Hiss, 1.3).at(-6.),
        early::SAIL => v(Hiss, 0.7),
        _ => return None,
    })
}

/// The voice of a perched bird or tree mammal (birds.rs).
pub(super) fn of_perched(animal: PerchedAnimal) -> Option<Voice> {
    use PerchedAnimal as P;
    Some(match animal {
        P::Songbird => Voice::of(Cue::Songbird),
        P::Raptor => Voice::of(Cue::Raptor),
        P::BaldEagle => Voice::pitched(Cue::Raptor, 1.1),
        P::ScarletMacaw => Voice::pitched(Cue::Parrot, 0.9),
        P::AfricanGrey => Voice::of(Cue::Parrot),
        P::Eclectus => Voice::pitched(Cue::Parrot, 1.1),
        P::AfricanScopsOwl => Voice::pitched(Cue::Owl, 1.4).at(-4.),
        P::CommonMarmoset => Voice::pitched(Cue::Ape, 1.9).at(-6.),
        P::RingTailedLemur => Voice::pitched(Cue::Ape, 1.5).at(-3.),
        P::Koala | P::ThreeToedSloth => return None,
    })
}

/// The voice of a bird on the telephone wires (wire_birds.rs).
pub(super) fn of_wire_bird(bird: WireBird) -> Voice {
    match bird {
        WireBird::Pigeon => Voice::of(Cue::Pigeon),
        WireBird::Crow | WireBird::HoodedCrow => Voice::of(Cue::Crow),
        // Smaller, and higher.
        WireBird::HouseCrow => Voice::pitched(Cue::Crow, 1.2).at(-2.),
        WireBird::PiedCrow => Voice::pitched(Cue::Crow, 0.93),
    }
}

/// The voice of a duck (ducks.rs). A whistling duck whistles, and there is no recording of that.
pub(super) fn of_duck(duck: Duck) -> Option<Voice> {
    Some(match duck {
        Duck::Mallard | Duck::BlackDuck | Duck::PacificBlack | Duck::SpotBilled => {
            Voice::of(Cue::Duck)
        }
        Duck::YellowBilled | Duck::Pintail => Voice::pitched(Cue::Duck, 1.08),
        // Small, and rather a squeal than a quack.
        Duck::WoodDuck | Duck::Mandarin => Voice::pitched(Cue::Duck, 1.4).at(-6.),
        Duck::Early => Voice::pitched(Cue::Duck, 1.15).at(-2.),
        // It has next to no voice but a hiss.
        Duck::Muscovy => Voice::pitched(Cue::Hiss, 0.9).at(-6.),
        Duck::Whistling => return None,
    })
}

/// The voice of a hippo (hippos.rs): a deep grunt.
pub(super) fn of_hippo(hippo: Hippo, calf: bool) -> Voice {
    match hippo {
        _ if calf => Voice::pitched(Cue::Grunt, 1.05).at(-5.),
        Hippo::Common => Voice::pitched(Cue::Grunt, 0.55),
        Hippo::Malagasy => Voice::pitched(Cue::Grunt, 0.75).at(-2.),
    }
}

/// The voice of a monkey in the trees (monkeys.rs): the smaller, the higher.
pub(super) fn of_monkey(monkey: Monkey) -> Voice {
    match monkey {
        Monkey::Spider => Voice::pitched(Cue::Ape, 1.6).at(-3.),
        Monkey::BlackSpider => Voice::pitched(Cue::Ape, 1.5).at(-3.),
        Monkey::Guereza => Voice::pitched(Cue::Ape, 1.1).at(-2.),
        Monkey::Douc | Monkey::HanumanLangur => Voice::pitched(Cue::Ape, 1.3).at(-3.),
        Monkey::LarGibbon => Voice::pitched(Cue::Ape, 1.4),
    }
}

/// The voice of a raccoon in a dumpster (raccoons.rs).
pub(super) fn of_raccoon() -> Voice {
    Voice::of(Cue::Raccoon)
}

/// The voice of a squirrel in a city's trees (squirrels.rs): the smaller, the higher.
pub(super) fn of_squirrel(squirrel: Squirrel) -> Voice {
    match squirrel {
        Squirrel::Grey | Squirrel::Mexican => Voice::of(Cue::Squirrel),
        Squirrel::Fox => Voice::pitched(Cue::Squirrel, 0.9),
        Squirrel::Red | Squirrel::Finlaysons => Voice::pitched(Cue::Squirrel, 1.12),
        Squirrel::Plantain => Voice::pitched(Cue::Squirrel, 1.2),
        Squirrel::Palm => Voice::pitched(Cue::Squirrel, 1.45).at(-3.),
    }
}

/// The voice of a whale (aquatic.rs): each its own, a little higher or lower than the next.
pub(super) fn of_whale(seed: u32) -> Voice {
    Voice::pitched(Cue::Whale, 0.92 + 0.16 * (seed % 17) as f32 / 16.)
}

fn fossil(species: Species) -> Option<Voice> {
    use Cue::*;
    use Species::*;
    let v = Voice::pitched;
    Some(match species {
        Gastornis => v(Boom, 0.8),
        Dromornis | ElephantBird => v(Boom, 0.62),
        Moa => v(Boom, 0.75),
        TerrorBird => v(Boom, 0.9),
        Megacerops | Embolotherium => v(Snort, 0.7),
        GiantRhino | Elasmotherium => v(Snort, 0.6),
        Uintatherium | Arsinoitherium | Astrapothere => v(Bellow, 0.8),
        Notiolofos | Palaeotherium => v(Snort, 0.95),
        Coryphodon | Yak => v(Grunt, 0.7),
        Carodnia | Muskox => v(Grunt, 0.85),
        Numidotherium => v(Trumpet, 1.3).at(-4.),
        Gomphotherium | Stegodon => v(Trumpet, 0.85),
        Moropus => v(Snort, 0.8),
        Rhino => v(Snort, 0.7),
        Daeodon | Diprotodon => v(Grunt, 0.7),
        GroundSloth => v(Grunt, 0.6),
        Kangaroo => v(Grunt, 1.3).at(-6.),
        Deinotherium | EarlyMammoth | StraightTusk | Woolly | Mastodon => v(Trumpet, 0.8),
        SteppeMammoth | Columbian => v(Trumpet, 0.75),
        GiantDeer => v(Deer, 0.8),
        CaveLion => v(Growl, 0.9),
        Smilodon => v(Growl, 0.95),
        MarsupialLion => v(Growl, 1.05),
        Megalania => v(Hiss, 0.6),
        Glyptodont => v(Hiss, 0.7).at(-4.),
        Aurochs | Buffalo => v(Moo, 0.9),
        Bison => v(Moo, 0.85),
        CaveBear => v(BearGrowl, 0.85),
        MammothBones | HornedBones | BirdBones | CatBones => return None,
    })
}

fn living(animal: Animal) -> Option<Voice> {
    use Animal::*;
    use Cue::*;
    let v = Voice::pitched;
    Some(match animal {
        Dragon | Boa | Perentie => v(Hiss, 0.9),
        GilaMonster => v(Hiss, 1.3).at(-7.),
        Python | Tegu => Voice::of(Hiss),
        Tortoise => v(Hiss, 0.8).at(-6.),
        LandIguana | MarineIguana => v(Hiss, 1.2).at(-6.),
        Panda => v(Bleat, 0.85),
        Elephant => Voice::of(Trumpet),
        Giraffe => v(Snort, 0.85).at(-4.),
        Rhino => v(Snort, 0.75),
        Zebra => v(Snort, 1.1),
        IcelandicHorse => Voice::of(Snort),
        Tapir => v(Snort, 0.9).at(-3.),
        Moose => v(Deer, 0.75),
        Roo | SunBear => v(Grunt, 1.3).at(-6.),
        Grizzly => Voice::of(BearGrowl),
        Polar => v(BearGrowl, 0.9),
        Gorilla => v(Ape, 0.85),
        Orangutan => Voice::of(Ape),
        Walrus => v(Bellow, 1.1),
        Tiger => v(Growl, 0.9),
        Lion => Voice::of(Growl),
        Leopard => v(Growl, 1.1).at(-3.),
        SnowLeopard => v(Growl, 1.15).at(-3.),
        Ostrich => Voice::of(Boom),
        Emu => v(Boom, 1.12).at(-2.),
        Dodo => v(Boom, 1.6).at(-6.),
        Llama => Voice::of(LlamaHum),
        // A colony's din stands for its penguins (colonies.rs).
        Penguin => return None,
        Peacock | Turtle | Armadillo | GiantAnteater => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dinosaurs_bellow_low_and_bones_are_silent() {
        for kind in [
            BROWSER,
            HORNED,
            PLATED,
            theropods::TYRANNOSAUR,
            theropods::ALLOSAUR,
            theropods::ABELISAUR,
            ornithischians::ANKYLOSAUR,
            ornithischians::NODOSAUR,
            ornithischians::IGUANODONT,
            ornithischians::EDMONTOSAUR,
            theropods::TORVOSAUR,
            spinosaur::SPINOSAUR,
        ] {
            let voice = of_kind(kind).unwrap();
            assert_eq!(voice.cue, Cue::Bellow);
            assert!(voice.rate < 0.8, "{kind}");
        }
        assert_eq!(of_kind(BONES), None);
        let bones = cenozoic::BASE + Species::MammothBones as usize;
        assert_eq!(of_kind(bones), None);
    }

    #[test]
    fn every_living_and_fossil_kind_has_an_answer() {
        // A new species must be placed in the tables above (the match is exhaustive); this
        // just checks the index ranges line up with the model list.
        let elephant = modern::BASE + Animal::Elephant as usize;
        assert_eq!(of_kind(elephant).unwrap().cue, Cue::Trumpet);
        let woolly = cenozoic::BASE + Species::Woolly as usize;
        assert_eq!(of_kind(woolly).unwrap().cue, Cue::Trumpet);
        assert_eq!(of_kind(drinking::BASE + 1).unwrap().cue, Cue::Snort);
        assert_eq!(of_kind(bamboo::GROVE), None);
        assert_eq!(of_kind(horses::kind_of(3)), of_kind(horses::HORSE));
        assert_eq!(of_kind(horses::kind_of(3)).unwrap().cue, Cue::Snort);
    }

    #[test]
    fn every_living_and_fossil_voice_is_a_call_at_a_plausible_rate() {
        let calls = |voices: Vec<Option<Voice>>| {
            let called: Vec<Voice> = voices.into_iter().flatten().collect();
            for v in &called {
                assert!((0.5..=2.0).contains(&v.rate), "{v:?}");
                assert!(v.level_db <= 0.0, "{v:?}");
            }
            called.len()
        };
        let living_calls = calls(modern::ALL.iter().map(|&a| living(a)).collect());
        let fossil_calls = calls(cenozoic::ALL.iter().map(|&s| fossil(s)).collect());
        // Penguins (their colony calls), peacocks, turtles, armadillos and anteaters are silent;
        // so are the fossil beds' bones.
        assert_eq!(living_calls, modern::ALL.len() - 5);
        assert_eq!(fossil_calls, cenozoic::ALL.len() - 4);
        assert_eq!(living(Animal::Penguin), None);
        assert_eq!(fossil(Species::CatBones), None);
        // Extinct giants call lower than their living relatives.
        assert!(fossil(Species::Woolly).unwrap().rate < living(Animal::Elephant).unwrap().rate);
        assert!(fossil(Species::CaveBear).unwrap().rate < living(Animal::Grizzly).unwrap().rate);
    }

    #[test]
    fn duck_monkey_squirrel_and_hippo_voices_follow_species() {
        for duck in Duck::ALL {
            let voice = of_duck(duck);
            match duck {
                Duck::Whistling => assert_eq!(voice, None),
                Duck::Muscovy => assert_eq!(voice.unwrap().cue, Cue::Hiss),
                _ => assert_eq!(voice.unwrap().cue, Cue::Duck),
            }
            if let Some(v) = voice {
                assert!(
                    (0.5..=2.0).contains(&v.rate) && v.level_db <= 0.0,
                    "{duck:?} {v:?}"
                );
            }
        }
        for monkey in Monkey::ALL {
            let v = of_monkey(monkey);
            assert_eq!(v.cue, Cue::Ape);
            assert!(
                (0.5..=2.0).contains(&v.rate) && v.level_db <= 0.0,
                "{monkey:?} {v:?}"
            );
        }
        assert!(of_monkey(Monkey::Spider).rate > of_monkey(Monkey::Guereza).rate);
        for squirrel in Squirrel::ALL {
            let v = of_squirrel(squirrel);
            assert_eq!(v.cue, Cue::Squirrel);
            assert!(
                (0.5..=2.0).contains(&v.rate) && v.level_db <= 0.0,
                "{squirrel:?} {v:?}"
            );
        }
        assert!(of_squirrel(Squirrel::Palm).rate > of_squirrel(Squirrel::Grey).rate);
        assert!(of_squirrel(Squirrel::Grey).rate > of_squirrel(Squirrel::Fox).rate);
        for hippo in Hippo::ALL {
            for calf in [false, true] {
                let v = of_hippo(hippo, calf);
                assert_eq!(v.cue, Cue::Grunt);
                assert!((0.5..=2.0).contains(&v.rate) && v.level_db <= 0.0);
            }
        }
    }
}
