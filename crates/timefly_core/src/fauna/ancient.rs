//! The land animals of the dinosaur stops and the two Palaeozoic stops (the Early Triassic at
//! 250 Ma and the late Carboniferous at 300 Ma).

use crate::deep_time::YearsBp;
use crate::vegetation::continent::Continent;

/// An animal of the older stops. The order is the shell's model order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ancient {
    /// A long-necked sauropod browser.
    Browser,
    /// A sleeping carnivore.
    Sleeper,
    /// A fossil skeleton.
    Bones,
    /// A big horned ceratopsid.
    Horned,
    /// A plated stegosaur.
    Plated,
    Lystrosaurus,
    Proterosuchus,
    Procolophonid,
    Arthropleura,
    Meganeura,
    /// A sail-backed synapsid.
    Sail,
    /// A tyrannosaur: *T. rex* in Laramidia, *Tarbosaurus* in Asia.
    Tyrannosaur,
    /// An allosaur, or one of its big Cretaceous relatives.
    Allosaur,
    /// An abelisaur, the southern continents' short-snouted hunter.
    Abelisaur,
    /// A slender crested hunter of the earliest Jurassic.
    Coelophysoid,
    /// A tail-clubbed armoured dinosaur: *Ankylosaurus* in Laramidia, *Tarchia* in Asia.
    Ankylosaur,
    /// Its spiny relative without a club.
    Nodosaur,
    /// A big browser with a spike for a thumb, like *Iguanodon*.
    Iguanodont,
}

impl Ancient {
    pub const ALL: [Ancient; 18] = {
        use Ancient::*;
        [
            Browser,
            Sleeper,
            Bones,
            Horned,
            Plated,
            Lystrosaurus,
            Proterosuchus,
            Procolophonid,
            Arthropleura,
            Meganeura,
            Sail,
            Tyrannosaur,
            Allosaur,
            Abelisaur,
            Coelophysoid,
            Ankylosaur,
            Nodosaur,
            Iguanodont,
        ]
    };

    /// Whether it is one of the hunters that go round their prey ([`hunt`]).
    pub fn hunts(self) -> bool {
        use Ancient::*;
        matches!(self, Tyrannosaur | Allosaur | Abelisaur | Coelophysoid)
    }
}

/// The lands the dinosaurs' fauna differed between, in the era frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Realm {
    /// The Americas' crust north of 20°.
    NorthAmerica,
    /// Eurasia's north of 20°, which leaves India out.
    Asia,
    /// Everywhere else.
    South,
}

impl Realm {
    pub fn at(continent: Continent, lat: f64) -> Self {
        match continent {
            Continent::Americas if lat >= 20. => Self::NorthAmerica,
            Continent::Eurasia if lat >= 20. => Self::Asia,
            _ => Self::South,
        }
    }
}

/// The hunters of a dinosaur stop and what they are after.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunt {
    pub hunter: Ancient,
    /// The fewest and the most that hunt together.
    pub pack: [u32; 2],
    pub prey: Ancient,
    /// The prey's size over its kind's full size: a sauropod they dare to take on is a young one,
    /// or one of the small early kinds.
    pub prey_size: f32,
}

/// Who hunts whom at a dinosaur stop. Big horned ceratopsids lived only in Laramidia, stegosaurs
/// at the end of the Jurassic, and tyrannosaurs of full size only in the north; the southern lands
/// had abelisaurs then.
pub fn hunt(age: YearsBp, realm: Realm) -> Hunt {
    use Ancient::*;
    let years = age.0;
    let hunt = |hunter, pack, prey, prey_size| Hunt {
        hunter,
        pack,
        prey,
        prey_size,
    };
    match realm {
        _ if years >= 195e6 => hunt(Coelophysoid, [3, 4], Browser, 0.35),
        _ if horned_age(age) => match realm {
            Realm::NorthAmerica => hunt(Tyrannosaur, [1, 2], Horned, 1.),
            Realm::Asia => hunt(Tyrannosaur, [1, 2], Browser, 0.55),
            Realm::South => hunt(Abelisaur, [2, 3], Browser, 0.5),
        },
        _ if plated_age(age) => hunt(Allosaur, [2, 3], Plated, 1.),
        _ => hunt(Allosaur, [2, 3], Browser, 0.5),
    }
}

fn horned_age(age: YearsBp) -> bool {
    (66e6..=68e6).contains(&age.0)
}

