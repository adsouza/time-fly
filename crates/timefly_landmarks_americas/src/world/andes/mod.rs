//! The Andes before the Inca, and what was built beside them: Chavín's temples, the fort and sun
//! towers of Chankillo, the statues of San Agustín and painted tombs of Tierradentro, the carved
//! rock of Samaipata, the first mummy-makers' camp at Arica, Gran Pajatén, the Pucará de Tilcara
//! and the giant puyas under Huascarán.
use super::castles::segment;
use super::greek::TIMBER;
use super::greek::order::spread;
use super::italy::GRASS;
use super::maya::Plan;
use super::*;

mod agustin;
mod chankillo;
mod chavin;
mod pajaten;
mod samaipata;
mod segovia;
#[cfg(test)]
mod tests;
mod tilcara;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chavin-de-huantar" => chavin::temples(s),
        "chankillo-fort" => chankillo::fort(s),
        "chankillo-thirteen-towers" => chankillo::towers(s),
        "san-agustin-mesita-b" => agustin::mesita(s),
        "tierradentro-segovia" => segovia::tombs(s),
        "samaipata-carved-rock" => samaipata::rock(s),
        "chinchorro-colon-10" => wild::camp(s),
        "gran-pajaten" => pajaten::terraces(s),
        "pucara-de-tilcara" => tilcara::town(s),
        "huascaran-puyas" => wild::puyas(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const SHADE: Colour = [44, 38, 34];
const SOOT: Colour = [58, 50, 46];
const THATCH: Colour = [170, 144, 92];
const BRUSH: Colour = [122, 126, 74];
const MOSS: Colour = [100, 122, 72];

/// `outline` drawn in by `t` all round. It runs one way or the other about its middle.
fn drawn_in(outline: &[Vec2], t: f32) -> Vec<Vec2> {
    let n = outline.len();
    let area: f32 = (0..n)
        .map(|i| outline[i].perp_dot(outline[(i + 1) % n]))
        .sum();
    let side = area.signum();
    (0..n)
        .map(|i| {
            let (a, b, c) = (outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]);
            let [p, q] = [b - a, c - b].map(|d| d.normalize().perp() * side);
            let half = (p + q).normalize();
            b + half * t / half.dot(p).max(0.5)
        })
        .collect()
}

impl Site<'_> {}
