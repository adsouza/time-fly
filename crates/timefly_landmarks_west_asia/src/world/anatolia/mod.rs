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

impl Site<'_> {}

/// The height of a mound's `profile` at radius `r`.
pub(super) fn on(profile: &[(f32, f32)], r: f32) -> f32 {
    for w in profile.windows(2) {
        let [(a, lo), (b, hi)] = [w[0], w[1]];
        if (b..=a).contains(&r) && a > b {
            return lo + (hi - lo) * (a - r) / (a - b);
        }
    }
    0.
}

/// An arched opening `w` wide and `h` high, round or pointed, in `n` pieces a side.
pub(super) fn arch(w: f32, h: f32, pointed: bool, n: usize) -> Vec<Vec2> {
    let half = 0.5 * w;
    // A pointed arch is two arcs, each centred past the middle.
    let past = if pointed { 0.45 * half } else { 0. };
    let r = half + past;
    let top = (r * r - past * past).sqrt();
    let foot = h - top;
    let turn = (top / r).asin();
    let mut line = vec![Vec2::new(half, 0.)];
    line.extend((0..n).map(|i| {
        let (sin, cos) = (turn * i as f32 / n as f32).sin_cos();
        Vec2::new(r * cos - past, foot + r * sin)
    }));
    line.push(Vec2::new(0., h));
    let other: Vec<_> = line[..=n]
        .iter()
        .rev()
        .map(|p| Vec2::new(-p.x, p.y))
        .collect();
    line.extend(other);
    line
}
