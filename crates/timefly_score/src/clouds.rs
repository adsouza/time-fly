//! The short pieces that play in the clouds: one for each part of the world, one for the first
//! people and one for the time before them (`tools/music/compose_clouds.py` writes them). Each
//! goes round without a rest ([`Score::again_s`](crate::score::Score::again_s)).

/// Every piece by its name.
const PIECES: [(&str, &[u8]); 31] = [
    (
        "west_africa",
        include_bytes!("../data/clouds/west_africa.mid"),
    ),
    (
        "southern_africa",
        include_bytes!("../data/clouds/southern_africa.mid"),
    ),
    (
        "middle_east",
        include_bytes!("../data/clouds/middle_east.mid"),
    ),
    ("steppe", include_bytes!("../data/clouds/steppe.mid")),
    (
        "north_india",
        include_bytes!("../data/clouds/north_india.mid"),
    ),
    ("bengal", include_bytes!("../data/clouds/bengal.mid")),
    (
        "south_india",
        include_bytes!("../data/clouds/south_india.mid"),
    ),
    ("himalaya", include_bytes!("../data/clouds/himalaya.mid")),
    ("china", include_bytes!("../data/clouds/china.mid")),
    (
        "japan_korea",
        include_bytes!("../data/clouds/japan_korea.mid"),
    ),
    (
        "southeast_asia",
        include_bytes!("../data/clouds/southeast_asia.mid"),
    ),
    (
        "island_southeast_asia",
        include_bytes!("../data/clouds/island_southeast_asia.mid"),
    ),
    (
        "northern_europe",
        include_bytes!("../data/clouds/northern_europe.mid"),
    ),
    (
        "mediterranean",
        include_bytes!("../data/clouds/mediterranean.mid"),
    ),
    (
        "eastern_europe",
        include_bytes!("../data/clouds/eastern_europe.mid"),
    ),
    ("inuit", include_bytes!("../data/clouds/inuit.mid")),
    (
        "north_america_first",
        include_bytes!("../data/clouds/north_america_first.mid"),
    ),
    (
        "north_america",
        include_bytes!("../data/clouds/north_america.mid"),
    ),
    (
        "mesoamerica_first",
        include_bytes!("../data/clouds/mesoamerica_first.mid"),
    ),
    (
        "andes_first",
        include_bytes!("../data/clouds/andes_first.mid"),
    ),
    (
        "lowlands_first",
        include_bytes!("../data/clouds/lowlands_first.mid"),
    ),
    (
        "central_america",
        include_bytes!("../data/clouds/central_america.mid"),
    ),
    ("caribbean", include_bytes!("../data/clouds/caribbean.mid")),
    ("andes", include_bytes!("../data/clouds/andes.mid")),
    ("brazil", include_bytes!("../data/clouds/brazil.mid")),
    ("plains", include_bytes!("../data/clouds/plains.mid")),
    ("australia", include_bytes!("../data/clouds/australia.mid")),
    ("pacific", include_bytes!("../data/clouds/pacific.mid")),
    ("ice", include_bytes!("../data/clouds/ice.mid")),
    (
        "first_people",
        include_bytes!("../data/clouds/first_people.mid"),
    ),
    ("beasts", include_bytes!("../data/clouds/beasts.mid")),
];

/// Every piece's name.
pub fn names() -> impl Iterator<Item = &'static str> {
    PIECES.iter().map(|&(name, _)| name)
}

/// The MIDI file of the piece called `name`.
pub fn midi(name: &str) -> Option<&'static [u8]> {
    PIECES.iter().find(|p| p.0 == name).map(|p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check;

    /// A piece's place in the world is heard in seconds, so it is short; its files are few enough
    /// to come while the fly descends.
    #[test]
    fn every_piece_is_short_and_takes_few_files() {
        for (name, midi) in PIECES {
            check::goes_round_cleanly(name, midi, 12.0..20.0);
            check::has_its_players(name, midi, 4..=28);
        }
    }
}
