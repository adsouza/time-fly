//! Ancient Persia and Elam: Chogha Zanbil, Pasargadae, Bisotun, Susa, Persepolis, Hegmataneh,
//! Firuzabad, Takht-e Soleyman, Shushtar and Bam, with the older town of Shahr-i Sokhta and a cave
//! of the first hunters.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::spread;
use super::greek::{EARTH, RUBBLE, SCRUB, TIMBER};
use super::*;

mod bam;
mod bisotun;
mod firuzabad;
mod hegmataneh;
mod kaldar;
pub(in crate::world) mod later;
mod pasargadae;
mod persepolis;
mod shahr_i_sokhta;
mod shushtar;
mod susa;
mod takht;
#[cfg(test)]
mod tests;
mod zanbil;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "persepolis" => persepolis::terrace(s),
        "pasargadae-cyrus-tomb" => pasargadae::tomb(s),
        "bisotun-relief" => bisotun::cliff(s),
        "susa-darius-palace" => susa::palace(s),
        "susa-french-castle" => susa::castle(s),
        "chogha-zanbil" => zanbil::ziggurat(s),
        "firuzabad-ardashir-palace" => firuzabad::palace(s),
        "takht-e-soleyman" => takht::fort(s),
        "shushtar-band-e-kaisar" => shushtar::weir(s),
        "shushtar-water-mills" => shushtar::mills(s),
        "hegmataneh" => hegmataneh::town(s),
        "shahr-i-sokhta" => shahr_i_sokhta::town(s),
        "kaldar-cave" => kaldar::cave(s),
        "bam-citadel" => bam::citadel(s),
        _ => return later::build(s, id),
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) const MUD: Colour = [190, 162, 120];
pub(super) const PLASTER: Colour = [220, 204, 170];
/// The grey limestone of the Achaemenid kings.
const LIME: Colour = [170, 164, 150];
pub(super) const LEAF: Colour = [74, 104, 58];

impl Site<'_> {
    /// A slender Persian column `[radius, height]` on a bell-shaped foot, two bulls back to back
    /// under the beams. `share` of its height is left: 0 leaves the foot.
    fn bull_column(&mut self, p: Vec2, lo: f32, [r, h]: [f32; 2], share: f32) {
        let n = self.steps(10, 6, 4);
        let foot = 0.075 * h;
        let head = h * 0.86;
        // A stump no taller than its foot is only the foot.
        let share = if share < 0.1 { 0. } else { share };
        if self.near() || share <= 0. {
            let bell = [
                (1.75 * r, lo),
                (1.6 * r, lo + 0.6 * foot),
                (1.15 * r, lo + foot),
            ];
            let from = if self.full() { 0 } else { 1 };
            let line: Vec<_> = if from == 0 {
                bell.to_vec()
            } else {
                vec![bell[0], bell[2]]
            };
            self.post(LIME, p, &line, n);
        }
        if share <= 0. {
            return;
        }
        let whole = share >= 1.;
        let top = if whole { head } else { (h * share).min(head) };
        let shaft = [(r, lo + foot), (r * (1. - 0.16 * top / h), lo + top)];
        self.post(LIME, p, &shaft, n);
        if !whole {
            return;
        }
        if !self.full() {
            self.block(LIME, [p.x, p.y, 3.4 * r, 1.7 * r], lo + head, lo + h);
            return;
        }
        // Scrolls on end, then the bulls' backs, chests and heads.
        self.block(LIME, [p.x, p.y, 2.3 * r, 1.8 * r], lo + head, lo + 0.93 * h);
        self.block(LIME, [p.x, p.y, 3.4 * r, 1.5 * r], lo + 0.93 * h, lo + h);
        for side in [-1., 1.] {
            let x = p.x + side * 1.95 * r;
            self.block(
                LIME,
                [x, p.y, 0.7 * r, 0.8 * r],
                lo + 0.95 * h,
                lo + 1.01 * h,
            );
        }
    }
}
