//! The land animals of the dinosaur stops and the two Palaeozoic stops (the Early Triassic at
//! 250 Ma and the late Carboniferous at 300 Ma).

use crate::deep_time::YearsBp;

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
}

impl Ancient {
    pub const ALL: [Ancient; 11] = {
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
        ]
    };
}

/// The dinosaur stops' encounter at `age`. `north_america` is crust of the Americas north of
/// 20° in the era frame: big horned ceratopsids lived only there (Laramidia) at the end of the
/// Cretaceous. Sauropods of this size came after the earliest Jurassic.
pub fn dinosaur(seed: u32, age: YearsBp, north_america: bool) -> Option<Ancient> {
    let years = age.0;
    match seed % 10 {
        0 | 1 if years < 195e6 => Some(Ancient::Browser),
        2 => Some(Ancient::Sleeper),
        3 => Some(Ancient::Bones),
        4 | 5 if (66e6..=68e6).contains(&years) && north_america => Some(Ancient::Horned),
        4 | 5 if (145e6..=155e6).contains(&years) => Some(Ancient::Plated),
        _ => None,
    }
}

/// The encounter at an older stop: the Palaeozoic stops have their own fauna; the rest share
/// the dinosaur table ([`dinosaur`]).
pub fn encounter(seed: u32, age: YearsBp, north_america: bool) -> Option<Ancient> {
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
        _ => dinosaur(seed, age, north_america),
    }
}
