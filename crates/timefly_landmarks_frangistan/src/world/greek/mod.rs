//! Greek sanctuaries and cities: a kit of parts and the sites built from it.
//!
//! The kit (`timefly_landmarks_kit::world::greek`) has the columns, the temples in a ring of them and
//! the theatres; `round` builds a round temple. The rest are the sites.
use super::*;

#[cfg(test)]
mod tests;

mod aigai;
mod choirokoitia;
mod delos;
mod delphi;
mod epidaurus;
mod olympia;
mod olympus;
mod philippi;
mod rhodes;
pub(super) mod round;
mod samos;

pub(super) use timefly_landmarks_kit::world::greek::*;

use order::{Order, spread};
use round::Tholos;
use temple::{Dress, PLAIN, Ruin, Temple};
use theatre::{Seats, Theatre, Tier};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "delphi-apollo-temple" => delphi::temple(s),
        "delphi-theatre" => delphi::theatre(s),
        "delphi-tholos" => delphi::tholos(s),
        "olympia-zeus-temple" => olympia::zeus(s),
        "olympia-hera-temple" => olympia::hera(s),
        "olympia-philippeion" => olympia::philippeion(s),
        "epidaurus-theatre" => epidaurus::theatre(s),
        "epidaurus-tholos" => epidaurus::tholos(s),
        "delos-lions" => delos::lions(s),
        "delos-delians-temple" => delos::temple(s),
        "bassae-apollo-temple" => temple::bassae(s),
        "samos-heraion" => samos::heraion(s),
        "aigai-palace" => aigai::palace(s),
        "aigai-great-tumulus" => aigai::tumulus(s),
        "philippi-theatre" => philippi::theatre(s),
        "philippi-basilica-b" => philippi::basilica(s),
        "colossus-of-rhodes" => rhodes::colossus(s),
        "choirokoitia" => choirokoitia::village(s),
        "olympus-prophet-elias" => olympus::chapel(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}
