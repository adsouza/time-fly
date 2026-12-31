//! Prehistoric rock art (ranks 1152–1177): painted shelters and carved rocks in the open, and
//! two painted caves to fly into ([`cave`]).
//!
//! Each site is a mass of modelled rock ([`rock`]) with flat walls that carry its best-known
//! figures ([`figures`]), redrawn as coloured shapes and drawn at full detail only. Colours
//! are strongest at a site's first stage and have weathered toward the rock by the later ones.
use super::*;
use crate::geometry::Builder;

mod acacus;
mod altai;
mod arabian;
mod baja;
mod bangudae;
mod beasts;
mod bhimbetka;
mod camonica;
mod capivara;
mod cave;
mod chauvet;
mod cosquer;
mod dabous;
mod engraved;
mod ennedi;
mod figures;
mod game_pass;
mod gobustan;
mod hohle_fels;
mod huashan;
mod lascaux;
mod lindosa;
mod painted;
mod pintado;
mod pinturas;
mod pusharo;
mod rock;
mod southern;
mod tamgaly;
#[cfg(test)]
mod tests;
mod twyfel;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bangudae" => bangudae::panel(s),
        "bhimbetka" => bhimbetka::zoo_rock(s),
        "boqueirao-da-pedra-furada" => capivara::pedra_furada(s),
        "cerro-azul-lindosa" => lindosa::cerro_azul(s),
        "cerro-pintado" => pintado::dome(s),
        "cueva-de-las-manos" => pinturas::cueva_de_las_manos(s),
        "cueva-pintada" => baja::cueva_pintada(s),
        "dabous-giraffes" => dabous::giraffes(s),
        "fariseu-aurochs" => engraved::coa(s),
        "fate-bell-shelter" => painted::fate_bell(s),
        "game-pass-shelter" => game_pass::shelter(s),
        "gobustan-petroglyphs" => gobustan::terrace(s),
        "huashan" => huashan::cliff(s),
        "jebel-misma-camels" => engraved::misma(s),
        "laas-geel" => painted::laas_geel(s),
        "manda-gueli" => ennedi::manda_gueli(s),
        "naquane" => camonica::naquane(s),
        "pusharo-petroglyphs" => pusharo::wall(s),
        "qurta-aurochs" => engraved::qurta(s),
        "sefar-great-god" => painted::sefar(s),
        "tamgaly" => tamgaly::sun_gods(s),
        "tsagaan-salaa" => altai::tsagaan_salaa(s),
        "twyfelfontein" => twyfel::lion_man(s),
        "uan-muhuggiag" => acacus::uan_muhuggiag(s),
        "vitlycke-carvings" => engraved::vitlycke(s),
        _ => {
            return ice_age(s, id)
                .or_else(|| arabian::build(s, id))
                .or_else(|| southern::build(s, id));
        }
    }
    Some(())
}

/// The painted and lived-in caves of Ice Age Europe.
fn ice_age(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chauvet-cave" => chauvet::chauvet(s),
        "cosquer" => cosquer::cosquer(s),
        "hohle-fels" => hohle_fels::hohle_fels(s),
        "lascaux" => lascaux::lascaux(s),
        _ => return None,
    }
    Some(())
}

/// Builds a second rock apart and sets it at `at`, turned by `yaw`.
fn beside(s: &mut Site, at: Vec2, yaw: f32, build: impl FnOnce(&mut Site)) {
    let mut other = Site::new(s.lod, s.phase, false);
    build(&mut other);
    s.m.extend_placed(other.0.m, at, yaw);
}

/// `a` turned a share `t` of the way to `b`.
fn blend(a: Colour, b: Colour, t: f32) -> Colour {
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8
    })
}
