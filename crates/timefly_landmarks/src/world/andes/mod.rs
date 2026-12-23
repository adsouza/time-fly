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

impl Site<'_> {
    /// A curved wall `t` thick outside radius `r`, from angle `a` to `b` in `n` close-set pieces.
    pub(super) fn arc(
        &mut self,
        c: Colour,
        p: Vec2,
        [r, t]: [f32; 2],
        [a, b]: [f32; 2],
        n: usize,
        y: [f32; 2],
    ) {
        let way = |i: usize| Vec2::from_angle(a + (b - a) * i as f32 / n as f32);
        for i in 0..n {
            let (u, v) = (way(i), way(i + 1));
            let quad = [u * r, u * (r + t), v * (r + t), v * r].map(|q| p + q);
            self.polygon(c, &quad, y[0], y[1]);
        }
    }

    /// A round wall `t` thick and `r` out, from `lo` to `hi`, with a door `wide` across that looks
    /// along `way`.
    pub(super) fn round_wall(
        &mut self,
        c: Colour,
        p: Vec2,
        [r, t]: [f32; 2],
        y: [f32; 2],
        way: f32,
        wide: f32,
    ) {
        let gap = 0.5 * wide / r;
        let n = self.steps(14, 9, 6);
        self.arc(c, p, [r - t, t], [way + gap, way + TAU - gap], n, y);
    }

    /// A round roof of grass with its eaves over the wall.
    pub(super) fn cone(&mut self, p: Vec2, r: f32, [eaves, rise]: [f32; 2]) {
        let n = self.steps(12, 8, 6);
        let line = [
            (r, eaves),
            (0.55 * r, eaves + 0.5 * rise),
            (0., eaves + rise),
        ];
        self.post(THATCH, p, &line, n);
    }
}
