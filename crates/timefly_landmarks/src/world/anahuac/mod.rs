//! Mexico's World Heritage sites beside its capital's: the Pyramid of the Niches at El Tajin, the
//! Feathered Serpents of Xochicalco, Paquimé, Mitla and Yagul, Padre Tembleque's aqueduct, the
//! Purrón Dam, the Hospicio Cabañas, Luis Barragán's house and the old distillery of Tequila.
use super::greek::order::spread;
use super::greek::{EARTH, TIMBER};
use super::holy_land::nativity::pitched;
use super::italy::GRASS;
use super::maya::Plan;
use super::*;

mod houses;
mod oaxaca;
mod paquime;
mod tajin;
#[cfg(test)]
mod tests;
mod water;
mod xochicalco;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "el-tajin-niches" => tajin::plaza(s),
        "xochicalco-serpents" => xochicalco::plaza(s),
        "paquime" => paquime::city(s),
        "mitla" => oaxaca::mitla(s),
        "yagul" => oaxaca::yagul(s),
        "tembleque-aqueduct" => water::aqueduct(s),
        "purron-dam" => water::dam(s),
        "hospicio-cabanas" => houses::hospicio(s),
        "barragan-house" => houses::barragan(s),
        "tequila-la-rojena" => houses::distillery(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Bare sandstone and limestone, long cleaned of their plaster.
const GREY: Colour = [172, 166, 148];
/// A pyramid never dug, under grass and bushes.
const OVERGROWN: Colour = [104, 124, 70];
const CREAM: Colour = [226, 214, 186];
const LIMEWASH: Colour = [238, 234, 224];
const TILE: Colour = [176, 100, 70];
const SHADE: Colour = [46, 36, 34];

/// Dry grass, thorn and low bushes over a slope.
const THORN: Colour = [140, 132, 88];

impl Site<'_> {
    /// A flat face lying against a wall that looks along `out`, `u` along it and `y` up from `at`.
    pub(super) fn patch(&mut self, c: Colour, at: Vec3, out: Vec2, u: [f32; 2], y: [f32; 2]) {
        let along = point(out.perp(), 0.);
        let p = |i: usize, j: usize| at + along * u[i] + Vec3::Y * y[j];
        let quad = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
        face(self.m.part(c), &quad, point(out, 0.));
    }
}
