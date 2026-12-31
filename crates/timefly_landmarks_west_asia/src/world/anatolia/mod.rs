//! Ancient Anatolia: Ephesus, Pergamon, Troy, Nemrut Dağ, Aphrodisias, Sardis, Xanthos and Letoon,
//! Gordion, Arslantepe, Ani, Göreme and Divriği. The Greek and Roman ones use the kit in
//! [`greek`](super::greek).
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{Dress, PLAIN, Ruin, Temple};
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{
    ASHLAR, CLAY_TILE, EARTH, MARBLE, MARBLE_TILE, PAINT_BLUE, PAINT_RED, PATCH, RUBBLE, SCRUB,
    TIMBER, WORN,
};
use super::*;
use std::f32::consts::FRAC_PI_2;
pub(super) use timefly_landmarks_kit::world::anatolia::arch;
pub(super) use timefly_landmarks_kit::world::anatolia::on;

use super::super::parts::triangulate;

mod ani;
mod aphrodisias;
mod arslantepe;
mod beysehir;
mod bursa;
mod divrigi;
mod ephesus;
mod gordion;
mod goreme;
mod halicarnassus;
mod lycia;
mod nemrut;
mod pergamon;
mod safranbolu;
mod sardis;
#[cfg(test)]
mod tests;
mod troy;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ephesus-artemis-temple" => ephesus::artemis(s),
        "ephesus-celsus-library" => ephesus::library(s),
        "ephesus-theatre" => ephesus::theatre(s),
        "pergamon-great-altar" => pergamon::altar(s),
        "pergamon-trajan-temple" => pergamon::trajan(s),
        "pergamon-theatre" => pergamon::theatre(s),
        "troy-citadel" => troy::citadel(s),
        "troy-wooden-horse" => troy::horse(s),
        "nemrut-dag" => nemrut::mound(s),
        "aphrodisias-temple" => aphrodisias::temple(s),
        "aphrodisias-stadium" => aphrodisias::stadium(s),
        "sardis-artemis-temple" => sardis::temple(s),
        "sardis-marble-court" => sardis::court(s),
        "xanthos-harpy-tomb" => lycia::pillars(s),
        "xanthos-nereid-monument" => lycia::nereids(s),
        "letoon-leto-temple" => lycia::leto(s),
        "gordion-midas-mound" => gordion::mound(s),
        "arslantepe-palace" => arslantepe::palace(s),
        "ani-cathedral" => ani::cathedral(s),
        "goreme-rock-churches" => goreme::rocks_site(s),
        "halicarnassus-mausoleum" => halicarnassus::mausoleum(s),
        "divrigi-great-mosque" => divrigi::mosque(s),
        "bursa-ulu-cami" => bursa::mosque(s),
        "safranbolu-houses" => safranbolu::town(s),
        "esrefoglu-mosque" => beysehir::mosque(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A flat roof of beams, reeds and trodden clay.
pub(super) const ROOF: Colour = [186, 166, 128];
