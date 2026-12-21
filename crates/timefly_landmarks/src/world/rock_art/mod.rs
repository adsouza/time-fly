//! Prehistoric rock art (ranks 1152–1161): painted shelters and carved rocks in the open, and
//! a painted cave to fly into ([`cave`]).
//!
//! Each site is a mass of modelled rock ([`rock`]) with flat walls that carry its best-known
//! figures ([`figures`]), redrawn as coloured shapes and drawn at full detail only. Colours
//! are strongest at a site's first stage and have weathered toward the rock by the later ones.
use super::*;
use crate::geometry::Builder;

mod beasts;
mod cave;
mod dabous;
mod engraved;
mod figures;
mod lascaux;
mod painted;
mod pinturas;
mod rock;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "cueva-de-las-manos" => pinturas::cueva_de_las_manos(s),
        "dabous-giraffes" => dabous::giraffes(s),
        "fariseu-aurochs" => engraved::coa(s),
        "fate-bell-shelter" => painted::fate_bell(s),
        "jebel-misma-camels" => engraved::misma(s),
        "laas-geel" => painted::laas_geel(s),
        "lascaux" => lascaux::lascaux(s),
        "qurta-aurochs" => engraved::qurta(s),
        "sefar-great-god" => painted::sefar(s),
        "vitlycke-carvings" => engraved::vitlycke(s),
        _ => return None,
    }
    Some(())
}

/// `a` turned a share `t` of the way to `b`.
fn blend(a: Colour, b: Colour, t: f32) -> Colour {
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8
    })
}