fn plated_age(age: YearsBp) -> bool {
    (145e6..=155e6).contains(&age.0)
}

/// The middle of the Cretaceous, 113 to 94 million years ago (Albian and Cenomanian).
fn mid_cretaceous(age: YearsBp) -> bool {
    (94e6..=113e6).contains(&age.0)
}

/// The dinosaur stops' encounter at `age`. Sauropods of full size came after the earliest
/// Jurassic. A hunter comes with its hunt ([`hunt`]). The last ankylosaurs with clubs lived in
/// Laramidia and Asia; in the middle of the Cretaceous nodosaurs lived in the north and
/// iguanodonts nearly everywhere. *Iguanodon* itself fell between two stops, some 125 million years ago.
pub fn dinosaur(seed: u32, age: YearsBp, realm: Realm) -> Option<Ancient> {
    match seed % 10 {
        0 | 1 if age.0 < 195e6 => Some(Ancient::Browser),
        2 => Some(Ancient::Sleeper),
        3 => Some(Ancient::Bones),
        4 | 5 if horned_age(age) && realm == Realm::NorthAmerica => Some(Ancient::Horned),
        4 | 5 if plated_age(age) => Some(Ancient::Plated),
        4 | 5 if mid_cretaceous(age) => Some(Ancient::Iguanodont),
        6 => Some(hunt(age, realm).hunter),
        7 if horned_age(age) && realm != Realm::South => Some(Ancient::Ankylosaur),
        7 if mid_cretaceous(age) && realm != Realm::South => Some(Ancient::Nodosaur),
        _ => None,
    }
}

/// The encounter at an older stop: the Palaeozoic stops have their own fauna; the rest share
/// the dinosaur table ([`dinosaur`]).
pub fn encounter(seed: u32, age: YearsBp, realm: Realm) -> Option<Ancient> {
    use Ancient::*;
    let roll = seed % 10;
    match age.0 {
        250e6 => match roll {
            0..=2 => Some(Lystrosaurus),
            3 => Some(Proterosuchus),
            4..=5 => Some(Procolophonid),
            _ => None,
        },
        300e6 => match roll {
            0..=1 => Some(Arthropleura),
            2..=3 => Some(Meganeura),
            4..=5 => Some(Sail),
            _ => None,
        },
        _ => dinosaur(seed, age, realm),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dinosaur_stop_has_hunters_after_prey_that_lived_with_them() {
        for myr in [66., 100., 150., 180., 200.] {
            let age = YearsBp::from_myr(myr);
            for realm in [Realm::NorthAmerica, Realm::Asia, Realm::South] {
                let h = hunt(age, realm);
                assert_eq!(dinosaur(6, age, realm), Some(h.hunter));
                assert!(1 <= h.pack[0] && h.pack[0] <= h.pack[1]);
                // They are never after a full-grown sauropod.
                assert!(h.prey != Ancient::Browser || h.prey_size < 0.6);
                if matches!(h.prey, Ancient::Horned | Ancient::Plated) {
                    assert_eq!(dinosaur(4, age, realm), Some(h.prey), "{myr} {realm:?}");
                }
            }
        }
    }

    #[test]
    fn armoured_and_thumb_spiked_dinosaurs_keep_to_their_times_and_lands() {
        use Ancient::*;
        let at = |myr, realm| {
            let age = YearsBp::from_myr(myr);
            [Ankylosaur, Nodosaur, Iguanodont]
                .map(|a| (0..10).any(|seed| dinosaur(seed, age, realm) == Some(a)))
        };
        for realm in [Realm::NorthAmerica, Realm::Asia, Realm::South] {
            let north = realm != Realm::South;
            assert_eq!(at(66., realm), [north, false, false], "{realm:?}");
            assert_eq!(at(100., realm), [false, north, true], "{realm:?}");
            for myr in [150., 200.] {
                assert_eq!(at(myr, realm), [false; 3], "{myr} {realm:?}");
            }
        }
    }

    #[test]
    fn india_and_the_south_are_not_asia() {
        use Continent::*;
        assert_eq!(Realm::at(Eurasia, 45.), Realm::Asia);
        assert_eq!(Realm::at(Eurasia, -15.), Realm::South);
        assert_eq!(Realm::at(Americas, 45.), Realm::NorthAmerica);
        assert_eq!(Realm::at(Americas, -30.), Realm::South);
        assert_eq!(Realm::at(Africa, 30.), Realm::South);
    }
}
