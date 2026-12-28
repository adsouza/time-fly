//! Greek sanctuaries and cities: a kit of parts and the sites built from it.
//!
//! `order` turns columns and broken walls, `temple` builds a temple in a ring of columns, whole or
//! in ruins, `round` a round one, and `theatre` the seats of a theatre. The rest are the sites.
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
pub(super) mod order;
mod philippi;
mod rhodes;
pub(super) mod round;
mod samos;
pub(super) mod temple;
pub(super) mod theatre;

use order::{Order, spread};
use round::Tholos;
use temple::{Dress, PLAIN, Ruin, Temple};
use theatre::{Seats, Theatre, Tier};

/// Stuccoed limestone and marble, new and worn.
pub(super) const MARBLE: Colour = [228, 222, 206];
pub(super) const WORN: Colour = [186, 176, 154];
/// The coursed blocks of walls and steps, new and worn.
pub(super) const ASHLAR: Colour = [212, 202, 180];
pub(super) const RUBBLE: Colour = [164, 152, 128];
/// The new stone of a repair.
pub(super) const PATCH: Colour = [218, 208, 184];
pub(super) const CLAY_TILE: Colour = [176, 98, 64];
pub(super) const MARBLE_TILE: Colour = [206, 202, 190];
pub(super) const PAINT_BLUE: Colour = [52, 84, 124];
pub(super) const PAINT_RED: Colour = [148, 60, 46];
pub(super) const BRONZE: Colour = [104, 86, 56];
pub(super) const GILT: Colour = [214, 170, 70];
pub(super) const IVORY: Colour = [234, 218, 190];
pub(super) const TIMBER: Colour = [112, 82, 54];
pub(super) const EARTH: Colour = [150, 132, 98];
pub(super) const SCRUB: Colour = [126, 134, 86];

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
