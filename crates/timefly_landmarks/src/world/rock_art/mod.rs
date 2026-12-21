//! Prehistoric rock art (ranks 1152–1167): painted shelters and carved rocks in the open, and
//! a painted cave to fly into ([`cave`]).
//!
//! Each site is a mass of modelled rock ([`rock`]) with flat walls that carry its best-known
//! figures ([`figures`]), redrawn as coloured shapes and drawn at full detail only. Colours
//! are strongest at a site's first stage and have weathered toward the rock by the later ones.
use super::*;
use crate::geometry::Builder;

mod baja;
mod bangudae;
mod beasts;
mod cave;
mod dabous;
mod engraved;
mod figures;
mod game_pass;
mod huashan;
mod lascaux;
mod lindosa;
mod painted;
mod pintado;
mod pinturas;
mod rock;
#[cfg(test)]
mod tests;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bangudae" => bangudae::panel(s),
        "cerro-azul-lindosa" => lindosa::cerro_azul(s),
        "cerro-pintado" => pintado::dome(s),
        "cueva-de-las-manos" => pinturas::cueva_de_las_manos(s),
        "cueva-pintada" => baja::cueva_pintada(s),
        "dabous-giraffes" => dabous::giraffes(s),
        "fariseu-aurochs" => engraved::coa(s),
        "fate-bell-shelter" => painted::fate_bell(s),
        "game-pass-shelter" => game_pass::shelter(s),
        "huashan" => huashan::cliff(s),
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
