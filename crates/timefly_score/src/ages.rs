//! The pieces that play over the globe in the last hundred thousand years: one for each stretch of
//! years, oldest first (`tools/music/compose_ages.py` writes them). Each goes round without a rest
//! ([`Score::again_s`](crate::score::Score::again_s)). The game says which years each is for.

/// Every piece by its name.
const PIECES: [(&str, &[u8]); 22] = [
    ("stone", include_bytes!("../data/ages/stone.mid")),
    ("bronze", include_bytes!("../data/ages/bronze.mid")),
    (
        "classical_world",
        include_bytes!("../data/ages/classical_world.mid"),
    ),
    ("caravans", include_bytes!("../data/ages/caravans.mid")),
    ("medieval", include_bytes!("../data/ages/medieval.mid")),
    (
        "renaissance",
        include_bytes!("../data/ages/renaissance.mid"),
    ),
    ("baroque", include_bytes!("../data/ages/baroque.mid")),
    ("storm", include_bytes!("../data/ages/storm.mid")),
    (
        "drawing_room",
        include_bytes!("../data/ages/drawing_room.mid"),
    ),
    ("gaslight", include_bytes!("../data/ages/gaslight.mid")),
    ("ragtime", include_bytes!("../data/ages/ragtime.mid")),
    ("hot_jazz", include_bytes!("../data/ages/hot_jazz.mid")),
    ("swing", include_bytes!("../data/ages/swing.mid")),
    ("mambo", include_bytes!("../data/ages/mambo.mid")),
    (
        "rock_and_roll",
        include_bytes!("../data/ages/rock_and_roll.mid"),
    ),
    (
        "beat_and_soul",
        include_bytes!("../data/ages/beat_and_soul.mid"),
    ),
    ("disco", include_bytes!("../data/ages/disco.mid")),
    ("synth_pop", include_bytes!("../data/ages/synth_pop.mid")),
    ("house", include_bytes!("../data/ages/house.mid")),
    ("electro", include_bytes!("../data/ages/electro.mid")),
    ("afrobeats", include_bytes!("../data/ages/afrobeats.mid")),
    ("amapiano", include_bytes!("../data/ages/amapiano.mid")),
];

/// Every piece's name, oldest first.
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

    /// Long enough to stay with while the globe turns, short enough to be many; the files are few
    /// enough to come within a few seconds of the slider's rest.
    #[test]
    fn every_piece_lasts_about_half_a_minute() {
        for (name, midi) in PIECES {
            check::goes_round_cleanly(name, midi, 25.0..36.0);
            check::has_its_players(name, midi, 4..=40);
        }
    }
}
